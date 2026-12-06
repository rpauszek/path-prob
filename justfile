set shell := ["zsh", "-cu"]

playground_dir := "python-playground"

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
