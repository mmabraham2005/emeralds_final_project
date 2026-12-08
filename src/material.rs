
use glam::Vec3;

#[derive(Debug, Clone)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,

    pub refractive_index: f32,
    pub ior_rgb: Vec3,
    pub absorption: Vec3,
}

impl Material {
    pub fn new(
        diffuse: Vec3,
        specular: Vec3,
        shininess: f32,
    ) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
            refractive_index: 1.0,
            ior_rgb: Vec3::ONE,
            absorption: Vec3::ZERO,
        }
    }

    pub fn with_dispersion(
        mut self,
        red: f32,
        green: f32,
        blue: f32,
    ) -> Self {
        self.ior_rgb = Vec3::new(red, green, blue);
        self.refractive_index = green;
        self
    }

    pub fn with_absorption(mut self, absorption: Vec3) -> Self {
        self.absorption = absorption;
        self
    }
}
