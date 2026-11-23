
use glam::Vec3;
use std::sync::Arc;

use crate::texture::Texture;

#[derive(Debug, Clone)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    pub texture: Option<Arc<Texture>>,

    // Optical properties
    pub refractive_index: f32,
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
            texture: None,
            refractive_index: 1.0,
            absorption: Vec3::ZERO,
        }
    }

    pub fn lambert(diffuse: Vec3) -> Self {
        Self {
            diffuse,
            specular: Vec3::ZERO,
            shininess: 1.0,
            texture: None,
            refractive_index: 1.0,
            absorption: Vec3::ZERO,
        }
    }

    pub fn with_texture(mut self, texture: Arc<Texture>) -> Self {
        self.texture = Some(texture);
        self
    }

    pub fn with_refractive_index(mut self, index: f32) -> Self {
        self.refractive_index = index;
        self
    }

    pub fn with_absorption(mut self, absorption: Vec3) -> Self {
        self.absorption = absorption;
        self
    }
}
