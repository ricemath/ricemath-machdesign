use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use File::Temp ();
use Test::More;
use TestHelper;
use Math::RiceMath::Machdesign qw(endurance_limit_estimate);
use Math::RiceMath::Machdesign::Settings;

my $class = 'Math::RiceMath::Machdesign::Settings';

sub unescape {
    my ($text) = @_;
    $text =~ s/\\n/\n/g;
    $text =~ s/\\r/\r/g;
    $text =~ s/\\t/\t/g;
    return $text;
}

# The config cases of spec/config_cases.tsv, the same file as the other languages.
subtest config_cases => sub {
    TestHelper::needs_folder('spec');
    my $cases = 0;
    for my $line ( TestHelper::lines( TestHelper::path(qw(spec config_cases.tsv)), ':encoding(UTF-8)' ) ) {
        next if $line eq q{} || $line =~ /\A#/ || $line =~ /\Aid\t/;
        my @field   = split /\t/, $line, -1;
        my @expect  = split / /,  $field[3];
        my $s       = $class->new;
        my $method  = $field[1] eq 'yaml' ? 'apply_yaml' : 'apply_env_text';
        my $applied = eval { $s->$method( unescape( $field[2] ) ) };
        if ( $expect[0] eq 'ok' ) {
            is( $applied, $expect[1], "$field[0]: applied" );
        }
        else {
            my $e = $@;
            ok(
                ref $e && $e->kind eq "Config$expect[1]" && $e->line == $expect[2] && $e->start < $e->end,
                "$field[0]: error $expect[1]"
            ) or diag("got: $e");
        }
        for my $check ( grep { length } split /;/, $field[4] // q{} ) {
            my ( $key, $want ) = split /=/, $check, 2;
            my ( $value, $std_dev ) = split / /, $want;
            my $m = $s->get($key);
            ok( $m->{value} == $value && $m->{std_dev} == $std_dev, "$field[0]: $check" ) or diag("got $m->{value} $m->{std_dev}");
        }
        $cases++;
    }
    cmp_ok( $cases, '>', 0, 'a config case was replayed' );
    done_testing;
};

my $s      = $class->new;
my $before = $s->fingerprint;
$s->set( 'constants.gravitational_constant', 6.7e-11, 1e-14 );
ok( $s->get('constants.gravitational_constant')->{std_dev} == 1e-14 && $s->fingerprint != $before, 'set' );
$s->set_named( 'constants', 'codata2022' );
is( $s->fingerprint, $before, 'set_named' );
$s->set_fraction( 'constants.gravitational_constant', 1, 4 );
is( $s->get('constants.gravitational_constant')->{value},                            0.25, 'set_fraction' );
is( $class->from_yaml( $s->yaml )->get('constants.gravitational_constant')->{value}, 0.25, 'yaml round trip' );
like( $s->describe, qr/cone_half_angle/, 'describe' );
ok( $s->validate, 'validate' );
my $failed = eval { $s->set( 'no.such.key', 1 ); 1 };
isa_ok( $@, 'Math::RiceMath::Machdesign::Error', 'an unknown key' );
is( $s->get('constants.gravitational_constant')->{value}, 0.25, 'an error does not change the settings' );

my $file = File::Temp->new( SUFFIX => '.yml' );
print {$file} "machdesign:\n  constants.speed_of_light: 3e8\n";
close $file or BAIL_OUT("cannot write $file: $!");
is( $class->from_file( $file->filename )->get('constants.speed_of_light')->{value}, 3e8, 'from file' );
my $env = $class->from_environment( { PATH => '/bin', RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT => '3e8' } );
is( $env->get('constants.speed_of_light')->{value},       3e8, 'from variables' );
is( $class->new->apply_environment( { PATH => '/bin' } ), 0,   'a variable of another name is not used' );

my $plain = endurance_limit_estimate(6e8);
is( endurance_limit_estimate( 6e8, { settings => $class->new } ),                  $plain, 'default and settings agree' );
is( Math::RiceMath::Machdesign::endurance_limit_estimate_with( $class->new, 6e8 ), $plain, 'the _with form' );
my $page = $class->from_yaml("machdesign:\n  endurance_limit.ratio: 0.45\n");
is( endurance_limit_estimate( 8.0e8, { settings => $page } ), 360_000_000, 'the settings of the user page' );
$class->set_default( $class->new->set( 'endurance_limit.ratio', 0.45 ) );
ok( defined $class->get_default, 'set default' );
is( endurance_limit_estimate(8.0e8), 360_000_000, 'the default settings are used' );
$class->set_default(undef);
ok( !defined $class->get_default, 'reset default' );
is( endurance_limit_estimate(6e8), $plain, 'the built-in default after a reset' );
done_testing;
