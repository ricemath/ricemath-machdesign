# Helpers for the tests: read the C header and the reference data in place.
use strict;
use warnings;
use File::Spec;
use File::Basename qw(dirname);

sub root { return File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), File::Spec->updir, File::Spec->updir ) ) }

sub slurp {
    my ($path) = @_;
    open my $in, '<:encoding(UTF-8)', $path or die "cannot read $path: $!";
    local $/ = undef;
    return scalar <$in>;
}

# Names of the C functions of the header (without the prefix), with the text of their arguments.
sub header_functions {
    my $text = slurp( File::Spec->catfile( root(), 'capi', 'include', 'ricemath_machdesign.h' ) );
    my %f;
    while ( $text =~ /^int32_t rm_machdesign_(\w+)\(([^)]*)\);/mg ) { $f{$1} = $2 }
    return \%f;
}
1;
