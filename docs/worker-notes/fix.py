import re
s=open('Cargo.lock').read()
s=re.sub(r'(name = "ricemath-sht(?:-capi|-wasm)?"\nversion = )"0\.0\.0"',r'\1"0.1.0"',s)
open('Cargo.lock','w').write(s)
c=open('CHANGELOG.md').read()
w="- Add Wigner 3j symbols, a fill of all third degrees by recurrence, Clebsch-Gordan and Gaunt coefficients for degrees through 1023 (Rust).\n"
c=c.replace(w,"",1).replace("## Unreleased\n\n","## Unreleased\n\n"+w+"\n## 0.1.0 - 2026-12-24\n\n",1)
open('CHANGELOG.md','w').write(c)
t=open('Cargo.toml').read()
t=t.replace('# Guard: refuses `cargo publish`. The owner removes it for the first publish of the name.\npublish = false\n','include = ["/src/**", "/tests/**", "/examples/**", "/README.md", "/LICENSE-MIT", "/LICENSE-APACHE", "/NOTICE", "/PROVENANCE.md", "/CHANGELOG.md", "/CITATION.cff", "/Cargo.toml"]\n')
open('Cargo.toml','w').write(t)
