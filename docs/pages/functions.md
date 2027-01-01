# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

## In plain words

This library helps you check how machine parts carry loads and how long they may last under [repeated loads (fatigue)](https://en.wikipedia.org/wiki/Fatigue_(material)). It calculates [force per area (stress)](https://en.wikipedia.org/wiki/Stress_(mechanics)), sizes and [uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty) for parts and joints.

**What you can do with it:**

- Check a <abbr title="A load that stays constant during the check.">steady load</abbr> with [`von_mises_safety_factor`](#von_mises_safety_factor).
- Estimate life under repeated loads with [`basquin_cycles`](#basquin_cycles).
- Find [pressure](https://en.wikipedia.org/wiki/Pressure) where curved parts touch with [`hertz_sphere_contact`](#hertz_sphere_contact).
- Check how a [bolt](https://en.wikipedia.org/wiki/Bolted_joint) shares a load with [`bolted_joint`](#bolted_joint).
- Size a [shaft](https://en.wikipedia.org/wiki/Shaft_(mechanical_component)) with [`shaft_diameter_de_goodman`](#shaft_diameter_de_goodman).
- Estimate how long a [crack](https://en.wikipedia.org/wiki/Fracture_mechanics) grows with [`paris_cycles`](#paris_cycles).
- Check a tight shaft and hub ([interference fit](https://en.wikipedia.org/wiki/Interference_fit)) with [`interference_fit_pressure`](#interference_fit_pressure).
- Check a [coiled spring](https://en.wikipedia.org/wiki/Coil_spring) with [`helical_spring_stress`](#helical_spring_stress).

**Who uses it:**

- Mechanical engineers check whether a shaft can carry [bending](https://en.wikipedia.org/wiki/Bending) and [twisting loads](https://en.wikipedia.org/wiki/Torsion_(mechanics)).
- Maintenance engineers estimate growth of an observed crack between inspections.
- Product designers check bolt loads and spring sizes in an assembly.
- Engineering teachers compare failure checks for the same part and load.

**Main topics:**

- [Stress](https://en.wikipedia.org/wiki/Stress_(mechanics)): describe internal loads before a failure check.
- [Fatigue](https://en.wikipedia.org/wiki/Fatigue_(material)): check parts that carry repeated loads.
- [Contact mechanics](https://en.wikipedia.org/wiki/Contact_mechanics): find pressure where curved surfaces touch.
- [Bolted joint](https://en.wikipedia.org/wiki/Bolted_joint): find how fasteners and clamped parts share an applied load.
- [Spring](https://en.wikipedia.org/wiki/Spring_(device)): check the load, movement and vibration of a coiled spring.
- [Shaft](https://en.wikipedia.org/wiki/Shaft_(mechanical_component)), [gear](https://en.wikipedia.org/wiki/Gear) and [bearing](https://en.wikipedia.org/wiki/Bearing_(mechanical)): check parts that transmit or support rotation.
- [Fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics): check a known crack and its growth.
- [Machine element](https://en.wikipedia.org/wiki/Machine_element): check curved beams, tight fits, welds, screws and clutches.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): carry input uncertainty into a calculated result.

## Words to know

These links explain words; they are reading aids rather than formula sources.

- [Stress](https://en.wikipedia.org/wiki/Stress_(mechanics)) is internal force divided by area.
- [Normal stress](https://en.wikipedia.org/wiki/Stress_(mechanics)) acts across a surface at a right angle.
- [Tension](https://en.wikipedia.org/wiki/Tension_(physics)) pulls a part apart.
- [Compression](https://en.wikipedia.org/wiki/Compression_(physics)) pushes a part together.
- [Shear stress](https://en.wikipedia.org/wiki/Shear_stress) acts along a surface.
- [Plane stress](https://en.wikipedia.org/wiki/Plane_stress) describes a state with no stress components out of one plane.
- [Stress transformation](https://en.wikipedia.org/wiki/Stress_(mechanics)) expresses the same stress state along different axes.
- [Stress tensor](https://en.wikipedia.org/wiki/Cauchy_stress_tensor) collects the normal and shear stresses along the coordinate axes.
- [Principal stresses](https://en.wikipedia.org/wiki/Cauchy_stress_tensor) are the normal stresses along directions with no shear stress.
- [Stress invariants](https://en.wikipedia.org/wiki/Cauchy_stress_tensor) are combinations that stay unchanged when the axes turn.
- [Mohr circle](https://en.wikipedia.org/wiki/Mohr%27s_circle) draws the normal and shear stresses on differently oriented planes.
- [Octahedral shear stress](https://en.wikipedia.org/wiki/Cauchy_stress_tensor) is shear stress on a plane equally inclined to the principal directions.
- [Hydrostatic stress](https://en.wikipedia.org/wiki/Cauchy_stress_tensor) is the mean of the principal stresses.
- [Equivalent stress](https://en.wikipedia.org/wiki/Von_Mises_yield_criterion) combines a stress state into one value for a failure check.
- [Static failure criterion](https://en.wikipedia.org/wiki/Failure_theory_(material_science)) is a rule for comparing a steady stress state with material strength.
- [Safety factor](https://en.wikipedia.org/wiki/Factor_of_safety) measures the margin to the failure boundary of the chosen rule.
- [Yield strength](https://en.wikipedia.org/wiki/Yield_(engineering)) marks the stress at which permanent deformation begins.
- [Tensile strength](https://en.wikipedia.org/wiki/Ultimate_tensile_strength) is the largest tensile stress a material carries in a tensile test.
- [Ductility](https://en.wikipedia.org/wiki/Ductility) is a material's ability to deform permanently before breaking.
- [Creep](https://en.wikipedia.org/wiki/Creep_(deformation)) is slow permanent deformation under a sustained load.
- [Fatigue](https://en.wikipedia.org/wiki/Fatigue_(material)) is damage caused by repeated loads.
- [Load cycle](https://en.wikipedia.org/wiki/Fatigue_(material)) is one repetition of a changing load.
- [Alternating stress](https://en.wikipedia.org/wiki/Fatigue_(material)) is half the difference between the highest and lowest stress in a cycle.
- [Mean stress](https://en.wikipedia.org/wiki/Fatigue_(material)) is the average of the highest and lowest stress in a cycle.
- [Fully reversed stress](https://en.wikipedia.org/wiki/Fatigue_(material)) alternates between equal tension and compression.
- [Endurance limit](https://en.wikipedia.org/wiki/Fatigue_limit) is a stress threshold used to describe long fatigue life for materials that have such a threshold.
- [Basquin line](https://en.wikipedia.org/wiki/Fatigue_(material)) relates stress amplitude to life by a power law.
- [Marin factors](https://en.wikipedia.org/wiki/Fatigue_limit) adjust a test specimen's endurance limit for the part and its conditions.
- [Size factor](https://en.wikipedia.org/wiki/Fatigue_limit) adjusts fatigue strength for part size.
- [Surface factor](https://en.wikipedia.org/wiki/Fatigue_limit) adjusts fatigue strength for surface finish.
- [Cumulative damage](https://en.wikipedia.org/wiki/Fatigue_(material)) adds the damage contributions of different load blocks.
- [Contact pressure](https://en.wikipedia.org/wiki/Contact_mechanics) is force per area where surfaces touch.
- [Hertz contact](https://en.wikipedia.org/wiki/Contact_mechanics) models the elastic contact of curved surfaces.
- [Elastic modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) measures resistance to stretching within the elastic range.
- [Shear modulus](https://en.wikipedia.org/wiki/Shear_modulus) measures resistance to elastic shear deformation.
- [Poisson ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio) relates sideways strain to strain along an applied load.
- [Stiffness](https://en.wikipedia.org/wiki/Stiffness) is force per unit movement.
- [Preload](https://en.wikipedia.org/wiki/Bolted_joint) is the initial bolt tension created when a joint is tightened.
- [Joint constant](https://en.wikipedia.org/wiki/Bolted_joint) is the fraction of an external separating load added to bolt tension in the stiffness model.
- [Proof strength](https://en.wikipedia.org/wiki/Bolted_joint) is the specified stress a bolt must withstand without unacceptable permanent extension.
- [Separation](https://en.wikipedia.org/wiki/Bolted_joint) occurs when the clamped faces lose their compressive contact load.
- [Torque](https://en.wikipedia.org/wiki/Torque) is the turning effect of a force.
- [Helical spring](https://en.wikipedia.org/wiki/Coil_spring) is a spring made from wire wound into a coil.
- [Spring rate](https://en.wikipedia.org/wiki/Hooke%27s_law) is the change in force per unit spring movement.
- [Active coils](https://en.wikipedia.org/wiki/Coil_spring) are the turns that contribute to spring movement.
- [Solid length](https://en.wikipedia.org/wiki/Coil_spring) is the spring length when its turns touch.
- [Surge frequency](https://en.wikipedia.org/wiki/Coil_spring) describes vibration along a spring.
- [Natural frequency](https://en.wikipedia.org/wiki/Natural_frequency) is a frequency at which a system vibrates freely.
- [Bending moment](https://en.wikipedia.org/wiki/Bending_moment) is the turning load that bends a part.
- [Torsion](https://en.wikipedia.org/wiki/Torsion_(mechanics)) twists a part about its length.
- [Distortion energy](https://en.wikipedia.org/wiki/Von_Mises_yield_criterion) is elastic energy associated with a change of shape.
- [Spur gear](https://en.wikipedia.org/wiki/Gear) has straight teeth parallel to its axis.
- [Gear module](https://en.wikipedia.org/wiki/Gear) is pitch diameter divided by tooth count.
- [Pressure angle](https://en.wikipedia.org/wiki/Pressure_angle) describes the direction of force transmitted between gear teeth.
- [Rolling bearing](https://en.wikipedia.org/wiki/Rolling-element_bearing) supports motion with balls or rollers between surfaces.
- [Radial load](https://en.wikipedia.org/wiki/Bearing_(mechanical)) acts across the bearing axis.
- [Axial load](https://en.wikipedia.org/wiki/Bearing_(mechanical)) acts along the bearing axis.
- [Equivalent bearing load](https://en.wikipedia.org/wiki/Rolling-element_bearing) replaces combined loads with one load for a life calculation.
- [Rating life](https://en.wikipedia.org/wiki/Rolling-element_bearing) expresses bearing life at a stated survival fraction.
- [Notch](https://en.wikipedia.org/wiki/Stress_concentration) is a local shape change that can raise stress.
- [Stress concentration factor](https://en.wikipedia.org/wiki/Stress_concentration) compares a local stress peak with nominal stress.
- [Notch sensitivity](https://en.wikipedia.org/wiki/Fatigue_(material)) describes how much a stress concentration reduces fatigue strength.
- [Stress intensity factor](https://en.wikipedia.org/wiki/Stress_intensity_factor) measures the strength of the stress field near a crack tip.
- [Mode I](https://en.wikipedia.org/wiki/Fracture_mechanics) opens the two faces of a crack apart.
- [Fracture toughness](https://en.wikipedia.org/wiki/Fracture_toughness) measures resistance to crack extension.
- [Paris law](https://en.wikipedia.org/wiki/Paris%27_law) relates crack growth per cycle to the change in stress intensity.
- [Geometry factor](https://en.wikipedia.org/wiki/Stress_intensity_factor) adjusts crack stress intensity for the shape and loading of a part.
- [Multiaxial fatigue](https://en.wikipedia.org/wiki/Fatigue_(material)) involves repeated stresses in several directions.
- [Curved beam](https://en.wikipedia.org/wiki/Bending) is a beam whose centre line is curved before loading.
- [Neutral axis](https://en.wikipedia.org/wiki/Neutral_axis) is the line in a bent section where longitudinal bending strain vanishes.
- [Neutral radius](https://en.wikipedia.org/wiki/Neutral_axis) locates the neutral axis of a curved beam relative to its centre of curvature.
- [Centroid](https://en.wikipedia.org/wiki/Centroid) is the geometric centre of an area or a group of areas.
- [Second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area) measures how an area's position affects its resistance to bending.
- [Interference fit](https://en.wikipedia.org/wiki/Interference_fit) joins parts whose unloaded sizes overlap.
- [Radial interference](https://en.wikipedia.org/wiki/Interference_fit) is that size overlap measured in the radius direction.
- [Fillet weld](https://en.wikipedia.org/wiki/Fillet_weld) joins surfaces with a weld whose section is roughly triangular.
- [Weld throat](https://en.wikipedia.org/wiki/Fillet_weld) is the shortest distance through a fillet weld from its root to its face.
- [Power screw](https://en.wikipedia.org/wiki/Leadscrew) converts rotation into linear motion and force.
- [Lead](https://en.wikipedia.org/wiki/Lead_(engineering)) is the distance a screw advances in one turn.
- [Friction coefficient](https://en.wikipedia.org/wiki/Friction) relates friction force to the force pressing surfaces together.
- [Self-locking](https://en.wikipedia.org/wiki/Leadscrew) means an axial load cannot drive the screw backwards in the model.
- [Clutch](https://en.wikipedia.org/wiki/Clutch) transmits torque through contacting surfaces.
- [Uniform wear](https://en.wikipedia.org/wiki/Clutch) assumes the same wear rate across a clutch face.
- [Uniform pressure](https://en.wikipedia.org/wiki/Pressure) assumes pressure does not vary across the loaded area.
- [Efficiency](https://en.wikipedia.org/wiki/Mechanical_efficiency) is useful output work divided by input work.
- [SI](https://en.wikipedia.org/wiki/International_System_of_Units) is the system of units used for the library's physical quantities.
- [Radian](https://en.wikipedia.org/wiki/Radian) measures an angle as arc length divided by radius.
- [Uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty) describes the spread associated with a measured or calculated value.
- [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) expresses the size of that spread in the value's own units.
- [Correlation](https://en.wikipedia.org/wiki/Correlation) describes how input variations move together.
- [Gradient](https://en.wikipedia.org/wiki/Gradient) lists how the output changes with each input.
- [Calibration](https://en.wikipedia.org/wiki/Calibration) relates a model or measurement to reference data.
- [Coefficient](https://en.wikipedia.org/wiki/Coefficient) is a multiplying value in a formula.
- [Scatter](https://en.wikipedia.org/wiki/Statistical_dispersion) describes spread left around a fitted relation.
- [Logarithm](https://en.wikipedia.org/wiki/Logarithm) expresses a number as a power of a chosen base.
- [Dex](https://en.wikipedia.org/wiki/Dex_(unit)) measures a difference in base-ten logarithms.
- [Fraction](https://en.wikipedia.org/wiki/Fraction) expresses a number as one integer divided by another.
- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) stores numbers with a finite number of significant digits.
- [Batch processing](https://en.wikipedia.org/wiki/Batch_processing) applies one operation to a collection of inputs.
- [Finite element model](https://en.wikipedia.org/wiki/Finite_element_method) divides a body into small regions to estimate its response.

- [Steady load](https://en.wikipedia.org/wiki/Statics) stays constant during the check.
- [Pressure](https://en.wikipedia.org/wiki/Pressure) is normal force divided by the area on which it acts.
- [Elastic deformation](https://en.wikipedia.org/wiki/Elasticity_(physics)) disappears when the load is removed.
- [Plastic deformation](https://en.wikipedia.org/wiki/Plasticity_(physics)) remains after the load is removed.
- [Bending](https://en.wikipedia.org/wiki/Bending) curves a part under a transverse load or moment.
- [Von Mises criterion](https://en.wikipedia.org/wiki/Von_Mises_yield_criterion) checks yielding with a stress measure based on change of shape.
- [Tresca criterion](https://en.wikipedia.org/wiki/Yield_surface) checks yielding with the largest difference between principal stresses.
- [Maximum-normal-stress criterion](https://en.wikipedia.org/wiki/Failure_theory_(material_science)) checks the largest tensile and compressive principal stresses against strength limits.
- [Coulomb–Mohr criterion](https://en.wikipedia.org/wiki/Failure_theory_(material_science)) uses different tensile and compressive strengths to form a failure boundary.
- [Modified Mohr criterion](https://en.wikipedia.org/wiki/Failure_theory_(material_science)) changes that boundary for combined tension and compression.
- [Modified Goodman criterion](https://en.wikipedia.org/wiki/Goodman_relation) checks alternating and mean stress with a straight-line boundary ending at tensile strength.
- [Soderberg criterion](https://en.wikipedia.org/wiki/Fatigue_(material)) uses a straight-line fatigue boundary ending at yield strength.
- [Gerber criterion](https://en.wikipedia.org/wiki/Fatigue_(material)) uses a curved fatigue boundary ending at tensile strength.
- [Elliptic criterion](https://en.wikipedia.org/wiki/Fatigue_(material)) uses an elliptical fatigue boundary ending at yield strength.
- [Langer first-cycle check](https://en.wikipedia.org/wiki/Yield_(engineering)) compares the first cycle's combined stress with yield strength.
- [Sines criterion](https://en.wikipedia.org/wiki/Fatigue_(material)) combines alternating octahedral shear stress with mean hydrostatic stress for a fatigue check.
- [Crossland criterion](https://en.wikipedia.org/wiki/Fatigue_(material)) combines an alternating shear measure with maximum hydrostatic stress for a fatigue check.
- [Stress ratio](https://en.wikipedia.org/wiki/Fatigue_(material)) is the minimum stress divided by the maximum stress in a cycle.
- [Collar](https://en.wikipedia.org/wiki/Leadscrew) is the bearing surface that carries axial force while a screw turns.
- [Thread](https://en.wikipedia.org/wiki/Screw_thread) is the helical ridge that transfers force between a screw and its mating part.
- [Separation factor](https://en.wikipedia.org/wiki/Bolted_joint) expresses the load margin before a clamped joint opens in the model.
- [Proof factor](https://en.wikipedia.org/wiki/Bolted_joint) compares bolt proof strength with the calculated bolt stress.
- [Load factor](https://en.wikipedia.org/wiki/Bolted_joint) expresses the external-load margin before the bolt reaches proof strength in the model.
- [Critical speed](https://en.wikipedia.org/wiki/Critical_speed) is a rotation speed at which excitation meets a natural frequency.
- [Megapascal](https://en.wikipedia.org/wiki/Pascal_(unit)) is a pressure or stress unit equal to a million pascals.

## How the parts fit together

- **Steady stress:** call [`stress_transform_2d`](#stress_transform_2d) or [`mohr_circle_2d`](#mohr_circle_2d) for a plane; call [`principal_stresses_3d`](#principal_stresses_3d) for a full stress state, then choose a [static safety factor](#module-stress).
- **Repeated loads:** call [`endurance_limit_estimate`](#endurance_limit_estimate), [`size_factor`](#size_factor) and [`surface_factor`](#surface_factor), then pass the corrections to [`marin_endurance_limit`](#marin_endurance_limit); use its result in [`basquin_cycles`](#basquin_cycles) or a [fatigue safety factor](#module-fatigue).
- **Notched shafts:** choose [`notch_sensitivity_peterson`](#notch_sensitivity_peterson) or [`notch_sensitivity_neuber`](#notch_sensitivity_neuber), then call [`fatigue_notch_factor`](#fatigue_notch_factor); use the factors and endurance limit to [size a shaft](#shafts-gears-and-bearings), then check its safety factor.
- **Contact:** choose [`hertz_sphere_contact`](#hertz_sphere_contact) for a circular patch or [`hertz_cylinder_contact`](#hertz_cylinder_contact) for line contact; these are alternative geometry models.
- **Bolts:** call [`bolt_stiffness`](#bolt_stiffness) and [`clamped_member_stiffness`](#clamped_member_stiffness), then pass their results to [`bolted_joint`](#bolted_joint); use [`bolt_torque`](#bolt_torque) to relate a chosen preload to tightening torque.
- **Springs:** find [`helical_spring_active_coils`](#helical_spring_active_coils), then compute [`helical_spring_rate`](#helical_spring_rate) and [`helical_spring_surge_frequency`](#helical_spring_surge_frequency); check [stress and solid length](#contact-bolts-and-springs) separately.
- **Gears and bearings:** call [`elastic_coefficient`](#elastic_coefficient) before [`gear_tooth_contact_stress`](#gear_tooth_contact_stress); pass [`bearing_equivalent_radial_load`](#bearing_equivalent_radial_load) into [`bearing_l10_life`](#bearing_l10_life) or [`bearing_l10_hours`](#bearing_l10_hours).
- **Cracks:** call [`paris_c_to_si`](#paris_c_to_si) when conversion is needed, check [`critical_crack_length`](#critical_crack_length), then choose [`paris_cycles`](#paris_cycles) for a constant geometry factor or [`paris_cycles_with_geometry`](#paris_cycles_with_geometry) for a changing one.
- **Other joints:** pass a [neutral radius](#neutral_radius_rectangle) to [`curved_beam_stress`](#curved_beam_stress) after finding the centroid radius and their offset; pass [`interference_fit_pressure`](#interference_fit_pressure) into the fit stress and capacity calls; use [screw torque](#power_screw_raise_torque) before screw efficiency, and choose a [clutch model](#clutch_torque_uniform_wear) for the contact assumption.
- **Call forms:** start with plain numbers; use [measured inputs](#types) for standard deviations, or `_propagate` for correlation and gradients; use a [batch call](#module-batch) when a supported calculation must be repeated across arrays.

![Fatigue inputs feed the corrected endurance limit, which feeds life checks and shaft sizing](../images/fatigue-call-map.svg)

![Bolt and clamped-part stiffness feed the joint check; a chosen preload also feeds tightening torque](../images/bolt-call-map.svg)

This page lists the types of the library. Later tasks add the functions of machine design here.

The same functions are in C#: `csharp/README.md` lists each one with its inputs and units (the name is the Rust name in PascalCase).

## Types

- `Error`: the plain error of a function. `OutOfRange { argument }`, `NotFinite { argument }`, `BadSetting { key }`.
- `Measured<f64>`: a value and a standard deviation (`new`, `exact`, `value`, `std_dev`). A standard deviation of 0 is an exact number.

See the guide [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).
- `Uncertain<f64>`: a result with `value`, `std_dev` and an optional `Warning`.
- `Warning`, `WarningKind` (`NearLimit`, `OutsideCalibration`).
- `Unavailable` and `Field<T>`: one output of a function that cannot be given at this point.
- `UncertainError`: `BadStdDev`, `BadCorrelation`, `Unavailable`, `Plain`.
- `Propagated<f64, N>`: the result of a `_propagate` form with its gradient.
- `Budget<f64>`: the parts `from_inputs`, `from_settings`, `scatter` and their `total`.
- `linear_from_log10` and `log10_from_linear`: change between a value in log10 (with a standard deviation in dex) and a linear value.
- `Settings`, `Constants`, `SettingInfo`, `named_set_value`, `ConfigError`, `ConfigErrorKind`: see `settings.md`.

```rust
use ricemath_machdesign::{linear_from_log10, Measured};
let (value, lower, upper) = linear_from_log10(Measured::new(2.0, 0.30103).unwrap());
assert!((value - 100.0).abs() < 1e-9 && lower < value && value < upper);
```

The units are SI. The C library and the packages for Python, JavaScript, Java and Perl have these functions with the same names (in `camelCase` for Java and JavaScript; see `java/README.md`). The Excel add-in (`excel-xll/`) gives these functions as `MACHDESIGN_<NAME>` and `MACHDESIGN_<NAME>_U`; see `excel-xll/README.md`. A function has the forms `name`, `name_with`, `name_u`, `name_propagate` and, for a calibrated estimate, `name_budget`.

**How it fits:** Use the plain forms first, then add measured inputs as described in [uncertainty propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). The [batch forms](#module-batch) repeat supported plain calls across arrays.

### `linear_from_log10`

**How it fits:** Use this to convert a logarithmic result and its spread back to linear units; use [`log10_from_linear`](#log10_from_linear) for the reverse direction. For background, see [uncertainty propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

### `log10_from_linear`

**How it fits:** Use this before a calculation that needs logarithmic inputs; use [`linear_from_log10`](#linear_from_log10) to return to linear units. For background, see [uncertainty propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

### `named_set_value`

**How it fits:** Use this to inspect a coefficient from a named set before a [fatigue calculation](#module-fatigue); [settings](settings.md) describe how to choose sets for calls. For background, see [calibration](https://en.wikipedia.org/wiki/Calibration).

## Module `exact`

- `exact::fraction(num, den) -> Option<f64>`: the `f64` nearest to `num/den`; `None` when `den` is below 1 or a part is above 2^53 in size.

**How it fits:** Use [fractions](https://en.wikipedia.org/wiki/Fraction) when an input is exact. Pass the resulting value to a [plain call](#module-stress) or wrap it as an [exact measured input](#types).

### `exact::fraction`

**How it fits:** Check that the conversion succeeded before passing the value to a [plain call](#module-stress); an exact [measured input](#types) has no input standard deviation. For background, see [fractions](https://en.wikipedia.org/wiki/Fraction).

## Module `stress`

This module turns a stress state into principal stresses and checks it against a static failure criterion. Design
engineers and students use it to find the safety factor of a part under a steady load. Units are SI (Pa, rad); a
tension is positive.

Functions (each has the plain call first, then `_u` with a standard deviation; a function with one output also
has `_propagate` with correlation and the gradient):

- `stress_transform_2d`, `mohr_circle_2d`: plane stress. Result types `Transform2D` and `MohrCircle2D`.
- `stress_invariants_3d`, `principal_stresses_3d`: from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
- `octahedral_shear_stress`, `von_mises_stress`, `tresca_stress` (the three stresses in any order).
- `von_mises_safety_factor`, `tresca_safety_factor`, `max_normal_stress_safety_factor`, `coulomb_mohr_safety_factor`,
  `modified_mohr_safety_factor` (the last needs `suc >= sut`). A stress of 0 gives `SafetyFactor::NoLoad`; the `_u` form gives `Unavailable` ("no load").

At a place where two parts of a criterion meet, a `_propagate` form uses the derivative of the part that the
function used, and the result has the warning `near_limit` when the place is within 2 standard deviations.

Worked example (a bracket with sx = 80 MPa, sy = -20 MPa, sz = 30 MPa, txy = 25 MPa, tyz = -10 MPa, tzx = 15 MPa,
each with 1 % standard deviation, and Sy = 350 MPa):

```rust
use ricemath_machdesign::stress::*;
use ricemath_machdesign::Measured;
let m = |x: f64| Measured::new(x * 1e6, 0.01 * x.abs() * 1e6).unwrap();
let t = StressTensor3D { xx: m(80.0), yy: m(-20.0), zz: m(30.0), xy: m(25.0), yz: m(-10.0), zx: m(15.0) };
let n = von_mises_safety_factor_u(&t, Measured::exact(350e6)).unwrap();
assert!((n.value - 3.44).abs() < 0.01);
println!("n = {n}");
```

The safety factor is about 3.44 with a standard deviation of about 0.03.

When not to use this: a part with a notch or crack, a material that creeps, or a load that changes with time (see the modules fatigue and fracture).

**How it fits:** Start with [`principal_stresses_3d`](#principal_stresses_3d) when you need principal stresses. Choose a [failure criterion](https://en.wikipedia.org/wiki/Failure_theory_(material_science)) for the material, or move to [fatigue](#module-fatigue) when loads repeat.

### `stress_transform_2d`

**How it fits:** Use this to express a plane stress state along rotated axes; [`mohr_circle_2d`](#mohr_circle_2d) describes the same plane stress transformation geometrically. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `mohr_circle_2d`

**How it fits:** Use this for a [Mohr circle](https://en.wikipedia.org/wiki/Mohr%27s_circle); use [`stress_transform_2d`](#stress_transform_2d) when you need stresses at a chosen angle.

### `stress_invariants_3d`

**How it fits:** Use this to describe a tensor without choosing axes; [`principal_stresses_3d`](#principal_stresses_3d) gives its principal values for the failure checks. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `principal_stresses_3d`

**How it fits:** Pass its principal values to [`von_mises_stress`](#von_mises_stress), [`tresca_stress`](#tresca_stress) or [`octahedral_shear_stress`](#octahedral_shear_stress). For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `octahedral_shear_stress`

**How it fits:** Use principal stresses from [`principal_stresses_3d`](#principal_stresses_3d); the alternating form of this quantity is an input to [`sines_criterion`](#sines_criterion). For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `von_mises_stress`

**How it fits:** Use principal stresses from [`principal_stresses_3d`](#principal_stresses_3d) for the [distortion-energy criterion](https://en.wikipedia.org/wiki/Von_Mises_yield_criterion); use [`von_mises_safety_factor`](#von_mises_safety_factor) for a direct strength comparison.

### `tresca_stress`

**How it fits:** Use principal stresses from [`principal_stresses_3d`](#principal_stresses_3d) for a maximum-shear check; use [`tresca_safety_factor`](#tresca_safety_factor) for its strength margin. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `von_mises_safety_factor`

**How it fits:** Use this for a [distortion-energy yield check](https://en.wikipedia.org/wiki/Von_Mises_yield_criterion) directly from the tensor; [`tresca_safety_factor`](#tresca_safety_factor) supplies an alternative yield criterion.

### `tresca_safety_factor`

**How it fits:** Use this for the maximum-shear yield check; compare with [`von_mises_safety_factor`](#von_mises_safety_factor) when assessing the effect of the chosen criterion. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `max_normal_stress_safety_factor`

**How it fits:** Use this for a maximum-normal-stress criterion; [`coulomb_mohr_safety_factor`](#coulomb_mohr_safety_factor) and [`modified_mohr_safety_factor`](#modified_mohr_safety_factor) provide other brittle-material checks. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `coulomb_mohr_safety_factor`

**How it fits:** Use this when the selected failure model distinguishes tensile and compressive strengths; [`modified_mohr_safety_factor`](#modified_mohr_safety_factor) uses another failure boundary. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

### `modified_mohr_safety_factor`

**How it fits:** Use this as an alternative to [`coulomb_mohr_safety_factor`](#coulomb_mohr_safety_factor) when its strength ordering and failure model fit the supplied data. For background, see [static failure criteria](https://en.wikipedia.org/wiki/Failure_theory_(material_science)).

## Module `fatigue`

This module estimates the endurance limit of a steel part, the life on the Basquin line between 10^3 and 10^6 cycles,
and the safety factor against fatigue for a load with an alternating and a mean stress. Machine designers use it for
shafts and other parts under repeated load. Units are SI (Pa, m); `sa` is the alternating stress, `sm` the mean stress,
`se` the corrected endurance limit.

Each function has the plain call first, then `_u` (standard deviation) and `_propagate` (correlation and gradient).
`endurance_limit_estimate` also has `_with` (settings). `size_factor` takes its calibration set as the first argument of
the `_u` and `_propagate` forms and has no `_with` form. Each page of the source is cited in `spec/functions/*.yaml`.

- `endurance_limit_estimate(sut)`: `Se'` = 0.5 Sut up to 1400 MPa, else 700 MPa (set `nasa_rp1123_endurance`).
- `size_factor(&set, diameter)`: `kb` for 0 to 250 mm (set `nasa_rp1123`).
- `surface_factor(sut, a, b)`: `a (Sut in MPa)^b`, at most 1. `a` and `b` have no default.
- `marin_endurance_limit(se_prime, &MarinFactors)`: the product of the factors that are `Some`; the result lists them in `used` (names in `MARIN_NAMES`). Each factor is above 0 and at most 1.5.
- `basquin_strength(cycles, sut, se, f)` and `basquin_cycles(sa_reversed, sut, se, f)`: the line `S = a N^b` for 10^3 to 10^6 cycles; `f` (0.5 to 1) has no default. A stress below `se` gives `Life::NoFailureExpected` (the `_u` form gives `Unavailable`).
- `modified_goodman`, `soderberg`, `gerber`, `elliptic` (`sa, sm, se, sut or sy`) and `langer_first_cycle(sa, sm, sy)`. A mean stress below 0 gets no credit (`sm` is taken as 0); Langer uses `|sm|`. No stress gives `SafetyFactor::NoLoad`.
- `palmgren_miner_damage(applied, to_failure)` (and `_u`): `sum n_i/N_i`; the limit on the damage is the choice of the caller.

Worked example (a shaft of 20 mm, Sut = 600 MPa with 2 % standard deviation, sa = 100 MPa, sm = 150 MPa, Sy = 450 MPa):

```rust
use ricemath_machdesign::fatigue::*;
use ricemath_machdesign::settings::SizeFactor;
use ricemath_machdesign::{Measured, Settings};
let sut = Measured::new(600e6, 12e6).unwrap();
let se_prime = endurance_limit_estimate_u(&Settings::DEFAULT, sut).unwrap();
let kb = size_factor_u(&SizeFactor::NASA_RP1123, Measured::exact(0.02)).unwrap();
let se = se_prime.value * kb.value;
let n = gerber_u(Measured::exact(100e6), Measured::exact(150e6), Measured::exact(se), sut).unwrap();
assert!((n.value - 2.06).abs() < 0.01 && (n.std_dev - 0.017).abs() < 0.002);
println!("Gerber n = {n}");
```

The Gerber safety factor is about 2.06 and its standard deviation is about 0.017 (the endurance limit is treated as exact in the last step).

When not to use this: aluminium and other metals with no endurance limit, corrosion, or a part whose failure can hurt a person and that has no tests.

**How it fits:** Build the corrected endurance limit before a [fatigue](https://en.wikipedia.org/wiki/Fatigue_(material)) life or safety-factor call. The result also feeds the [shaft calculations](#shafts-gears-and-bearings).

### `endurance_limit_estimate`

**How it fits:** Pass this test-bar estimate to [`marin_endurance_limit`](#marin_endurance_limit) with the corrections appropriate to the part. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `size_factor`

**How it fits:** Put this correction in the factors passed to [`marin_endurance_limit`](#marin_endurance_limit), alongside [`surface_factor`](#surface_factor) when applicable. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `surface_factor`

**How it fits:** Put this correction in the factors passed to [`marin_endurance_limit`](#marin_endurance_limit); [`size_factor`](#size_factor) accounts for a different part condition. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `marin_endurance_limit`

**How it fits:** Use the estimate from [`endurance_limit_estimate`](#endurance_limit_estimate) and the chosen factors; pass the corrected limit to [`basquin_cycles`](#basquin_cycles) or [`modified_goodman`](#modified_goodman). For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `basquin_strength`

**How it fits:** Use the corrected limit from [`marin_endurance_limit`](#marin_endurance_limit) to find strength at a chosen life; [`basquin_cycles`](#basquin_cycles) solves the same relation for life. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `basquin_cycles`

**How it fits:** Use this when fully reversed stress is known; [`basquin_strength`](#basquin_strength) solves the same relation for stress at a chosen life. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `modified_goodman`

**How it fits:** Use the corrected limit from [`marin_endurance_limit`](#marin_endurance_limit) for the straight-line mean-stress check; [`gerber`](#gerber), [`soderberg`](#soderberg) and [`elliptic`](#elliptic) are alternative boundaries. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `soderberg`

**How it fits:** Use this for a straight-line fatigue boundary based on yield strength; [`modified_goodman`](#modified_goodman) uses tensile strength at its mean-stress intercept. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `gerber`

**How it fits:** Use this for a curved mean-stress boundary based on tensile strength; [`modified_goodman`](#modified_goodman) supplies a straight-line alternative. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `elliptic`

**How it fits:** Use this for an elliptic fatigue boundary based on yield strength; [`soderberg`](#soderberg) supplies a straight-line alternative with that strength. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `langer_first_cycle`

**How it fits:** Use this alongside [`modified_goodman`](#modified_goodman) or another fatigue check to examine yielding during the first load cycle. For background, see [fatigue models](https://en.wikipedia.org/wiki/Fatigue_(material)).

### `palmgren_miner_damage`

**How it fits:** Use lives from [`basquin_cycles`](#basquin_cycles), where applicable, for each load block before summing damage; the [fatigue damage rule](https://en.wikipedia.org/wiki/Fatigue_(material)) leaves the allowable total to the caller.

## Contact, bolts and springs

These modules compute the contact pressure of two curved bodies (Hertz), the stiffness and the loads of a bolted joint, and the
stress, rate, solid length and surge frequency of a helical spring. They are for a designer who needs a first check before a
finite element model. Units are SI and angles are in radians. Each function has the plain call, then `_u` (standard deviations) and
`_propagate` (correlated inputs and the gradient).

Module `contact`:
- `hertz_sphere_contact(force, e1, nu1, d1, e2, nu2, d2)`: `a`, `p_max` and `approach`. A diameter is `Some(d)`, `None` (flat) or negative (socket).
- `hertz_cylinder_contact(force, e1, nu1, d1, e2, nu2, d2, length)`: `b` and `p_max`.

Module `bolt`:
- `bolt_stiffness(ad, at, e, l_t, l_d)`: `Ad At E / (Ad l_t + At l_d)`.
- `clamped_member_stiffness(d, d_w, &[(t, e)])` and `_with(&settings, ...)`: cones that start at both ends and meet in the middle; set `cone_half_angle`. 1 to 8 layers.
- `bolted_joint(kb, km, fi, p, at, sp, n_bolts)`: joint constant, separation factor, bolt stress, proof factor and load factor. `p` is the total outside load; each bolt takes `p / n_bolts`.
- `bolt_torque(k, d, force)`: `T = K d F`; `k` has no default.

Module `spring`:
- `helical_spring_direct_shear_factor(c)`, `helical_spring_stress(force, d_mean, d)` (direct shear) and `helical_spring_stress_k(force, d_mean, d, k)` (a factor of the caller; the fitted curvature factors are a gap, see the expansion note).
- `helical_spring_rate(g, d, d_mean, na)`; `helical_spring_active_coils(end, nt)` and `helical_spring_solid_length(end, d, nt)` for `EndType`; `helical_spring_surge_frequency(hold, g, d, d_mean, na, rho)` for `EndHold`.

Worked example (steel balls of 20 mm, F = 1000 N with 1 % standard deviation; see `examples/mach_cbs.rs`):

```rust
use ricemath_machdesign::contact::hertz_sphere_contact_u;
use ricemath_machdesign::Measured;
let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
let (e, nu) = (Measured::exact(200e9), Measured::exact(0.3));
let h = hertz_sphere_contact_u(m(1000.0), e, nu, Some(m(0.02)), e, nu, Some(m(0.02))).unwrap();
// p_max = 4538 MPa with a standard deviation of 26 MPa
```

When not to use this: a joint with a soft gasket or a joint that slips, plastic contact, and springs that buckle or work hot.

**How it fits:** Choose the geometry before a [Hertz contact](https://en.wikipedia.org/wiki/Contact_mechanics) call. For bolts, compute the two stiffnesses before the joint check; for springs, compute active coils before rate or surge frequency.

### `hertz_sphere_contact`

**How it fits:** Use this for the sphere-contact geometry; [`hertz_cylinder_contact`](#hertz_cylinder_contact) is the alternative for the cylinder-contact geometry in [contact mechanics](https://en.wikipedia.org/wiki/Contact_mechanics).

### `hertz_cylinder_contact`

**How it fits:** Use this for cylinder contact with a supplied contact length; [`hertz_sphere_contact`](#hertz_sphere_contact) models a different contact geometry. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `bolt_stiffness`

**How it fits:** Pass this stiffness and [`clamped_member_stiffness`](#clamped_member_stiffness) to [`bolted_joint`](#bolted_joint). For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `clamped_member_stiffness`

**How it fits:** Pass this stiffness and [`bolt_stiffness`](#bolt_stiffness) to [`bolted_joint`](#bolted_joint); both describe load sharing in the [bolted-joint model](https://en.wikipedia.org/wiki/Bolted_joint).

### `bolted_joint`

**How it fits:** Call [`bolt_stiffness`](#bolt_stiffness) and [`clamped_member_stiffness`](#clamped_member_stiffness) first; use [`bolt_torque`](#bolt_torque) to relate the chosen preload to tightening torque. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `bolt_torque`

**How it fits:** Use the chosen bolt preload from the [`bolted_joint`](#bolted_joint) assessment as the force argument; the torque factor remains a caller input. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_direct_shear_factor`

**How it fits:** Use this to inspect the direct-shear correction used by [`helical_spring_stress`](#helical_spring_stress); [`helical_spring_stress_k`](#helical_spring_stress_k) accepts a caller-supplied factor instead. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_stress`

**How it fits:** Use this for the built-in direct-shear treatment; use [`helical_spring_stress_k`](#helical_spring_stress_k) when a supplied stress factor is required. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_stress_k`

**How it fits:** Use this in place of [`helical_spring_stress`](#helical_spring_stress) when the correction factor comes from the caller. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_rate`

**How it fits:** Use active turns from [`helical_spring_active_coils`](#helical_spring_active_coils); check stress with [`helical_spring_stress`](#helical_spring_stress) separately. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_active_coils`

**How it fits:** Pass the active turn count to [`helical_spring_rate`](#helical_spring_rate) and [`helical_spring_surge_frequency`](#helical_spring_surge_frequency); [`helical_spring_solid_length`](#helical_spring_solid_length) uses total turns instead. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_solid_length`

**How it fits:** Use this to check the compressed space requirement alongside [`helical_spring_rate`](#helical_spring_rate) and [`helical_spring_stress`](#helical_spring_stress). For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

### `helical_spring_surge_frequency`

**How it fits:** Use active turns from [`helical_spring_active_coils`](#helical_spring_active_coils) for the vibration check; [`helical_spring_rate`](#helical_spring_rate) gives the static force-to-movement relation. For background, see [elastic contact](https://en.wikipedia.org/wiki/Contact_mechanics).

## Shafts, gears and bearings

The module `drive` computes the diameter of a solid round shaft under bending and torsion, the stresses of a spur gear tooth and the
rating life of a rolling bearing. It is for a designer who needs a first size before a detailed design. Units are SI, angles are
in radians and a speed is in 1/s. Each function has the plain call, then `_u` (standard deviations) and `_propagate` (correlated
inputs and the gradient).

- `shaft_diameter_de_goodman(ma, mm, ta, tm, se, sut, kf, kfs, n)` and `shaft_diameter_de_elliptic(ma, mm, ta, tm, se, sy, kf, kfs, n)`: the diameter in m (distortion energy; Goodman line or elliptic line).
- `shaft_safety_factor_de_goodman(d, ...)` and `shaft_safety_factor_de_elliptic(d, ...)`: the safety factor of a given diameter.
- `gear_tooth_bending_stress(wt, b, m, y, k)`: `k Wt/(b m Y)`; `y` and `k` are arguments.
- `gear_tooth_contact_stress(wt, b, d1, d2, pressure_angle, ze, k)` and `elastic_coefficient(e1, nu1, e2, nu2)`; an internal gear has a negative `d2`.
- `bearing_equivalent_radial_load(fr, fa, x, y, v)`: `X V Fr + Y Fa`, not below `V Fr`; the result has the flag `floored`.
- `bearing_l10_life(c10, p, exponent)` (10^6 revolutions), `bearing_l10_hours(c10, p, exponent, speed)`, and the `_with(&settings, BearingKind, ...)` forms that read `bearing_exponent_ball` (3) and `bearing_exponent_roller` (10/3).

Worked example (see `examples/mach_drive.rs`; each input has 1 % standard deviation): a shaft with `Ma` = 100 N m, `Tm` = 150 N m,
`Se` = 200 MPa, `Sut` = 600 MPa, `Kf` = 1.8, `Kfs` = 1.4 and `n` = 2.

```rust
use ricemath_machdesign::drive::shaft_diameter_de_goodman_u;
use ricemath_machdesign::Measured;
let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
let z = Measured::exact(0.0);
let d = shaft_diameter_de_goodman_u(m(100.0), z, z, m(150.0), m(200e6), m(600e6), m(1.8), m(1.4), Measured::exact(2.0)).unwrap();
// d = 29.05 mm with a standard deviation of 0.13 mm
```

When not to use this: a gear or bearing choice for a product: use the full standard and the data of the maker; critical speeds are in ricemath-dynamics.

**How it fits:** Use the [fatigue limit](#marin_endurance_limit) and [notch factors](#fatigue_notch_factor) before sizing a [shaft](https://en.wikipedia.org/wiki/Shaft_(mechanical_component)). For gears and bearings, compute the material coefficient or equivalent load before the stress or life call.

### `shaft_diameter_de_goodman`

**How it fits:** Use the limit from [`marin_endurance_limit`](#marin_endurance_limit) and factors from [`fatigue_notch_factor`](#fatigue_notch_factor); check a selected diameter with [`shaft_safety_factor_de_goodman`](#shaft_safety_factor_de_goodman). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `shaft_diameter_de_elliptic`

**How it fits:** Use this in place of [`shaft_diameter_de_goodman`](#shaft_diameter_de_goodman) for the elliptic boundary; check a selected diameter with [`shaft_safety_factor_de_elliptic`](#shaft_safety_factor_de_elliptic). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `shaft_safety_factor_de_goodman`

**How it fits:** Call this after [`shaft_diameter_de_goodman`](#shaft_diameter_de_goodman) when a practical diameter has been chosen; [`shaft_safety_factor_de_elliptic`](#shaft_safety_factor_de_elliptic) uses another fatigue boundary. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `shaft_safety_factor_de_elliptic`

**How it fits:** Call this after [`shaft_diameter_de_elliptic`](#shaft_diameter_de_elliptic) when a practical diameter has been chosen; [`shaft_safety_factor_de_goodman`](#shaft_safety_factor_de_goodman) is the alternative boundary. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `gear_tooth_bending_stress`

**How it fits:** Use this alongside [`gear_tooth_contact_stress`](#gear_tooth_contact_stress) to check bending and surface contact separately; neither result is an input to the other. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `elastic_coefficient`

**How it fits:** Pass this material coefficient to [`gear_tooth_contact_stress`](#gear_tooth_contact_stress). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `gear_tooth_contact_stress`

**How it fits:** Call [`elastic_coefficient`](#elastic_coefficient) first; check tooth bending separately with [`gear_tooth_bending_stress`](#gear_tooth_bending_stress). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `bearing_equivalent_radial_load`

**How it fits:** Pass this equivalent load to [`bearing_l10_life`](#bearing_l10_life) or [`bearing_l10_hours`](#bearing_l10_hours). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `bearing_l10_life`

**How it fits:** Use the load from [`bearing_equivalent_radial_load`](#bearing_equivalent_radial_load); [`bearing_l10_hours`](#bearing_l10_hours) gives life in hours when speed is supplied. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `bearing_l10_hours`

**How it fits:** Use this in place of [`bearing_l10_life`](#bearing_l10_life) when operating speed is known and life in hours is needed. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

## Module `fracture`

The module `fracture` computes notch factors, the growth of a crack under cyclic load, and safety factors of two multiaxial
fatigue criteria. A designer uses it to size a part with a notch or to judge how many cycles a known crack may grow. Units are SI
(Pa, m, Pa sqrt(m)); angles are in radians. Each function has the plain call, then `_u` (standard deviations) and `_propagate`
(correlated inputs and the gradient). `paris_cycles_with_geometry` has the plain call only.

- `fatigue_notch_factor(kt, q)`: `1 + q (Kt - 1)`. `notch_sensitivity_peterson(r, a)` and `notch_sensitivity_neuber(r, rho)`: `a` and `rho` are lengths of the material that the caller gives; the module stores no fit of them.
- `mode_i_stress_intensity(sigma, a, y)`: `Y sigma sqrt(pi a)`. `critical_crack_length(kic, sigma, y)`: `(KIc/(Y sigma))^2/pi`.
- `paris_cycles(a0, af, delta_sigma, y, c, m)`: cycles from `a0` to `af` for `da/dN = C dK^m` with constant `Y`; `C` is for `dK` in Pa sqrt(m) and `da/dN` in m, so `paris_c_to_si(c, m)` converts a `C` in mm per cycle and MPa sqrt(m). The form is stable near `m = 2`.
- `paris_cycles_with_geometry(a0, af, delta_sigma, c, m, kic, intervals, y)`: `y` is a closure of `a`; with `kic` set, an `af` at or above the critical length is refused (stress ratio 0).
- `sines_criterion(tau_oct_a, sigma_h_mean, alpha, beta)` and `crossland_criterion(sqrt_j2_a, sigma_h_max, alpha, beta)`: `n = beta/(first + alpha k second)`, `k` = 3 for Sines and 1 for Crossland. `beta` is a coefficient of the criterion and not the endurance limit; `sines_beta(f)` and `crossland_alpha(t, f)` (with `beta = t`) give the coefficients from the bending limit `f` and the torsion limit `t`.

Worked example (see `examples/mach_fracture.rs`; each input has 0.1 % standard deviation): a crack grows from 1 mm to 10 mm under
100 MPa, `Y` = 1.12, `C` = 1e-8 mm per cycle, `m` = 3.

```rust
use ricemath_machdesign::fracture::{paris_c_to_si, paris_cycles_u};
use ricemath_machdesign::Measured;
let c = paris_c_to_si(1e-8, 3.0).unwrap();
let m = |v: f64| Measured::new(v, 0.001 * v).unwrap();
let n = paris_cycles_u(m(1e-3), m(1e-2), m(100e6), m(1.12), m(c), m(3.0)).unwrap();
// n = 552 793 cycles with a standard deviation of 26 800 cycles (the result is steep in m)
```

When not to use this: short cracks, cracks with load history effects (overloads, closure), and any part where a crack can hurt people: use a fracture control plan with inspection.

**How it fits:** Check the limiting crack size before integrating growth in [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics). The notch calls instead feed [fatigue and shaft checks](#shafts-gears-and-bearings), while the multiaxial criteria use stress quantities.

### `notch_sensitivity_peterson`

**How it fits:** Pass this sensitivity to [`fatigue_notch_factor`](#fatigue_notch_factor); [`notch_sensitivity_neuber`](#notch_sensitivity_neuber) is an alternative when the supplied material length follows that model. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `notch_sensitivity_neuber`

**How it fits:** Pass this sensitivity to [`fatigue_notch_factor`](#fatigue_notch_factor); use [`notch_sensitivity_peterson`](#notch_sensitivity_peterson) when the material data follows the other model. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `fatigue_notch_factor`

**How it fits:** Supply a sensitivity from [`notch_sensitivity_peterson`](#notch_sensitivity_peterson) or [`notch_sensitivity_neuber`](#notch_sensitivity_neuber); pass the resulting fatigue factors to the [shaft checks](#shafts-gears-and-bearings) when applicable. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `mode_i_stress_intensity`

**How it fits:** Use this to assess the opening-mode crack field; [`critical_crack_length`](#critical_crack_length) solves the corresponding toughness condition for crack size. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `critical_crack_length`

**How it fits:** Use this to check the final crack size before [`paris_cycles`](#paris_cycles) for a constant geometry factor; [`paris_cycles_with_geometry`](#paris_cycles_with_geometry) can check toughness with its supplied geometry function. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `paris_c_to_si`

**How it fits:** Call this before [`paris_cycles`](#paris_cycles) or [`paris_cycles_with_geometry`](#paris_cycles_with_geometry) when the growth coefficient uses the documented non-SI units. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `paris_cycles`

**How it fits:** Use this for [Paris-law growth](https://en.wikipedia.org/wiki/Paris%27_law) with a constant geometry factor; use [`paris_cycles_with_geometry`](#paris_cycles_with_geometry) when the geometry factor changes with crack size.

### `paris_cycles_with_geometry`

**How it fits:** Use this in place of [`paris_cycles`](#paris_cycles) when the crack geometry factor must be supplied as a function of size. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `sines_criterion`

**How it fits:** Use the alternating octahedral shear quantity described by [`octahedral_shear_stress`](#octahedral_shear_stress) and the supplied mean hydrostatic stress; [`crossland_criterion`](#crossland_criterion) uses a different multiaxial boundary. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

### `crossland_criterion`

**How it fits:** Use this as an alternative to [`sines_criterion`](#sines_criterion) when the supplied coefficients and stress quantities follow its multiaxial fatigue model. For background, see [fracture mechanics](https://en.wikipedia.org/wiki/Fracture_mechanics).

## Module `joint`

This module computes the stress in a curved beam, the pressure and stresses of a press fit, the stress in a group of fillet welds, the torque of a power screw and the torque of a friction clutch. A designer of hooks, shaft hubs, welded brackets, jacks and clutches needs these numbers. All units are SI and angles are in radians. No function uses a setting, so there is no `_with` form.

- Curved beams: `curved_beam_stress(moment, force, area, r_c, e, r_i, r_o)` (a moment that makes the beam straighter is positive); `neutral_radius_rectangle`, `neutral_radius_circle`, `neutral_radius_trapezoid`, `neutral_radius_t_section`; `curved_beam_eccentricity_rectangle` and `curved_beam_eccentricity_circle` give `e = r_c - r_n` without loss of digits for a large radius.
- Press fits: `interference_fit_pressure(delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o)` (`delta` is the radial interference; half of the diametral one; `r_i = 0` for a solid shaft), `interference_fit_stresses`, `interference_fit_capacity(pressure, mu, r, length)`.
- Welds: `fillet_weld_group_stress(&welds, [fx, fy, fz], [mx, my], torsion)` with the throat `h/sqrt(2)`; it gives the centroid, the second moments, the largest stress and its end point. It has no `_u` form.
- Screws: `power_screw_raise_torque` and `power_screw_lower_torque` (`force, d, lead, mu, alpha, collar_mu, collar_d`; 0 for no collar), `power_screw_efficiency(force, lead, torque)`, `power_screw_self_locking(d, lead, mu, alpha)`.
- Clutches: `clutch_torque_uniform_wear` and `clutch_torque_uniform_pressure` (`faces, mu, force, r_i, r_o`).

Each function except `fillet_weld_group_stress` and `power_screw_self_locking` has the forms `name_u` and `name_propagate`.

Worked example: a solid steel shaft of radius 25 mm in a steel hub of outer radius 50 mm, radial interference 20 micrometre, 1 % standard deviation on each measured input (see `examples/mach_joint.rs`).

```rust
use ricemath_machdesign::joint::interference_fit_pressure_u;
use ricemath_machdesign::Measured;
let m = |v: f64| Measured::new(v, 0.01 * v).unwrap();
let x = Measured::exact;
let p = interference_fit_pressure_u(m(20e-6), m(0.025), x(0.0), m(0.05), m(200e9), x(0.3), m(200e9), x(0.3)).unwrap();
// p = 60 MPa with a standard deviation of 1.32 MPa
```

When not to use this: a weld with fatigue load or poor access, a fit that heats up or runs near yield, a thick curved beam with a large shear load, and a clutch with a thermal load: use the applicable code.

**How it fits:** Choose the geometry or contact assumption for each [machine element](https://en.wikipedia.org/wiki/Machine_element). Compute fit pressure before fit stresses or capacity, and screw torque before efficiency.

### `neutral_radius_rectangle`

**How it fits:** Use this for a rectangular curved-beam section before [`curved_beam_stress`](#curved_beam_stress); [`neutral_radius_circle`](#neutral_radius_circle) handles a different section. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `neutral_radius_circle`

**How it fits:** Use this for a circular curved-beam section before [`curved_beam_stress`](#curved_beam_stress); [`neutral_radius_rectangle`](#neutral_radius_rectangle) handles a rectangular section. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `neutral_radius_trapezoid`

**How it fits:** Use this for a trapezoidal curved-beam section before [`curved_beam_stress`](#curved_beam_stress); [`neutral_radius_t_section`](#neutral_radius_t_section) handles a T section. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `neutral_radius_t_section`

**How it fits:** Use this for a T-shaped curved-beam section before [`curved_beam_stress`](#curved_beam_stress); [`neutral_radius_trapezoid`](#neutral_radius_trapezoid) handles a trapezoidal section. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `curved_beam_stress`

**How it fits:** Find the [neutral radius](#neutral_radius_rectangle) for the section first, then determine its offset from the centroid radius before this stress call. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `interference_fit_pressure`

**How it fits:** Pass the resulting pressure to [`interference_fit_stresses`](#interference_fit_stresses) and [`interference_fit_capacity`](#interference_fit_capacity). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `interference_fit_stresses`

**How it fits:** Use the pressure from [`interference_fit_pressure`](#interference_fit_pressure); [`interference_fit_capacity`](#interference_fit_capacity) uses it for a separate friction-capacity check. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `interference_fit_capacity`

**How it fits:** Use pressure from [`interference_fit_pressure`](#interference_fit_pressure) for the friction-capacity check; check the material stresses separately with [`interference_fit_stresses`](#interference_fit_stresses). For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `fillet_weld_group_stress`

**How it fits:** Use this for the weld group under the supplied forces and moments; the [static failure checks](#module-stress) describe separate material criteria rather than a weld fatigue assessment. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `power_screw_raise_torque`

**How it fits:** Pass its torque to [`power_screw_efficiency`](#power_screw_efficiency); [`power_screw_lower_torque`](#power_screw_lower_torque) checks motion in the other direction. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `power_screw_lower_torque`

**How it fits:** Use this alongside [`power_screw_raise_torque`](#power_screw_raise_torque); [`power_screw_self_locking`](#power_screw_self_locking) checks the thread self-locking condition. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `power_screw_efficiency`

**How it fits:** Use the raising torque from [`power_screw_raise_torque`](#power_screw_raise_torque) to compare useful lifting work with input work. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `power_screw_self_locking`

**How it fits:** Use this with [`power_screw_lower_torque`](#power_screw_lower_torque) when checking whether the axial load can drive the thread backwards. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `clutch_torque_uniform_wear`

**How it fits:** Use this when the wear assumption matches the contact model; [`clutch_torque_uniform_pressure`](#clutch_torque_uniform_pressure) supplies the alternative pressure assumption. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

### `clutch_torque_uniform_pressure`

**How it fits:** Use this when pressure is treated as uniform over the face; [`clutch_torque_uniform_wear`](#clutch_torque_uniform_wear) uses the wear assumption instead. For background, see [machine elements](https://en.wikipedia.org/wiki/Machine_element).

## Module `batch`

A batch call takes one slice for each input and writes the results into a slice of the caller. Each element has the same bits as the plain function. The call does not allocate memory. Slices of different lengths give `BatchError::LengthMismatch` and nothing is written. An invalid element gets NaN, and the call returns `Ok(Some((index, error)))` for the first one; otherwise `Ok(None)`. `batch_kernel()` returns `"scalar"`.

```rust
use ricemath_machdesign::batch::tresca_stress_batch;
let mut out = [0.0; 2];
let r = tresca_stress_batch(&[-10.0, 5.0], &[30.0, 1.0], &[5.0, 2.0], &mut out);
assert_eq!(r, Ok(None));
assert_eq!(out, [40.0, 4.0]);
```

Functions: `octahedral_shear_stress_batch`, `tresca_stress_batch`, `helical_spring_stress_batch`, `helical_spring_rate_batch`, `bolt_torque_batch`, `gear_tooth_bending_stress_batch`, `endurance_limit_estimate_batch` (takes `&Settings`).

**How it fits:** Use [batch processing](https://en.wikipedia.org/wiki/Batch_processing) in place of repeated supported plain calls when the inputs are arrays. Use the [individual uncertainty forms](#types) when standard deviations or correlations are needed.

### `octahedral_shear_stress_batch`

**How it fits:** Use this to repeat [`octahedral_shear_stress`](#octahedral_shear_stress) over arrays of principal stresses. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

### `tresca_stress_batch`

**How it fits:** Use this to repeat [`tresca_stress`](#tresca_stress) over arrays of principal stresses. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

### `helical_spring_stress_batch`

**How it fits:** Use this in place of repeated plain [`helical_spring_stress`](#helical_spring_stress) calls. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

### `helical_spring_rate_batch`

**How it fits:** Use this in place of repeated plain [`helical_spring_rate`](#helical_spring_rate) calls. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

### `bolt_torque_batch`

**How it fits:** Use this in place of repeated plain [`bolt_torque`](#bolt_torque) calls. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

### `gear_tooth_bending_stress_batch`

**How it fits:** Use this in place of repeated plain [`gear_tooth_bending_stress`](#gear_tooth_bending_stress) calls. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

### `endurance_limit_estimate_batch`

**How it fits:** Use this in place of repeated plain [`endurance_limit_estimate`](#endurance_limit_estimate) calls with the same settings. For background, see [batch processing](https://en.wikipedia.org/wiki/Batch_processing).

## Perl

The Perl package in `perl/` has each function of this page with the same name and the same SI units. A function with one number as its result returns the number; another returns a hash reference. The option `std_dev` gives an uncertain result. See `perl/README.md` for the list of the inputs and results.

## Excel

The Excel functions (`excel/README.md`) have the same names in capital letters, for example `RICEMATH.MACHDESIGN.BOLT_TORQUE`, and the form `_U` with a standard deviation for each input.

## Fortran

The Fortran package in `fortran/` has each function of this page as a subroutine with the same name and the same SI units; see `fortran/README.md` for the list of the inputs and results.

## COBOL

The COBOL package in `cobol/` calls each function of this page as `CALL "rm_machdesign_<name>"` with the same SI units; see `cobol/README.md` for the list of the inputs and results.

## In MATLAB and GNU Octave

The package `ricemath.machdesign` (folder `matlab/`) has each function of this page that takes numbers, with the same name and argument names. Arrays work element by element. With two outputs, or with a `measured` input, a function that has the `_u` form gives the uncertain result. See `matlab/README.md`.

Ada: the spring, contact, bolt, joint, stress, drive, fracture and fatigue functions (plain forms, and the `_with` forms of the bearing exponent) are in `ada/` (see `ada/README.md`). Settings and the `_u` and `_propagate` forms are described on the Ada page.

## Go

The Go library in `go/` has the functions of the modules `spring`, `contact`, `bolt`, `stress`, `fatigue`, `drive`, `fracture` and `joint` as PascalCase functions with the same SI units (for example `HelicalSpringStress`, `BoltTorque`, `VonMisesStress`, `ShaftDiameterDeGoodman`, `ParisCycles`). Each gives a value and an error. The forms with a standard deviation are the `U` and `Propagate` functions. The `_with` form of a function with settings is the `With` function. A diameter that is `nil` means a flat surface. The array calls (`_batch`) are not in Go: use a loop. See `go/README.md`.

Settings: `DefaultSettings()`, `Settings.Get`, `Settings.Set`, `Settings.SetFraction`, `Settings.SetNamed`, `Settings.ApplyYaml`, `Settings.Validate`, `Settings.Yaml`, `Settings.Fingerprint`, `DescribeSettings()` and `len(DescribeSettings())`; see [settings](settings.md#in-go).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Ada array calls are in `Ricemath_Machdesign.Batch`: `Octahedral_Shear_Stress_Batch`,
`Tresca_Stress_Batch`, `Helical_Spring_Stress_Batch`, `Helical_Spring_Rate_Batch`,
`Bolt_Torque_Batch`, `Gear_Tooth_Bending_Stress_Batch` and
`Endurance_Limit_Estimate_Batch`. Each writes scalar result records into a caller
array; see [the Ada page](../../ada/README.md#batch-calls) for length and error handling.
