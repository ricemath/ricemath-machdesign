"""pyrmathmachdesign: formulas for machine design with settings from a file, `.env` and the environment.

At import the package reads the file that the variable `RICEMATH_CONFIG` names and then the variables
`RICEMATH_MACHDESIGN_*`. It never searches a folder for a file. Order of the sources: defaults, file,
environment, values that the program sets on `settings`, the argument `settings=` of one call.
"""

from __future__ import annotations

import os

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


from . import _functions  # noqa: E402 - the functions read `settings` when they run
from ._core import Matrix, Uncertain, Warning  # noqa: E402
from ._functions import *  # noqa: E402,F401,F403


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
    "Matrix",
    "Uncertain",
    "Warning",
    "__version__",
    *_functions.__all__,
    "load_env_file",
    "settings",
]
