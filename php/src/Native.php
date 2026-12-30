<?php

declare(strict_types=1);

namespace RiceMath\Machdesign;

use FFI;
use FFI\CData;

/** The link to the C library: the loader and the helpers that move values across the boundary. */
final class Native
{
    private static ?FFI $ffi = null;

    /**
     * The files to try, in order: the variable RICEMATH_MACHDESIGN_LIB, the folder php/lib, the system search.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $found = [];
        $env = getenv('RICEMATH_MACHDESIGN_LIB');
        if (is_string($env) && $env !== '') {
            $found[] = $env;
        }
        $name = match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_machdesign_capi.dll',
            'Darwin' => 'libricemath_machdesign_capi.dylib',
            default => 'libricemath_machdesign_capi.so',
        };
        $found[] = dirname(__DIR__) . '/lib/' . $name;
        $found[] = $name;
        return $found;
    }

    /**
     * Open the first library of a list.
     *
     * @param list<string> $files
     */
    public static function open(array $files): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new MachdesignException(ErrorKind::Library, null, 'the PHP extension ffi is not loaded');
        }
        $text = file_get_contents(__DIR__ . '/declarations.h');
        if ($text === false) {
            throw new MachdesignException(ErrorKind::Library, null, 'cannot read declarations.h');
        }
        $tried = [];
        foreach ($files as $file) {
            try {
                return FFI::cdef($text, $file);
            } catch (\Throwable $e) {
                $tried[] = $file . ' (' . $e->getMessage() . ')';
            }
        }
        throw new MachdesignException(ErrorKind::Library, null, 'cannot load the library; tried: ' . implode('; ', $tried));
    }

    /** The FFI object of the library (opened one time). */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::open(self::candidates());
    }

    /** A new error detail. */
    public static function detail(): CData
    {
        return self::ffi()->new('rm_machdesign_detail');
    }

    /** Throw an exception when a status is not 0. */
    public static function check(int $status, CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kind = ErrorKind::fromStatus($status);
        throw new MachdesignException(
            $kind,
            self::text($detail->argument, (int) $detail->argument_len),
            self::text($detail->reason, (int) $detail->reason_len),
            (int) $detail->line,
            (int) $detail->start,
            (int) $detail->end,
        );
    }

    /** Read static text of the library, or null. */
    public static function text(?CData $pointer, int $length): ?string
    {
        if ($pointer === null || $length === 0) {
            return null;
        }
        return FFI::string($pointer, $length);
    }

    /**
     * Copy a list of numbers into a C array.
     *
     * @param array<int|string, int|float> $values
     */
    public static function doubles(array $values): CData
    {
        $c = self::ffi()->new('double[' . max(count($values), 1) . ']');
        $i = 0;
        foreach ($values as $value) {
            $c[$i++] = (float) $value;
        }
        return $c;
    }

    /**
     * Copy a list of welds into a C array.
     *
     * @param array<int|string, Weld> $welds
     */
    public static function welds(array $welds): CData
    {
        $c = self::ffi()->new('rm_machdesign_weld[' . max(count($welds), 1) . ']');
        $i = 0;
        foreach ($welds as $weld) {
            $c[$i]->x1_m = $weld->x1;
            $c[$i]->y1_m = $weld->y1;
            $c[$i]->x2_m = $weld->x2;
            $c[$i]->y2_m = $weld->y2;
            $c[$i]->leg_m = $weld->leg;
            ++$i;
        }
        return $c;
    }

    /** A pointer to one number, or null. */
    public static function optional(?float $value): ?CData
    {
        if ($value === null) {
            return null;
        }
        $c = self::ffi()->new('double[1]');
        $c[0] = $value;
        return $c;
    }

    /** Copy text into a C array of bytes. */
    public static function bytes(string $text): CData
    {
        $c = self::ffi()->new('uint8_t[' . max(strlen($text), 1) . ']');
        if ($text !== '') {
            FFI::memcpy($c, $text, strlen($text));
        }
        return $c;
    }

    /**
     * Return the common length of lists, or throw when the lengths differ.
     *
     * @param array<string, array<int|string, mixed>> $lists
     */
    public static function sameLength(array $lists): int
    {
        $length = null;
        foreach ($lists as $name => $list) {
            $length ??= count($list);
            if (count($list) !== $length) {
                throw new MachdesignException(ErrorKind::LengthMismatch, $name, 'the lists have different lengths');
            }
        }
        return $length ?? 0;
    }

    /**
     * Copy measured numbers into a C array.
     *
     * @param array<int|string, Measured> $inputs
     */
    public static function measured(array $inputs, int $count): CData
    {
        if (count($inputs) !== $count) {
            throw new MachdesignException(ErrorKind::BadArgument, 'inputs', 'needs ' . $count . ' measured numbers');
        }
        $c = self::ffi()->new('rm_machdesign_measured[' . max($count, 1) . ']');
        $i = 0;
        foreach ($inputs as $input) {
            $c[$i]->value = $input->value;
            $c[$i]->std_dev = $input->stdDev;
            ++$i;
        }
        return $c;
    }

    /**
     * Flatten a square correlation matrix, or return null.
     *
     * @param list<list<float>>|null $matrix
     */
    public static function correlation(?array $matrix, int $count): ?CData
    {
        if ($matrix === null) {
            return null;
        }
        $flat = [];
        foreach ($matrix as $row) {
            $flat = array_merge($flat, array_values($row));
        }
        if (count($matrix) !== $count || count($flat) !== $count * $count) {
            throw new MachdesignException(ErrorKind::BadArgument, 'correlation', 'needs a square matrix of ' . $count . ' rows');
        }
        return self::doubles($flat);
    }

    /** Read an uncertain result. */
    public static function uncertain(CData $r): Uncertain
    {
        $warning = null;
        if ($r->warning_kind !== 0) {
            $input = self::text($r->warning_input, (int) $r->warning_input_len) ?? '';
            $warning = new Warning(WarningKind::from($r->warning_kind), $input);
        }
        return new Uncertain((float) $r->value, (float) $r->std_dev, $warning);
    }

    /**
     * Read numbers from a C array.
     *
     * @return list<float>
     */
    public static function list(CData $c, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; ++$i) {
            $out[] = (float) $c[$i];
        }
        return $out;
    }

    /**
     * Read flags from a C array.
     *
     * @return list<bool>
     */
    public static function flags(CData $c, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; ++$i) {
            $out[] = $c[$i] !== 0;
        }
        return $out;
    }

    /** Read the result of a batch call. */
    public static function batch(CData $out, int $length, int $badIndex, int $badStatus): BatchResult
    {
        $bad = $badStatus !== 0 && $badIndex >= 0 && $badIndex < $length;
        return new BatchResult(self::list($out, $length), $bad ? $badIndex : null, $bad ? ErrorKind::fromStatus($badStatus) : null);
    }
}
