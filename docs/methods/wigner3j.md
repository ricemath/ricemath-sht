# Methods: wigner3j

Degrees and orders are integers with no unit. All arithmetic is `f64`; the result is rounded to the float type of the call.

## wigner_3j

What it calculates: the symbol `(j1 j2 j3; m1 m2 m3)`. It is 0 for a forbidden combination (`m1 + m2 + m3 != 0`, or `j3` outside `|j1 - j2| ..= j1 + j2`). Steps the code does: the values of one family (`j1`, `j2`, `m1`, `m2` fixed, `m3 = -m1 - m2`) obey the three-term recurrence in `j3`: `j E(j+1) f(j+1) + F(j) f(j) + (j+1) E(j) f(j-1) = 0`, with `E(j)^2 = (j^2 - (j1-j2)^2)((j1+j2+1)^2 - j^2)(j^2 - m3^2)` and `F(j) = (2j+1)(-(j1(j1+1) - j2(j2+1)) m3 + j(j+1)(m2 - m1))`. The sweep runs up from the smallest `j3` and down from the largest, and the two runs join in the middle of the oscillating range; the recurrence is scaled by powers of ten so that no step overflows. The sum rule `sum (2 j3 + 1) f^2 = 1` fixes the size, and the value at the largest `j3` has the sign `(-1)^(j1 - j2 - m3)`. Range: `j1, j2 <= 1023`, `j3 <= 2046`, `|m| <= j` for each column; errors name `j1`, `j2`, `j3` or an order. Work O(j1 + j2) and about 16 kB of stack. The recurrence is derived from the definition in no document; the module doc says that no paper and no code was read. Open gap.

## wigner_3j_range

What it calculates: `(j3_min, count)` of one family: `j3_min = max(|j1 - j2|, |m1 + m2|)`, the largest `j3` is `j1 + j2`, and `count = j1 + j2 - j3_min + 1`; the count is 0 when `|m1 + m2| > j1 + j2`. Errors: `InvalidInput` names `j1`, `j2`, `m1` or `m2`. A definition from the triangle rule.

## clebsch_gordan

What it calculates: `<j1 m1 j2 m2 | j m> = (-1)^(j1 - j2 + m) sqrt(2j + 1) (j1 j2 j; m1 m2 -m)`, 0 for `m1 + m2 != m` or `j` outside `|j1 - j2| ..= j1 + j2`. Steps: one call of `wigner_3j` and the factor. Range: `j1, j2 <= 1023`, `j <= 2046`, `|m| <= j`. This relation is stated in the doc comment, not derived or cited; open gap.

## gaunt

What it calculates: the integral of `Y(l1,m1) Y(l2,m2) Y(l3,m3)` over the sphere, as `sqrt((2 l1 + 1)(2 l2 + 1)(2 l3 + 1)/(4 pi)) (l1 l2 l3; 0 0 0)(l1 l2 l3; m1 m2 m3)`; 0 when `m1 + m2 + m3 != 0`, when the triangle rule fails or when `l1 + l2 + l3` is odd. Steps: two calls of `wigner_3j`. Range: `l1, l2 <= 1023`, `l3 <= 2046`. The relation is stated in the doc comment, not derived or cited; open gap.
