use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use Test::More;
use Math::RiceMath::Machdesign qw(bolt_torque tresca_stress octahedral_shear_stress);

# The option std_dev (the form `_u`) and the option correlation (the form `_propagate`), by the rules of spec/uncertainty.md.
sub near {
    my ( $got, $want, $name ) = @_;
    return ok( abs( $got - $want ) <= 1e-6 * abs($want), $name ) || diag("got $got want $want");
}

my $u = bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0.02, 0, 100 ] } );
near( $u->{value},   bolt_torque( 0.2, 0.01, 10000 ),                              'the value of the uncertain call is the plain value' );
near( $u->{std_dev}, sqrt( ( 0.01 * 10000 * 0.02 )**2 + ( 0.2 * 0.01 * 100 )**2 ), 'standard deviation of a product' );
ok( !defined $u->{warning}, 'no warning' );
my $named = bolt_torque( 0.2, 0.01, 10000, { std_dev => { k => 0.02, force_n => 100 } } );
is( $named->{std_dev}, $u->{std_dev}, 'standard deviations by name' );
my $exact = bolt_torque( 0.2, 0.01, 10000, { std_dev => undef } );
is( $exact->{std_dev}, 0, 'exact inputs give a standard deviation of 0' );

my $p = bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0.02, 0, 100 ], correlation => undef } );
near( $p->{std_dev}, $u->{std_dev}, 'no correlation is the same as independent inputs' );
is( scalar @{ $p->{gradient} }, 3, 'a gradient for each input' );
near( $p->{gradient}[0], 0.01 * 10000, 'gradient of the nut factor' );
near( $p->{gradient}[2], 0.2 * 0.01,   'gradient of the force' );
my $c = bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0.02, 0, 100 ], correlation => [ [ 1, 0, 0.5 ], [ 0, 1, 0 ], [ 0.5, 0, 1 ] ] } );
ok( $c->{std_dev} > $u->{std_dev}, 'a positive correlation raises the standard deviation of a product' );

my $t = tresca_stress( 3e8, 1e8, 0, { std_dev => [ 1e6, 1e6, 0 ] } );
ok( $t->{std_dev} > 0, 'another function' );
my $o = octahedral_shear_stress( 3e8, 1e8, -1e8, { std_dev => [ 1e6, 1e6, 1e6 ] } );
ok( $o->{std_dev} > 0 && exists $o->{warning}, 'the result has a standard deviation and a warning field' );

sub failure {
    my ($code) = @_;
    eval { $code->(); 1 } and return;
    return $@;
}
my $e = failure( sub { bolt_torque( 0.2, 0.01, 10000, { std_dev => [ -1, 0, 0 ] } ) } );
is( $e->kind, 'BadStdDev', 'a negative standard deviation' );
$e = failure( sub { bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 1, 0 ] } ) } );
is( $e->kind, 'BadArgument', 'a list of the wrong length' );
$e = failure( sub { bolt_torque( 0.2, 0.01, 10000, { std_dev => { nothing => 1 } } ) } );
is( $e->kind, 'BadArgument', 'a name that is not an input' );
$e = failure( sub { bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0, 0, 0 ], correlation => [ [1] ] } ) } );
is( $e->kind, 'BadArgument', 'a correlation of the wrong size' );
$e =
  failure( sub { bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0, 0, 0 ], correlation => [ [ 1, 2, 0 ], [ 2, 1, 0 ], [ 0, 0, 1 ] ] } ) } );
is( $e->kind, 'BadCorrelation', 'a correlation outside -1 and 1' );
$e =
  failure( sub { Math::RiceMath::Machdesign::marin_endurance_limit( 3e8, undef, undef, undef, undef, undef, undef, { std_dev => [0] } ) } );
is( $e->kind, 'BadArgument', 'no uncertain form for a function with optional inputs' );
done_testing;
