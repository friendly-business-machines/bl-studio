# Install BL Studio

Download the matching files and SHA256SUMS from [GitHub Releases](https://github.com/friendly-business-machines/bl-studio/releases).
Use `uname -m` to choose x86_64 or aarch64. Verify the files in a clean directory with
`sha256sum --check --ignore-missing SHA256SUMS`.
For macOS, compare the digest from `shasum -a 256` with the matching line.
On Windows use `Get-FileHash -Algorithm SHA256`.

## Desktop

All desktop editions run GPUI directly. The example and new projects are in
`bl-studio/local/projects` under the application data folder. Back them up before
deleting app data. Use **File → Open Git folder** to work in an existing local
checkout. Saving updates the original file and leaves staging to you. Open only
trusted repositories because Git can run local hooks and filters.

### macOS

Choose the `aarch64.dmg` for Apple Silicon or `x86_64.dmg` for Intel. Open it
and drag BL Studio into Applications. Install Git (for example via Xcode
Command Line Tools). Managed projects are under `~/Library/Application Support`.
The alpha uses ad hoc signing and has no Apple notarization. Gatekeeper may
block it. Use a source build or the hosted app if your policy requires notarization.

### Windows

Download the x86-64 MSI and install Git for Windows with Git available on PATH.
The installer adds a Start menu shortcut for the current user. Managed projects
are under `%LOCALAPPDATA%`. This alpha has no publisher certificate and Windows
may show an unknown publisher warning.

### Linux

Install Flatpak and enable Flathub for the Freedesktop 25.08 SDK runtime.
The runtime supplies Git and system build tools. It can be a large first download.
From the directory containing the bundle, run the following commands.
Substitute the version you downloaded.

```sh
flatpak install --user ./bl-studio-0.1.0-alpha.2-linux-$(uname -m).flatpak
flatpak run io.github.friendly_business_machines.BlStudio
```

The sandbox can access Documents, Downloads and ~/Projects, and read ~/.gitconfig.
For another location, grant access to that project at launch.

```sh
flatpak run --filesystem="$HOME/work/my-project" io.github.friendly_business_machines.BlStudio
```

Example and new projects live under
`~/.var/app/io.github.friendly_business_machines.BlStudio/data/bl-studio/local/projects`.

### Optional tools

Open **Help → Desktop tools** to check Git, Codex, sign-in, Cargo and Rust.
Editing, simulation, project tests and transpilation work without Codex or Rust.

On macOS or Windows, install the native [Codex CLI](https://developers.openai.com/codex/cli/)
for agent chats. Make the `codex` executable available on PATH. For compilation,
install [Rust via rustup](https://rustup.rs/) and Xcode Command Line Tools or
Visual Studio Build Tools with the C++ workload. Restart Studio after installation.

Flatpak has network access for these optional operations. It uses app-private
Codex data and a Freedesktop Rust extension. Install either independently.

```sh
# Chat. Downloads Codex CLI 0.180.0 and checks its SHA-256 before installing.
flatpak run --command=bl-studio-install-codex io.github.friendly_business_machines.BlStudio

# Compilation. Restart Studio to pick up the extension.
flatpak install --user flathub org.freedesktop.Sdk.Extension.rust-stable//25.08
```

For OpenAI, select **Sign in with ChatGPT** in Desktop tools, complete the
browser flow and refresh the status. If the browser does not open, run
`codex login` in a terminal or use the command below for the Flatpak profile.

```sh
flatpak run --command=codex io.github.friendly_business_machines.BlStudio login
```

**Jobs → Compile library** in the sidebar asks for confirmation before building
a saved snapshot. Cargo can download and execute dependency build scripts.
Only confirm for a project you trust. See the [jobs guide](guide.md#jobs).

## Server

Extract the matching `bl-studio-server-*.tar.gz`. Run `./bl-studio-server` for
a loopback preview with Git installed, or follow the [deployment instructions](../deploy/README.md)
to configure a persistent service behind an authenticating HTTPS proxy.
The GPUI frontend and [both supported BLKit snapshots](guide.md#blkit-compatibility)
ship in the executable. There is no separate static site to upload.

The server archive also includes compose.yaml and a sample configuration.
The separate `bl-studio-container-*.tar.gz` download contains a Docker image.
Load the matching archive or pull the multi-architecture image from GHCR.

```sh
docker load -i "bl-studio-container-0.1.0-alpha.2-linux-$(uname -m).tar.gz"
# Alternatively
docker pull ghcr.io/friendly-business-machines/bl-studio:0.1.0-alpha.2
```

Set the public origin and version in .env, mount a persistent workspace
volume and configure a trusted authentication proxy as described in the
[deployment instructions](../deploy/README.md). The image omits Codex and
the optional isolated compilation runner.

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
   loads and retests each image, then publishes a multi-architecture manifest
   on GHCR. Verify package visibility and both architectures before announcing.

Tag builds can sign the installers. For macOS configure GitHub secrets
`APPLE_CERTIFICATE_BASE64` (Developer ID Application PKCS#12),
`APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`,
`APPLE_APP_PASSWORD` and `APPLE_TEAM_ID`. For Windows use
`WINDOWS_CERTIFICATE_BASE64` (PFX) and `WINDOWS_CERTIFICATE_PASSWORD`.
Without certificates, disclose the signature limitations in the release notes.
The Windows installer maps prerelease numbers 0–99 into ordered MSI build
numbers. Keep the patch number below 217 and the major and minor below 256.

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
