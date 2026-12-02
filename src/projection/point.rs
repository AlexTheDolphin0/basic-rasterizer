use std::{
    array::from_fn,
    fmt::Display,
    ops::{Add, AddAssign, Div, DivAssign, Index, Mul, MulAssign, Sub, SubAssign},
    string,
};

use crate::math::matrix::Matrix;

#[derive(Debug, Clone, Copy)]
pub struct Point<const DIMENSION: usize> {
    pub components: [f64; DIMENSION],
}

impl<const DIMENSION: usize> Point<DIMENSION> {
    pub fn new(components: [f64; DIMENSION]) -> Point<DIMENSION> {
        Point { components }
    }
}

impl<const DIMENSION: usize> Index<usize> for Point<DIMENSION> {
    type Output = f64;
    fn index(&self, index: usize) -> &Self::Output {
        &self.components[index]
    }
}

impl<const DIMENSION: usize> Add<Point<DIMENSION>> for Point<DIMENSION> {
    type Output = Point<DIMENSION>;
    fn add(self, rhs: Point<DIMENSION>) -> Point<DIMENSION> {
        Point {
            components: from_fn(|i| self[i] + rhs[i]) as [f64; DIMENSION],
        }
    }
}
impl<const DIMENSION: usize> Sub<Point<DIMENSION>> for Point<DIMENSION> {
    type Output = Point<DIMENSION>;
    fn sub(self, rhs: Point<DIMENSION>) -> Point<DIMENSION> {
        Point {
            components: from_fn(|i| self[i] - rhs[i]) as [f64; DIMENSION],
        }
    }
}
impl<const DIMENSION: usize> Mul<f64> for Point<DIMENSION> {
    type Output = Point<DIMENSION>;
    fn mul(self, rhs: f64) -> Self::Output {
        Point {
            components: from_fn(|i| self[i] * rhs),
        }
    }
}
impl<const DIMENSION: usize> Div<f64> for Point<DIMENSION> {
    type Output = Point<DIMENSION>;
    fn div(self, rhs: f64) -> Self::Output {
        Point {
            components: from_fn(|i| self[i] / rhs),
        }
    }
}
impl<const ROWS: usize, const COLUMNS: usize> Mul<Point<ROWS>> for Matrix<f64, ROWS, COLUMNS> {
    type Output = Point<COLUMNS>;
    fn mul(self, rhs: Point<ROWS>) -> Self::Output {
        Point {
            components: from_fn(|i| {
                let mut sum = 0.0;
                for j in 0..ROWS {
                    sum += self.contents[j][i] * rhs[j];
                }
                sum
            }),
        }
    }
}

impl<const DIMENSION: usize> AddAssign<Point<DIMENSION>> for Point<DIMENSION> {
    fn add_assign(&mut self, rhs: Point<DIMENSION>) {
        for i in 0..DIMENSION {
            self.components[i] += rhs.components[i];
        }
    }
}

impl<const DIMENSION: usize> SubAssign<Point<DIMENSION>> for Point<DIMENSION> {
    fn sub_assign(&mut self, rhs: Point<DIMENSION>) {
        for i in 0..DIMENSION {
            self.components[i] -= rhs.components[i];
        }
    }
}

impl<const DIMENSION: usize> MulAssign<f64> for Point<DIMENSION> {
    fn mul_assign(&mut self, rhs: f64) {
        for i in 0..DIMENSION {
            self.components[i] *= rhs;
        }
    }
}

impl<const DIMENSION: usize> DivAssign<f64> for Point<DIMENSION> {
    fn div_assign(&mut self, rhs: f64) {
        for i in 0..DIMENSION {
            self.components[i] /= rhs;
        }
    }
}

impl<const ROWS: usize, const COLUMNS: usize> MulAssign<Matrix<f64, ROWS, COLUMNS>>
    for Point<ROWS>
{
    fn mul_assign(&mut self, rhs: Matrix<f64, ROWS, COLUMNS>) {
        for i in 0..ROWS {
            let mut sum = 0.0;
            for j in 0..ROWS {
                sum += rhs.contents[j][i] * self[j];
            }
            self.components[i] = sum;
        }
    }
}

impl<const DIMENSION: usize> PartialEq<Point<DIMENSION>> for Point<DIMENSION> {
    fn eq(&self, other: &Point<DIMENSION>) -> bool {
        for i in 0..DIMENSION {
            if self.components[i] != other.components[i] {
                return false;
            }
        }
        true
    }
    fn ne(&self, other: &Point<DIMENSION>) -> bool {
        for i in 0..DIMENSION {
            if self.components[i] == other.components[i] {
                return false;
            }
        }
        true
    }
}
impl<const DIMENSION: usize> Display for Point<DIMENSION> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut string = String::new();
        string += "(";
        for i in 0..DIMENSION {
            if i != 0 {
                string += ","
            };
            string += &self.components[i].to_string();
        }
        string += ")";
        write!(f, "{}", string)
    }
}
