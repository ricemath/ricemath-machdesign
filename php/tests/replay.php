<?php

declare(strict_types=1);

// Replay of the reference rows of tests/data/*.tsv (the files that the Java replay reads): same tolerance, 1e-9 relative.
require __DIR__ . '/common.php';

use RiceMath\Machdesign\Machdesign;

$rows = 0;
$replayed = [];
$files = glob(dirname(__DIR__, 2) . '/tests/data/*.tsv') ?: [];
sort($files);
foreach ($files as $file) {
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        $f = explode("\t", $line);
        if (count($f) < 3 || str_starts_with($line, '#')) {
            continue;
        }
        $name = camel((string) preg_replace('/\d+$/', '', $f[0]));
        $inputs = array_map('floatval', explode(',', $f[1]));
        if (!method_exists(Machdesign::class, $name)) {
            continue;
        }
        $m = new ReflectionMethod(Machdesign::class, $name);
        $allFloat = array_reduce($m->getParameters(), static fn (bool $c, ReflectionParameter $p): bool => $c && (string) $p->getType() === 'float', true);
        if ($m->getNumberOfParameters() !== count($inputs) || !$allFloat) {
            continue;
        }
        $r = $m->invokeArgs(null, $inputs);
        $got = is_object($r) ? array_map(static fn ($v): float => (float) $v, array_values(get_object_vars($r))) : [(float) $r];
        $want = array_map('floatval', explode(',', $f[2]));
        check(count($got) >= count($want), "$f[0]: " . count($got) . ' outputs, ' . count($want) . ' expected');
        foreach ($want as $i => $w) {
            $g = $got[$i] ?? NAN;
            check(abs($g - $w) <= 1e-9 * max(abs($w), 1e-12), "$f[0][$i]: $g vs $w");
        }
        $replayed[$name] = true;
        ++$rows;
    }
}
check($rows > 0, 'no reference row matched a function');
echo "replay: $rows reference rows in double; the C library has no float form, so there is no float replay\n";
$none = [];
foreach ((new ReflectionClass(Machdesign::class))->getMethods(ReflectionMethod::IS_STATIC) as $m) {
    if (!isset($replayed[$m->getName()])) {
        $none[] = $m->getName();
    }
}
echo 'no replay data (not a failure): ', count($none), " functions have no row with only number arguments in tests/data:\n";
echo '  ', implode(', ', $none), "\n";
finish('replay');
