<?php

declare(strict_types=1);

namespace RiceMath\Machdesign;

/** The error of this package: the kind and the fields of the error detail of the C library. */
final class MachdesignException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly ?string $argument = null,
        public readonly ?string $reason = null,
        public readonly int $configLine = 0,
        public readonly int $start = 0,
        public readonly int $end = 0,
    ) {
        $text = $kind->name;
        if ($argument !== null && $argument !== '') {
            $text .= ': argument ' . $argument;
        }
        if ($reason !== null && $reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text, $kind->value);
    }
}
