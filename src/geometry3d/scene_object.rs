use crate::geometry3d::{model::Model, transform::Transform};

#[derive(Debug, Clone)]
pub struct SceneObject {
    pub model: Model,
    pub transform: Transform,
}
