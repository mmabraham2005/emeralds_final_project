use crate::hit::Hit;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;

pub trait Shape: Send + Sync {
    fn transform(&self) -> &Transform;

    fn material(&self) -> &Material;

    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit>;
}