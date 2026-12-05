import json
from pathlib import Path

from playground.simulate import SimulationConfig, simulate_trace

ASSETS_DIR = Path(__file__).resolve().parent / "assets"


def main():
    with open(ASSETS_DIR / "simulation-config.json") as file:
        d = json.load(file)
    configs = [SimulationConfig(**v) for v in d["simple-traces"]]

    for cfg in configs:
        simulate_trace(cfg)
    print("Hello from python-playground!")


if __name__ == "__main__":
    main()
