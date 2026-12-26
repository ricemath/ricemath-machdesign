use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Machdesign',
    VERSION_FROM     => 'lib/Math/RiceMath/Machdesign.pm',
    ABSTRACT         => 'Formulas for machine design over the ricemath-machdesign C library',
    LICENSE          => 'open_source',
    MIN_PERL_VERSION => '5.016',
    PREREQ_PM        => { 'FFI::Platypus' => '2.00', 'Scalar::Util' => 0, 'File::Spec' => 0 },
    TEST_REQUIRES    => { 'Test::More'    => 0 },
    test             => { TESTS           => 't/*.t' },
);
