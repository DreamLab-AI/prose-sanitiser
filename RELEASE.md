# Releasing prose-sanitiser

Two separate steps: tag the release so GitHub Actions builds and attaches prebuilt
binaries, then publish the crates to crates.io (manual, credentialled). A tag's
build can be repeated; a published version cannot be replaced, so it comes last.

---

## 1. Tagging

All workspace crates share one version. First give the version's section in
`CHANGELOG.md` its date, merge to `main` and wait for CI to pass on that commit.
Then tag that commit:

```sh
# prose-sanitiser:
git tag -a v0.1.0 -m "prose-sanitiser v0.1.0"
git push origin v0.1.0
```

Publish the crates only when all four builds have passed and the eight files are
checked. If a build fails for a passing reason, run it again. If it needs a code
change, nothing is on crates.io and there is no GitHub Release yet: delete the tag
here and on GitHub, fix, and start again, or take the next version number if anyone
may have used the tag.

---

## 2. Prebuilt binaries (GitHub Actions)

This repository carries `.github/workflows/release.yml`. Pushing a `v*` tag
triggers the workflow automatically. It can also be re-run manually via
`workflow_dispatch` with an existing tag, but not for tags up to v0.1.7: they have
no third-party notices, so the packaging step fails.

### What the workflow does

1. **Build** on a four-target matrix, each on a native runner (no
   cross-compilation):

   | Target | Runner |
   |:-------|:-------|
   | `x86_64-unknown-linux-musl` | `ubuntu-24.04` |
   | `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` |
   | `x86_64-apple-darwin` | `macos-15-intel` |
   | `aarch64-apple-darwin` | `macos-15` |

   Linux builds link against musl for fully static binaries.

2. **Package** each target's binaries (stripped), `LICENSE-MIT`,
   `LICENSE-APACHE`, the third-party licences (`LICENSE-watermarks-remover`,
   `LICENSE-claudish-to-english`, `LICENSE-VarCon`), `NOTICE`, `README.md` and the
   output of `release/notices.sh` into a tar.gz archive, with a `.sha256`
   companion:
   - `prose-sanitiser-v0.1.0-x86_64-unknown-linux-musl.tar.gz`
   - `prose-sanitiser-v0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256`
   - (and three more targets)

   `release/notices.sh` writes the licence texts of the linked crates, the Rust
   standard library and, on Linux, musl and libunwind. It stops the build if a
   linked crate has no licence text. For a crate whose package has none, copy the
   file from the crate's own repository at the released commit into
   `release/licences/<name>-<version>/` and record it in
   `release/licences/SOURCES`.

3. **Smoke-test** every binary with `--help` before uploading.

4. **Create a GitHub Release** (or update an existing one) with all eight
   artefacts attached. Release notes are extracted from `CHANGELOG.md` when a
   matching `## [version]` section exists.

### prose-sanitiser artefact contents

Each archive contains 12 binaries:

`sanitise`, `inspect-text`, `clean-text`, `inspect-image`, `clean-image`,
`inspect-file`, `clean-file`, `audit-dir`, `audit-website`, `rewrite-text`,
`slop-scan`, `slop-detect`


### CI workflow

This repository also carries `.github/workflows/ci.yml`, which runs on every
push to `main` and every PR:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked` (warnings are errors)
- `cargo test --workspace --locked`
- `cargo doc --workspace --no-deps --locked` (warnings are errors)
- `cargo deny check licenses advisories bans sources` (supply-chain gate)

Only first-party GitHub actions are used (`actions/checkout`,
`actions/upload-artifact`, `actions/download-artifact`). No third-party release
actions; the `gh` CLI on the runner creates the release.

---

## 3. crates.io publish order (prose-sanitiser)

Seven workspace crates, six published. Path dependencies mean each must land on
crates.io before the next can resolve its version. Publish in this order:

1. `prose-sanitiser-core`
2. `prose-sanitiser-unicode` (depends on core)
3. `prose-sanitiser-uk` (depends on core)
4. `prose-sanitiser-slop` (depends on core, uk)
5. `prose-sanitiser-media` (depends on core, unicode)
6. `prose-sanitiser` (the cli crate; depends on core, unicode, uk, slop, media)

`prose-sanitiser-server` is **not published** to crates.io in the first release.
It is an internal HTTP service with no outside consumers.

### Pre-publish checks

Run these before tagging.

```sh
# From the workspace root:

# Dry-run every published crate, each against the others in this tree:
cargo publish --workspace --dry-run --locked

# Full test suite:
cargo test --workspace --locked

# Docs (must build without warnings):
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

# Clippy:
cargo clippy --workspace --all-targets --locked -- -D warnings

# Format:
cargo fmt --all --check

# Licence texts of everything the binaries link, for a target that is installed
# (needs the rust-src component):
bash release/notices.sh x86_64-unknown-linux-musl "$(mktemp -d)"
```

### Publish

Credentials live at `$CARGO_HOME/credentials.toml`. Between each step, wait for
the crates.io index to update (typically 30 to 90 seconds) before publishing the
next crate.

```sh
cargo publish --locked -p prose-sanitiser-core
# wait ~60s
cargo publish --locked -p prose-sanitiser-unicode
cargo publish --locked -p prose-sanitiser-uk
cargo publish --locked -p prose-sanitiser-slop
cargo publish --locked -p prose-sanitiser-media
cargo publish --locked -p prose-sanitiser
```

---

## Checklist summary

1. All tests pass, clippy clean, docs build without warnings, `cargo deny` clean
2. `cargo publish --workspace --dry-run --locked`, and `release/notices.sh` runs clean
3. Tag the release commit and push the tag
4. GitHub Actions builds four platform archives and attaches them to a Release
5. Verify the GitHub Release page has all eight artefacts (four `.tar.gz` + four `.sha256`), and that each archive holds its licence files
6. `cargo publish --locked` for each crate in order, waiting for the index between each
