mod ray;
mod camera;
mod film;
mod transform;
mod material;
mod light;
mod hit;
mod shape;
mod plane;
mod scene;
mod renderer;
mod triangle;
mod poly_mesh;
mod gemstone;
mod refraction;

use glam::Vec3;
use camera::Camera;
use film::Film;
use gemstone::Gemstone;
use light::Light;
use plane::Plane;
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

    let material_profiles = [
        (
            Vec3::splat(0.90),
            120.0,
            Vec3::new(1.73, 1.74, 1.75),
        ),
        (
            Vec3::splat(1.00),
            160.0,
            Vec3::new(1.76, 1.77, 1.78),
        ),
        (
            Vec3::new(0.85, 0.95, 0.85),
            90.0,
            Vec3::new(1.57, 1.58, 1.59),
        ),
    ];

    let radius = 3.2;
    let scale = 0.55;

    for (i, (diffuse, absorption)) in emerald_materials.iter().enumerate() {
        let angle = TAU * i as f32 / 7.0;

        let x = radius * angle.cos();
        let z = radius * angle.sin();

        let (specular, shininess, ior) =
            material_profiles[i % material_profiles.len()];

        let material = Material::new(
            *diffuse,
            specular,
            shininess,
        )
        .with_dispersion(ior.x, ior.y, ior.z)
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


    let floor_material = Material::new(
        Vec3::new(0.012, 0.015, 0.025),
        Vec3::new(0.06, 0.06, 0.08),
        8.0,
    );

    let floor_transform = Transform::new(
        Vec3::new(0.0, -0.62, 0.0),
        Vec3::ZERO,
        Vec3::ONE,
    );

    let floor = Plane::new(
        floor_transform,
        floor_material,
    );

    scene.add_shape(floor);

    scene.add_light(Light::new(
        Vec3::new(-4.0, 5.0, 8.0),
        Vec3::new(2.2, 2.2, 2.2),
    ) .with_radius(0.35));

    scene.add_light(Light::new(
        Vec3::new(5.0, 1.0, 7.0),
        Vec3::splat(1.0),
    ) .with_radius(0.35));

    scene.add_light(Light::new(
        Vec3::new(0.0, 4.0, -7.0),
        Vec3::splat(3.0),
    ) .with_radius(0.35));

    scene.add_light(Light::new(
        Vec3::new(-6.0, 4.0, -5.0),
        Vec3::splat(2.0),
    ) .with_radius(0.35));

    scene.add_light(Light::new(
        Vec3::new(6.0, 3.0, -5.0),
        Vec3::splat(2.0),
    ) .with_radius(0.35));

    scene.add_light(Light::new(
        Vec3::new(-6.0, 2.0, 1.0),
        Vec3::splat(1.2),
    ) .with_radius(0.35));

    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 8.0),
        Vec3::new(0.0, 0.35, 0.0),
        Vec3::Y,
        16.0 / 9.0,
        45.0,
    );
    let mut film = Film::new(1200, 675);

    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.001, 0.002, 0.008),
    );


    
    println!("Starting Chaos Emerald Ray Tracer...");
    println!("Resolution: {}x{}", film.width(), film.height());


    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.001, 0.002, 0.008),
    );


    film.save("chaos_emerald.png")
        .expect("Failed to save chaos_emerald.png");

    println!("Rendering completed successfully!");
    println!("Output: chaos_emerald.png");

}
