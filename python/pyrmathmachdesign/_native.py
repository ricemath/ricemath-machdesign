"""Loader and ctypes bindings of the C library. Nothing here parses text."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path
from typing import Any

from ._errors import RicemathError, make_error

_PKG = Path(__file__).resolve().parent


def _names() -> list[str]:
    if sys.platform == "win32":
        return ["ricemath_machdesign_capi.dll"]
    if sys.platform == "darwin":
        return ["libricemath_machdesign_capi.dylib"]
    return ["libricemath_machdesign_capi.so"]


def candidate_paths() -> list[Path]:
    """Places to look: the package folder `_lib/` first, then the places of a build from source."""
    names = _names()
    found = [_PKG / "_lib" / n for n in names]
    built: list[Path] = []
    roots = []
    if os.environ.get("CARGO_TARGET_DIR"):
        roots.append(Path(os.environ["CARGO_TARGET_DIR"]))
    roots.append(_PKG.parent.parent / "target")
    for root in roots:
        for profile in ("release", "debug"):
            built += [root / profile / n for n in names]
    if os.environ.get("PYRMATHMACHDESIGN_LIB"):
        built.insert(0, Path(os.environ["PYRMATHMACHDESIGN_LIB"]))
    # In a build tree the newest library wins (a stale release build must not hide a new debug build).
    existing = [p for p in built if p.is_file()]
    existing.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    return found + existing


def _load() -> ctypes.CDLL:
    tried = []
    for path in candidate_paths():
        if path.is_file():
            return ctypes.CDLL(str(path))
        tried.append(str(path))
    raise ImportError("library of ricemath-machdesign-capi not found; build it with "
                      "`cargo build --release -p ricemath-machdesign-capi`. Looked in: " + ", ".join(tried))


class Detail(ctypes.Structure):
    """`rm_machdesign_detail`."""

    _fields_ = [
        ("kind", ctypes.c_int32), ("argument", ctypes.c_void_p), ("argument_len", ctypes.c_size_t),
        ("reason", ctypes.c_void_p), ("reason_len", ctypes.c_size_t),
        ("line", ctypes.c_uint32), ("start", ctypes.c_uint32), ("end", ctypes.c_uint32),
    ]


class Measured(ctypes.Structure):
    """`rm_machdesign_measured`."""

    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double)]


lib = _load()
_vp, _sz, _i32, _dbl = ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int32, ctypes.c_double
_dp = ctypes.POINTER(Detail)


def _sig(name: str, args: list, res: Any = _i32) -> Any:
    fn = getattr(lib, "rm_machdesign_" + name)
    fn.argtypes = args
    fn.restype = res
    return fn


settings_size = _sig("settings_size", [], _sz)
settings_align = _sig("settings_align", [], _sz)
settings_default = _sig("settings_default", [_vp, _dp])
settings_get = _sig("settings_get", [_vp, _vp, _sz, ctypes.POINTER(Measured), _dp])
settings_set = _sig("settings_set", [_vp, _vp, _sz, _dbl, _dbl, _dp])
settings_set_fraction = _sig("settings_set_fraction", [_vp, _vp, _sz, ctypes.c_int64, ctypes.c_int64, _dp])
settings_set_named = _sig("settings_set_named", [_vp, _vp, _sz, _vp, _sz, _dp])
settings_apply_yaml = _sig("settings_apply_yaml", [_vp, _vp, _sz, ctypes.POINTER(_sz), _dp])
settings_apply_env_text = _sig("settings_apply_env_text", [_vp, _vp, _sz, ctypes.POINTER(_sz), _dp])
settings_apply_env_var = _sig("settings_apply_env_var", [_vp, _vp, _sz, _vp, _sz, ctypes.POINTER(_i32), _dp])
settings_yaml = _sig("settings_yaml", [_vp, _vp, _sz, ctypes.POINTER(_sz), _dp])
settings_fingerprint = _sig("settings_fingerprint", [_vp, ctypes.POINTER(ctypes.c_uint64), _dp])
settings_validate = _sig("settings_validate", [_vp, _dp])
settings_info_count = _sig("settings_info_count", [], _sz)


class SettingInfo(ctypes.Structure):
    """`rm_machdesign_setting_info`."""

    _fields_ = [(n, t) for k in ("key", "unit", "citation", "locator", "text")
                for n, t in ((k, ctypes.c_void_p), (k + "_len", ctypes.c_size_t))] + [("exact", ctypes.c_int32)]


settings_info = _sig("settings_info", [_sz, ctypes.POINTER(SettingInfo), _dp])


def check(status: int, detail: Detail, key: str = "", text: bytes | None = None, file: str | None = None) -> None:
    """Raise the error of a C status. `key` is the key of a call; for a text, the faulty bytes are the key."""
    if status == 0:
        return
    reason = ctypes.string_at(detail.reason, detail.reason_len).decode("utf-8", "replace") if detail.reason else ""
    argument = ctypes.string_at(detail.argument, detail.argument_len).decode("utf-8", "replace") if detail.argument else ""
    fault = key
    if text is not None and detail.line:
        fault = text[detail.start:detail.end].decode("utf-8", "replace")
    elif not fault:
        fault = argument
    raise make_error(status, detail.line, fault, reason, file)


__all__ = ["Detail", "Measured", "RicemathError", "candidate_paths", "check", "lib"]
