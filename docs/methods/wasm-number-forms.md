# JavaScript number forms

## Single precision

The generated `F32` form uses the existing JavaScript binding.
It applies `Math.fround` to each real input before the call.
It applies the same operation to each real result after the call.
Real output buffers are `Float32Array` values.
Counts, degrees, grid fields, and integer buffer inputs keep their present types.
The library uses its existing buffers and does not add a library allocation.
This is an input and output conversion rule. The computation uses the plain form.

## Integer and ratio inputs

The generated `Ratio` form converts each scalar real input to `number`.
An input is a `bigint` or an object with `bigint` fields `num` and `den`.
Each part must fit a signed 64-bit integer. The denominator must be nonzero.
An integral quotient must be exactly representable as a `number`.
Otherwise the form throws `ShtError` before the plain call.

For a nonintegral quotient, the conversion uses integer arithmetic.
It finds the binary exponent of the absolute quotient.
It divides the scaled numerator by the denominator to obtain 53 significant bits.
It compares twice the remainder with the denominator.
It rounds upward when the remainder is above half, or at half when the last bit is odd.
It then applies the binary scale and sign. This gives one rounding to nearest, with ties to even.
The bounds on the input parts keep each nonzero quotient in the normal range of `number`.
This conversion is derived from integer division and the binary place values.

Real buffers retain their existing `number` elements.
They are copied by the existing JavaScript binding, with no new allocation in the Rust library.
The shared register has only rounded ratio forms at present.
An exact-result row makes generation fail until an exact-result adapter is supplied.

## Generation and checks

`tools/gen_wasm_number_forms.py` reads `docs/number-forms.tsv`.
It uses the existing declarations and ABI field kinds to write each wrapper and declaration.
A dash in the register prevents that form from being emitted.
`--check` compares both generated files with the current register.
`wasm/tests/number_forms.mjs` checks every emitted form, each example, and conversion errors.
