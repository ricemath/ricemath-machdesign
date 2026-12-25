"""pyrmathmachdesign: formulas for machine design with settings from a file, `.env` and the environment.

At import the package reads the file that the variable `RICEMATH_CONFIG` names and then the variables
`RICEMATH_MACHDESIGN_*`. It never searches a folder for a file. Order of the sources: defaults, file,
environment, values that the program sets on `settings`, the argument `settings=` of one call.
"""

from __future__ import annotations

import ctypes
import os

from . import _native as _n
from ._errors import (
    BadNumberError,
    BadSyntaxError,
    CalculationError,
    DuplicateKeyError,
    DuplicateSectionError,
    NegativeStdDevError,
    NotSupportedError,
    RicemathError,
    SettingOutOfRangeError,
    SettingsError,
    SettingsFileError,
    TooDeepError,
    UnknownKeyError,
    UnknownSetError,
)
from ._settings import Measured, Settings, load_env_file

__version__ = "0.1.0"


def _initial() -> Settings:
    result = Settings()
    path = os.environ.get("RICEMATH_CONFIG")
    if path:
        result = Settings.from_file(path, base=result)
    result.apply_environ(os.environ)
    return result


#: The settings of the program: defaults, then the file of `RICEMATH_CONFIG`, then the environment.
#: Values that the program sets on this object come after them.
settings: Settings = _initial()


def _call(name: str, args: list, settings_arg: Settings | None, with_settings: bool) -> float:
    fn = getattr(_n.lib, "rm_machdesign_" + name + ("_with" if with_settings else ""))
    out, detail = ctypes.c_double(0.0), _n.Detail()
    fn.restype = ctypes.c_int32
    head = []
    if with_settings:
        fn.argtypes = [ctypes.c_void_p] + [ctypes.c_double] * len(args) + [ctypes.POINTER(ctypes.c_double), ctypes.POINTER(_n.Detail)]
        head = [(settings_arg if settings_arg is not None else settings)._addr]
    else:
        fn.argtypes = [ctypes.c_double] * len(args) + [ctypes.POINTER(ctypes.c_double), ctypes.POINTER(_n.Detail)]
    status = fn(*head, *[float(a) for a in args], ctypes.byref(out), ctypes.byref(detail))
    _n.check(status, detail)
    return out.value


def endurance_limit_estimate(sut_pa: float, settings: Settings | None = None) -> float:
    """Endurance limit of a test bar in Pa. `settings=` replaces the module `settings` for this call."""
    return _call("endurance_limit_estimate", [sut_pa], settings if settings is not None else globals()["settings"], True)


def bolt_torque(k: float, d_m: float, force_n: float) -> float:
    """Tightening torque in N m."""
    return _call("bolt_torque", [k, d_m, force_n], None, False)


def tresca_stress(s1_pa: float, s2_pa: float, s3_pa: float) -> float:
    """Tresca stress in Pa."""
    return _call("tresca_stress", [s1_pa, s2_pa, s3_pa], None, False)


__all__ = [
    "BadNumberError",
    "BadSyntaxError",
    "CalculationError",
    "DuplicateKeyError",
    "DuplicateSectionError",
    "Measured",
    "NegativeStdDevError",
    "NotSupportedError",
    "RicemathError",
    "SettingOutOfRangeError",
    "Settings",
    "SettingsError",
    "SettingsFileError",
    "TooDeepError",
    "UnknownKeyError",
    "UnknownSetError",
    "__version__",
    "bolt_torque",
    "endurance_limit_estimate",
    "load_env_file",
    "settings",
    "tresca_stress",
]
