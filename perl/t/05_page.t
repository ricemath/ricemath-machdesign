use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use File::Spec;
use File::Temp ();
use Test::More;
use TestHelper;

# The example of perl/README.md runs and prints the text that follows it.
my $page = join "\n", TestHelper::lines( TestHelper::path( 'perl', 'README.md' ), ':encoding(UTF-8)' ), q{};
like( $page, qr/<!-- user-page -->/, 'the page has its mark' );
my ($code) = $page =~ /```perl\n(# example\n.*?)```/s;
ok( defined $code, 'the page has an example' ) or BAIL_OUT('no example');
my ($expected) = $page =~ /```text\n(.*?)```/s;
ok( defined $expected, 'the page has an output block' ) or BAIL_OUT('no output');
my $file = File::Temp->new( SUFFIX => '.pl' );
print {$file} $code;
close $file or BAIL_OUT("cannot write $file: $!");
my $lib = File::Spec->catdir( TestHelper::root(), 'perl', 'lib' );
open my $run, '-|', $^X, "-I$lib", $file->filename or BAIL_OUT("cannot run the example: $!");
my $output = do { local $/ = undef; <$run> };
close $run;
is( $?,      0,         'the example ends without an error' );
is( $output, $expected, 'the output is the text of the page' );
done_testing;
