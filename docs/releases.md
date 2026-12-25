# Install BL Studio

Download the matching files and SHA256SUMS from [GitHub Releases](https://github.com/friendly-business-machines/bl-studio/releases).
Use `uname -m` to choose x86_64 or aarch64. Verify the files in a clean directory with
`sha256sum --check --ignore-missing SHA256SUMS`. The first alpha targets Linux.
macOS and Windows users can use the hosted browser edition.

## Desktop

Install Flatpak and enable Flathub for the Freedesktop 25.08 SDK runtime.
The runtime supplies Git and Zenity. It can be a large first download.
From the directory containing the bundle, run the following commands.
Substitute the version you downloaded.

```sh
flatpak install --user ./bl-studio-0.1.0-alpha.1-linux-$(uname -m).flatpak
flatpak run io.github.friendly_business_machines.BlStudio
```

The desktop runs GPUI directly. Start with the example or use **File → Open Git folder**
to select the root of a trusted local checkout. **Save** writes to that checkout.
Review and stage changes separately. Existing Git repositories can have hooks,
filters and local configuration. Only open projects you trust.

The sandbox can access Documents, Downloads and ~/Projects, and read ~/.gitconfig.
For another location, grant access to that project at launch.

```sh
flatpak run --filesystem="$HOME/work/my-project" io.github.friendly_business_machines.BlStudio
```

Example and new projects live under
`~/.var/app/io.github.friendly_business_machines.BlStudio/data/bl-studio/local/projects`.
Export or back them up before deleting app data. Reopen external checkouts with
**Open Git folder**. The Flatpak supports local editing, Git, simulation,
testing and transpilation. It ships without Codex, network permission or a
Rust compilation runner. Use a configured server for agent chat and compilation.

## Server

Extract the matching `bl-studio-server-*.tar.gz`. Run `./bl-studio-server` for
a loopback preview with Git installed, or follow the [deployment instructions](../deploy/README.md)
to configure a persistent service behind an authenticating HTTPS proxy.
The GPUI frontend and [both supported BLKit snapshots](guide.md#blkit-compatibility)
ship in the executable. There is no separate static site to upload.

The same archive includes compose.yaml. Set the public origin and version in
.env as described in the deployment instructions. The image for the first
alpha is `ghcr.io/friendly-business-machines/bl-studio:0.1.0-alpha.1`.
Container publication follows release approval. Use a versioned image tag.

## Build and release

Studio uses [Semantic Versioning](https://semver.org/). Before 1.0, increment
the patch for fixes, the minor version for features and incompatible changes,
and document any required migrations. Prerelease suffixes are alpha.N, beta.N
and rc.N. BLKit Git revisions are independent of this version.

1. Update the package versions in Cargo.toml and server/Cargo.toml and refresh
   both Cargo.lock files. Run `mise run check`. Verify the About version under
   Help, check BLKit redistribution terms and review dependency notices.
2. Run the Release workflow manually on main for a build without a tag.
   Smoke-test the downloads on clean machines, including a save and reopen,
   a simulation, and server restart with an existing workspace.
3. Tag the tested main commit with `v` followed by the exact version and push
   that tag. The Release workflow checks the tag, builds each architecture,
   tests archives and containers and stages a draft with checksums and build
   attestations. Review the generated notes and compatibility changes before
   publishing the draft. Never move a published tag.
4. Publishing starts the container workflow. It checks the released archives,
   builds and tests each image, then publishes a multi-architecture manifest
   on GHCR. Verify package visibility and both architectures before announcing.

To build locally, follow the [development guide](guide.md#development-preview)
for Rust and wasm-bindgen. Run these commands from the repository root on Linux
with the default Cargo target directories.

```sh
./build.sh --gpui-only
cargo build --locked --release --manifest-path server/Cargo.toml --no-default-features --features embedded
scripts/release/test-server.py server/target/release/bl-studio-server
scripts/release/archive.sh
cargo build --locked --release --features desktop --bin bl-studio
scripts/release/flatpak.sh
```

Packaging uses Bash, Python 3.11+, Git, native XKB, XCB, Wayland and Fontconfig
development libraries, Flatpak and the Freedesktop SDK 25.08. See the
[release workflow](../.github/workflows/release.yml) for the Ubuntu build.
Downloads are written to target/downloads.
