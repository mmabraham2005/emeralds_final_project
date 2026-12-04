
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
mod gemstone;
mod refraction;

use glam::Vec3;

use camera::Camera;
use film::Film;
use gemstone::Gemstone;
use light::Light;
use material::Material;
use renderer::render;
use scene::Scene;
use transform::Transform;
use std::f32::consts::TAU;

fn main() {

    let mut scene = Scene::new();

    let emerald_materials = [
    (
        Vec3::new(0.85, 0.025, 0.025),
        Vec3::new(0.02, 0.15, 0.15),
    ),
    (
        Vec3::new(0.85, 0.65, 0.02),
        Vec3::new(0.02, 0.02, 0.15),
    ),
    (
        Vec3::new(0.025, 0.08, 0.85),
        Vec3::new(0.15, 0.10, 0.02),
    ),
    (
        Vec3::new(0.02, 0.45, 0.12),
        Vec3::new(0.08, 0.025, 0.06),
    ),
    (
        Vec3::new(0.02, 0.65, 0.70),
        Vec3::new(0.12, 0.02, 0.02),
    ),
    (
        Vec3::new(0.45, 0.04, 0.75),
        Vec3::new(0.03, 0.12, 0.02),
    ),
    (
        Vec3::new(0.80, 0.80, 0.80),
        Vec3::new(0.01, 0.01, 0.01),
    ),
];

let radius = 3.2;
let scale = 0.55;

for (i, (diffuse, absorption)) in emerald_materials.iter().enumerate() {
    let angle = TAU * i as f32 / 7.0;

    let x = radius * angle.cos();
    let z = radius * angle.sin();

    let material = Material::new(
        *diffuse,
        Vec3::ONE,
        100.0,
    )
    .with_refractive_index(1.57)
    .with_absorption(*absorption);

    let transform = Transform::new(
        Vec3::new(x, 0.0, z),
        Vec3::new(0.0, angle, 0.0),
        Vec3::splat(scale),
    );

    let emerald = Gemstone::create(
        7,
        material,
        transform,
    );

    scene.add_shape(emerald);
}

    scene.add_light(Light::new(
        Vec3::new(-4.0, 5.0, 8.0),
        Vec3::new(2.2, 2.2, 2.2),
    ));

    scene.add_light(Light::new(
        Vec3::new(5.0, 1.0, 7.0),
        Vec3::splat(1.0),
    ));

    scene.add_light(Light::new(
        Vec3::new(0.0, 4.0, -7.0),
        Vec3::splat(3.0),
    ));
    
    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 8.0),
        Vec3::ZERO,
        Vec3::Y,
        16.0 / 9.0,
        45.0,
    );

    let mut film = Film::new(800, 450);

    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.001, 0.002, 0.008),
    );

    film.save("emerald_test.png")
        .expect("Failed to save emerald image");

    println!("Rendered emerald_test.png!");
}
