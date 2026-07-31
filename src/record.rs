use conway_game_of_life::color::Color as GolColor;
use conway_game_of_life::framebuffer::Framebuffer;
use conway_game_of_life::{life, patterns, BOARD_HEIGHT, BOARD_WIDTH};
use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, RgbaImage};
use std::env;
use std::fs::File;

const SCALE: u32 = 4;
const FRAME_DELAY_MS: u64 = 80;
const NUM_FRAMES: u32 = 220;

fn render_frame(fb: &Framebuffer) -> RgbaImage {
    let width = fb.width as u32 * SCALE;
    let height = fb.height as u32 * SCALE;
    let mut img = RgbaImage::new(width, height);

    for y in 0..fb.height as i32 {
        for x in 0..fb.width as i32 {
            let c = fb.get_color(x, y);
            let pixel = image::Rgba([c.r, c.g, c.b, 255]);
            for sy in 0..SCALE {
                for sx in 0..SCALE {
                    img.put_pixel(x as u32 * SCALE + sx, y as u32 * SCALE + sy, pixel);
                }
            }
        }
    }
    img
}

fn main() {
    let out_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/demo.gif".to_string());

    let mut fb = Framebuffer::new(BOARD_WIDTH, BOARD_HEIGHT, GolColor::BLACK);
    for (x, y) in patterns::initial_state() {
        fb.point(x, y, life::ALIVE_COLOR);
    }

    if let Some(parent) = std::path::Path::new(&out_path).parent() {
        std::fs::create_dir_all(parent).expect("could not create output directory");
    }
    let file = File::create(&out_path).expect("could not create gif file");
    let mut encoder = GifEncoder::new_with_speed(file, 10);
    encoder
        .set_repeat(Repeat::Infinite)
        .expect("could not set gif repeat mode");

    for gen in 0..NUM_FRAMES {
        let img = render_frame(&fb);
        let frame = Frame::from_parts(img, 0, 0, Delay::from_saturating_duration(
            std::time::Duration::from_millis(FRAME_DELAY_MS),
        ));
        encoder.encode_frame(frame).expect("could not encode frame");
        life::step(&mut fb);
        if gen % 30 == 0 {
            eprintln!("rendered frame {gen}/{NUM_FRAMES}");
        }
    }

    eprintln!("done: wrote {NUM_FRAMES} frames to {out_path}");
}
