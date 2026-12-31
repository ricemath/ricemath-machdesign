<!-- user-page -->
# ricemath_machdesign for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Machine design formulas for Ada 2022. Units are SI (Pa, m, N, rad). The Ada code is a port of the formulas of the
Rust library `ricemath-machdesign`. It is not a binding: it needs no C library.

This version has the spring, contact, bolt, joint, stress, drive, fracture and fatigue functions, in their plain forms, and
the forms with a standard deviation (`_U` and `_Propagate`) of all the spring, bolt, stress, fatigue, fracture, drive and joint functions that the C library lists with these endings.
The calibration sets are not in the Ada library yet.

## Install

Build from the source folder `ada/`. You need `gprbuild` and a GNAT compiler with Ada 2022.

```
cd ada
gprbuild -P ricemath_machdesign.gpr
```

Add `with "ricemath_machdesign.gpr";` to your project file. With Alire, add the folder as a pinned crate.

## Example

```ada
with Ada.Text_IO;
with Ricemath_Machdesign;          use Ricemath_Machdesign;
with Ricemath_Machdesign.Drive;
with Ricemath_Machdesign.Forms;
with Ricemath_Machdesign.Settings;
with Ricemath_Machdesign.Spring;
with Ricemath_Machdesign.Uncertain; use Ricemath_Machdesign.Uncertain;

procedure Spring_Example is
   R : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 10.0);
   B : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 0.0);
   S : Settings.Settings_Record := Settings.Default;
   C : Settings.Config_Result;
   --  Bolt torque with a standard deviation for the coefficient and the diameter.
   U : constant Uncertain_Result := Forms.Bolt_Torque_U
     (K => (Value => 0.2, Std_Dev => 0.02), D => (Value => 0.01, Std_Dev => 0.001),
      Force => Exact (1.0e4));
   --  Safety factor on the Gerber line, with a standard deviation for the stresses.
   G : constant Uncertain_Result := Forms.Gerber_U
     (Sa => (Value => 100.0e6, Std_Dev => 5.0e6), Sm => (Value => 150.0e6, Std_Dev => 5.0e6),
      Se => Exact (200.0e6), Sut => Exact (600.0e6));
begin
   Ada.Text_IO.Put_Line
     ("torque:" & Long_Float'Image (U.Value) & " +/-" & Long_Float'Image (U.Std_Dev));
   Ada.Text_IO.Put_Line
     ("gerber:" & Long_Float'Image (G.Value) & " +/-" & Long_Float'Image (G.Std_Dev));
   if Succeeded (R) then
      Ada.Text_IO.Put_Line ("rate:" & Long_Float'Image (R.Value));
   end if;
   if not Succeeded (B) then
      Ada.Text_IO.Put_Line ("error: " & Message (B));
   end if;

   --  Settings: change the exponent of a ball bearing with a config text.
   Settings.Apply_Yaml
     (S, "machdesign:" & ASCII.LF & "  bearing_exponent_ball: 4" & ASCII.LF, C);
   Ada.Text_IO.Put_Line
     ("life:" & Long_Float'Image
        (Drive.Bearing_L10_Life_With (S, Drive.Ball, 1000.0, 500.0).Value));
   Settings.Apply_Yaml
     (S, "machdesign:" & ASCII.LF & "  bearing_exponent_ball: 9" & ASCII.LF, C);
   Ada.Text_IO.Put_Line
     ("settings error: " & Settings.Message (C.Error.Kind) & " on line"
      & Natural'Image (C.Error.Line));
end Spring_Example;
```

Output:

```
torque: 2.00000000000000E+01 +/- 2.82842712474619E+00
gerber: 1.65685424949238E+00 +/- 6.07710618885105E-02
rate: 3.90625000000000E+03
error: argument `na` is outside its range
life: 1.60000000000000E+01
settings error: value is outside its range on line 2
```

## How to read an error

Each function gives a `Result` record. It never raises an exception for a bad input. Look at `Status`:
`Ok`, `Out_Of_Range` (the argument is outside the range of the formula), `Not_Finite` (an input or the result is
NaN or infinite) or `Bad_Setting`. `Names.To_String (R.Argument)` is the name of the argument and `Message (R)` is
a plain sentence. When `Status` is not `Ok`, `Value` is 0.0.

## Uncertainty and settings

The package `Ricemath_Machdesign.Settings` has the record `Settings_Record` with the defaults of `spec/settings.tsv`
(`Default`, `Set_Default`). Read and change a value by key: `Get`, `Value`, `Set` (a value and its standard
deviation), `Set_Fraction` and `Set_Named` (select a named set such as `codata2022`). `Validate` checks the ranges.
Read settings from a text with `Apply_Yaml` and `From_Yaml`, from a file with `Load_File`, from a `.env` text with
`Apply_Env_Text`, and from the variables `RICEMATH_MACHDESIGN_*` with `Apply_Env_Var` and `Apply_Environment`.
Each of these gives a `Config_Result` with the error kind, the line and the byte range; the settings stay as they were
after an error. `Yaml` writes the settings as config text and `Fingerprint` gives a 64-bit FNV-1a code of that text.
`Info_Count` counts the settings; `Info` and `Describe` describe each setting. The format is the one of the other languages.

The forms with settings are `Clamped_Member_Stiffness_With` (Bolt), `Bearing_L10_Life_With` and
`Bearing_L10_Hours_With` (Drive) and `Endurance_Limit_Estimate_With` (Fatigue): each takes a `Settings_Record`.
The plain function of the same name uses the defaults. The forms with a standard deviation are in the package `Ricemath_Machdesign.Forms`, for the spring, bolt,
stress, fatigue, fracture, drive and joint functions (for example `Shaft_Diameter_De_Goodman_U` and `Power_Screw_Raise_Torque_Propagate`): `Bolt_Torque_U (K, D, Force)` takes one `Measured` (`Value` and `Std_Dev`; `Exact (x)` has a
standard deviation of 0) for each real input, in the order of the plain function, and gives an `Uncertain_Result`
(`Status`, `Argument`, `Value`, `Std_Dev`, `Warning`). `Bolt_Torque_Propagate (Values, Std_Devs, Correlation)` takes one
value and one standard deviation for each input, an optional correlation matrix (the inputs are independent when
it is left out) and gives a `Propagated` record: the `Output` and the partial derivative of each input in `Gradient`.
A negative standard deviation gives `Bad_Std_Dev`, a matrix that is not symmetric, has a diagonal other than 1 or is not
positive semidefinite gives `Bad_Correlation`, and a result with no finite derivative (no load) gives `Unavailable`.
`Warning` is `Near_Limit` when a place where the formula changes is within two standard deviations. For the tensor
functions (`Von_Mises_Stress_U`, `Von_Mises_Safety_Factor_U`) the tensor is a `Measured_Tensor`. The fatigue functions use the default sets `nasa_rp1123` (size factor) and
`nasa_rp1123_endurance`. The array calls are in `Ricemath_Machdesign.Batch`; see below.

## Batch calls

`Ricemath_Machdesign.Batch` provides these procedures:

| Procedure | Input arrays, in order |
| --- | --- |
| `Octahedral_Shear_Stress_Batch` | `S1, S2, S3` in Pa |
| `Tresca_Stress_Batch` | `S1, S2, S3` in Pa |
| `Helical_Spring_Stress_Batch` | `Force, D_Mean, D` in N, m, m |
| `Helical_Spring_Rate_Batch` | `G, D, D_Mean, Na` in Pa, m, m, coils |
| `Bolt_Torque_Batch` | `K, D, Force` in 1, m, N |
| `Gear_Tooth_Bending_Stress_Batch` | `Wt, B, M, Y, K` in N, m, m, 1, 1 |
| `Endurance_Limit_Estimate_Batch` | `S : Settings_Record`, then `Sut` in Pa |

Each call ends with `Output : in out Result_Array`, `Status : out Result` and
`First_Bad : out Natural`. Inputs have type `Batch.Values`. All arrays must have
the same length; their lower bounds may differ. Empty arrays are accepted.
On a length mismatch, `Output` stays unchanged, `Status` is `Out_Of_Range` with
the input name, and `First_Bad` is 0.

Otherwise each output element is the corresponding scalar `Result`, with the
same value and error fields. An invalid element has its scalar error and value
0.0; subsequent elements are still evaluated. `Status` holds the first element
error and `First_Bad` its index in `Output`. With no error, `Status` is `Ok` and
`First_Bad` is 0. These Ada result records carry the element errors that the C
batch interface reports through NaN values and a separate first-error status.
The caller supplies all array storage.

## Functions

| Function | Inputs | Result |
| --- | --- | --- |
| `Helical_Spring_Direct_Shear_Factor (C)` | `C` spring index, above 0 | direct shear factor `(2 C + 1) / (2 C)` |
| `Helical_Spring_Stress (Force, D_Mean, D)` | force in N, mean coil diameter in m, wire diameter in m (both above 0) | shear stress in Pa |
| `Helical_Spring_Stress_K (Force, D_Mean, D, K)` | as above, and a factor `K` above 0 | shear stress in Pa |
| `Helical_Spring_Rate (G, D, D_Mean, Na)` | shear modulus in Pa, wire and mean diameter in m, active coils (all above 0) | spring rate in N/m |
| `Helical_Spring_Active_Coils (End_Kind, Nt)` | end type (`Plain`, `Plain_Ground`, `Squared`, `Squared_Ground`), total coils | active coils `Nt` minus 0, 1, 2 or 2 |
| `Helical_Spring_Solid_Length (End_Kind, D, Nt)` | end type, wire diameter in m (above 0), total coils | solid length in m |
| `Helical_Spring_Surge_Frequency (Hold, G, D, D_Mean, Na, Rho)` | `Both_Held` or `One_Free`, shear modulus in Pa, wire and mean diameter in m, active coils, density in kg/m^3 (all above 0) | first surge frequency in Hz |
| `Hertz_Sphere_Contact (Force, E1, Nu1, D1, E2, Nu2, D2)` | force in N, moduli in Pa, Poisson ratios in (-1, 0.5], diameters in m (`Curved (x)`, negative for a concave body, or `Flat_Surface`) | `Sphere_Result`: contact radius `A` in m, peak pressure `P_Max` in Pa, `Approach` in m |
| `Hertz_Cylinder_Contact (Force, E1, Nu1, D1, E2, Nu2, D2, Length)` | as above, and contact length in m | `Cylinder_Result`: half width `B` in m, peak pressure `P_Max` in Pa |
| `Bolt_Stiffness (Ad, A_T, E, L_T, L_D)` | areas of the unthreaded and threaded part in m^2, modulus in Pa, lengths in m | bolt stiffness in N/m |
| `Clamped_Member_Stiffness (D, D_W, Layers)` | bolt and washer diameter in m (`D_W` above `D`), 1 to 8 layers (`Thickness` in m, `E` in Pa) | stiffness of the clamped members in N/m |
| `Clamped_Member_Stiffness_With (Cone_Half_Angle, D, D_W, Layers)` | as above, with the cone half angle in rad (20 to 45 degrees) | stiffness in N/m |
| `Bolted_Joint (Kb, Km, Fi, P, A_T, Sp, N_Bolts)` | stiffness of bolt and members in N/m, preload in N, external load in N, stress area in m^2, proof strength in Pa, number of bolts | `Joint_Result`: `C`, `Separation_Factor`, `Bolt_Stress` in Pa, `Proof_Factor`, `Load_Factor` |
| `Bolt_Torque (K, D, Force)` | torque coefficient, bolt diameter in m, preload in N (all above 0) | tightening torque in N m |
| `Shaft_Diameter_De_Goodman (Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs, N)` | alternating and mean bending moment and torsion in N m, endurance limit and tensile strength in Pa, fatigue factors, safety factor (last five above 0) | shaft diameter in m |
| `Shaft_Diameter_De_Elliptic (Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs, N)` | as above, with the yield strength `Sy` in Pa | shaft diameter in m |
| `Shaft_Safety_Factor_De_Goodman (D, Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs)` | shaft diameter in m (above 0), loads and strengths as above | safety factor |
| `Shaft_Safety_Factor_De_Elliptic (D, Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs)` | as above, with `Sy` | safety factor |
| `Gear_Tooth_Bending_Stress (Wt, B, M, Y, K)` | tangential load in N, face width in m, module in m, form factor, load factor (all above 0) | bending stress in Pa |
| `Gear_Tooth_Contact_Stress (Wt, B, D1, D2, Pressure_Angle, Ze, K)` | tangential load in N, face width in m, pitch diameters in m (`D2` negative for an internal gear), pressure angle in rad (0 to pi/2), elastic coefficient, load factor | contact stress in Pa |
| `Elastic_Coefficient (E1, Nu1, E2, Nu2)` | moduli in Pa (above 0), Poisson ratios in (-1, 0.5] | elastic coefficient in sqrt(Pa) |
| `Bearing_Equivalent_Radial_Load (Fr, Fa, X, Y, V)` | radial and axial load in N, factors `X` and `Y` (not below 0), rotation factor `V` (above 0) | `Equivalent_Load`: `Load` in N and `Floored` |
| `Bearing_L10_Life (C10, P, Exponent)` | basic load rating and equivalent load in N, exponent (all above 0) | life in millions of revolutions |
| `Bearing_Exponent (Kind, Setting)` | `Ball` or `Roller`, setting value | the exponent, or `Bad_Setting` outside 3 to 4 |
| `Bearing_L10_Life_With (Kind, Setting, C10, P)` | bearing kind, setting value, loads in N | life in millions of revolutions |
| `Bearing_L10_Hours (C10, P, Exponent, Speed)` | as `Bearing_L10_Life`, and speed in 1/s (above 0) | life in hours |
| `Bearing_L10_Hours_With (Kind, Setting, C10, P, Speed)` | bearing kind, setting value, loads in N, speed in 1/s | life in hours |
| `Fatigue_Notch_Factor (Kt, Q)` | stress concentration factor (not below 1), notch sensitivity (0 to 1) | fatigue notch factor `1 + Q (Kt - 1)` |
| `Notch_Sensitivity_Peterson (R, A)` | notch radius in m (above 0), material length in m (not below 0) | notch sensitivity |
| `Notch_Sensitivity_Neuber (R, Rho)` | notch radius in m (above 0), material length in m (not below 0) | notch sensitivity |
| `Mode_I_Stress_Intensity (Sigma, A, Y)` | stress in Pa, crack length in m, geometry factor (all above 0) | stress intensity in Pa sqrt(m) |
| `Critical_Crack_Length (Kic, Sigma, Y)` | fracture toughness in Pa sqrt(m), stress in Pa, geometry factor (all above 0) | crack length in m |
| `Paris_C_To_SI (C, M)` | Paris coefficient in mm per cycle and MPa sqrt(m) (above 0), exponent | coefficient in m per cycle and Pa sqrt(m) |
| `Paris_Cycles (A0, Af, Delta_Sigma, Y, C, M)` | start and end crack length in m (`Af` above `A0`), stress range in Pa, geometry factor, Paris `C` and `M` (SI) | cycles to grow the crack |
| `Paris_Cycles_With_Geometry (A0, Af, Delta_Sigma, C, M, Use_Kic, Kic, Intervals, Y)` | as above, with a geometry function `Y (a)` (access to function), optional toughness `Kic` when `Use_Kic` is True, number of intervals (above 0) | cycles to grow the crack |
| `Sines_Criterion (Tau_Oct_A, Sigma_H_Mean, Alpha, Beta)` | octahedral shear amplitude and mean hydrostatic stress in Pa, coefficients (`Beta` above 0) | safety factor `Beta / (Tau_Oct_A + 3 Alpha Sigma_H_Mean)` |
| `Crossland_Criterion (Sqrt_J2_A, Sigma_H_Max, Alpha, Beta)` | square root of the `J2` amplitude and maximum hydrostatic stress in Pa, coefficients | safety factor `Beta / (Sqrt_J2_A + Alpha Sigma_H_Max)` |
| `Sines_Beta (F)` | bending limit in Pa (above 0) | coefficient `Beta` |
| `Crossland_Alpha (T, F)` | torsion and bending limit in Pa (above 0) | coefficient `Alpha` |
| `Curved_Beam_Stress (Moment, Force, Area, R_C, E, R_I, R_O)` | moment in N m, force in N, area in m^2, centroid radius, eccentricity and inner and outer radius in m | `Curved_Beam_Stress_Result`: `Inner` and `Outer` stress in Pa |
| `Neutral_Radius_Rectangle (R_I, H)` | inner radius and height in m (above 0) | neutral radius in m |
| `Neutral_Radius_Circle (R_C, Radius)` | centroid radius and section radius in m (`Radius` below `R_C`) | neutral radius in m |
| `Neutral_Radius_Trapezoid (R_I, H, B_I, B_O)` | inner radius and height in m, inner and outer width in m (not below 0, not both 0) | neutral radius in m |
| `Neutral_Radius_T_Section (R_I, Flange_Width, Flange_Thickness, Web_Thickness, Web_Height)` | inner radius and the four section sizes in m (all above 0) | neutral radius in m |
| `Curved_Beam_Eccentricity_Rectangle (R_I, H)` | inner radius and height in m | eccentricity in m |
| `Curved_Beam_Eccentricity_Circle (R_C, Radius)` | centroid radius and section radius in m | eccentricity in m |
| `Interference_Fit_Pressure (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O)` | radial interference in m, fit radius, bore of the inner part (0 for a solid shaft) and outer radius of the hub in m, moduli in Pa, Poisson ratios | contact pressure in Pa |
| `Interference_Fit_Stresses (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O)` | as above | `Fit_Stresses_Result`: `Pressure`, `Hub_Contact_Hoop`, `Hub_Outer_Hoop`, `Shaft_Contact_Hoop`, `Shaft_Bore_Hoop` in Pa |
| `Interference_Fit_Capacity (Pressure, Mu, R, Length)` | pressure in Pa, friction coefficient (not below 0), radius and length in m | `Fit_Capacity_Result`: `Axial_Force` in N, `Torque` in N m |
| `Fillet_Weld_Group_Stress (Welds, Force, Moment, Torsion)` | `Weld_Array` of end points and leg in m, forces `Fx, Fy, Fz` in N, moments `Mx, My` in N m, torsion in N m | `Weld_Group_Result`: centroid, throat area, second moments, `Max_Stress` in Pa, its point and `Weld_Index` (from 1) |
| `Power_Screw_Raise_Torque (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D)` | load in N, diameter and lead in m, friction coefficient, thread half angle in rad, collar friction and diameter | torque to raise the load in N m |
| `Power_Screw_Lower_Torque (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D)` | as above | torque to lower the load in N m (below 0 when the screw overhauls) |
| `Power_Screw_Efficiency (Force, Lead, Torque)` | load in N, lead in m, torque in N m (all above 0) | efficiency |
| `Power_Screw_Self_Locking (D, Lead, Mu, Alpha)` | diameter and lead in m, friction coefficient, thread half angle in rad | `Lock_Result`: `Locked` |
| `Clutch_Torque_Uniform_Wear (Faces, Mu, Force, R_I, R_O)` | number of faces, friction coefficient, force in N, inner and outer radius in m | torque in N m |
| `Clutch_Torque_Uniform_Pressure (Faces, Mu, Force, R_I, R_O)` | as above | torque in N m |
| `Stress_Transform_2d (Sigma_X, Sigma_Y, Tau_Xy, Theta)` | normal and shear stress in Pa, angle in rad (counter-clockwise) | `Transform_Result`: `Sigma_X`, `Sigma_Y`, `Tau` on the turned axes in Pa |
| `Mohr_Circle_2d (Sigma_X, Sigma_Y, Tau_Xy)` | normal and shear stress in Pa | `Mohr_Result`: `Centre`, `Radius`, `Sigma_1`, `Sigma_2`, `Tau_Max` in Pa, `Theta_P` in rad (0 at radius 0) |
| `Stress_Invariants_3d (T)` | `Tensor` (`XX`, `YY`, `ZZ`, `XY`, `YZ`, `ZX` in Pa) | `Invariants_Result`: `I1` in Pa, `I2` in Pa^2, `I3` in Pa^3 |
| `Principal_Stresses_3d (T)` | `Tensor` in Pa | `Principal_Result`: `S1`, `S2`, `S3` in Pa, large to small |
| `Octahedral_Shear_Stress (S1, S2, S3)` | principal stresses in Pa | octahedral shear stress in Pa |
| `Von_Mises_Stress (T)` | `Tensor` in Pa | von Mises stress in Pa |
| `Tresca_Stress (S1, S2, S3)` | principal stresses in Pa, any order | largest minus smallest stress in Pa |
| `Von_Mises_Safety_Factor (T, Sy)` | `Tensor` in Pa, yield strength in Pa (above 0) | `Safety_Result`: `Factor` (or `No_Load` when the stress is 0) |
| `Tresca_Safety_Factor (S1, S2, S3, Sy)` | principal stresses in Pa, yield strength in Pa (above 0) | `Safety_Result` |
| `Max_Normal_Stress_Safety_Factor (S1, S3, Sut, Suc)` | largest and smallest principal stress in Pa (`S1` not below `S3`), tensile and compressive strength in Pa (above 0) | `Safety_Result` |
| `Coulomb_Mohr_Safety_Factor (S1, S3, Sut, Suc)` | as above | `Safety_Result` |
| `Modified_Mohr_Safety_Factor (S1, S3, Sut, Suc)` | as above, with `Suc` not below `Sut` | `Safety_Result` |
| `Endurance_Limit_Estimate (Sut)` | tensile strength in Pa (above 0) | endurance limit estimate in Pa: 0.5 `Sut` up to 1.4 GPa, else 700 MPa |
| `Size_Factor (Diameter)` | shaft diameter in m (above 0, up to 0.25) | size factor `kb` |
| `Surface_Factor (Sut, A, B)` | tensile strength in Pa, coefficient `A` (above 0) and exponent `B` | surface factor `A (Sut in MPa)^B`, at most 1 |
| `Marin_Endurance_Limit (Se_Prime, Factors)` | endurance limit in Pa and `Marin_Factors` (`Surface`, `Size`, `Load`, `Temperature`, `Reliability`, `Miscellaneous`, each `Used` and `Value`, above 0 and at most 1.5) | `Marin_Result`: `Value` in Pa and the list `Used` |
| `Basquin_Strength (Cycles, Sut, Se, F)` | cycles (1e3 to 1e6), strengths in Pa, fraction `F` (0.5 to 1) | fatigue strength at `Cycles` in Pa |
| `Basquin_Cycles (Sa_Reversed, Sut, Se, F)` | reversed stress amplitude and strengths in Pa, `F` | `Life_Result`: cycles to failure `Value`, or `No_Failure` when the stress is below `Se` |
| `Modified_Goodman (Sa, Sm, Se, Sut)` | alternating, mean stress, endurance limit and tensile strength in Pa | `Safety_Result`: safety factor `Value`, or `No_Load` |
| `Soderberg (Sa, Sm, Se, Sy)` | as above, with the yield strength `Sy` | `Safety_Result` |
| `Gerber (Sa, Sm, Se, Sut)` | as for `Modified_Goodman` | `Safety_Result` |
| `Elliptic (Sa, Sm, Se, Sy)` | as for `Soderberg` | `Safety_Result` |
| `Langer_First_Cycle (Sa, Sm, Sy)` | alternating and mean stress and yield strength in Pa | `Safety_Result`: `Sy / (Sa + abs Sm)` |
| `Palmgren_Miner_Damage (Applied, To_Failure)` | two arrays of the same length: applied cycles (not below 0) and cycles to failure (above 0) | damage sum `n / N` |

The `Safety_Result` record has `Status`, `Argument`, `Reason`, `No_Load` and `Factor`. The array calls are in `Ricemath_Machdesign.Batch`; see below.

## Release notes

- 0.1.0: the four plain spring functions.
- Unreleased: the other spring functions, the contact, bolt, joint, stress, drive, fracture and fatigue functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
