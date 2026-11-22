use glam::Vec3;

use crate::camera::Camera;
use crate::film::Film;
use crate::ray::Ray;
use crate::scene::Scene;

const EPS: f32 = 0.001;

pub fn render(
    camera: &Camera,
    film: &mut Film,
    scene: &Scene,
    background: Vec3,
) {
    let width = film.width();
    let height = film.height();

    for y in 0..height {
        for x in 0..width {
            let s =
                (x as f32 + 0.5)/width as f32;

            let t =
                1.0
                - (y as f32 + 0.5)/height as f32;

            let ray = camera.ray(s, t);

            let color =
                match scene.hit(
                    &ray,
                    EPS,
                    f32::INFINITY,
                ) {
                    Some(hit) => shade_pixel(
                        &hit,
                        ray.origin(),
                        scene,
                    ),

                    None => background,
                };

            film.set_pixel(
                x,
                y,
                color.clamp(Vec3::ZERO, Vec3::ONE),
            );
        }
    }
}

pub fn shade_pixel(
    hit: &crate::hit::Hit,
    eye: Vec3,
    scene: &Scene,
    
) -> Vec3 {
    let p = hit.point;
    let n = hit.normal;
    let v = (eye - p).normalize();
    let diffuse_color = match &hit.material.texture {
        Some(texture) => texture.sample(hit.u, hit.v),
        None => hit.material.diffuse,
    };

    let ambient = 0.12 * diffuse_color;
    let mut color = ambient;

    for light in &scene.lights {
        let to_light =
            light.position - p;

        let distance =
            to_light.length();

        let l =
            to_light/distance;
        let shadow_origin =
            p + n * EPS;

        let shadow_ray =
            Ray::new(shadow_origin, l);

        if scene.any_hit(
            &shadow_ray,
            EPS,
            distance - EPS,
        ) {
            continue;
        }

        let diffuse_factor =
            n.dot(l).max(0.0);

        let diffuse = diffuse_color * light.intensity * diffuse_factor;

        let h = (l + v).normalize();

        let specular_factor =
            n.dot(h)
                .max(0.0)
                .powf(hit.material.shininess);

        let specular =
            hit.material.specular
            * light.intensity
            * specular_factor;

        color += diffuse + specular;
    }

    color
}