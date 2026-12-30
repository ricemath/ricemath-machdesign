<?php
// DO NOT EDIT: written by tools/gen_php.py from capi/include/ricemath_machdesign.h.

declare(strict_types=1);

namespace RiceMath\Machdesign;

/** The kind of an error: the status code of the C library. */
enum ErrorKind: int
{
    case Library = -1;
    case NullPointer = 1;
    case Internal = 2;
    case BadUtf8 = 3;
    case BadArgument = 4;
    case OutOfRange = 10;
    case NotFinite = 11;
    case BadSetting = 12;
    case BadStdDev = 20;
    case BadCorrelation = 21;
    case Unavailable = 22;
    case ConfigUnknownKey = 30;
    case ConfigUnknownSet = 31;
    case ConfigBadNumber = 32;
    case ConfigOutOfRange = 33;
    case ConfigNegativeStdDev = 34;
    case ConfigBadSyntax = 35;
    case ConfigTooDeep = 36;
    case ConfigDuplicateKey = 37;
    case ConfigDuplicateSection = 38;
    case ConfigNotSupported = 39;
    case Unknown = 99;
    case LengthMismatch = 5;

    /** Return the kind of a status code. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status) ?? self::Unknown;
    }
}
