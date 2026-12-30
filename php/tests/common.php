<?php

declare(strict_types=1);

// Shared helpers of the test programs: each program ends with finish(), exit code 1 on a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $text at $file:$line\n");
    exit(1);
});
require_once dirname(__DIR__) . '/src/autoload.php';

$GLOBALS['failures'] = 0;

function check(bool $ok, string $message): void
{
    if (!$ok) {
        ++$GLOBALS['failures'];
        fwrite(STDERR, "FAIL: $message\n");
    }
}

function finish(string $name): void
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, "$name: {$GLOBALS['failures']} failures\n");
        exit(1);
    }
    echo "$name: ok\n";
}

function camel(string $name): string
{
    $words = explode('_', $name);
    return $words[0] . implode('', array_map('ucfirst', array_slice($words, 1)));
}

/** @return list<string> the function names (without the prefix rm_machdesign_) of the C headers */
function headerNames(): array
{
    $text = file_get_contents(dirname(__DIR__, 2) . '/capi/include/ricemath_machdesign.h');
    preg_match_all('/^(?:int32_t|size_t) rm_machdesign_(\w+)\(/m', (string) $text, $found);
    return $found[1];
}

function expectError(callable $call, RiceMath\Machdesign\ErrorKind $kind, ?string $argument, string $label): void
{
    try {
        $call();
        check(false, "$label: no exception");
    } catch (RiceMath\Machdesign\MachdesignException $e) {
        check($e->kind === $kind, "$label: kind {$e->kind->name}, wanted {$kind->name}");
        if ($argument !== null) {
            check($e->argument === $argument, "$label: argument " . var_export($e->argument, true));
        }
    }
}
