package Math::RiceMath::Machdesign::Settings;
use strict;
use warnings;
use Encode ();
use Math::RiceMath::Machdesign::Error;
use Math::RiceMath::Machdesign::Native;

our $VERSION = '0.1.0';

my $default;

# ---- one call of a settings function --------------------------------------------------------------------------

# Run `$body->($address, $detail, $keep)` with a copy of the settings block in aligned memory. The body gives the
# list of types and the values of the call after the block, in an array reference. The block is read back
# when $change is true.
sub _run {
    my ( $self, $change, $cname, $types, $values, $keep ) = @_;
    my ( $buffer, $address, $offset ) = Math::RiceMath::Machdesign::Native::aligned( $self->{bytes} );
    my $detail = Math::RiceMath::Machdesign::Native::zeros(56);
    my $status = Math::RiceMath::Machdesign::Native::function( $cname, 'opaque', @{$types}, 'opaque' )
      ->call( $address, @{$values}, Math::RiceMath::Machdesign::Native::pointer($detail) );
    Math::RiceMath::Machdesign::Native::check( $status, $detail );
    if ($change) {
        $self->{bytes} = substr ${$buffer}, $offset, Math::RiceMath::Machdesign::Native::size_call('settings_size');
    }
    return $keep;
}

# ---- construction ---------------------------------------------------------------------------------------------

# The default settings.
sub new {
    my ($class) = @_;
    my ( $buffer, $address, $offset ) = Math::RiceMath::Machdesign::Native::aligned(undef);
    my $detail = Math::RiceMath::Machdesign::Native::zeros(56);
    my $status = Math::RiceMath::Machdesign::Native::function( 'settings_default', 'opaque', 'opaque' )
      ->call( $address, Math::RiceMath::Machdesign::Native::pointer($detail) );
    Math::RiceMath::Machdesign::Native::check( $status, $detail );
    my $size = Math::RiceMath::Machdesign::Native::size_call('settings_size');
    return bless { bytes => substr ${$buffer}, $offset, $size }, $class;
}

sub from_yaml {
    my ( $class, $text ) = @_;
    my $self = $class->new;
    $self->apply_yaml($text);
    return $self;
}

sub from_env_text {
    my ( $class, $text ) = @_;
    my $self = $class->new;
    $self->apply_env_text($text);
    return $self;
}

sub from_file {
    my ( $class, $path ) = @_;
    open my $handle, '<:raw', $path
      or Math::RiceMath::Machdesign::Error->throw( argument => 'path', reason => "cannot read $path: $!" );
    my $text = do { local $/ = undef; <$handle> };
    close $handle or Math::RiceMath::Machdesign::Error->throw( argument => 'path', reason => "cannot read $path: $!" );
    return $class->from_yaml( Encode::decode( 'UTF-8', $text ) );
}

sub from_environment {
    my ( $class, $environment ) = @_;
    my $self = $class->new;
    $self->apply_environment( $environment // \%ENV );
    return $self;
}

sub copy {
    my ($self) = @_;
    return bless { bytes => $self->{bytes} }, ref $self;
}

sub _bytes { return $_[0]{bytes} }

# ---- the default settings of the calls ------------------------------------------------------------------------

sub set_default {
    my ( $class, $settings ) = @_;
    $default = defined $settings ? $settings->copy : undef;
    return;
}

sub get_default { return defined $default ? $default->copy : undef }

sub _default_ref { return $default }

# ---- apply ----------------------------------------------------------------------------------------------------

sub _apply_text {
    my ( $self, $cname, $text ) = @_;
    my ( $bytes, $length ) = Math::RiceMath::Machdesign::Native::utf8_buffer( $text, 'text' );
    my $applied = Math::RiceMath::Machdesign::Native::zeros(8);
    $self->_run(
        1, $cname,
        [ 'opaque',                                            'size_t', 'opaque' ],
        [ Math::RiceMath::Machdesign::Native::pointer($bytes), $length,  Math::RiceMath::Machdesign::Native::pointer($applied) ],
    );
    return unpack 'Q', $applied;
}

sub apply_yaml     { return $_[0]->_apply_text( 'settings_apply_yaml',     $_[1] ) }
sub apply_env_text { return $_[0]->_apply_text( 'settings_apply_env_text', $_[1] ) }

# Apply the variables RICEMATH_MACHDESIGN_* of a hash reference; it returns the number that were used.
sub apply_environment {
    my ( $self, $environment ) = @_;
    my $used = 0;
    for my $name ( sort keys %{$environment} ) {
        next if $name !~ /\ARICEMATH_MACHDESIGN_/;
        my ( $name_bytes,  $name_length )  = Math::RiceMath::Machdesign::Native::utf8_buffer( $name,                 'name' );
        my ( $value_bytes, $value_length ) = Math::RiceMath::Machdesign::Native::utf8_buffer( $environment->{$name}, 'value' );
        my $flag = Math::RiceMath::Machdesign::Native::zeros(4);
        $self->_run(
            1, 'settings_apply_env_var',
            [ 'opaque', 'size_t', 'opaque', 'size_t', 'opaque' ],
            [
                Math::RiceMath::Machdesign::Native::pointer($name_bytes),  $name_length,
                Math::RiceMath::Machdesign::Native::pointer($value_bytes), $value_length,
                Math::RiceMath::Machdesign::Native::pointer($flag),
            ],
        );
        $used += unpack 'l', $flag;
    }
    return $used;
}

# ---- read and change ------------------------------------------------------------------------------------------

sub get {
    my ( $self,  $key )    = @_;
    my ( $bytes, $length ) = Math::RiceMath::Machdesign::Native::utf8_buffer( $key, 'key' );
    my $out = Math::RiceMath::Machdesign::Native::zeros(16);
    $self->_run(
        0, 'settings_get', [ 'opaque', 'size_t', 'opaque' ],
        [ Math::RiceMath::Machdesign::Native::pointer($bytes), $length, Math::RiceMath::Machdesign::Native::pointer($out) ]
    );
    my ( $value, $std_dev ) = unpack 'd d', $out;
    return { value => $value, std_dev => $std_dev };
}

sub set {
    my ( $self, $key, $value, $std_dev ) = @_;
    my ( $bytes, $length ) = Math::RiceMath::Machdesign::Native::utf8_buffer( $key, 'key' );
    $self->_run(
        1, 'settings_set',
        [ 'opaque', 'size_t', 'double', 'double' ],
        [
            Math::RiceMath::Machdesign::Native::pointer($bytes), $length,
            Math::RiceMath::Machdesign::Native::number( $value,        'value' ),
            Math::RiceMath::Machdesign::Native::number( $std_dev // 0, 'std_dev' ),
        ],
    );
    return $self;
}

sub set_fraction {
    my ( $self, $key, $num, $den ) = @_;
    my ( $bytes, $length ) = Math::RiceMath::Machdesign::Native::utf8_buffer( $key, 'key' );
    $self->_run(
        1, 'settings_set_fraction',
        [ 'opaque', 'size_t', 'sint64', 'sint64' ],
        [
            Math::RiceMath::Machdesign::Native::pointer($bytes), $length,
            Math::RiceMath::Machdesign::Native::integer( $num, 'num' ),
            Math::RiceMath::Machdesign::Native::integer( $den, 'den' ),
        ],
    );
    return $self;
}

sub set_named {
    my ( $self, $key, $set_key ) = @_;
    my ( $bytes,     $length )     = Math::RiceMath::Machdesign::Native::utf8_buffer( $key,     'key' );
    my ( $set_bytes, $set_length ) = Math::RiceMath::Machdesign::Native::utf8_buffer( $set_key, 'set_key' );
    $self->_run(
        1, 'settings_set_named',
        [ 'opaque', 'size_t', 'opaque', 'size_t' ],
        [
            Math::RiceMath::Machdesign::Native::pointer($bytes),     $length,
            Math::RiceMath::Machdesign::Native::pointer($set_bytes), $set_length,
        ],
    );
    return $self;
}

sub validate {
    my ($self) = @_;
    $self->_run( 0, 'settings_validate', [], [] );
    return $self;
}

# The settings as config text.
sub yaml {
    my ($self) = @_;
    my $need = Math::RiceMath::Machdesign::Native::zeros(8);
    $self->_run( 0, 'settings_yaml', [ 'opaque', 'size_t', 'opaque' ], [ undef, 0, Math::RiceMath::Machdesign::Native::pointer($need) ] );
    my $length = unpack 'Q', $need;
    my $buffer = Math::RiceMath::Machdesign::Native::zeros($length);
    $self->_run(
        0, 'settings_yaml',
        [ 'opaque',                                             'size_t', 'opaque' ],
        [ Math::RiceMath::Machdesign::Native::pointer($buffer), $length,  Math::RiceMath::Machdesign::Native::pointer($need) ],
    );
    return Encode::decode( 'UTF-8', substr $buffer, 0, $length );
}

sub fingerprint {
    my ($self) = @_;
    my $out = Math::RiceMath::Machdesign::Native::zeros(8);
    $self->_run( 0, 'settings_fingerprint', ['opaque'], [ Math::RiceMath::Machdesign::Native::pointer($out) ] );
    return unpack 'Q', $out;
}

# ---- describe -------------------------------------------------------------------------------------------------

# The description of each setting: a list of hash references with key, unit, citation, locator, text and exact.
sub info {
    my ($class) = @_;
    my $count = Math::RiceMath::Machdesign::Native::size_call('settings_info_count');
    my @list;
    for my $index ( 0 .. $count - 1 ) {
        my $out    = Math::RiceMath::Machdesign::Native::zeros(88);
        my $detail = Math::RiceMath::Machdesign::Native::zeros(56);
        my $status = Math::RiceMath::Machdesign::Native::function( 'settings_info', 'size_t', 'opaque', 'opaque' )
          ->call( $index, Math::RiceMath::Machdesign::Native::pointer($out), Math::RiceMath::Machdesign::Native::pointer($detail) );
        Math::RiceMath::Machdesign::Native::check( $status, $detail );
        my @field = unpack 'Q Q Q Q Q Q Q Q Q Q l', $out;
        my %item  = ( exact => $field[10] ? 1 : 0 );
        my @name  = qw(key unit citation locator text);
        @item{@name} = map { Math::RiceMath::Machdesign::Native::text_at( $field[ 2 * $_ ], $field[ 2 * $_ + 1 ] ) } 0 .. 4;
        push @list, \%item;
    }
    return @list;
}

# A text with one line for each setting: the key, the value, the standard deviation, the unit and the citation.
sub describe {
    my ($self) = @_;
    my $text = q{};
    for my $item ( $self->info ) {
        $text .= $item->{key};
        my $value = eval { $self->get( $item->{key} ) };
        $text .= defined $value ? " = $value->{value} +- $value->{std_dev}" : ' (a group of settings)';
        $text .= " $item->{unit} ($item->{citation})\n";
    }
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::Machdesign::Settings - the settings of the machine design functions

=head1 SYNOPSIS

    use Math::RiceMath::Machdesign::Settings;
    my $settings = Math::RiceMath::Machdesign::Settings->new;
    $settings->set( 'constants.speed_of_light', 3e8 );
    print $settings->get('constants.speed_of_light')->{value}, "\n";

=head1 DESCRIPTION

A settings object holds each number of a paper that a function uses, with its standard deviation. All parsing is done
by the C library. See the user page for the list of methods.

=cut
