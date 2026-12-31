# The image of the dev container: the Rust image of dan-petty/devtools, with the Linux libraries that Bevy
# needs, the software renderer and virtual display for a run with no GPU, and the linker that
# .cargo/config.toml selects for arm64.
FROM ghcr.io/dan-petty/devtools/rust:1.25.0@sha256:ea9e28ac482902abf1a5f0ac3a5c1cb13ef92ed4f77d370b5cf83cbcda7680f7

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        clang lld \
        libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0 libvulkan-dev libwayland-dev \
        libxkbcommon-dev libxcursor-dev libxrandr-dev libxi-dev \
        xvfb mesa-vulkan-drivers libgl1-mesa-dri vulkan-tools \
    && rm -rf /var/lib/apt/lists/*

# The user of the dev container owns the files of the target, so `rustup` can change them later.
RUN su vscode -c 'rustup target add wasm32-unknown-unknown'
