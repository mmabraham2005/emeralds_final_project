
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

    // Create an empty scene that will hold all gemstones, the floor, and lights.
    let mut scene = Scene::new();

    // Define the seven gemstones' individual colors and light absorption values.
    // Each tuple contains:
    // 1. Diffuse color: the gemstone's base color (RGB).
    // 2. Absorption: how strongly the gemstone absorbs red, green, and blue light.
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

    // Define three reusable optical material profiles.
    // Each profile contains:
    // 1. Specular color: controls the color and strength of highlights.
    // 2. Shininess: controls how concentrated the specular highlights appear.
    // 3. IOR: the index of refraction for the red, green, and blue channels.
    //
    // The seven gemstones reuse these three profiles while keeping their
    // individual diffuse colors and absorption values.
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

    // Set the distance of the gemstones from the center of the arrangement
    // and their individual size.
    let radius = 3.2;
    let scale = 0.55;

    // Create all seven gemstones using their individual colors and absorption.
    // enumerate() provides each gemstone's index (i) and material values.
    for (i, (diffuse, absorption)) in emerald_materials.iter().enumerate() {

        // Calculate an angle for each gemstone so all seven are evenly
        // distributed around a complete circle (TAU = 2 * PI).
        let angle = TAU * i as f32 / 7.0;

        // Convert the angle into X and Z coordinates using sine and cosine.
        let x = radius * angle.cos();
        let z = radius * angle.sin();

        // Select one of the three optical profiles.
        // The modulo operator (%) cycles through the profiles as the
        // seven gemstones are created.
        let (specular, shininess, ior) =
            material_profiles[i % material_profiles.len()];

        // Construct the gemstone's material using its diffuse color,
        // selected specular properties, and shininess.
        let material = Material::new(
            *diffuse,
            specular,
            shininess,
        )
        // Assign separate indices of refraction to RGB channels.
        // This approximates dispersion, where different wavelengths
        // of light bend by different amounts.
        .with_dispersion(ior.x, ior.y, ior.z)

        // Assign the gemstone's RGB absorption values.
        .with_absorption(*absorption);

        // Position, rotate, and scale the gemstone.
        // Each gemstone is rotated to match its position around the circle.
        let transform = Transform::new(
            Vec3::new(x, 0.0, z),
            Vec3::new(0.0, angle, 0.0),
            Vec3::splat(scale),
        );

        // Generate a gemstone mesh with seven sides using the material
        // and transform defined above.
        let emerald = Gemstone::create(
            7,
            material,
            transform,
        );

        // Add the completed gemstone to the scene.
        scene.add_shape(emerald);
    }

    // Create the floor material.
    // The dark diffuse color gives the floor its appearance,
    // while the specular value and shininess control its highlights.
    let floor_material = Material::new(
        Vec3::new(0.012, 0.015, 0.025),
        Vec3::new(0.06, 0.06, 0.08),
        8.0,
    );

    // Position the floor slightly below the gemstones.
    let floor_transform = Transform::new(
        Vec3::new(0.0, -0.62, 0.0),
        Vec3::ZERO,
        Vec3::ONE,
    );

    // Create the floor as a plane and add it to the scene.
    let floor = Plane::new(
        floor_transform,
        floor_material,
    );

    scene.add_shape(floor);

    // Add the first light.
    // Each light has a position, RGB intensity, and radius.
    // The radius gives the light a finite size for softer shadows.
    scene.add_light(Light::new(
        Vec3::new(-4.0, 5.0, 8.0),
        Vec3::new(2.2, 2.2, 2.2),
    ) .with_radius(0.35));

    // Add the second light.
    scene.add_light(Light::new(
        Vec3::new(5.0, 1.0, 7.0),
        Vec3::splat(1.0),
    ) .with_radius(0.35));

    // Add the third light.
    scene.add_light(Light::new(
        Vec3::new(0.0, 4.0, -7.0),
        Vec3::splat(3.0),
    ) .with_radius(0.35));

    // Add the fourth light.
    scene.add_light(Light::new(
        Vec3::new(-6.0, 4.0, -5.0),
        Vec3::splat(2.0),
    ) .with_radius(0.35));

    // Add the fifth light.
    scene.add_light(Light::new(
        Vec3::new(6.0, 3.0, -5.0),
        Vec3::splat(2.0),
    ) .with_radius(0.35));

    // Add the sixth light.
    scene.add_light(Light::new(
        Vec3::new(-6.0, 2.0, 1.0),
        Vec3::splat(1.2),
    ) .with_radius(0.35));

    // Set up the camera.
    // Parameters include camera position, look-at target, up direction,
    // aspect ratio (16:9), and vertical field of view (45 degrees).
    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 8.0),
        Vec3::new(0.0, 0.35, 0.0),
        Vec3::Y,
        16.0 / 9.0,
        45.0,
    );

    // Create the output image at 1200 x 675 pixels.
    let mut film = Film::new(1200, 675);

    // Render the scene from the camera's perspective.
    // The final Vec3 is the dark background color used by the renderer.
    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.001, 0.002, 0.008),
    );

    // Print information about the render.
    println!("Starting Chaos Emerald Ray Tracer...");
    println!("Resolution: {}x{}", film.width(), film.height());

    // Save the completed render to the images directory.
    film.save("images/chaos_emerald.png")
        .expect("Failed to save chaos_emerald.png");

    // Confirm that rendering and saving completed successfully.
    println!("Rendering completed successfully!");
    println!("Output: images/chaos_emerald.png");

}