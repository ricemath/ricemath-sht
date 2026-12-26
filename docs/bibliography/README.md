# Register of sources and methods

Every public function shows where its method comes from and how it works inside. The statement must be true, so a gap stays visible until it is closed. `tools/bibliography.py` checks the files here and writes the pages that come from them.

Owner decision of 2026-12-25: use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. A paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, is not read or used. A formula traced to a free paper is "published in" that paper; the paper does not make the work public domain, and its text, tables and figures are not copied.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no". The register proves publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived (this repository derives it), definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form; `of` names the function with the section; no refs).
- `../methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` holds the names at the start; it only gets shorter.
- Written by `--write`: `works.bib`, `../pages/bibliography.md`, the `# References` part of each function's rustdoc, a `**Sources:**` line for each function in `../pages/functions.md`, and the count line of the README.

## When a function is complete

It is a definition or derived, with the definition or a full derivation from stated starting equations in its section; or another kind, with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list unless a full derivation makes it `derived`.

A new public function comes with its entry and its method section.

## Commands

- `python3 -I tools/bibliography.py --check`: fails, with the name and what to write, when a public function has no entry and is not in the gap list, a complete function is in the gap list, a gap name is not in `first-gaps.txt`, a name does not exist in `src/`, a ref names no work, `via` or a heading is missing, a direct or via ref has no locator, a spec citation says more than the register, or a written file differs from what `--write` gives.
- `python3 -I tools/bibliography.py --write`: writes the files above.
