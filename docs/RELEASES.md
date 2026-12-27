# Releases

**Status:** v0.2.1 is the release this tree cuts. `Cargo.toml` says 0.2.1 and
`CHANGELOG.md` carries the entry. The repository is
[`vecnode/ranger`](https://github.com/vecnode/ranger), and the release workflow is
[`.github/workflows/release.yml`](../.github/workflows/release.yml).

## The repository archive

A ranger release is **the tagged repository and nothing built from it**. There is no
prebuilt binary in a release: GitHub attaches its own **Source code (zip)** and
**Source code (tar.gz)** archives to the release, and people build ranger themselves with
`cargo build --release` from the repository root. Rust 1.95 or newer is the only
prerequisite.

| Question | Answer |
|---|---|
| Tag | `v0.2.1`, on the merged `main` commit |
| Release title | `0.2.1` — the version number alone |
| Download | GitHub's own Source code (zip) or Source code (tar.gz) |
| Uploaded assets | none — no binary, installer, zip or checksum is attached |
| Build | `cargo build --release` from the repository root (or `scripts/run.sh` / `scripts\run.bat`) |
| Platforms | Windows x86_64, macOS and Linux, from source |
| Release flags | published, not a draft, not a prerelease, marked latest |
| Update mechanism | none; ranger does not update itself |

The repository archive is the whole distribution: the workspace, `Cargo.lock`, the
first-party rule pack, the embedded typefaces and their notices, and the build scripts.
No separate source archive has to be uploaded and no checksum file is published.

Older releases remain as history; a new release does not rewrite them.

## How the release is made

A pushed `v*` tag runs the release workflow, which **does not check out or build
anything**. It only:

1. creates the release as a draft for the tag when it does not exist yet;
2. edits it to the version-only title, publishes it and marks it latest.

GitHub supplies the Source code (zip) and Source code (tar.gz) links from the tag. No
custom asset is uploaded. `workflow_dispatch` with an existing tag publishes or
re-titles that release the same way. A published tag is never moved.

The test gate is local: run `cargo xtask ci` before tagging. GitHub Actions does not run
a pull-request check or a compile step; the release workflow is the only workflow.

To make the same build locally, from the repository root:

```bash
cargo build --release --locked
cargo run --release
```

The release profile is size-first: `opt-level = "z"`, fat LTO, one codegen unit,
aborting panics and stripped symbols. Windows users who need a standalone executable can
link the CRT statically with `RUSTFLAGS='-C target-feature=+crt-static'`; that is a local
build choice, not something the release attaches.

## Versioning and the checklist

The version in the workspace `Cargo.toml` and `CHANGELOG.md`, the `vX.Y.Z` tag and the
`X.Y.Z` release title agree. The tag is placed after the release pull request is merged,
on the commit that `main` points at.

Before pushing the tag:

- [ ] `cargo xtask ci` is green locally, including the Linux and macOS cross-target
      clippy checks.
- [ ] `Cargo.toml` and `CHANGELOG.md` say 0.2.1.
- [ ] The pull request is merged into `main`.
- [ ] `v0.2.1` is created on that merged commit and pushed.

After the Release workflow finishes:

- [ ] the GitHub Release is published, titled `0.2.1`, and marked latest;
- [ ] no asset was uploaded — only GitHub's own Source code archives exist;
- [ ] the Source code (zip) downloads, unpacks and builds with
      `cargo build --release --locked` on Rust 1.95 or newer;
- [ ] the release notes say what the changelog says.

## What a release never contains

No prebuilt binary for any platform, no installer, driver, service, privileged helper or
separate checksum asset. People compile ranger themselves. No telemetry, account or
update check either, and no macOS/Linux binary is attached. A build is unsigned until a
code-signing certificate exists.
