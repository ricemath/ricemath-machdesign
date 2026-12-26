use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
require "$Bin/lib_header.pl";    ## no critic (RequireBarewordIncludes)
use Math::RiceMath::Machdesign qw(:all);
use Math::RiceMath::Machdesign::Settings;

my $header = header_functions();
my @names  = sort keys %{$header};
cmp_ok( scalar @names, '>', 0, 'the header lists functions' );

my %wrapped = %Math::RiceMath::Machdesign::Functions::FUNCTIONS;
my %open    = map { $_ => 1 } @Math::RiceMath::Machdesign::Functions::OPEN_FORMS;
cmp_ok( scalar keys %wrapped, '>', 0, 'the generated file lists functions' );

# Names of the settings calls and the Perl method of each.
my %method = (
    settings_size           => 'new',
    settings_align          => 'new',
    settings_default        => 'new',
    settings_get            => 'get',
    settings_set            => 'set',
    settings_set_fraction   => 'set_fraction',
    settings_set_named      => 'set',
    settings_apply_yaml     => 'apply_yaml',
    settings_apply_env_text => 'apply_env_text',
    settings_apply_env_var  => 'apply_environ',
    settings_yaml           => 'yaml',
    settings_fingerprint    => 'fingerprint',
    settings_validate       => 'validate',
    settings_info_count     => 'describe',
    settings_info           => 'describe',
);
for my $name (@names) {
    if ( $name =~ /^settings_/ ) {
        ok( $method{$name} && Math::RiceMath::Machdesign::Settings->can( $method{$name} ), "settings call $name has a method" );
    }
    elsif ( $name =~ /_(?:u|propagate|batch)$/ ) {
        next;
    }
    else {
        ( my $base = $name ) =~ s/_with$//;
        ok( $wrapped{$name} || $wrapped{$base} || $open{$name} || $open{$base}, "$name is wrapped or named as open" );
    }
}

# Each function with a `_u` or `_propagate` form in the header has the uncertain form in Perl.
for my $name (@names) {
    next if $name !~ /^(\w+?)_(?:u|propagate)$/;
    my $base = $1;
    next if $open{$base};
    ok( $wrapped{$base} && $wrapped{$base}{uncertain}, "$base has the uncertain form" );
}

# Each wrapped function has a C function of the same name in the header, and is a callable sub.
for my $name ( sort keys %wrapped ) {
    ok( exists $header->{ $wrapped{$name}{cname} }, "$name: C function $wrapped{$name}{cname} is in the header" );
    ok( Math::RiceMath::Machdesign->can($name),     "$name is a sub" );
}
done_testing;
