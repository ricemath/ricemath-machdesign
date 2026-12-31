use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use Test::More;
use TestHelper;
use Math::RiceMath::Machdesign ();

# Each call of the C header is a function of the package; a call with `_u` and `_propagate` has the option std_dev.
TestHelper::needs_folder('capi');
my @names     = TestHelper::header_names();
my %in_header = map { $_ => 1 } @names;
my %open      = %{ Math::RiceMath::Machdesign::open_calls() };
my ( $plain, $uncertain ) = ( 0, 0 );
for my $name (@names) {
    next if $name =~ /\Asettings_/ || $name =~ /_(?:u|propagate)\z/ || $open{$name};
    ok( Math::RiceMath::Machdesign->can($name), "function for $name" );
    my $row = Math::RiceMath::Machdesign::call_row($name);
    ok( $row, "row for $name" ) or next;
    $plain++;
    if ( $in_header{"${name}_u"} ) {
        ok( $in_header{"${name}_propagate"}, "$name: _u has _propagate" );
        like( $row->[2], qr/u/, "$name: the row has the uncertain forms" );
        $uncertain++;
    }
    else {
        unlike( $row->[2], qr/u/, "$name: no uncertain forms in the header" );
    }
}
for my $name (@names) {
    next if $name !~ /\A(.+)_u\z/;
    ok( $in_header{$1}, "_u has a plain call: $name" );
}
for my $name ( keys %open ) {
    ok( $in_header{$name},   "open call $name is in the header" );
    ok( length $open{$name}, "open call $name has a reason" );
}
my %generated = map { $_ => 1 } @Math::RiceMath::Machdesign::FUNCTIONS;
is( scalar keys %generated, $plain, 'the package has no function that the header does not have' );
cmp_ok( $plain,     '>', 0, 'a plain call was checked' );
cmp_ok( $uncertain, '>', 0, 'a call with uncertain forms was checked' );
for my $method (
    qw(new from_yaml from_env_text from_file from_environment get set set_fraction set_named set_default
    get_default apply_yaml apply_env_text apply_environment yaml fingerprint validate describe info)
  )
{
    ok( Math::RiceMath::Machdesign::Settings->can($method), "Settings has $method" );
}
done_testing;
