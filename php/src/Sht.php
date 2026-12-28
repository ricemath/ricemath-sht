<?php

declare(strict_types=1);

namespace RiceMath\Sht;

/** The calls used by the example, the replay and the error page. */
final class Sht
{
    /** @return array{kind: int, count: int, longitudes: int} */
    private static function gridOf(Grid $grid): array
    {
        return [
            'kind' => $grid->kind,
            'count' => $grid->count,
            'longitudes' => $grid->longitudes,
        ];
    }

    public static function gaussLegendreRings(int $count): Rings
    {
        $row = Native::gaussLegendreRings(['cosines' => $count, 'weights' => $count]);
        return new Rings($row['cosines'], $row['weights']);
    }

    public static function gaussLegendreRingsF32(int $count): Rings
    {
        $row = Native::gaussLegendreRingsF32(['cosines' => $count, 'weights' => $count]);
        return new Rings($row['cosines'], $row['weights']);
    }

    /** @param array<int, float> $values */
    public static function legendreColumn(int $m, float $cosine, int $count): array
    {
        $row = Native::legendreColumn(['m' => $m, 'cosine' => $cosine, 'out' => $count]);
        return $row['out'];
    }

    public static function legendreValue(int $m, int $degree, float $x): float
    {
        $row = Native::legendreValue(['m' => $m, 'degree' => $degree, 'x' => $x, 'out' => 1]);
        return (float) $row['out'][0];
    }

    public static function legendreValueF32(int $m, int $degree, float $x): float
    {
        $row = Native::legendreValueF32(['m' => $m, 'degree' => $degree, 'x' => $x, 'out' => 1]);
        return (float) $row['out'][0];
    }

    public static function ringWeights(Grid $grid): Rings
    {
        $row = Native::ringWeights([
            'rings' => self::gridOf($grid),
            'cosines' => $grid->count,
            'weights' => $grid->count,
        ]);
        return new Rings($row['cosines'], $row['weights']);
    }

    public static function coefficientIndex(int $top, int $l, int $m): int
    {
        $row = Native::coefficientIndex(['top' => $top, 'l' => $l, 'm' => $m, 'out' => 1]);
        return (int) $row['out'][0];
    }

    /** @param array<int, float> $coefficients */
    public static function synthesisAt(array $coefficients, int $top, float $longitude, float $cosine): float
    {
        $row = Native::synthesisAt([
            'coefficients' => $coefficients,
            'top' => $top,
            'longitude' => $longitude,
            'cosine' => $cosine,
            'out' => 1,
        ]);
        return (float) $row['out'][0];
    }

    /** @param array<int, float> $coefficients */
    public static function synthesis(array $coefficients, int $top, Grid $grid): array
    {
        $scratch = self::gridScratchLen($grid, $top);
        $row = Native::synthesis([
            'coefficients' => $coefficients,
            'top' => $top,
            'grid' => self::gridOf($grid),
            'map' => $grid->count * $grid->longitudes,
            'scratch' => $scratch,
        ]);
        return $row['map'];
    }

    /** @param array<int, float> $coefficients */
    public static function synthesisF32(array $coefficients, int $top, Grid $grid): array
    {
        $scratch = self::gridScratchLenF32($grid, $top);
        $row = Native::synthesisF32([
            'coefficients' => $coefficients,
            'top' => $top,
            'grid' => self::gridOf($grid),
            'map' => $grid->count * $grid->longitudes,
            'scratch' => $scratch,
        ]);
        return $row['map'];
    }

    /** @param array<int, float> $map */
    public static function analysis(array $map, Grid $grid, int $top): array
    {
        $count = (int) (($top + 1) * ($top + 2) / 2);
        $row = Native::analysis([
            'map' => $map,
            'grid' => self::gridOf($grid),
            'top' => $top,
            'coefficients' => $count,
            'scratch' => self::gridScratchLen($grid, $top),
        ]);
        return $row['coefficients'];
    }

    /** @param array<int, float> $coefficients @param array<int, float> $stdDev */
    public static function synthesisU(array $coefficients, array $stdDev, int $top, Grid $grid): Uncertain
    {
        $map = $grid->count * $grid->longitudes;
        $row = Native::synthesisU([
            'coefficients' => $coefficients,
            'std_dev' => $stdDev,
            'top' => $top,
            'grid' => self::gridOf($grid),
            'map' => $map,
            'uncertainty' => $map,
            'scratch' => self::gridScratchLen($grid, $top),
        ]);
        return new Uncertain($row['map'], $row['uncertainty']);
    }

    public static function gridScratchLen(Grid $grid, int $top): int
    {
        $row = Native::gridScratchLen([
            'grid' => self::gridOf($grid),
            'top' => $top,
            'out' => 1,
        ]);
        return (int) $row['out'][0];
    }

    public static function gridScratchLenF32(Grid $grid, int $top): int
    {
        $row = Native::gridScratchLenF32([
            'grid' => self::gridOf($grid),
            'top' => $top,
            'out' => 1,
        ]);
        return (int) $row['out'][0];
    }

    /** @return array<int, float> */
    public static function wignerD(int $l, float $beta): array
    {
        $n = 2 * $l + 1;
        $row = Native::wignerD(['l' => $l, 'beta' => $beta, 'out' => $n * $n]);
        return $row['out'];
    }

    /** @param array<int, float> $coefficients @return array<int, float> */
    public static function rotate(array $coefficients, int $top, float $alpha, float $beta, float $gamma): array
    {
        $scratch = (2 * $top + 1) * (2 * $top + 1) + 2 * ($top + 1);
        $row = Native::rotate([
            'coefficients' => $coefficients,
            'top' => $top,
            'alpha' => $alpha,
            'beta' => $beta,
            'gamma' => $gamma,
            'scratch' => $scratch,
        ]);
        return $row['coefficients'];
    }

    /** @param array<int, float> $coefficients @return array<int, float> */
    public static function powerSpectrum(array $coefficients, int $top): array
    {
        $row = Native::powerSpectrum([
            'coefficients' => $coefficients,
            'top' => $top,
            'out' => $top + 1,
        ]);
        return $row['out'];
    }

    /** @param array<int, float> $coefficients @param array<int, float> $stdDev */
    public static function powerSpectrumU(array $coefficients, array $stdDev, int $top): PowerSpectrum
    {
        $n = $top + 1;
        $row = Native::powerSpectrumU([
            'coefficients' => $coefficients,
            'std_dev' => $stdDev,
            'top' => $top,
            'out' => $n,
            'uncertainty' => $n,
            'noise_bias' => $n,
        ]);
        return new PowerSpectrum($row['out'], $row['uncertainty'], $row['noise_bias']);
    }

    public static function spinValue(int $spin, int $m, int $degree, float $theta): float
    {
        $row = Native::spinValue([
            'spin' => $spin,
            'm' => $m,
            'degree' => $degree,
            'theta' => $theta,
            'out' => 1,
        ]);
        return (float) $row['out'][0];
    }

    /** @return array<int, float> */
    public static function equalAreaRings(int $nSide): array
    {
        $n = 3 * (4 * $nSide - 1);
        $row = Native::equalAreaRings(['n_side' => $nSide, 'out' => $n]);
        return $row['out'];
    }

    /** @param array<int, float> $variance */
    public static function polar(float $re, float $im, array $variance): PolarResult
    {
        if (count($variance) !== 3) {
            throw new ShtException(ErrorKind::Length, 'variance', 'must have three values');
        }
        $row = Native::polar([
            'value' => ['re' => $re, 'im' => $im],
            'variance' => [
                're' => $variance[0],
                'im' => $variance[1],
                'covariance' => $variance[2],
            ],
            'out' => 1,
        ]);
        $got = $row['out'];
        return new PolarResult((float) $got[0], (float) $got[1], (float) $got[2], (float) $got[3]);
    }
}
