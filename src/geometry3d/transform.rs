use crate::{
    geometry3d::{quaternion::Quaternion, transform},
    projection::point::Point,
};

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub position: Point<3>,
    pub orientation: Quaternion,
}
impl Transform {
    pub fn transform_point(self, point: Point<3>) -> Point<3> {
        self.orientation.rotate(point) + self.position
    }
}
