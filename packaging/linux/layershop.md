# LayerShop Linux preview

These unsigned x86-64 packages target Ubuntu 24.04. Choose one. The desktop
command is `layershop` and the headless command is `layershop-cli`. Settings
default to `~/.config/layershop`. The editor shares the .pcraft document
format with PhotoCraft. It installs its own launcher and icons.

For AI generation, connect an existing ComfyUI server with **Use my ComfyUI**
or configure a supported cloud provider. Automatic installation of the local
engine is Windows-only. Cloud services may charge for use.

## Install

From the directory containing both packages and the checksum file, run

```sh
sha256sum -c SHA256SUMS-linux-x86_64.txt
sudo apt install ./layershop-*-linux-x86_64.deb
layershop
```

Use a directory containing one version. If you downloaded just one package,
use `sha256sum --ignore-missing -c SHA256SUMS-linux-x86_64.txt`. Checksums
detect corruption. Obtain the files from a trusted source.

To remove the package, run `sudo apt remove layershop`. This leaves your
user settings in place.

The tarball uses the host's graphics libraries and drivers. Install
`ca-certificates` for HTTPS connections on minimal systems. Extract it with
`tar xzf layershop-*-linux-x86_64.tar.gz`, enter the extracted directory and
run `./bin/layershop`. It does not add a menu entry. If graphics startup
fails, try `./bin/layershop --safe-gpu`.

## Build locally

Run this command at the repository root in PowerShell or a Linux shell with
Docker in Linux container mode. It builds the current checkout, including
uncommitted source changes. No signing or publishing step runs.

```sh
docker build --platform linux/amd64 -f packaging/linux/layershop.Dockerfile --output type=local,dest=dist/linux .
```

The build uses the Rust version in the Dockerfile, verifies it against
`rust-toolchain.toml`, fetches the pinned translations and fonts and builds the GUI and
CLI with HEIF support. Cargo's target directory stays in the build container.
Only downloaded Cargo dependencies are cached across source changes.
Reduce parallelism with `--build-arg CARGO_BUILD_JOBS=4` if memory is tight.
For a clean checkout, pass `--build-arg PHOTOCRAFT_BUILD_SHA=$(git rev-parse HEAD)`
to include the commit in the version display.
On Windows, `pwsh -File packaging/linux/layershop-docker-build.ps1` runs this
build, passes the commit when the checkout is clean and writes
`dist/linux/build-info.json` for the release script.

On native x86-64 Debian or Ubuntu with the repository Rust toolchain, install
the packages listed in the Dockerfile, check out `storytold/craft-i18n` at the
commit in `craft-i18n.rev` and `storytold/craft-fonts` at the commit in
`packaging/linux/layershop-fonts.rev` beside this checkout. For other locations,
set `CRAFT_I18N_DIR` and `CRAFT_FONTS_DIR` to their absolute paths.
Run `bash packaging/linux/layershop-build.sh`. Use a separate Cargo target
directory for each worktree. The build host determines the minimum glibc version.

## Check a package on Ubuntu

Install the .deb, then run the following from the repository root as a
normal user. The test uses a temporary home directory and virtual X display.

```sh
sudo apt install python3 xvfb xauth xdotool x11-utils mesa-vulkan-drivers libegl-mesa0
bash packaging/linux/layershop-smoke.sh
```

For the tarball, put its extracted `bin` directory first on `PATH` and run the
same test. It creates a document and renders a preview over headless MCP,
then opens the saved document and checks the visible window title and class.
This exercises software rendering. Hardware acceleration, Wayland, tablets
and live AI generation need separate testing.
