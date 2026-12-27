# Releases

**Status:** v0.2.0 is the release this tree cuts. `Cargo.toml` says 0.2.0 and
`CHANGELOG.md` carries the entry. The repository is
[`vecnode/ranger`](https://github.com/vecnode/ranger), and the release workflow is
[`.github/workflows/release.yml`](../.github/workflows/release.yml).

## One zip

A ranger release is **one Windows x86_64 zip** attached to one tag and marked as the
latest release. macOS and Linux build from the tagged source with `scripts/run.sh`;
there are no prebuilt binaries for those platforms in this release.

| Question | Answer |
|---|---|
| Tag | `v0.2.0`, on the merged `main` commit |
| Release title | `0.2.0` — the version number alone |
| Uploaded asset | `ranger-0.2.0-windows-x86_64.zip` — only this one |
| Archive root | `ranger-0.2.0/` |
| Inside | `ranger.exe`, `README.md`, `LICENSE`, `THIRD-PARTY-NOTICES.md` |
| Architecture | `x86_64-pc-windows-msvc` |
| C runtime | static, so the zip needs no redistributable |
| Release flags | published, not a draft, marked latest |
| Update mechanism | none; ranger does not update itself |

There is no separate source archive and no `SHA256SUMS.txt` asset in a ranger release.
The source is the tagged repository and its automatic GitHub source links. Older
releases remain as history; a new release does not rewrite them.

## How the workflow builds it

A pushed `v*` tag runs the only GitHub Actions job, on Windows:

1. checks out the tag and builds `-p ranger --release --locked` with the static CRT;
2. zips `ranger.exe` and the three notices in a single top-level folder;
3. creates the release as a draft if it does not exist;
4. removes any other asset in that release, uploads only the zip, and publishes it as
   the latest release.

The test gate is **local only**: run `cargo xtask ci` before tagging. GitHub Actions does
not run a check or a build on pull requests anymore; the release workflow is the one
workflow, and its publish step always marks the release latest.

`workflow_dispatch` can rebuild an existing tag. A rerun keeps exactly the same single
zip name and leaves no stale asset beside it. A published tag is never moved.

The release profile is deliberately size-first: `opt-level = "z"`, fat LTO, one codegen
unit, aborting panics and stripped symbols. The window is not compute-bound, so the
smallest build is the useful default while the application is this young.

To make the same artifact locally, from the repository root:

```powershell
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --locked -p ranger --target x86_64-pc-windows-msvc
```

## Versioning and the checklist

The version in the workspace `Cargo.toml` and `CHANGELOG.md`, the `vX.Y.Z` tag and the
`X.Y.Z` release title agree. The tag is placed after the release pull request is merged,
on the commit that `main` points at.

Before pushing the tag:

- [ ] `cargo xtask ci` is green locally, including the Linux and macOS cross-target
      clippy checks.
- [ ] `Cargo.toml` and `CHANGELOG.md` say 0.2.0.
- [ ] The pull request is merged into `main`.
- [ ] `v0.2.0` is created on that merged commit and pushed.

After the Release workflow finishes:

- [ ] the GitHub Release is published and marked latest;
- [ ] the release title is `0.2.0` — the version number alone;
- [ ] its only uploaded asset is `ranger-0.2.0-windows-x86_64.zip`;
- [ ] the zip downloads, unpacks to one `ranger-0.2.0/` folder and `ranger.exe` starts;
- [ ] the release notes say what the changelog says.

## What a release never contains

No installer, driver, service, privileged helper, telemetry, account, update check or
macOS/Linux binary. No source archive asset, per-OS archive set or checksum asset. The
build is unsigned until a code-signing certificate exists; the local gate checks it
before the tag is pushed.
