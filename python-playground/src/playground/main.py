import json
from argparse import ArgumentParser
from pathlib import Path

from playground.simulate import SimulationConfig, simulate_trace

ASSETS_DIR = Path(__file__).resolve().parent / "assets"


def simulate():
    with open(ASSETS_DIR / "simulation-config.json") as file:
        d = json.load(file)
    configs = [SimulationConfig(**v) for v in d["simple-traces"]]

    for cfg in configs:
        simulate_trace(cfg)


def build_parser() -> ArgumentParser:
    parser = ArgumentParser(description="just runner args")
    parser.add_argument(
        "--script", choices=("simulate",), required=False, help="Choose sub-script to run"
    )

    return parser


def main(argv: list[str] | None = None) -> None:
    parser = build_parser()
    args = parser.parse_args(argv)

    match args.script:
        case "simulate":
            simulate()
        case _:
            print("Hello from python-playground!")


if __name__ == "__main__":
    main()
