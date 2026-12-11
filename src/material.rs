
use glam::Vec3;

// Defines the optical and surface properties of an object.
#[derive(Debug, Clone)]
pub struct Material {
    // Base RGB color used for diffuse surface lighting.
    pub diffuse: Vec3,

    // RGB color and strength of specular reflections (highlights).
    pub specular: Vec3,

    // Controls the sharpness of specular highlights.
    // Higher values produce smaller, sharper highlights.
    pub shininess: f32,

    // General index of refraction used by lighting calculations
    // that do not need separate RGB indices.
    pub refractive_index: f32,

    // Separate indices of refraction for red, green, and blue.
    // Different values approximate dispersion because each
    // color channel bends by a slightly different amount.
    pub ior_rgb: Vec3,

    // RGB absorption coefficients.
    // Higher values cause more of that color channel's light
    // to be absorbed as it travels through the material.
    pub absorption: Vec3,
}

impl Material {

    // Create a new material with its basic surface properties.
    //
    // By default, the material is treated as non-refractive:
    // IOR = 1.0 and absorption = 0.0.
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

    // Set separate indices of refraction for the RGB channels.
    //
    // red: IOR for red light.
    // green: IOR for green light.
    // blue: IOR for blue light.
    //
    // This allows the renderer to approximate dispersion by
    // tracing each color channel with a different refractive index.
    pub fn with_dispersion(
        mut self,
        red: f32,
        green: f32,
        blue: f32,
    ) -> Self {
        self.ior_rgb = Vec3::new(red, green, blue);

        // Use the green channel's IOR as the general refractive index
        // for calculations that use a single IOR value.
        self.refractive_index = green;

        self
    }

    // Set the RGB absorption coefficients for the material.
    // These values are used by the renderer's Beer-Lambert attenuation.
    pub fn with_absorption(mut self, absorption: Vec3) -> Self {
        self.absorption = absorption;
        self
    }
}
