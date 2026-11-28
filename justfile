set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

py := "uv run --project adapters/python"

# Lint, format check and tests for Rust and Python.
check: lint-rust test-rust lint-py test-py

# Create the Python venv and install the adapter in editable mode (with dev tools).
setup:
    uv sync --project adapters/python

lint-rust:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

test-rust:
    cargo test --workspace

lint-py:
    {{py}} ruff check adapters examples/seed
    {{py}} ruff format --check adapters examples/seed

test-py:
    {{py}} pytest adapters/python

demo:
    echo "not yet implemented"
