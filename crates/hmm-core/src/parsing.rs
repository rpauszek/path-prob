use serde::Deserialize;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HmmError {
    #[error("failed to read trace file '{path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("filed to parse trace JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("dimension mismatch: expected K={expected}, got mu len={actual}")]
    DimensionMismatch { expected: usize, actual: usize },
}

#[derive(Debug, Clone, Deserialize)]
#[allow(non_snake_case)]
pub struct ModelParams {
    pub K: usize,
    pub pi: Vec<f64>,
    pub A: Vec<Vec<f64>>,
    pub mu: Vec<f64>,
    pub tau: Vec<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TraceFixture {
    pub model: ModelParams,
    pub statepath: Vec<usize>,
    pub obs_path: Vec<f64>,
}

pub fn load_fixture(path: impl AsRef<Path>) -> Result<TraceFixture, HmmError> {
    let path_ref = path.as_ref();
    let raw = fs::read_to_string(path_ref).map_err(|source| HmmError::Io {
        path: path_ref.display().to_string(),
        source,
    })?;

    let fixture: TraceFixture = serde_json::from_str(&raw)?;

    if fixture.model.mu.len() != fixture.model.K {
        return Err(HmmError::DimensionMismatch {
            expected: fixture.model.K,
            actual: fixture.model.mu.len(),
        });
    }

    Ok(fixture)
}
