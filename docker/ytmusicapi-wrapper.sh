#!/bin/bash
set -euo pipefail

# Wrapper script to ensure Python is installed before running ytmusicapi binary
# This allows the binary to work without pre-installed system Python

CACHE_DIR="${HOME}/.cache/ytmusicapi"
CONFIG_FILE="${CACHE_DIR}/build-config.json"
PYTHON_VERSION="3.11"

# Function to install uv if not present
ensure_uv() {
    local UV_BIN="${CACHE_DIR}/uv"
    if [ ! -f "$UV_BIN" ]; then
        echo "Installing uv..." >&2
        mkdir -p "$CACHE_DIR"

        # Detect platform
        OS=$(uname -s | tr '[:upper:]' '[:lower:]')
        ARCH=$(uname -m)

        if [ "$ARCH" = "x86_64" ]; then
            ARCH="x86_64"
        elif [ "$ARCH" = "aarch64" ] || [ "$ARCH" = "arm64" ]; then
            ARCH="aarch64"
        fi

        if [ "$OS" = "linux" ]; then
            TARGET="${ARCH}-unknown-linux-gnu"
        elif [ "$OS" = "darwin" ]; then
            TARGET="${ARCH}-apple-darwin"
        fi

        # Download latest uv
        curl -LsSf "https://astral.sh/uv/install.sh" | sh -s -- --no-modify-path
        UV_BIN="${HOME}/.local/bin/uv"
    fi

    echo "$UV_BIN"
}

# Function to install Python via uv
ensure_python() {
    local UV_BIN="$1"

    echo "Installing Python ${PYTHON_VERSION} via uv..." >&2
    "$UV_BIN" python install "$PYTHON_VERSION" --quiet || true

    # Create venv
    local VENV_PATH="${CACHE_DIR}/venv-py${PYTHON_VERSION}"
    if [ ! -d "$VENV_PATH" ]; then
        echo "Creating virtual environment..." >&2
        PYTHON_PATH=$("$UV_BIN" python find "$PYTHON_VERSION")
        "$UV_BIN" venv "$VENV_PATH" --python "$PYTHON_PATH" --quiet
    fi

    # Install ytmusicapi
    if ! "$VENV_PATH/bin/python" -c "import ytmusicapi" 2>/dev/null; then
        echo "Installing ytmusicapi package..." >&2
        "$UV_BIN" pip install --python "$VENV_PATH/bin/python" ytmusicapi --quiet
    fi

    echo "$VENV_PATH"
}

# Check if Python environment is already set up
if [ ! -f "$CONFIG_FILE" ] || ! [ -d "$(jq -r '.venv_path' "$CONFIG_FILE" 2>/dev/null || echo '')" ]; then
    echo "First run detected. Setting up Python environment..." >&2

    UV_BIN=$(ensure_uv)
    VENV_PATH=$(ensure_python "$UV_BIN")

    # Save config
    mkdir -p "$CACHE_DIR"
    PYTHON_EXE="${VENV_PATH}/bin/python"
    cat > "$CONFIG_FILE" <<EOF
{
  "python_version": "${PYTHON_VERSION}",
  "venv_path": "${VENV_PATH}",
  "python_exe": "${PYTHON_EXE}"
}
EOF
fi

# Read Python path from config and set library path
if [ -f "$CONFIG_FILE" ]; then
    VENV_PATH=$(jq -r '.venv_path' "$CONFIG_FILE")
    PYTHON_HOME=$(dirname "$VENV_PATH")/$(basename "$VENV_PATH")
    LIB_DIR="${PYTHON_HOME}/lib"

    # Set library path for dynamic linker
    if [ -d "$LIB_DIR" ]; then
        if [ "$(uname)" = "Darwin" ]; then
            export DYLD_LIBRARY_PATH="${LIB_DIR}:${DYLD_LIBRARY_PATH:-}"
        else
            export LD_LIBRARY_PATH="${LIB_DIR}:${LD_LIBRARY_PATH:-}"
        fi
    fi
fi

# Run the actual binary with all arguments
exec /usr/local/bin/ytmusicapi-bin "$@"
