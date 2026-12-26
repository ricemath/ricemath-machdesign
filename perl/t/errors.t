use strict;
use warnings;
use Test::More;
use Math::RiceMath::Machdesign qw(:all);

my %spec = %Math::RiceMath::Machdesign::Functions::FUNCTIONS;
cmp_ok( scalar keys %spec, '>', 0, 'functions found' );
my $nan = 9**9**9 - 9**9**9;
for my $name ( sort keys %spec ) {
    my $s    = $spec{$name};
    my @args = map { $_ eq 'key' ? 'nasa_rp1123' : $_ eq 'settings' ? () : 0 } @{ $s->{lead} };
    push @args, (1.0) x @{ $s->{inputs} };
    $args[-1] = $nan;
    eval { Math::RiceMath::Machdesign->can($name)->(@args) };
    my $err = $@;
    isa_ok( $err, 'Math::RiceMath::Machdesign::Error', "$name: not finite" );
    is( eval { $err->kind }, 'NotFinite', "$name: kind NotFinite" );
}

eval { bolt_torque( 1, 1 ) };
is( $@->kind, 'BadArgument', 'wrong count of arguments' );
eval { bolt_torque( 1, 1, 'abc' ) };
is( $@->kind, 'BadArgument', 'text is not a number' );
eval { bolt_torque( 1, 1, 1, { bad => 1 } ) };
is( $@->kind, 'BadArgument', 'unknown option' );
eval { bolt_torque( 1, 1, 1, { std_dev => [ 1, 1 ] } ) };
is( $@->kind, 'BadArgument', 'std_dev of the wrong length' );
eval { bolt_torque( 1, 1, 1, { std_dev => [ -1, 0, 0 ] } ) };
is( $@->kind, 'BadStdDev', 'negative standard deviation' );
eval { bolt_torque( 1, 1, 1, { std_dev => [ 0, 0, 0 ], correlation => [ [1] ] } ) };
is( $@->kind, 'BadCorrelation', 'wrong matrix' );
eval { helical_spring_active_coils( 'NO_SUCH', 10 ) };
is( ref $@, 'Math::RiceMath::Machdesign::Error', 'unknown enum name is an error' );
like( "$@", qr/\S/, 'the error has a text' );
done_testing;
