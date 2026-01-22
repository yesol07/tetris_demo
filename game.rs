use macroquad::prelude::*;
use crate::field::{Field, draw_field, clear_lines, lock_piece};
use crate::piece::{Piece, spawn_piece, rotate_piece, collides, draw_piece, BLOCK};
use crate::ui::{start_screen, game_over_screen};

pub async fn run_game() {
    loop {
        start_screen().await;

        let mut field = Field::new();
        let mut current = spawn_piece();
        let mut next_piece = spawn_piece();
        let mut drop_timer = 0.0;
        let mut score = 0;

        'game_loop: loop {
            clear_background(BLACK);

            if is_key_pressed(KeyCode::Left) {
                let mut m = current.clone();
                m.x -= 1;
                if !collides(&field, &m) { current = m; }
            }
            if is_key_pressed(KeyCode::Right) {
                let mut m = current.clone();
                m.x += 1;
                if !collides(&field, &m) { current = m; }
            }
            if is_key_pressed(KeyCode::Down) {
                let mut m = current.clone();
                m.y += 1;
                if !collides(&field, &m) { current = m; }
            }
            if is_key_pressed(KeyCode::Up) {
                let mut r = current.clone();
                r.shape = rotate_piece(&r.shape);
                if !collides(&field, &r) { current = r; }
            }
            if is_key_pressed(KeyCode::Space) {
                let mut m = current.clone();
                while { m.y += 1; !collides(&field, &m) } {}
                m.y -= 1;
                current = m;
            }

            drop_timer += get_frame_time();
            if drop_timer > 0.5 {
                drop_timer = 0.0;
                let mut m = current.clone();
                m.y += 1;

                if collides(&field, &m) {
                    lock_piece(&mut field, &current);
                    score += clear_lines(&mut field) * 100;
                    current = next_piece;
                    next_piece = spawn_piece();

                    if collides(&field, &current) {
                        break 'game_loop;
                    }
                } else {
                    current = m;
                }
            }

            draw_field(&field);
            draw_piece(&current);

            draw_line(300.0, 0.0, 300.0, 600.0, 2.0, GRAY);
            draw_text("SCORE", 320.0, 50.0, 30.0, WHITE);
            draw_text(&format!("{}", score), 320.0, 80.0, 40.0, YELLOW);
            draw_text("NEXT:", 320.0, 150.0, 30.0, WHITE);

            for (dx, dy) in &next_piece.shape {
                draw_rectangle(
                    370.0 + *dx as f32 * BLOCK,
                    200.0 + *dy as f32 * BLOCK,
                    BLOCK - 1.0,
                    BLOCK - 1.0,
                    next_piece.color,
                );
            }

            next_frame().await;
        }

        game_over_screen(score).await;
    }
}