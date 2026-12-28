<?php

declare(strict_types=1);

error_reporting(E_ALL);

require dirname(__DIR__) . '/src/autoload.php';

use RiceMath\Sht\Grid;
use RiceMath\Sht\Sht;

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

/** @return list<float> */
function numbers(string $text): array
{
    if ($text === '') {
        return [];
    }
    $out = [];
    foreach (explode(',', $text) as $part) {
        $out[] = (float) $part;
    }
    return $out;
}

/** @param list<float> ...$parts @return list<float> */
function joinParts(array ...$parts): array
{
    $out = [];
    foreach ($parts as $part) {
        foreach ($part as $value) {
            $out[] = $value;
        }
    }
    return $out;
}

function family(string $name): int
{
    $map = [
        'gauss_legendre' => Grid::GAUSS_LEGENDRE,
        'clenshaw_curtis' => Grid::CLENSHAW_CURTIS,
        'fejer' => Grid::FEJER,
        'driscoll_healy' => Grid::DRISCOLL_HEALY,
    ];
    $key = strtolower($name);
    if (!isset($map[$key])) {
        fail('unknown grid ' . $name);
    }
    return $map[$key];
}

/** @param list<string> $a @return list<float> */
function evaluate(string $name, array $a): array
{
    switch ($name) {
        case 'gauss_legendre_rings':
            $rings = Sht::gaussLegendreRings((int) $a[0]);
            return joinParts($rings->cosines, $rings->weights);
        case 'legendre_column':
            $count = (int) $a[1] - (int) $a[0] + 1;
            return Sht::legendreColumn((int) $a[0], (float) $a[2], $count);
        case 'legendre_value':
            return [Sht::legendreValue((int) $a[0], (int) $a[1], (float) $a[2])];
        case 'ring_weights':
            $grid = new Grid(family($a[0]), (int) $a[1], 0);
            return Sht::ringWeights($grid)->weights;
        case 'synthesis_at':
            return [Sht::synthesisAt(numbers($a[3]), (int) $a[0], (float) $a[1], (float) $a[2])];
        case 'wigner_d':
            return Sht::wignerD((int) $a[0], (float) $a[1]);
        case 'rotate':
            return Sht::rotate(numbers($a[4]), (int) $a[0], (float) $a[1], (float) $a[2], (float) $a[3]);
        case 'power_spectrum':
            return Sht::powerSpectrum(numbers($a[1]), (int) $a[0]);
        case 'spin_value':
            return [Sht::spinValue((int) $a[0], (int) $a[1], (int) $a[2], (float) $a[3])];
        case 'equal_area_rings':
            return Sht::equalAreaRings((int) $a[0]);
        case 'polar':
            $polar = Sht::polar((float) $a[0], (float) $a[1], [(float) $a[2], (float) $a[3], (float) $a[4]]);
            return [$polar->amplitude, $polar->amplitudeStdDev, $polar->phase, $polar->phaseStdDev];
        default:
            fail('unknown fixture function ' . $name);
    }
}

/** @param list<float> $got @param list<float> $want */
function agree(array $got, array $want, float $limit, string $label): void
{
    if (count($got) !== count($want)) {
        fail($label . ' length ' . count($got) . ' vs ' . count($want));
    }
    foreach ($got as $i => $value) {
        if (abs($value - $want[$i]) > $limit) {
            fail($label . ' item ' . $i . ': ' . $value . ' vs ' . $want[$i]);
        }
    }
}

$root = dirname(__DIR__, 2);
$path = $root . '/tests/fixtures/values.tsv';
$lines = file($path, FILE_IGNORE_NEW_LINES);
if ($lines === false) {
    fail('cannot read ' . $path);
}
$rows = [];
foreach ($lines as $line) {
    if ($line === '' || str_starts_with($line, '#') || str_starts_with($line, "function\t")) {
        continue;
    }
    $fields = explode("\t", $line);
    if (count($fields) !== 5 || $fields[2] !== '') {
        fail('fixture row ' . $line);
    }
    $rows[] = $fields;
}
$count = 0;
foreach ($rows as $row) {
    $args = explode(';', $row[1]);
    $got = evaluate($row[0], $args);
    $want = numbers($row[3]);
    $tolerance = str_starts_with($row[0], 'legendre_') ? 32768 * PHP_FLOAT_EPSILON : 1.0e-12;
    $scale = $row[4] === '' ? 1.0 : (float) $row[4];
    agree($got, $want, $tolerance * max(1.0, $scale), $row[0] . ' ' . $row[1]);
    $count++;
}
if ($count <= 100) {
    fail('fixture rows replayed');
}

$w32 = Sht::gaussLegendreRingsF32(3)->weights;
$w64 = Sht::gaussLegendreRings(3)->weights;
for ($i = 0; $i < 3; $i++) {
    if (abs($w32[$i] - $w64[$i]) >= 1.0e-6) {
        fail('f32 rings');
    }
}
$f64 = Sht::legendreValue(0, 2, 0.5);
$f32 = Sht::legendreValueF32(0, 2, 0.5);
if (abs($f64 - $f32) >= 1.0e-6) {
    fail('f32 legendre');
}

$coef = [1.0, 0.0, 0.5, 0.0, 0.25, 0.125];
$grid = new Grid(Grid::GAUSS_LEGENDRE, 2, 5);
$plain = Sht::synthesis($coef, 1, $grid);
$uncertain = Sht::synthesisU($coef, [0.0], 1, $grid);
foreach ($plain as $i => $value) {
    if ($value != $uncertain->value[$i] || $uncertain->uncertainty[$i] != 0.0) {
        fail('synthesis_u zero deviation');
    }
}
$back = Sht::analysis($plain, $grid, 1);
foreach ($coef as $i => $value) {
    if (abs($back[$i] - $value) >= 1.0e-12) {
        fail('analysis round trip ' . $i);
    }
}

$header = file_get_contents($root . '/capi/include/ricemath_sht.h');
if ($header === false) {
    fail('cannot read the C header');
}
preg_match_all('/\brm_sht_([A-Za-z0-9_]+)(?=\s*\()/', $header, $found);
$tested = [
    'gauss_legendre_rings' => true,
    'gauss_legendre_rings_f32' => true,
    'legendre_column' => true,
    'legendre_value' => true,
    'legendre_value_f32' => true,
    'ring_weights' => true,
    'synthesis_at' => true,
    'wigner_d' => true,
    'rotate' => true,
    'power_spectrum' => true,
    'spin_value' => true,
    'equal_area_rings' => true,
    'polar' => true,
    'synthesis' => true,
    'synthesis_u' => true,
    'analysis' => true,
];
foreach (array_unique($found[1]) as $name) {
    if (isset($tested[$name])) {
        continue;
    }
    $reason = 'no replay data in the Java fixture tests/fixtures/values.tsv';
    if (str_ends_with($name, '_f32')) {
        $reason = 'the Java fixture has no float column; the float spot checks are only the rings and one Legendre value';
    }
    echo 'rm_sht_' . $name . ': ' . $reason . "\n";
}
echo 'replay ok: ' . $count . " rows\n";
