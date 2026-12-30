<?php

declare(strict_types=1);

// Each function of the C headers needs a call in php/src/ or a line in php/not-in-this-package.tsv.
require __DIR__ . '/common.php';

$names = headerNames();
check(count($names) > 0, 'the headers have no function name: nothing was checked');
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv') ?: [] as $line) {
    $parts = explode("\t", rtrim($line, "\r\n"));
    if ($line[0] !== '#' && count($parts) >= 2 && $parts[1] !== '') {
        $reasons[$parts[0]] = $parts[1];
    }
}
$missing = [];
foreach ($names as $name) {
    $called = str_contains($source, 'rm_machdesign_' . $name . '(');
    if (!$called && !isset($reasons[$name]) && !isset($reasons['rm_machdesign_' . $name])) {
        $missing[] = $name;
        fwrite(STDERR, "FAIL: no call and no line in not-in-this-package.tsv: $name\n");
    }
}
check($missing === [], count($missing) . ' functions of the headers have no call');
// Each name that has a line in the table must be in the headers.
foreach (array_keys($reasons) as $name) {
    check(in_array(str_replace('rm_machdesign_', '', $name), $names, true), "not-in-this-package.tsv names an unknown function: $name");
}
echo 'coverage: ', count($names) - count($reasons), ' of ', count($names), " functions have a call\n";
finish('coverage');
