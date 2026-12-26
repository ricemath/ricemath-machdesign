package Math::RiceMath::Machdesign::Error;

use strict;
use warnings;

our $VERSION = '0.1.0';

use overload
    '""'     => \&message,
    'bool'   => sub { return 1 },
    fallback => 1;

my %KIND_OF = (
    1  => 'NullPointer',
    2  => 'Internal',
    3  => 'BadUtf8',
    4  => 'BadArgument',
    5  => 'LengthMismatch',
    10 => 'OutOfRange',
    11 => 'NotFinite',
    12 => 'BadSetting',
    20 => 'BadStdDev',
    21 => 'BadCorrelation',
    22 => 'Unavailable',
    30 => 'UnknownKey',
    31 => 'UnknownSet',
    32 => 'BadNumber',
    33 => 'OutOfRange',
    34 => 'NegativeStdDev',
    35 => 'BadSyntax',
    36 => 'TooDeep',
    37 => 'DuplicateKey',
    38 => 'DuplicateSection',
    39 => 'NotSupported',
    99 => 'Unknown',
);

# Build an error from a C status. A fault (text of a config error) replaces the argument name when it is given.
sub from_status {
    my ( $class, $status, %field ) = @_;
    my $kind = $KIND_OF{$status} // 'Unknown';
    return $class->new( kind => $kind, status => $status, %field );
}

sub new {
    my ( $class, %field ) = @_;
    my $self = {
        kind     => $field{kind}     // 'Unknown',
        argument => $field{argument} // q{},
        reason   => $field{reason}   // q{},
        line     => $field{line}     // 0,
        status   => $field{status}   // 0,
        file     => $field{file},
    };
    return bless $self, $class;
}

sub kind     { return $_[0]{kind} }
sub argument { return $_[0]{argument} }
sub reason   { return $_[0]{reason} }
sub line     { return $_[0]{line} }
sub status   { return $_[0]{status} }
sub file     { return $_[0]{file} }

sub message {
    my ($self) = @_;
    my $text = defined $self->{file} ? "$self->{file}: " : q{};
    $text .= "line $self->{line}: " if $self->{line};
    $text .= $self->{kind};
    $text .= " ($self->{argument})" if length $self->{argument};
    $text .= ": $self->{reason}"    if length $self->{reason};
    return $text;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);
}

1;
