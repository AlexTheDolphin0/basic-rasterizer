use std::{array::from_fn, collections::VecDeque, fmt::Display};

use crate::math::permutations::Parity::{EVEN, ODD};

#[derive(Debug, Clone, Copy)]
pub struct Permutation<const ORDER: usize> {
    pub code: usize,
}
impl<const ORDER: usize> Permutation<ORDER> {
    pub fn lehmer(self) -> [usize; ORDER] {
        let mut lehmer_code = [0; ORDER];
        let mut current = self.code;
        for i in 0..ORDER {
            lehmer_code[ORDER - i - 1] = current % (i + 1);
            current /= i + 1;
        }
        lehmer_code
    }
    pub fn cycle(self) -> [usize; ORDER] {
        let mut ret = self.lehmer();
        let options: [usize; ORDER] = from_fn(|i| i);
        let mut remaining_options = VecDeque::from(options);
        for i in 0..ORDER {
            let index = ret[i];
            ret[i] = remaining_options[index];
            remaining_options.remove(index);
        }
        ret
    }
    pub fn sign(self) -> Parity {
        let sum: usize = self.lehmer().iter().sum();
        if sum % 2 == 0 { EVEN } else { ODD }
    }
    pub fn from_cycle(cycle: [usize; ORDER]) -> Permutation<ORDER> {
        //[TODO]: This formula is even more wrong
        let mut code = 0;
        for i in 0..ORDER {
            code += cycle[i] * (factorial(i as u8) as usize);
        }
        Permutation { code }
    }
    pub fn from_code(code: usize) -> Permutation<ORDER> {
        Permutation { code }
    }
}
impl<const ORDER: usize> Display for Permutation<ORDER> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut string = String::new();
        string += &self.code.to_string();
        string += ": (";
        let cycle = self.cycle();
        for i in 0..ORDER {
            if i != 0 {
                string += ", "
            }
            string += &cycle[i].to_string();
        }
        string += ")";
        write!(f, "{}", string)
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Parity {
    EVEN = 1,
    ODD = -1,
}
impl Display for Parity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                EVEN => "even",
                ODD => "odd",
            },
        )
    }
}

pub fn factorial(n: u8) -> u128 {
    let mut ret: u128 = 1;
    for i in 1..=n {
        ret *= i as u128;
    }
    ret
}
