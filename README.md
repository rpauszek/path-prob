# path-prob
Probabilistic time-series analysis in Rust (with PyO3 bindings) for inferring hidden states and dynamics from noisy trajectories, such as single-molecule fluorescence traces.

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
Use `just` to run scripted common commands

```bash
just main      # python playground main entrypoint
just test-rs   # rust unit tests (both crates)
just check-rs  # rust linting and formatting checks
```
