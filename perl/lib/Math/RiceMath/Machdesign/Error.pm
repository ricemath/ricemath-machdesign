package Math::RiceMath::Machdesign::Error;
use strict;
use warnings;
use Math::RiceMath::Machdesign::Generated;

our $VERSION = '0.1.0';

use overload
  '""'     => \&message,
  'bool'   => sub { return 1 },
  fallback => 1;

sub new {
    my ( $class, %field ) = @_;
    my $code = $field{code} // 4;
    my $self = {
        code     => $code,
        kind     => $field{kind} // Math::RiceMath::Machdesign::kind_name($code),
        argument => $field{argument},
        reason   => $field{reason},
        line     => $field{line}  // 0,
        start    => $field{start} // 0,
        end      => $field{end}   // 0,
    };
    return bless $self, $class;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);
}

sub code     { return $_[0]{code} }
sub kind     { return $_[0]{kind} }
sub argument { return $_[0]{argument} }
sub reason   { return $_[0]{reason} }
sub line     { return $_[0]{line} }
sub start    { return $_[0]{start} }
sub end      { return $_[0]{end} }

sub message {
    my ($self) = @_;
    my $text = $self->{kind};
    $text .= " $self->{argument}"    if defined $self->{argument} && length $self->{argument};
    $text .= ": $self->{reason}"     if defined $self->{reason}   && length $self->{reason};
    $text .= " (line $self->{line})" if $self->{line};
    return $text . "\n";
}

1;

__END__

=head1 NAME

Math::RiceMath::Machdesign::Error - the exception of a machine design call

=head1 SYNOPSIS

    use Math::RiceMath::Machdesign qw(bolt_torque);
    eval { bolt_torque( 0.2, 0.01, -1 ); 1 } or do {
        my $error = $@;
        print $error->kind, ' ', $error->argument, "\n";
    };

=head1 DESCRIPTION

A call that refuses its input dies with an object of this class. The methods are C<kind> (for example
C<OutOfRange> or C<NotFinite>), C<code> (the status number of the C library), C<argument> (the name of the input or
undef), C<reason>, and for an error in a config text C<line>, C<start> and C<end>.

=cut
