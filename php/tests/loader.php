<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\Machdesign\ErrorKind;
use RiceMath\Machdesign\MachdesignException;
use RiceMath\Machdesign\Native;

$original = getenv('RICEMATH_MACHDESIGN_LIB');
putenv('RICEMATH_MACHDESIGN_LIB=/no/such/dir/libx.so');
$list = Native::candidates();
check($list[0] === '/no/such/dir/libx.so', 'the variable comes first');
check(str_contains($list[1], '/php/lib/'), 'the folder php/lib comes second');
check(count($list) === 3 && !str_contains($list[2], '/'), 'the system search comes last');
try {
    Native::open(['/no/such/dir/libx.so', '/no/such/other.so']);
    check(false, 'a missing library was opened');
} catch (MachdesignException $e) {
    check($e->kind === ErrorKind::Library, 'kind Library');
    check(str_contains($e->getMessage(), '/no/such/dir/libx.so') && str_contains($e->getMessage(), '/no/such/other.so'), 'the message names what was tried');
}
putenv('RICEMATH_MACHDESIGN_LIB');
check(Native::candidates()[0] !== '/no/such/dir/libx.so', 'without the variable the first file changes');
putenv('RICEMATH_MACHDESIGN_LIB=' . $original);
// The library of the gate loads.
check(Native::ffi()->rm_machdesign_settings_size() > 0, 'the library loads');
finish('loader');
