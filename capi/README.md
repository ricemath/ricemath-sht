# C library

See [the C API page](../docs/c-api.md) for calls and storage.

## Number types

The plain form uses `double`. The `_f32` form uses `float` for real inputs and results.
The `_ratio` form takes `rm_ratio { int64_t num; int64_t den; }` for each scalar real input.
A zero denominator is an input error. A negative denominator is valid.
The `_i64` form takes `int64_t` for those inputs. An `int32_t` enters it without loss.
Use `_i64` because C converts an `int64_t` to `double` without a message, even above 2^53.
Both forms reject integral inputs that `double` cannot hold exactly, including 2^53 + 1.
Errors leave result buffers unchanged.

The forms follow [the shared index](../docs/number-forms.tsv).
All ratio forms in this index are rounded forms. They round a nonintegral ratio once to `double`.
They return the plain result type, rather than an exact `rm_ratio` result.
There are no exact-result formulas in the present index.
Buffers and structures keep their double-precision element types in these forms.
They need no conversion buffer and no new allocation.
The `_f32` form cannot accept a value above the finite range of `float`.
An infinite input is checked by the same domain rule as the plain form.

The example below prints the output of one call for each form.

~~~c
#include "ricemath_sht.h"
#include <stdio.h>

int main(void)
{
    double plain = 0.0;
    float single = 0.0f;
    double ratio = 0.0;
    double integer = 0.0;
    rm_sht_legendre_value_args a = {0, 0, 0.0, {&plain, 1}};
    rm_sht_legendre_value_f32_args b = {0, 0, 0.0f, {&single, 1}};
    rm_sht_legendre_value_ratio_args c = {0, 0, {0, 1}, {&ratio, 1}};
    rm_sht_legendre_value_i64_args d = {0, 0, 0, {&integer, 1}};
    if (rm_sht_legendre_value(a, NULL) != RM_SHT_OK ||
        rm_sht_legendre_value_f32(b, NULL) != RM_SHT_OK ||
        rm_sht_legendre_value_ratio(c, NULL) != RM_SHT_OK ||
        rm_sht_legendre_value_i64(d, NULL) != RM_SHT_OK) {
        return 1;
    }
    (void)printf("plain=%.6f f32=%.6f ratio=%.6f i64=%.6f\n",
                 plain, (double)single, ratio, integer);
    return 0;
}
~~~

~~~text
plain=0.282095 f32=0.282095 ratio=0.282095 i64=0.282095
~~~

Ratio and integer forms are absent for the following groups.

- `legendre_column`, `mask_coupling`, `bin_matrix`, `bin_spectrum`, `decouple`,
  `apodised_cap_spectrum`, `wigner_d`, `rotate`, `spin_column`, `analysis`,
  `vector_synthesis`, and `gradient_field`: the shared index disables these forms.
  Their current buffer conversion tests do not meet the lint rules.
- `power_spectrum`, `spin_synthesis`, `spin_analysis`, `spin_analysis_refined`,
  `synthesis`, and `polar`: the shared index gives no exact input form for their complex structures.
- `wigner_3j`, `wigner_3j_all`, `clebsch_gordan`, and `gaunt`: inputs are already integers.
- Ring constructors, index functions, range functions, and work-length functions
  have no scalar real input to replace.

All listed native `f32` forms are present. A dash in the shared index creates no new form.
