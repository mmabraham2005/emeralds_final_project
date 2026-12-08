use crate::hit::Hit;
use crate::ray::Ray;

pub trait Shape: Send + Sync {
    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit>;
}