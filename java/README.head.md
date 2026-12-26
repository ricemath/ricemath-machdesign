<!-- user-page -->
# machdesign for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/pages/under-construction.md#vb)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The package `com.ricemath.machdesign` calls a C library with the Foreign Function and Memory API. It needs
Java 22 or later and has no other dependency. All units are SI (m, kg, s, N, Pa, rad, K); an argument in another unit
has the unit in its name.

## Install

Build the C library from the source folder, then compile the package:

```
cargo build --release -p ricemath-machdesign-capi
javac --release 22 -d out $(find java/src java/generated -name '*.java')
```

Run a program with the class folder and the library file:

```
java --enable-native-access=ALL-UNNAMED -Dricemath.machdesign.library=target/release/libricemath_machdesign_capi.so -cp out Program
```

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```java
// example
import com.ricemath.machdesign.Machdesign;
import com.ricemath.machdesign.MachdesignException;
import com.ricemath.machdesign.Settings;
import com.ricemath.machdesign.Types.Measured;

public class Example {
    public static void main(String[] args) {
        System.out.println(Machdesign.boltTorque(0.2, 0.01, 10000.0));
        var u = Machdesign.boltTorqueU(new Measured(0.2, 0.02), new Measured(0.01, 0.0), new Measured(10000.0, 100.0));
        System.out.println(u.value() + " " + (u.stdDev() > 0));
        try {
            Machdesign.boltTorque(0.2, 0.01, -1.0);
        } catch (MachdesignException e) {
            System.out.println(e.kind() + " " + e.argument());
        }
        System.out.println(new Settings().get("constants.speed_of_light").value());
    }
}
```

```text
20.0
20.0 true
OutOfRange force
2.99792458E8
```

## How to read an error

A bad argument throws `MachdesignException`. `kind()` is the name of the kind, for example `OutOfRange` or `NotFinite`.
`argument()` is the name of the argument, and `reason()` tells why. A config text error has kind `Config...` and gives
`line()`, `start()` and `end()` of the fault. The settings stay as they were after an error.

## How to give an uncertainty

Use the method with the suffix `U` and give each argument as `new Measured(value, stdDev)`. An exact number has a
standard deviation of 0. The result has `value()`, `stdDev()` and `warning()` (null when there is none). With the
suffix `Propagate`, give the arguments as an array and a correlation matrix (or null for no correlation); the result
also has the `gradient()`, the derivative for each argument.

## Settings

A function that uses a constant of a paper has a form with a first argument of type `Settings`.

- `new Settings()` has the defaults. `Settings.fromYaml(text)` and `Settings.fromFile(path)` read the section
  `machdesign` of a YAML text. `Settings.fromEnvText(text)` reads `.env` text.
- `Settings.fromEnvironment(System.getenv())` reads the variables `RICEMATH_MACHDESIGN_*`.
- `get(key)`, `set(key, value, stdDev)`, `setFraction(key, num, den)` and `setNamed(key, set)` read and change a setting.
- `Settings.setDefault(settings)` sets the settings that the calls without a settings argument use.
- `yaml()` writes the settings as text, `describe()` lists each setting with its unit and citation, and
  `fingerprint()` gives a number for the settings.
