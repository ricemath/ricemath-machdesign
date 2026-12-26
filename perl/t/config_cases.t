use strict;
use warnings;
use Test::More;
use File::Spec;
use FindBin qw($Bin);
require "$Bin/lib_header.pl";    ## no critic (RequireBarewordIncludes)
use Math::RiceMath::Machdesign::Settings;

# spec/config_cases.tsv: id, form, text, expect, checks. Each case starts from the default settings.
my @rows = grep { length && !/^\#/ } split /\n/, slurp( File::Spec->catfile( root(), 'spec', 'config_cases.tsv' ) );
cmp_ok( scalar @rows, '>', 0, 'cases found' );
for my $row (@rows) {
    my ( $id, $form, $raw, $expect, $checks ) = split /\t/, $row, -1;
    next if $id eq 'id';
    my $text = $raw;
    $text =~ s/\\n/\n/g;
    $text =~ s/\\r/\r/g;
    $text =~ s/\\t/\t/g;
    my $s       = Math::RiceMath::Machdesign::Settings->new;
    my $method  = $form eq 'yaml' ? 'apply_yaml' : 'apply_env_text';
    my $applied = eval { $s->$method($text) };
    my $error   = $@;
    my @w       = split / /, $expect;

    if ( $w[0] eq 'ok' ) {
        is( $applied, $w[1], "$id: applied $w[1]" ) or diag("$error");
    }
    else {
        isa_ok( $error, 'Math::RiceMath::Machdesign::Error', "$id: error" );
        is( eval { $error->kind }, $w[1], "$id: kind $w[1]" );
        is( eval { $error->line }, $w[2], "$id: line $w[2]" );
    }
    for my $check ( grep { length } split /;/, $checks // q{} ) {
        my ( $key, $vals ) = split /=/, $check;
        my ( $v,   $sd )   = split / /, $vals;
        my $got = $s->get($key);
        is( $got->{value} + 0,   $v + 0,  "$id: $key value" );
        is( $got->{std_dev} + 0, $sd + 0, "$id: $key std_dev" );
    }
}
done_testing;
