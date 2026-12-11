
use glam::Vec3;

// Calculate the direction of a refracted (transmitted) ray.
//
// incident: Direction the incoming ray is traveling.
// normal: Surface normal at the point of intersection.
// eta_ratio: Ratio of the refractive indices (n1 / n2).
//
// Returns Some(direction) if refraction is possible.
// Returns None if total internal reflection occurs.
pub fn refract(
    incident: Vec3,
    normal: Vec3,
    eta_ratio: f32,
) -> Option<Vec3> {

    // Calculate the cosine of the angle between the incoming ray
    // and the surface normal. Clamp the value to a maximum of 1.0.
    let cos_theta = (-incident).dot(normal).min(1.0);

    // Calculate the component of the refracted ray perpendicular
    // to the surface normal using Snell's law.
    let perpendicular =
        eta_ratio * (incident + cos_theta * normal);

    // Calculate the squared length of the remaining parallel component.
    // If this value is negative, refraction is mathematically impossible.
    let parallel_squared =
        1.0 - perpendicular.length_squared();

    // Check for total internal reflection (TIR).
    // A negative value means the ray cannot pass through the surface.
    if parallel_squared < 0.0 {
        return None;
    }

    // Calculate the component parallel to the surface normal.
    // The negative square root points the ray into the transmitted side.
    let parallel =
        -parallel_squared.sqrt() * normal;

    // Combine both components and normalize the resulting direction.
    Some((perpendicular + parallel).normalize())
}

// Estimate how much light is reflected at a surface using
// Schlick's approximation of the Fresnel reflectance.
//
// cosine: Cosine of the angle between the incoming ray and normal.
// refractive_index: Index of refraction of the material.
//
// Returns a reflectance value between 0.0 and 1.0.
pub fn schlick_reflectance(
    cosine: f32,
    refractive_index: f32,
) -> f32 {

    // Calculate reflectance at normal incidence (R0).
    // This is the amount reflected when light hits the surface directly.
    let r0 = ((1.0 - refractive_index)
        / (1.0 + refractive_index))
        .powi(2);

    // Schlick's approximation:
    // Reflectance increases as the viewing angle becomes more grazing.
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

// Calculate the direction of a reflected ray.
//
// incident: Direction of the incoming ray.
// normal: Surface normal at the point of intersection.
//
// Returns the reflected ray direction.
pub fn reflect(
    incident: Vec3,
    normal: Vec3,
) -> Vec3 {

    // Reflect the incoming direction across the surface normal.
    // This is the standard vector reflection formula.
    incident - 2.0 * incident.dot(normal) * normal
}