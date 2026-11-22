
mod ray;
mod camera;
mod film;
mod transform;
mod material;
mod light;
mod hit;
mod shape;
mod sphere;
mod texture;
mod plane;
mod scene;
mod renderer;
mod triangle;
mod poly_mesh;
mod obj_loader;

use glam::Vec3;

use camera::Camera;
use film::Film;
use light::Light;
use material::Material;
use plane::Plane;
use poly_mesh::{PolyMesh, TriangleIndices};
use renderer::render;
use scene::Scene;
use transform::Transform;
use std::sync::Arc;
use sphere::Sphere;


fn main() {
    
}
