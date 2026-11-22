//maybe delete later?

use glam::Vec3;
use image::RgbImage;

#[derive(Debug, Clone)]
pub struct Texture {
    image: RgbImage,
}

impl Texture {
    pub fn load(filename: &str) -> Result<Self, String> {
        let image = image::open(filename)
            .map_err(|error| {
                format!("Could not load texture: {}", error)
            })?
            .to_rgb8();

        Ok(Self { image })
    }

    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        let width = self.image.width();
        let height = self.image.height();

        let u = u.rem_euclid(1.0);

        let v = v.clamp(0.0, 1.0);

        let x = (u * width as f32) as u32;
        let y = (v * height as f32) as u32;

        let x = x.min(width - 1);
        let y = y.min(height - 1);

        let pixel = self.image.get_pixel(x, y);

        Vec3::new(
            pixel[0] as f32/255.0,
            pixel[1] as f32/255.0,
            pixel[2] as f32/255.0,
        )
    }

    pub fn width(&self) -> u32 {
        self.image.width()
    }

    pub fn height(&self) -> u32 {
        self.image.height()
    }
}
