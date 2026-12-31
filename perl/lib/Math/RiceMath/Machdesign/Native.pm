package Math::RiceMath::Machdesign::Native;
use strict;
use warnings;
use Config;
use Encode         ();
use File::Basename ();
use File::Spec;
use FFI::CheckLib ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use Scalar::Util          qw(looks_like_number);
use Math::RiceMath::Machdesign::Error;
use Math::RiceMath::Machdesign::Generated;

our $VERSION = '0.1.0';

# The only code that calls the C library. A call is a row of text of the generated module: the kind of each input
# and each output. This file has no code for a single function.

my $DETAIL_SIZE   = 56;
my $UNCERTAIN_LEN = 40;
my ( $ffi, %function, %size );

sub _fail {
    my ( $argument, $reason, $code ) = @_;
    return Math::RiceMath::Machdesign::Error->throw(
        code     => $code // 4,
        argument => $argument,
        reason   => $reason,
    );
}

sub _repository_library {
    my $root = File::Spec->rel2abs( File::Spec->catdir( File::Basename::dirname(__FILE__), ('..') x 5 ) );
    return if !-f File::Spec->catfile( $root, 'Cargo.toml' ) || !-d File::Spec->catdir( $root, 'capi' );
    my $target = File::Spec->rel2abs( $ENV{CARGO_TARGET_DIR} // 'target', $root );
    for my $profile (qw(debug release)) {
        for my $name (qw(libricemath_machdesign_capi.so libricemath_machdesign_capi.dylib ricemath_machdesign_capi.dll)) {
            my $file = File::Spec->catfile( $target, $profile, $name );
            return $file if -f $file;
        }
    }
    return;
}

sub _alien_library {
    return if !eval { require Alien::RiceMath; 1 };
    my @paths = eval { Alien::RiceMath->dynamic_libs };
    return ( grep { defined && -f } @paths )[0];
}

sub _library_path {
    my $path = $ENV{PLRMATHMACHDESIGN_LIB};
    return $path if defined $path && length $path && -f $path;
    if ( !defined $path || !length $path ) {
        $path = _alien_library() // FFI::CheckLib::find_lib( lib => 'ricemath_machdesign_capi' ) // _repository_library();
        return $path if defined $path && -f $path;
    }
    die "machdesign: install ricemath-machdesign-capi (or optional Alien::RiceMath), FFI::Platypus and FFI::CheckLib; "
      . "set PLRMATHMACHDESIGN_LIB to the C library file\n";
}

sub _ffi {
    return $ffi if $ffi;
    $Config{ptrsize} == 8 or die "machdesign: a 64-bit perl is needed\n";
    my $path = _library_path();
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

# The function `rm_machdesign_<cname>` with the given types; it returns the status.
sub function {
    my ( $cname, @types ) = @_;
    return $function{$cname} //= _ffi()->function( "rm_machdesign_$cname" => \@types => 'sint32' );
}

# A call with no argument that returns a size.
sub size_call {
    my ($cname) = @_;
    return $size{$cname} //= _ffi()->function( "rm_machdesign_$cname" => [] => 'size_t' )->call;
}

# The address of the memory of a scalar. The argument is used as it is (not copied), so the address stays valid.
sub pointer {
    my ($address) = scalar_to_buffer( $_[0] );
    return $address;
}

# A fresh zero buffer of $size bytes (one more is kept at the end, so a pointer is never null).
sub zeros {
    my ($size) = @_;
    return "\0" x ( $size + 1 );
}

# A buffer that holds the bytes of a block at an address that is a multiple of the alignment of the settings.
# It returns a reference to the buffer (the caller keeps it alive), the address of the block and the offset of the
# block in the buffer.
sub aligned {
    my ($bytes) = @_;
    my $size    = size_call('settings_size');
    my $align   = size_call('settings_align');
    my $buffer  = zeros( $size + $align );
    substr( $buffer, 0, 1, "\0" );    # a write first: the string is then not shared, so it does not move later
    my $address = pointer($buffer);
    my $offset  = ( $align - ( $address % $align ) ) % $align;
    substr( $buffer, $offset, $size, $bytes ) if defined $bytes;
    pointer($buffer) == $address or die "machdesign: the buffer moved\n";
    return ( \$buffer, $address + $offset, $offset );
}

sub text_at {
    my ( $address, $length ) = @_;
    return q{} if !$address;
    return Encode::decode( 'UTF-8', buffer_to_scalar( $address, $length ) );
}

# The bytes of a text for a call, with a NUL byte after them.
sub utf8_buffer {
    my ( $text, $key ) = @_;
    defined $text && !ref $text || _fail( $key, 'not a text' );
    my $bytes = Encode::encode( 'UTF-8', $text );
    return ( $bytes . "\0", length $bytes );
}

sub check {
    my ( $status, $detail ) = @_;
    return if $status == 0;
    my ( $code, $arg, $arg_len, $why, $why_len, $line, $start, $end ) = unpack 'l x4 Q Q Q Q L L L', $detail;
    return Math::RiceMath::Machdesign::Error->throw(
        code     => $status,
        argument => text_at( $arg, $arg_len ),
        reason   => text_at( $why, $why_len ),
        line     => $line,
        start    => $start,
        end      => $end,
    );
}

sub number {
    my ( $value, $key ) = @_;
    looks_like_number($value) or _fail( $key, 'not a number' );
    return $value + 0;
}

sub numbers {
    my ( $list, $key ) = @_;
    ref $list eq 'ARRAY' or _fail( $key, 'not a list' );
    return map { number( $_, $key ) } @{$list};
}

sub integer {
    my ( $value, $key ) = @_;
    my $named = ref $value ? undef : Math::RiceMath::Machdesign::enum_value( $key, $value // q{} );
    return $named if defined $named;
    defined $value && $value =~ /\A-?[0-9]+\z/ || _fail( $key, 'not an integer or a known name' );
    return $value + 0;
}

# ---- the inputs: one handler for each kind; a handler adds to the context -------------------------------------

sub _add {
    my ( $context, $type, $value ) = @_;
    push @{ $context->{types} },  $type;
    push @{ $context->{values} }, $value;
    return;
}

sub _add_list {
    my ( $context, @number ) = @_;
    my $buffer = pack( 'd*', @number ) . pack 'd', 0;
    push @{ $context->{keep} }, \$buffer;
    _add( $context, 'opaque', pointer($buffer) );
    return;
}

sub _layer {
    my ( $item, $key ) = @_;
    my @pair = ref $item eq 'HASH' ? @{$item}{qw(thickness modulus)} : ref $item eq 'ARRAY' ? @{$item} : ();
    @pair == 2 or _fail( $key, 'a layer has a thickness and a modulus' );
    return ( number( $pair[0], $key ), number( $pair[1], $key ) );
}

sub _weld {
    my ( $item, $key ) = @_;
    my @part = ref $item eq 'HASH' ? @{$item}{qw(x1 y1 x2 y2 leg)} : ref $item eq 'ARRAY' ? @{$item} : ();
    @part == 5 or _fail( $key, 'a weld has x1, y1, x2, y2 and leg' );
    return map { number( $_, $key ) } @part;
}

my %INPUT = (
    d => sub { my ( $c, $v, $k ) = @_; _add( $c, 'double', number( $v, $k ) ); return },
    i => sub { my ( $c, $v, $k ) = @_; _add( $c, 'sint32', integer( $v, $k ) ); return },
    l => sub { my ( $c, $v, $k ) = @_; _add( $c, 'sint64', integer( $v, $k ) ); return },
    t => sub {
        my ( $c, $v, $k ) = @_;
        my ( $buffer, $length ) = utf8_buffer( $v, $k );
        push @{ $c->{keep} }, \$buffer;
        _add( $c, 'opaque', pointer($buffer) );
        _add( $c, 'size_t', $length );
        return;
    },
    s => sub {
        my ( $c, $v, $k ) = @_;
        Scalar::Util::blessed($v) && $v->isa('Math::RiceMath::Machdesign::Settings')
          || _fail( $k, 'not a settings object' );
        my ( $buffer, $address ) = aligned( $v->_bytes );
        push @{ $c->{keep} }, $buffer;
        _add( $c, 'opaque', $address );
        return;
    },
    o => sub {
        my ( $c, $v, $k ) = @_;
        push @{ $c->{optional} }, $k;
        return _add( $c, 'opaque', undef ) if !defined $v;
        return _add_list( $c, number( $v, $k ) );
    },
    a => sub {
        my ( $c, $v, $k ) = @_;
        my @n = numbers( $v, $k );
        _add_list( $c, @n );
        _add( $c, 'size_t', scalar @n );
        return;
    },
    q => sub {
        my ( $c, $v, $k ) = @_;
        my @n = numbers( $v, $k );
        _fail( $k, 'lists differ in length', 5 ) if defined $c->{len} && $c->{len} != @n;
        $c->{len} = @n;
        return _add_list( $c, @n );
    },
    L => sub {
        my ( $c, $v, $k ) = @_;
        ref $v eq 'ARRAY' or _fail( $k, 'not a list' );
        my @pair = map { [ _layer( $_, $k ) ] } @{$v};
        _add_list( $c, map { $_->[0] } @pair );
        _add_list( $c, map { $_->[1] } @pair );
        _add( $c, 'size_t', scalar @pair );
        return;
    },
    w => sub {
        my ( $c, $v, $k ) = @_;
        ref $v eq 'ARRAY' or _fail( $k, 'not a list' );
        _add_list( $c, map { _weld( $_, $k ) } @{$v} );
        _add( $c, 'size_t', scalar @{$v} );
        return;
    },
);

# Read the output slots of a plain call.
my %OUTPUT = (
    D => sub { return unpack 'd', ${ $_[0] } },
    F => sub { return unpack( 'l', ${ $_[0] } ) ? 1 : 0 },
    I => sub { return unpack 'l', ${ $_[0] } },
    U => sub {
        my ( $slot, $optional ) = @_;
        my @flag = unpack 'l*', ${$slot};
        return [ map { $optional->[$_] } grep { $flag[$_] } 0 .. $#{$optional} ];
    },
);

# Call a plain function. $in and $out are the rows of the generated module. The result is a list with one value for
# each output (a number, 0 or 1, an integer, or a list of names), or one hash for a batch call.
sub call {
    my ( $name, $in, $out, @arg ) = @_;
    my @in      = length $in  ? split / /, $in  : ();
    my @out     = length $out ? split / /, $out : ();
    my $batch   = $name =~ /_batch\z/;
    my $context = { types => [], values => [], keep => [], optional => [] };
    for my $i ( 0 .. $#in ) {
        my ( $kind, $key ) = split /:/, $in[$i], 2;
        defined $arg[$i] || $kind eq 'o' || _fail( $key, 'missing argument' );
        $INPUT{$kind}->( $context, $arg[$i], $key );
    }
    my $detail = zeros($DETAIL_SIZE);
    return _call_batch( $name, $context, $detail ) if $batch;
    my @slot;
    for my $row (@out) {
        my ($kind) = split /:/, $row, 2;
        my $slot   = zeros( $kind eq 'U' ? 4 * ( @{ $context->{optional} } || 1 ) : 8 );
        push @slot, \$slot;
        _add( $context, 'opaque', pointer($slot) );
    }
    _add( $context, 'opaque', pointer($detail) );
    my $status = function( $name, @{ $context->{types} } )->call( @{ $context->{values} } );
    check( $status, $detail );
    return map { my ($kind) = split /:/, $out[$_], 2; $OUTPUT{$kind}->( $slot[$_], $context->{optional} ) } 0 .. $#out;
}

sub _call_batch {
    my ( $name, $context, $detail ) = @_;
    my $n      = $context->{len} // 0;
    my $data   = zeros( 8 * $n );
    my $index  = zeros(8);
    my $status = zeros(4);
    _add( $context, 'size_t', $n );
    _add( $context, 'opaque', pointer($data) );
    _add( $context, 'size_t', $n );
    _add( $context, 'opaque', pointer($index) );
    _add( $context, 'opaque', pointer($status) );
    _add( $context, 'opaque', pointer($detail) );
    my $code = function( $name, @{ $context->{types} } )->call( @{ $context->{values} } );
    check( $code, $detail );
    my $bad = unpack 'l', $status;
    return {
        values    => [ $n ? unpack( "d$n", $data ) : () ],
        first_bad => $bad ? { index => unpack( 'Q', $index ), kind => Math::RiceMath::Machdesign::kind_name($bad) } : undef,
    };
}

# ---- uncertain numbers ---------------------------------------------------------------------------------------

sub _read_uncertain {
    my ($buffer) = @_;
    my ( $value, $std_dev, $kind, $input, $length ) = unpack 'd d l x4 Q Q', $buffer;
    return {
        value   => $value,
        std_dev => $std_dev,
        warning => $kind
        ? { kind => Math::RiceMath::Machdesign::warning_name($kind), input => text_at( $input, $length ) }
        : undef,
    };
}

# The `_u` form: one value and one standard deviation for each input.
sub uncertain {
    my ( $name, $value, $std_dev ) = @_;
    my $inputs = pack( 'd*', map { ( $value->[$_], $std_dev->[$_] ) } 0 .. $#{$value} ) . pack 'd', 0;
    my $out    = zeros($UNCERTAIN_LEN);
    my $detail = zeros($DETAIL_SIZE);
    my $status = function( "${name}_u", 'opaque', 'opaque', 'opaque' )->call( pointer($inputs), pointer($out), pointer($detail) );
    check( $status, $detail );
    return _read_uncertain($out);
}

# The `_propagate` form; an undefined correlation is the identity.
sub propagate {
    my ( $name, $value, $std_dev, $correlation ) = @_;
    my $n      = @{$value};
    my @matrix = _matrix( $correlation, $n );
    my $values = pack( 'd*', @{$value} ) . pack 'd',   0;
    my $sds    = pack( 'd*', @{$std_dev} ) . pack 'd', 0;
    my $corr   = pack( 'd*', @matrix ) . pack 'd', 0;
    my $out    = zeros($UNCERTAIN_LEN);
    my $grad   = zeros( 8 * $n );
    my $detail = zeros($DETAIL_SIZE);
    my $status = function( "${name}_propagate", ('opaque') x 6 )
      ->call( pointer($values), pointer($sds), pointer($corr), pointer($out), pointer($grad), pointer($detail) );
    check( $status, $detail );
    my $result = _read_uncertain($out);
    $result->{gradient} = [ $n ? unpack( "d$n", $grad ) : () ];
    return $result;
}

sub _matrix {
    my ( $correlation, $n ) = @_;
    my @matrix = (0) x ( $n * $n );
    $matrix[ $_ * ( $n + 1 ) ] = 1 for 0 .. $n - 1;
    return @matrix if !defined $correlation;
    ref $correlation eq 'ARRAY' && @{$correlation} == $n || _fail( 'correlation', "expected $n rows" );
    for my $i ( 0 .. $n - 1 ) {
        my $row = $correlation->[$i];
        ref $row eq 'ARRAY' && @{$row} == $n || _fail( 'correlation', "expected $n entries in each row" );
        @matrix[ $i * $n .. $i * $n + $n - 1 ] = numbers( $row, 'correlation' );
    }
    return @matrix;
}

1;

__END__

=head1 NAME

Math::RiceMath::Machdesign::Native - the calls of the C library (internal)

=head1 DESCRIPTION

Internal module of L<Math::RiceMath::Machdesign>. It loads the C library with L<FFI::Platypus>, builds the memory
of each call and turns a status that is not zero into an exception. The environment variable
C<PLRMATHMACHDESIGN_LIB> names the library file; without it the module looks for C<ricemath_machdesign_capi>
with L<FFI::CheckLib>.

=cut
