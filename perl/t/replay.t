use strict;
use warnings;
use Test::More;
use File::Spec;
use FindBin qw($Bin);
require "$Bin/lib_header.pl";    ## no critic (RequireBarewordIncludes)
use Math::RiceMath::Machdesign qw(:all);

# Reference rows of tests/data/*.tsv: name+index, inputs, result. The names of some rows differ from the function names.
my %alias = (
    shaft_goodman              => 'shaft_diameter_de_goodman',
    shaft_elliptic             => 'shaft_diameter_de_elliptic',
    shaft_safety_goodman       => 'shaft_safety_factor_de_goodman',
    shaft_safety_elliptic      => 'shaft_safety_factor_de_elliptic',
    gear_bending               => 'gear_tooth_bending_stress',
    gear_contact               => 'gear_tooth_contact_stress',
    elastic                    => 'elastic_coefficient',
    bearing_life               => 'bearing_l10_life',
    bearing_hours              => 'bearing_l10_hours',
    bearing_load               => 'bearing_equivalent_radial_load',
    spring_rate                => 'helical_spring_rate',
    spring_stress              => 'helical_spring_stress',
    spring_stress_k            => 'helical_spring_stress_k',
    spring_direct_shear_factor => 'helical_spring_direct_shear_factor',
    intensity                  => 'mode_i_stress_intensity',
    critical                   => 'critical_crack_length',
    neuber                     => 'notch_sensitivity_neuber',
    peterson                   => 'notch_sensitivity_peterson',
    notch_factor               => 'fatigue_notch_factor',
    c_si                       => 'paris_c_to_si',
    sines                      => 'sines_criterion',
    crossland                  => 'crossland_criterion',
    rect_rn                    => 'neutral_radius_rectangle',
    circle_rn                  => 'neutral_radius_circle',
    trap_rn                    => 'neutral_radius_trapezoid',
    t_rn                       => 'neutral_radius_t_section',
    rect_e                     => 'curved_beam_eccentricity_rectangle',
    circle_e                   => 'curved_beam_eccentricity_circle',
    screw_raise                => 'power_screw_raise_torque',
    screw_lower                => 'power_screw_lower_torque',
    screw_eff                  => 'power_screw_efficiency',
    fit_p                      => 'interference_fit_pressure',
    clutch_wear                => 'clutch_torque_uniform_wear',
    clutch_pressure            => 'clutch_torque_uniform_pressure',
);
my %spec  = %Math::RiceMath::Machdesign::Functions::FUNCTIONS;
my @files = glob File::Spec->catfile( root(), 'tests', 'data', '*.tsv' );
cmp_ok( scalar @files, '>', 0, 'reference files found' );

my ( $count, $uncertain ) = ( 0, 0 );
for my $file (@files) {
    for my $line ( split /\n/, slurp($file) ) {
        my @col = split /\t/, $line;
        next if @col < 3 || $col[2] =~ /,/;
        ( my $raw = $col[0] ) =~ s/\d+$//;
        my $name = $alias{$raw} // $raw;
        my $s    = $spec{$name} or next;
        next if @{ $s->{lead} } || @{ $s->{outputs} } != 1;
        my @values = eval {
            map { 0 + $_ } split /,/, $col[1];
        };
        next if !@values || grep { !/^[-+0-9.eE]+$/ } split /,/, $col[1];
        next if @values != @{ $s->{inputs} };
        my $want = 0 + $col[2];
        my $got  = Math::RiceMath::Machdesign->can($name)->(@values);
        my $tol  = $want == 0 ? 1e-12 : abs($want) * 1e-9;
        cmp_ok( abs( $got - $want ), '<=', $tol, "$name(@values)" );
        $count++;
        next if !$s->{uncertain};
        my $u = Math::RiceMath::Machdesign->can($name)->( @values, { std_dev => [ (0) x @values ] } );
        is( $u->{value},   $got, "$name: exact input gives the plain value" );
        is( $u->{std_dev}, 0,    "$name: exact input gives std_dev 0" );
        $uncertain++;
    }
}
cmp_ok( $count,     '>', 60, 'many reference rows were replayed' );
cmp_ok( $uncertain, '>', 0,  'uncertain forms were replayed' );
done_testing;
