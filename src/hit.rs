use glam::Vec3;

use crate::material::Material;

#[derive(Debug, Clone)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
    pub facet_centroid: Option<Vec3>,
}