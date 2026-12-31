"""The one routine behind each generated function: it calls the C library in the plain or the uncertain form."""

from __future__ import annotations

import ctypes
import sys
from collections.abc import Sequence
from itertools import chain, starmap
from typing import Any, NamedTuple, Union

from . import _native as _n
from ._settings import Measured, Settings

Number = Union[float, int, Measured, "Uncertain"]
Matrix = Sequence[Sequence[float]]


# A warning of an uncertain result: `kind` is `near_limit` or `outside_calibration`; `input` names the input.
Warning = NamedTuple("Warning", [("kind", str), ("input", str)])


class Uncertain(NamedTuple):
    """An uncertain result: value, standard deviation and the warning (None when there is none)."""

    value: float
    std_dev: float
    warning: Warning | None = None


class _CUncertain(ctypes.Structure):
    """`rm_machdesign_uncertain`."""

    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double), ("warning_kind", ctypes.c_int32),
                ("warning_input", ctypes.c_void_p), ("warning_input_len", ctypes.c_size_t)]


_WARNING_KINDS = {1: "near_limit", 2: "outside_calibration"}


def _result(raw: _CUncertain) -> Uncertain:
    warning = None
    if raw.warning_kind:
        name = ctypes.string_at(raw.warning_input, raw.warning_input_len).decode() if raw.warning_input else ""
        warning = Warning(_WARNING_KINDS.get(raw.warning_kind, "unknown"), name)
    return Uncertain(raw.value, raw.std_dev, warning)


def _module_settings() -> Settings:
    return sys.modules[__package__].settings  # type: ignore[attr-defined,no-any-return]


def _fn(name: str) -> Any:
    fn = getattr(_n.lib, "rm_machdesign_" + name)
    fn.restype = ctypes.c_int32
    return fn


def _plain(spec: tuple, lead: Sequence[Any], values: Sequence[float], settings: Settings | None, cls: Any) -> Any:
    cname, kinds, outs, _, flags = spec
    fn = _fn(cname)
    argtypes: list = []
    args: list = []
    if "settings" in kinds:
        argtypes.append(ctypes.c_void_p)
        args.append((settings if settings is not None else _module_settings())._addr)
    for kind, value in zip([k for k in kinds if k != "settings"], lead):
        if kind == "key":
            raw = str(value).encode("utf-8")
            argtypes += [ctypes.c_char_p, ctypes.c_size_t]
            args += [raw, len(raw)]
        else:
            argtypes.append(ctypes.c_int32)
            args.append(int(value))
    argtypes += [ctypes.c_double] * len(values)
    args += list(values)
    boxes = [ctypes.c_double(0.0) for _ in outs]
    # Flags (`out_no_load`, ...) are not in the result; the library needs a place for each of them.
    flag_boxes = [ctypes.c_int32(0) for _ in range(flags)]
    detail = _n.Detail()
    argtypes += [ctypes.POINTER(ctypes.c_double)] * len(outs) + [ctypes.POINTER(ctypes.c_int32)] * flags
    argtypes.append(ctypes.POINTER(_n.Detail))
    fn.argtypes = argtypes
    status = fn(*args, *[ctypes.byref(b) for b in boxes], *[ctypes.byref(b) for b in flag_boxes], ctypes.byref(detail))
    _n.check(status, detail)
    # A function whose only output is a flag (`out_is_self_locking`) gives that flag as 1.0 or 0.0.
    result = [b.value for b in boxes] or [float(b.value) for b in flag_boxes]
    return cls(*result) if cls is not None else result[0]


def _uncertain(spec: tuple, values: Sequence[Any], correlation: Matrix | None) -> Uncertain:
    cname, kinds, _, has_u, _flags = spec
    if not has_u or kinds:
        raise TypeError(f"{cname} has no form with uncertain numbers")
    n = len(values)
    pairs = [(float(v.value), float(v.std_dev)) if hasattr(v, "std_dev") else (float(v), 0.0) for v in values]
    raw = _CUncertain()
    detail = _n.Detail()
    if correlation is None:
        inputs = (_n.Measured * n)(*starmap(_n.Measured, pairs))
        fn = _fn(cname + "_u")
        fn.argtypes = [ctypes.POINTER(_n.Measured * n), ctypes.POINTER(_CUncertain), ctypes.POINTER(_n.Detail)]
        status = fn(ctypes.byref(inputs), ctypes.byref(raw), ctypes.byref(detail))
    else:
        rows = [list(map(float, r)) for r in correlation]
        if len(rows) != n or any(len(r) != n for r in rows):
            raise ValueError(f"correlation must be a {n} x {n} matrix")
        flat = (ctypes.c_double * (n * n))(*chain.from_iterable(rows))
        vals = (ctypes.c_double * n)(*[v for v, _ in pairs])
        sds = (ctypes.c_double * n)(*[s for _, s in pairs])
        gradient = (ctypes.c_double * n)()
        fn = _fn(cname + "_propagate")
        dp = ctypes.POINTER(ctypes.c_double)
        fn.argtypes = [dp, dp, dp, ctypes.POINTER(_CUncertain), dp, ctypes.POINTER(_n.Detail)]
        status = fn(vals, sds, flat, ctypes.byref(raw), gradient, ctypes.byref(detail))
    _n.check(status, detail)
    return _result(raw)


def invoke(spec: tuple, args: Sequence[Any], settings: Settings | None, correlation: Matrix | None,
           cls: Any = None) -> Any:
    """Call one function. `args` are the enum or key arguments first, then the numbers."""
    lead_count = len([k for k in spec[1] if k != "settings"])
    lead, values = args[:lead_count], args[lead_count:]
    if correlation is not None or any(hasattr(v, "std_dev") for v in values):
        return _uncertain(spec, values, correlation)
    return _plain(spec, lead, values, settings, cls)
