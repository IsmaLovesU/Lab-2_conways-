use crate::color::Color;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub background_color: Color,
    buffer: Vec<Color>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize, background_color: Color) -> Self {
        Framebuffer {
            width,
            height,
            background_color,
            buffer: vec![background_color; width * height],
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(self.background_color);
    }

    /// Sets the color of a single cell (pixel) of the framebuffer.
    /// Out-of-bounds writes are silently ignored (dead border).
    pub fn point(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height {
            return;
        }
        self.buffer[y * self.width + x] = color;
    }

    /// Reads the color of a single cell (pixel) of the framebuffer.
    /// Out-of-bounds reads return the background color (dead border).
    pub fn get_color(&self, x: i32, y: i32) -> Color {
        if x < 0 || y < 0 {
            return self.background_color;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height {
            return self.background_color;
        }
        self.buffer[y * self.width + x]
    }

    pub fn as_slice(&self) -> &[Color] {
        &self.buffer
    }
}
