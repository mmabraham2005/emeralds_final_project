
use glam::Vec3;

pub fn refract(
    incident: Vec3,
    normal: Vec3,
    eta_ratio: f32,
) -> Option<Vec3> {
    let cos_theta = (-incident).dot(normal).min(1.0);

    let perpendicular =
        eta_ratio * (incident + cos_theta * normal);

    let parallel_squared =
        1.0 - perpendicular.length_squared();

    if parallel_squared < 0.0 {
        return None;
    }

    let parallel =
        -parallel_squared.sqrt() * normal;

    Some((perpendicular + parallel).normalize())
}

pub fn schlick_reflectance(
    cosine: f32,
    refractive_index: f32,
) -> f32 {
    let r0 = ((1.0 - refractive_index)
        / (1.0 + refractive_index))
        .powi(2);

    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

pub fn reflect(
    incident: Vec3,
    normal: Vec3,
) -> Vec3 {
    incident - 2.0 * incident.dot(normal) * normal
}
