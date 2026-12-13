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
        let data = raw.to_vec();

        Self { K, data }
    }
}
