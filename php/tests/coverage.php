<?php

declare(strict_types=1);

error_reporting(E_ALL);

/**
 * Fail when a C function has no call in the wrapper and no reason line.
 *
 * @param list<string> $names
 * @param array<string, string> $excused
 * @return list<string>
 */
function missingCalls(array $names, string $source, array $excused): array
{
    $bad = [];
    foreach ($names as $name) {
        $call = $name . '(';
        if (!str_contains($source, $call) && !isset($excused[$name])) {
            $bad[] = $name;
        }
    }
    return $bad;
}

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

$root = dirname(__DIR__, 2);
$header = file_get_contents($root . '/capi/include/ricemath_sht.h');
if ($header === false) {
    fail('cannot read the C header');
}
preg_match_all('/\brm_sht_[A-Za-z0-9_]+(?=\s*\()/', $header, $found);
$names = array_values(array_unique($found[0]));
if ($names === []) {
    fail('the C header has no function');
}

$probe = missingCalls(['rm_sht_not_a_real_function'], '', []);
if ($probe !== ['rm_sht_not_a_real_function']) {
    fail('the coverage check did not name a missing function');
}

$source = '';
foreach (glob($root . '/php/src/*.php') ?: [] as $path) {
    $text = file_get_contents($path);
    if ($text === false) {
        fail('cannot read ' . $path);
    }
    $source .= $text;
}
$excused = [];
$tsv = $root . '/php/not-in-this-package.tsv';
if (is_file($tsv)) {
    foreach (file($tsv, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || str_starts_with($line, '#')) {
            continue;
        }
        $parts = explode("\t", $line, 2);
        if (count($parts) !== 2 || $parts[0] === '' || $parts[1] === '') {
            fail('bad line in not-in-this-package.tsv: ' . $line);
        }
        $excused[$parts[0]] = $parts[1];
    }
}
$bad = missingCalls($names, $source, $excused);
if ($bad !== []) {
    fail('no PHP call and no reason line: ' . implode(', ', $bad));
}
echo 'coverage ok: ' . count($names) . " functions\n";
