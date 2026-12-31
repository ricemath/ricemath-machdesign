use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib", "$FindBin::Bin/../lib";
use File::Temp ();
use File::Spec;
use Test::More;
use TestHelper;
use Math::RiceMath::Machdesign::Native;

# Given controlled discovery sources, when lookup runs, then precedence and diagnostics are deterministic.
my $candidate = File::Temp->new;
my $path      = $candidate->filename;
{
    local $ENV{PLRMATHMACHDESIGN_LIB} = $path;
    local *Math::RiceMath::Machdesign::Native::_alien_library = sub { die "Alien must not run" };
    is( Math::RiceMath::Machdesign::Native::_library_path(), $path, "explicit variable first" );
}
{
    local $ENV{PLRMATHMACHDESIGN_LIB};
    local *Math::RiceMath::Machdesign::Native::_alien_library = sub { return $path };
    local *FFI::CheckLib::find_lib                            = sub { die "system must not run" };
    is( Math::RiceMath::Machdesign::Native::_library_path(), $path, "optional Alien before system" );
}
{
    local $ENV{PLRMATHMACHDESIGN_LIB};
    local *Math::RiceMath::Machdesign::Native::_alien_library      = sub { return };
    local *FFI::CheckLib::find_lib                                 = sub { return $path };
    local *Math::RiceMath::Machdesign::Native::_repository_library = sub { die "target must not run" };
    is( Math::RiceMath::Machdesign::Native::_library_path(), $path, "system before target" );
}
{
    local $ENV{PLRMATHMACHDESIGN_LIB}                              = q{};
    local *Math::RiceMath::Machdesign::Native::_alien_library      = sub { return };
    local *FFI::CheckLib::find_lib                                 = sub { return };
    local *Math::RiceMath::Machdesign::Native::_repository_library = sub { return $path };
    is( Math::RiceMath::Machdesign::Native::_library_path(), $path, "target fallback for empty variable" );
}
{
    local $ENV{PLRMATHMACHDESIGN_LIB};
    local *Math::RiceMath::Machdesign::Native::_alien_library      = sub { return };
    local *FFI::CheckLib::find_lib                                 = sub { return };
    local *Math::RiceMath::Machdesign::Native::_repository_library = sub { return };
    my $ok = eval { require Math::RiceMath::Machdesign; Math::RiceMath::Machdesign::Native::_ffi(); 1 };
    ok( !$ok, "no library fails on load" );
    like(
        $@, qr/install ricemath-machdesign-capi.*Alien::RiceMath.*FFI::Platypus.*FFI::CheckLib.*PLRMATHMACHDESIGN_LIB/s,
        "one diagnostic names the C library, packages and variable"
    );
}
{
    local $ENV{PLRMATHMACHDESIGN_LIB} = "$path.missing";
    local *Math::RiceMath::Machdesign::Native::_alien_library = sub { die "invalid explicit path must not fall back" };
    my $ok = eval { Math::RiceMath::Machdesign::Native::_library_path(); 1 };
    ok( !$ok, "invalid explicit path fails" );
    like( $@, qr/set PLRMATHMACHDESIGN_LIB/, "invalid path gives actionable error" );
}
{
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return ( "$path.missing", $path ) };
    is_deeply( [ Alien::RiceMath::dynamic_libs() ], [ "$path.missing", $path ], "provider paths are controlled" );
    ok( Alien::RiceMath->can('dynamic_libs'), "optional provider is installed for this test" );
    is( Math::RiceMath::Machdesign::Native::_alien_library(), $path, "installed Alien returns an existing library" );
}
subtest platform_target_names => sub {
    TestHelper::needs_folder('capi');
    my $target = File::Temp->newdir;
    local $ENV{CARGO_TARGET_DIR} = "$target";
    for my $profile (qw(debug release)) {
        mkdir File::Spec->catdir( "$target", $profile ) or BAIL_OUT("mkdir: $!");
        for my $name (qw(libricemath_machdesign_capi.so libricemath_machdesign_capi.dylib ricemath_machdesign_capi.dll)) {
            my $file = File::Spec->catfile( "$target", $profile, $name );
            open my $out, '>', $file or BAIL_OUT("create target library: $!");
            close $out or BAIL_OUT("close target library: $!");
            is( Math::RiceMath::Machdesign::Native::_repository_library(), $file, "$profile $name" );
            unlink $file or BAIL_OUT("remove target library: $!");
        }
    }
    done_testing;
};
done_testing;
