use glam::Vec3;
use image::{Rgb, RgbImage};

pub struct Film {
    width: u32,
    height: u32,
    pixels: Vec<Vec3>,
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Vec3::ZERO; (width * height) as usize],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Vec3) {
        let index = (y * self.width + x) as usize;
        self.pixels[index] = color;
    }

    pub fn save(&self, filename: &str) -> image::ImageResult<()> {
        let mut image = RgbImage::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.pixels[(y * self.width + x) as usize]
                    .clamp(Vec3::ZERO, Vec3::ONE);

                let r = (color.x * 255.0) as u8;
                let g = (color.y * 255.0) as u8;
                let b = (color.z * 255.0) as u8;

                image.put_pixel(x, y, Rgb([r, g, b]));
            }
        }

        image.save(filename)
    }
    pub fn pixels_mut(&mut self) -> &mut [Vec3] {
        &mut self.pixels
    }
}
