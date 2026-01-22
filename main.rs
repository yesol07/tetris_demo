mod game;
mod piece;
mod field;
mod ui;

use macroquad::prelude::Conf;

fn window_conf() -> Conf {
    Conf {
        window_title: "Tetris".to_owned(),
        window_width: 450,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    game::run_game().await;
}