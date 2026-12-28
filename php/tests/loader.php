<?php

declare(strict_types=1);

error_reporting(E_ALL);

require dirname(__DIR__) . '/src/autoload.php';

use RiceMath\Sht\Library;
use RiceMath\Sht\Sht;
use RiceMath\Sht\ShtException;

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

function rejected(): ShtException
{
    try {
        Library::ffi();
    } catch (ShtException $error) {
        return $error;
    }
    fail('expected a load error');
}

$saved = getenv('RICEMATH_SHT_LIB');
$root = dirname(__DIR__, 2);
$built = $root . '/target/release/libricemath_sht_capi.so';

Library::reset();
putenv('RICEMATH_SHT_LIB=/no/such/libricemath_sht_capi.so');
$missing = rejected();
$text = $missing->argument . ' ' . $missing->reason;
if (!str_contains($text, '/no/such/libricemath_sht_capi.so')) {
    fail('the error does not name RICEMATH_SHT_LIB: ' . $text);
}
if (!str_contains($text, 'php/lib/libricemath_sht_capi.so')) {
    fail('the error does not name php/lib: ' . $text);
}
if (!str_contains($text, 'system search:')) {
    fail('the error does not name the system search: ' . $text);
}

Library::reset();
putenv('RICEMATH_SHT_LIB');
$unset = rejected();
$unsetText = $unset->reason;
if (!str_contains($unsetText, 'php/lib/') || !str_contains($unsetText, 'system search:')) {
    fail('the error does not name the paths that were tried: ' . $unsetText);
}

$library = is_string($saved) && $saved !== '' && is_file($saved) ? $saved : $built;
if (!is_file($library)) {
    fail('the C library is not built: ' . $library);
}
Library::reset();
putenv('RICEMATH_SHT_LIB=' . $library);
if (Sht::coefficientIndex(2, 2, 1) !== 4) {
    fail('load did not call the library');
}
echo "loader ok\n";
