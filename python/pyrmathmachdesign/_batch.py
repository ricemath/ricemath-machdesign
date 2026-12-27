"""The array calls: `<name>_batch` takes lists, `array.array` or any buffer of float64 (a NumPy array works).

NumPy is not a dependency. Each call gives an `array.array('d')` with one result for each element.
"""

from __future__ import annotations

import array
import ctypes
from collections.abc import Sequence
from itertools import starmap
from typing import Any

from . import _native as _n
from ._core import _fn, _module_settings
from ._settings import Settings

Floats = Sequence[float] | array.array[float] | memoryview[int]


def _doubles(values: Any, name: str) -> array.array[float]:
    """A float64 array from a list or from any object with the buffer protocol."""
    if isinstance(values, array.array) and values.typecode == "d":
        return values
    try:
        view = memoryview(values)
    except TypeError:
        return array.array("d", map(float, values))
    with view:
        if view.ndim != 1:
            raise ValueError(f"{name}: the buffer must have one dimension")
        if view.format in ("d", "=d", "<d"):
            return array.array("d", view.tobytes())
        return array.array("d", map(float, view.tolist()))


def _run(cname: str, names: tuple[str, ...], columns: tuple[Any, ...], settings: Settings | None, uses_settings: bool) -> array.array[float]:
    cols = list(starmap(_doubles, zip(columns, names, strict=False)))
    length = len(cols[0])
    if any(len(c) != length for c in cols):
        raise ValueError("the arguments " + ", ".join(names) + " must have the same length")
    out = array.array("d", bytes(8 * length))
    ptr = ctypes.POINTER(ctypes.c_double)
    fn = _fn(cname)
    fn.argtypes = ([ctypes.c_void_p] if uses_settings else []) + [ptr] * len(cols) + [
        ctypes.c_size_t, ptr, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(ctypes.c_int32),
        ctypes.POINTER(_n.Detail)]
    first_index, first_status, detail = ctypes.c_size_t(0), ctypes.c_int32(0), _n.Detail()

    def address(a: array.array[float]) -> Any:
        return ctypes.cast(a.buffer_info()[0], ptr)

    lead = [(settings if settings is not None else _module_settings())._addr] if uses_settings else []
    status = fn(*lead, *[address(c) for c in cols], length, address(out), length, ctypes.byref(first_index),
                ctypes.byref(first_status), ctypes.byref(detail))
    _n.check(status, detail)
    return out


def octahedral_shear_stress_batch(s1_pa: Floats, s2_pa: Floats, s3_pa: Floats) -> array.array[float]:
    """Octahedral shear stress (Pa) of each element; the arguments are principal stresses in Pa."""
    return _run("octahedral_shear_stress_batch", ("s1_pa", "s2_pa", "s3_pa"), (s1_pa, s2_pa, s3_pa), None, False)


def tresca_stress_batch(s1_pa: Floats, s2_pa: Floats, s3_pa: Floats) -> array.array[float]:
    """Tresca stress (Pa) of each element; the arguments are principal stresses in Pa."""
    return _run("tresca_stress_batch", ("s1_pa", "s2_pa", "s3_pa"), (s1_pa, s2_pa, s3_pa), None, False)


def helical_spring_stress_batch(force_n: Floats, d_mean_m: Floats, d_m: Floats) -> array.array[float]:
    """Shear stress (Pa) of a helical spring for each element; force in N, diameters in m."""
    return _run("helical_spring_stress_batch", ("force_n", "d_mean_m", "d_m"), (force_n, d_mean_m, d_m), None, False)


def helical_spring_rate_batch(g_pa: Floats, d_m: Floats, d_mean_m: Floats, na: Floats) -> array.array[float]:
    """Spring rate (N/m) for each element; shear modulus in Pa, diameters in m, `na` active coils."""
    return _run("helical_spring_rate_batch", ("g_pa", "d_m", "d_mean_m", "na"), (g_pa, d_m, d_mean_m, na), None, False)


def bolt_torque_batch(k: Floats, d_m: Floats, force_n: Floats) -> array.array[float]:
    """Bolt tightening torque (N m) for each element; `k` is the nut factor, `d_m` in m, force in N."""
    return _run("bolt_torque_batch", ("k", "d_m", "force_n"), (k, d_m, force_n), None, False)


def gear_tooth_bending_stress_batch(wt_n: Floats, b_m: Floats, m_m: Floats, y: Floats, k: Floats) -> array.array[float]:
    """Gear tooth bending stress (Pa) for each element; load in N, width and module in m, `y` and `k` plain numbers."""
    return _run("gear_tooth_bending_stress_batch", ("wt_n", "b_m", "m_m", "y", "k"), (wt_n, b_m, m_m, y, k), None, False)


def endurance_limit_estimate_batch(sut_pa: Floats, *, settings: Settings | None = None) -> array.array[float]:
    """Endurance limit estimate (Pa) of a test bar for each element; `sut_pa` in Pa. Uses `settings=` or the module settings."""
    return _run("endurance_limit_estimate_batch", ("sut_pa",), (sut_pa,), settings, True)


__all__ = [
    "bolt_torque_batch",
    "endurance_limit_estimate_batch",
    "gear_tooth_bending_stress_batch",
    "helical_spring_rate_batch",
    "helical_spring_stress_batch",
    "octahedral_shear_stress_batch",
    "tresca_stress_batch",
]
