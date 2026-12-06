set shell := ["zsh", "-cu"]

playground_dir := "python-playground"
py_crate := "crates/prob-path-py/Cargo.toml"

# Run the playground main module
main *args:
    uv run --directory {{playground_dir}} python -m playground.main {{args}}

simulate:
    uv run --directory {{playground_dir}} python -m playground.main --script simulate

# hmm-core dev scripts
dev:
    @echo "justfile_dir: {{justfile_directory()}}"
    @echo "invocation_dir: {{invocation_directory()}}"
    @echo "cwd in recipe: $(pwd)"
    cargo run -p hmm-core --example load-trace -- scratch/K3-002.json

# pyo3 extension scripts
build-py:
    uv run --directory {{playground_dir}} uvx maturin develop --manifest-path ../{{py_crate}}

# Run unit tests
test-rs:
    cargo test -p hmm-core

# Format check, lint, and test the Rust workspace
check-rs:
    cargo fmt --check
    cargo clippy --workspace --all-targets
    cargo test --workspace
