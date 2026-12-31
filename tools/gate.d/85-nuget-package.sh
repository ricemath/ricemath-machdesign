step "NuGet package: pack with the native file of this platform, check the metadata, replay the tests from the package"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-machdesign-capi
bash csharp/pack.sh
