# Methods: uncertainty of binned spectra

## bin_spectrum_u

The inputs are independent measured spectrum values. Bin edges are exact integers.
A bin of `n` values has mean `y = sum(c_i) / n`.
Each derivative `dy/dc_i` is `1 / n` inside the bin and zero outside it.
The first-order rule for independent inputs gives `s_y^2 = sum(s_i^2) / n^2`.
The map is linear, so this variance rule is exact.
Bins do not overlap. Their results remain independent.

The value sum uses the same order and `f64` operations as `bin_spectrum`.
Let `h` be the largest input deviation in a bin.
If `h` is zero, the result deviation is zero.
Otherwise compute the norm of `s_i / h` with repeated `hypot`.
Divide this norm by `n`, then multiply by `h`.
The caller supplies the output slice. There is no allocation.
Values and deviations have the spectrum unit.
Invalid edges, non-finite values and a wrong output length give an error before any write.
The measured type rejects negative and non-finite standard deviations.

Precision: the value is the plain result, bit for bit.
Scaling by the largest deviation avoids overflow from squares and intermediate norms.
The final scale factor also preserves small representable results.
The derivative test uses the exact norm of `[3, 4]` and `[12, 5]`, divided by two.
