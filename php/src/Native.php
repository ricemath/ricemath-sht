<?php // DO NOT EDIT. tools/gen_php.py writes this file.
// DO NOT EDIT. Run python3 tools/gen_php.py to write it again.
// DO NOT EDIT. Each method calls one C function.
declare(strict_types=1);

namespace RiceMath\Sht;

/** Static calls of the C library. A number is a field. A list is a buffer. */
final class Native
{
    private function __construct()
    {
    }
    /**
     * Call rm_sht_gauss_legendre_rings.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaussLegendreRings(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gauss_legendre_rings_args');
        $back = [];
        $madeCosines = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['cosines']
        );
        $bufCosines = $madeCosines[0];
        $nCosines = $madeCosines[1];
        $ptrCosines = $ffi->type('double*');
        if ($bufCosines instanceof \FFI\CData) {
            $args->cosines->ptr = $ffi->cast($ptrCosines, $bufCosines);
        } else {
            $args->cosines->ptr = $ffi->cast($ptrCosines, null);
        }
        $args->cosines->len = $nCosines;
        $madeWeights = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['weights']
        );
        $bufWeights = $madeWeights[0];
        $nWeights = $madeWeights[1];
        $ptrWeights = $ffi->type('double*');
        if ($bufWeights instanceof \FFI\CData) {
            $args->weights->ptr = $ffi->cast($ptrWeights, $bufWeights);
        } else {
            $args->weights->ptr = $ffi->cast($ptrWeights, null);
        }
        $args->weights->len = $nWeights;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gauss_legendre_rings($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['cosines'] = Library::readBack($bufCosines, $nCosines, '');
        $back['weights'] = Library::readBack($bufWeights, $nWeights, '');
        return $back;
    }

    /**
     * Call rm_sht_legendre_column.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function legendreColumn(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_legendre_column_args');
        $back = [];
        $args->m = $in['m'];
        $args->cosine = $in['cosine'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_legendre_column($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_legendre_value.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function legendreValue(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_legendre_value_args');
        $back = [];
        $args->m = $in['m'];
        $args->degree = $in['degree'];
        $args->x = $in['x'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_legendre_value($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_ring_weights.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function ringWeights(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_ring_weights_args');
        $back = [];
        $args->rings->kind = $in['rings']['kind'];
        $args->rings->count = $in['rings']['count'];
        $args->rings->longitudes = $in['rings']['longitudes'];
        $madeCosines = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['cosines']
        );
        $bufCosines = $madeCosines[0];
        $nCosines = $madeCosines[1];
        $ptrCosines = $ffi->type('double*');
        if ($bufCosines instanceof \FFI\CData) {
            $args->cosines->ptr = $ffi->cast($ptrCosines, $bufCosines);
        } else {
            $args->cosines->ptr = $ffi->cast($ptrCosines, null);
        }
        $args->cosines->len = $nCosines;
        $madeWeights = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['weights']
        );
        $bufWeights = $madeWeights[0];
        $nWeights = $madeWeights[1];
        $ptrWeights = $ffi->type('double*');
        if ($bufWeights instanceof \FFI\CData) {
            $args->weights->ptr = $ffi->cast($ptrWeights, $bufWeights);
        } else {
            $args->weights->ptr = $ffi->cast($ptrWeights, null);
        }
        $args->weights->len = $nWeights;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_ring_weights($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['cosines'] = Library::readBack($bufCosines, $nCosines, '');
        $back['weights'] = Library::readBack($bufWeights, $nWeights, '');
        return $back;
    }

    /**
     * Call rm_sht_coefficient_index.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function coefficientIndex(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_coefficient_index_args');
        $back = [];
        $args->top = $in['top'];
        $args->l = $in['l'];
        $args->m = $in['m'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_coefficient_index($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_synthesis_at.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function synthesisAt(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_synthesis_at_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->longitude = $in['longitude'];
        $args->cosine = $in['cosine'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_synthesis_at($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_synthesis.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function synthesis(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_synthesis_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $madeMap = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('double*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_synthesis($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, '');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_analysis.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function analysis(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_analysis_args');
        $back = [];
        $madeMap = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('double*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_analysis($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_synthesis_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function synthesisU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_synthesis_u_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $madeMap = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('double*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeUncertainty = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('double*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_synthesis_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, '');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, '');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_analysis_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function analysisU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_analysis_u_args');
        $back = [];
        $madeMap = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('double*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeVariance = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['variance']
        );
        $bufVariance = $madeVariance[0];
        $nVariance = $madeVariance[1];
        $ptrVariance = $ffi->type('rm_sht_complexvariance*');
        if ($bufVariance instanceof \FFI\CData) {
            $args->variance->ptr = $ffi->cast($ptrVariance, $bufVariance);
        } else {
            $args->variance->ptr = $ffi->cast($ptrVariance, null);
        }
        $args->variance->len = $nVariance;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_analysis_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['variance'] = Library::readBack($bufVariance, $nVariance, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_wigner_d.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wignerD(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_d_args');
        $back = [];
        $args->l = $in['l'];
        $args->beta = $in['beta'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_d($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_rotate.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function rotate(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_rotate_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->alpha = $in['alpha'];
        $args->beta = $in['beta'];
        $args->gamma = $in['gamma'];
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_rotate($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_rotate_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function rotateU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_rotate_u_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->alpha = $in['alpha'];
        $args->beta = $in['beta'];
        $args->gamma = $in['gamma'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_rotate_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_power_spectrum.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function powerSpectrum(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_power_spectrum_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_power_spectrum($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_power_spectrum_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function powerSpectrumU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_power_spectrum_u_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeUncertainty = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('double*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $madeNoiseBias = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['noise_bias']
        );
        $bufNoiseBias = $madeNoiseBias[0];
        $nNoiseBias = $madeNoiseBias[1];
        $ptrNoiseBias = $ffi->type('double*');
        if ($bufNoiseBias instanceof \FFI\CData) {
            $args->noise_bias->ptr = $ffi->cast($ptrNoiseBias, $bufNoiseBias);
        } else {
            $args->noise_bias->ptr = $ffi->cast($ptrNoiseBias, null);
        }
        $args->noise_bias->len = $nNoiseBias;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_power_spectrum_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, '');
        $back['noise_bias'] = Library::readBack($bufNoiseBias, $nNoiseBias, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_column.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinColumn(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_column_args');
        $back = [];
        $args->spin = $in['spin'];
        $args->m = $in['m'];
        $args->theta = $in['theta'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_column($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_value.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinValue(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_value_args');
        $back = [];
        $args->spin = $in['spin'];
        $args->m = $in['m'];
        $args->degree = $in['degree'];
        $args->theta = $in['theta'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_value($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_equal_area_rings.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function equalAreaRings(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_equal_area_rings_args');
        $back = [];
        $args->n_side = $in['n_side'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_equal_area_rings($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_scratch_len.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinScratchLen(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_scratch_len_args');
        $back = [];
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_scratch_len($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_equal_area_pixels.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function equalAreaPixels(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_equal_area_pixels_args');
        $back = [];
        $args->n_side = $in['n_side'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_equal_area_pixels($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_coefficient_index.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinCoefficientIndex(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_coefficient_index_args');
        $back = [];
        $args->top = $in['top'];
        $args->l = $in['l'];
        $args->m = $in['m'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_coefficient_index($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_synthesis.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinSynthesis(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_synthesis_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->n_side = $in['n_side'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_synthesis($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_analysis.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinAnalysis(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_analysis_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_analysis($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_analysis_refined.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinAnalysisRefined(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_analysis_refined_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->iterations = $in['iterations'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeResidual = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['residual']
        );
        $bufResidual = $madeResidual[0];
        $nResidual = $madeResidual[1];
        $ptrResidual = $ffi->type('rm_sht_complex*');
        if ($bufResidual instanceof \FFI\CData) {
            $args->residual->ptr = $ffi->cast($ptrResidual, $bufResidual);
        } else {
            $args->residual->ptr = $ffi->cast($ptrResidual, null);
        }
        $args->residual->len = $nResidual;
        $madeDelta = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['delta']
        );
        $bufDelta = $madeDelta[0];
        $nDelta = $madeDelta[1];
        $ptrDelta = $ffi->type('rm_sht_complex*');
        if ($bufDelta instanceof \FFI\CData) {
            $args->delta->ptr = $ffi->cast($ptrDelta, $bufDelta);
        } else {
            $args->delta->ptr = $ffi->cast($ptrDelta, null);
        }
        $args->delta->len = $nDelta;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_analysis_refined($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['residual'] = Library::readBack($bufResidual, $nResidual, 're,im');
        $back['delta'] = Library::readBack($bufDelta, $nDelta, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_synthesis_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinSynthesisU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_synthesis_u_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->n_side = $in['n_side'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeVariance = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['variance']
        );
        $bufVariance = $madeVariance[0];
        $nVariance = $madeVariance[1];
        $ptrVariance = $ffi->type('rm_sht_complexvariance*');
        if ($bufVariance instanceof \FFI\CData) {
            $args->variance->ptr = $ffi->cast($ptrVariance, $bufVariance);
        } else {
            $args->variance->ptr = $ffi->cast($ptrVariance, null);
        }
        $args->variance->len = $nVariance;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_synthesis_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, 're,im');
        $back['variance'] = Library::readBack($bufVariance, $nVariance, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_analysis_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinAnalysisU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_analysis_u_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeVariance = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['variance']
        );
        $bufVariance = $madeVariance[0];
        $nVariance = $madeVariance[1];
        $ptrVariance = $ffi->type('rm_sht_complexvariance*');
        if ($bufVariance instanceof \FFI\CData) {
            $args->variance->ptr = $ffi->cast($ptrVariance, $bufVariance);
        } else {
            $args->variance->ptr = $ffi->cast($ptrVariance, null);
        }
        $args->variance->len = $nVariance;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_analysis_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['variance'] = Library::readBack($bufVariance, $nVariance, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_polar.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function polar(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_polar_args');
        $back = [];
        $args->value->re = $in['value']['re'];
        $args->value->im = $in['value']['im'];
        $args->variance->re = $in['variance']['re'];
        $args->variance->im = $in['variance']['im'];
        $args->variance->covariance = $in['variance']['covariance'];
        $madeOut = Library::alloc(
            $ffi,
            'rm_sht_polar_result',
            4,
            'amplitude,amplitude_std_dev,phase,phase_std_dev',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('rm_sht_polar_result*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_polar($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, 'amplitude,amplitude_std_dev,phase,phase_std_dev');
        return $back;
    }

    /**
     * Call rm_sht_grid_scratch_len.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gridScratchLen(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_grid_scratch_len_args');
        $back = [];
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_grid_scratch_len($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_vector_work_len.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function vectorWorkLen(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vector_work_len_args');
        $back = [];
        $args->top = $in['top'];
        $args->n_side = $in['n_side'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vector_work_len($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_vector_synthesis.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function vectorSynthesis(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vector_synthesis_args');
        $back = [];
        $madeGradient = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['gradient']
        );
        $bufGradient = $madeGradient[0];
        $nGradient = $madeGradient[1];
        $ptrGradient = $ffi->type('rm_sht_complex*');
        if ($bufGradient instanceof \FFI\CData) {
            $args->gradient->ptr = $ffi->cast($ptrGradient, $bufGradient);
        } else {
            $args->gradient->ptr = $ffi->cast($ptrGradient, null);
        }
        $args->gradient->len = $nGradient;
        $madeCurl = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['curl']
        );
        $bufCurl = $madeCurl[0];
        $nCurl = $madeCurl[1];
        $ptrCurl = $ffi->type('rm_sht_complex*');
        if ($bufCurl instanceof \FFI\CData) {
            $args->curl->ptr = $ffi->cast($ptrCurl, $bufCurl);
        } else {
            $args->curl->ptr = $ffi->cast($ptrCurl, null);
        }
        $args->curl->len = $nCurl;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->n_side = $in['n_side'];
        $madeNorth = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('double*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('double*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vector_synthesis($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['north'] = Library::readBack($bufNorth, $nNorth, '');
        $back['east'] = Library::readBack($bufEast, $nEast, '');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_gradient_field.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gradientField(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gradient_field_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->n_side = $in['n_side'];
        $madeNorth = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('double*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('double*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gradient_field($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['north'] = Library::readBack($bufNorth, $nNorth, '');
        $back['east'] = Library::readBack($bufEast, $nEast, '');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_vector_analysis.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function vectorAnalysis(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vector_analysis_args');
        $back = [];
        $madeNorth = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('double*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('double*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->iterations = $in['iterations'];
        $madeGradient = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['gradient']
        );
        $bufGradient = $madeGradient[0];
        $nGradient = $madeGradient[1];
        $ptrGradient = $ffi->type('rm_sht_complex*');
        if ($bufGradient instanceof \FFI\CData) {
            $args->gradient->ptr = $ffi->cast($ptrGradient, $bufGradient);
        } else {
            $args->gradient->ptr = $ffi->cast($ptrGradient, null);
        }
        $args->gradient->len = $nGradient;
        $madeCurl = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['curl']
        );
        $bufCurl = $madeCurl[0];
        $nCurl = $madeCurl[1];
        $ptrCurl = $ffi->type('rm_sht_complex*');
        if ($bufCurl instanceof \FFI\CData) {
            $args->curl->ptr = $ffi->cast($ptrCurl, $bufCurl);
        } else {
            $args->curl->ptr = $ffi->cast($ptrCurl, null);
        }
        $args->curl->len = $nCurl;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vector_analysis($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['gradient'] = Library::readBack($bufGradient, $nGradient, 're,im');
        $back['curl'] = Library::readBack($bufCurl, $nCurl, 're,im');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_divergence.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function divergence(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_divergence_args');
        $back = [];
        $madeNorth = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('double*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('double*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->iterations = $in['iterations'];
        $madeOut = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('rm_sht_complex*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_divergence($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, 're,im');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_vertical_curl.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function verticalCurl(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vertical_curl_args');
        $back = [];
        $madeNorth = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('double*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('double*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->iterations = $in['iterations'];
        $madeOut = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('rm_sht_complex*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('double*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vertical_curl($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, 're,im');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_laplacian.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function laplacian(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_laplacian_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_laplacian($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        return $back;
    }

    /**
     * Call rm_sht_inverse_laplacian.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function inverseLaplacian(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_inverse_laplacian_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_inverse_laplacian($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        return $back;
    }

    /**
     * Call rm_sht_gaussian_smooth.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaussianSmooth(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gaussian_smooth_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->sigma = $in['sigma'];
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gaussian_smooth($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        return $back;
    }

    /**
     * Call rm_sht_laplacian_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function laplacianU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_laplacian_u_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_laplacian_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        return $back;
    }

    /**
     * Call rm_sht_inverse_laplacian_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function inverseLaplacianU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_inverse_laplacian_u_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_inverse_laplacian_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        return $back;
    }

    /**
     * Call rm_sht_gaussian_smooth_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaussianSmoothU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gaussian_smooth_u_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->sigma = $in['sigma'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gaussian_smooth_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        return $back;
    }

    /**
     * Call rm_sht_wigner_3j.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wigner3j(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_3j_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->j2 = $in['j2'];
        $args->j3 = $in['j3'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $args->m3 = $in['m3'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_3j($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_wigner_3j_range.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wigner3jRange(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_3j_range_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->j2 = $in['j2'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_3j_range($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_wigner_3j_all.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wigner3jAll(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_3j_all_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->j2 = $in['j2'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeFirst = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['first']
        );
        $bufFirst = $madeFirst[0];
        $nFirst = $madeFirst[1];
        $ptrFirst = $ffi->type('size_t*');
        if ($bufFirst instanceof \FFI\CData) {
            $args->first->ptr = $ffi->cast($ptrFirst, $bufFirst);
        } else {
            $args->first->ptr = $ffi->cast($ptrFirst, null);
        }
        $args->first->len = $nFirst;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_3j_all($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        $back['first'] = Library::readBack($bufFirst, $nFirst, '');
        return $back;
    }

    /**
     * Call rm_sht_clebsch_gordan.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function clebschGordan(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_clebsch_gordan_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->m1 = $in['m1'];
        $args->j2 = $in['j2'];
        $args->m2 = $in['m2'];
        $args->j = $in['j'];
        $args->m = $in['m'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_clebsch_gordan($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_gaunt.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaunt(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gaunt_args');
        $back = [];
        $args->l1 = $in['l1'];
        $args->l2 = $in['l2'];
        $args->l3 = $in['l3'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $args->m3 = $in['m3'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gaunt($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_mask_coupling.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function maskCoupling(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_mask_coupling_args');
        $back = [];
        $madeW = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['w']
        );
        $bufW = $madeW[0];
        $nW = $madeW[1];
        $ptrW = $ffi->type('double*');
        if ($bufW instanceof \FFI\CData) {
            $args->w->ptr = $ffi->cast($ptrW, $bufW);
        } else {
            $args->w->ptr = $ffi->cast($ptrW, null);
        }
        $args->w->len = $nW;
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_mask_coupling($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_bin_matrix.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function binMatrix(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_bin_matrix_args');
        $back = [];
        $madeM = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['m']
        );
        $bufM = $madeM[0];
        $nM = $madeM[1];
        $ptrM = $ffi->type('double*');
        if ($bufM instanceof \FFI\CData) {
            $args->m->ptr = $ffi->cast($ptrM, $bufM);
        } else {
            $args->m->ptr = $ffi->cast($ptrM, null);
        }
        $args->m->len = $nM;
        $args->top = $in['top'];
        $madeEdges = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['edges']
        );
        $bufEdges = $madeEdges[0];
        $nEdges = $madeEdges[1];
        $ptrEdges = $ffi->type('size_t*');
        if ($bufEdges instanceof \FFI\CData) {
            $args->edges->ptr = $ffi->cast($ptrEdges, $bufEdges);
        } else {
            $args->edges->ptr = $ffi->cast($ptrEdges, null);
        }
        $args->edges->len = $nEdges;
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_bin_matrix($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_bin_spectrum.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function binSpectrum(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_bin_spectrum_args');
        $back = [];
        $madeC = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['c']
        );
        $bufC = $madeC[0];
        $nC = $madeC[1];
        $ptrC = $ffi->type('double*');
        if ($bufC instanceof \FFI\CData) {
            $args->c->ptr = $ffi->cast($ptrC, $bufC);
        } else {
            $args->c->ptr = $ffi->cast($ptrC, null);
        }
        $args->c->len = $nC;
        $madeEdges = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['edges']
        );
        $bufEdges = $madeEdges[0];
        $nEdges = $madeEdges[1];
        $ptrEdges = $ffi->type('size_t*');
        if ($bufEdges instanceof \FFI\CData) {
            $args->edges->ptr = $ffi->cast($ptrEdges, $bufEdges);
        } else {
            $args->edges->ptr = $ffi->cast($ptrEdges, null);
        }
        $args->edges->len = $nEdges;
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_bin_spectrum($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_decouple_work_len.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function decoupleWorkLen(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_decouple_work_len_args');
        $back = [];
        $args->n = $in['n'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_decouple_work_len($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_decouple.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function decouple(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_decouple_args');
        $back = [];
        $madeK = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['k']
        );
        $bufK = $madeK[0];
        $nK = $madeK[1];
        $ptrK = $ffi->type('double*');
        if ($bufK instanceof \FFI\CData) {
            $args->k->ptr = $ffi->cast($ptrK, $bufK);
        } else {
            $args->k->ptr = $ffi->cast($ptrK, null);
        }
        $args->k->len = $nK;
        $args->n = $in['n'];
        $madeC = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['c']
        );
        $bufC = $madeC[0];
        $nC = $madeC[1];
        $ptrC = $ffi->type('double*');
        if ($bufC instanceof \FFI\CData) {
            $args->c->ptr = $ffi->cast($ptrC, $bufC);
        } else {
            $args->c->ptr = $ffi->cast($ptrC, null);
        }
        $args->c->len = $nC;
        $madeWork = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('double*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_decouple($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['work'] = Library::readBack($bufWork, $nWork, '');
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_decouple_u.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function decoupleU(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_decouple_u_args');
        $back = [];
        $madeK = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['k']
        );
        $bufK = $madeK[0];
        $nK = $madeK[1];
        $ptrK = $ffi->type('double*');
        if ($bufK instanceof \FFI\CData) {
            $args->k->ptr = $ffi->cast($ptrK, $bufK);
        } else {
            $args->k->ptr = $ffi->cast($ptrK, null);
        }
        $args->k->len = $nK;
        $args->n = $in['n'];
        $madeC = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['c']
        );
        $bufC = $madeC[0];
        $nC = $madeC[1];
        $ptrC = $ffi->type('double*');
        if ($bufC instanceof \FFI\CData) {
            $args->c->ptr = $ffi->cast($ptrC, $bufC);
        } else {
            $args->c->ptr = $ffi->cast($ptrC, null);
        }
        $args->c->len = $nC;
        $madeStdDev = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('double*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $madeWork = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('double*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeUncertainty = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('double*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_decouple_u($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['work'] = Library::readBack($bufWork, $nWork, '');
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, '');
        return $back;
    }

    /**
     * Call rm_sht_apodised_cap.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function apodisedCap(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_apodised_cap_args');
        $back = [];
        $args->theta = $in['theta'];
        $args->radius = $in['radius'];
        $args->width = $in['width'];
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_apodised_cap($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_apodised_cap_work_len.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function apodisedCapWorkLen(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_apodised_cap_work_len_args');
        $back = [];
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_apodised_cap_work_len($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_apodised_cap_spectrum.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function apodisedCapSpectrum(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_apodised_cap_spectrum_args');
        $back = [];
        $args->radius = $in['radius'];
        $args->width = $in['width'];
        $args->top = $in['top'];
        $madeWork = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('double*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeOut = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('double*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_apodised_cap_spectrum($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['work'] = Library::readBack($bufWork, $nWork, '');
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_gauss_legendre_rings_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaussLegendreRingsF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gauss_legendre_rings_f32_args');
        $back = [];
        $madeCosines = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['cosines']
        );
        $bufCosines = $madeCosines[0];
        $nCosines = $madeCosines[1];
        $ptrCosines = $ffi->type('float*');
        if ($bufCosines instanceof \FFI\CData) {
            $args->cosines->ptr = $ffi->cast($ptrCosines, $bufCosines);
        } else {
            $args->cosines->ptr = $ffi->cast($ptrCosines, null);
        }
        $args->cosines->len = $nCosines;
        $madeWeights = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['weights']
        );
        $bufWeights = $madeWeights[0];
        $nWeights = $madeWeights[1];
        $ptrWeights = $ffi->type('float*');
        if ($bufWeights instanceof \FFI\CData) {
            $args->weights->ptr = $ffi->cast($ptrWeights, $bufWeights);
        } else {
            $args->weights->ptr = $ffi->cast($ptrWeights, null);
        }
        $args->weights->len = $nWeights;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gauss_legendre_rings_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['cosines'] = Library::readBack($bufCosines, $nCosines, '');
        $back['weights'] = Library::readBack($bufWeights, $nWeights, '');
        return $back;
    }

    /**
     * Call rm_sht_legendre_column_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function legendreColumnF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_legendre_column_f32_args');
        $back = [];
        $args->m = $in['m'];
        $args->cosine = $in['cosine'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_legendre_column_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_legendre_value_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function legendreValueF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_legendre_value_f32_args');
        $back = [];
        $args->m = $in['m'];
        $args->degree = $in['degree'];
        $args->x = $in['x'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_legendre_value_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_ring_weights_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function ringWeightsF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_ring_weights_f32_args');
        $back = [];
        $args->rings->kind = $in['rings']['kind'];
        $args->rings->count = $in['rings']['count'];
        $args->rings->longitudes = $in['rings']['longitudes'];
        $madeCosines = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['cosines']
        );
        $bufCosines = $madeCosines[0];
        $nCosines = $madeCosines[1];
        $ptrCosines = $ffi->type('float*');
        if ($bufCosines instanceof \FFI\CData) {
            $args->cosines->ptr = $ffi->cast($ptrCosines, $bufCosines);
        } else {
            $args->cosines->ptr = $ffi->cast($ptrCosines, null);
        }
        $args->cosines->len = $nCosines;
        $madeWeights = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['weights']
        );
        $bufWeights = $madeWeights[0];
        $nWeights = $madeWeights[1];
        $ptrWeights = $ffi->type('float*');
        if ($bufWeights instanceof \FFI\CData) {
            $args->weights->ptr = $ffi->cast($ptrWeights, $bufWeights);
        } else {
            $args->weights->ptr = $ffi->cast($ptrWeights, null);
        }
        $args->weights->len = $nWeights;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_ring_weights_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['cosines'] = Library::readBack($bufCosines, $nCosines, '');
        $back['weights'] = Library::readBack($bufWeights, $nWeights, '');
        return $back;
    }

    /**
     * Call rm_sht_coefficient_index_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function coefficientIndexF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_coefficient_index_f32_args');
        $back = [];
        $args->top = $in['top'];
        $args->l = $in['l'];
        $args->m = $in['m'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_coefficient_index_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_synthesis_at_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function synthesisAtF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_synthesis_at_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->longitude = $in['longitude'];
        $args->cosine = $in['cosine'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_synthesis_at_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_synthesis_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function synthesisF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_synthesis_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $madeMap = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('float*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_synthesis_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, '');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_analysis_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function analysisF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_analysis_f32_args');
        $back = [];
        $madeMap = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('float*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_analysis_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_synthesis_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function synthesisUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_synthesis_u_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $madeMap = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('float*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeUncertainty = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('float*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_synthesis_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, '');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, '');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_analysis_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function analysisUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_analysis_u_f32_args');
        $back = [];
        $madeMap = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('float*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeVariance = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['variance']
        );
        $bufVariance = $madeVariance[0];
        $nVariance = $madeVariance[1];
        $ptrVariance = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufVariance instanceof \FFI\CData) {
            $args->variance->ptr = $ffi->cast($ptrVariance, $bufVariance);
        } else {
            $args->variance->ptr = $ffi->cast($ptrVariance, null);
        }
        $args->variance->len = $nVariance;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_analysis_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['variance'] = Library::readBack($bufVariance, $nVariance, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_wigner_d_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wignerDF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_d_f32_args');
        $back = [];
        $args->l = $in['l'];
        $args->beta = $in['beta'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_d_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_rotate_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function rotateF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_rotate_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->alpha = $in['alpha'];
        $args->beta = $in['beta'];
        $args->gamma = $in['gamma'];
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_rotate_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_rotate_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function rotateUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_rotate_u_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->alpha = $in['alpha'];
        $args->beta = $in['beta'];
        $args->gamma = $in['gamma'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_rotate_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_power_spectrum_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function powerSpectrumF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_power_spectrum_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_power_spectrum_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_power_spectrum_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function powerSpectrumUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_power_spectrum_u_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeUncertainty = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('float*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $madeNoiseBias = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['noise_bias']
        );
        $bufNoiseBias = $madeNoiseBias[0];
        $nNoiseBias = $madeNoiseBias[1];
        $ptrNoiseBias = $ffi->type('float*');
        if ($bufNoiseBias instanceof \FFI\CData) {
            $args->noise_bias->ptr = $ffi->cast($ptrNoiseBias, $bufNoiseBias);
        } else {
            $args->noise_bias->ptr = $ffi->cast($ptrNoiseBias, null);
        }
        $args->noise_bias->len = $nNoiseBias;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_power_spectrum_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, '');
        $back['noise_bias'] = Library::readBack($bufNoiseBias, $nNoiseBias, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_column_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinColumnF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_column_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $args->m = $in['m'];
        $args->theta = $in['theta'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_column_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_value_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinValueF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_value_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $args->m = $in['m'];
        $args->degree = $in['degree'];
        $args->theta = $in['theta'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_value_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_equal_area_rings_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function equalAreaRingsF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_equal_area_rings_f32_args');
        $back = [];
        $args->n_side = $in['n_side'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_equal_area_rings_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_scratch_len_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinScratchLenF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_scratch_len_f32_args');
        $back = [];
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_scratch_len_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_equal_area_pixels_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function equalAreaPixelsF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_equal_area_pixels_f32_args');
        $back = [];
        $args->n_side = $in['n_side'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_equal_area_pixels_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_coefficient_index_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinCoefficientIndexF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_coefficient_index_f32_args');
        $back = [];
        $args->top = $in['top'];
        $args->l = $in['l'];
        $args->m = $in['m'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_coefficient_index_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_synthesis_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinSynthesisF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_synthesis_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->n_side = $in['n_side'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex_f32*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_synthesis_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_analysis_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinAnalysisF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_analysis_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex_f32*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_analysis_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_analysis_refined_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinAnalysisRefinedF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_analysis_refined_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex_f32*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->iterations = $in['iterations'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeResidual = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['residual']
        );
        $bufResidual = $madeResidual[0];
        $nResidual = $madeResidual[1];
        $ptrResidual = $ffi->type('rm_sht_complex_f32*');
        if ($bufResidual instanceof \FFI\CData) {
            $args->residual->ptr = $ffi->cast($ptrResidual, $bufResidual);
        } else {
            $args->residual->ptr = $ffi->cast($ptrResidual, null);
        }
        $args->residual->len = $nResidual;
        $madeDelta = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['delta']
        );
        $bufDelta = $madeDelta[0];
        $nDelta = $madeDelta[1];
        $ptrDelta = $ffi->type('rm_sht_complex_f32*');
        if ($bufDelta instanceof \FFI\CData) {
            $args->delta->ptr = $ffi->cast($ptrDelta, $bufDelta);
        } else {
            $args->delta->ptr = $ffi->cast($ptrDelta, null);
        }
        $args->delta->len = $nDelta;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_analysis_refined_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['residual'] = Library::readBack($bufResidual, $nResidual, 're,im');
        $back['delta'] = Library::readBack($bufDelta, $nDelta, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_synthesis_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinSynthesisUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_synthesis_u_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->n_side = $in['n_side'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex_f32*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeVariance = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['variance']
        );
        $bufVariance = $madeVariance[0];
        $nVariance = $madeVariance[1];
        $ptrVariance = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufVariance instanceof \FFI\CData) {
            $args->variance->ptr = $ffi->cast($ptrVariance, $bufVariance);
        } else {
            $args->variance->ptr = $ffi->cast($ptrVariance, null);
        }
        $args->variance->len = $nVariance;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_synthesis_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['map'] = Library::readBack($bufMap, $nMap, 're,im');
        $back['variance'] = Library::readBack($bufVariance, $nVariance, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_spin_analysis_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function spinAnalysisUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_spin_analysis_u_f32_args');
        $back = [];
        $args->spin = $in['spin'];
        $madeMap = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['map']
        );
        $bufMap = $madeMap[0];
        $nMap = $madeMap[1];
        $ptrMap = $ffi->type('rm_sht_complex_f32*');
        if ($bufMap instanceof \FFI\CData) {
            $args->map->ptr = $ffi->cast($ptrMap, $bufMap);
        } else {
            $args->map->ptr = $ffi->cast($ptrMap, null);
        }
        $args->map->len = $nMap;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeVariance = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['variance']
        );
        $bufVariance = $madeVariance[0];
        $nVariance = $madeVariance[1];
        $ptrVariance = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufVariance instanceof \FFI\CData) {
            $args->variance->ptr = $ffi->cast($ptrVariance, $bufVariance);
        } else {
            $args->variance->ptr = $ffi->cast($ptrVariance, null);
        }
        $args->variance->len = $nVariance;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_spin_analysis_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['variance'] = Library::readBack($bufVariance, $nVariance, 're,im,covariance');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_polar_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function polarF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_polar_f32_args');
        $back = [];
        $args->value->re = $in['value']['re'];
        $args->value->im = $in['value']['im'];
        $args->variance->re = $in['variance']['re'];
        $args->variance->im = $in['variance']['im'];
        $args->variance->covariance = $in['variance']['covariance'];
        $madeOut = Library::alloc(
            $ffi,
            'rm_sht_polar_result_f32',
            4,
            'amplitude,amplitude_std_dev,phase,phase_std_dev',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('rm_sht_polar_result_f32*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_polar_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, 'amplitude,amplitude_std_dev,phase,phase_std_dev');
        return $back;
    }

    /**
     * Call rm_sht_grid_scratch_len_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gridScratchLenF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_grid_scratch_len_f32_args');
        $back = [];
        $args->grid->kind = $in['grid']['kind'];
        $args->grid->count = $in['grid']['count'];
        $args->grid->longitudes = $in['grid']['longitudes'];
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_grid_scratch_len_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_vector_work_len_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function vectorWorkLenF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vector_work_len_f32_args');
        $back = [];
        $args->top = $in['top'];
        $args->n_side = $in['n_side'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vector_work_len_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_vector_synthesis_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function vectorSynthesisF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vector_synthesis_f32_args');
        $back = [];
        $madeGradient = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['gradient']
        );
        $bufGradient = $madeGradient[0];
        $nGradient = $madeGradient[1];
        $ptrGradient = $ffi->type('rm_sht_complex_f32*');
        if ($bufGradient instanceof \FFI\CData) {
            $args->gradient->ptr = $ffi->cast($ptrGradient, $bufGradient);
        } else {
            $args->gradient->ptr = $ffi->cast($ptrGradient, null);
        }
        $args->gradient->len = $nGradient;
        $madeCurl = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['curl']
        );
        $bufCurl = $madeCurl[0];
        $nCurl = $madeCurl[1];
        $ptrCurl = $ffi->type('rm_sht_complex_f32*');
        if ($bufCurl instanceof \FFI\CData) {
            $args->curl->ptr = $ffi->cast($ptrCurl, $bufCurl);
        } else {
            $args->curl->ptr = $ffi->cast($ptrCurl, null);
        }
        $args->curl->len = $nCurl;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->n_side = $in['n_side'];
        $madeNorth = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('float*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('float*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex_f32*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vector_synthesis_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['north'] = Library::readBack($bufNorth, $nNorth, '');
        $back['east'] = Library::readBack($bufEast, $nEast, '');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_gradient_field_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gradientFieldF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gradient_field_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->n_side = $in['n_side'];
        $madeNorth = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('float*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('float*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex_f32*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gradient_field_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['north'] = Library::readBack($bufNorth, $nNorth, '');
        $back['east'] = Library::readBack($bufEast, $nEast, '');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_vector_analysis_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function vectorAnalysisF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vector_analysis_f32_args');
        $back = [];
        $madeNorth = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('float*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('float*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->iterations = $in['iterations'];
        $madeGradient = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['gradient']
        );
        $bufGradient = $madeGradient[0];
        $nGradient = $madeGradient[1];
        $ptrGradient = $ffi->type('rm_sht_complex_f32*');
        if ($bufGradient instanceof \FFI\CData) {
            $args->gradient->ptr = $ffi->cast($ptrGradient, $bufGradient);
        } else {
            $args->gradient->ptr = $ffi->cast($ptrGradient, null);
        }
        $args->gradient->len = $nGradient;
        $madeCurl = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['curl']
        );
        $bufCurl = $madeCurl[0];
        $nCurl = $madeCurl[1];
        $ptrCurl = $ffi->type('rm_sht_complex_f32*');
        if ($bufCurl instanceof \FFI\CData) {
            $args->curl->ptr = $ffi->cast($ptrCurl, $bufCurl);
        } else {
            $args->curl->ptr = $ffi->cast($ptrCurl, null);
        }
        $args->curl->len = $nCurl;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex_f32*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vector_analysis_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['gradient'] = Library::readBack($bufGradient, $nGradient, 're,im');
        $back['curl'] = Library::readBack($bufCurl, $nCurl, 're,im');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_divergence_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function divergenceF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_divergence_f32_args');
        $back = [];
        $madeNorth = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('float*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('float*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->iterations = $in['iterations'];
        $madeOut = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('rm_sht_complex_f32*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex_f32*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_divergence_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, 're,im');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_vertical_curl_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function verticalCurlF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_vertical_curl_f32_args');
        $back = [];
        $madeNorth = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['north']
        );
        $bufNorth = $madeNorth[0];
        $nNorth = $madeNorth[1];
        $ptrNorth = $ffi->type('float*');
        if ($bufNorth instanceof \FFI\CData) {
            $args->north->ptr = $ffi->cast($ptrNorth, $bufNorth);
        } else {
            $args->north->ptr = $ffi->cast($ptrNorth, null);
        }
        $args->north->len = $nNorth;
        $madeEast = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['east']
        );
        $bufEast = $madeEast[0];
        $nEast = $madeEast[1];
        $ptrEast = $ffi->type('float*');
        if ($bufEast instanceof \FFI\CData) {
            $args->east->ptr = $ffi->cast($ptrEast, $bufEast);
        } else {
            $args->east->ptr = $ffi->cast($ptrEast, null);
        }
        $args->east->len = $nEast;
        $args->n_side = $in['n_side'];
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->iterations = $in['iterations'];
        $madeOut = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('rm_sht_complex_f32*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeWork = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('rm_sht_complex_f32*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeScratch = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['scratch']
        );
        $bufScratch = $madeScratch[0];
        $nScratch = $madeScratch[1];
        $ptrScratch = $ffi->type('float*');
        if ($bufScratch instanceof \FFI\CData) {
            $args->scratch->ptr = $ffi->cast($ptrScratch, $bufScratch);
        } else {
            $args->scratch->ptr = $ffi->cast($ptrScratch, null);
        }
        $args->scratch->len = $nScratch;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_vertical_curl_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, 're,im');
        $back['work'] = Library::readBack($bufWork, $nWork, 're,im');
        $back['scratch'] = Library::readBack($bufScratch, $nScratch, '');
        return $back;
    }

    /**
     * Call rm_sht_laplacian_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function laplacianF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_laplacian_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_laplacian_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        return $back;
    }

    /**
     * Call rm_sht_inverse_laplacian_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function inverseLaplacianF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_inverse_laplacian_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_inverse_laplacian_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        return $back;
    }

    /**
     * Call rm_sht_gaussian_smooth_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaussianSmoothF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gaussian_smooth_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->sigma = $in['sigma'];
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gaussian_smooth_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        return $back;
    }

    /**
     * Call rm_sht_laplacian_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function laplacianUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_laplacian_u_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_laplacian_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        return $back;
    }

    /**
     * Call rm_sht_inverse_laplacian_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function inverseLaplacianUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_inverse_laplacian_u_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_inverse_laplacian_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        return $back;
    }

    /**
     * Call rm_sht_gaussian_smooth_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gaussianSmoothUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gaussian_smooth_u_f32_args');
        $back = [];
        $madeCoefficients = Library::alloc(
            $ffi,
            'rm_sht_complex_f32',
            2,
            're,im',
            $in['coefficients']
        );
        $bufCoefficients = $madeCoefficients[0];
        $nCoefficients = $madeCoefficients[1];
        $ptrCoefficients = $ffi->type('rm_sht_complex_f32*');
        if ($bufCoefficients instanceof \FFI\CData) {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, $bufCoefficients);
        } else {
            $args->coefficients->ptr = $ffi->cast($ptrCoefficients, null);
        }
        $args->coefficients->len = $nCoefficients;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $args->top = $in['top'];
        $args->radius = $in['radius'];
        $args->sigma = $in['sigma'];
        $madeUncertainty = Library::alloc(
            $ffi,
            'rm_sht_complexvariance_f32',
            3,
            're,im,covariance',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('rm_sht_complexvariance_f32*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gaussian_smooth_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['coefficients'] = Library::readBack($bufCoefficients, $nCoefficients, 're,im');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, 're,im,covariance');
        return $back;
    }

    /**
     * Call rm_sht_wigner_3j_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wigner3jF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_3j_f32_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->j2 = $in['j2'];
        $args->j3 = $in['j3'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $args->m3 = $in['m3'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_3j_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_wigner_3j_range_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wigner3jRangeF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_3j_range_f32_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->j2 = $in['j2'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_3j_range_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_wigner_3j_all_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function wigner3jAllF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_wigner_3j_all_f32_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->j2 = $in['j2'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeFirst = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['first']
        );
        $bufFirst = $madeFirst[0];
        $nFirst = $madeFirst[1];
        $ptrFirst = $ffi->type('size_t*');
        if ($bufFirst instanceof \FFI\CData) {
            $args->first->ptr = $ffi->cast($ptrFirst, $bufFirst);
        } else {
            $args->first->ptr = $ffi->cast($ptrFirst, null);
        }
        $args->first->len = $nFirst;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_wigner_3j_all_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        $back['first'] = Library::readBack($bufFirst, $nFirst, '');
        return $back;
    }

    /**
     * Call rm_sht_clebsch_gordan_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function clebschGordanF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_clebsch_gordan_f32_args');
        $back = [];
        $args->j1 = $in['j1'];
        $args->m1 = $in['m1'];
        $args->j2 = $in['j2'];
        $args->m2 = $in['m2'];
        $args->j = $in['j'];
        $args->m = $in['m'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_clebsch_gordan_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_gaunt_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function gauntF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_gaunt_f32_args');
        $back = [];
        $args->l1 = $in['l1'];
        $args->l2 = $in['l2'];
        $args->l3 = $in['l3'];
        $args->m1 = $in['m1'];
        $args->m2 = $in['m2'];
        $args->m3 = $in['m3'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_gaunt_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_mask_coupling_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function maskCouplingF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_mask_coupling_f32_args');
        $back = [];
        $madeW = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['w']
        );
        $bufW = $madeW[0];
        $nW = $madeW[1];
        $ptrW = $ffi->type('float*');
        if ($bufW instanceof \FFI\CData) {
            $args->w->ptr = $ffi->cast($ptrW, $bufW);
        } else {
            $args->w->ptr = $ffi->cast($ptrW, null);
        }
        $args->w->len = $nW;
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_mask_coupling_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_bin_matrix_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function binMatrixF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_bin_matrix_f32_args');
        $back = [];
        $madeM = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['m']
        );
        $bufM = $madeM[0];
        $nM = $madeM[1];
        $ptrM = $ffi->type('float*');
        if ($bufM instanceof \FFI\CData) {
            $args->m->ptr = $ffi->cast($ptrM, $bufM);
        } else {
            $args->m->ptr = $ffi->cast($ptrM, null);
        }
        $args->m->len = $nM;
        $args->top = $in['top'];
        $madeEdges = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['edges']
        );
        $bufEdges = $madeEdges[0];
        $nEdges = $madeEdges[1];
        $ptrEdges = $ffi->type('size_t*');
        if ($bufEdges instanceof \FFI\CData) {
            $args->edges->ptr = $ffi->cast($ptrEdges, $bufEdges);
        } else {
            $args->edges->ptr = $ffi->cast($ptrEdges, null);
        }
        $args->edges->len = $nEdges;
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_bin_matrix_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_bin_spectrum_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function binSpectrumF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_bin_spectrum_f32_args');
        $back = [];
        $madeC = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['c']
        );
        $bufC = $madeC[0];
        $nC = $madeC[1];
        $ptrC = $ffi->type('float*');
        if ($bufC instanceof \FFI\CData) {
            $args->c->ptr = $ffi->cast($ptrC, $bufC);
        } else {
            $args->c->ptr = $ffi->cast($ptrC, null);
        }
        $args->c->len = $nC;
        $madeEdges = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['edges']
        );
        $bufEdges = $madeEdges[0];
        $nEdges = $madeEdges[1];
        $ptrEdges = $ffi->type('size_t*');
        if ($bufEdges instanceof \FFI\CData) {
            $args->edges->ptr = $ffi->cast($ptrEdges, $bufEdges);
        } else {
            $args->edges->ptr = $ffi->cast($ptrEdges, null);
        }
        $args->edges->len = $nEdges;
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_bin_spectrum_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_decouple_work_len_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function decoupleWorkLenF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_decouple_work_len_f32_args');
        $back = [];
        $args->n = $in['n'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_decouple_work_len_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_decouple_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function decoupleF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_decouple_f32_args');
        $back = [];
        $madeK = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['k']
        );
        $bufK = $madeK[0];
        $nK = $madeK[1];
        $ptrK = $ffi->type('float*');
        if ($bufK instanceof \FFI\CData) {
            $args->k->ptr = $ffi->cast($ptrK, $bufK);
        } else {
            $args->k->ptr = $ffi->cast($ptrK, null);
        }
        $args->k->len = $nK;
        $args->n = $in['n'];
        $madeC = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['c']
        );
        $bufC = $madeC[0];
        $nC = $madeC[1];
        $ptrC = $ffi->type('float*');
        if ($bufC instanceof \FFI\CData) {
            $args->c->ptr = $ffi->cast($ptrC, $bufC);
        } else {
            $args->c->ptr = $ffi->cast($ptrC, null);
        }
        $args->c->len = $nC;
        $madeWork = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('double*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_decouple_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['work'] = Library::readBack($bufWork, $nWork, '');
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_decouple_u_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function decoupleUF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_decouple_u_f32_args');
        $back = [];
        $madeK = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['k']
        );
        $bufK = $madeK[0];
        $nK = $madeK[1];
        $ptrK = $ffi->type('float*');
        if ($bufK instanceof \FFI\CData) {
            $args->k->ptr = $ffi->cast($ptrK, $bufK);
        } else {
            $args->k->ptr = $ffi->cast($ptrK, null);
        }
        $args->k->len = $nK;
        $args->n = $in['n'];
        $madeC = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['c']
        );
        $bufC = $madeC[0];
        $nC = $madeC[1];
        $ptrC = $ffi->type('float*');
        if ($bufC instanceof \FFI\CData) {
            $args->c->ptr = $ffi->cast($ptrC, $bufC);
        } else {
            $args->c->ptr = $ffi->cast($ptrC, null);
        }
        $args->c->len = $nC;
        $madeStdDev = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['std_dev']
        );
        $bufStdDev = $madeStdDev[0];
        $nStdDev = $madeStdDev[1];
        $ptrStdDev = $ffi->type('float*');
        if ($bufStdDev instanceof \FFI\CData) {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, $bufStdDev);
        } else {
            $args->std_dev->ptr = $ffi->cast($ptrStdDev, null);
        }
        $args->std_dev->len = $nStdDev;
        $madeWork = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('double*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $madeUncertainty = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['uncertainty']
        );
        $bufUncertainty = $madeUncertainty[0];
        $nUncertainty = $madeUncertainty[1];
        $ptrUncertainty = $ffi->type('float*');
        if ($bufUncertainty instanceof \FFI\CData) {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, $bufUncertainty);
        } else {
            $args->uncertainty->ptr = $ffi->cast($ptrUncertainty, null);
        }
        $args->uncertainty->len = $nUncertainty;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_decouple_u_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['work'] = Library::readBack($bufWork, $nWork, '');
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        $back['uncertainty'] = Library::readBack($bufUncertainty, $nUncertainty, '');
        return $back;
    }

    /**
     * Call rm_sht_apodised_cap_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function apodisedCapF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_apodised_cap_f32_args');
        $back = [];
        $args->theta = $in['theta'];
        $args->radius = $in['radius'];
        $args->width = $in['width'];
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_apodised_cap_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_apodised_cap_work_len_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function apodisedCapWorkLenF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_apodised_cap_work_len_f32_args');
        $back = [];
        $args->top = $in['top'];
        $madeOut = Library::alloc(
            $ffi,
            'size_t',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('size_t*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_apodised_cap_work_len_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }

    /**
     * Call rm_sht_apodised_cap_spectrum_f32.
     *
     * @param array<string, mixed> $in field values and output lengths
     * @return array<string, array<int, float|int>> output fields
     */
    public static function apodisedCapSpectrumF32(array $in): array
    {
        $ffi = Library::ffi();
        $args = $ffi->new('rm_sht_apodised_cap_spectrum_f32_args');
        $back = [];
        $args->radius = $in['radius'];
        $args->width = $in['width'];
        $args->top = $in['top'];
        $madeWork = Library::alloc(
            $ffi,
            'double',
            1,
            '',
            $in['work']
        );
        $bufWork = $madeWork[0];
        $nWork = $madeWork[1];
        $ptrWork = $ffi->type('double*');
        if ($bufWork instanceof \FFI\CData) {
            $args->work->ptr = $ffi->cast($ptrWork, $bufWork);
        } else {
            $args->work->ptr = $ffi->cast($ptrWork, null);
        }
        $args->work->len = $nWork;
        $madeOut = Library::alloc(
            $ffi,
            'float',
            1,
            '',
            $in['out']
        );
        $bufOut = $madeOut[0];
        $nOut = $madeOut[1];
        $ptrOut = $ffi->type('float*');
        if ($bufOut instanceof \FFI\CData) {
            $args->out->ptr = $ffi->cast($ptrOut, $bufOut);
        } else {
            $args->out->ptr = $ffi->cast($ptrOut, null);
        }
        $args->out->len = $nOut;
        $detail = $ffi->new('rm_sht_detail');
        $detailPtr = $ffi->cast($ffi->type('rm_sht_detail*'), \FFI::addr($detail));
        $status = $ffi->rm_sht_apodised_cap_spectrum_f32($args, $detailPtr);
        Library::check($ffi, $status, $detail);
        $back['work'] = Library::readBack($bufWork, $nWork, '');
        $back['out'] = Library::readBack($bufOut, $nOut, '');
        return $back;
    }
}
