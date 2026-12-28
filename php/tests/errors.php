<?php

declare(strict_types=1);

error_reporting(E_ALL);

require dirname(__DIR__) . '/src/autoload.php';

use RiceMath\Sht\ErrorKind;
use RiceMath\Sht\Grid;
use RiceMath\Sht\Sht;
use RiceMath\Sht\ShtException;

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

function rejected(callable $call): ShtException
{
    try {
        $call();
    } catch (ShtException $error) {
        return $error;
    }
    fail('expected an ShtException');
}

$grid = new Grid(Grid::GAUSS_LEGENDRE, 2, 5);
$error = rejected(static fn () => Sht::synthesis([0.0, 0.0], 1, $grid));
if ($error->kind !== ErrorKind::Length || $error->argument !== 'coefficients' || $error->reason === '') {
    fail('synthesis ' . $error->kind->name . ' ' . $error->argument . ' ' . $error->reason);
}
echo 'synthesis ' . $error->kind->name . ' ' . $error->argument . ' ' . $error->reason . "\n";
$error = rejected(static fn () => Sht::synthesisF32([0.0, 0.0], 1, $grid));
if ($error->kind !== ErrorKind::Length) {
    fail('f32 kind ' . $error->kind->name);
}
$error = rejected(static fn () => Sht::polar(0.01, 0.0, [0.01, 0.01, 0.0]));
if ($error->kind !== ErrorKind::Invalid) {
    fail('polar kind ' . $error->kind->name);
}
$error = rejected(static fn () => Sht::powerSpectrumU([1.0, 0.0], [-1.0], 0));
if ($error->argument !== 'std_dev' || $error->reason === '') {
    fail('std_dev argument ' . $error->argument);
}
$error = rejected(static fn () => Sht::polar(1.0, 1.0, [0.01, 0.01]));
if ($error->kind !== ErrorKind::Length || $error->argument !== 'variance') {
    fail('variance length');
}
if (Sht::legendreValue(0, 0, 0.5) <= 0.0) {
    fail('call after error');
}
echo 'sample ' . $error->kind->name . ' ' . $error->argument . ' ' . $error->reason . "\n";
echo 'errors ok' . "\n";
