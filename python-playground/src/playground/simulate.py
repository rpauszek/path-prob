from pathlib import Path
from typing import Annotated

import numpy as np
from pydantic import BaseModel, BeforeValidator, ConfigDict, PlainSerializer, model_validator

SCRATCH = Path(__file__).resolve().parents[3] / "scratch"
SCRATCH.mkdir(parents=True, exist_ok=True)

np.random.seed(19850710)


def _ensure_numpy(x):
    return x if isinstance(x, np.ndarray) else np.array(x)


def _ndarray_to_list(x: np.ndarray) -> list:
    return x.tolist()


NDArray = Annotated[
    np.ndarray, BeforeValidator(_ensure_numpy), PlainSerializer(_ndarray_to_list, when_used="json")
]

DEFAULT_MODEL_CONFIG = ConfigDict(frozen=True, arbitrary_types_allowed=True)


class SimulationConfig(BaseModel):
    model_config = DEFAULT_MODEL_CONFIG
    name: str
    K: int
    T: int
    A_diag: float
    mu: NDArray
    sigma: float

    @model_validator(mode="after")
    def check_len_mu(self) -> "SimulationConfig":
        if self.mu.size != self.K:
            raise ValueError(f"mu must have {self.K} states, got {self.mu.size}")

        return self


class ModelParams(BaseModel):
    model_config = DEFAULT_MODEL_CONFIG

    K: int
    pi: NDArray
    A: NDArray
    mu: NDArray
    tau: NDArray


class TraceFixture(BaseModel):
    model_config = DEFAULT_MODEL_CONFIG

    model: ModelParams
    statepath: NDArray
    obs_path: NDArray


def simulate_trace(cfg: SimulationConfig) -> None:
    K, T = cfg.K, cfg.T

    # initial state probability
    pi = np.ones(K) / K

    # transition matrix
    A_raw = np.eye(K) * cfg.A_diag + np.ones((K, K))
    A = A_raw / A_raw.sum(axis=1)[:, np.newaxis]

    # sample state trajectory
    statepath = np.empty(T, dtype=int)
    statepath[0] = np.random.choice(K, p=pi)
    for t in range(1, T):
        statepath[t] = np.random.choice(K, p=A[statepath[t - 1], :])

    # sample observation trajectory
    obs_path = np.random.normal(loc=cfg.mu[statepath], scale=cfg.sigma)

    # serialize
    output_file = SCRATCH / f"{cfg.name}.json"
    model = ModelParams(K=K, pi=pi, A=A, mu=cfg.mu, tau=np.full(K, cfg.sigma) ** -2)
    payload = TraceFixture(model=model, statepath=statepath, obs_path=obs_path)

    output_file.write_text(payload.model_dump_json(), encoding="utf-8")
