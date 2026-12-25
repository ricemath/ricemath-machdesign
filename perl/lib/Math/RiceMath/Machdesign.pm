package Math::RiceMath::Machdesign;

use strict;
use warnings;

use Carp ();
use Config;
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_pointer buffer_to_scalar);
use Scalar::Util qw(looks_like_number blessed);
use Math::RiceMath::Machdesign::Error;
use Math::RiceMath::Machdesign::Functions ();

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ( @Math::RiceMath::Machdesign::Functions::EXPORT_OK, qw(settings set_default calibrations ffi check_status) );
our %EXPORT_TAGS = ( all => \@EXPORT_OK );

my $ERROR = 'Math::RiceMath::Machdesign::Error';
my ( $FFI, %CACHE, $DEFAULT );

# Folders of a build from source: the variable MATH_RICEMATH_MACHDESIGN_LIB (a file), CARGO_TARGET_DIR, then ../target.
sub _candidates {
    my $name = $^O eq 'darwin' ? 'libricemath_machdesign_capi.dylib' : 'libricemath_machdesign_capi.so';
    my $here = File::Spec->rel2abs( ( File::Spec->splitpath(__FILE__) )[1] );
    my @roots = grep { defined && length } ( $ENV{CARGO_TARGET_DIR} );
    push @roots, File::Spec->catdir( $here, ( File::Spec->updir ) x 5, 'target' );
    push @roots, File::Spec->catdir( $here, ( File::Spec->updir ) x 4, 'target' );
    my @found = grep { -f } map { my $r = $_; map { File::Spec->catfile( $r, $_, $name ) } qw(release debug) } @roots;
    @found = sort { ( stat $b )[9] <=> ( stat $a )[9] } @found;
    unshift @found, $ENV{MATH_RICEMATH_MACHDESIGN_LIB} if $ENV{MATH_RICEMATH_MACHDESIGN_LIB};
    return @found;
}

sub ffi {
    return $FFI if $FFI;
    Carp::croak('Math::RiceMath::Machdesign needs a 64 bit perl') if $Config{ptrsize} != 8;
    my @paths = _candidates();
    Carp::croak('library of ricemath-machdesign-capi not found; build it with cargo build --release -p ricemath-machdesign-capi')
        if !@paths;
    $FFI = FFI::Platypus->new( api => 2, lib => $paths[0] );
    return $FFI;
}

# A native function with a list of argument types; the object is made once for each C name and list.
sub native {
    my ( $name, @types ) = @_;
    my $key = join q{ }, $name, @types;
    return $CACHE{$key} //= ffi()->function( "rm_machdesign_$name" => \@types => 'sint32' );
}

# --- the C structure `rm_machdesign_detail`: kind, argument, reason, line, start, end (56 bytes) -------------------
sub new_detail { return "\0" x 56 }

sub check_status {
    my ( $status, $detail, %field ) = @_;
    return 1 if $status == 0;
    my ( $kind, $arg, $arg_len, $reason, $reason_len, $line, $start, $end ) = unpack 'l x4 Q Q Q Q L L L', $detail;
    my $argument = $arg    ? buffer_to_scalar( $arg,    $arg_len )    : q{};
    my $why      = $reason ? buffer_to_scalar( $reason, $reason_len ) : q{};
    if ( defined $field{text} && $line ) {
        $argument = substr $field{text}, $start, $end - $start;
    }
    elsif ( defined $field{key} && length $field{key} ) {
        $argument = $field{key};
    }
    die $ERROR->from_status( $status, argument => $argument, reason => $why, line => $line, file => $field{file} );
}

sub _number {
    my ( $value, $name ) = @_;
    $ERROR->throw( kind => 'BadArgument', argument => $name, reason => 'not a number' )
        if !defined $value || ref $value || !looks_like_number($value);
    return $value + 0;
}

# settings() is the settings of the program: defaults, the file of RICEMATH_CONFIG, then RICEMATH_MACHDESIGN_*.
sub settings {
    require Math::RiceMath::Machdesign::Settings;
    return $DEFAULT //= do {
        my $s = Math::RiceMath::Machdesign::Settings->new;
        $s = Math::RiceMath::Machdesign::Settings->from_file( $ENV{RICEMATH_CONFIG}, $s ) if $ENV{RICEMATH_CONFIG};
        $s->apply_environ( \%ENV );
        $s;
    };
}

sub set_default {
    my ($new) = @_;
    $ERROR->throw( kind => 'BadArgument', argument => 'settings', reason => 'not a Settings object' )
        if !blessed($new) || !$new->isa('Math::RiceMath::Machdesign::Settings');
    $DEFAULT = $new;
    return $new;
}

sub calibrations { return {%Math::RiceMath::Machdesign::Functions::CALIBRATIONS} }

# --- one call -------------------------------------------------------------------------------------------------------
sub _invoke {
    my ( $spec, @args ) = @_;
    my $opt = ref $args[-1] eq 'HASH' ? pop @args : {};
    my @lead = grep { $_ ne 'settings' } @{ $spec->{lead} };
    my @names = ( @lead, @{ $spec->{inputs} } );
    $ERROR->throw( kind => 'BadArgument', argument => 'arguments', reason => 'expected ' . scalar(@names) . ' arguments' )
        if @args != @names;
    my @lead_values = splice @args, 0, scalar @lead;
    my @numbers = map { _number( $args[$_], $spec->{inputs}[$_] ) } 0 .. $#args;
    my %known = map { $_ => 1 } qw(settings std_dev correlation);
    for my $name ( keys %{$opt} ) {
        $ERROR->throw( kind => 'BadArgument', argument => $name, reason => 'unknown option' ) if !$known{$name};
    }
    if ( defined $opt->{std_dev} || defined $opt->{correlation} ) {
        $ERROR->throw( kind => 'Unavailable', argument => $spec->{cname}, reason => 'no form with uncertain numbers' )
            if !$spec->{uncertain} || @lead;
        return _uncertain( $spec, \@numbers, $opt );
    }
    return _plain( $spec, \@lead_values, \@numbers, $opt->{settings} );
}

sub _lead_args {
    my ( $spec, $lead_values ) = @_;
    my ( @types, @args, @keep );
    my @lead_names = @{ $spec->{lead} };
    for my $kind (@lead_names) {
        next if $kind eq 'settings';
        my $value = shift @{$lead_values};
        if ( $kind eq 'key' ) {
            my $bytes = "$value";
            utf8::encode($bytes);
            push @keep, $bytes;
            push @types, 'opaque', 'size_t';
            push @args, scalar_to_pointer($bytes), length $bytes;
        }
        else {
            my $members = $Math::RiceMath::Machdesign::Functions::ENUMS{$kind};
            my $number  = exists $members->{ $value // q{} } ? $members->{$value} : $value;
            push @types, 'sint32';
            push @args,  int _number( $number, $kind );
        }
    }
    return ( \@types, \@args, \@keep );
}

sub _plain {
    my ( $spec, $lead_values, $numbers, $settings ) = @_;
    my ( @types, @args );
    if ( grep { $_ eq 'settings' } @{ $spec->{lead} } ) {
        my $use = $settings // settings();
        push @types, 'opaque';
        push @args,  $use->_address;
    }
    my ( $lt, $la, $keep ) = _lead_args( $spec, [ @{$lead_values} ] );
    push @types, @{$lt}, ('double') x @{$numbers};
    push @args,  @{$la}, @{$numbers};
    my @out  = (0.0) x @{ $spec->{outputs} };
    my @flag = (0) x $spec->{flags};
    push @types, ('double*') x @out, ('sint32*') x @flag, 'opaque';
    my $detail = new_detail();
    my $status = native( $spec->{cname}, @types )->( @args, ( map { \$_ } @out ), ( map { \$_ } @flag ), scalar_to_pointer($detail) );
    check_status( $status, $detail );
    return $out[0] if @out == 1;
    my %result;
    @result{ @{ $spec->{outputs} } } = @out;
    return \%result;
}

sub _uncertain {
    my ( $spec, $values, $opt ) = @_;
    my $n   = @{$values};
    my $sds = $opt->{std_dev} // [ (0) x $n ];
    $ERROR->throw( kind => 'BadArgument', argument => 'std_dev', reason => "expected a list of $n numbers" )
        if ref $sds ne 'ARRAY' || @{$sds} != $n;
    my @sd = map { _number( $sds->[$_], 'std_dev' ) } 0 .. $n - 1;
    my $out    = "\0" x 40;
    my $detail = new_detail();
    my $status;
    if ( defined $opt->{correlation} ) {
        my $rows = $opt->{correlation};
        $ERROR->throw( kind => 'BadCorrelation', argument => 'correlation', reason => "expected a $n x $n matrix" )
            if ref $rows ne 'ARRAY' || @{$rows} != $n || grep { ref $_ ne 'ARRAY' || @{$_} != $n } @{$rows};
        my $v = pack 'd*', @{$values};
        my $s = pack 'd*', @sd;
        my $c = pack 'd*', map { @{$_} } @{$rows};
        my $g = "\0" x ( 8 * $n );
        $status = native( "$spec->{cname}_propagate", ('opaque') x 6 )
            ->( map { scalar_to_pointer($_) } $v, $s, $c, $out, $g, $detail );
    }
    else {
        my $in = pack 'd*', map { ( $values->[$_], $sd[$_] ) } 0 .. $n - 1;
        $status = native( "$spec->{cname}_u", ('opaque') x 3 )->( map { scalar_to_pointer($_) } $in, $out, $detail );
    }
    check_status( $status, $detail );
    my ( $value, $std_dev, $kind, $name, $name_len ) = unpack 'd d l x4 Q Q', $out;
    my $warning;
    if ($kind) {
        my %kind_name = ( 1 => 'near_limit', 2 => 'outside_calibration' );
        $warning = { kind => $kind_name{$kind} // 'unknown', input => $name ? buffer_to_scalar( $name, $name_len ) : q{} };
    }
    return { value => $value, std_dev => $std_dev, warning => $warning };
}

# Install the functions in the caller on request (the generated file holds the subs).
sub import_functions {
    my ($class) = @_;
    return @Math::RiceMath::Machdesign::Functions::EXPORT_OK;
}

{
    no strict 'refs';    ## no critic (ProhibitNoStrict)
    for my $name (@Math::RiceMath::Machdesign::Functions::EXPORT_OK) {
        *{$name} = \&{"Math::RiceMath::Machdesign::Functions::$name"};
    }
}

1;
