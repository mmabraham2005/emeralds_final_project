
use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct TriangleHit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,

    pub alpha: f32,
    pub beta: f32,
    pub gamma: f32,
}

pub struct Triangle;

impl Triangle {
    pub fn hit(
        origin: Vec3,
        direction: Vec3,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        normal_a: Vec3,
        normal_b: Vec3,
        normal_c: Vec3,
    ) -> Option<TriangleHit> {
        let epsilon = 0.000001;

        let edge1 = b - a;
        let edge2 = c - a;

        let h = direction.cross(edge2);
        let determinant = edge1.dot(h);

        if determinant.abs() < epsilon {
            return None;
        }

        let inverse_determinant = 1.0/determinant;

        let s = origin - a;
        let beta = inverse_determinant * s.dot(h);

        if beta < 0.0 || beta > 1.0 {
            return None;
        }

        let q = s.cross(edge1);
        let gamma = inverse_determinant * direction.dot(q);

        if gamma < 0.0 || beta + gamma > 1.0 {
            return None;
        }

        let t = inverse_determinant * edge2.dot(q);

        if t <= epsilon {
            return None;
        }

        let alpha = 1.0 - beta - gamma;

        let point = origin + t * direction;

        let interpolated_normal =
            alpha * normal_a +
            beta * normal_b +
            gamma * normal_c;

        let normal = if interpolated_normal.length_squared() > epsilon * epsilon {
            interpolated_normal.normalize()
        } else {
            edge1.cross(edge2).normalize()
        };

        Some(TriangleHit {
            t,
            point,
            normal,
            alpha,
            beta,
            gamma,
        })
    }
}
