I will check the existing C API against the task criteria.
I will read the plan and source rules before code changes.
I will add focused tests for gaps, then fix the C boundary as needed.
I will run the project gate and record its result.
The base has no C wrapper. The first boundary test failed with no manifest; it now passes with the new workspace member and exports.
The exports use argument structs so pointer and length pairs remain explicit without long function argument lists.
Next I will check lint errors, generate the header, and add bitwise replay tests.
