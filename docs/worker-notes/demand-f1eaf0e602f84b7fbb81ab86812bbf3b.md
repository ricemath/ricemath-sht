# Worker Notes: SHT-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE

Goal: Make install texts in user-facing pages true both before and after package publication, add `<Authors>Kevin J. Rice</Authors>` to C# project file if applicable, and add a gate check failing when a user page says "not on", "not yet on", or "not in" with NuGet, Maven Central, npm, CPAN, PyPI, or crates.io.
Plan:
1. Search for "not on", "not yet on", "not in" and registry names in docs/, README.md, and language folders.
2. Check Cargo.toml version and C# csproj.
3. Update affected pages/generators, add gate check and test, and run focused checks.
