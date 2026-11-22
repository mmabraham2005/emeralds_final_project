use crate::hit::Hit;
use crate::light::Light;
use crate::ray::Ray;
use crate::shape::Shape;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add_shape<S: Shape + 'static>(
        &mut self,
        shape: S,
    ) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit> {
        let mut closest = t_max;
        let mut closest_hit = None;

        for shape in &self.shapes {
            if let Some(hit) =
                shape.hit(ray, t_min, closest)
            {
                closest = hit.t;
                closest_hit = Some(hit);
            }
        }

        closest_hit
    }

    pub fn any_hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> bool {
        for shape in &self.shapes {
            if shape.hit(ray, t_min, t_max).is_some() {
                return true;
            }
        }

        false
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}