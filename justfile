set shell := ["zsh", "-cu"]

playground_dir := "python-playground"

# Run the playground main module
main:
    uv run --directory {{playground_dir}} python -m playground.main

# Run unit tests in crates
test-hmm:
    cargo test -p hmm-core

test-prob-path-py:
    cargo test -p prob-path-py

test-rs: test-hmm test-prob-path-py

# Format check, lint, and test the Rust workspace
check-rs:
    cargo fmt --check
    cargo clippy --workspace --all-targets
    cargo test --workspace
