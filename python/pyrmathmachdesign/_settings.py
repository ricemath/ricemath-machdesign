"""The class `Settings`. Python opens files and reads the environment; the C library parses the text."""

from __future__ import annotations

import ctypes
import os
from collections.abc import Mapping
from fractions import Fraction
from typing import Any, ClassVar, Literal, NamedTuple, overload

from . import _native as n
from ._errors import RicemathError, SettingsFileError, make_error

_ENV_PREFIX = "RICEMATH_MACHDESIGN_"
_INT64 = 2**63


class Measured(NamedTuple):
    """A value with its standard deviation (0 for an exact number)."""

    value: float
    std_dev: float


def _bytes(text: str | bytes) -> bytes:
    return text if isinstance(text, bytes) else text.encode("utf-8")


def _read(path: str | os.PathLike[str]) -> bytes:
    try:
        with open(path, "rb") as handle:
            return handle.read()
    except OSError as error:
        raise SettingsFileError("File", 0, os.fspath(path), error.strerror or str(error), os.fspath(path)) from error


class _SetView:
    """One set field (a calibration set or the constants): attributes are the coefficients."""

    def __init__(self, owner: Settings, field: str):
        self._owner: Settings
        object.__setattr__(self, "_owner", owner)
        object.__setattr__(self, "_field", field)

    @property
    def key(self) -> str:
        """The key of the selected named set."""
        lines = self._owner.yaml().splitlines()
        inside = False
        for line in lines:
            if line.startswith(f"  {self._field}:"):
                inside = True
            elif inside and line.strip().startswith("set:"):
                return line.split("#")[0].split(":", 1)[1].strip()
            elif inside and not line.startswith("    "):
                break
        raise AttributeError("key")

    def __getattr__(self, name: str) -> Measured:
        if name.startswith("_"):
            raise AttributeError(name)
        return self._owner.get(f"{self._field}.{name}")

    def __setattr__(self, name: str, value: Any) -> None:
        self._owner.set(f"{self._field}.{name}", value)

    def __repr__(self) -> str:
        return f"<set {self._field}: {self.key}>"


class Settings:
    """All settings of the library. Each key is an attribute.

    `s.cone_half_angle` reads a `Measured`; `s.cone_half_angle = 0.5` or `= (0.5, 0.01)` or a
    `fractions.Fraction` sets it. `s.size_factor = "nasa_rp1123"` selects a named set and
    `s.size_factor.exponent = -0.07` changes one coefficient. A `Settings` is not shared between
    threads that change it; give each thread its own.
    """

    _set_fields: frozenset[str] | None = None
    _raw: ctypes.Array[ctypes.c_char]
    _size: int
    _addr: int
    _origins: dict[str, str]

    def __init__(self) -> None:
        size, align = n.settings_size(), n.settings_align()
        raw = ctypes.create_string_buffer(size + align)
        object.__setattr__(self, "_raw", raw)
        object.__setattr__(self, "_size", size)
        offset = (-ctypes.addressof(raw)) % align
        object.__setattr__(self, "_addr", ctypes.addressof(raw) + offset)
        object.__setattr__(self, "_origins", {})
        detail = n.Detail()
        n.check(n.settings_default(self._addr, ctypes.byref(detail)), detail)

    # -- construction -------------------------------------------------------------------------

    @classmethod
    def from_file(cls, path: str | os.PathLike[str], base: Settings | None = None) -> Settings:
        """Defaults (or a copy of `base`), then the `machdesign` section of the file."""
        result = base.copy() if base is not None else cls()
        result.apply_yaml(_read(path), file=os.fspath(path))
        return result

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None, base: Settings | None = None) -> Settings:
        """Defaults (or a copy of `base`), then the variables `RICEMATH_MACHDESIGN_*`."""
        result = base.copy() if base is not None else cls()
        result.apply_environ(os.environ if environ is None else environ)
        return result

    def copy(self) -> Settings:
        """An independent copy."""
        other = Settings()
        ctypes.memmove(other._addr, self._addr, self._size)
        object.__setattr__(other, "_origins", self._origins.copy())
        return other

    # -- apply --------------------------------------------------------------------------------

    def apply_yaml(self, text: str | bytes, file: str | None = None) -> int:
        """Apply `.yml` text; returns the number of lines applied. Nothing changes on an error."""
        data = _bytes(text)
        applied, detail = ctypes.c_size_t(0), n.Detail()
        before = self._flat()
        status = n.settings_apply_yaml(self._addr, data, len(data), ctypes.byref(applied), ctypes.byref(detail))
        n.check(status, detail, text=data, file=file)
        self._mark(before, "yaml", data, file)
        return applied.value

    def apply_env_text(self, text: str | bytes, file: str | None = None) -> int:
        """Apply the text of a `.env` file; returns the number of lines applied."""
        data = _bytes(text)
        applied, detail = ctypes.c_size_t(0), n.Detail()
        before = self._flat()
        status = n.settings_apply_env_text(self._addr, data, len(data), ctypes.byref(applied), ctypes.byref(detail))
        n.check(status, detail, text=data, file=file)
        self._mark(before, "env_text", data, file)
        return applied.value

    def apply_environ(self, environ: Mapping[str, str]) -> int:
        """Apply each variable `RICEMATH_MACHDESIGN_*` of a mapping (sorted by name); returns the count."""
        count = 0
        for name in sorted(environ):
            if not name.startswith(_ENV_PREFIX):
                continue
            nb, vb = name.encode(), environ[name].encode()
            used, detail = ctypes.c_int32(0), n.Detail()
            before = self._flat()
            status = n.settings_apply_env_var(self._addr, nb, len(nb), vb, len(vb), ctypes.byref(used), ctypes.byref(detail))
            n.check(status, detail, key=name)
            self._mark(before, "env_var", name.encode(), None)
            count += used.value
        return count

    # -- access by key ------------------------------------------------------------------------

    def get(self, key: str) -> Measured:
        """Read one setting by its key (`name`, `name_sd`, `field.coefficient`)."""
        kb, out, detail = key.encode(), n.Measured(), n.Detail()
        n.check(n.settings_get(self._addr, kb, len(kb), ctypes.byref(out), ctypes.byref(detail)), detail, key=key)
        return Measured(out.value, out.std_dev)

    def set(self, key: str, value: Any) -> None:
        """Set one setting: a number, a `Fraction`, a `(value, std_dev)` pair, or a set key (text)."""
        before = self._flat()
        self._set(key, value)
        self._mark(before, "program", b"", None)

    def _set(self, key: str, value: Any) -> None:
        kb, detail = key.encode(), n.Detail()
        if isinstance(value, str):
            vb = value.encode()
            n.check(n.settings_set_named(self._addr, kb, len(kb), vb, len(vb), ctypes.byref(detail)), detail, key=key)
            return
        if isinstance(value, tuple):
            if len(value) != 2:
                raise TypeError("a setting is a number or a (value, std_dev) pair")
            number, sd = value
        else:
            number, sd = value, None
        if isinstance(number, Fraction):
            self._set_fraction(key, number)
            if sd is not None:
                self._set(key + "_sd", sd)
            return
        if sd is not None and isinstance(sd, Fraction):
            n.check(n.settings_set(self._addr, kb, len(kb), float(number), 0.0, ctypes.byref(detail)), detail, key=key)
            self._set_fraction(key + "_sd", sd)
            return
        n.check(n.settings_set(self._addr, kb, len(kb), float(number), 0.0 if sd is None else float(sd),
                               ctypes.byref(detail)), detail, key=key)

    def _set_fraction(self, key: str, value: Fraction) -> None:
        kb, detail = key.encode(), n.Detail()
        num, den = value.numerator, value.denominator
        if not (-_INT64 <= num < _INT64 and den < _INT64):
            raise make_error(32, 0, key, "fraction does not fit in 64 bit integers")
        n.check(n.settings_set_fraction(self._addr, kb, len(kb), num, den, ctypes.byref(detail)), detail, key=key)

    def __getitem__(self, key: str) -> Measured:
        return self.get(key)

    def __setitem__(self, key: str, value: Any) -> None:
        self.set(key, value)

    @classmethod
    def _set_field_names(cls) -> frozenset[str]:
        if cls._set_fields is None:
            names = set()
            for index in range(n.settings_info_count()):
                info, detail = n.SettingInfo(), n.Detail()
                n.check(n.settings_info(index, ctypes.byref(info), ctypes.byref(detail)), detail)
                names.add(ctypes.string_at(info.key, info.key_len).decode())
            cls._set_fields = frozenset(names)
        return cls._set_fields

    def __getattr__(self, name: str) -> Any:
        if name.startswith("_"):
            raise AttributeError(name)
        try:
            value = self.get(name)
        except RicemathError as error:
            if error.kind in ("UnknownKey", "BadSetting", "BadArgument"):
                if name in self._set_field_names():
                    return _SetView(self, name)
                raise AttributeError(name) from None
            raise
        return value

    def __setattr__(self, name: str, value: Any) -> None:
        if name.startswith("_"):
            object.__setattr__(self, name, value)
        else:
            self.set(name, value)

    # -- text ---------------------------------------------------------------------------------

    def yaml(self) -> str:
        """The settings as config text (section `machdesign`)."""
        needed, detail = ctypes.c_size_t(0), n.Detail()
        n.check(n.settings_yaml(self._addr, None, 0, ctypes.byref(needed), ctypes.byref(detail)), detail)
        buf = ctypes.create_string_buffer(max(needed.value, 1))
        n.check(n.settings_yaml(self._addr, buf, needed.value, ctypes.byref(needed), ctypes.byref(detail)), detail)
        return buf.raw[: needed.value].decode("utf-8")

    def _flat(self) -> dict[str, str]:
        """Each setting of the config text as `key -> text of the value` (`field.coefficient` for a set)."""
        flat: dict[str, str] = {}
        field = ""
        for line in self.yaml().splitlines()[1:]:
            code = line.split("#")[0].rstrip()
            name, _, value = code.strip().partition(":")
            if code.startswith("    "):
                flat[f"{field}.{name}"] = value.strip()
            elif value.strip():
                flat[name] = value.strip()
            else:
                field = name
        return flat

    def _mark(self, before: dict[str, str], form: str, text: bytes, file: str | None) -> None:
        """Record where each setting that changed since `before` came from."""
        for key, value in self._flat().items():
            if before.get(key) == value:
                continue
            base = key.removesuffix("_sd")
            leaf = base.rsplit(".", 1)[-1]
            if form == "program":
                origin = "program"
            elif form == "env_var":
                origin = "environment variable " + text.decode()
            else:
                number = 0
                for index, line in enumerate(text.decode("utf-8", "replace").splitlines(), 1):
                    head = line.split("#")[0].split("=" if form == "env_text" else ":")[0].strip()
                    if form == "env_text":
                        head = head.removeprefix("export ").strip().lower()
                        head = head.removeprefix(_ENV_PREFIX.lower()).replace("__", ".")
                        if head == base:
                            number = index
                    elif head in (leaf, key):
                        number = index
                where = file if file is not None else "text"
                kind = ".env file" if form == "env_text" else "file"
                origin = f"{kind} {where}, line {number}" if number else f"{kind} {where}"
            self._origins[base] = origin

    @overload
    def describe(self, as_dict: Literal[True]) -> dict[str, dict[str, Any]]: ...

    @overload
    def describe(self, as_dict: Literal[False] = False) -> str: ...

    def describe(self, as_dict: bool = False) -> str | dict[str, dict[str, Any]]:
        """Say which numbers are in use: for each key the value, standard deviation, unit, citation and origin.

        The origin is `default`, `file <path>, line <n>`, `.env file <path>, line <n>`,
        `environment variable <name>` or `program`. With `as_dict=True` the result is a dictionary
        `key -> {"value", "std_dev", "unit", "citation", "origin"}`. A value that a source sets to
        the number it already had keeps its earlier origin.
        """
        info = self._info()
        rows: dict[str, dict[str, Any]] = {}
        field = ""
        for line in self.yaml().splitlines()[1:]:
            code, _, comment = line.partition("#")
            name, _, value = code.strip().partition(":")
            nested = code.startswith("    ")
            if not nested and not value.strip():
                field = name
                continue
            key = f"{field}.{name}" if nested else name
            if key.endswith("_sd") or name == "set":
                continue
            unit, citation = info.get(field if nested else name, ("", ""))
            measured = self.get(key)
            rows[key] = {"value": measured.value, "std_dev": measured.std_dev, "unit": unit or "-",
                         "citation": comment.strip() or citation, "origin": self._origins.get(key, "default")}
        if as_dict:
            return rows
        lines = [f"{key} = {row['value']!r} +- {row['std_dev']!r} {row['unit']}\n"
                 f"    source: {row['citation']}\n    origin: {row['origin']}" for key, row in rows.items()]
        return "\n".join(lines) + "\n"

    @staticmethod
    def _info() -> dict[str, tuple[str, str]]:
        result = {}
        for index in range(n.settings_info_count()):
            info, detail = n.SettingInfo(), n.Detail()
            n.check(n.settings_info(index, ctypes.byref(info), ctypes.byref(detail)), detail)
            text = {k: ctypes.string_at(getattr(info, k), getattr(info, k + "_len")).decode() if getattr(info, k) else ""
                    for k in ("key", "unit", "citation")}
            result[text["key"]] = (text["unit"], text["citation"])
        return result

    def validate(self) -> None:
        """Validate all settings; raise a settings error for an invalid value."""
        detail = n.Detail()
        n.check(n.settings_validate(self._addr, ctypes.byref(detail)), detail)

    def fingerprint(self) -> int:
        """FNV-1a (64 bit) of the config text. It names a set of settings; it is not a security hash."""
        out, detail = ctypes.c_uint64(0), n.Detail()
        n.check(n.settings_fingerprint(self._addr, ctypes.byref(out), ctypes.byref(detail)), detail)
        return out.value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Settings) and self.yaml() == other.yaml()

    __hash__: ClassVar[None]  # type: ignore[assignment]

    def __repr__(self) -> str:
        return f"Settings(fingerprint=0x{self.fingerprint():016x})"


def load_env_file(path: str | os.PathLike[str] = ".env", base: Settings | None = None) -> Settings:
    """Defaults (or a copy of `base`), then the lines of a `.env` file. `os.environ` does not change."""
    result = base.copy() if base is not None else Settings()
    result.apply_env_text(_read(path), file=os.fspath(path))
    return result
