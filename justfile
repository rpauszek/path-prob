set shell := ["zsh", "-cu"]

playground_dir := "python-playground"

# Run the playground main module
main:
    uv run --directory {{playground_dir}} python -m playground.main
