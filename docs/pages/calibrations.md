# Calibration sets

This library ships two calibration sets, both from NASA RP-1123 (Design of Power-Transmitting Shafts, 1984).

A calibration set holds the fitted coefficients of one relation from one paper, with a key, the scatter of the
relation (in dex; 0 when the paper gives none), the range of the fit and the citation. The rule: a set is shipped
only when the source was read and the reading is equal to the planner record. When two papers give different
numbers for one quantity, each is a named set; the documentation says which paper each set follows and does not say
which one is right. You can make a set of your own with a struct expression or change a copy of a named set.

## `size_factor`: `nasa_rp1123` (default)

Source: equations 21 and 22 of NASA RP-1123. Sample: polished steel specimens up to 50 mm, and a few tests at 150 mm
and 216 mm. Valid range: diameter above 0 up to 250 mm (the set has no lower limit). Fields: `reference_diameter` (7.6 mm),
`exponent` (-0.068), `boundary` (50 mm), `large_coefficient` (1.85, diameter in mm), `large_exponent` (-0.19). The
source gives no scatter, so `scatter` is 0 and a budget has no scatter term. The text prints the reference diameter
as 0.76 with the unit mm, and the figure prints 0.76 for cm units and 0.3 for inches; the set uses 7.6 mm (0.76 cm).
The coefficients are exact (standard deviation 0). To give them a standard deviation, copy the set and use
`Settings::set("size_factor.exponent_sd", ...)`. The library treats the coefficients as independent.

## `endurance_limit`: `nasa_rp1123_endurance` (default)

Source: equation 20 of NASA RP-1123, a rule of thumb for steel: `Se' = 0.5 Sut` up to 1400 MPa and 700 MPa above.
Fields: `ratio`, `sut_limit` (Pa), `cap` (Pa). No scatter is given (`scatter` is 0) and no range of the fit is printed.

## Contact, bolts and springs

This part has no calibration set: each formula is a definition or a derivation. The cone half angle of the clamped members is a setting
(`cone_half_angle`, see `settings.md`), a choice and not a fit.

The module `drive` ships no calibration set. Its two bearing exponents are settings (see `settings.md`).

In C#, `Machdesign.Calibrations()` gives the keys of these sets with their citations; a call that takes a set has the argument `setKey` (see `csharp/README.md`).
In Excel the calibration sets are the same; a set is chosen with `SETTINGS_FROM_YAML` (see `excel/README.md`).

The Python, JavaScript and Java packages read the same calibration sets and settings; see `java/README.md` for Java.
The Perl package reads the same sets: a function with the argument `set_key` takes the key as a text, and `set_named` selects a set in a settings object; see `perl/README.md`.
In Fortran, a calibration set is a text argument (for example `size_factor('nasa_rp1123', diameter_m, kb)`) or a call of `settings_set_named`; see `fortran/README.md`.

In MATLAB and GNU Octave, `ricemath.machdesign.calibrations()` gives the keys of these sets with their citations, and a function that takes a calibration set has the argument `set_key`. See `matlab/README.md`.

The Excel add-in (`excel-xll/`) uses the same sets; a settings text selects a set in the same way as in the other languages.

Ada: the spring, contact, bolt, joint, stress, drive, fracture and fatigue functions (plain forms, and the `_with` forms that take a `Settings_Record`) are in `ada/` (see `ada/README.md`). The Ada package `Ricemath_Machdesign.Settings` reads settings from a text, a file and the variables `RICEMATH_MACHDESIGN_*`, and writes them as YAML. Uncertain numbers: the `_u` and `_propagate` forms of the spring, bolt, stress, fatigue and fracture functions are in the Ada package `Ricemath_Machdesign.Forms`; the forms of the drive and joint functions are not in the Ada library yet.

In Go, the functions `EnduranceLimitEstimate` and `SizeFactor` use the calibration sets `nasa_rp1123_endurance` and `nasa_rp1123` (`EnduranceLimitByKey` and `SizeFactorByKey`); the `Settings` record holds the names of the sets. The other ported modules (spring, contact, bolt, stress, drive, fracture, joint) use no set. See `go/README.md`.

In COBOL, a calibration set is a text argument with its length (for example `rm_machdesign_size_factor` with `"nasa_rp1123"`) or a call of `rm_machdesign_settings_set_named`; see `cobol/README.md`.
