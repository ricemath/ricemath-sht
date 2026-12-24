# First release: steps of the owner

Do the steps in this order. The workflows never run by themselves before you push a tag.
`publish = false` stays in the Cargo files of `capi/` and `wasm/`. The root crate has no such guard.
No registry token is stored in the repository. Each workflow uses trusted publishing, except CPAN.

## 1. crates.io

- Tag: `v<version>`, where `<version>` is the version in `Cargo.toml`.
- Before the tag: on crates.io, add a trusted publisher for the crate `ricemath-sht`
  (workflow `release.yml`, environment `crates-io`). Create the GitHub environment `crates-io`.
- Start: push the tag. `check` runs the tests and `cargo package`; `publish-crate` publishes.
  A manual start runs `check` only.
- Check: `curl -s https://index.crates.io/ri/ce/ricemath-sht` shows the version, and
  `cargo add ricemath-sht@<version>` works in a new project.

## 2. npm

- Tag: `npm-v<version>`, where `<version>` is the version in `wasm/js/package.json`.
- Before the tag: on npmjs.com, add a trusted publisher for `@ricemath/sht`
  (workflow `npm.yml`, environment `npm`). Create the GitHub environment `npm`.
- Start: a manual start of `npm.yml` is a dry run. Push the tag to publish.
- Check: `npm view @ricemath/sht version`, then install it in a new folder and call `initSync`.

## 3. CPAN

- Tag: `perl-v<version>`, where `<version>` is the version in `perl/lib/Math/RiceMath/Sht.pm`.
- Before the tag: create the GitHub environment `cpan` and add the secrets `PAUSE_USER` and
  `PAUSE_PASSWORD` to it. CPAN has no trusted publishing.
- Start: a manual start of `cpan.yml` builds and tests only. Push the tag to upload.
- Check: `https://metacpan.org/release/Math-RiceMath-Sht` shows the version, and
  `cpanm Math::RiceMath::Sht` installs it.

## 4. Go

- Tag: `go/v<version>`, because the module is in the folder `go/`.
- Before the tag: the module path is `ricemath.com/sht`. The web server of `ricemath.com` must answer
  `https://ricemath.com/sht?go-get=1` with a `go-import` meta tag that names this repository and its
  `go/` folder.
- Start: push the tag. No workflow is needed.
- Check: `GOPROXY=https://proxy.golang.org go list -m ricemath.com/sht@v<version>`, then open
  `https://pkg.go.dev/ricemath.com/sht` and check that the licence is shown.
