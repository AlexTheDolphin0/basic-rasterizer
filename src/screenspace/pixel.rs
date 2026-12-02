use std::ops::{Add, Sub};

use crate::projection::point::Point;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pixel {
    pub x: i64,
    pub y: i64,
}
impl Pixel {
    pub fn dot(self, other: Pixel) -> i64 {
        (self.x * other.x) + (self.y * other.y)
    }
    pub fn wedge(self, other: Pixel) -> i64 {
        (self.x * other.y) - (self.y * other.x)
    }
    pub fn from_index_and_dimensions(index: usize, dimensions: (usize, usize)) -> Pixel {
        Pixel {
            x: (index % dimensions.0) as i64,
            y: (index / dimensions.0) as i64,
        }
    }
    pub fn to_index(self, dimensions: (usize, usize)) -> usize {
        return (self.y * dimensions.0 as i64 + self.x) as usize;
    }
    pub fn from_point(point: Point<2>) -> Pixel {
        Pixel {
            x: point[0] as i64,
            y: point[1] as i64,
        }
    }
}
impl Add<Pixel> for Pixel {
    type Output = Pixel;

    fn add(self, rhs: Pixel) -> Self::Output {
        Pixel {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Sub<Pixel> for Pixel {
    type Output = Pixel;

    fn sub(self, rhs: Pixel) -> Self::Output {
        Pixel {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
