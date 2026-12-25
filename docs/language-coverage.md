# Language coverage

Each language folder has each function of the C header `capi/include/ricemath_sht.h`,
except the entries in this table. `tools/check_language_functions.py` reads the header and
the source of each folder, and `tools/gate.sh` runs it. It fails when a function is absent
and has no entry, when a reason is "not written yet", and when an entry is not necessary.
An entry for a function also covers its `_f32` form.

Functions that a user does not call (status text, error kind, work length, struct size) are
not counted. The list is in the tool.

| Language | Function | Other name or reason |
| --- | --- | --- |
| ada | analysis | The crate has the complex spin-field transform only: `Spin.Spin_Analysis` with Spin 0 |
| ada | analysis_u | The crate has the complex spin-field transform only: `Spin.Spin_Analysis_U` with Spin 0 |
| ada | synthesis | The crate has the complex spin-field transform only: `Spin.Spin_Synthesis` with Spin 0 |
| ada | synthesis_u | The crate has the complex spin-field transform only: `Spin.Spin_Synthesis_U` with Spin 0 |
| ada | synthesis_at | The crate has no single-point evaluation of a real field: use `Legendre.Value` and sum |
| ada | coefficient_index | The crate has the index of the complex spin field only: `Spin.Spin_Coefficient_Index` |
