use 5.030;
use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Machdesign',
    VERSION_FROM     => 'lib/Math/RiceMath/Machdesign.pm',
    ABSTRACT         => 'Formulas for machine design with settings and uncertain numbers',
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    LICENSE          => 'mit',
    MIN_PERL_VERSION => '5.030',
    PREREQ_PM        => {
        'Encode'        => 0,
        'FFI::CheckLib' => 0,
        'FFI::Platypus' => '2.00',
        'Scalar::Util'  => 0,
    },
    TEST_REQUIRES => { 'File::Temp' => 0, 'Test::More' => 0 },
    test          => { TESTS        => 't/*.t' },
    META_MERGE    => {
        'meta-spec' => { version => 2 },
        license     => [qw(mit apache_2_0)],
        resources   => {
            homepage   => 'https://ricemath.com',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-machdesign.git',
                web  => 'https://github.com/ricemath/ricemath-machdesign',
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-machdesign/issues' },
        },
    },
);
