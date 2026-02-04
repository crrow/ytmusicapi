FROM rust:1-bookworm

SHELL ["/bin/bash", "-euxo", "pipefail", "-c"]

ARG PYTHON_VERSION=3.10

# Install uv and required tools
RUN apt-get update && \
    apt-get install -y --no-install-recommends curl ca-certificates && \
    rm -rf /var/lib/apt/lists/* && \
    curl -fsSL https://astral.sh/uv/install.sh | sh
ENV PATH="/root/.local/bin:$PATH"

# Install Python via uv
RUN uv python install "${PYTHON_VERSION}"

WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./

# Copy only required crates
COPY crates/ytmusicapi-sys crates/ytmusicapi-sys
COPY crates/ytmusicapi-paths crates/ytmusicapi-paths

# Stub out other workspace members to satisfy workspace
RUN mkdir -p crates/cmd/src && echo "fn main() {}" > crates/cmd/src/main.rs && \
    printf '[package]\nname = "ytmusicapi-cmd"\nversion = "0.0.1"\nedition = "2024"\n' > crates/cmd/Cargo.toml && \
    mkdir -p crates/common/base/src && touch crates/common/base/src/lib.rs && \
    printf '[package]\nname = "ytmusicapi-base"\nversion = "0.0.1"\nedition = "2024"\n' > crates/common/base/Cargo.toml && \
    mkdir -p crates/common/error/src && touch crates/common/error/src/lib.rs && \
    printf '[package]\nname = "ytmusicapi-error"\nversion = "0.0.1"\nedition = "2024"\n' > crates/common/error/Cargo.toml && \
    mkdir -p crates/common/telemetry/src && touch crates/common/telemetry/src/lib.rs && \
    printf '[package]\nname = "ytmusicapi-common-telemetry"\nversion = "0.0.1"\nedition = "2024"\n' > crates/common/telemetry/Cargo.toml && \
    mkdir -p crates/ytmusicapi-sys2/src && touch crates/ytmusicapi-sys2/src/lib.rs && \
    printf '[package]\nname = "ytmusicapi-sys2"\nversion = "0.0.1"\nedition = "2024"\n' > crates/ytmusicapi-sys2/Cargo.toml

# Build ytmusicapi-sys with uv-managed Python
# build.rs will automatically install ytmusicapi and set rpath
RUN echo "==> Building ytmusicapi-sys..." && \
    PYO3_PYTHON=$(uv python find "${PYTHON_VERSION}") cargo build -p ytmusicapi-sys

# Run tests with full output
RUN echo "==> Running test_initialization..." && \
    PYO3_PYTHON=$(uv python find "${PYTHON_VERSION}") cargo test -p ytmusicapi-sys test_initialization -- --nocapture --show-output && \
    echo "==> Test completed successfully!"

CMD ["echo", "ytmusicapi-sys build and test successful"]
