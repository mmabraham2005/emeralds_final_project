
use glam::Vec3;

use crate::material::Material;

#[derive(Debug, Clone)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
    pub u: f32,
    pub v: f32,
    pub facet_id: Option<usize>,
    pub facet_centroid: Option<Vec3>,
}
