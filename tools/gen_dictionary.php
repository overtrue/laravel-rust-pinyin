#!/usr/bin/env php
<?php
/**
 * Generates compact dictionary bytes for overtrue-pinyin from overtrue/pinyin PHP data.
 *
 * Usage: PINYIN_PHP_DATA=/path/to/pinyin/data php tools/gen_dictionary.php > crates/overtrue-pinyin/data/dictionary.postcard
 */

declare(strict_types=1);

$dataDir = getenv('PINYIN_PHP_DATA') ?: dirname(__DIR__) . '/vendor-pinyin-data/data';
if (!is_dir($dataDir)) {
    fwrite(STDERR, "Data directory not found: {$dataDir}\nSet PINYIN_PHP_DATA to overtrue/pinyin data/.\n");
    exit(1);
}

$segments = [];
foreach (glob($dataDir . '/words-*.php') as $path) {
    sort($segments);
}
$paths = glob($dataDir . '/words-*.php') ?: [];
sort($paths, SORT_NATURAL);

foreach ($paths as $path) {
    /** @var array<string, string> $map */
    $map = require $path;
    $pairs = [];
    foreach ($map as $key => $value) {
        $pairs[] = [$key, (string) $value];
    }
  $segments[] = $pairs;
}

/** @var array<string, array<int, string>> $chars */
$chars = require $dataDir . '/chars.php';
$charsOut = [];
foreach ($chars as $key => $values) {
    if (!is_array($values)) {
        continue;
    }
    $charsOut[$key] = array_values(array_map('strval', $values));
}

/** @var array<string, string> $surnames */
$surnames = require $dataDir . '/surnames.php';
$surnamePairs = [];
foreach ($surnames as $key => $value) {
    $surnamePairs[] = [$key, (string) $value];
}

usort($surnamePairs, static fn(array $a, array $b): int => mb_strlen($b[0]) <=> mb_strlen($a[0]));

$payload = [
    'word_segments' => $segments,
    'chars' => $charsOut,
    'surnames' => $surnamePairs,
];

$encoded = json_encode($payload, JSON_UNESCAPED_UNICODE);
if ($encoded === false) {
    fwrite(STDERR, "json_encode failed\n");
    exit(1);
}

// Postcard wire format matches serde encoding of:
// struct Dict { word_segments: Vec<Vec<(String,String)>>, chars: HashMap<String, Vec<String>>, surnames: Vec<(String,String)> }
// We embed JSON and let build.rs convert, OR use pure JSON with include_str.
// For simplicity the Rust side loads JSON (compact enough when gzipped isn't needed if we use postcard from build script).

fwrite(STDOUT, $encoded);