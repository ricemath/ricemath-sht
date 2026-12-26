Plan: tools/check_pages.py exists; add user-page checks (mark, Languages line, footer, release notes) to it.
Then mark each language page with a script: Languages line, footer, Release notes.
README.md gets Install, Quick start, Functions, Release notes. New go/README.md, docs/pages/under-construction.md.
Test in tests/user_pages.rs (quick start + footer failure).
attempt: pages marked, check_pages extended, tests pass; running gate
