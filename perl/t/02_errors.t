use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use Test::More;
use TestHelper;
use Math::RiceMath::Machdesign ();

# One invalid input for each function (NaN in each number): an exception object, or a first bad batch element.
my $nan     = 9**9**9 / 9**9**9;
my %invalid = (
    d => sub { return $nan },
    i => sub { return 0 },
    l => sub { return 0 },
    t => sub { return q{} },
    s => sub { return Math::RiceMath::Machdesign::Settings->new },
    o => sub { return $nan },
    a => sub { return [$nan] },
    q => sub { return [$nan] },
    L => sub { return [ [ $nan, $nan ] ] },
    w => sub { return [ [ $nan, 0, 1, 0, $nan ] ] },
);
my $count = 0;
for my $name (@Math::RiceMath::Machdesign::FUNCTIONS) {
    my $row    = Math::RiceMath::Machdesign::call_row($name);
    my @arg    = map { $invalid{ ( split /:/, $_, 2 )[0] }->() } split / /, $row->[0];
    my $call   = Math::RiceMath::Machdesign->can($name);
    my $result = eval { $call->(@arg) };
    my $error  = $@;
    if ( $row->[2] =~ /B/ ) {
        ok( ref $result eq 'HASH' && $result->{first_bad} && $result->{first_bad}{index} == 0, "$name: first bad element" );
    }
    else {
        isa_ok( $error, 'Math::RiceMath::Machdesign::Error', "$name with an invalid input" );
        ok( defined eval { $error->kind }, "$name: the error has a kind" );
    }
    $count++;
}
cmp_ok( $count, '>', 0, 'a function was called' );

sub failure {
    my ($code) = @_;
    eval { $code->(); 1 } and return;
    return $@;
}

my $e = failure( sub { Math::RiceMath::Machdesign::bolt_torque( 0.2, 0.01, -1 ) } );
is( $e->kind,     'OutOfRange', 'kind of a value out of range' );
is( $e->argument, 'force',      'argument of a value out of range' );
ok( defined $e->reason, 'the error has a reason field (the text can be empty)' );
like( "$e", qr/\AOutOfRange force/, 'the text of the error' );
$e = failure( sub { Math::RiceMath::Machdesign::von_mises_stress( $nan, 0, 0, 0, 0, 0 ) } );
is( $e->kind, 'NotFinite', 'kind of NaN' );
is( $e->code, 11,          'code of NaN' );
$e = failure( sub { Math::RiceMath::Machdesign::bolt_torque_batch( [1], [ 1, 2 ], [1] ) } );
is( $e->kind, 'LengthMismatch', 'batch lists of different length' );
$e = failure( sub { Math::RiceMath::Machdesign::bolt_torque( 'abc', 0.01, 1 ) } );
is( $e->kind, 'BadArgument', 'text is not a number' );
$e = failure( sub { Math::RiceMath::Machdesign::bolt_torque( 0.2, 0.01 ) } );
is( $e->kind, 'BadArgument', 'a missing input' );
$e = failure( sub { Math::RiceMath::Machdesign::bolt_torque( 0.2, 0.01, 1, { unknown => 1 } ) } );
is( $e->kind, 'BadArgument', 'an option that is not known' );
done_testing;
