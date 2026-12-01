
use glam::Vec3;

use crate::hit::Hit;
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::Shape;
use crate::transform::Transform;
use crate::triangle::Triangle;

#[derive(Debug, Clone, Copy)]
pub struct TriangleIndices {
    pub vertices: [usize; 3],
    pub normals: [usize; 3],
}

pub struct PolyMesh {
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    triangles: Vec<TriangleIndices>,

    transform: Transform,
    material: Material,
}

impl PolyMesh {
    pub fn new(
        vertices: Vec<Vec3>,
        normals: Vec<Vec3>,
        triangles: Vec<TriangleIndices>,
        transform: Transform,
        material: Material,
    ) -> Self {
        Self {
            vertices,
            normals,
            triangles,
            transform,
            material,
        }
    }

    pub fn triangle_vertices(
        &self,
        triangle: &TriangleIndices,
    ) -> [Vec3; 3] {
        [
            self.vertices[triangle.vertices[0]],
            self.vertices[triangle.vertices[1]],
            self.vertices[triangle.vertices[2]],
        ]
    }

    pub fn triangle_normals(
        &self,
        triangle: &TriangleIndices,
    ) -> [Vec3; 3] {
        [
            self.normals[triangle.normals[0]],
            self.normals[triangle.normals[1]],
            self.normals[triangle.normals[2]],
        ]
    }

    pub fn vertices(&self) -> &[Vec3] {
        &self.vertices
    }

    pub fn normals(&self) -> &[Vec3] {
        &self.normals
    }

    pub fn triangles(&self) -> &[TriangleIndices] {
        &self.triangles
    }
}

impl Shape for PolyMesh {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }

    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<Hit> {

        let local_origin =
            self.transform.point_to_local(ray.origin());

        let local_direction =
            self.transform.vector_to_local(ray.direction());

        let local_ray = Ray::new(local_origin, local_direction);

        let mut closest_hit: Option<Hit> = None;
        let mut closest_t = t_max;

       for (facet_id, triangle) in self.triangles.iter().enumerate() {

            let vertices = self.triangle_vertices(triangle);
            let normals = self.triangle_normals(triangle);

            let triangle_hit = Triangle::hit(
                local_ray.origin(),
                local_ray.direction(),

                vertices[0],
                vertices[1],
                vertices[2],

                normals[0],
                normals[1],
                normals[2],
            );

            if let Some(local_hit) = triangle_hit {

                if local_hit.t < t_min || local_hit.t > closest_t {
                    continue;
                }

                let world_point =
                    self.transform.point_to_world(local_hit.point);

                let world_normal =
                    self.transform.normal_to_world(local_hit.normal);

                closest_t = local_hit.t;

                
                let local_centroid = (
                    vertices[0] + vertices[1] + vertices[2]
                ) / 3.0;

                let world_centroid =
                    self.transform.point_to_world(local_centroid);

                closest_t = local_hit.t;

                closest_hit = Some(Hit {
                    t: local_hit.t,
                    point: world_point,
                    normal: world_normal,
                    material: self.material.clone(),
                    u: 0.0,
                    v: 0.0,
                    facet_id: Some(facet_id),
                    facet_centroid: Some(world_centroid),
                });

            }
        }

        closest_hit
    }
}
