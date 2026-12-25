# The image of the Linux jobs of .github/workflows/ci.yml: the Linux libraries that Bevy needs and
# the toolchain that rust-toolchain.toml selects. .github/workflows/ci-image.yml builds it and
# pushes it to ghcr.io/dan-petty/dreamscaper-ci.
FROM rust:1.100.1-slim-trixie@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e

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
