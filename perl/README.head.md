<!-- user-page -->
# machdesign for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

Formulas for machine design: stress, springs, bolts, gears, bearings, fatigue and more. Each number that a paper
measured or a designer chose is a setting with a citation, and each function can give the standard deviation of its
result. The distribution `Math::RiceMath::Machdesign` calls a C library with `FFI::Platypus`. It needs Perl 5.30 or
later, `FFI::Platypus` 2.00 or later and `FFI::CheckLib`. All units are SI (m, kg, s, N, Pa, rad, K); an input in
another unit has the unit in its name.

## Install

Install the Perl distribution from CPAN:

```sh
cpanm Math::RiceMath::Machdesign
```

The C library is separate. Get the source from
[the repository](https://github.com/ricemath/ricemath-machdesign), then build the C library:

```
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-machdesign-capi
```

For an install from the source folder:

```sh
cd perl
perl Makefile.PL
make
make test
make install
```

Set `PLRMATHMACHDESIGN_LIB` to the file of the C library (for example `target/release/libricemath_machdesign_capi.so`)
when the library is not in a folder that the system searches. Linux uses `libricemath_machdesign_capi.so`,
macOS uses `libricemath_machdesign_capi.dylib`, and Windows uses `ricemath_machdesign_capi.dll`. The loader checks
this variable first, then optional `Alien::RiceMath`, then system folders through `FFI::CheckLib`, then the
repository target folder. `Alien::RiceMath` is not required. For a run before `make install`, use
`perl -Iperl/lib program.pl` from the source folder.

## A first call

The torque of a bolt for a nut factor of 0.2, a diameter of 0.01 m and a force of 10000 N.

```perl
# example
use strict;
use warnings;
use Math::RiceMath::Machdesign qw(bolt_torque);
use Math::RiceMath::Machdesign::Settings;

print bolt_torque( 0.2, 0.01, 10000 ), "\n";
my $u = bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0.02, 0, 100 ] } );
print "$u->{value} ", ( $u->{std_dev} > 0 ? 'yes' : 'no' ), "\n";
eval { bolt_torque( 0.2, 0.01, -1 ); 1 } or print $@->kind, ' ', $@->argument, "\n";
print Math::RiceMath::Machdesign::Settings->new->get('constants.speed_of_light')->{value}, "\n";
```

```text
20
20 yes
OutOfRange force
299792458
```

## How to read an error

A call with a bad input dies with an object of the class `Math::RiceMath::Machdesign::Error`. In `eval`, the object is
in `$@`. `kind` is the name of the kind, for example `OutOfRange` or `NotFinite`. `argument` is the name of the
input and `reason` gives more text when the library has it (it can be empty). A config text error has a kind that starts with `Config` and gives `line`, `start` and
`end` of the fault. A call that dies does not change the settings. Printing the object gives the kind, the input and the
reason.

## How to give an uncertainty

Add the option `std_dev` as a hash reference after the inputs. Its value is a list with one standard deviation for each
input, or a hash reference with the names of the inputs (an input that is not named has a standard deviation of 0).
The result is a hash reference with `value`, `std_dev` and `warning` (undef when there is none; else a hash reference
with `kind` and `input`). With the option `correlation`, a list of lists (one row for each input), the result also has
`gradient`, the derivative for each input. Only a function with inputs that are all numbers has the option; the call
with an uncertainty uses the built-in default settings.

## Settings

A function that uses a constant of a paper takes the option `settings`. The `_with` form of a function takes the
settings object as its first input.

- `Math::RiceMath::Machdesign::Settings->new` has the defaults. `from_yaml($text)` and `from_file($path)` read the
  section `machdesign` of a YAML text. `from_env_text($text)` reads `.env` text.
- `from_environment(\%ENV)` reads the variables `RICEMATH_MACHDESIGN_*`.
- `get($key)` gives a hash reference with `value` and `std_dev`. `set($key, $value, $std_dev)`,
  `set_fraction($key, $num, $den)` and `set_named($key, $set)` change a setting and give the object back.
- `Math::RiceMath::Machdesign::Settings->set_default($settings)` sets the settings that the calls without the
  option use. `set_default(undef)` removes them.
- `yaml` writes the settings as text, `describe` lists each setting with its unit and citation, `validate` checks
  all values and `fingerprint` gives a number for the settings.

```perl
use Math::RiceMath::Machdesign qw(endurance_limit_estimate);
use Math::RiceMath::Machdesign::Settings;

my $s = Math::RiceMath::Machdesign::Settings->from_yaml("machdesign:\n  endurance_limit.ratio: 0.45\n");
print endurance_limit_estimate( 8.0e8, { settings => $s } ), "\n";
```

```text
360000000
```

## Arrays

A function with the name `<name>_batch` takes one list reference for each input, all of the same length. It gives a
hash reference with `values` (a list) and `first_bad` (undef, or a hash reference with `index` and `kind` of the first
element that gave an error).
