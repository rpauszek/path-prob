import json
from argparse import ArgumentParser
from pathlib import Path

import path_prob

from playground.simulate import SimulationConfig, simulate_trace

ASSETS_DIR = Path(__file__).resolve().parent / "assets"


def simulate():
    with open(ASSETS_DIR / "simulation-config.json") as file:
        d = json.load(file)
    configs = [SimulationConfig(**v) for v in d["simple-traces"]]

    for cfg in configs:
        simulate_trace(cfg)


def smoke():
    fixture_path = Path("/Users/ray/dev/path-prob/scratch/K3-002.json")
    fx = path_prob.py_load_fixture(str(fixture_path))

    print("K:", fx.model.K)
    print("obs_path len:", len(fx.obs_path))
    print("statepath len:", len(fx.statepath))

    try:
        path_prob.py_load_fixture(str(fixture_path.with_name("does-not-exist.json")))
        raise AssertionError("Expected an error for missing fixture file")
    except Exception as exc:
        print("Expected error caught:", type(exc).__name__, exc)


def build_parser() -> ArgumentParser:
    parser = ArgumentParser(description="just runner args")
    parser.add_argument(
        "--script", choices=("simulate", "smoke"), required=False, help="Choose sub-script to run"
    )

    return parser


def main(argv: list[str] | None = None) -> None:
    parser = build_parser()
    args = parser.parse_args(argv)

    match args.script:
        case "simulate":
            simulate()
        case "smoke":
            # smoke test prob_path pyo3 build
            smoke()
        case _:
            print("Hello from python-playground!")


if __name__ == "__main__":
    main()
