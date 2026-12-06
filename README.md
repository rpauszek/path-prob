# path-prob
Probabilistic time-series analysis in Rust (with PyO3 bindings) for inferring hidden states and
dynamics from noisy trajectories, such as single-molecule fluorescence traces.

## Developer notes

### Polyglot monorepo layout

```text
.
├── crates
│   ├── hmm-core        # core algorithm crate
│   └── prob-path-py    # PyO3 extension
└── python-playground
    └── src
        └── playground  # prototyping algorithms in python (not published)
```

### Script runner
Use `just` to run scripted common commands (requires `just` CLI tool to be installed).

For Python playground:

```bash
just main      # python playground main entrypoint
just main --script <func>  # run specific function within main.py

just simulate  # simulate traces and save to scratch directory
```

During active development the following command runs a script in the `hmm-core` examples directory
relevant to the current development task. Long running scripts will be added when deemed reusable.

```bash
just dev
```

To build the PyO3 extension of `hmm-core` run

```bash
just build-py
```

For Rust hygiene:

```bash
just test-rs   # rust unit tests (both crates)
just check-rs  # rust linting and formatting checks
```
