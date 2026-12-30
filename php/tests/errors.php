<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\Machdesign\ErrorKind;
use RiceMath\Machdesign\Machdesign;
use RiceMath\Machdesign\Measured;
use RiceMath\Machdesign\Settings;

expectError(static fn () => Machdesign::boltTorque(0.2, 0.01, -1.0), ErrorKind::OutOfRange, 'force', 'negative force');
expectError(static fn () => Machdesign::boltTorque(NAN, 0.01, 1.0), ErrorKind::NotFinite, null, 'NaN');
expectError(static fn () => Machdesign::sizeFactor('no_such_set', 0.01), ErrorKind::ConfigUnknownSet, null, 'unknown set');
expectError(static fn () => (new Settings())->get('no.such.key'), ErrorKind::ConfigUnknownKey, null, 'unknown key');
expectError(static fn () => Machdesign::boltTorqueU([new Measured(1.0)]), ErrorKind::BadArgument, 'inputs', 'wrong count');
expectError(static fn () => Machdesign::palmgrenMinerDamage([1.0], [1.0, 2.0]), ErrorKind::OutOfRange, null, 'lists');
expectError(static fn () => Machdesign::octahedralShearStressBatch([1.0], [1.0, 2.0], [1.0]), ErrorKind::LengthMismatch, 's2', 'batch length');

try {
    Machdesign::boltTorque(0.2, 0.01, -1.0);
} catch (RiceMath\Machdesign\MachdesignException $e) {
    check($e->reason !== null && $e->reason !== '', 'the reason is set');
    check(str_contains($e->getMessage(), 'force'), 'the message names the argument');
    check($e->getCode() === ErrorKind::OutOfRange->value, 'the code is the status');
}

$s = new Settings();
$s->set('constants.speed_of_light', 2.0, 0.5);
check($s->get('constants.speed_of_light')->value === 2.0, 'set then get');
try {
    Settings::fromYaml("machdesign:\n  bad line without colon\n");
    check(false, 'bad yaml accepted');
} catch (RiceMath\Machdesign\MachdesignException $e) {
    check(str_starts_with($e->kind->name, 'Config'), 'a config error has a Config kind: ' . $e->kind->name);
    check($e->configLine > 0, 'a config error has a line');
}
$r = Machdesign::basquinCycles(1e5, 8e8, 3e8, 0.9);
check($r->noFailure === true && is_infinite($r->cycles), 'no failure gives infinity');
$bad = Machdesign::octahedralShearStressBatch([1.0, -1.0e999], [0.0, 0.0], [0.0, 0.0]);
check($bad->firstBadIndex === 1 && is_nan($bad->values[1]), 'a refused element gives NaN and its index');
finish('errors');
