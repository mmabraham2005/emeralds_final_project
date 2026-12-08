use glam::Vec3;

use crate::hit::Hit;
use crate::camera::Camera;
use crate::film::Film;
use crate::ray::Ray;
use crate::scene::Scene;
use std::f32::consts::{PI, TAU};
use rayon::prelude::*;

use crate::refraction::{
    refract,
    reflect,
    schlick_reflectance,
};

const EPS: f32 = 0.001;
const MIN_THROUGHPUT: f32 = 0.01;
const MAX_DEPTH: u32 = 6;

pub fn render(
    camera: &Camera,
    film: &mut Film,
    scene: &Scene,
    background: Vec3,
) {
    let width = film.width();
    let height = film.height();

    let offsets = [
        (0.25, 0.25),
        (0.75, 0.25),
        (0.25, 0.75),
        (0.75, 0.75),
    ];

    film.pixels_mut()
        .par_iter_mut()
        .enumerate()
        .for_each(|(index, pixel)| {
            let x = index as u32 % width;
            let y = index as u32 / width;

            let mut color = Vec3::ZERO;

            for (dx, dy) in offsets {
                let s = (x as f32 + dx) / width as f32;
                let t = 1.0 - (y as f32 + dy) / height as f32;

                let ray = camera.ray(s, t);

                color += trace_ray(
                    ray,
                    scene,
                    background,
                    MAX_DEPTH,
                    false,
                );
            }

            color /= offsets.len() as f32;

            *pixel = color.clamp(Vec3::ZERO, Vec3::ONE);
        });
}


fn trace_ray(
    ray: Ray,
    scene: &Scene,
    background: Vec3,
    depth: u32,
    inside: bool,
) -> Vec3 {
    let red = trace_ray_channel(
        ray,
        scene,
        background,
        depth,
        inside,
        0,
        1.0,
    );

    let green = trace_ray_channel(
        ray,
        scene,
        background,
        depth,
        inside,
        1,
        1.0,
    );

    let blue = trace_ray_channel(
        ray,
        scene,
        background,
        depth,
        inside,
        2,
        1.0,
    );

    Vec3::new(red, green, blue)
}

fn trace_ray_channel(
    ray: Ray,
    scene: &Scene,
    background: Vec3,
    depth: u32,
    inside: bool,
    channel: usize,
    throughput: f32,
) -> f32 {
    if depth == 0 || throughput < MIN_THROUGHPUT {
        return 0.0;
    }

    let component = |color: Vec3| color.to_array()[channel];

    let hit = match scene.hit(
        &ray,
        EPS,
        f32::INFINITY,
    ) {
        Some(hit) => hit,
        None => {
            return component(
                space_background(ray.direction(), background)
            );
        }
    };

    let refractive_index =
        hit.material.ior_rgb.to_array()[channel];

    // Opaque surfaces use the existing lighting calculation.
    if refractive_index <= 1.0001 {
        return component(shade_pixel(
            &hit,
            ray.origin(),
            scene,
        ));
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

    // Apply absorption along the segment inside the gemstone.
    let segment_attenuation = if inside {
        let distance = hit.t * ray.direction().length();
        let absorption =
            hit.material.absorption.to_array()[channel];

        (-absorption * distance).exp()
    } else {
        1.0
    };

    let path_throughput =
        throughput * segment_attenuation;

    if path_throughput < MIN_THROUGHPUT {
        return 0.0;
    }

    let cos_theta = (-incident)
        .dot(normal)
        .clamp(0.0, 1.0);

    // Reflection.
    let reflected_direction = reflect(
        incident,
        normal,
    ).normalize();

    let reflected_ray = Ray::new(
        hit.point + normal * EPS,
        reflected_direction,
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

    let reflected_color = trace_ray_channel(
        reflected_ray,
        scene,
        background,
        depth - 1,
        inside,
        channel,
        path_throughput * reflectance,
    );

    let mut color = reflected_color * reflectance;

    // Refraction.
    if let Some(direction) = refracted_direction {
        let refracted_ray = Ray::new(
            hit.point - normal * EPS,
            direction,
        );

        let refracted_color = trace_ray_channel(
            refracted_ray,
            scene,
            background,
            depth - 1,
            entering,
            channel,
            path_throughput * (1.0 - reflectance),
        );

        color += refracted_color * (1.0 - reflectance);
    }

    // Apply absorption to the returned light.
    color *= segment_attenuation;

    // Preserve the existing facet-based lighting.
    let surface_color = hit.material.diffuse * 0.02;
    color += component(surface_color);

    let facet_lighting = facet_surface_lighting(&hit, scene);
    color += component(facet_lighting) * 0.65;

    let highlights = gemstone_highlights(
        &hit,
        ray.origin(),
        scene,
        normal,
        reflectance,
    );

    color += component(highlights);

    if !inside {
        let transmitted = transmitted_facet_light(
            &hit,
            &ray,
            scene,
            normal,
            channel,
        );

        color += component(transmitted);
    }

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
    let mut ray_direction = direction.normalize();
    let mut remaining_distance = max_distance;

    let mut inside = false;
    let mut absorption = Vec3::ZERO;

    for _ in 0..16 {
        if remaining_distance <= EPS {
            break;
        }

        let ray = Ray::new(ray_origin, ray_direction);

        let hit = match scene.hit(
            &ray,
            EPS,
            remaining_distance - EPS,
        ) {
            Some(hit) => hit,
            None => break,
        };

        let segment_distance = hit.t * ray_direction.length();

        if inside {
            let attenuation = Vec3::new(
                (-absorption.x * segment_distance).exp(),
                (-absorption.y * segment_distance).exp(),
                (-absorption.z * segment_distance).exp(),
            );

            transmission *= attenuation;
        }

        let refractive_index = hit.material.refractive_index;

        if refractive_index <= 1.0001 {
            return Vec3::ZERO;
        }

        let incident = ray_direction.normalize();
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

        let refracted_direction = match refract(
            incident,
            normal,
            eta_ratio,
        ) {
            Some(direction) => direction,
            None => return Vec3::ZERO,
        };
        
        let reflectance = schlick_reflectance(
            cos_theta,
            refractive_index,
        );

        transmission *= 1.0 - reflectance;

        if entering {
            inside = true;
            absorption = hit.material.absorption;
        } else {
            inside = false;
            absorption = Vec3::ZERO;
        }

        remaining_distance -= segment_distance + EPS;

        ray_direction = refracted_direction.normalize();

        ray_origin = hit.point + ray_direction * EPS;

        if transmission.max_element() < 0.001 {
            return Vec3::ZERO;
        }
    }

    if inside {
        return Vec3::ZERO;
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
        let light_direction = (p - light.position).normalize();

        let helper = if light_direction.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };

        let tangent = light_direction.cross(helper).normalize();
        let bitangent = light_direction.cross(tangent).normalize();

        let r = light.radius;

        let offsets = [
            tangent * r,
            -tangent * r,
            bitangent * r,
            -bitangent * r,
        ];

        let is_floor = hit.material.refractive_index <= 1.0001;

        let sample_count = if is_floor && r > EPS {
            4
        } else {
            1
        };

        let mut light_contribution = Vec3::ZERO;

        for offset in offsets.iter().take(sample_count) {
            let sample_position = light.position + *offset;

            let to_light = sample_position - p;
            let distance = to_light.length();

            if distance <= EPS {
                continue;
            }

            let l = to_light / distance;
            let shadow_origin = p + n * EPS;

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

            light_contribution +=
                (diffuse + specular) * light_transmission
                + transmitted_diffuse;
        }

        color += light_contribution / sample_count as f32;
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

        let shadow_origin = p + n * EPS;

        let transmission = light_transmittance(
            shadow_origin,
            l,
            distance - EPS,
            scene,
        );

        if transmission.max_element() <= 0.001 {
            continue;
        }

        let h = (l + v).normalize();

        let specular_factor = n.dot(h)
            .max(0.0)
            .powf(hit.material.shininess);

        let specular = hit.material.specular
            * light.intensity
            * specular_factor;

        highlights += specular * reflectance * transmission;
    }

    highlights
}

fn facet_surface_lighting(
    hit: &Hit,
    scene: &Scene,
) -> Vec3 {
    let mut lighting = Vec3::ZERO;

    let normal = hit.normal.normalize();

    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let distance = to_light.length();

        if distance <= EPS {
            continue;
        }

        let light_direction = to_light / distance;

        let diffuse_factor =
            normal.dot(light_direction).max(0.0);

        if diffuse_factor <= 0.0 {
            continue;
        }

        let shadow_origin = hit.point + normal * EPS;

        let transmission = light_transmittance(
            shadow_origin,
            light_direction,
            distance - EPS,
            scene,
        );

        if transmission.max_element() <= 0.001 {
            continue;
        }

        let distance_attenuation =
            1.0 / (1.0 + 0.05 * distance * distance);

        lighting +=
            hit.material.diffuse
            * light.intensity
            * diffuse_factor
            * transmission
            * distance_attenuation;
    }

    lighting
}

fn transmitted_facet_light(
    hit: &Hit,
    ray: &Ray,
    scene: &Scene,
    normal: Vec3,
    channel: usize,
) -> Vec3 {
    let mut transmitted_color = Vec3::ZERO;

    let refractive_index = hit.material.ior_rgb.to_array()[channel];

    if refractive_index <= 1.0001 {
        return transmitted_color;
    }

    let Some(centroid) = hit.facet_centroid else {
        return transmitted_color;
    };

    let view_direction = (centroid - ray.origin()).normalize();

    let Some(internal_direction) = refract(
        view_direction,
        normal,
        1.0 / refractive_index,
    ) else {
        return transmitted_color;
    };

    let entry_cosine = (-view_direction.dot(normal))
        .clamp(0.0, 1.0);

    let entry_reflectance = schlick_reflectance(
        entry_cosine,
        refractive_index,
    );

    let entry_transmission = 1.0 - entry_reflectance;

    let internal_origin = centroid - normal * EPS;

    let internal_ray = Ray::new(
        internal_origin,
        internal_direction,
    );

    let Some(exit_hit) = scene.hit(
        &internal_ray,
        EPS,
        f32::INFINITY,
    ) else {
        return transmitted_color;
    };

    let exit_outward_normal = exit_hit.normal.normalize();
    let exit_normal = -exit_outward_normal;

    let Some(external_direction) = refract(
        internal_direction,
        exit_normal,
        refractive_index,
    ) else {
        return transmitted_color;
    };
    let exit_cosine = (-internal_direction.dot(exit_normal))
        .clamp(0.0, 1.0);

    let exit_reflectance = schlick_reflectance(
        exit_cosine,
        refractive_index,
    );

    let exit_transmission = 1.0 - exit_reflectance;

    let internal_distance = exit_hit.t;
    let absorption =
        hit.material.absorption.to_array()[channel];

    let attenuation = Vec3::splat(
        (-absorption * internal_distance).exp(),
    );
        for light in &scene.lights {
        let to_light = light.position - exit_hit.point;
        let light_distance = to_light.length();

        if light_distance <= EPS {
            continue;
        }

        let light_direction = to_light / light_distance;

        let exit_facing = exit_outward_normal
            .dot(light_direction)
            .max(0.0);

        if exit_facing <= 0.0 {
            continue;
        }

        let light_ray = Ray::new(
            exit_hit.point + exit_outward_normal * EPS,
            light_direction,
        );

        if scene.hit(
            &light_ray,
            EPS,
            light_distance - EPS,
        ).is_some() {
            continue;
        }

        let alignment = external_direction.dot(light_direction);

        if alignment <= 0.0 {
            continue;
        }

        let perpendicular_distance = (
            to_light - external_direction * alignment * light_distance
        ).length();

        let path_tolerance = 0.25;

        let path_match = (
            -(perpendicular_distance * perpendicular_distance)
                / (2.0 * path_tolerance * path_tolerance)
        ).exp().powf(1.5);

        if path_match < 0.01 {
            continue;
        }

        let distance_attenuation =
            1.0 / (1.0 + 0.05 * light_distance * light_distance);

        let transmission =
            entry_transmission * exit_transmission;

        transmitted_color +=
            light.intensity
            * hit.material.diffuse
            * attenuation
            * transmission
            * path_match
            * exit_facing
            * distance_attenuation
            * 1.0;
    }

    transmitted_color
}


fn space_background(direction: Vec3, base: Vec3) -> Vec3 {
    let direction = direction.normalize();

    let u = (direction.z.atan2(direction.x) / TAU + 0.5)
        .rem_euclid(1.0);

    let v = (direction.y.clamp(-1.0, 1.0).acos() / PI)
        .clamp(0.0, 0.999999);
    
    let grid_width = 500.0;
    let grid_height = 250.0;

    let grid_x = u * grid_width;
    let grid_y = v * grid_height;

    let cell_x = grid_x.floor();
    let cell_y = grid_y.floor();

    let local_x = grid_x.fract();
    let local_y = grid_y.fract();

    let seed = cell_x * 127.1 + cell_y * 311.7;
    let random = (seed.sin() * 43758.5453).fract().abs();

    let mut color = base;

    if random >= 0.96 {
        let center_x = (seed * 1.7).sin().abs();
        let center_y = (seed * 2.3).cos().abs();

        let dx = local_x - center_x;
        let dy = local_y - center_y;
        let distance = (dx * dx + dy * dy).sqrt();

        let radius = 0.065 + random * 0.045;
        let glow_radius = radius * 2.0;

        if distance <= glow_radius {
            let brightness = 0.70 + random * 0.70;

            let core = (1.0 - distance / radius).clamp(0.0, 1.0);
            let glow = (-distance * distance
                / (2.0 * glow_radius * glow_radius)).exp();

            let star_intensity =
                brightness * (core.powf(0.5) * 1.0 + glow * 0.10);

            let star_color = Vec3::new(0.85, 0.90, 1.0);

            color += star_color * star_intensity;
        }
    }
    color
}

fn shooting_stars(u: f32, v: f32) -> Vec3 {
    let trails = [
        (0.24, 0.46, 0.29, 0.44),
        (0.38, 0.35, 0.43, 0.33),
        (0.65, 0.58, 0.70, 0.56),
        (0.78, 0.28, 0.82, 0.26),
    ];

    let mut result = Vec3::ZERO;
    let px = u * 2.0;

    for (x0, y0, x1, y1) in trails {
        let x0 = x0 * 2.0;
        let x1 = x1 * 2.0;

        let vx = x1 - x0;
        let vy = y1 - y0;
        let length_squared = vx * vx + vy * vy;

        let t = (((px - x0) * vx + (v - y0) * vy)
            / length_squared)
            .clamp(0.0, 1.0);

        let closest_x = x0 + t * vx;
        let closest_y = y0 + t * vy;

        let dx = px - closest_x;
        let dy = v - closest_y;
        let distance = (dx * dx + dy * dy).sqrt();

        let core_width: f32 = 0.0018;
        let glow_width: f32 = 0.006;

        let core = (-distance * distance
            / (2.0 * core_width * core_width)).exp();

        let glow = (-distance * distance
            / (2.0 * glow_width * glow_width)).exp();

        let intensity = core * 0.65 + glow * 0.08;

        result += Vec3::new(0.82, 0.91, 1.0) * intensity;
    }

    result
}
