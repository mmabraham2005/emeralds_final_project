
use glam::Vec3;

use crate::material::Material;
use crate::poly_mesh::{PolyMesh, TriangleIndices};
use crate::transform::Transform;

use std::f32::consts::PI;

fn add_triangle(
    a: usize,
    mut b: usize,
    mut c: usize,
    vertices: &[Vec3],
    normals: &mut Vec<Vec3>,
    triangles: &mut Vec<TriangleIndices>,
) {
    let edge1 = vertices[b] - vertices[a];
    let edge2 = vertices[c] - vertices[a];

    let mut normal = edge1.cross(edge2).normalize();

    let centroid = (vertices[a] + vertices[b] + vertices[c]) / 3.0;

    if normal.dot(centroid) < 0.0 {
        std::mem::swap(&mut b, &mut c);

        let edge1 = vertices[b] - vertices[a];
        let edge2 = vertices[c] - vertices[a];

        normal = edge1.cross(edge2).normalize();
    }

    let normal_index = normals.len();
    normals.push(normal);

    triangles.push(TriangleIndices {
        vertices: [a, b, c],
        normals: [normal_index, normal_index, normal_index],
    });
}

fn connect_rings(
    lower: usize,
    upper: usize,
    sides: usize,
    vertices: &[Vec3],
    normals: &mut Vec<Vec3>,
    triangles: &mut Vec<TriangleIndices>,
) {
    for i in 0..sides {
        let next = (i + 1) % sides;

        let lower_a = lower + i;
        let lower_b = lower + next;
        let upper_a = upper + i;
        let upper_b = upper + next;

        add_triangle(
            lower_a, upper_a, upper_b,
            vertices, normals, triangles,
        );

        add_triangle(
            lower_a, upper_b, lower_b,
            vertices, normals, triangles,
        );
    }
}

pub struct Gemstone;

impl Gemstone {
    pub fn create(
        sides: usize,
        material: Material,
        transform: Transform,
    ) -> PolyMesh {
        assert!(sides >= 3, "A gemstone needs at least 3 sides");

        let mut vertices = Vec::new();
        let mut normals = Vec::new();
        let mut triangles = Vec::new();

        let top_y = 0.20;
        let crown_y = 0.20;
        let girdle_y = -0.10;
        let bottom_y = -1.0;

        let top_radius = 0.30;
        let crown_radius = 0.75;
        let girdle_radius = 1.0;

        vertices.push(Vec3::new(0.0, top_y, 0.0));
  
        for i in 0..sides {
            let angle = 2.0 * PI * i as f32 / sides as f32;

            vertices.push(Vec3::new(
                top_radius * angle.cos(),
                top_y,
                top_radius * angle.sin(),
            ));
        }

     
        for i in 0..sides {
            let angle = 2.0 * PI * i as f32 / sides as f32;

            vertices.push(Vec3::new(
                crown_radius * angle.cos(),
                crown_y,
                crown_radius * angle.sin(),
            ));
        }

     
        for i in 0..sides {
            let angle = 2.0 * PI * i as f32 / sides as f32;

            vertices.push(Vec3::new(
                girdle_radius * angle.cos(),
                girdle_y,
                girdle_radius * angle.sin(),
            ));
        }

    
        let bottom_index = vertices.len();
        vertices.push(Vec3::new(0.0, bottom_y, 0.0));

     
        let top_ring = 1;
        let crown_ring = 1 + sides;
        let girdle_ring = 1 + 2 * sides;



        for i in 0..sides {
            let next = (i + 1) % sides;

            add_triangle(
                0,
                top_ring + i,
                top_ring + next,
                &vertices,
                &mut normals,
                &mut triangles,
            );
        }

        connect_rings(
            top_ring,
            crown_ring,
            sides,
            &vertices,
            &mut normals,
            &mut triangles,
        );

        connect_rings(
            crown_ring,
            girdle_ring,
            sides,
            &vertices,
            &mut normals,
            &mut triangles,
        );

        for i in 0..sides {
            let next = (i + 1) % sides;

            add_triangle(
                girdle_ring + i,
                bottom_index,
                girdle_ring + next,
                &vertices,
                &mut normals,
                &mut triangles,
            );
        }

        PolyMesh::new(
            vertices,
            normals,
            triangles,
            transform,
            material,
        )
    }
}
