"""Errors of the package. Each class is also a `ValueError`."""

from __future__ import annotations

_KINDS = {
    1: "NullPointer", 2: "Internal", 3: "BadUtf8", 4: "BadArgument", 5: "LengthMismatch",
    10: "OutOfRange", 11: "NotFinite", 12: "BadSetting", 20: "BadStdDev", 21: "BadCorrelation",
    22: "Unavailable",
    30: "UnknownKey", 31: "UnknownSet", 32: "BadNumber", 33: "OutOfRange", 34: "NegativeStdDev",
    35: "BadSyntax", 36: "TooDeep", 37: "DuplicateKey", 38: "DuplicateSection", 39: "NotSupported",
    99: "Unknown",
}


class RicemathError(ValueError):
    """Base class. Fields: kind, line, key, reason (and file when a file is the source)."""

    def __init__(self, kind: str, line: int = 0, key: str = "", reason: str = "", file: str | None = None):
        self.kind = kind
        self.line = line
        self.key = key
        self.reason = reason
        self.file = file
        super().__init__(self._text())

    def _text(self) -> str:
        head = f"{self.file}: " if self.file else ""
        if self.line:
            head += f"line {self.line}: "
        text = f"{head}{self.kind}"
        if self.key:
            text += f" ({self.key!r})"
        if self.reason:
            text += f": {self.reason}"
        return text


class SettingsError(RicemathError):
    """A settings text, a file or a settings call is wrong."""


class UnknownKeyError(SettingsError): ...
class UnknownSetError(SettingsError): ...
class BadNumberError(SettingsError): ...
class SettingOutOfRangeError(SettingsError): ...
class NegativeStdDevError(SettingsError): ...
class BadSyntaxError(SettingsError): ...
class TooDeepError(SettingsError): ...
class DuplicateKeyError(SettingsError): ...
class DuplicateSectionError(SettingsError): ...
class NotSupportedError(SettingsError): ...
class SettingsFileError(SettingsError):
    """A file cannot be read."""


class CalculationError(RicemathError):
    """A function got an input that it refuses."""


_CONFIG_CLASSES = {
    30: UnknownKeyError, 31: UnknownSetError, 32: BadNumberError, 33: SettingOutOfRangeError,
    34: NegativeStdDevError, 35: BadSyntaxError, 36: TooDeepError, 37: DuplicateKeyError,
    38: DuplicateSectionError, 39: NotSupportedError,
}


def make_error(status: int, line: int, key: str, reason: str, file: str | None = None) -> RicemathError:
    """Build the error for a C status."""
    kind = _KINDS.get(status, "Unknown")
    if status in _CONFIG_CLASSES:
        return _CONFIG_CLASSES[status](kind, line, key, reason, file)
    if status in (12, 3):
        return SettingsError(kind, line, key, reason, file)
    return CalculationError(kind, line, key, reason, file)
