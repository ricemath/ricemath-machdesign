step "Languages: each function of the C header, names of the C library, programs of the C page"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
lang_target="${CARGO_TARGET_DIR:-target}"
lang_lib="$lang_target/debug/libricemath_machdesign_capi"
python3 -I tools/check_language_functions.py --exports "$lang_lib.so"
python3 -I tools/check_c_page.py "$lang_lib.a"
