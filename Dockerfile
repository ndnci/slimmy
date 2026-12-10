# syntax=docker/dockerfile:1.7
#
# ghcr.io/ndnci/slimmy — the Slimmy CLI and rescue tool in a minimal image, for:
#   * storage reports of directories mounted read-only (CI, servers);
#   * Docker analysis and approved, selective Docker cleanup;
#   * extracting files from a Slimmy store (slimmy-rescue).
# It cannot compress the host's files transparently: that needs FUSE and a native install.
# See docs/guide/docker-image.md.
#
# Multi-platform: docker buildx build --platform linux/amd64,linux/arm64 .
# The Rust build runs on the build machine and cross-compiles, never under emulation.

ARG RUST_VERSION=1.89

FROM --platform=$BUILDPLATFORM rust:${RUST_VERSION}-bookworm AS build
ARG TARGETARCH
WORKDIR /src
RUN set -eux; \
    case "$TARGETARCH" in \
      amd64) echo x86_64-unknown-linux-gnu >/target ;; \
      arm64) echo aarch64-unknown-linux-gnu >/target; \
             apt-get update; apt-get install -y --no-install-recommends gcc-aarch64-linux-gnu libc6-dev-arm64-cross; \
             rm -rf /var/lib/apt/lists/* ;; \
      *) echo "unsupported architecture $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    rustup target add "$(cat /target)"
ENV CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc
COPY . .
# The registry is shared by the platforms built in parallel, so one at a time unpacks into it;
# each target architecture has its own build folder.
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/src/target,id=slimmy-target-$TARGETARCH \
    set -eux; \
    target="$(cat /target)"; \
    cargo build --release --locked --target "$target" -p slimmy-cli -p slimmy-rescue; \
    mkdir -p /out; \
    cp "target/$target/release/slimmy" "target/$target/release/slimmy-rescue" /out/

FROM gcr.io/distroless/cc-debian12:nonroot
LABEL org.opencontainers.image.title="Slimmy" \
      org.opencontainers.image.description="Storage reports, Docker analysis and selective cleanup, and store rescue" \
      org.opencontainers.image.source="https://github.com/ndnci/slimmy" \
      org.opencontainers.image.documentation="https://ndnci.github.io/slimmy/guide/docker-image" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0"
COPY --from=build /out/slimmy /out/slimmy-rescue /usr/local/bin/
COPY LICENSE-MIT LICENSE-APACHE NOTICE /usr/share/doc/slimmy/
# Never wait for an answer in a container; messages in English unless told otherwise.
ENV SLIMMY_NO_INPUT=1 SLIMMY_LANG=en HOME=/home/nonroot
USER nonroot
WORKDIR /home/nonroot
ENTRYPOINT ["/usr/local/bin/slimmy"]
CMD ["--help"]
