use glam::Vec3;

use crate::hit::Hit;
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::Shape;
use crate::transform::Transform;

pub struct Sphere {
    transform: Transform,
    material: Material,
}

impl Sphere {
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

impl Shape for Sphere {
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

        let oc = local_ray.origin();

        let a = local_ray
            .direction()
            .dot(local_ray.direction());

        let b = 2.0 * oc.dot(local_ray.direction());

        let c = oc.dot(oc) - 1.0;

        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();

        let mut t =
            (-b - sqrt_d)/(2.0 * a);

        if t < t_min || t > t_max {
            t = (-b + sqrt_d)/(2.0 * a);

            if t < t_min || t > t_max {
                return None;
            }
        }

        let local_point =
            local_ray.position(t);

        let local_normal =
            local_point.normalize();


        let longitude = local_point.z.atan2(local_point.x);
        let latitude = local_point.y.clamp(-1.0, 1.0).asin();

        let u = 1.0 - (longitude + std::f32::consts::PI)/(2.0 * std::f32::consts::PI);

        let v = (std::f32::consts::FRAC_PI_2 - latitude)/std::f32::consts::PI;

        let world_point =
            self.transform.point_to_world(local_point);

        let world_normal =
            self.transform.normal_to_world(local_normal);

        let world_t = {
            let denominator = ray
                .direction()
                .dot(ray.direction());

            let difference =
                world_point - ray.origin();

            difference.dot(ray.direction())/denominator
        };

        if world_t < t_min || world_t > t_max {
            return None;
        }

        Some(Hit {
            t: world_t,
            point: world_point,
            normal: world_normal,
            material: self.material.clone(),
            u,
            v,
            facet_id: None,
            facet_centroid: None,
        })
    }
}