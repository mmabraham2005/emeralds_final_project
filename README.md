# Chaos Emerald Ray Tracer

A Rust-based ray tracer developed for the CS 116A final project. This project procedurally models and renders all seven Chaos Emeralds (from the hit video game series: Sonic the Hedgehog), focusing on realistic gemstone appearance through reflection, refraction, Fresnel effects, dispersion, and light absorption.

The goal is to demonstrate how light interacts with faceted transparent materials and how those interactions affect the appearance of individual gemstone facets.

---

## Final Render

The scene features seven procedurally generated gemstones, each with a distinct color and optical material profile, arranged under studio lighting against a starfield background.
Found in images/chaos_emerald.png.

## Features

- **Procedural gemstone geometry:** Creates seven-sided faceted gemstones with a table, crown, girdle, and pointed pavilion.
- **Recursive reflection and refraction:** Traces reflected and transmitted rays through gemstone surfaces.
- **Snell's law:** Calculates refracted ray directions using each material's refractive index.
- **Fresnel reflection:** Uses Schlick's approximation to calculate angle-dependent reflection and transmission.
- **Total internal reflection:** Handles rays that cannot exit a gemstone and instead reflect internally.
- **Beer–Lambert absorption:** Attenuates light traveling through gemstones based on absorption coefficients and distance traveled.
- **RGB dispersion:** Uses separate refractive indices for red, green, and blue light to produce wavelength-dependent ray paths.
- **Facet-dependent lighting:** Uses facet orientation and light-path information to create variation across gemstone surfaces.
- **Transparent shadow attenuation:** Accounts for absorption and Fresnel transmission when light travels through transparent objects.
- **Anti-aliasing:** Uses 2×2 supersampling to reduce jagged edges.
- **Parallel rendering:** Uses Rayon to distribute rendering work across CPU threads.
- **Procedural background:** Generates a space environment with stars.

## Course Concepts and Lecture References

This project builds primarily on the second half of CS 116A, extending the ray tracer developed throughout the course.

| Lecture | Topic | Project implementation |
|---|---|---|
| Lecture 6 – Ray Tracing | Primary rays, scene traversal, and pixel rendering | `renderer.rs`, `camera.rs`, `film.rs` |
| Lecture 7 – Intersections | Ray-triangle intersections, hit records, surface normals, and epsilon offsets | `triangle.rs`, `poly_mesh.rs`, `hit.rs` |
| Lecture 8 – Shading | Ambient, diffuse, and specular lighting | `renderer.rs`, `material.rs` |
| Lecture 9 – Shadows and Reflection | Shadow rays, recursive reflection, and depth limits | `renderer.rs`, `refraction.rs` |
| Lecture 10 – Refraction | Snell's law, total internal reflection, Fresnel reflectance, and refractive indices | `refraction.rs`, `renderer.rs`, `material.rs` |
| Lecture 11 – Meshes | Triangle-mesh geometry, face normals, and mesh construction | `poly_mesh.rs`, `gemstone.rs` |
| Lecture 12 – Mesh Rendering | Ray intersection and shading of triangle meshes | `triangle.rs`, `poly_mesh.rs`, `renderer.rs` |


## How the Renderer Works

### 1. Procedural Gemstone Geometry

Each gemstone is constructed from triangular faces organized into four main regions:

- **Table:** The flat upper surface.
- **Crown:** The angled facets above the girdle.
- **Girdle:** The widest region surrounding the gemstone.
- **Pavilion:** The lower facets that converge toward a bottom point.

The geometry is generated programmatically rather than loaded from an external 3D model.

### 2. Reflection and Refraction

When a ray intersects a gemstone, the renderer calculates the reflected and refracted directions.

Snell's law determines the direction of transmitted light based on the refractive indices of the surrounding medium and gemstone.

The renderer also uses Schlick's approximation to estimate Fresnel reflectance. This allows the amount of reflected and transmitted light to vary with the angle at which light meets the gemstone surface.

Total internal reflection is handled when a ray inside a gemstone cannot pass through the boundary and is reflected back into the material.

### 3. Beer–Lambert Absorption

Light loses intensity as it travels through a gemstone. The renderer models this behavior using the Beer–Lambert law:

\[
T(d) = e^{-\sigma_a d}
\]

where:

- \(T(d)\) is the remaining light transmission.
- \(\sigma_a\) is the absorption coefficient.
- \(d\) is the distance traveled through the material.

Different absorption coefficients for red, green, and blue light allow each gemstone to produce a distinct transmitted color.

### 4. Dispersion

The renderer uses different refractive indices for the red, green, and blue color channels.

Each channel follows its own refracted path, allowing wavelength-dependent separation of light within the gemstone.

### 5. Facet-Dependent Lighting

The appearance of a faceted gemstone depends on the orientation of its surfaces and how light travels through the material.

The renderer accounts for facet orientation and transmitted lighting to create variation across individual gemstone faces rather than treating the gemstone as a uniformly colored transparent object.

## Gemstone Materials

The scene contains seven gemstones:

- Red
- Yellow
- Blue
- Green
- Cyan
- Purple
- White

Three optical material profiles are used to introduce variation in the gemstones' appearance.

| Material profile | Red IOR | Green IOR | Blue IOR | Shininess |
|---|---:|---:|---:|---:|
| Garnet-like | 1.73 | 1.74 | 1.75 | 120 |
| Sapphire-like | 1.76 | 1.77 | 1.78 | 160 |
| Emerald-like | 1.57 | 1.58 | 1.59 | 90 |

These are stylized rendering profiles inspired by gemstone materials, not measured optical data for specific specimens. Each gemstone also has its own diffuse color and absorption coefficients.

## Requirements

- Rust toolchain
- Cargo (included with Rust)

## Build and Run

The project uses Cargo to manage dependencies and compile the ray tracer.

### 1. Clone the repository

```bash
git clone https://github.com/mmabraham2005/emeralds_final_project.git
cd emeralds_final_project
```

### 2. Build the optimized release version

```bash
cargo build --release
```

### 3. Run the renderer

```bash
cargo run --release
```

The renderer generates the final image:

```text
images/chaos_emerald.png
```

The first build downloads and compiles the dependencies specified in `Cargo.toml`.

### Reproducing the Render

To regenerate the final render from the source code, run:

```bash
cargo run --release
```

The renderer uses the scene and camera configuration in `main.rs`. The output is saved as `chaos_emerald.png`.

## Before and After: Conventional Shading vs. Gemstone Rendering

The before-and-after images are included in the repository under the `images/` directory. 

The before image shows the seven gemstones rendered using conventional surface lighting. Their appearance is determined primarily by diffuse and specular lighting calculations. Although the gemstones have faceted geometry and distinct base colors, the rendering does not simulate the way light travels through transparent gemstone materials. This is the original implementation I had when originally rendering the gems.

The after image uses the complete gemstone rendering implementation. It adds recursive ray tracing for reflection and refraction, Fresnel reflectance to determine how much light reflects versus transmits at a surface, and Beer–Lambert absorption to attenuate light as it travels through the gemstones. The renderer also uses wavelength-dependent refractive indices to approximate dispersion, producing different paths for red, green, and blue light.

These techniques make the gemstones appear more like transparent cut stones rather than opaque colored objects. Their appearance depends not only on their surface orientation and lighting, but also on the interaction of light with their material properties and internal geometry.

Both images use the same scene, gemstone geometry, camera position, lighting, and background.

## Bug/Fix Demonstration: Incorrect Triangle Normals

The bug/fix comparison images are included in the repository under the `images/` directory. 

The initial gemstone geometry had inconsistent triangle winding, which caused some facet normals to point inward rather than outward. Since the renderer uses surface normals to calculate lighting, incorrect normal directions could cause facets to respond incorrectly to illumination.

I corrected this in `gemstone.rs` by calculating each triangle's geometric normal using the cross product of its edges. I then checked the normal against the triangle's centroid. If the normal pointed inward, I reversed the triangle's vertex winding to produce an outward-facing normal.

The comparison uses a single green emerald with the same geometry, material, camera, lighting, and background in both renders. The only difference is whether the normal-direction correction is enabled.


## Rendering Configuration and Measurements

| Setting | Value |
|---|---:|
| Image resolution | 1200 × 675 |
| Aspect ratio | 16:9 |
| Supersampling | 2 × 2 samples per pixel |
| Number of gemstones | 7 |
| Gemstone mesh | 7 sides per stone |
| Rendering method | CPU ray tracing |
| Parallelization | Rayon |
| Output format | PNG |
| Recorded release render time | Approximately 211.5 seconds |

**Hardware used for the recorded render:**

**Hardware used for the recorded render:**
- **CPU:** 13th Gen Intel Core i7-1355U (10 cores, 12 logical processors)
- **RAM:** 16 GB DDR4 (2667 MT/s)
- **GPU:** Intel Iris Xe Graphics
- **Operating System:** Windows 11
- **Rendering:** Rust release build with Rayon CPU parallelization. The renderer uses the CPU; the GPU is not used for rendering.

## Project Structure

```text
emeralds_final_project/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── images/
│   ├── chaos_emerald.png
│   ├── before_after.png
│   └── bug_fix.png
└── src/
    ├── main.rs
    ├── camera.rs
    ├── film.rs
    ├── ray.rs
    ├── transform.rs
    ├── material.rs
    ├── light.rs
    ├── hit.rs
    ├── shape.rs
    ├── plane.rs
    ├── triangle.rs
    ├── poly_mesh.rs
    ├── gemstone.rs
    ├── scene.rs
    └── renderer.rs
```

### Important Source Files

| File | Responsibility |
|---|---|
| `main.rs` | Creates the camera, scene, gemstones, and rendering configuration |
| `gemstone.rs` | Procedurally generates the faceted gemstone geometry |
| `poly_mesh.rs` | Stores triangular meshes and performs mesh intersections |
| `triangle.rs` | Implements ray-triangle intersection |
| `renderer.rs` | Performs ray tracing, lighting, reflection, refraction, absorption, dispersion, and supersampling |
| `refraction.rs` | Contains refraction, reflection, and Fresnel calculations |
| `material.rs` | Defines diffuse, specular, refractive, dispersion, and absorption properties |
| `scene.rs` | Stores scene geometry and lights |
| `film.rs` | Stores and saves the rendered image |
| `camera.rs` | Defines the camera and generates primary rays |
| `transform.rs` | Handles object-space and world-space transformations |


## Academic References

The following academic sources informed the project's rendering techniques and implementation.

1. Whitted, T. (1980). "An Improved Illumination Model for Shaded Display." *Communications of the ACM*, 23(6), 343–349. https://doi.org/10.1145/358876.358882

   Provides the foundation for recursive ray tracing, including reflection, refraction, and illumination calculations.

2. Schlick, C. (1994). "An Inexpensive BRDF Model for Physically-based Rendering." *Computer Graphics Forum*, 13(3), 233–246. https://doi.org/10.1111/1467-8659.1330233

   Provides the basis for the Schlick approximation used to calculate angle-dependent Fresnel reflectance.

3. Pharr, M., Jakob, W., & Humphreys, G. (2023). *Physically Based Rendering: From Theory to Implementation* (4th ed.). MIT Press. https://pbr-book.org/4ed/

   Provides additional background on physically based light transport, dielectric materials, refraction, and absorption.

These references also appear on the final project poster.

## Third-Party Assets and Acknowledgments

The gemstone geometry and space background are procedurally generated within the project. No external gemstone models or texture images are used.

Rust dependencies are listed in `Cargo.toml` and managed through Cargo.

## Final Project Deliverables

- **Source code:** [GitHub repository](https://github.com/mmabraham2005/emeralds_final_project)
- **Final render:** `chaos_emerald.png`
- **Before-and-after comparison:** `chaos_emerald_before.png, chaos_emerald_after.png`
- **Bug/fix demonstration:** `bug_before.png, bug_after.png`
- **Poster:** **_implement here_**
- **5-minute narrated video:** **_implement here_**
