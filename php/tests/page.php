<?php

declare(strict_types=1);

error_reporting(E_ALL);

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

$root = dirname(__DIR__, 2);
$page = file_get_contents($root . '/php/README.md');
if ($page === false) {
    fail('cannot read php/README.md');
}
if (str_contains($page, '<!-- package: in preparation -->')) {
    fail('the page still says the package is in preparation');
}
$lines = explode("\n", $page);
if (($lines[0] ?? '') !== '# ricemath-sht for PHP') {
    fail('the title changed');
}
if (!str_starts_with($lines[2] ?? '', '**Languages:**')) {
    fail('the Languages line changed');
}
$last = '';
for ($i = count($lines) - 1; $i >= 0; $i--) {
    if ($lines[$i] !== '') {
        $last = $lines[$i];
        break;
    }
}
if ($last !== '<!-- user-page -->') {
    fail('the last line changed');
}
foreach (['justanyone.com', 'LICENSE-MIT', 'LICENSE-APACHE', '## Release notes', '## Example'] as $part) {
    if (!str_contains($page, $part)) {
        fail('missing ' . $part);
    }
}
if (!str_contains($page, '<!-- functions:begin -->') || !str_contains($page, '<!-- functions:end -->')) {
    fail('the function table markers are missing');
}
$example = explode('## Example', $page, 2)[1] ?? '';
$example = explode("\n## ", $example, 2)[0];
if (!str_contains($example, '```php') || !str_contains($example, '```text')) {
    fail('the example has no code or no output');
}

$docs = file_get_contents($root . '/docs/pages/functions.md');
$header = file_get_contents($root . '/capi/include/ricemath_sht.h');
if ($docs === false || $header === false) {
    fail('cannot read the function list');
}
$docs = explode("\n## Fortran", $docs, 2)[0];
preg_match_all('/^### (.+)$/m', $docs, $heads);
$wanted = [];
foreach ($heads[1] as $title) {
    foreach (explode(',', $title) as $name) {
        $name = trim($name);
        if ($name === 'scratch_len') {
            $name = 'grid_scratch_len';
        }
        $wanted[$name] = true;
    }
}
preg_match_all('/\brm_sht_([A-Za-z0-9_]+)(?=\s*\()/', $header, $cnames);
$excused = [];
foreach (file($root . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || str_starts_with($line, '#')) {
        continue;
    }
    $parts = explode("\t", $line, 2);
    if (count($parts) !== 2 || $parts[0] === '' || $parts[1] === '') {
        fail('bad line in not-in-this-package.tsv: ' . $line);
    }
    $excused[$parts[0]] = $parts[1];
}
foreach (array_unique($cnames[1]) as $name) {
    if (isset($excused['rm_sht_' . $name])) {
        continue;
    }
    if (str_ends_with($name, '_f32')) {
        $name = substr($name, 0, -4);
    }
    $wanted[$name] = true;
}
foreach (array_keys($wanted) as $name) {
    if (!preg_match('/^\| `' . preg_quote($name, '/') . '\(/m', $page)) {
        fail('the page has no table line for ' . $name);
    }
}
echo "page ok\n";
