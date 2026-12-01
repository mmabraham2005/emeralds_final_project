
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

fn main() {

    let mut scene = Scene::new();

    let emerald_material = Material::new(
        Vec3::new(0.02, 0.45, 0.12),
        Vec3::ONE,
        100.0,
    )
    .with_refractive_index(1.57)
    .with_absorption(Vec3::new(0.08, 0.025, 0.06));

    let emerald_transform = Transform::new(
        Vec3::ZERO,
        Vec3::ZERO,
        Vec3::ONE,
    );

    let emerald = Gemstone::create(
        7,
        emerald_material,
        emerald_transform,
    );

    scene.add_shape(emerald);

    scene.add_light(Light::new(
        Vec3::new(-3.0, 5.0, 4.0),
        Vec3::splat(1.0),
    ));
    scene.add_light(Light::new(
        Vec3::new(4.0, 3.0, 5.0),
        Vec3::splat(0.35),
    ));
    scene.add_light(Light::new(
        Vec3::new(-2.0, -1.0, -4.0),
        Vec3::splat(1.5),
    ));
    
    let camera = Camera::new(
        Vec3::new(3.0, 1.5, 5.0),
        Vec3::ZERO,
        Vec3::Y,
        16.0 / 9.0,
        35.0,
    );

    let mut film = Film::new(800, 450);

    render(
        &camera,
        &mut film,
        &scene,
        Vec3::new(0.35, 0.40, 0.45),
    );

    film.save("emerald_test.png")
        .expect("Failed to save emerald image");

    println!("Rendered emerald_test.png!");
}
