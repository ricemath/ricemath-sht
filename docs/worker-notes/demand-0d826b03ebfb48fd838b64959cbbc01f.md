I will check the repository rules and current C number forms against the task.
I will add only the missing implementation, generated outputs, documentation, and focused tests.
I will run focused tests through mw-test and leave the whole gate to merge tests.
The index exists. C already has all f32 exports; ratio and integer exports are missing. I added the coverage test first and am generating checked scalar adapters over the unchanged C functions.
The generator now produces ratio and i64 adapters from the shared index, with buffer checks before conversion. Integral ratios reject lossy f64 conversion, including 2^53+1. I corrected the mw-test invocation to select a Rust test target rather than passing a path filter.
Added generated C-form example tests from the shared index and a Node entry point for focused Cargo tests through mw-test. Next I am checking edge cases and the other bindings' header-coverage exceptions.
The focused fixture and generated example tests passed. One edge expectation used an out-of-domain Legendre input and was corrected. Other language generators now omit C ratio/i64 exports with a separate-language-task reason; I am finishing coverage compatibility and lint checks.
Language-wide coverage now passes for 128 C functions across 13 languages. MATLAB and COBOL generators remain unchanged after explicit number-form exclusions. The number-type pages and executable examples are written; I am resolving final edge-test and lint details.
The edge test and documentation now use the library's normalized Legendre result. Focused tests include unchanged f32/f64 fixtures and executable C examples. I added per-parameter rejection checks and overlap/null checks for the new adapters.
The alias test exposed that a misaligned output can overlap detail storage before typed region validation succeeds. The new adapters now check raw byte ranges before selecting the report pointer, so they do not write error detail into overlapping storage.
