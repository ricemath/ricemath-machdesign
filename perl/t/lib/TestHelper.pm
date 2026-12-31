package TestHelper;
use strict;
use warnings;
use File::Basename ();
use File::Spec;
use Test::More;

our $VERSION = '0.1.0';

# The root of the source tree: the tests read the C header, the reference data and the config cases in place.
sub root {
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    return File::Spec->catdir( $here, '..', '..', '..' );
}

sub path {
    my @part = @_;
    return File::Spec->catfile( root(), @part );
}

# Only repository data tests skip; a missing file within a present folder remains a failure.
sub needs_folder {
    my ($folder) = @_;
    plan skip_all => "repository folder $folder/ is not in the CPAN archive" if !-d path($folder);
    return;
}

sub lines {
    my ( $file, $mode ) = @_;
    open my $handle, "<$mode", $file or BAIL_OUT("cannot read $file: $!");
    my @line = <$handle>;
    close $handle or BAIL_OUT("cannot read $file: $!");
    chomp @line;
    return @line;
}

# The names of the calls in the C header, without the prefix. The test stops when none is found.
sub header_names {
    my @name =
      map { /\Aint32_t rm_machdesign_(\w+)\(/ ? ($1) : () } lines( path(qw(capi include ricemath_machdesign.h)), ':encoding(UTF-8)' );
    BAIL_OUT('no function name found in the C header') if !@name;
    return @name;
}

1;
