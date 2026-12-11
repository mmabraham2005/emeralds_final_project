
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

// Small offset used to prevent rays from intersecting the same surface
// repeatedly due to floating-point precision errors.
const EPS: f32 = 0.001;

// Stop tracing rays when their remaining light contribution becomes too small.
const MIN_THROUGHPUT: f32 = 0.01;

// Maximum number of recursive reflection/refraction steps.
const MAX_DEPTH: u32 = 6;


// Render the entire scene from the camera's perspective.
//
// camera: Defines the viewing position and direction.
// film: Stores the final rendered pixels.
// scene: Contains the geometry, materials, and lights.
// background: Base background color.
pub fn render(
    camera: &Camera,
    film: &mut Film,
    scene: &Scene,
    background: Vec3,
) {

    let width = film.width();
    let height = film.height();

    // Four sample positions per pixel for 2x2 supersampling.
    // This reduces jagged edges by averaging multiple camera rays per pixel.
    let offsets = [
        (0.25, 0.25),
        (0.75, 0.25),
        (0.25, 0.75),
        (0.75, 0.75),
    ];

    // Process pixels in parallel using Rayon.
    film.pixels_mut()
        .par_iter_mut()
        .enumerate()
        .for_each(|(index, pixel)| {

            // Convert the pixel's one-dimensional index into X and Y coordinates.
            let x = index as u32 % width;
            let y = index as u32 / width;

            // Accumulate the color from all four samples.
            let mut color = Vec3::ZERO;

            for (dx, dy) in offsets {
                // Convert the sample position into normalized camera coordinates.
                let s = (x as f32 + dx) / width as f32;
                let t = 1.0 - (y as f32 + dy) / height as f32;

                // Generate a ray from the camera through this sample position.
                let ray = camera.ray(s, t);

                // Trace the ray through the scene, allowing up to MAX_DEPTH
                // reflection and refraction steps.
                color += trace_ray(
                    ray,
                    scene,
                    background,
                    MAX_DEPTH,
                    false,
                );
            }

            // Average the four sample colors to get the final pixel color.
            color /= offsets.len() as f32;

            // Clamp RGB values to the valid display range [0, 1].
            *pixel = color.clamp(Vec3::ZERO, Vec3::ONE);
        });
}


// Trace a ray through the scene and calculate its RGB color.
//
// Each color channel is traced separately so that each can use
// a different index of refraction. This approximates light dispersion.
fn trace_ray(
    ray: Ray,
    scene: &Scene,
    background: Vec3,
    depth: u32,
    inside: bool,
) -> Vec3 {

    // Trace the red channel using the red index of refraction.
    let red = trace_ray_channel(
        ray,
        scene,
        background,
        depth,
        inside,
        0,
        1.0,
    );

    // Trace the green channel using the green index of refraction.
    let green = trace_ray_channel(
        ray,
        scene,
        background,
        depth,
        inside,
        1,
        1.0,
    );

    // Trace the blue channel using the blue index of refraction.
    let blue = trace_ray_channel(
        ray,
        scene,
        background,
        depth,
        inside,
        2,
        1.0,
    );

    // Combine the three independently calculated channels into an RGB color.
    Vec3::new(red, green, blue)
}


// Recursively trace one color channel of a ray.
//
// channel: 0 = red, 1 = green, 2 = blue.
// throughput: How much light energy remains along this ray path.
// inside: Whether the ray is currently traveling inside a gemstone.
fn trace_ray_channel(
    ray: Ray,
    scene: &Scene,
    background: Vec3,
    depth: u32,
    inside: bool,
    channel: usize,
    throughput: f32,
) -> f32 {

    // Stop recursion if the maximum depth is reached or
    // the remaining light contribution is too small.
    if depth == 0 || throughput < MIN_THROUGHPUT {
        return 0.0;
    }

    // Extract one RGB component from a Vec3 color.
    let component = |color: Vec3| color.to_array()[channel];

    // Find the closest object intersected by the ray.
    let hit = match scene.hit(
        &ray,
        EPS,
        f32::INFINITY,
    ) {
        Some(hit) => hit,

        // If the ray hits nothing, return the background color.
        None => {
            return component(
                space_background(ray.direction(), background)
            );
        }
    };

    // Get the index of refraction for the current RGB channel.
    let refractive_index =
        hit.material.ior_rgb.to_array()[channel];

    // Opaque surfaces use the regular surface-lighting calculation.
    // An index of refraction near 1 indicates that the surface
    // does not behave like a transparent gemstone.
    if refractive_index <= 1.0001 {
        return component(shade_pixel(
            &hit,
            ray.origin(),
            scene,
        ));
    }

    // Normalize the incoming ray direction and surface normal.
    let incident = ray.direction().normalize();
    let outward_normal = hit.normal.normalize();

    // Determine whether the ray is entering or exiting the material.
    // A negative dot product means the ray is entering the surface.
    let entering = incident.dot(outward_normal) < 0.0;

    // Orient the normal against the incoming ray.
    let normal = if entering {
        outward_normal
    } else {
        -outward_normal
    };

    // Select the refractive-index ratio for Snell's law.
    // Entering: air to gemstone.
    // Exiting: gemstone to air.
    let eta_ratio = if entering {
        1.0 / refractive_index
    } else {
        refractive_index
    };

    // Apply absorption along the ray segment traveled inside the gemstone.
    // Beer-Lambert attenuation: transmission = exp(-absorption * distance).
    let segment_attenuation = if inside {
        let distance = hit.t * ray.direction().length();
        let absorption =
            hit.material.absorption.to_array()[channel];

        (-absorption * distance).exp()
    } else {
        1.0
    };

    // Update the remaining light energy after absorption.
    let path_throughput =
        throughput * segment_attenuation;

    // Stop tracing if too little light remains.
    if path_throughput < MIN_THROUGHPUT {
        return 0.0;
    }

    // Calculate the cosine of the angle between the incoming ray
    // and the oriented surface normal.
    let cos_theta = (-incident)
        .dot(normal)
        .clamp(0.0, 1.0);

    // -------------------- REFLECTION --------------------

    // Calculate the reflected ray direction.
    let reflected_direction = reflect(
        incident,
        normal,
    ).normalize();

    // Start the reflected ray slightly above the surface
    // to avoid immediately hitting the same surface again.
    let reflected_ray = Ray::new(
        hit.point + normal * EPS,
        reflected_direction,
    );

    // Calculate the refracted direction using Snell's law.
    // None indicates total internal reflection.
    let refracted_direction = refract(
        incident,
        normal,
        eta_ratio,
    );

    // Calculate the Fresnel reflectance using Schlick's approximation.
    // If refraction is impossible, all light is reflected.
    let reflectance = match refracted_direction {
        Some(_) => schlick_reflectance(
            cos_theta,
            refractive_index,
        ),
        None => 1.0,
    };

    // Recursively trace the reflected ray.
    let reflected_color = trace_ray_channel(
        reflected_ray,
        scene,
        background,
        depth - 1,
        inside,
        channel,
        path_throughput * reflectance,
    );

    // Weight the reflected color by its reflectance.
    let mut color = reflected_color * reflectance;

    // -------------------- REFRACTION --------------------

    // Continue only if a refracted direction exists.
    if let Some(direction) = refracted_direction {

        // Start the refracted ray slightly beyond the surface.
        let refracted_ray = Ray::new(
            hit.point - normal * EPS,
            direction,
        );

        // Recursively trace the transmitted ray.
        // The entering value becomes the new inside state.
        let refracted_color = trace_ray_channel(
            refracted_ray,
            scene,
            background,
            depth - 1,
            entering,
            channel,
            path_throughput * (1.0 - reflectance),
        );

        // Add the transmitted contribution to the reflected contribution.
        color += refracted_color * (1.0 - reflectance);
    }

    // Apply absorption to the returned light.
    color *= segment_attenuation;

    // Add a small amount of the gemstone's base surface color.
    let surface_color = hit.material.diffuse * 0.02;
    color += component(surface_color);

    // Add lighting based on the orientation of the gemstone's facets.
    let facet_lighting = facet_surface_lighting(&hit, scene);
    color += component(facet_lighting) * 0.65;

    // Calculate specular highlights on the gemstone's surface.
    let highlights = gemstone_highlights(
        &hit,
        ray.origin(),
        scene,
        normal,
        reflectance,
    );

    color += component(highlights);

    // Add additional transmitted light through the gemstone
    // when the ray is outside the material.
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


// Calculate how much light can pass through objects between
// a surface point and a light source.
//
// This accounts for transparent gemstones, their absorption,
// and their Fresnel reflection at entry and exit surfaces.
// Opaque objects completely block the light.
fn light_transmittance(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    scene: &Scene,
) -> Vec3 {

    // Start with full transmission in all RGB channels.
    let mut transmission = Vec3::ONE;

    let mut ray_origin = origin;
    let mut ray_direction = direction.normalize();
    let mut remaining_distance = max_distance;

    // Track whether the light ray is currently inside a transparent object.
    let mut inside = false;
    let mut absorption = Vec3::ZERO;

    // Allow the light ray to pass through up to 16 surface intersections.
    for _ in 0..16 {

        // Stop if the light has reached its destination.
        if remaining_distance <= EPS {
            break;
        }

        let ray = Ray::new(ray_origin, ray_direction);

        // Find the next intersection before reaching the light.
        let hit = match scene.hit(
            &ray,
            EPS,
            remaining_distance - EPS,
        ) {
            Some(hit) => hit,
            None => break,
        };

        // Calculate the distance traveled to this intersection.
        let segment_distance = hit.t * ray_direction.length();

        // If inside a transparent object, attenuate the light
        // using Beer-Lambert absorption for each RGB channel.
        if inside {
            let attenuation = Vec3::new(
                (-absorption.x * segment_distance).exp(),
                (-absorption.y * segment_distance).exp(),
                (-absorption.z * segment_distance).exp(),
            );

            transmission *= attenuation;
        }

        // Get the material's refractive index.
        let refractive_index = hit.material.refractive_index;

        // An opaque object blocks all transmitted light.
        if refractive_index <= 1.0001 {
            return Vec3::ZERO;
        }

        let incident = ray_direction.normalize();
        let outward_normal = hit.normal.normalize();

        // Determine whether the light is entering or exiting the object.
        let entering = incident.dot(outward_normal) < 0.0;

        // Orient the normal against the incoming ray.
        let normal = if entering {
            outward_normal
        } else {
            -outward_normal
        };

        // Calculate the refractive-index ratio for Snell's law.
        let eta_ratio = if entering {
            1.0 / refractive_index
        } else {
            refractive_index
        };

        let cos_theta = (-incident)
            .dot(normal)
            .clamp(0.0, 1.0);

        // Calculate the refracted direction.
        // If refraction is impossible, total internal reflection occurs
        // and no light continues toward the light source.
        let refracted_direction = match refract(
            incident,
            normal,
            eta_ratio,
        ) {
            Some(direction) => direction,
            None => return Vec3::ZERO,
        };

        // Calculate the Fresnel reflection at this boundary.
        let reflectance = schlick_reflectance(
            cos_theta,
            refractive_index,
        );

        // Only the non-reflected portion continues through the material.
        transmission *= 1.0 - reflectance;

        // Update the inside state and absorption values.
        if entering {
            inside = true;
            absorption = hit.material.absorption;
        } else {
            inside = false;
            absorption = Vec3::ZERO;
        }

        // Reduce the remaining distance by the traveled segment.
        remaining_distance -= segment_distance + EPS;

        // Continue in the refracted direction.
        ray_direction = refracted_direction.normalize();

        // Offset the next ray origin to avoid self-intersection.
        ray_origin = hit.point + ray_direction * EPS;

        // Stop if almost no light remains.
        if transmission.max_element() < 0.001 {
            return Vec3::ZERO;
        }
    }

    // If the ray is still inside an object after the allowed intersections,
    // it never successfully exited, so return no transmitted light.
    if inside {
        return Vec3::ZERO;
    }

    transmission
}


// Calculate ordinary surface lighting for opaque objects, such as the floor.
//
// Uses ambient, diffuse, and specular lighting, along with
// shadow transmission through transparent objects.
pub fn shade_pixel(
    hit: &crate::hit::Hit,
    eye: Vec3,
    scene: &Scene,
) -> Vec3 {
    let p = hit.point;
    let n = hit.normal;
    let v = (eye - p).normalize();

    let diffuse_color = hit.material.diffuse;

    // Add a small ambient contribution so surfaces are not completely dark.
    let ambient = 0.12 * diffuse_color;
    let mut color = ambient;

    // Calculate the contribution from each light source.
    for light in &scene.lights {
        let light_direction = (p - light.position).normalize();

        // Choose a helper vector that is not nearly parallel to the light direction.
        let helper = if light_direction.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };

        // Build two perpendicular directions around the light direction.
        let tangent = light_direction.cross(helper).normalize();
        let bitangent = light_direction.cross(tangent).normalize();

        // Use the light's radius to create sample positions around the light.
        let r = light.radius;

        let offsets = [
            tangent * r,
            -tangent * r,
            bitangent * r,
            -bitangent * r,
        ];

        // Identify opaque surfaces, such as the floor.
        let is_floor = hit.material.refractive_index <= 1.0001;

        // Use four light samples for the floor to soften its shadows.
        // Other surfaces use one sample.
        let sample_count = if is_floor && r > EPS {
            4
        } else {
            1
        };

        let mut light_contribution = Vec3::ZERO;

        // Evaluate the selected light samples.
        for offset in offsets.iter().take(sample_count) {
            let sample_position = light.position + *offset;

            let to_light = sample_position - p;
            let distance = to_light.length();

            if distance <= EPS {
                continue;
            }

            let l = to_light / distance;

            // Offset the shadow ray origin to prevent self-intersection.
            let shadow_origin = p + n * EPS;

            // Determine how much light reaches this point.
            // Transparent objects may partially transmit the light.
            let light_transmission = light_transmittance(
                shadow_origin,
                l,
                distance - EPS,
                scene,
            );

            // Skip this sample if practically no light gets through.
            if light_transmission.max_element() <= 0.001 {
                continue;
            }

            // Lambertian diffuse lighting based on the surface normal.
            let diffuse_factor = n.dot(l).max(0.0);

            let diffuse =
                diffuse_color * light.intensity * diffuse_factor;

            // Calculate the contribution from light arriving
            // on the opposite side of the surface.
            let transmitted_factor = (-n.dot(l)).max(0.0);

            let transmitted_diffuse =
                diffuse_color
                * light.intensity
                * transmitted_factor
                * light_transmission;

            // Calculate the halfway vector between light and view directions.
            let h = (l + v).normalize();

            // Use the halfway vector to calculate the specular highlight.
            let specular_factor = n.dot(h)
                .max(0.0)
                .powf(hit.material.shininess);

            let specular =
                hit.material.specular
                * light.intensity
                * specular_factor;

            // Combine diffuse, specular, and transmitted contributions.
            light_contribution +=
                (diffuse + specular) * light_transmission
                + transmitted_diffuse;
        }

        // Average the light samples and add them to the surface color.
        color += light_contribution / sample_count as f32;
    }

    color
}


// Calculate specular highlights on gemstone surfaces.
// Highlights are weighted by Fresnel reflectance and shadow transmission.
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

        // Only calculate highlights for lights facing the surface.
        if n.dot(l) <= 0.0 {
            continue;
        }

        let shadow_origin = p + n * EPS;

        // Check whether light reaches the gemstone surface.
        let transmission = light_transmittance(
            shadow_origin,
            l,
            distance - EPS,
            scene,
        );

        if transmission.max_element() <= 0.001 {
            continue;
        }

        // Calculate the halfway vector between light and viewing directions.
        let h = (l + v).normalize();

        let specular_factor = n.dot(h)
            .max(0.0)
            .powf(hit.material.shininess);

        let specular = hit.material.specular
            * light.intensity
            * specular_factor;

        // Weight the highlight by reflectance and light transmission.
        highlights += specular * reflectance * transmission;
    }

    highlights
}


// Calculate diffuse lighting across the gemstone's individual facets.
// Each facet can receive a different amount of light based on its normal.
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

        // Calculate how directly the light faces this facet.
        let diffuse_factor =
            normal.dot(light_direction).max(0.0);

        if diffuse_factor <= 0.0 {
            continue;
        }

        let shadow_origin = hit.point + normal * EPS;

        // Account for shadows and light passing through transparent objects.
        let transmission = light_transmittance(
            shadow_origin,
            light_direction,
            distance - EPS,
            scene,
        );

        if transmission.max_element() <= 0.001 {
            continue;
        }

        // Reduce the light contribution as the light gets farther away.
        let distance_attenuation =
            1.0 / (1.0 + 0.05 * distance * distance);

        // Accumulate the facet's diffuse lighting.
        lighting +=
            hit.material.diffuse
            * light.intensity
            * diffuse_factor
            * transmission
            * distance_attenuation;
    }

    lighting
}


// Estimate light transmitted through a gemstone facet.
//
// This traces an approximate path through the gemstone:
// 1. Enter through the current facet.
// 2. Refract inside the gemstone.
// 3. Find the exit facet.
// 4. Refract back into the outside environment.
// 5. Check whether the outgoing path aligns with a light source.
//
// The result adds focused transmitted lighting to the gemstone.
fn transmitted_facet_light(
    hit: &Hit,
    ray: &Ray,
    scene: &Scene,
    normal: Vec3,
    channel: usize,
) -> Vec3 {
    let mut transmitted_color = Vec3::ZERO;

    // Get the index of refraction for the current RGB channel.
    let refractive_index = hit.material.ior_rgb.to_array()[channel];

    // Skip materials that are effectively opaque.
    if refractive_index <= 1.0001 {
        return transmitted_color;
    }

    // Get the centroid of the facet where the incoming ray hit.
    // Without facet information, this lighting calculation cannot continue.
    let Some(centroid) = hit.facet_centroid else {
        return transmitted_color;
    };

    // Estimate the direction from the camera toward the facet centroid.
    let view_direction = (centroid - ray.origin()).normalize();

    // Calculate the direction of the ray entering the gemstone.
    let Some(internal_direction) = refract(
        view_direction,
        normal,
        1.0 / refractive_index,
    ) else {
        return transmitted_color;
    };

    // Calculate Fresnel reflectance at the entry facet.
    let entry_cosine = (-view_direction.dot(normal))
        .clamp(0.0, 1.0);

    let entry_reflectance = schlick_reflectance(
        entry_cosine,
        refractive_index,
    );

    // Determine how much light enters the gemstone.
    let entry_transmission = 1.0 - entry_reflectance;

    // Start the internal ray slightly inside the gemstone.
    let internal_origin = centroid - normal * EPS;

    let internal_ray = Ray::new(
        internal_origin,
        internal_direction,
    );

    // Find the next surface intersection, representing the exit facet.
    let Some(exit_hit) = scene.hit(
        &internal_ray,
        EPS,
        f32::INFINITY,
    ) else {
        return transmitted_color;
    };

    // Get the exit facet normal and orient it against the internal ray.
    let exit_outward_normal = exit_hit.normal.normalize();
    let exit_normal = -exit_outward_normal;

    // Calculate the direction of the ray leaving the gemstone.
    let Some(external_direction) = refract(
        internal_direction,
        exit_normal,
        refractive_index,
    ) else {
        return transmitted_color;
    };

    // Calculate Fresnel reflectance at the exit facet.
    let exit_cosine = (-internal_direction.dot(exit_normal))
        .clamp(0.0, 1.0);

    let exit_reflectance = schlick_reflectance(
        exit_cosine,
        refractive_index,
    );

    // Determine how much light exits the gemstone.
    let exit_transmission = 1.0 - exit_reflectance;

    // Calculate absorption along the internal path.
    let internal_distance = exit_hit.t;
    let absorption =
        hit.material.absorption.to_array()[channel];

    // Apply Beer-Lambert attenuation to the transmitted light.
    let attenuation = Vec3::splat(
        (-absorption * internal_distance).exp(),
    );

    // Check each light source to determine whether its light
    // aligns with the ray leaving the gemstone.
    for light in &scene.lights {
        let to_light = light.position - exit_hit.point;
        let light_distance = to_light.length();

        if light_distance <= EPS {
            continue;
        }

        let light_direction = to_light / light_distance;

        // Check whether the exit facet faces the light source.
        let exit_facing = exit_outward_normal
            .dot(light_direction)
            .max(0.0);

        if exit_facing <= 0.0 {
            continue;
        }

        // Create a ray from the exit facet toward the light.
        let light_ray = Ray::new(
            exit_hit.point + exit_outward_normal * EPS,
            light_direction,
        );

        // Skip the light if another object blocks the path.
        if scene.hit(
            &light_ray,
            EPS,
            light_distance - EPS,
        ).is_some() {
            continue;
        }

        // Measure how closely the outgoing refracted direction
        // aligns with the direction toward the light.
        let alignment = external_direction.dot(light_direction);

        if alignment <= 0.0 {
            continue;
        }

        // Calculate the distance between the light and the
        // projected outgoing ray path.
        let perpendicular_distance = (
            to_light - external_direction * alignment * light_distance
        ).length();

        // Control how close a light must be to the projected path.
        let path_tolerance = 0.25;

        // Convert the path distance into a smooth contribution value.
        // Lights closer to the outgoing ray path contribute more strongly.
        let path_match = (
            -(perpendicular_distance * perpendicular_distance)
                / (2.0 * path_tolerance * path_tolerance)
        ).exp().powf(1.5);

        // Ignore lights that do not sufficiently match the path.
        if path_match < 0.01 {
            continue;
        }

        // Reduce the light contribution with distance.
        let distance_attenuation =
            1.0 / (1.0 + 0.05 * light_distance * light_distance);

        // Combine the entry and exit transmission factors.
        let transmission =
            entry_transmission * exit_transmission;

        // Add the transmitted light contribution.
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


// Generate the procedural space background and starfield.
//
// The ray direction is converted into spherical coordinates,
// which are mapped onto a 2D grid. Each grid cell receives a
// deterministic pseudo-random value that determines whether it contains a star.
fn space_background(direction: Vec3, base: Vec3) -> Vec3 {
    let direction = direction.normalize();

    // Convert the ray direction into horizontal and vertical coordinates.
    let u = (direction.z.atan2(direction.x) / TAU + 0.5)
        .rem_euclid(1.0);

    let v = (direction.y.clamp(-1.0, 1.0).acos() / PI)
        .clamp(0.0, 0.999999);

    // Define the resolution of the virtual star grid.
    let grid_width = 500.0;
    let grid_height = 250.0;

    // Convert normalized coordinates into grid coordinates.
    let grid_x = u * grid_width;
    let grid_y = v * grid_height;

    // Identify the grid cell containing the current direction.
    let cell_x = grid_x.floor();
    let cell_y = grid_y.floor();

    // Get the position within that grid cell.
    let local_x = grid_x.fract();
    let local_y = grid_y.fract();

    // Generate a deterministic pseudo-random seed for this cell.
    let seed = cell_x * 127.1 + cell_y * 311.7;
    let random = (seed.sin() * 43758.5453).fract().abs();

    // Start with the base background color.
    let mut color = base;

    // Only some grid cells contain stars.
    if random >= 0.96 {
        // Calculate the star's position within its grid cell.
        let center_x = (seed * 1.7).sin().abs();
        let center_y = (seed * 2.3).cos().abs();

        let dx = local_x - center_x;
        let dy = local_y - center_y;
        let distance = (dx * dx + dy * dy).sqrt();

        // Define the star's central radius and surrounding glow radius.
        let radius = 0.065 + random * 0.045;
        let glow_radius = radius * 2.0;

        // Add the star only when the current position is close enough.
        if distance <= glow_radius {
            let brightness = 0.70 + random * 0.70;

            // Calculate the bright central core and softer surrounding glow.
            let core = (1.0 - distance / radius).clamp(0.0, 1.0);
            let glow = (-distance * distance
                / (2.0 * glow_radius * glow_radius)).exp();

            // Combine the core and glow into the star's intensity.
            let star_intensity =
                brightness * (core.powf(0.5) * 1.0 + glow * 0.10);

            // Give the stars a slightly blue-white appearance.
            let star_color = Vec3::new(0.85, 0.90, 1.0);

            color += star_color * star_intensity;
        }
    }

    color
}
