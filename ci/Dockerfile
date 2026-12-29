# The image of the Linux jobs of .github/workflows/ci.yml: the Linux libraries that Bevy needs and
# the toolchain that rust-toolchain.toml selects. .github/workflows/ci-image.yml builds it and
# pushes it to ghcr.io/dan-petty/dreamscaper-ci.
FROM rust:1.101.0-slim-trixie@sha256:dd77d35fe86fff5409f650e7af7a216f5d9aa7b13ce1f28d2c964335b6aacb4c

LABEL org.opencontainers.image.source=https://github.com/dan-petty/dreamscaper

# actions/checkout needs git. The cache action uses zstd, and the slower gzip when zstd is missing.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates git zstd \
        g++ pkg-config libx11-dev libasound2-dev libudev-dev \
        libxkbcommon-x11-0 libvulkan-dev libwayland-dev libxkbcommon-dev \
    && rm -rf /var/lib/apt/lists/*

# The base image names its toolchain by version. rust-toolchain.toml selects `stable`, so cargo
# would download that toolchain again in each job.
RUN rustup toolchain install stable --profile minimal \
        --component clippy --component rustfmt --target wasm32-unknown-unknown \
    && rustup default stable \
    && rustup toolchain uninstall "$RUST_VERSION"
