use strict;
use warnings;
use Test::More;
use File::Temp                 qw(tempfile);
use Math::RiceMath::Machdesign qw(:all);
use Math::RiceMath::Machdesign::Settings;

my $s = Math::RiceMath::Machdesign::Settings->new;
is( $s->get('constants.speed_of_light')->{value}, 299792458, 'default value' );

$s->set( 'constants.gravitational_constant', [ 6.7e-11, 1e-14 ] );
is( $s->get('constants.gravitational_constant')->{std_dev}, 1e-14, 'set with a standard deviation' );
like( $s->yaml, qr/machdesign:/, 'yaml starts the section' );

my $copy = $s->copy;
$copy->set( 'constants.speed_of_light', 3e8 );
is( $s->get('constants.speed_of_light')->{value}, 299792458, 'a copy is independent' );

my ( $fh, $path ) = tempfile( UNLINK => 1 );
print {$fh} "machdesign:\n  constants.speed_of_light: 3e8\n";
close $fh or die $!;
my $f = Math::RiceMath::Machdesign::Settings->from_file($path);
is( $f->get('constants.speed_of_light')->{value}, 3e8, 'from a file' );
like( $f->describe, qr/origin: file \Q$path\E/, 'describe names the file' );
is( $f->describe( as_hash => 1 )->{'constants.speed_of_light'}{origin}, "file $path", 'origin in the hash' );

my $e = Math::RiceMath::Machdesign::Settings->from_env( { RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT => '3e8', OTHER => 'x' } );
is( $e->get('constants.speed_of_light')->{value}, 3e8, 'from the variables' );
like( $e->describe, qr/origin: environment variable RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT/, 'describe names the variable' );

eval { Math::RiceMath::Machdesign::Settings->from_file('/no/such/file.yml') };
is( ref $@, 'Math::RiceMath::Machdesign::Error', 'a missing file is an error object' );
eval { $s->get('no.such.key') };
is( $@->kind, 'UnknownKey', 'unknown key' );
ok( length $@->reason || length $@->argument, 'the error has an argument or a reason' );
eval { $s->set( 'size_factor', 'no_such_set' ) };
is( $@->kind, 'UnknownSet', 'unknown set' );
$s->set( 'size_factor', 'nasa_rp1123' );
is( $s->fingerprint, $s->copy->fingerprint, 'a copy has the same fingerprint' );
ok( $s->validate, 'validate' );

# set_default changes the settings of the calls without settings option.
my $before = endurance_limit_estimate(600e6);
my $own    = Math::RiceMath::Machdesign::Settings->new;
is( endurance_limit_estimate( 600e6, { settings => $own } ), $before, 'settings option, default numbers' );
set_default($own);
is( settings(), $own, 'set_default' );
eval { set_default('x') };
is( $@->kind, 'BadArgument', 'set_default refuses other objects' );
done_testing;
