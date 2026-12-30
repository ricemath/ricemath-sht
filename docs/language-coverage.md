# Language coverage

Each language folder has each function of the C header `capi/include/ricemath_sht.h`.
A function that a language does not have has a row in the table below, with the reason.
The functions that are not written yet are in `tools/language_gaps.txt`. That list only
becomes shorter. `tools/check_language_functions.py` reads the header and the source of each
folder, and `tools/gate.sh` runs it. Helper functions (status text, error kind, struct size)
are not counted.

| language | function | reason |
| --- | --- | --- |
| ada | synthesis_at | The crate has no single-point evaluation of a real field: use `Legendre.Value` and sum |
| ada | legendre_column | The name is `Legendre.Column` |
| ada | legendre_value | The name is `Legendre.Value` |
| ada | grid_scratch_len | The crate allocates no caller buffer for a grid: the length is not needed |
| perl | grid_scratch_len | Perl owns its buffers: the caller never sizes a scratch area |
| excel | grid_scratch_len | A spreadsheet function gives no buffer to the caller: the length is not needed |
| excel | *_work_len | A spreadsheet function gives no buffer to the caller: the length is not needed |
