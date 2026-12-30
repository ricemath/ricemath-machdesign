<?php

declare(strict_types=1);

namespace RiceMath\Machdesign;

/** The description of one setting. */
final readonly class SettingInfo
{
    public function __construct(
        public string $key,
        public string $unit,
        public string $citation,
        public string $locator,
        public string $text,
        public bool $exact,
    ) {
    }
}
