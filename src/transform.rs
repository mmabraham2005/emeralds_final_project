use glam::{Mat4, Quat, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    matrix: Mat4,
    inverse: Mat4,
}

impl Transform {
    pub fn identity() -> Self {
        Self {
            matrix: Mat4::IDENTITY,
            inverse: Mat4::IDENTITY,
        }
    }

    pub fn new(
        translation: Vec3,
        rotation: Vec3,
        scale: Vec3,
    ) -> Self {
        let rotation = Quat::from_euler(
            glam::EulerRot::XYZ,
            rotation.x,
            rotation.y,
            rotation.z,
        );

        let matrix =
            Mat4::from_scale_rotation_translation(
                scale,
                rotation,
                translation,
            );

        let inverse = matrix.inverse();

        Self { matrix, inverse }
    }

    pub fn matrix(&self) -> Mat4 {
        self.matrix
    }

    pub fn inverse(&self) -> Mat4 {
        self.inverse
    }

    pub fn point_to_local(&self, point: Vec3) -> Vec3 {
        self.inverse.transform_point3(point)
    }

    pub fn vector_to_local(&self, vector: Vec3) -> Vec3 {
        self.inverse.transform_vector3(vector)
    }

    pub fn point_to_world(&self, point: Vec3) -> Vec3 {
        self.matrix.transform_point3(point)
    }

    pub fn vector_to_world(&self, vector: Vec3) -> Vec3 {
        self.matrix.transform_vector3(vector)
    }

    pub fn normal_to_world(&self, normal: Vec3) -> Vec3 {
        self.inverse.transpose()
            .transform_vector3(normal)
            .normalize()
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}