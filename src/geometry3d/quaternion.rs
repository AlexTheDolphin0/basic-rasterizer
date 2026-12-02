use std::{
    fmt::Display,
    ops::{Add, Div, Mul, MulAssign, Neg, Sub},
};

use crate::{math::matrix::Matrix, projection::point::Point};

#[derive(Debug, Clone, Copy)]
pub struct Quaternion {
    real: f64,
    i: f64,
    j: f64,
    k: f64,
}
impl Quaternion {
    pub fn sqnorm(self) -> f64 {
        self.real * self.real + self.i * self.i + self.j * self.j + self.k * self.k
    }
    pub fn norm(self) -> f64 {
        f64::sqrt(self.sqnorm())
    }
    pub fn inv(self) -> Quaternion {
        let inv_sqnorm = 1.0 / self.sqnorm();
        Quaternion {
            real: self.real * inv_sqnorm,
            i: -self.i * inv_sqnorm,
            j: -self.j * inv_sqnorm,
            k: -self.k * inv_sqnorm,
        }
    }
    pub fn imag(self) -> Quaternion {
        Quaternion { real: 0.0, ..self }
    }
    pub fn exp(self) -> Quaternion {
        let imag = self.imag();
        let imag_norm = imag.norm();
        (Quaternion::ONE * imag_norm.cos() + imag * imag_norm.sin() / imag_norm)
            * f64::exp(self.real)
    }
    pub fn to_mat(self) -> Matrix<f64, 3, 3> {
        Matrix {
            contents: [
                [
                    2.0 * (self.real * self.real + self.i * self.i) - 1.0,
                    2.0 * (self.i * self.j - self.real * self.k),
                    2.0 * (self.i * self.k + self.real * self.j),
                ],
                [
                    2.0 * (self.i * self.j + self.real * self.k),
                    2.0 * (self.real * self.real + self.j * self.j) - 1.0,
                    2.0 * (self.j * self.k - self.real * self.i),
                ],
                [
                    2.0 * (self.i * self.k - self.real * self.j),
                    2.0 * (self.j * self.k + self.real * self.i),
                    2.0 * (self.real * self.real + self.k * self.k) - 1.0,
                ],
            ],
        }
    }
    pub fn to_point(self) -> Point<3> {
        Point::new([self.i, self.j, self.k])
    }
    pub fn from_point(point: Point<3>) -> Quaternion {
        Quaternion {
            real: 0.0,
            i: point[0],
            j: point[1],
            k: point[2],
        }
    }
    pub fn rotate(self, point: Point<3>) -> Point<3> {
        Quaternion::to_point(self.inv() * Quaternion::from_point(point) * self)
    }
    pub fn normalize(self) -> Quaternion {
        self / self.norm()
    }
    pub fn angle(self) -> f64 {
        2.0 * f64::atan2(
            f64::sqrt(self.i * self.i + self.j * self.j + self.k * self.k),
            self.real,
        )
    }
    pub const ZERO: Quaternion = Quaternion {
        real: 0.0,
        i: 0.0,
        j: 0.0,
        k: 0.0,
    };
    pub const ONE: Quaternion = Quaternion {
        real: 1.0,
        ..Quaternion::ZERO
    };
    pub const I: Quaternion = Quaternion {
        i: 1.0,
        ..Quaternion::ZERO
    };
    pub const J: Quaternion = Quaternion {
        j: 1.0,
        ..Quaternion::ZERO
    };
    pub const K: Quaternion = Quaternion {
        k: 1.0,
        ..Quaternion::ZERO
    };
}
impl Add<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn add(self, rhs: Quaternion) -> Self::Output {
        Quaternion {
            real: self.real + rhs.real,
            i: self.i + rhs.i,
            j: self.j + rhs.j,
            k: self.k + rhs.k,
        }
    }
}
impl Sub<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn sub(self, rhs: Quaternion) -> Self::Output {
        Quaternion {
            real: self.real - rhs.real,
            i: self.i - rhs.i,
            j: self.j - rhs.j,
            k: self.k - rhs.k,
        }
    }
}
impl Mul<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: Quaternion) -> Self::Output {
        Quaternion {
            real: self.real * rhs.real - self.i * rhs.i - self.j * rhs.j - self.k * rhs.k,
            i: self.real * rhs.i + self.i * rhs.real + self.j * rhs.k - self.k * rhs.j,
            j: self.real * rhs.j - self.i * rhs.k + self.j * rhs.real + self.k * rhs.i,
            k: self.real * rhs.k + self.i * rhs.j - self.j * rhs.i + self.k * rhs.real,
        }
    }
}
impl Div<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn div(self, rhs: Quaternion) -> Self::Output {
        self * rhs.inv()
    }
}
impl Mul<f64> for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: f64) -> Self::Output {
        Quaternion {
            real: self.real * rhs,
            i: self.i * rhs,
            j: self.j * rhs,
            k: self.k * rhs,
        }
    }
}
impl Div<f64> for Quaternion {
    type Output = Quaternion;
    fn div(self, rhs: f64) -> Self::Output {
        Quaternion {
            real: self.real / rhs,
            i: self.i / rhs,
            j: self.j / rhs,
            k: self.k / rhs,
        }
    }
}
impl Neg for Quaternion {
    type Output = Quaternion;
    fn neg(self) -> Self::Output {
        Quaternion {
            real: -self.real,
            i: -self.i,
            j: -self.j,
            k: -self.k,
        }
    }
}
impl MulAssign<Quaternion> for Quaternion {
    fn mul_assign(&mut self, rhs: Quaternion) {
        let real = self.real * rhs.real - self.i * rhs.i - self.j * rhs.j - self.k * rhs.k;
        let i = self.real * rhs.i + self.i * rhs.real + self.j * rhs.k - self.k * rhs.j;
        let j = self.real * rhs.j - self.i * rhs.k + self.j * rhs.real + self.k * rhs.i;
        let k = self.real * rhs.k + self.i * rhs.j - self.j * rhs.k + self.k * rhs.real;
        self.real = real;
        self.i = i;
        self.j = j;
        self.k = k;
    }
}
impl PartialEq<Quaternion> for Quaternion {
    fn eq(&self, other: &Quaternion) -> bool {
        self.real == other.real && self.i == other.i && self.j == other.j && self.k == other.k
    }
    fn ne(&self, other: &Quaternion) -> bool {
        self.real != other.real && self.i != other.i && self.j != other.j && self.k != other.k
    }
}

impl Display for Quaternion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}+{}i+{}j+{}k", self.real, self.i, self.j, self.k)
    }
}

#[cfg(test)]
mod tests {
    use std::f64;

    use super::*;

    #[test]
    fn test_unit_mul() {
        assert!(Quaternion::ONE * Quaternion::I == Quaternion::I);
        assert!(Quaternion::ONE * Quaternion::J == Quaternion::J);
        assert!(Quaternion::ONE * Quaternion::K == Quaternion::K);
        assert!(Quaternion::I * Quaternion::ONE == Quaternion::I);
        assert!(Quaternion::J * Quaternion::ONE == Quaternion::J);
        assert!(Quaternion::K * Quaternion::ONE == Quaternion::K);
    }
    #[test]
    fn test_imaginary_multiplication() {
        assert!(Quaternion::I * Quaternion::I == -Quaternion::ONE);
        assert!(Quaternion::J * Quaternion::J == -Quaternion::ONE);
        assert!(Quaternion::K * Quaternion::K == -Quaternion::ONE);
        assert!(Quaternion::I * Quaternion::J == Quaternion::K);
        assert!(Quaternion::J * Quaternion::K == Quaternion::I);
        assert!(Quaternion::K * Quaternion::I == Quaternion::J);
    }
    #[test]
    fn test_anticommutativity_mul() {
        assert!(Quaternion::I * Quaternion::J == -Quaternion::J * Quaternion::I);
        assert!(Quaternion::J * Quaternion::K == -Quaternion::K * Quaternion::J);
        assert!(Quaternion::K * Quaternion::I == -Quaternion::I * Quaternion::K);
    }
}
