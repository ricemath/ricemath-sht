# Methods: rings

## ring_weights

What it calculates: colatitude cosines `z_j` and weights `w_j` of a complete ring grid, north to south, for one of four families. The weights integrate polynomials in the cosine through degree `n - 1`; their sum is 2.

Steps the code does: Clenshaw-Curtis has angles `pi j/(n-1)` (both poles; at least 2 rings); Fejer has `pi (j + 1/2)/n` (no pole); Driscoll-Healy has `pi j/n` (north pole only), and an odd count uses the interpolatory rule on the same nodes; Gauss-Legendre calls `gauss_legendre_rings` and integrates through degree `2n - 1`. The weights are cosine sums, computed in `f64` for both float types with O(n^2) work and no allocation. Errors: `InvalidInput` names `rings` (count outside 1 to 65535, or below 2 for Clenshaw-Curtis); `Length` names `cosines` or `weights`; both buffers are unchanged on an error. Source: Driscoll and Healy 1994 is named in PROVENANCE.md but was not read (`read: none`, locator missing); the entry is an open gap.
