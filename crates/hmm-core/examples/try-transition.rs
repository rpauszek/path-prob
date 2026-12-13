use hmm_core::transition::TransitionMatrix;

use std::println;

#[allow(non_snake_case)]
fn main() {
    println!("hello");

    let raw = [
        4.0, 1.0, // state 0 transitions
        1.0, 3.0, // state 1 transitions
    ];
    println!("{:?}", raw);
    let _A = TransitionMatrix::new(2, &raw);
    println!("{:?}", _A);
}
