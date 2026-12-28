<?php

declare(strict_types=1);

namespace RiceMath\Sht;

/** A ring grid. Kind 0 is Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy. */
final readonly class Grid
{
    public const GAUSS_LEGENDRE = 0;
    public const CLENSHAW_CURTIS = 1;
    public const FEJER = 2;
    public const DRISCOLL_HEALY = 3;

    public function __construct(
        public int $kind,
        public int $count,
        public int $longitudes,
    ) {
    }
}

/** One complex value. */
final readonly class Complex
{
    public function __construct(
        public float $re,
        public float $im,
    ) {
    }
}

/** The variance of a complex value: real, imaginary and their covariance. */
final readonly class ComplexVariance
{
    public function __construct(
        public float $re,
        public float $im,
        public float $covariance,
    ) {
    }
}

/** Ring cosines and quadrature weights. */
final readonly class Rings
{
    /** @param array<int, float> $cosines @param array<int, float> $weights */
    public function __construct(
        public array $cosines,
        public array $weights,
    ) {
    }
}

/** Values and the standard deviation or variance that belongs to them. */
final readonly class Uncertain
{
    /** @param array<int, float> $value @param array<int, float> $uncertainty */
    public function __construct(
        public array $value,
        public array $uncertainty,
    ) {
    }
}

/** Power at each degree, its standard deviation and its noise bias. */
final readonly class PowerSpectrum
{
    /**
     * @param array<int, float> $power
     * @param array<int, float> $uncertainty
     * @param array<int, float> $noiseBias
     */
    public function __construct(
        public array $power,
        public array $uncertainty,
        public array $noiseBias,
    ) {
    }
}

/**
 * Amplitude and phase, each with a standard deviation.
 * The standard deviation of the amplitude uses the unit of the value.
 * The standard deviation of the phase is in radians.
 */
final readonly class PolarResult
{
    public function __construct(
        public float $amplitude,
        public float $amplitudeStdDev,
        public float $phase,
        public float $phaseStdDev,
    ) {
    }
}
