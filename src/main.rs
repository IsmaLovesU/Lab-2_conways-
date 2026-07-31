use conway_game_of_life::color::Color as GolColor;
use conway_game_of_life::framebuffer::Framebuffer;
use conway_game_of_life::{life, patterns, BOARD_HEIGHT, BOARD_WIDTH};
use raylib::prelude::*;

const SCALE: i32 = 8;

fn to_raylib_color(c: GolColor) -> Color {
    Color::new(c.r, c.g, c.b, 255)
}

fn render(fb: &Framebuffer, d: &mut RaylibDrawHandle) {
    d.clear_background(Color::BLACK);
    for y in 0..fb.height as i32 {
        for x in 0..fb.width as i32 {
            let color = fb.get_color(x, y);
            if color != fb.background_color {
                d.draw_rectangle(x * SCALE, y * SCALE, SCALE, SCALE, to_raylib_color(color));
            }
        }
    }
}

fn main() {
    let window_width = BOARD_WIDTH as i32 * SCALE;
    let window_height = BOARD_HEIGHT as i32 * SCALE;

    let (mut rl, thread) = raylib::init()
        .size(window_width, window_height)
        .title("Conway's Game of Life")
        .build();
    rl.set_target_fps(10);

    let mut fb = Framebuffer::new(BOARD_WIDTH, BOARD_HEIGHT, GolColor::BLACK);
    for (x, y) in patterns::initial_state() {
        fb.point(x, y, life::ALIVE_COLOR);
    }

    let mut generation: u64 = 0;

    while !rl.window_should_close() {
        {
            let mut d = rl.begin_drawing(&thread);
            render(&fb, &mut d);
            d.draw_text(
                &format!("Generation: {generation}"),
                10,
                10,
                20,
                Color::YELLOW,
            );
        }
        // The game logic itself already sets every cell (dead or alive)
        // every frame, so the framebuffer never needs to be cleared here.
        life::step(&mut fb);
        generation += 1;
    }
}
