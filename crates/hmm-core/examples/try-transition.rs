use hmm_core::transition::TransitionMatrix;

use std::{eprint, println};

#[allow(non_snake_case)]
fn main() {
    println!("hello");

    let raw = [
        4.0, 1.0, // state 0 transitions
        1.0, 3.0, // state 1 transitions
    ];
    println!("{:?}", raw);
    let A = match TransitionMatrix::new(2, &raw) {
        Ok(m) => m,
        Err(err) => {
            eprint!("failed to build TransitionMatrix: {:?}", err);
            return;
        }
    };
    println!("{:?}", A);

    let row = A.row(1);
    println!("{:?}", row);

    let A = match TransitionMatrix::with_sticky_prior(3, 5.2) {
        Ok(m) => m,
        Err(err) => {
            eprint!("failed to build TransitionMatrix: {:?}", err);
            return;
        }
    };
    println!("{:?}", A);

    let val = A.get(0, 1);
    println!("{:?}", val);

    // error on wrong shape input
    let raw = [4.0, 1.0, 1.0];
    let _A = match TransitionMatrix::new(2, &raw) {
        Ok(m) => m,
        Err(err) => {
            eprint!("failed to build TransitionMatrix: {:?}", err);
            return;
        }
    };
}
