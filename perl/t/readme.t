use strict;
use warnings;
use Test::More;
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
require "$Bin/lib_header.pl";    ## no critic (RequireBarewordIncludes)

# Each perl block of the user page runs; its output must equal the text block that follows it.
my $page = slurp( File::Spec->catfile( root(), 'perl', 'README.md' ) );
like( $page, qr/^<!-- user-page -->/, 'the page has the mark' );
my @pairs = $page =~ /```perl\n(.*?)```\n\n```text\n(.*?)```/gs;
cmp_ok( scalar @pairs, '>=', 8, 'the page has examples with output' );
my $lib = File::Spec->catdir( root(), 'perl', 'lib' );
while ( my ( $code, $want ) = splice @pairs, 0, 2 ) {
    my ( $fh, $file ) = tempfile( UNLINK => 1 );
    print {$fh} $code;
    close $fh or die $!;
    my $got = qx{"$^X" "-I$lib" "$file" 2>&1};
    is( $got, $want, 'example output: ' . ( split /\n/, $code )[0] );
}
done_testing;
