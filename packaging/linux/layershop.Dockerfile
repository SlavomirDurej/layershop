# Run from the repository root. Only the packages leave the builder.
ARG RUST_VERSION=1.100.0
FROM rust:${RUST_VERSION}-slim-bookworm AS builder
ENV DEBIAN_FRONTEND=noninteractive CARGO_TARGET_DIR=/target CRAFT_I18N_DIR=/craft-i18n
RUN apt-get update && apt-get install -y --no-install-recommends \
    git build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev \
    libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev desktop-file-utils appstream \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY craft-i18n.rev ./
RUN git init -q "$CRAFT_I18N_DIR" \
    && git -C "$CRAFT_I18N_DIR" fetch --depth 1 https://github.com/storytold/craft-i18n "$(cat craft-i18n.rev)" \
    && git -C "$CRAFT_I18N_DIR" checkout -q --detach FETCH_HEAD
ENV CRAFT_FONTS_DIR=/craft-fonts
COPY packaging/linux/layershop-fonts.rev ./
RUN git init -q "$CRAFT_FONTS_DIR" \
    && git -C "$CRAFT_FONTS_DIR" fetch --depth 1 https://github.com/storytold/craft-fonts "$(cat layershop-fonts.rev)" \
    && git -C "$CRAFT_FONTS_DIR" checkout -q --detach FETCH_HEAD

FROM builder AS build
ARG RUST_VERSION
ENV RUSTUP_TOOLCHAIN=${RUST_VERSION}
COPY . .
# A Windows checkout may have CRLF. Use the image's pinned Linux toolchain
# without rustup also downloading the workspace's lint and WebAssembly tools.
RUN sed -i 's/\r$//' Cargo.toml packaging/env.sh packaging/linux/layershop-build.sh \
    && rustc --version | grep -F "rustc $(awk -F'"' '/^channel =/ {print $2}' rust-toolchain.toml) "
ARG PHOTOCRAFT_BUILD_SHA
ARG CARGO_BUILD_JOBS=12
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    bash packaging/linux/layershop-build.sh

FROM scratch
COPY --from=build /src/dist/linux/ /
