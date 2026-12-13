#[derive(Debug)]
#[allow(non_snake_case)]
#[allow(dead_code)]
pub struct TransitionMatrix {
    pub K: usize,
    data: Vec<f64>,
}

#[allow(non_snake_case)]
impl TransitionMatrix {
    pub fn new(K: usize, raw: &[f64]) -> Self {
        let mut norm_data = Vec::with_capacity(raw.len());

        for k in 0..K {
            let start = k * K;
            let row = &raw[start..start + K];
            norm_data.extend(normalize_row(row));
        }

        Self { K, data: norm_data }
    }

    pub fn row(&self, row: usize) -> Option<&[f64]> {
        if row >= self.K {
            return None;
        }
        let start = row * self.K;
        Some(&self.data[start..start + self.K])
    }
}

fn normalize_row(data: &[f64]) -> Vec<f64> {
    let sum: f64 = data.iter().sum();
    data.iter().map(|&x| x / sum).collect()
}
