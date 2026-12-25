# Bibliography

Written by `tools/bibliography.py` from `docs/bibliography/works.toml` and `functions.toml`. Do not edit. The register proves publication data, not that a work was read: the read state of each work is below, in plain words.

## goldberg1967

Goldberg, J. N., Macfarlane, A. J., Newman, E. T., Rohrlich, F., et al. (1967). Spin-s Spherical Harmonics and ð. Journal of Mathematical Physics 8 2155-2161
- Checked: Crossref register, 2026-12-25.
- DOI: https://doi.org/10.1063/1.1705135
- Read state: nobody has read this work for this library.
- Functions that cite it: `wigner_d`, `rotate`, `spin_value`.

## gorski2005

Gorski, K. M., Hivon, E., Banday, A. J., Wandelt, B. D., et al. (2005). HEALPix: A Framework for High-Resolution Discretization and Fast Analysis of Data Distributed on the Sphere. The Astrophysical Journal 622 759-771
- Checked: Crossref register, 2026-12-25.
- DOI: https://doi.org/10.1086/427976
- Read state: nobody has read this work for this library.
- Functions that cite it: `equal_area_rings`, `equal_area_pixels`.

## driscoll1994

Driscoll, J. R., Healy, D. M. (1994). Computing Fourier Transforms and Convolutions on the 2-Sphere. Advances in Applied Mathematics 15 202-250
- Checked: Crossref register, 2026-12-25.
- DOI: https://doi.org/10.1006/aama.1994.1008
- Read state: nobody has read this work for this library.
- Functions that cite it: `ring_weights`, `synthesis`, `analysis`.

## schaeffer2013

Schaeffer, N. (2013). Efficient spherical harmonic transforms aimed at pseudospectral numerical simulations. Geochemistry, Geophysics, Geosystems 14 751-758
- Checked: Crossref register, 2026-12-25.
- DOI: https://doi.org/10.1002/ggge.20071
- Read state: nobody has read this work for this library.
- Functions that cite it: `legendre_column`, `synthesis_at`, `synthesis`, `analysis`.

## Gaps

33 of 57 public functions are listed in `docs/missing-citations.txt`. Each gap stays visible until it is closed.

- `legendre_column`: recurrence and exponent scaling described, but no source was read; the named paper (Schaeffer 2013) was not read
- `legendre_value`: same method as `legendre_column`, which is open
- `mask_coupling`: formula stated in the module doc; the full derivation and a read source are missing
- `decouple`: Gauss-Jordan solve; no source is named in the code
- `decouple_u`: same method as `decouple`, which is open
- `apodised_cap_spectrum`: quadrature on the two pieces of the mask; no source is named in the code
- `gauss_legendre_rings`: Newton iteration on the Legendre polynomial; no source is named in the code
- `ring_weights`: quadrature weights; Driscoll and Healy 1994 is named but not read
- `wigner_d`: Goldberg 1967 is named but not read; the recurrence is not derived
- `rotate`: Goldberg 1967 is named but not read; the rotation law is not derived
- `rotate_u`: same method as `rotate`, which is open
- `spin_value`: Goldberg 1967 is named but not read; the function is not derived
- `spin_column`: same method as `spin_value`, which is open
- `equal_area_rings`: Gorski et al. 2005 is named but not read
- `spin_synthesis`: sum over the harmonics; no source is named; the grid is from a paper that was not read
- `spin_analysis`: equal-weight sum; no source is named in the code
- `spin_analysis_refined`: iteration on `spin_analysis`; no source is named in the code
- `spin_synthesis_u`: same method as `spin_synthesis`, which is open
- `spin_analysis_u`: same method as `spin_analysis`, which is open
- `synthesis_at`: Schaeffer 2013 is named but not read
- `synthesis`: Driscoll and Healy 1994 and Schaeffer 2013 are named but not read
- `analysis`: Driscoll and Healy 1994 and Schaeffer 2013 are named but not read
- `synthesis_u`: same method as `synthesis`, which is open
- `analysis_u`: same method as `analysis`, which is open
- `vector_synthesis`: calculus of the sphere stated in the module doc; no source was read and the identities are not derived
- `gradient_field`: same method as `vector_synthesis`, which is open
- `vector_analysis`: calculus of the sphere stated in the module doc; no source was read and the identities are not derived
- `divergence`: identities stated in the module doc; no source was read and they are not derived
- `vertical_curl`: identities stated in the module doc; no source was read and they are not derived
- `wigner_3j`: recurrence derived in no document; the module doc says no paper was read
- `wigner_3j_all`: same method as `wigner_3j`, which is open
- `clebsch_gordan`: textbook relation to the 3j symbol; no source was read
- `gaunt`: textbook relation to the 3j symbol; no source was read
