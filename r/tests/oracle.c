/* Independent calls to each C export for the R parity test. */
#include <stdio.h>
#include "ricemath_sht.h"
int main(void) {
    {
        rm_sht_gauss_legendre_rings_args a;
        rm_sht_detail d = {0};
        double p_cosines[3] = {0};
        a.cosines = (rm_sht_output_real){p_cosines, 3};
        double p_weights[3] = {0};
        a.weights = (rm_sht_output_real){p_weights, 3};
        int status = rm_sht_gauss_legendre_rings(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("gauss_legendre_rings");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_cosines[i]); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_weights[i]); }
        printf("\n");
    }
    {
        rm_sht_legendre_column_args a;
        rm_sht_detail d = {0};
        a.m = 1;
        a.cosine = 0.3;
        double p_out[3] = {0};
        a.out = (rm_sht_output_real){p_out, 3};
        int status = rm_sht_legendre_column(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("legendre_column");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_legendre_value_args a;
        rm_sht_detail d = {0};
        a.m = 1;
        a.degree = 2;
        a.x = 0.3;
        double p_out[1] = {0};
        a.out = (rm_sht_output_real){p_out, 1};
        int status = rm_sht_legendre_value(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("legendre_value");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_ring_weights_args a;
        rm_sht_detail d = {0};
        a.rings = (rm_sht_grid){0, 3, 5};
        double p_cosines[3] = {0};
        a.cosines = (rm_sht_output_real){p_cosines, 3};
        double p_weights[3] = {0};
        a.weights = (rm_sht_output_real){p_weights, 3};
        int status = rm_sht_ring_weights(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("ring_weights");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_cosines[i]); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_weights[i]); }
        printf("\n");
    }
    {
        rm_sht_coefficient_index_args a;
        rm_sht_detail d = {0};
        a.top = 1;
        a.l = 1;
        a.m = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_coefficient_index(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("coefficient_index");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_synthesis_at_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 3};
        a.top = 1;
        a.longitude = 0.4;
        a.cosine = 0.3;
        double p_out[1] = {0};
        a.out = (rm_sht_output_real){p_out, 1};
        int status = rm_sht_synthesis_at(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("synthesis_at");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_synthesis_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 3};
        a.top = 1;
        a.grid = (rm_sht_grid){0, 3, 5};
        double p_map[15] = {0};
        a.map = (rm_sht_output_real){p_map, 15};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_synthesis(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("synthesis");
        for (size_t i = 0; i < 15; ++i) { printf(" %.17g", (double)p_map[i]); }
        printf("\n");
    }
    {
        rm_sht_analysis_args a;
        rm_sht_detail d = {0};
        double p_map[15] = {0};
        for (size_t i = 0; i < 15; ++i) p_map[i] = (double)((double)i / 7.0);
        a.map = (rm_sht_input_real){p_map, 15};
        a.grid = (rm_sht_grid){0, 3, 5};
        a.top = 1;
        rm_sht_complex p_coefficients[3] = {0};
        a.coefficients = (rm_sht_output_complex){p_coefficients, 3};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_analysis(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("analysis");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_synthesis_u_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 3};
        double p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (double)(0.1);
        a.std_dev = (rm_sht_input_real){p_std_dev, 1};
        a.top = 1;
        a.grid = (rm_sht_grid){0, 3, 5};
        double p_map[15] = {0};
        a.map = (rm_sht_output_real){p_map, 15};
        double p_uncertainty[15] = {0};
        a.uncertainty = (rm_sht_output_real){p_uncertainty, 15};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_synthesis_u(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("synthesis_u");
        for (size_t i = 0; i < 15; ++i) { printf(" %.17g", (double)p_map[i]); }
        for (size_t i = 0; i < 15; ++i) { printf(" %.17g", (double)p_uncertainty[i]); }
        printf("\n");
    }
    {
        rm_sht_analysis_u_args a;
        rm_sht_detail d = {0};
        double p_map[15] = {0};
        for (size_t i = 0; i < 15; ++i) p_map[i] = (double)((double)i / 7.0);
        a.map = (rm_sht_input_real){p_map, 15};
        double p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (double)(0.1);
        a.std_dev = (rm_sht_input_real){p_std_dev, 1};
        a.grid = (rm_sht_grid){0, 3, 5};
        a.top = 1;
        rm_sht_complex p_coefficients[3] = {0};
        a.coefficients = (rm_sht_output_complex){p_coefficients, 3};
        rm_sht_complexvariance p_variance[3] = {0};
        a.variance = (rm_sht_output_complexvariance){p_variance, 3};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_analysis_u(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("analysis_u");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_variance[i].re); printf(" %.17g", (double)p_variance[i].im); printf(" %.17g", (double)p_variance[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_wigner_d_args a;
        rm_sht_detail d = {0};
        a.l = 1;
        a.beta = 0.2;
        double p_out[9] = {0};
        a.out = (rm_sht_output_real){p_out, 9};
        int status = rm_sht_wigner_d(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("wigner_d");
        for (size_t i = 0; i < 9; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_rotate_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_output_complex){p_coefficients, 3};
        a.top = 1;
        a.alpha = 0.1;
        a.beta = 0.2;
        a.gamma = 0.3;
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_rotate(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("rotate");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_rotate_u_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_output_complex){p_coefficients, 3};
        double p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (double)(0.1);
        a.std_dev = (rm_sht_input_real){p_std_dev, 1};
        a.top = 1;
        a.alpha = 0.1;
        a.beta = 0.2;
        a.gamma = 0.3;
        rm_sht_complexvariance p_uncertainty[3] = {0};
        a.uncertainty = (rm_sht_output_complexvariance){p_uncertainty, 3};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_rotate_u(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("rotate_u");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_uncertainty[i].re); printf(" %.17g", (double)p_uncertainty[i].im); printf(" %.17g", (double)p_uncertainty[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_power_spectrum_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 3};
        a.top = 1;
        double p_out[2] = {0};
        a.out = (rm_sht_output_real){p_out, 2};
        int status = rm_sht_power_spectrum(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("power_spectrum");
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_power_spectrum_u_args a;
        rm_sht_detail d = {0};
        rm_sht_complex p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 3};
        double p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (double)(0.1);
        a.std_dev = (rm_sht_input_real){p_std_dev, 1};
        a.top = 1;
        double p_out[2] = {0};
        a.out = (rm_sht_output_real){p_out, 2};
        double p_uncertainty[2] = {0};
        a.uncertainty = (rm_sht_output_real){p_uncertainty, 2};
        double p_noise_bias[2] = {0};
        a.noise_bias = (rm_sht_output_real){p_noise_bias, 2};
        int status = rm_sht_power_spectrum_u(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("power_spectrum_u");
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_out[i]); }
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_uncertainty[i]); }
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_noise_bias[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_column_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        a.m = 0;
        a.theta = 0.5;
        double p_out[3] = {0};
        a.out = (rm_sht_output_real){p_out, 3};
        int status = rm_sht_spin_column(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_column");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_value_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        a.m = 0;
        a.degree = 2;
        a.theta = 0.5;
        double p_out[1] = {0};
        a.out = (rm_sht_output_real){p_out, 1};
        int status = rm_sht_spin_value(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_value");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_equal_area_rings_args a;
        rm_sht_detail d = {0};
        a.n_side = 1;
        double p_out[9] = {0};
        a.out = (rm_sht_output_real){p_out, 9};
        int status = rm_sht_equal_area_rings(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("equal_area_rings");
        for (size_t i = 0; i < 9; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_scratch_len_args a;
        rm_sht_detail d = {0};
        a.top = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_spin_scratch_len(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_scratch_len");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_equal_area_pixels_args a;
        rm_sht_detail d = {0};
        a.n_side = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_equal_area_pixels(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("equal_area_pixels");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_coefficient_index_args a;
        rm_sht_detail d = {0};
        a.top = 1;
        a.l = 1;
        a.m = 0;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_spin_coefficient_index(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_coefficient_index");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_synthesis_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex p_coefficients[4] = {0};
        for (size_t i = 0; i < 4; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(-(double)i / 3.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 4};
        a.top = 1;
        a.n_side = 1;
        rm_sht_complex p_map[12] = {0};
        a.map = (rm_sht_output_complex){p_map, 12};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_spin_synthesis(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_synthesis");
        for (size_t i = 0; i < 12; ++i) { printf(" %.17g", (double)p_map[i].re); printf(" %.17g", (double)p_map[i].im); }
        printf("\n");
    }
    {
        rm_sht_spin_analysis_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex p_map[12] = {0};
        for (size_t i = 0; i < 12; ++i) { p_map[i].re = (double)((double)i / 7.0); p_map[i].im = (double)(-(double)i / 11.0); }
        a.map = (rm_sht_input_complex){p_map, 12};
        a.n_side = 1;
        a.top = 1;
        rm_sht_complex p_coefficients[4] = {0};
        a.coefficients = (rm_sht_output_complex){p_coefficients, 4};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_spin_analysis(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_analysis");
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_spin_analysis_refined_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex p_map[12] = {0};
        for (size_t i = 0; i < 12; ++i) { p_map[i].re = (double)((double)i / 7.0); p_map[i].im = (double)(-(double)i / 11.0); }
        a.map = (rm_sht_input_complex){p_map, 12};
        a.n_side = 1;
        a.top = 1;
        a.iterations = 2;
        rm_sht_complex p_coefficients[4] = {0};
        a.coefficients = (rm_sht_output_complex){p_coefficients, 4};
        rm_sht_complex p_residual[12] = {0};
        a.residual = (rm_sht_output_complex){p_residual, 12};
        rm_sht_complex p_delta[4] = {0};
        a.delta = (rm_sht_output_complex){p_delta, 4};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_spin_analysis_refined(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_analysis_refined");
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_spin_synthesis_u_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex p_coefficients[4] = {0};
        for (size_t i = 0; i < 4; ++i) { p_coefficients[i].re = (double)((double)i + 1.0); p_coefficients[i].im = (double)(-(double)i / 3.0); }
        a.coefficients = (rm_sht_input_complex){p_coefficients, 4};
        double p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (double)(0.1);
        a.std_dev = (rm_sht_input_real){p_std_dev, 1};
        a.top = 1;
        a.n_side = 1;
        rm_sht_complex p_map[12] = {0};
        a.map = (rm_sht_output_complex){p_map, 12};
        rm_sht_complexvariance p_variance[12] = {0};
        a.variance = (rm_sht_output_complexvariance){p_variance, 12};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_spin_synthesis_u(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_synthesis_u");
        for (size_t i = 0; i < 12; ++i) { printf(" %.17g", (double)p_map[i].re); printf(" %.17g", (double)p_map[i].im); }
        for (size_t i = 0; i < 12; ++i) { printf(" %.17g", (double)p_variance[i].re); printf(" %.17g", (double)p_variance[i].im); printf(" %.17g", (double)p_variance[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_spin_analysis_u_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex p_map[12] = {0};
        for (size_t i = 0; i < 12; ++i) { p_map[i].re = (double)((double)i / 7.0); p_map[i].im = (double)(-(double)i / 11.0); }
        a.map = (rm_sht_input_complex){p_map, 12};
        double p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (double)(0.1);
        a.std_dev = (rm_sht_input_real){p_std_dev, 1};
        a.n_side = 1;
        a.top = 1;
        rm_sht_complex p_coefficients[4] = {0};
        a.coefficients = (rm_sht_output_complex){p_coefficients, 4};
        rm_sht_complexvariance p_variance[4] = {0};
        a.variance = (rm_sht_output_complexvariance){p_variance, 4};
        double p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real){p_scratch, 1000};
        int status = rm_sht_spin_analysis_u(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_analysis_u");
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_variance[i].re); printf(" %.17g", (double)p_variance[i].im); printf(" %.17g", (double)p_variance[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_polar_args a;
        rm_sht_detail d = {0};
        a.value = (rm_sht_complex){3.0, 4.0};
        a.variance = (rm_sht_complexvariance){0.1, 0.2, 0.01};
        rm_sht_polar_result p_out[1] = {0};
        a.out = (rm_sht_output_polar){p_out, 1};
        int status = rm_sht_polar(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("polar");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i].amplitude); printf(" %.17g", (double)p_out[i].amplitude_std_dev); printf(" %.17g", (double)p_out[i].phase); printf(" %.17g", (double)p_out[i].phase_std_dev); }
        printf("\n");
    }
    {
        rm_sht_grid_scratch_len_args a;
        rm_sht_detail d = {0};
        a.grid = (rm_sht_grid){0, 3, 5};
        a.top = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_grid_scratch_len(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("grid_scratch_len");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_gauss_legendre_rings_f32_args a;
        rm_sht_detail d = {0};
        float p_cosines[3] = {0};
        a.cosines = (rm_sht_output_real_f32){p_cosines, 3};
        float p_weights[3] = {0};
        a.weights = (rm_sht_output_real_f32){p_weights, 3};
        int status = rm_sht_gauss_legendre_rings_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("gauss_legendre_rings_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_cosines[i]); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_weights[i]); }
        printf("\n");
    }
    {
        rm_sht_legendre_column_f32_args a;
        rm_sht_detail d = {0};
        a.m = 1;
        a.cosine = 0.3;
        float p_out[3] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 3};
        int status = rm_sht_legendre_column_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("legendre_column_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_legendre_value_f32_args a;
        rm_sht_detail d = {0};
        a.m = 1;
        a.degree = 2;
        a.x = 0.3;
        float p_out[1] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 1};
        int status = rm_sht_legendre_value_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("legendre_value_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_ring_weights_f32_args a;
        rm_sht_detail d = {0};
        a.rings = (rm_sht_grid){0, 3, 5};
        float p_cosines[3] = {0};
        a.cosines = (rm_sht_output_real_f32){p_cosines, 3};
        float p_weights[3] = {0};
        a.weights = (rm_sht_output_real_f32){p_weights, 3};
        int status = rm_sht_ring_weights_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("ring_weights_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_cosines[i]); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_weights[i]); }
        printf("\n");
    }
    {
        rm_sht_coefficient_index_f32_args a;
        rm_sht_detail d = {0};
        a.top = 1;
        a.l = 1;
        a.m = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_coefficient_index_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("coefficient_index_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_synthesis_at_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 3};
        a.top = 1;
        a.longitude = 0.4;
        a.cosine = 0.3;
        float p_out[1] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 1};
        int status = rm_sht_synthesis_at_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("synthesis_at_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_synthesis_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 3};
        a.top = 1;
        a.grid = (rm_sht_grid){0, 3, 5};
        float p_map[15] = {0};
        a.map = (rm_sht_output_real_f32){p_map, 15};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_synthesis_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("synthesis_f32");
        for (size_t i = 0; i < 15; ++i) { printf(" %.17g", (double)p_map[i]); }
        printf("\n");
    }
    {
        rm_sht_analysis_f32_args a;
        rm_sht_detail d = {0};
        float p_map[15] = {0};
        for (size_t i = 0; i < 15; ++i) p_map[i] = (float)((double)i / 7.0);
        a.map = (rm_sht_input_real_f32){p_map, 15};
        a.grid = (rm_sht_grid){0, 3, 5};
        a.top = 1;
        rm_sht_complex_f32 p_coefficients[3] = {0};
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 3};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_analysis_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("analysis_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_synthesis_u_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 3};
        float p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (float)(0.1);
        a.std_dev = (rm_sht_input_real_f32){p_std_dev, 1};
        a.top = 1;
        a.grid = (rm_sht_grid){0, 3, 5};
        float p_map[15] = {0};
        a.map = (rm_sht_output_real_f32){p_map, 15};
        float p_uncertainty[15] = {0};
        a.uncertainty = (rm_sht_output_real_f32){p_uncertainty, 15};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_synthesis_u_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("synthesis_u_f32");
        for (size_t i = 0; i < 15; ++i) { printf(" %.17g", (double)p_map[i]); }
        for (size_t i = 0; i < 15; ++i) { printf(" %.17g", (double)p_uncertainty[i]); }
        printf("\n");
    }
    {
        rm_sht_analysis_u_f32_args a;
        rm_sht_detail d = {0};
        float p_map[15] = {0};
        for (size_t i = 0; i < 15; ++i) p_map[i] = (float)((double)i / 7.0);
        a.map = (rm_sht_input_real_f32){p_map, 15};
        float p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (float)(0.1);
        a.std_dev = (rm_sht_input_real_f32){p_std_dev, 1};
        a.grid = (rm_sht_grid){0, 3, 5};
        a.top = 1;
        rm_sht_complex_f32 p_coefficients[3] = {0};
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 3};
        rm_sht_complexvariance_f32 p_variance[3] = {0};
        a.variance = (rm_sht_output_complexvariance_f32){p_variance, 3};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_analysis_u_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("analysis_u_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_variance[i].re); printf(" %.17g", (double)p_variance[i].im); printf(" %.17g", (double)p_variance[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_wigner_d_f32_args a;
        rm_sht_detail d = {0};
        a.l = 1;
        a.beta = 0.2;
        float p_out[9] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 9};
        int status = rm_sht_wigner_d_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("wigner_d_f32");
        for (size_t i = 0; i < 9; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_rotate_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 3};
        a.top = 1;
        a.alpha = 0.1;
        a.beta = 0.2;
        a.gamma = 0.3;
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_rotate_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("rotate_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_rotate_u_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 3};
        float p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (float)(0.1);
        a.std_dev = (rm_sht_input_real_f32){p_std_dev, 1};
        a.top = 1;
        a.alpha = 0.1;
        a.beta = 0.2;
        a.gamma = 0.3;
        rm_sht_complexvariance_f32 p_uncertainty[3] = {0};
        a.uncertainty = (rm_sht_output_complexvariance_f32){p_uncertainty, 3};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_rotate_u_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("rotate_u_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_uncertainty[i].re); printf(" %.17g", (double)p_uncertainty[i].im); printf(" %.17g", (double)p_uncertainty[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_power_spectrum_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 3};
        a.top = 1;
        float p_out[2] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 2};
        int status = rm_sht_power_spectrum_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("power_spectrum_f32");
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_power_spectrum_u_f32_args a;
        rm_sht_detail d = {0};
        rm_sht_complex_f32 p_coefficients[3] = {0};
        for (size_t i = 0; i < 3; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(i == 2 ? -0.5 : 0.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 3};
        float p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (float)(0.1);
        a.std_dev = (rm_sht_input_real_f32){p_std_dev, 1};
        a.top = 1;
        float p_out[2] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 2};
        float p_uncertainty[2] = {0};
        a.uncertainty = (rm_sht_output_real_f32){p_uncertainty, 2};
        float p_noise_bias[2] = {0};
        a.noise_bias = (rm_sht_output_real_f32){p_noise_bias, 2};
        int status = rm_sht_power_spectrum_u_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("power_spectrum_u_f32");
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_out[i]); }
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_uncertainty[i]); }
        for (size_t i = 0; i < 2; ++i) { printf(" %.17g", (double)p_noise_bias[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_column_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        a.m = 0;
        a.theta = 0.5;
        float p_out[3] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 3};
        int status = rm_sht_spin_column_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_column_f32");
        for (size_t i = 0; i < 3; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_value_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        a.m = 0;
        a.degree = 2;
        a.theta = 0.5;
        float p_out[1] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 1};
        int status = rm_sht_spin_value_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_value_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_equal_area_rings_f32_args a;
        rm_sht_detail d = {0};
        a.n_side = 1;
        float p_out[9] = {0};
        a.out = (rm_sht_output_real_f32){p_out, 9};
        int status = rm_sht_equal_area_rings_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("equal_area_rings_f32");
        for (size_t i = 0; i < 9; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_scratch_len_f32_args a;
        rm_sht_detail d = {0};
        a.top = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_spin_scratch_len_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_scratch_len_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_equal_area_pixels_f32_args a;
        rm_sht_detail d = {0};
        a.n_side = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_equal_area_pixels_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("equal_area_pixels_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_coefficient_index_f32_args a;
        rm_sht_detail d = {0};
        a.top = 1;
        a.l = 1;
        a.m = 0;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_spin_coefficient_index_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_coefficient_index_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    {
        rm_sht_spin_synthesis_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex_f32 p_coefficients[4] = {0};
        for (size_t i = 0; i < 4; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(-(double)i / 3.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 4};
        a.top = 1;
        a.n_side = 1;
        rm_sht_complex_f32 p_map[12] = {0};
        a.map = (rm_sht_output_complex_f32){p_map, 12};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_spin_synthesis_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_synthesis_f32");
        for (size_t i = 0; i < 12; ++i) { printf(" %.17g", (double)p_map[i].re); printf(" %.17g", (double)p_map[i].im); }
        printf("\n");
    }
    {
        rm_sht_spin_analysis_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex_f32 p_map[12] = {0};
        for (size_t i = 0; i < 12; ++i) { p_map[i].re = (float)((double)i / 7.0); p_map[i].im = (float)(-(double)i / 11.0); }
        a.map = (rm_sht_input_complex_f32){p_map, 12};
        a.n_side = 1;
        a.top = 1;
        rm_sht_complex_f32 p_coefficients[4] = {0};
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 4};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_spin_analysis_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_analysis_f32");
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_spin_analysis_refined_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex_f32 p_map[12] = {0};
        for (size_t i = 0; i < 12; ++i) { p_map[i].re = (float)((double)i / 7.0); p_map[i].im = (float)(-(double)i / 11.0); }
        a.map = (rm_sht_input_complex_f32){p_map, 12};
        a.n_side = 1;
        a.top = 1;
        a.iterations = 2;
        rm_sht_complex_f32 p_coefficients[4] = {0};
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 4};
        rm_sht_complex_f32 p_residual[12] = {0};
        a.residual = (rm_sht_output_complex_f32){p_residual, 12};
        rm_sht_complex_f32 p_delta[4] = {0};
        a.delta = (rm_sht_output_complex_f32){p_delta, 4};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_spin_analysis_refined_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_analysis_refined_f32");
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        printf("\n");
    }
    {
        rm_sht_spin_synthesis_u_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex_f32 p_coefficients[4] = {0};
        for (size_t i = 0; i < 4; ++i) { p_coefficients[i].re = (float)((double)i + 1.0); p_coefficients[i].im = (float)(-(double)i / 3.0); }
        a.coefficients = (rm_sht_input_complex_f32){p_coefficients, 4};
        float p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (float)(0.1);
        a.std_dev = (rm_sht_input_real_f32){p_std_dev, 1};
        a.top = 1;
        a.n_side = 1;
        rm_sht_complex_f32 p_map[12] = {0};
        a.map = (rm_sht_output_complex_f32){p_map, 12};
        rm_sht_complexvariance_f32 p_variance[12] = {0};
        a.variance = (rm_sht_output_complexvariance_f32){p_variance, 12};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_spin_synthesis_u_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_synthesis_u_f32");
        for (size_t i = 0; i < 12; ++i) { printf(" %.17g", (double)p_map[i].re); printf(" %.17g", (double)p_map[i].im); }
        for (size_t i = 0; i < 12; ++i) { printf(" %.17g", (double)p_variance[i].re); printf(" %.17g", (double)p_variance[i].im); printf(" %.17g", (double)p_variance[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_spin_analysis_u_f32_args a;
        rm_sht_detail d = {0};
        a.spin = 0;
        rm_sht_complex_f32 p_map[12] = {0};
        for (size_t i = 0; i < 12; ++i) { p_map[i].re = (float)((double)i / 7.0); p_map[i].im = (float)(-(double)i / 11.0); }
        a.map = (rm_sht_input_complex_f32){p_map, 12};
        float p_std_dev[1] = {0};
        for (size_t i = 0; i < 1; ++i) p_std_dev[i] = (float)(0.1);
        a.std_dev = (rm_sht_input_real_f32){p_std_dev, 1};
        a.n_side = 1;
        a.top = 1;
        rm_sht_complex_f32 p_coefficients[4] = {0};
        a.coefficients = (rm_sht_output_complex_f32){p_coefficients, 4};
        rm_sht_complexvariance_f32 p_variance[4] = {0};
        a.variance = (rm_sht_output_complexvariance_f32){p_variance, 4};
        float p_scratch[1000] = {0};
        a.scratch = (rm_sht_output_real_f32){p_scratch, 1000};
        int status = rm_sht_spin_analysis_u_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("spin_analysis_u_f32");
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_coefficients[i].re); printf(" %.17g", (double)p_coefficients[i].im); }
        for (size_t i = 0; i < 4; ++i) { printf(" %.17g", (double)p_variance[i].re); printf(" %.17g", (double)p_variance[i].im); printf(" %.17g", (double)p_variance[i].covariance); }
        printf("\n");
    }
    {
        rm_sht_polar_f32_args a;
        rm_sht_detail d = {0};
        a.value = (rm_sht_complex_f32){3.0, 4.0};
        a.variance = (rm_sht_complexvariance_f32){0.1, 0.2, 0.01};
        rm_sht_polar_result_f32 p_out[1] = {0};
        a.out = (rm_sht_output_polar_f32){p_out, 1};
        int status = rm_sht_polar_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("polar_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i].amplitude); printf(" %.17g", (double)p_out[i].amplitude_std_dev); printf(" %.17g", (double)p_out[i].phase); printf(" %.17g", (double)p_out[i].phase_std_dev); }
        printf("\n");
    }
    {
        rm_sht_grid_scratch_len_f32_args a;
        rm_sht_detail d = {0};
        a.grid = (rm_sht_grid){0, 3, 5};
        a.top = 1;
        size_t p_out[1] = {0};
        a.out = (rm_sht_output_size){p_out, 1};
        int status = rm_sht_grid_scratch_len_f32(a, &d);
        if (status != RM_SHT_OK) return status;
        printf("grid_scratch_len_f32");
        for (size_t i = 0; i < 1; ++i) { printf(" %.17g", (double)p_out[i]); }
        printf("\n");
    }
    return 0;
}
