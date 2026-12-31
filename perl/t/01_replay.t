use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use Test::More;
use TestHelper;
use Math::RiceMath::Machdesign ();

# Replay of the reference data of tests/data/*.tsv (read in place, the same files as the other languages): a row whose
# name is a function of the package with only number inputs is called and compared with the reference.
TestHelper::needs_folder('tests');
my $dir  = TestHelper::path( 'tests', 'data' );
my @file = sort glob "$dir/*.tsv";
BAIL_OUT("no reference data in $dir") if !@file;
my $rows = 0;
for my $file (@file) {
    for my $line ( TestHelper::lines( $file, ':encoding(UTF-8)' ) ) {
        next if $line =~ /\A#/;
        my @field = split /\t/, $line;
        next if @field < 3;
        ( my $name = $field[0] ) =~ s/[0-9]+\z//;
        my $row   = Math::RiceMath::Machdesign::call_row($name) or next;
        my @input = split /,/, $field[1];
        my @kind  = map { ( split /:/, $_, 2 )[0] } split / /, $row->[0];
        next if @kind != @input || grep { $_ ne 'd' } @kind;
        my $got  = Math::RiceMath::Machdesign->can($name)->(@input);
        my @out  = map { ( split /:/, $_, 2 )[1] } split / /, $row->[1];
        my @got  = ref $got eq 'HASH' ? @{$got}{@out} : ($got);
        my @want = split /,/, $field[2];
        cmp_ok( scalar @got, '>=', scalar @want, "$field[0]: outputs" );

        for my $i ( 0 .. $#want ) {
            my ( $g, $w ) = ( $got[$i] + 0, $want[$i] + 0 );
            ok( $g == $w || abs( $g - $w ) <= 1e-9 * ( abs($w) > 1e-12 ? abs($w) : 1e-12 ), "$field[0]\[$i]: $g vs $w" );
        }
        $rows++;
    }
}
cmp_ok( $rows, '>', 0, 'a reference row matched a function' );
diag("replay: $rows reference rows");
done_testing;
