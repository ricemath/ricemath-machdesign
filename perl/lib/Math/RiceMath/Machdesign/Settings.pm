package Math::RiceMath::Machdesign::Settings;

use strict;
use warnings;

use FFI::Platypus::Buffer      qw(scalar_to_pointer buffer_to_scalar);
use FFI::Platypus::Memory      qw(malloc free memcpy);
use Scalar::Util               qw(looks_like_number);
use Math::RiceMath::Machdesign ();

our $VERSION = '0.1.0';

my $ERROR  = 'Math::RiceMath::Machdesign::Error';
my $PREFIX = 'RICEMATH_MACHDESIGN_';

sub _native {
    my ( $name, @types ) = @_;
    return Math::RiceMath::Machdesign::native( $name, @types );
}

sub _size {
    return Math::RiceMath::Machdesign::ffi()->function( 'rm_machdesign_settings_size' => [] => 'size_t' )->call;
}

# Settings with the default numbers.
sub new {
    my ($class) = @_;
    my $self    = bless { origins => {} }, $class;
    $self->{size} = _size();
    $self->{ptr}  = malloc( $self->{size} ) or die $ERROR->new( kind => 'Internal', reason => 'no memory' );
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $status = _native( 'settings_default', 'opaque', 'opaque' )->( $self->{ptr}, scalar_to_pointer($detail) );
    Math::RiceMath::Machdesign::check_status( $status, $detail );
    return $self;
}

sub DESTROY {
    my ($self) = @_;
    free( $self->{ptr} ) if $self->{ptr};
    return;
}

sub _address { my ($self) = @_; return $self->{ptr}; }

sub copy {
    my ($self) = @_;
    my $other = ref($self)->new;
    memcpy( $other->{ptr}, $self->{ptr}, $self->{size} );
    $other->{origins} = { %{ $self->{origins} } };
    return $other;
}

sub from_file {
    my ( $class, $path, $base ) = @_;
    my $result = $base ? $base->copy : $class->new;
    my $text   = _read($path);
    $result->apply_yaml( $text, $path );
    return $result;
}

sub from_env {
    my ( $class, $environ, $base ) = @_;
    my $result = $base ? $base->copy : $class->new;
    $result->apply_environ( $environ // \%ENV );
    return $result;
}

sub _read {
    my ($path) = @_;
    open my $in, '<:raw', $path
        or die $ERROR->new( kind => 'FileError', argument => $path, reason => "cannot read the file: $!", file => $path );
    local $/ = undef;
    my $text = <$in>;
    close $in or die $ERROR->new( kind => 'FileError', argument => $path, reason => "cannot read the file: $!", file => $path );
    return $text;
}

sub _bytes {
    my ($text) = @_;
    my $bytes = $text;
    utf8::encode($bytes) if utf8::is_utf8($bytes);
    return $bytes;
}

sub _apply_text {
    my ( $self, $function, $form, $text, $file ) = @_;
    my $bytes   = _bytes($text);
    my $applied = pack 'Q', 0;
    my $detail  = Math::RiceMath::Machdesign::new_detail();
    my $before  = $self->_flat;
    my $status  = _native( $function, ('opaque') x 2, 'size_t', ('opaque') x 2 )
        ->( $self->{ptr}, scalar_to_pointer($bytes), length $bytes, scalar_to_pointer($applied), scalar_to_pointer($detail) );
    Math::RiceMath::Machdesign::check_status( $status, $detail, text => $bytes, file => $file );
    $self->_mark( $before, $form, $file );
    return unpack 'Q', $applied;
}

sub apply_yaml {
    my ( $self, $text, $file ) = @_;
    return $self->_apply_text( 'settings_apply_yaml', 'file', $text, $file );
}

sub apply_env_text {
    my ( $self, $text, $file ) = @_;
    return $self->_apply_text( 'settings_apply_env_text', '.env file', $text, $file );
}

sub apply_environ {
    my ( $self, $environ ) = @_;
    my $count = 0;
    for my $name ( sort grep { index( $_, $PREFIX ) == 0 } keys %{$environ} ) {
        my $value  = _bytes( $environ->{$name} );
        my $key    = $name;
        my $used   = pack 'l', 0;
        my $detail = Math::RiceMath::Machdesign::new_detail();
        my $before = $self->_flat;
        my $status = _native( 'settings_apply_env_var', 'opaque', 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque' )->(
            $self->{ptr}, scalar_to_pointer($key), length $key,
            scalar_to_pointer($value),
            length $value,
            scalar_to_pointer($used),
            scalar_to_pointer($detail)
        );
        Math::RiceMath::Machdesign::check_status( $status, $detail, key => $name );
        $self->_mark( $before, 'environment variable', $name );
        $count += unpack 'l', $used;
    }
    return $count;
}

# get($key) gives { value, std_dev }.
sub get {
    my ( $self, $key ) = @_;
    my $name   = _bytes($key);
    my $out    = "\0" x 16;
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $status = _native( 'settings_get', 'opaque', 'opaque', 'size_t', 'opaque', 'opaque' )
        ->( $self->{ptr}, scalar_to_pointer($name), length $name, scalar_to_pointer($out), scalar_to_pointer($detail) );
    Math::RiceMath::Machdesign::check_status( $status, $detail, key => $key );
    my ( $value, $std_dev ) = unpack 'd d', $out;
    return { value => $value, std_dev => $std_dev };
}

# set($key, 1.5), set($key, [1.5, 0.1]) or set($key, 'set_key') (a name that is not a number selects a named set).
sub set {
    my ( $self, $key, $value ) = @_;
    my $before = $self->_flat;
    $self->_set( $key, $value );
    $self->_mark( $before, 'program', undef );
    return $self;
}

sub _set {
    my ( $self, $key, $value ) = @_;
    my $name   = _bytes($key);
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $status;
    if ( !ref $value && defined $value && !looks_like_number($value) ) {
        my $set = _bytes($value);
        $status = _native( 'settings_set_named', 'opaque', 'opaque', 'size_t', 'opaque', 'size_t', 'opaque' )
            ->( $self->{ptr}, scalar_to_pointer($name), length $name, scalar_to_pointer($set), length $set, scalar_to_pointer($detail) );
    }
    else {
        my ( $number, $sd ) = ref $value eq 'ARRAY' ? @{$value} : ( $value, 0 );
        Math::RiceMath::Machdesign::_number( $number, $key );
        $status = _native( 'settings_set', 'opaque', 'opaque', 'size_t', 'double', 'double', 'opaque' )
            ->( $self->{ptr}, scalar_to_pointer($name), length $name, $number + 0, ( $sd // 0 ) + 0, scalar_to_pointer($detail) );
    }
    Math::RiceMath::Machdesign::check_status( $status, $detail, key => $key );
    return;
}

# An exact number as a fraction of two integers.
sub set_fraction {
    my ( $self, $key, $num, $den ) = @_;
    my $name   = _bytes($key);
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $before = $self->_flat;
    my $status = _native( 'settings_set_fraction', 'opaque', 'opaque', 'size_t', 'sint64', 'sint64', 'opaque' )
        ->( $self->{ptr}, scalar_to_pointer($name), length $name, $num, $den, scalar_to_pointer($detail) );
    Math::RiceMath::Machdesign::check_status( $status, $detail, key => $key );
    $self->_mark( $before, 'program', undef );
    return $self;
}

# The settings as config text (section `machdesign`).
sub yaml {
    my ($self) = @_;
    my $needed = pack 'Q', 0;
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $call   = _native( 'settings_yaml', ('opaque') x 2, 'size_t', ('opaque') x 2 );
    Math::RiceMath::Machdesign::check_status( $call->( $self->{ptr}, undef, 0, scalar_to_pointer($needed), scalar_to_pointer($detail) ),
        $detail );
    my $size   = unpack 'Q', $needed;
    my $buffer = "\0" x ( $size || 1 );
    Math::RiceMath::Machdesign::check_status(
        $call->( $self->{ptr}, scalar_to_pointer($buffer), $size, scalar_to_pointer($needed), scalar_to_pointer($detail) ), $detail );
    my $text = substr $buffer, 0, unpack 'Q', $needed;
    utf8::decode($text);
    return $text;
}

# validate() dies with an error when the numbers of the settings are not usable together.
sub validate {
    my ($self) = @_;
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $status = _native( 'settings_validate', 'opaque', 'opaque' )->( $self->{ptr}, scalar_to_pointer($detail) );
    Math::RiceMath::Machdesign::check_status( $status, $detail );
    return 1;
}

sub fingerprint {
    my ($self) = @_;
    my $out    = pack 'Q', 0;
    my $detail = Math::RiceMath::Machdesign::new_detail();
    my $status = _native( 'settings_fingerprint', ('opaque') x 3 )->( $self->{ptr}, scalar_to_pointer($out), scalar_to_pointer($detail) );
    Math::RiceMath::Machdesign::check_status( $status, $detail );
    return unpack 'Q', $out;
}

# Each setting of the config text: key (`field.coefficient` inside a set) => text of the value.
sub _flat {
    my ($self) = @_;
    my ( %flat, $field );
    my @lines = split /\n/, $self->yaml;
    shift @lines;
    for my $line (@lines) {
        ( my $code = $line ) =~ s/\s*\#.*//;
        next if $code !~ /\S/;
        my ( $name, $value ) = $code =~ /^\s*([^:]+):\s*(.*)$/ or next;
        if    ( $code =~ /^\s{4}/ ) { $flat{"$field.$name"} = $value }
        elsif ( length $value )     { $flat{$name}          = $value }
        else                        { $field                = $name }
    }
    return \%flat;
}

sub _mark {
    my ( $self, $before, $form, $source ) = @_;
    my $now = $self->_flat;
    for my $key ( keys %{$now} ) {
        next if defined $before->{$key} && $before->{$key} eq $now->{$key};
        ( my $base = $key ) =~ s/_sd$//;
        $self->{origins}{$base} =
              $form eq 'program'              ? 'program'
            : $form eq 'environment variable' ? "environment variable $source"
            : defined $source                 ? "$form $source"
            : $form eq 'file'                 ? 'text'
            :                                   '.env text';
    }
    return;
}

# The unit and the citation of each setting field, from the C library.
sub _info {
    my %info;
    my $count = Math::RiceMath::Machdesign::ffi()->function( 'rm_machdesign_settings_info_count' => [] => 'size_t' )->call;
    for my $index ( 0 .. $count - 1 ) {
        my $out    = "\0" x 84;
        my $detail = Math::RiceMath::Machdesign::new_detail();
        my $status =
            _native( 'settings_info', 'size_t', 'opaque', 'opaque' )->( $index, scalar_to_pointer($out), scalar_to_pointer($detail) );
        Math::RiceMath::Machdesign::check_status( $status, $detail );
        my @f    = unpack 'Q10', $out;
        my @text = map { $f[ 2 * $_ ] ? buffer_to_scalar( $f[ 2 * $_ ], $f[ 2 * $_ + 1 ] ) : q{} } 0 .. 2;
        $info{ $text[0] } = [ @text[ 1, 2 ] ];
    }
    return \%info;
}

# describe() says which numbers are in use. The text has, for each key, the value, the standard deviation, the unit, the
# citation and the origin. describe(as_hash => 1) gives a hash: key => { value, std_dev, unit, citation, origin }.
sub describe {
    my ( $self, %opt ) = @_;
    my $info = _info();
    my ( %rows, @order, $field );
    for my $line ( split /\n/, $self->yaml ) {
        my ( $code, $comment ) = split /\s*\#\s*/, $line, 2;
        next if !defined $code || $code !~ /^\s*([^:]+):\s*(.*)$/;
        my ( $name, $value ) = ( $1, $2 );
        my $nested = $code =~ /^\s{4}/;
        if ( !$nested && !length $value ) { $field = $name; next }
        my $key = $nested ? "$field.$name" : $name;
        next if $key =~ /_sd$/ || $name eq 'set' || $name eq 'machdesign';
        my ( $unit, $citation ) = @{ $info->{ $nested ? $field : $name } // [ q{}, q{} ] };
        my $m = $self->get($key);
        $rows{$key} = {
            value    => $m->{value},
            std_dev  => $m->{std_dev},
            unit     => length $unit ? $unit : q{-},
            citation => $comment               // $citation,
            origin   => $self->{origins}{$key} // 'default',
        };
        push @order, $key;
    }
    return \%rows if $opt{as_hash};
    return join q{}, map {
        my $r = $rows{$_};
        "$_ = $r->{value} +- $r->{std_dev} $r->{unit}\n    source: $r->{citation}\n    origin: $r->{origin}\n"
    } @order;
}

1;
