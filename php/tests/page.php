<?php

declare(strict_types=1);

// The page php/README.md: run its example and compare the output, check the table and the banned text.
require __DIR__ . '/common.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require command');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    check(!str_contains($page, $word), "the page names a package index: $word");
}
check(preg_match('/\n## Release notes/', $page) === 1, 'no section Release notes');

$start = strpos($page, '## A first call');
check($start !== false, 'no section A first call');
$rest = substr($page, (int) $start);
check(preg_match('/```php\n(.*?)```\s*```text\n(.*?)```/s', $rest, $m) === 1, 'no example with its output');
$code = str_replace("require_once 'vendor/autoload.php';", "require_once '$root/php/src/autoload.php';", $m[1] ?? '');
check(str_contains($code, $root), 'the example has no line to load the package');
$dir = $root . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
file_put_contents($dir . '/example.php', $code);
$lib = getenv('RICEMATH_MACHDESIGN_LIB');
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 ' . escapeshellarg($dir . '/example.php') . ' 2>&1';
$output = (string) shell_exec(($lib !== false ? 'RICEMATH_MACHDESIGN_LIB=' . escapeshellarg($lib) . ' ' : '') . $command);
check(trim($output) === trim($m[2] ?? ''), "the example output differs:\n$output\nexpected:\n" . ($m[2] ?? ''));

// The table has each method of the package, each one time as the first name of a line or as a form on that line.
$source = (string) file_get_contents($root . '/php/src/Machdesign.php');
preg_match_all('/public static function (\w+)\(/', $source, $methods);
check(count($methods[1]) > 0, 'no method in Machdesign.php');
$table = substr($page, (int) strpos($page, '<!-- functions:begin -->'), (int) strpos($page, '<!-- functions:end -->'));
foreach ($methods[1] as $name) {
    check(str_contains($table, '`' . $name . '`'), "the table has no line for $name");
}
finish('page');
