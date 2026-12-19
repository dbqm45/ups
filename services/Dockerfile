# One image with all four test services; docker-compose.yml picks the binary per container.
# BASE_REGISTRY lets you build through a registry mirror, e.g. mirror.gcr.io/library.
ARG BASE_REGISTRY=docker.io/library

FROM ${BASE_REGISTRY}/rust:1.97-slim-bookworm AS build
# Use the toolchain of the image; rust-toolchain.toml would make rustup download components.
ENV RUSTUP_TOOLCHAIN=1.97.0
WORKDIR /src
COPY . .
RUN cargo build --release --locked --bins

FROM ${BASE_REGISTRY}/debian:bookworm-slim
RUN useradd --system --uid 10001 --no-create-home ups
COPY --from=build /src/target/release/demo-issuer /src/target/release/demo-verifier \
     /src/target/release/demo-rp /src/target/release/alarm-relay /usr/local/bin/
USER ups
ENV UPS_LISTEN=0.0.0.0:8443
EXPOSE 8443
