"""pyrmathmachdesign: formulas for machine design with settings from a file, `.env` and the environment.

At import the package reads the file that the variable `RICEMATH_CONFIG` names and then the variables
`RICEMATH_MACHDESIGN_*`. It never searches a folder for a file. Order of the sources: defaults, file,
environment, values that the program sets on `settings`, the argument `settings=` of one call.
"""

from __future__ import annotations

import os

from . import _functions  # the functions read `settings` of this package when they run
from ._batch import *
from ._batch import __all__ as _batch_all
from ._core import Matrix, Uncertain, Warning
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
from ._functions import *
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


__all__ = [
    "BadNumberError",
    "BadSyntaxError",
    "CalculationError",
    "DuplicateKeyError",
    "DuplicateSectionError",
    "Matrix",
    "Measured",
    "NegativeStdDevError",
    "NotSupportedError",
    "RicemathError",
    "SettingOutOfRangeError",
    "Settings",
    "SettingsError",
    "SettingsFileError",
    "TooDeepError",
    "Uncertain",
    "UnknownKeyError",
    "UnknownSetError",
    "Warning",
    "__version__",
    "load_env_file",
    "settings",
]
__all__ += _functions.__all__
__all__ += _batch_all
