package Math::RiceMath::Machdesign;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Machdesign::Error;
use Math::RiceMath::Machdesign::Generated;
use Math::RiceMath::Machdesign::Native;
use Math::RiceMath::Machdesign::Settings;

our $VERSION     = '0.1.0';
our @EXPORT_OK   = @Math::RiceMath::Machdesign::FUNCTIONS;
our %EXPORT_TAGS = ( all => [@EXPORT_OK] );

my %OPTION = map { $_ => 1 } qw(settings std_dev correlation);

sub _bad {
    my ( $argument, $reason ) = @_;
    return Math::RiceMath::Machdesign::Error->throw( argument => $argument, reason => $reason );
}

# Split the last argument when it is a hash reference of options.
sub _options {
    my ($arg) = @_;
    my $options = @{$arg} && ref $arg->[-1] eq 'HASH' ? pop @{$arg} : {};
    for my $key ( sort keys %{$options} ) {
        $OPTION{$key} or _bad( $key, 'not an option' );
    }
    return $options;
}

# The standard deviations of the inputs: a list, a hash reference by name, or none.
sub _std_dev {
    my ( $given, $names, $count ) = @_;
    return [ (0) x $count ] if !defined $given;
    if ( ref $given eq 'ARRAY' ) {
        @{$given} == $count or _bad( 'std_dev', "expected $count standard deviations" );
        return [ map { Math::RiceMath::Machdesign::Native::number( $_, 'std_dev' ) } @{$given} ];
    }
    ref $given eq 'HASH' or _bad( 'std_dev', 'not a list or a hash reference' );
    my %known = map { $_ => 1 } @{$names};
    for my $name ( sort keys %{$given} ) {
        $known{$name} or _bad( 'std_dev', "no input named $name" );
    }
    return [ map { Math::RiceMath::Machdesign::Native::number( $given->{$_} // 0, 'std_dev' ) } @{$names} ];
}

sub _uncertain {
    my ( $name, $ins, $arg, $options ) = @_;
    my @names = map { ( split /:/, $_, 2 )[1] } split / /, $ins;
    my @kinds = map { ( split /:/, $_, 2 )[0] } split / /, $ins;
    _bad( 'std_dev', 'this function has no form for uncertain numbers' ) if grep { $_ ne 'd' } @kinds;
    !defined $options->{settings} || _bad( 'settings', 'the form for uncertain numbers has no settings argument' );
    @{$arg} == @names or _bad( 'inputs', 'expected ' . scalar(@names) . ' inputs' );
    my @value   = map { Math::RiceMath::Machdesign::Native::number( $arg->[$_], $names[$_] ) } 0 .. $#names;
    my $std_dev = _std_dev( $options->{std_dev}, \@names, scalar @names );
    return
      exists $options->{correlation}
      ? Math::RiceMath::Machdesign::Native::propagate( $name, \@value, $std_dev, $options->{correlation} )
      : Math::RiceMath::Machdesign::Native::uncertain( $name, \@value, $std_dev );
}

# The name of an output: the name in the C header without `out_`.
sub _result {
    my ( $outs, @value ) = @_;
    my @name = map { ( split /:/, $_, 2 )[1] } split / /, $outs;
    return $value[0] if @name == 1 && $outs =~ /\AD:/;
    my %result;
    @result{@name} = @value;
    return \%result;
}

sub _invoke {
    my ( $name, @arg ) = @_;
    my $options = _options( \@arg );
    my $row     = Math::RiceMath::Machdesign::call_row($name) or _bad( 'name', "no function named $name" );
    my ( $ins, $outs, $flags ) = @{$row};
    return _uncertain( $name, $ins, \@arg, $options ) if exists $options->{std_dev} || exists $options->{correlation};
    my $settings = $options->{settings} // Math::RiceMath::Machdesign::Settings->get_default;
    if ( $flags =~ /S/ && defined $settings ) {
        my $with = Math::RiceMath::Machdesign::call_row("${name}_with");
        ( $name, $ins, $outs ) = ( "${name}_with", @{$with}[ 0, 1 ] );
        unshift @arg, $settings;
    }
    elsif ( defined $options->{settings} ) {
        $name =~ /_with\z/ or _bad( 'settings', 'this function does not use settings' );
    }
    my @value = Math::RiceMath::Machdesign::Native::call( $name, $ins, $outs, @arg );
    return $value[0] if $name =~ /_batch\z/;
    return _result( $outs, @value );
}

# Resolve the native library when the module loads, so installation failures have one clear diagnostic.
Math::RiceMath::Machdesign::Native::_ffi();

1;

__END__

=head1 NAME

Math::RiceMath::Machdesign - formulas for machine design with settings and uncertain numbers

=head1 SYNOPSIS

    use Math::RiceMath::Machdesign qw(bolt_torque);

    my $torque = bolt_torque( 0.2, 0.01, 10000 );
    my $result = bolt_torque( 0.2, 0.01, 10000, { std_dev => [ 0.02, 0, 100 ] } );
    print "$result->{value} $result->{std_dev}\n";

=head1 DESCRIPTION

Each function of the C library C<ricemath_machdesign> is a function of this package. Give the inputs in the order of the
C header. A function with one number as its result returns the number; another function returns a hash reference
with one key for each result. An error is an exception object of L<Math::RiceMath::Machdesign::Error>.

The last argument can be a hash reference of options: C<settings> (a L<Math::RiceMath::Machdesign::Settings> object),
C<std_dev> (a list or a hash reference of standard deviations for the inputs, which gives a result with
C<value>, C<std_dev> and C<warning>) and C<correlation> (a square list of lists; the result then has a C<gradient>).

All units are SI. The user page F<README.md> lists each function with its inputs and units.

=cut
