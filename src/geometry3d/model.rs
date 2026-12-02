use crate::{math::matrix::Matrix, projection::point::Point};
use std::{
    array::from_fn,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign},
};

#[derive(Debug, Clone)]
pub struct Model {
    pub triangles: Vec<[Point<3>; 3]>,
}

impl Add<Point<3>> for Model {
    type Output = Model;
    fn add(self, rhs: Point<3>) -> Self::Output {
        let mut triangles = vec![];
        for triangle in self.triangles {
            triangles.push(from_fn(|i| triangle[i] + rhs))
        }
        Model { triangles }
    }
}
impl Sub<Point<3>> for Model {
    type Output = Model;
    fn sub(self, rhs: Point<3>) -> Self::Output {
        let mut triangles = vec![];
        for triangle in self.triangles {
            triangles.push(from_fn(|i| triangle[i] - rhs))
        }
        Model { triangles }
    }
}
impl Mul<f64> for Model {
    type Output = Model;
    fn mul(self, rhs: f64) -> Self::Output {
        let mut triangles = vec![];
        for triangle in self.triangles {
            triangles.push(from_fn(|i| triangle[i] * rhs))
        }
        Model { triangles }
    }
}
impl Div<f64> for Model {
    type Output = Model;
    fn div(self, rhs: f64) -> Self::Output {
        let mut triangles = vec![];
        for triangle in self.triangles {
            triangles.push(from_fn(|i| triangle[i] / rhs))
        }
        Model { triangles }
    }
}
impl Mul<Model> for Matrix<f64, 3, 3> {
    type Output = Model;
    fn mul(self, rhs: Model) -> Self::Output {
        let mut triangles = vec![];
        for triangle in rhs.triangles {
            triangles.push(from_fn(|i| self * triangle[i]));
        }
        Model { triangles }
    }
}

impl AddAssign<Point<3>> for Model {
    fn add_assign(&mut self, rhs: Point<3>) {
        for triangle in &mut self.triangles {
            triangle[0] += rhs;
            triangle[1] += rhs;
            triangle[2] += rhs;
        }
    }
}

impl SubAssign<Point<3>> for Model {
    fn sub_assign(&mut self, rhs: Point<3>) {
        for triangle in &mut self.triangles {
            triangle[0] -= rhs;
            triangle[1] -= rhs;
            triangle[2] -= rhs;
        }
    }
}
impl MulAssign<f64> for Model {
    fn mul_assign(&mut self, rhs: f64) {
        for triangle in &mut self.triangles {
            triangle[0] *= rhs;
            triangle[1] *= rhs;
            triangle[2] *= rhs;
        }
    }
}
impl DivAssign<f64> for Model {
    fn div_assign(&mut self, rhs: f64) {
        for triangle in &mut self.triangles {
            triangle[0] /= rhs;
            triangle[1] /= rhs;
            triangle[2] /= rhs;
        }
    }
}
impl MulAssign<Matrix<f64, 3, 3>> for Model {
    fn mul_assign(&mut self, rhs: Matrix<f64, 3, 3>) {
        for triangle in &mut self.triangles {
            triangle[0] *= rhs;
            triangle[1] *= rhs;
            triangle[2] *= rhs;
        }
    }
}
