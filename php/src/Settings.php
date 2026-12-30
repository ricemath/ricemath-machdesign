<?php

declare(strict_types=1);

namespace RiceMath\Machdesign;

use FFI;
use FFI\CData;

/** A block of settings: the constants of the formulas, each with a standard deviation. */
final class Settings
{
    private CData $block;

    /** Make the default settings. */
    public function __construct()
    {
        $ffi = Native::ffi();
        $this->block = $ffi->new('uint8_t[' . max($ffi->rm_machdesign_settings_size(), 1) . ']');
        if ($ffi->rm_machdesign_settings_align() > 16) {
            throw new MachdesignException(ErrorKind::Library, null, 'the settings block needs a larger alignment');
        }
        $detail = Native::detail();
        Native::check($ffi->rm_machdesign_settings_default($this->block, FFI::addr($detail)), $detail);
    }

    /** The C block (for the calls with a settings argument). */
    public function block(): CData
    {
        return $this->block;
    }

    /** Make settings from the section `machdesign` of a YAML text. */
    public static function fromYaml(string $text): self
    {
        $settings = new self();
        $settings->applyYaml($text);
        return $settings;
    }

    /** Make settings from the text of a `.env` file. */
    public static function fromEnvText(string $text): self
    {
        $settings = new self();
        $settings->applyEnvText($text);
        return $settings;
    }

    /**
     * Make settings from the variables RICEMATH_MACHDESIGN_* of a list of variables.
     *
     * @param array<string, string> $environment for example getenv()
     */
    public static function fromEnvironment(array $environment): self
    {
        $settings = new self();
        foreach ($environment as $name => $value) {
            $settings->applyEnvVar((string) $name, (string) $value);
        }
        return $settings;
    }

    /** Apply a YAML text; return the number of lines applied. */
    public function applyYaml(string $text): int
    {
        $detail = Native::detail();
        $applied = Native::ffi()->new('size_t[1]');
        $bytes = Native::bytes($text);
        $status = Native::ffi()->rm_machdesign_settings_apply_yaml($this->block, $bytes, strlen($text), $applied, FFI::addr($detail));
        Native::check($status, $detail);
        return (int) $applied[0];
    }

    /** Apply the text of a `.env` file; return the number of lines applied. */
    public function applyEnvText(string $text): int
    {
        $detail = Native::detail();
        $applied = Native::ffi()->new('size_t[1]');
        $bytes = Native::bytes($text);
        $status = Native::ffi()->rm_machdesign_settings_apply_env_text($this->block, $bytes, strlen($text), $applied, FFI::addr($detail));
        Native::check($status, $detail);
        return (int) $applied[0];
    }

    /** Apply one variable; return true when its name is for this library. */
    public function applyEnvVar(string $name, string $value): bool
    {
        $detail = Native::detail();
        $used = Native::ffi()->new('int32_t[1]');
        $n = Native::bytes($name);
        $v = Native::bytes($value);
        $status = Native::ffi()->rm_machdesign_settings_apply_env_var(
            $this->block, $n, strlen($name), $v, strlen($value), $used, FFI::addr($detail),
        );
        Native::check($status, $detail);
        return $used[0] !== 0;
    }

    /** Read a setting by key (`name`, `field.coefficient`, or the same with `_sd`). */
    public function get(string $key): Measured
    {
        $detail = Native::detail();
        $out = Native::ffi()->new('rm_machdesign_measured');
        $k = Native::bytes($key);
        $status = Native::ffi()->rm_machdesign_settings_get($this->block, $k, strlen($key), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new Measured((float) $out->value, (float) $out->std_dev);
    }

    /** Set a setting by key, with a value and a standard deviation. */
    public function set(string $key, float $value, float $stdDev = 0.0): void
    {
        $detail = Native::detail();
        $k = Native::bytes($key);
        $status = Native::ffi()->rm_machdesign_settings_set($this->block, $k, strlen($key), $value, $stdDev, FFI::addr($detail));
        Native::check($status, $detail);
    }

    /** Set a setting to the exact fraction num / den. */
    public function setFraction(string $key, int $num, int $den): void
    {
        $detail = Native::detail();
        $k = Native::bytes($key);
        $status = Native::ffi()->rm_machdesign_settings_set_fraction($this->block, $k, strlen($key), $num, $den, FFI::addr($detail));
        Native::check($status, $detail);
    }

    /** Select a named set for a set field. */
    public function setNamed(string $key, string $set): void
    {
        $detail = Native::detail();
        $k = Native::bytes($key);
        $s = Native::bytes($set);
        $status = Native::ffi()->rm_machdesign_settings_set_named($this->block, $k, strlen($key), $s, strlen($set), FFI::addr($detail));
        Native::check($status, $detail);
    }

    /** Write the settings as config text. */
    public function yaml(): string
    {
        $capacity = 4096;
        for ($try = 0; $try < 2; ++$try) {
            $detail = Native::detail();
            $buffer = Native::ffi()->new('uint8_t[' . $capacity . ']');
            $needed = Native::ffi()->new('size_t[1]');
            $status = Native::ffi()->rm_machdesign_settings_yaml($this->block, $buffer, $capacity, $needed, FFI::addr($detail));
            if ($status === 0 && $needed[0] <= $capacity) {
                return FFI::string($buffer, (int) $needed[0]);
            }
            if ($status !== 0 && $needed[0] <= $capacity) {
                Native::check($status, $detail);
            }
            $capacity = (int) $needed[0];
        }
        throw new MachdesignException(ErrorKind::Internal, null, 'the size of the settings text changed');
    }

    /** A number (as 16 hex digits) that is the same for the same settings. */
    public function fingerprint(): string
    {
        $detail = Native::detail();
        $out = Native::ffi()->new('uint64_t[1]');
        Native::check(Native::ffi()->rm_machdesign_settings_fingerprint($this->block, $out, FFI::addr($detail)), $detail);
        return sprintf('%016x', $out[0]);
    }

    /** Check that all settings are finite and in range. */
    public function validate(): void
    {
        $detail = Native::detail();
        Native::check(Native::ffi()->rm_machdesign_settings_validate($this->block, FFI::addr($detail)), $detail);
    }

    /**
     * Describe each setting: key, unit, citation, locator and text.
     *
     * @return list<SettingInfo>
     */
    public static function describe(): array
    {
        $ffi = Native::ffi();
        $list = [];
        $count = (int) $ffi->rm_machdesign_settings_info_count();
        for ($i = 0; $i < $count; ++$i) {
            $detail = Native::detail();
            $info = $ffi->new('rm_machdesign_setting_info');
            Native::check($ffi->rm_machdesign_settings_info($i, FFI::addr($info), FFI::addr($detail)), $detail);
            $list[] = new SettingInfo(
                Native::text($info->key, (int) $info->key_len) ?? '',
                Native::text($info->unit, (int) $info->unit_len) ?? '',
                Native::text($info->citation, (int) $info->citation_len) ?? '',
                Native::text($info->locator, (int) $info->locator_len) ?? '',
                Native::text($info->text, (int) $info->text_len) ?? '',
                $info->exact === 1,
            );
        }
        return $list;
    }
}
