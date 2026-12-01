use glam::Vec3;

use crate::hit::Hit;
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::Shape;
use crate::transform::Transform;

pub struct Plane {
    transform: Transform,
    material: Material,
}

impl Plane {
    pub fn new(
        transform: Transform,
        material: Material,
    ) -> Self {
        Self {
            transform,
            material,
        }
    }
}

impl Shape for Plane {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }

    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit> {
        let local_origin =
            self.transform.point_to_local(ray.origin());

        let local_direction =
            self.transform.vector_to_local(ray.direction());

        let local_ray =
            Ray::new(local_origin, local_direction);

        if local_ray.direction().y.abs() < 1e-6 {
            return None;
        }

        let t =
            -local_ray.origin().y/local_ray.direction().y;

        if t < 0.0 {
            return None;
        }

        let local_point =
            local_ray.position(t);

        let local_normal =
            Vec3::new(0.0, 1.0, 0.0);

        let world_point =
            self.transform.point_to_world(local_point);

        let world_normal =
            self.transform.normal_to_world(local_normal);

        let denominator =
            ray.direction().dot(ray.direction());

        let world_t =
            (world_point - ray.origin())
                .dot(ray.direction())/denominator;

        if world_t < t_min || world_t > t_max {
            return None;
        }

        Some(Hit {
            t: world_t,
            point: world_point,
            normal: world_normal,
            material: self.material.clone(),
            u: 0.0,
            v: 0.0,
            facet_id: None,
            facet_centroid: None,
        })
    }
}