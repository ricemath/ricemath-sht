# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Driscoll and Healy 1994, Schaeffer 2013 (the paper), Gorski et al. 2005 (the paper), Goldberg et al. 1967, as recalled (`read: none`). FastTransforms.jl (MIT) may be read. scipy.special: documentation.

`read: none` means that no text of the source was read for the seed.

## Not permitted

SHTns (CeCILL), libsharp, HEALPix, healpy, ducc0 and NFFT3 (GPL): do not read, run or copy them. Compare only with numbers that their papers print.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| numpy | BSD-3-Clause | called by the fixture generator |

## Copied files

| File | Source | Commit | Licence | Use |
|---|---|---|---|---|
| .github/workflows/c-release.yml | ricemath/ricemath-roots c-release.yml | 15fc77b485c44db343662499f8178473234f911f | MIT OR Apache-2.0 | C archive workflow; library names changed, two Windows and checksum changes |
