#include "ricemath_sht.h"
#include <stdio.h>

int main(void)
{
    size_t result = 0;
    const rm_sht_coefficient_index_args args = { 2, 2, 1, { &result, 1 } };
    if (rm_sht_coefficient_index(args, NULL) != RM_SHT_OK) {
        return 1;
    }
    (void)printf("index=%zu\n", result);
    return 0;
}
