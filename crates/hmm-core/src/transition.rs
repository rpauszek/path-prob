#[derive(Debug, PartialEq)]
pub enum TransitionError {
    ZeroStates,
    InvalidLength { expected: usize, got: usize },
    NegativeOrNonFinite,
    ZeroRowSum { row: usize },
}

#[derive(Debug)]
#[allow(non_snake_case)]
#[allow(dead_code)]
pub struct TransitionMatrix {
    pub K: usize,
    data: Vec<f64>,
}

#[allow(non_snake_case)]
impl TransitionMatrix {
    pub fn new(K: usize, raw: &[f64]) -> Result<Self, TransitionError> {
        if K == 0 {
            return Err(TransitionError::ZeroStates);
        }

        let expected = K.checked_mul(K).ok_or(TransitionError::InvalidLength {
            expected: (usize::MAX),
            got: (raw.len()),
        })?;
        if raw.len() != expected {
            return Err(TransitionError::InvalidLength {
                expected,
                got: raw.len(),
            });
        }

        if raw.iter().any(|&x| !x.is_finite() || x < 0.0) {
            return Err(TransitionError::NegativeOrNonFinite);
        }

        let mut norm_data = Vec::with_capacity(raw.len());

        for r in 0..K {
            let start = r * K;
            let row = &raw[start..start + K];
            norm_data.extend(normalize_row(row));
        }

        Ok(Self { K, data: norm_data })
    }

    pub fn with_sticky_prior(K: usize, diag_scale: f64) -> Result<Self, TransitionError> {
        let mut raw = Vec::with_capacity(K.saturating_mul(K));
        for row in 0..K {
            for col in 0..K {
                let weight = if row == col { diag_scale } else { 1.0 };
                raw.push(weight);
            }
        }
        Self::new(K, &raw)
    }

    pub fn row(&self, row: usize) -> Option<&[f64]> {
        if row >= self.K {
            return None;
        }
        let start = row * self.K;
        Some(&self.data[start..start + self.K])
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&f64> {
        let row_data = self.row(row)?;
        row_data.get(col)
    }
}

fn normalize_row(data: &[f64]) -> Vec<f64> {
    let sum: f64 = data.iter().sum();
    data.iter().map(|&x| x / sum).collect()
}
