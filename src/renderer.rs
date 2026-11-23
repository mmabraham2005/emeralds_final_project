
use glam::Vec3;

use crate::camera::Camera;
use crate::film::Film;
use crate::ray::Ray;
use crate::scene::Scene;

use crate::refraction::{
    refract,
    reflect,
    schlick_reflectance,
};

const EPS: f32 = 0.001;
const MAX_DEPTH: u32 = 5;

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
            let s = (x as f32 + 0.5) / width as f32;
            let t = 1.0 - (y as f32 + 0.5) / height as f32;

            let ray = camera.ray(s, t);

            let color = trace_ray(
                ray,
                scene,
                background,
                MAX_DEPTH,
                false,
            );

            film.set_pixel(
                x,
                y,
                color.clamp(Vec3::ZERO, Vec3::ONE),
            );
        }
    }
}

fn trace_ray(
    ray: Ray,
    scene: &Scene,
    background: Vec3,
    depth: u32,
    inside: bool,
) -> Vec3 {
    if depth == 0 {
        return background;
    }

    let hit = match scene.hit(
        &ray,
        EPS,
        f32::INFINITY,
    ) {
        Some(hit) => hit,
        None => return background,
    };

    let refractive_index = hit.material.refractive_index;

    if refractive_index <= 1.0001 {
        return shade_pixel(
            &hit,
            ray.origin(),
            scene,
        );
    }

    let incident = ray.direction().normalize();
    let outward_normal = hit.normal.normalize();

    let entering = incident.dot(outward_normal) < 0.0;

    let normal = if entering {
        outward_normal
    } else {
        -outward_normal
    };

    let eta_ratio = if entering {
        1.0 / refractive_index
    } else {
        refractive_index
    };

    let cos_theta = (-incident)
        .dot(normal)
        .clamp(0.0, 1.0);

    let reflected_direction = reflect(
        incident,
        normal,
    ).normalize();

    let reflected_ray = Ray::new(
        hit.point + normal * EPS,
        reflected_direction,
    );

    let reflected_color = trace_ray(
        reflected_ray,
        scene,
        background,
        depth - 1,
        inside,
    );

    let refracted_direction = refract(
        incident,
        normal,
        eta_ratio,
    );

    let reflectance = match refracted_direction {
        Some(_) => schlick_reflectance(
            cos_theta,
            refractive_index,
        ),
        None => 1.0,
    };

    let mut color = reflected_color * reflectance;

    if let Some(direction) = refracted_direction {
        let refracted_ray = Ray::new(
            hit.point - normal * EPS,
            direction,
        );

        let refracted_color = trace_ray(
            refracted_ray,
            scene,
            background,
            depth - 1,
            entering,
        );

        color += refracted_color * (1.0 - reflectance);
    }

    if inside {
        let distance = hit.t * ray.direction().length();
        let absorption = hit.material.absorption;

        let attenuation = Vec3::new(
            (-absorption.x * distance).exp(),
            (-absorption.y * distance).exp(),
            (-absorption.z * distance).exp(),
        );

        color *= attenuation;
    }
    let direct_color = shade_pixel(
        &hit,
        ray.origin(),
        scene,
    );

    color = color * 0.65 + direct_color * 0.35;

    color
}

fn light_transmittance(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    scene: &Scene,
) -> Vec3 {
    let mut transmission = Vec3::ONE;

    let mut ray_origin = origin;
    let mut remaining_distance = max_distance;

    let mut absorption: Option<Vec3> = None;

    for _ in 0..8 {
        let ray = Ray::new(ray_origin, direction);

        let hit = match scene.hit(
            &ray,
            EPS,
            remaining_distance - EPS,
        ) {
            Some(hit) => hit,
            None => break,
        };

        let segment_distance =
            hit.t * direction.length();

        if let Some(absorption_coefficients) = absorption {
            transmission *= Vec3::new(
                (-absorption_coefficients.x * segment_distance).exp(),
                (-absorption_coefficients.y * segment_distance).exp(),
                (-absorption_coefficients.z * segment_distance).exp(),
            );
        }

        let refractive_index = hit.material.refractive_index;

        if refractive_index <= 1.0001 {
            return Vec3::ZERO;
        }

        let incident = direction.normalize();
        let outward_normal = hit.normal.normalize();

        let entering = incident.dot(outward_normal) < 0.0;

        let normal = if entering {
            outward_normal
        } else {
            -outward_normal
        };

        let eta_ratio = if entering {
            1.0 / refractive_index
        } else {
            refractive_index
        };

        let cos_theta = (-incident)
            .dot(normal)
            .clamp(0.0, 1.0);

        if refract(incident, normal, eta_ratio).is_none() {
            return Vec3::ZERO;
        }

        let reflectance = schlick_reflectance(
            cos_theta,
            refractive_index,
        );

        transmission *= 1.0 - reflectance;

        if entering {
            absorption = Some(hit.material.absorption);
        } else {
            absorption = None;
        }

        let advance = segment_distance + EPS;

        remaining_distance -= advance;

        if remaining_distance <= EPS {
            break;
        }

        ray_origin = hit.point + direction.normalize() * EPS;

        if transmission.max_element() < 0.001 {
            return Vec3::ZERO;
        }
    }

    transmission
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
        let to_light = light.position - p;
        let distance = to_light.length();
        let l = to_light / distance;

        let shadow_origin = p + n * EPS;
        let shadow_ray = Ray::new(shadow_origin, l);

        let light_transmission = light_transmittance(
            shadow_origin,
            l,
            distance - EPS,
            scene,
        );

        if light_transmission.max_element() <= 0.001 {
            continue;
        }

        let diffuse_factor = n.dot(l).max(0.0);

        let diffuse =
            diffuse_color * light.intensity * diffuse_factor;

        let transmitted_factor = (-n.dot(l)).max(0.0);

        let transmitted_diffuse =
            diffuse_color
            * light.intensity
            * transmitted_factor
            * light_transmission;

        let h = (l + v).normalize();

        let specular_factor = n.dot(h)
            .max(0.0)
            .powf(hit.material.shininess);

        let specular =
            hit.material.specular
            * light.intensity
            * specular_factor;

        color += (diffuse + specular) * light_transmission + transmitted_diffuse;
    }

    color
}
fn gemstone_highlights(
    hit: &crate::hit::Hit,
    eye: Vec3,
    scene: &Scene,
    normal: Vec3,
    reflectance: f32,
) -> Vec3 {
    let p = hit.point;
    let n = normal.normalize();
    let v = (eye - p).normalize();

    let mut highlights = Vec3::ZERO;

    for light in &scene.lights {
        let to_light = light.position - p;
        let distance = to_light.length();

        if distance <= EPS {
            continue;
        }

        let l = to_light / distance;

        if n.dot(l) <= 0.0 {
            continue;
        }

        let shadow_ray = Ray::new(
            p + n * EPS,
            l,
        );

        if scene.any_hit(
            &shadow_ray,
            EPS,
            distance - EPS,
        ) {
            continue;
        }

        let h = (l + v).normalize();

        let specular_factor = n.dot(h)
            .max(0.0)
            .powf(hit.material.shininess);

        let specular = hit.material.specular
            * light.intensity
            * specular_factor;

        highlights += specular * reflectance;
    }

    highlights
}