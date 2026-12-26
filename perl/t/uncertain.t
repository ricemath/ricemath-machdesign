use strict;
use warnings;
use Test::More;
use Math::RiceMath::Machdesign qw(:all);

my $a = bolt_torque( 0.2, 0.01, 1000, { std_dev => [ 0.02, 0, 0 ] } );
is( $a->{value}, 2, 'value' );
cmp_ok( abs( $a->{std_dev} - 0.2 ), '<', 1e-12, 'std_dev' );
ok( !defined $a->{warning}, 'no warning' );

my @eye = ( [ 1, 0, 0 ], [ 0, 1, 0 ], [ 0, 0, 1 ] );
my $sd  = [ 0.02, 0.001, 0 ];
my $b   = bolt_torque( 0.2, 0.01, 1000, { std_dev => $sd } );
my $c   = bolt_torque( 0.2, 0.01, 1000, { std_dev => $sd, correlation => \@eye } );
is( $c->{std_dev}, $b->{std_dev}, 'identity correlation gives the plain rule' );
my $d = bolt_torque( 0.2, 0.01, 1000, { std_dev => $sd, correlation => [ [ 1, 1, 0 ], [ 1, 1, 0 ], [ 0, 0, 1 ] ] } );
cmp_ok( $d->{std_dev}, '>', $b->{std_dev}, 'positive correlation raises the std_dev' );
eval { helical_spring_active_coils( 'SQUARED', 10, { std_dev => [0] } ) };
is( $@->kind, 'Unavailable', 'a function without the form refuses std_dev' );
is( helical_spring_active_coils( 'SQUARED', 10 ), 8, 'enum by name' );
is( helical_spring_active_coils( 2,         10 ), 8, 'enum by number' );
done_testing;
