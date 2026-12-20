# Day 27: a two-stage image for the nightly job.

# Stage 1: build. The full Rust toolchain, used only to compile.
FROM rust:1.97-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
# The cache mounts keep downloaded crates and compiled dependencies
# between builds, so a code change rebuilds only our crate.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/nightly /nightly

# Stage 2: run. Only the binary, on a base with the C runtime and
# nothing else: no compiler, no shell, no package manager.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /nightly /usr/local/bin/nightly
ENV INPUT=/data/orders_export.csv \
    OUTPUT=/out/orders_parquet \
    RUNS=/out/runs
ENTRYPOINT ["/usr/local/bin/nightly"]
