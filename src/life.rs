use crate::color::Color;
use crate::framebuffer::Framebuffer;

pub const ALIVE_COLOR: Color = Color::new(0, 230, 120);
pub const DEAD_COLOR: Color = Color::BLACK;

fn is_alive(fb: &Framebuffer, x: i32, y: i32) -> bool {
    fb.get_color(x, y) == ALIVE_COLOR
}

fn count_live_neighbors(fb: &Framebuffer, x: i32, y: i32) -> u8 {
    let mut count = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            if is_alive(fb, x + dx, y + dy) {
                count += 1;
            }
        }
    }
    count
}

/// Advances the board by exactly one generation, following Conway's rules:
/// - live cell with < 2 live neighbors dies (underpopulation)
/// - live cell with 2 or 3 live neighbors survives
/// - live cell with > 3 live neighbors dies (overpopulation)
/// - dead cell with exactly 3 live neighbors becomes alive (reproduction)
///
/// All neighbor counts are read from the framebuffer via get_color() before
/// any cell is written via point(), so the whole generation is computed from
/// a single consistent snapshot of the previous frame.
pub fn step(fb: &mut Framebuffer) {
    let width = fb.width as i32;
    let height = fb.height as i32;
    let mut next_alive = vec![false; (width * height) as usize];

    for y in 0..height {
        for x in 0..width {
            let alive = is_alive(fb, x, y);
            let neighbors = count_live_neighbors(fb, x, y);
            let will_be_alive = matches!((alive, neighbors), (true, 2) | (true, 3) | (false, 3));
            next_alive[(y * width + x) as usize] = will_be_alive;
        }
    }

    for y in 0..height {
        for x in 0..width {
            let color = if next_alive[(y * width + x) as usize] {
                ALIVE_COLOR
            } else {
                DEAD_COLOR
            };
            fb.point(x, y, color);
        }
    }
}
