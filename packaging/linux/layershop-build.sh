#!/usr/bin/env bash
# Native x86-64 Linux build. See layershop.md for prerequisites and Docker usage.
set -euo pipefail
umask 022
cd "$(dirname "$0")/../.."
export DIST="${DIST:-$PWD/dist/linux}"
# shellcheck source=../env.sh
. packaging/env.sh
here="$ROOT/packaging/linux"
id=net.aardvarkstudios.layershop
base="layershop-$VERSION-linux-x86_64"

[[ $(uname -s -m) == 'Linux x86_64' && $(dpkg --print-architecture) == amd64 ]] ||
  { echo "LayerShop packaging requires x86-64 Linux with Debian tools" >&2; exit 1; }
for tool in dpkg-shlibdeps dpkg-deb desktop-file-validate appstreamcli strip; do
  command -v "$tool" >/dev/null || { echo "Missing build tool: $tool" >&2; exit 1; }
done
export CRAFT_I18N_DIR="${CRAFT_I18N_DIR:-$ROOT/../craft-i18n}"
rev=$(<craft-i18n.rev)
[[ $(git -C "$CRAFT_I18N_DIR" rev-parse HEAD) == "$rev" ]] ||
  { echo "Set CRAFT_I18N_DIR to a craft-i18n checkout at $rev" >&2; exit 1; }
export CRAFT_FONTS_DIR="${CRAFT_FONTS_DIR:-$ROOT/../craft-fonts}"
fonts_rev=$(<"$here/layershop-fonts.rev")
[[ $(git -C "$CRAFT_FONTS_DIR" rev-parse HEAD) == "$fonts_rev" ]] ||
  { echo "Set CRAFT_FONTS_DIR to a craft-fonts checkout at $fonts_rev" >&2; exit 1; }
export CRAFT_I18N_REQUIRED=1 CRAFT_FONTS_REQUIRED=1
# Let LLVM compile the large UI crate across cores, keeping release optimisation and thin LTO.
cargo --config 'profile.release.package.photocraft-ui-egui.codegen-units=16' \
  build --release --locked -p photocraft -p photocraft-cli --features heif --bins

work=$(mktemp -d "$CARGO_TARGET_DIR/layershop.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
stage="$work/$base"
share="$stage/share"
for suffix in '' -cli; do
  bin="$stage/bin/layershop$suffix"
  install -Ds -m755 "$CARGO_TARGET_DIR/release/photocraft$suffix" "$bin"
  version=$("$bin" --version)
  echo "$version"
  [[ $version == "layershop$suffix $VERSION"* ]] || { echo "Unexpected binary version" >&2; exit 1; }
done

install -Dm644 "$here/$id.desktop" "$share/applications/$id.desktop"
desktop-file-validate "$share/applications/$id.desktop"
mkdir -p "$share/metainfo" "$share/mime/packages" "$share/doc/layershop"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@DATE@/$PHOTOCRAFT_BUILD_DATE/g" \
  "$here/$id.metainfo.xml.in" >"$share/metainfo/$id.metainfo.xml"
appstreamcli validate --no-net "$share/metainfo/$id.metainfo.xml"
# Keep the shared .pcraft MIME type. Don't override another editor's document icon.
sed '/<icon name="ai\.storyteller\.photocraft"\/>/d' \
  "$here/ai.storyteller.photocraft.mime.xml" >"$share/mime/packages/$id.xml"
for icon in assets/app-icon/hicolor/*/apps/ai.storyteller.photocraft.*; do
  path=${icon#assets/app-icon/}
  install -Dm644 "$icon" "$share/icons/${path/ai.storyteller.photocraft/$id}"
done
copy_docs "$share/doc/layershop"
install -m644 "$CRAFT_FONTS_DIR/ATTRIBUTION.md" "$share/doc/layershop/CRAFT-FONTS.md"
install -m644 "$here/layershop.md" "$share/doc/layershop/"
tar -C "$work" --owner=0 --group=0 -czf "$DIST/$base.tar.gz" "$base"

# Resolve linked library versions on the build host. The desktop also loads
# X11/Wayland and graphics drivers dynamically (apps/photocraft/src/linux_libs.rs).
mkdir -p "$work/debian" "$work/pkg/DEBIAN"
mv "$stage" "$work/pkg/usr"
# Minimal Ubuntu installations can exclude all package docs except copyright.
(
  cd "$work/pkg/usr/share/doc/layershop"
  cat NOTICE LICENSE-MIT LICENSE-APACHE ATTRIBUTION.md CRAFT-FONTS.md OFL-*.txt >copyright
)
echo 'Source: layershop' >"$work/debian/control"
deps=$(cd "$work" && dpkg-shlibdeps -O pkg/usr/bin/layershop{,-cli})
cat >"$work/pkg/DEBIAN/control" <<EOF
Package: layershop
Version: ${VERSION/-/\~}-1
Architecture: amd64
Section: graphics
Priority: optional
Maintainer: LayerShop maintainers
Homepage: https://layershop.aardvarkstudios.net/
Depends: ${deps#shlibs:Depends=}, ca-certificates, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libvulkan1 | libegl1
Recommends: mesa-vulkan-drivers, libegl-mesa0, xdg-desktop-portal
Description: LayerShop image editor and command-line tools
 Edit layered images and PSD files. Optional image generation requires
 an existing ComfyUI installation or a supported cloud provider.
EOF
dpkg-deb --root-owner-group --build "$work/pkg" "$DIST/$base.deb"
(cd "$DIST" && sha256sum "$base.deb" "$base.tar.gz" >SHA256SUMS-linux-x86_64.txt)
echo "Wrote $base.deb, $base.tar.gz and SHA256SUMS-linux-x86_64.txt in $DIST"
