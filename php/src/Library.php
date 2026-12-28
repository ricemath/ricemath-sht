<?php

declare(strict_types=1);

namespace RiceMath\Sht;

/** Loads the C library and moves numbers between PHP lists and C buffers. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Drop the loaded library so a test can try another path. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return the loaded library. The first successful load is kept. */
    public static function ffi(): \FFI
    {
        if (self::$ffi instanceof \FFI) {
            return self::$ffi;
        }
        $text = file_get_contents(__DIR__ . '/declarations.h');
        if ($text === false) {
            throw new ShtException(ErrorKind::Internal, 'declarations', 'cannot read declarations.h');
        }
        self::$ffi = self::open($text);
        return self::$ffi;
    }

    /**
     * Allocate a C buffer and copy an input list into it.
     *
     * @param array<int, float|int>|int $spec a list of numbers, or an output length
     * @return array{0: ?\FFI\CData, 1: int}
     */
    public static function alloc(\FFI $ffi, string $element, int $width, string $members, mixed $spec): array
    {
        if (is_array($spec)) {
            $flat = array_values($spec);
            if ($width < 1 || count($flat) % $width !== 0) {
                $text = 'buffer length is not a multiple of the element width';
                throw new ShtException(ErrorKind::Length, 'buffer', $text);
            }
            $count = intdiv(count($flat), $width);
        } else {
            $count = (int) $spec;
            $flat = null;
            if ($count < 0) {
                throw new ShtException(ErrorKind::Length, 'buffer', 'a buffer length is negative');
            }
        }
        if ($count === 0) {
            return [null, 0];
        }
        $buf = $ffi->new($element . '[' . $count . ']');
        if (is_array($flat)) {
            self::fill($buf, $count, $members, $flat);
        }
        return [$buf, $count];
    }

    /** Return the numbers in a C buffer. An empty buffer gives an empty list. */
    public static function readBack(mixed $buf, int $count, string $members): array
    {
        if (!$buf instanceof \FFI\CData || $count === 0) {
            return [];
        }
        $names = $members === '' ? [] : explode(',', $members);
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            if ($names === []) {
                $out[] = $buf[$i];
                continue;
            }
            foreach ($names as $member) {
                $out[] = $buf[$i]->{$member};
            }
        }
        return $out;
    }

    /** Throw when the C function rejects the input. */
    public static function check(\FFI $ffi, int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kind = ErrorKind::fromStatus($status);
        $argument = self::bytes($detail->argument, 32);
        $reason = self::bytes($detail->reason, 128);
        throw new ShtException($kind, $argument, $reason);
    }

    /** @param array<int, float|int> $flat */
    private static function fill(\FFI\CData $buf, int $count, string $members, array $flat): void
    {
        $names = $members === '' ? [] : explode(',', $members);
        $width = $names === [] ? 1 : count($names);
        for ($i = 0; $i < $count; $i++) {
            if ($names === []) {
                $buf[$i] = $flat[$i];
                continue;
            }
            foreach ($names as $k => $member) {
                $buf[$i]->{$member} = $flat[$i * $width + $k];
            }
        }
    }

    /** Read a zero-ended byte array. A cast to char* crashes PHP 8.5. */
    private static function bytes(\FFI\CData $field, int $limit): string
    {
        $out = '';
        for ($i = 0; $i < $limit; $i++) {
            $byte = $field[$i];
            if ($byte === 0) {
                break;
            }
            $out .= chr($byte);
        }
        return $out;
    }

    private static function open(string $decl): \FFI
    {
        $tried = [];
        $env = getenv('RICEMATH_SHT_LIB');
        if (is_string($env) && $env !== '') {
            $tried[] = 'RICEMATH_SHT_LIB=' . $env;
            if (is_file($env)) {
                $opened = self::tryOpen($decl, $env);
                if ($opened instanceof \FFI) {
                    return $opened;
                }
            }
        }
        $dir = dirname(__DIR__) . '/lib';
        $names = ['libricemath_sht_capi.so', 'libricemath_sht_capi.dylib', 'ricemath_sht_capi.dll'];
        foreach ($names as $name) {
            $path = $dir . '/' . $name;
            $tried[] = $path;
            if (!is_file($path)) {
                continue;
            }
            $opened = self::tryOpen($decl, $path);
            if ($opened instanceof \FFI) {
                return $opened;
            }
        }
        foreach ($names as $name) {
            $tried[] = 'system search: ' . $name;
            $opened = self::tryOpen($decl, $name);
            if ($opened instanceof \FFI) {
                return $opened;
            }
        }
        $text = 'Cannot load the ricemath-sht C library. Tried: ' . implode('; ', $tried);
        throw new ShtException(ErrorKind::Internal, 'library', $text);
    }

    private static function tryOpen(string $decl, string $path): ?\FFI
    {
        set_error_handler(static function (int $level, string $message): bool {
            unset($level, $message);
            return true;
        });
        try {
            return \FFI::cdef($decl, $path);
        } catch (\Throwable) {
            return null;
        } finally {
            restore_error_handler();
        }
    }
}
