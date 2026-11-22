
use glam::Vec3;
use std::fs;

use crate::material::Material;
use crate::poly_mesh::{PolyMesh, TriangleIndices};
use crate::transform::Transform;

pub fn load_obj(
    filename: &str,
    transform: Transform,
    material: Material,
) -> Result<PolyMesh, String> {

    let contents = fs::read_to_string(filename)
        .map_err(|error| format!("Could not read OBJ file: {}", error))?;

    let mut vertices: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut triangles: Vec<TriangleIndices> = Vec::new();

    for (line_number, line) in contents.lines().enumerate() {

        let line = line.split('#').next().unwrap_or("").trim();

        if line.is_empty() {
            continue;
        }

        let mut parts = line.split_whitespace();

        let command = parts.next().unwrap();

        match command {

            "v" => {
                let values: Result<Vec<f32>, _> =
                    parts.map(str::parse::<f32>).collect();

                let values = values.map_err(|_| {
                    format!("Invalid vertex on line {}", line_number + 1)
                })?;

                if values.len() != 3 {
                    return Err(format!(
                        "Vertex needs three coordinates on line {}",
                        line_number + 1
                    ));
                }

                vertices.push(Vec3::new(
                    values[0],
                    values[1],
                    values[2],
                ));
            }

            "vn" => {
                let values: Result<Vec<f32>, _> =
                    parts.map(str::parse::<f32>).collect();

                let values = values.map_err(|_| {
                    format!("Invalid normal on line {}", line_number + 1)
                })?;

                if values.len() < 3 {
                    return Err(format!(
                        "Normal needs three coordinates on line {}",
                        line_number + 1
                    ));
                }

                let normal = Vec3::new(
                    values[0],
                    values[1],
                    values[2],
                );

                if normal.length_squared() < 0.000001 {
                    return Err(format!(
                        "Zero-length normal on line {}",
                        line_number + 1
                    ));
                }

                normals.push(normal.normalize());
            }

            "f" => {
                let face_parts: Vec<&str> = parts.collect();

                if face_parts.len() != 3 {
                    return Err(format!(
                        "Only triangular faces are supported on line {}",
                        line_number + 1
                    ));
                }

                let mut vertex_indices = [0usize; 3];
                let mut normal_indices = [0usize; 3];

                for i in 0..3 {

                
                    let indices: Vec<&str> =
                        face_parts[i].split('/').collect();

                    if indices.len() != 3
                        || indices[0].is_empty()
                        || indices[2].is_empty()
                    {
                        return Err(format!(
                            "Face needs vertex and normal indices on line {}",
                            line_number + 1
                        ));
                    }

                    let vertex_index: usize = indices[0]
                        .parse()
                        .map_err(|_| format!(
                            "Invalid vertex index on line {}",
                            line_number + 1
                        ))?;

                    let normal_index: usize = indices[2]
                        .parse()
                        .map_err(|_| format!(
                            "Invalid normal index on line {}",
                            line_number + 1
                        ))?;

                    if vertex_index == 0 || normal_index == 0 {
                        return Err(format!(
                            "OBJ indices must be positive on line {}",
                            line_number + 1
                        ));
                    }

                    vertex_indices[i] = vertex_index - 1;
                    normal_indices[i] = normal_index - 1;
                }

                triangles.push(TriangleIndices {
                    vertices: vertex_indices,
                    normals: normal_indices,
                });
            }

            _ => {}
        }
    }

    for triangle in &triangles {

        for &index in &triangle.vertices {
            if index >= vertices.len() {
                return Err(
                    "Face references a vertex that does not exist".to_string()
                );
            }
        }

        for &index in &triangle.normals {
            if index >= normals.len() {
                return Err(
                    "Face references a normal that does not exist".to_string()
                );
            }
        }
    }

    if vertices.is_empty() || normals.is_empty() || triangles.is_empty() {
        return Err("OBJ file contains no usable mesh data".to_string());
    }

    Ok(PolyMesh::new(
        vertices,
        normals,
        triangles,
        transform,
        material,
    ))
}
