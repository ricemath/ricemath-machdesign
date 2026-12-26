<!-- user-page -->
# ricemath_machdesign for Ada

Machine design formulas for Ada 2022. Units are SI (Pa, m, N, rad). The Ada code is a port of the formulas of the
Rust library `ricemath-machdesign`. It is not a binding: it needs no C library.

This version has the spring functions only. The other modules (stress, fatigue, contact, bolt, drive, fracture,
joint), settings and uncertain numbers are not in the Ada library yet.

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
with Ricemath_Machdesign;        use Ricemath_Machdesign;
with Ricemath_Machdesign.Spring;

procedure Spring_Example is
   R : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 10.0);
   B : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 0.0);
begin
   if Succeeded (R) then
      Ada.Text_IO.Put_Line ("rate:" & Long_Float'Image (R.Value));
   end if;
   if not Succeeded (B) then
      Ada.Text_IO.Put_Line ("error: " & Message (B));
   end if;
end Spring_Example;
```

Output:

```
rate: 3.90625000000000E+03
error: argument `na` is outside its range
```

## How to read an error

Each function gives a `Result` record. It never raises an exception for a bad input. Look at `Status`:
`Ok`, `Out_Of_Range` (the argument is outside the range of the formula), `Not_Finite` (an input or the result is
NaN or infinite) or `Bad_Setting`. `Names.To_String (R.Argument)` is the name of the argument and `Message (R)` is
a plain sentence. When `Status` is not `Ok`, `Value` is 0.0.

## Uncertainty and settings

Not available in this version.

## Functions

| Function | Inputs | Result |
| --- | --- | --- |
| `Helical_Spring_Direct_Shear_Factor (C)` | `C` spring index, above 0 | direct shear factor `(2 C + 1) / (2 C)` |
| `Helical_Spring_Stress (Force, D_Mean, D)` | force in N, mean coil diameter in m, wire diameter in m (both above 0) | shear stress in Pa |
| `Helical_Spring_Stress_K (Force, D_Mean, D, K)` | as above, and a factor `K` above 0 | shear stress in Pa |
| `Helical_Spring_Rate (G, D, D_Mean, Na)` | shear modulus in Pa, wire and mean diameter in m, active coils (all above 0) | spring rate in N/m |

## Release notes

- 0.1.0: the four plain spring functions.
