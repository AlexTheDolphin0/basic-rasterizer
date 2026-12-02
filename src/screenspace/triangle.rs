use crate::screenspace::pixel::Pixel;
use std::cmp::{max, min};

#[derive(Debug, Clone, Copy)]
pub struct Triangle(pub Pixel, pub Pixel, pub Pixel);

impl Triangle {
    pub fn is_pixel_inside(self, pixel: Pixel) -> bool {
        (Pixel::wedge(self.1 - self.0, pixel - self.0)) >= 0
            && (Pixel::wedge(self.2 - self.1, pixel - self.1)) >= 0
            && (Pixel::wedge(self.0 - self.2, pixel - self.2)) >= 0
    }
    pub fn bounding_box(self, dimensions: (usize, usize)) -> Vec<(usize, usize)> {
        fn bounded_min_3(values: (i64, i64, i64), bounds: (usize, usize)) -> usize {
            let minimum_value = min(values.0, min(values.1, values.2));
            min(max(bounds.0 as i64, minimum_value), bounds.1 as i64) as usize
        }
        fn bounded_max_3(values: (i64, i64, i64), bounds: (usize, usize)) -> usize {
            let maximum_value = max(values.0, max(values.1, values.2));
            min(max(bounds.0 as i64, maximum_value), bounds.1 as i64) as usize
        }
        let start = (
            bounded_min_3((self.0.x, self.1.x, self.2.x), (0, dimensions.0)),
            bounded_min_3((self.0.y, self.1.y, self.2.y), (0, dimensions.1)),
        );
        let end = (
            bounded_max_3((self.0.x, self.1.x, self.2.x), (0, dimensions.0)),
            bounded_max_3((self.0.y, self.1.y, self.2.y), (0, dimensions.1)),
        );
        let mut positions = Vec::new();
        for i in start.0..end.0 {
            for j in start.1..end.1 {
                positions.push((i, j));
            }
        }
        positions
    }
    pub fn interpolate_depth(self, depth_map: (f64, f64, f64), pixel: Pixel) -> f64 {
        let weights = (
            Pixel::wedge(pixel - self.1, self.2 - self.1) as f64,
            Pixel::wedge(pixel - self.2, self.0 - self.2) as f64,
            Pixel::wedge(pixel - self.0, self.1 - self.0) as f64,
        );
        let total = weights.0 + weights.1 + weights.2;
        let normalized_weights = (weights.0 / total, weights.1 / total, weights.2 / total);
        depth_map.0 * normalized_weights.0
            + depth_map.1 * normalized_weights.1
            + depth_map.2 * normalized_weights.2
    }
}
