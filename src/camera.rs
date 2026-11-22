use glam::Vec3;

use crate::ray::Ray;

pub struct Camera {
    origin: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
    lower_left: Vec3,
}

impl Camera {
    pub fn new(
        eye: Vec3,
        target: Vec3,
        up: Vec3,
        aspect: f32,
        vfov_deg: f32,
    ) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();

        let viewport_h = 2.0 * h;
        let viewport_w = aspect * viewport_h;

        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;

        let lower_left =
            eye - horizontal * 0.5
                - vertical * 0.5
                - w;

        Self {
            origin: eye,
            horizontal,
            vertical,
            lower_left,
        }
    }

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let p = self.lower_left
            + s * self.horizontal
            + t * self.vertical;

        Ray::new(self.origin, p - self.origin)
    }
}
