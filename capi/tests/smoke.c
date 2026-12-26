/* Exercise every C export, then use four independent callers. */
#include "ricemath_sht.h"
#include <assert.h>
#ifdef _WIN32
#include <windows.h>
#else
#include <pthread.h>
#endif
static void check_rm_sht_gauss_legendre_rings(void)
{
    double cosines[2] = {0};
    double weights[2] = {0};
    const rm_sht_gauss_legendre_rings_args args = { .cosines = { cosines, 2 }, .weights = { weights, 2 } };
    assert(rm_sht_gauss_legendre_rings(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_legendre_column(void)
{
    double out[3] = {0};
    const rm_sht_legendre_column_args args = { .m = 0, .cosine = 0.3, .out = { out, 3 } };
    assert(rm_sht_legendre_column(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_legendre_value(void)
{
    double out[1] = {0};
    const rm_sht_legendre_value_args args = { .m = 0, .degree = 2, .x = 0.3, .out = { out, 1 } };
    assert(rm_sht_legendre_value(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_ring_weights(void)
{
    double cosines[2] = {0};
    double weights[2] = {0};
    const rm_sht_ring_weights_args args = { .rings = { 0, 2, 3 }, .cosines = { cosines, 2 }, .weights = { weights, 2 } };
    assert(rm_sht_ring_weights(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_coefficient_index(void)
{
    size_t out[1] = {0};
    const rm_sht_coefficient_index_args args = { .top = 1, .l = 1, .m = 0, .out = { out, 1 } };
    assert(rm_sht_coefficient_index(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_synthesis_at(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double out[1] = {0};
    const rm_sht_synthesis_at_args args = { .coefficients = { coefficients, 3 }, .top = 1, .longitude = 0.3, .cosine = 0.3, .out = { out, 1 } };
    assert(rm_sht_synthesis_at(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_synthesis(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double map[6] = {0};
    double scratch[512] = {0};
    const rm_sht_synthesis_args args = { .coefficients = { coefficients, 3 }, .top = 1, .grid = { 0, 2, 3 }, .map = { map, 6 }, .scratch = { scratch, 512 } };
    assert(rm_sht_synthesis(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_analysis(void)
{
    double map[6] = {0};
    rm_sht_complex coefficients[3] = {{0}};
    double scratch[512] = {0};
    const rm_sht_analysis_args args = { .map = { map, 6 }, .grid = { 0, 2, 3 }, .top = 1, .coefficients = { coefficients, 3 }, .scratch = { scratch, 512 } };
    assert(rm_sht_analysis(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_synthesis_u(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double std_dev[1] = {0};
    double map[6] = {0};
    double uncertainty[6] = {0};
    double scratch[512] = {0};
    const rm_sht_synthesis_u_args args = { .coefficients = { coefficients, 3 }, .std_dev = { std_dev, 1 }, .top = 1, .grid = { 0, 2, 3 }, .map = { map, 6 }, .uncertainty = { uncertainty, 6 }, .scratch = { scratch, 512 } };
    assert(rm_sht_synthesis_u(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_analysis_u(void)
{
    double map[6] = {0};
    double std_dev[1] = {0};
    rm_sht_complex coefficients[3] = {{0}};
    rm_sht_complexvariance variance[3] = {{0}};
    double scratch[512] = {0};
    const rm_sht_analysis_u_args args = { .map = { map, 6 }, .std_dev = { std_dev, 1 }, .grid = { 0, 2, 3 }, .top = 1, .coefficients = { coefficients, 3 }, .variance = { variance, 3 }, .scratch = { scratch, 512 } };
    assert(rm_sht_analysis_u(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_wigner_d(void)
{
    double out[9] = {0};
    const rm_sht_wigner_d_args args = { .l = 1, .beta = 0.3, .out = { out, 9 } };
    assert(rm_sht_wigner_d(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_rotate(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double scratch[512] = {0};
    const rm_sht_rotate_args args = { .coefficients = { coefficients, 3 }, .top = 1, .alpha = 0.3, .beta = 0.3, .gamma = 0.3, .scratch = { scratch, 512 } };
    assert(rm_sht_rotate(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_rotate_u(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double std_dev[1] = {0};
    rm_sht_complexvariance uncertainty[3] = {{0}};
    double scratch[512] = {0};
    const rm_sht_rotate_u_args args = { .coefficients = { coefficients, 3 }, .std_dev = { std_dev, 1 }, .top = 1, .alpha = 0.3, .beta = 0.3, .gamma = 0.3, .uncertainty = { uncertainty, 3 }, .scratch = { scratch, 512 } };
    assert(rm_sht_rotate_u(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_power_spectrum(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double out[2] = {0};
    const rm_sht_power_spectrum_args args = { .coefficients = { coefficients, 3 }, .top = 1, .out = { out, 2 } };
    assert(rm_sht_power_spectrum(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_power_spectrum_u(void)
{
    rm_sht_complex coefficients[3] = {{0}};
    double std_dev[1] = {0};
    double out[2] = {0};
    double uncertainty[2] = {0};
    double noise_bias[2] = {0};
    const rm_sht_power_spectrum_u_args args = { .coefficients = { coefficients, 3 }, .std_dev = { std_dev, 1 }, .top = 1, .out = { out, 2 }, .uncertainty = { uncertainty, 2 }, .noise_bias = { noise_bias, 2 } };
    assert(rm_sht_power_spectrum_u(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_column(void)
{
    double out[3] = {0};
    const rm_sht_spin_column_args args = { .spin = 0, .m = 0, .theta = 0.3, .out = { out, 3 } };
    assert(rm_sht_spin_column(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_value(void)
{
    double out[1] = {0};
    const rm_sht_spin_value_args args = { .spin = 0, .m = 0, .degree = 2, .theta = 0.3, .out = { out, 1 } };
    assert(rm_sht_spin_value(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_equal_area_rings(void)
{
    double out[9] = {0};
    const rm_sht_equal_area_rings_args args = { .n_side = 1, .out = { out, 9 } };
    assert(rm_sht_equal_area_rings(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_scratch_len(void)
{
    size_t out[1] = {0};
    const rm_sht_spin_scratch_len_args args = { .top = 1, .out = { out, 1 } };
    assert(rm_sht_spin_scratch_len(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_equal_area_pixels(void)
{
    size_t out[1] = {0};
    const rm_sht_equal_area_pixels_args args = { .n_side = 1, .out = { out, 1 } };
    assert(rm_sht_equal_area_pixels(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_coefficient_index(void)
{
    size_t out[1] = {0};
    const rm_sht_spin_coefficient_index_args args = { .top = 1, .l = 1, .m = 0, .out = { out, 1 } };
    assert(rm_sht_spin_coefficient_index(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_synthesis(void)
{
    rm_sht_complex coefficients[4] = {{0}};
    rm_sht_complex map[12] = {{0}};
    double scratch[512] = {0};
    const rm_sht_spin_synthesis_args args = { .spin = 0, .coefficients = { coefficients, 4 }, .top = 1, .n_side = 1, .map = { map, 12 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_synthesis(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_analysis(void)
{
    rm_sht_complex map[12] = {{0}};
    rm_sht_complex coefficients[4] = {{0}};
    double scratch[512] = {0};
    const rm_sht_spin_analysis_args args = { .spin = 0, .map = { map, 12 }, .n_side = 1, .top = 1, .coefficients = { coefficients, 4 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_analysis(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_analysis_refined(void)
{
    rm_sht_complex map[12] = {{0}};
    rm_sht_complex coefficients[4] = {{0}};
    rm_sht_complex residual[12] = {{0}};
    rm_sht_complex delta[4] = {{0}};
    double scratch[512] = {0};
    const rm_sht_spin_analysis_refined_args args = { .spin = 0, .map = { map, 12 }, .n_side = 1, .top = 1, .iterations = 2, .coefficients = { coefficients, 4 }, .residual = { residual, 12 }, .delta = { delta, 4 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_analysis_refined(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_synthesis_u(void)
{
    rm_sht_complex coefficients[4] = {{0}};
    double std_dev[1] = {0};
    rm_sht_complex map[12] = {{0}};
    rm_sht_complexvariance variance[12] = {{0}};
    double scratch[512] = {0};
    const rm_sht_spin_synthesis_u_args args = { .spin = 0, .coefficients = { coefficients, 4 }, .std_dev = { std_dev, 1 }, .top = 1, .n_side = 1, .map = { map, 12 }, .variance = { variance, 12 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_synthesis_u(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_analysis_u(void)
{
    rm_sht_complex map[12] = {{0}};
    double std_dev[1] = {0};
    rm_sht_complex coefficients[4] = {{0}};
    rm_sht_complexvariance variance[4] = {{0}};
    double scratch[512] = {0};
    const rm_sht_spin_analysis_u_args args = { .spin = 0, .map = { map, 12 }, .std_dev = { std_dev, 1 }, .n_side = 1, .top = 1, .coefficients = { coefficients, 4 }, .variance = { variance, 4 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_analysis_u(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_polar(void)
{
    rm_sht_polar_result out[1] = {{0}};
    const rm_sht_polar_args args = { .value = { 3, 4 }, .variance = { 0, 0, 0 }, .out = { out, 1 } };
    assert(rm_sht_polar(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_grid_scratch_len(void)
{
    size_t out[1] = {0};
    const rm_sht_grid_scratch_len_args args = { .grid = { 0, 2, 3 }, .top = 1, .out = { out, 1 } };
    assert(rm_sht_grid_scratch_len(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_gauss_legendre_rings_f32(void)
{
    float cosines[2] = {0};
    float weights[2] = {0};
    const rm_sht_gauss_legendre_rings_f32_args args = { .cosines = { cosines, 2 }, .weights = { weights, 2 } };
    assert(rm_sht_gauss_legendre_rings_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_legendre_column_f32(void)
{
    float out[3] = {0};
    const rm_sht_legendre_column_f32_args args = { .m = 0, .cosine = 0.3F, .out = { out, 3 } };
    assert(rm_sht_legendre_column_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_legendre_value_f32(void)
{
    float out[1] = {0};
    const rm_sht_legendre_value_f32_args args = { .m = 0, .degree = 2, .x = 0.3F, .out = { out, 1 } };
    assert(rm_sht_legendre_value_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_ring_weights_f32(void)
{
    float cosines[2] = {0};
    float weights[2] = {0};
    const rm_sht_ring_weights_f32_args args = { .rings = { 0, 2, 3 }, .cosines = { cosines, 2 }, .weights = { weights, 2 } };
    assert(rm_sht_ring_weights_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_coefficient_index_f32(void)
{
    size_t out[1] = {0};
    const rm_sht_coefficient_index_f32_args args = { .top = 1, .l = 1, .m = 0, .out = { out, 1 } };
    assert(rm_sht_coefficient_index_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_synthesis_at_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float out[1] = {0};
    const rm_sht_synthesis_at_f32_args args = { .coefficients = { coefficients, 3 }, .top = 1, .longitude = 0.3F, .cosine = 0.3F, .out = { out, 1 } };
    assert(rm_sht_synthesis_at_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_synthesis_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float map[6] = {0};
    float scratch[512] = {0};
    const rm_sht_synthesis_f32_args args = { .coefficients = { coefficients, 3 }, .top = 1, .grid = { 0, 2, 3 }, .map = { map, 6 }, .scratch = { scratch, 512 } };
    assert(rm_sht_synthesis_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_analysis_f32(void)
{
    float map[6] = {0};
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float scratch[512] = {0};
    const rm_sht_analysis_f32_args args = { .map = { map, 6 }, .grid = { 0, 2, 3 }, .top = 1, .coefficients = { coefficients, 3 }, .scratch = { scratch, 512 } };
    assert(rm_sht_analysis_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_synthesis_u_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float std_dev[1] = {0};
    float map[6] = {0};
    float uncertainty[6] = {0};
    float scratch[512] = {0};
    const rm_sht_synthesis_u_f32_args args = { .coefficients = { coefficients, 3 }, .std_dev = { std_dev, 1 }, .top = 1, .grid = { 0, 2, 3 }, .map = { map, 6 }, .uncertainty = { uncertainty, 6 }, .scratch = { scratch, 512 } };
    assert(rm_sht_synthesis_u_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_analysis_u_f32(void)
{
    float map[6] = {0};
    float std_dev[1] = {0};
    rm_sht_complex_f32 coefficients[3] = {{0}};
    rm_sht_complexvariance_f32 variance[3] = {{0}};
    float scratch[512] = {0};
    const rm_sht_analysis_u_f32_args args = { .map = { map, 6 }, .std_dev = { std_dev, 1 }, .grid = { 0, 2, 3 }, .top = 1, .coefficients = { coefficients, 3 }, .variance = { variance, 3 }, .scratch = { scratch, 512 } };
    assert(rm_sht_analysis_u_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_wigner_d_f32(void)
{
    float out[9] = {0};
    const rm_sht_wigner_d_f32_args args = { .l = 1, .beta = 0.3F, .out = { out, 9 } };
    assert(rm_sht_wigner_d_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_rotate_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float scratch[512] = {0};
    const rm_sht_rotate_f32_args args = { .coefficients = { coefficients, 3 }, .top = 1, .alpha = 0.3F, .beta = 0.3F, .gamma = 0.3F, .scratch = { scratch, 512 } };
    assert(rm_sht_rotate_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_rotate_u_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float std_dev[1] = {0};
    rm_sht_complexvariance_f32 uncertainty[3] = {{0}};
    float scratch[512] = {0};
    const rm_sht_rotate_u_f32_args args = { .coefficients = { coefficients, 3 }, .std_dev = { std_dev, 1 }, .top = 1, .alpha = 0.3F, .beta = 0.3F, .gamma = 0.3F, .uncertainty = { uncertainty, 3 }, .scratch = { scratch, 512 } };
    assert(rm_sht_rotate_u_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_power_spectrum_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float out[2] = {0};
    const rm_sht_power_spectrum_f32_args args = { .coefficients = { coefficients, 3 }, .top = 1, .out = { out, 2 } };
    assert(rm_sht_power_spectrum_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_power_spectrum_u_f32(void)
{
    rm_sht_complex_f32 coefficients[3] = {{0}};
    float std_dev[1] = {0};
    float out[2] = {0};
    float uncertainty[2] = {0};
    float noise_bias[2] = {0};
    const rm_sht_power_spectrum_u_f32_args args = { .coefficients = { coefficients, 3 }, .std_dev = { std_dev, 1 }, .top = 1, .out = { out, 2 }, .uncertainty = { uncertainty, 2 }, .noise_bias = { noise_bias, 2 } };
    assert(rm_sht_power_spectrum_u_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_column_f32(void)
{
    float out[3] = {0};
    const rm_sht_spin_column_f32_args args = { .spin = 0, .m = 0, .theta = 0.3F, .out = { out, 3 } };
    assert(rm_sht_spin_column_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_value_f32(void)
{
    float out[1] = {0};
    const rm_sht_spin_value_f32_args args = { .spin = 0, .m = 0, .degree = 2, .theta = 0.3F, .out = { out, 1 } };
    assert(rm_sht_spin_value_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_equal_area_rings_f32(void)
{
    float out[9] = {0};
    const rm_sht_equal_area_rings_f32_args args = { .n_side = 1, .out = { out, 9 } };
    assert(rm_sht_equal_area_rings_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_scratch_len_f32(void)
{
    size_t out[1] = {0};
    const rm_sht_spin_scratch_len_f32_args args = { .top = 1, .out = { out, 1 } };
    assert(rm_sht_spin_scratch_len_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_equal_area_pixels_f32(void)
{
    size_t out[1] = {0};
    const rm_sht_equal_area_pixels_f32_args args = { .n_side = 1, .out = { out, 1 } };
    assert(rm_sht_equal_area_pixels_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_coefficient_index_f32(void)
{
    size_t out[1] = {0};
    const rm_sht_spin_coefficient_index_f32_args args = { .top = 1, .l = 1, .m = 0, .out = { out, 1 } };
    assert(rm_sht_spin_coefficient_index_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_synthesis_f32(void)
{
    rm_sht_complex_f32 coefficients[4] = {{0}};
    rm_sht_complex_f32 map[12] = {{0}};
    float scratch[512] = {0};
    const rm_sht_spin_synthesis_f32_args args = { .spin = 0, .coefficients = { coefficients, 4 }, .top = 1, .n_side = 1, .map = { map, 12 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_synthesis_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_analysis_f32(void)
{
    rm_sht_complex_f32 map[12] = {{0}};
    rm_sht_complex_f32 coefficients[4] = {{0}};
    float scratch[512] = {0};
    const rm_sht_spin_analysis_f32_args args = { .spin = 0, .map = { map, 12 }, .n_side = 1, .top = 1, .coefficients = { coefficients, 4 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_analysis_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_analysis_refined_f32(void)
{
    rm_sht_complex_f32 map[12] = {{0}};
    rm_sht_complex_f32 coefficients[4] = {{0}};
    rm_sht_complex_f32 residual[12] = {{0}};
    rm_sht_complex_f32 delta[4] = {{0}};
    float scratch[512] = {0};
    const rm_sht_spin_analysis_refined_f32_args args = { .spin = 0, .map = { map, 12 }, .n_side = 1, .top = 1, .iterations = 2, .coefficients = { coefficients, 4 }, .residual = { residual, 12 }, .delta = { delta, 4 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_analysis_refined_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_synthesis_u_f32(void)
{
    rm_sht_complex_f32 coefficients[4] = {{0}};
    float std_dev[1] = {0};
    rm_sht_complex_f32 map[12] = {{0}};
    rm_sht_complexvariance_f32 variance[12] = {{0}};
    float scratch[512] = {0};
    const rm_sht_spin_synthesis_u_f32_args args = { .spin = 0, .coefficients = { coefficients, 4 }, .std_dev = { std_dev, 1 }, .top = 1, .n_side = 1, .map = { map, 12 }, .variance = { variance, 12 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_synthesis_u_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_spin_analysis_u_f32(void)
{
    rm_sht_complex_f32 map[12] = {{0}};
    float std_dev[1] = {0};
    rm_sht_complex_f32 coefficients[4] = {{0}};
    rm_sht_complexvariance_f32 variance[4] = {{0}};
    float scratch[512] = {0};
    const rm_sht_spin_analysis_u_f32_args args = { .spin = 0, .map = { map, 12 }, .std_dev = { std_dev, 1 }, .n_side = 1, .top = 1, .coefficients = { coefficients, 4 }, .variance = { variance, 4 }, .scratch = { scratch, 512 } };
    assert(rm_sht_spin_analysis_u_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_polar_f32(void)
{
    rm_sht_polar_result_f32 out[1] = {{0}};
    const rm_sht_polar_f32_args args = { .value = { 3, 4 }, .variance = { 0, 0, 0 }, .out = { out, 1 } };
    assert(rm_sht_polar_f32(args, NULL) == RM_SHT_OK);
}
static void check_rm_sht_grid_scratch_len_f32(void)
{
    size_t out[1] = {0};
    const rm_sht_grid_scratch_len_f32_args args = { .grid = { 0, 2, 3 }, .top = 1, .out = { out, 1 } };
    assert(rm_sht_grid_scratch_len_f32(args, NULL) == RM_SHT_OK);
}
static void *thread_call(void *unused)
{
    (void)unused;
    check_rm_sht_gauss_legendre_rings();
    check_rm_sht_legendre_column();
    check_rm_sht_legendre_value();
    check_rm_sht_ring_weights();
    check_rm_sht_coefficient_index();
    check_rm_sht_synthesis_at();
    check_rm_sht_synthesis();
    check_rm_sht_analysis();
    check_rm_sht_synthesis_u();
    check_rm_sht_analysis_u();
    check_rm_sht_wigner_d();
    check_rm_sht_rotate();
    check_rm_sht_rotate_u();
    check_rm_sht_power_spectrum();
    check_rm_sht_power_spectrum_u();
    check_rm_sht_spin_column();
    check_rm_sht_spin_value();
    check_rm_sht_equal_area_rings();
    check_rm_sht_spin_scratch_len();
    check_rm_sht_equal_area_pixels();
    check_rm_sht_spin_coefficient_index();
    check_rm_sht_spin_synthesis();
    check_rm_sht_spin_analysis();
    check_rm_sht_spin_analysis_refined();
    check_rm_sht_spin_synthesis_u();
    check_rm_sht_spin_analysis_u();
    check_rm_sht_polar();
    check_rm_sht_grid_scratch_len();
    return NULL;
}
#ifdef _WIN32
typedef HANDLE test_thread;
static DWORD WINAPI thread_entry(LPVOID unused)
{
    (void)thread_call(unused);
    return 0;
}
static int test_thread_start(test_thread *thread)
{
    *thread = CreateThread(NULL, 0, thread_entry, NULL, 0, NULL);
    return *thread != NULL;
}
static int test_thread_join(test_thread thread)
{
    return WaitForSingleObject(thread, INFINITE) == WAIT_OBJECT_0 && CloseHandle(thread) != 0;
}
#else
typedef pthread_t test_thread;
static int test_thread_start(test_thread *thread)
{
    return pthread_create(thread, NULL, thread_call, NULL) == 0;
}
static int test_thread_join(test_thread thread)
{
    return pthread_join(thread, NULL) == 0;
}
#endif
int main(void)
{
    test_thread threads[4];
    size_t i;
    check_rm_sht_gauss_legendre_rings();
    check_rm_sht_legendre_column();
    check_rm_sht_legendre_value();
    check_rm_sht_ring_weights();
    check_rm_sht_coefficient_index();
    check_rm_sht_synthesis_at();
    check_rm_sht_synthesis();
    check_rm_sht_analysis();
    check_rm_sht_synthesis_u();
    check_rm_sht_analysis_u();
    check_rm_sht_wigner_d();
    check_rm_sht_rotate();
    check_rm_sht_rotate_u();
    check_rm_sht_power_spectrum();
    check_rm_sht_power_spectrum_u();
    check_rm_sht_spin_column();
    check_rm_sht_spin_value();
    check_rm_sht_equal_area_rings();
    check_rm_sht_spin_scratch_len();
    check_rm_sht_equal_area_pixels();
    check_rm_sht_spin_coefficient_index();
    check_rm_sht_spin_synthesis();
    check_rm_sht_spin_analysis();
    check_rm_sht_spin_analysis_refined();
    check_rm_sht_spin_synthesis_u();
    check_rm_sht_spin_analysis_u();
    check_rm_sht_polar();
    check_rm_sht_grid_scratch_len();
    check_rm_sht_gauss_legendre_rings_f32();
    check_rm_sht_legendre_column_f32();
    check_rm_sht_legendre_value_f32();
    check_rm_sht_ring_weights_f32();
    check_rm_sht_coefficient_index_f32();
    check_rm_sht_synthesis_at_f32();
    check_rm_sht_synthesis_f32();
    check_rm_sht_analysis_f32();
    check_rm_sht_synthesis_u_f32();
    check_rm_sht_analysis_u_f32();
    check_rm_sht_wigner_d_f32();
    check_rm_sht_rotate_f32();
    check_rm_sht_rotate_u_f32();
    check_rm_sht_power_spectrum_f32();
    check_rm_sht_power_spectrum_u_f32();
    check_rm_sht_spin_column_f32();
    check_rm_sht_spin_value_f32();
    check_rm_sht_equal_area_rings_f32();
    check_rm_sht_spin_scratch_len_f32();
    check_rm_sht_equal_area_pixels_f32();
    check_rm_sht_spin_coefficient_index_f32();
    check_rm_sht_spin_synthesis_f32();
    check_rm_sht_spin_analysis_f32();
    check_rm_sht_spin_analysis_refined_f32();
    check_rm_sht_spin_synthesis_u_f32();
    check_rm_sht_spin_analysis_u_f32();
    check_rm_sht_polar_f32();
    check_rm_sht_grid_scratch_len_f32();
    for (i = 0; i < 4; ++i) {
        const int started = test_thread_start(&threads[i]);
        assert(started);
        (void)started;
    }
    for (i = 0; i < 4; ++i) {
        const int joined = test_thread_join(threads[i]);
        assert(joined);
        (void)joined;
    }
    return 0;
}
