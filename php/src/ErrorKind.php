<?php

declare(strict_types=1);

namespace RiceMath\Sht;

/** The kind of an error that the C library reports. */
enum ErrorKind: int
{
    case Invalid = 1;
    case Length = 2;
    case Overflow = 3;
    case NullBuffer = 4;
    case Internal = 5;

    /** Return the kind of a C status code. An unknown code is internal. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status) ?? self::Internal;
    }
}
