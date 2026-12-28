<?php

declare(strict_types=1);

namespace RiceMath\Sht;

/** An error from the C library. It holds the kind, the argument name and the reason. */
final class ShtException extends \Exception
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ': ' . $argument . ': ' . $reason);
    }
}
