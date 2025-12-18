use macroquad::prelude::*;

const BLOCK_SIZE: f32 = 30.0;
const WIDTH: i32 = 10;
const HEIGHT: i32 = 20;

struct Piece {
    x: i32,
    y: i32,
}

impl Piece {
    fn new() -> Self {
        Piece { x: WIDTH / 2, y: 0 }
    }

    fn update(&mut self) {
        self.y += 1;
    }

    fn draw(&self) {
        draw_rectangle(
            self.x as f32 * BLOCK_SIZE,
            self.y as f32 * BLOCK_SIZE,
            BLOCK_SIZE,
            BLOCK_SIZE,
            BLUE,
        );
    }
}

#[macroquad::main("Tetris Demo")]
async fn main() {
    let mut piece = Piece::new();
    let mut timer = 0.0;
    let fall_speed = 0.3;

    loop {
        clear_background(BLACK);

        if is_key_pressed(KeyCode::Left) {
            piece.x -= 1;
        }
        if is_key_pressed(KeyCode::Right) {
            piece.x += 1;
        }
        if is_key_pressed(KeyCode::Down) {
            piece.y += 1;
        }

        timer += get_frame_time();
        if timer > fall_speed {
            timer = 0.0;
            piece.update();
        }

        if piece.y >= HEIGHT {
            piece = Piece::new();
        }

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                draw_rectangle_lines(
                    x as f32 * BLOCK_SIZE,
                    y as f32 * BLOCK_SIZE,
                    BLOCK_SIZE,
                    BLOCK_SIZE,
                    1.0,
                    GRAY,
                );
            }
        }

        piece.draw();

        next_frame().await;
    }
}
