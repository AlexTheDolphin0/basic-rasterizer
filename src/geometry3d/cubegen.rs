use std::array::from_fn;

use crate::{geometry3d::model::Model, projection::point::Point};

pub fn cube() -> Model {
    let mut triangles = vec![];
    for axis in 0..3 {
        triangles.push([
            Point::new([0.0, 0.0, 0.0]),
            Point::new(from_fn(|i| if i == (axis + 1) % 3 { 1.0 } else { 0.0 }) as [f64; 3]),
            Point::new(from_fn(|i| if i != axis { 1.0 } else { 0.0 }) as [f64; 3]),
        ]);
        triangles.push([
            Point::new([0.0, 0.0, 0.0]),
            Point::new(from_fn(|i| if i != axis { 1.0 } else { 0.0 }) as [f64; 3]),
            Point::new(from_fn(|i| if i == (axis + 2) % 3 { 1.0 } else { 0.0 }) as [f64; 3]),
        ]);
    }
    for axis in 0..3 {
        triangles.push([
            Point::new([1.0, 1.0, 1.0]),
            Point::new(from_fn(|i| if i != axis { 0.0 } else { 1.0 }) as [f64; 3]),
            Point::new(from_fn(|i| if i == (axis + 1) % 3 { 0.0 } else { 1.0 }) as [f64; 3]),
        ]);
        triangles.push([
            Point::new([1.0, 1.0, 1.0]),
            Point::new(from_fn(|i| if i == (axis + 2) % 3 { 0.0 } else { 1.0 }) as [f64; 3]),
            Point::new(from_fn(|i| if i != axis { 0.0 } else { 1.0 }) as [f64; 3]),
        ]);
    }
    Model { triangles }
}
