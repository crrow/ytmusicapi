# Stage 1: Build the binary with full Rust toolchain
FROM rust:1-bookworm AS builder

SHELL ["/bin/bash", "-euxo", "pipefail", "-c"]

# Install Python development libraries for pyo3 linking
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        python3-dev \
        && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY . .

# Build the cmd binary (ytmusicapi-cmd package -> ytmusicapi binary)
# build.rs will automatically install uv + Python + ytmusicapi during build
RUN cargo build -p ytmusicapi-cmd --release

# Copy the compiled binary
RUN mkdir -p /build && \
    cp target/release/ytmusicapi /build/ytmusicapi && \
    ls -lh /build/

# Stage 2: Runtime environment (clean Debian, no Rust, no Python)
FROM debian:bookworm-slim

SHELL ["/bin/bash", "-euxo", "pipefail", "-c"]

# Install only curl and ca-certificates for uv download
# Note: NO Python installed. Binary will auto-install Python via uv on first run
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        curl \
        ca-certificates \
        libssl3 \
        && \
    rm -rf /var/lib/apt/lists/*

# Copy the binary and wrapper script from builder
COPY --from=builder /build/ytmusicapi /usr/local/bin/ytmusicapi-bin
COPY docker/ytmusicapi-wrapper.sh /usr/local/bin/ytmusicapi

# Make wrapper executable
RUN chmod +x /usr/local/bin/ytmusicapi

# Install jq for parsing JSON config
RUN apt-get update && \
    apt-get install -y --no-install-recommends jq && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Test that the binary can run and automatically install Python environment
CMD ["/usr/local/bin/ytmusicapi", "--help"]
