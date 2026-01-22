use macroquad::prelude::*;
pub async fn start_screen() {
    loop {
        clear_background(BLACK);
        
        draw_text("TETRIS", 80.0, 150.0, 80.0, BLUE);
        draw_text("Press SPACE to play", 40.0, 300.0, 40.0, WHITE);
        
        if is_key_pressed(KeyCode::Space) {
            return;
        }
        
        next_frame().await;
    }
}

pub async fn game_over_screen(score: usize) {
    loop {
        clear_background(BLACK);
        
        draw_text("GAME OVER", 60.0, 150.0, 70.0, RED);
        draw_text(&format!("Score: {}", score), 90.0, 250.0, 40.0, WHITE);
        draw_text("Press R to play again", 30.0, 350.0, 35.0, GRAY);
        draw_text("Press Q to leave", 80.0, 400.0, 35.0, GRAY);
        
        if is_key_pressed(KeyCode::R) {
            return;
        }
        if is_key_pressed(KeyCode::Q) {
            std::process::exit(0);
        }
        
        next_frame().await;
    }
}