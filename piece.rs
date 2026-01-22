use macroquad::prelude::*;
use crate::field::Field;

pub const BLOCK: f32 = 30.0;
#[derive(Clone)]
pub struct Piece {
    pub shape: Vec<(i32, i32)>,
    pub x: i32,
    pub y: i32,
    pub color: Color,
}

pub fn rotate_piece(s: &Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    s.iter().map(|&(x, y)| (y, -x)).collect()
}

pub fn spawn_piece() -> Piece {
    let shapes = vec![
        (vec![(0,0),(-1,0),(1,0),(2,0)], BLUE),
        (vec![(0,0),(0,1),(1,0),(1,1)], YELLOW),
        (vec![(0,0),(-1,0),(1,0),(0,1)], PURPLE),
        (vec![(0,0),(-1,0),(0,1),(1,1)], GREEN),
        (vec![(0,0),(1,0),(0,1),(-1,1)], RED),
        (vec![(0,0),(-1,0),(-1,1),(1,0)], ORANGE),
        (vec![(0,0),(-1,0),(1,0),(1,1)], SKYBLUE),
    ];

    let (shape, color) = shapes[rand::gen_range(0, shapes.len())].clone();

    Piece {
        shape,
        x: 5,
        y: 0,
        color,
    }
}

pub fn collides(field: &Field, piece: &Piece) -> bool {
    for &(sx, sy) in &piece.shape {
        let x = piece.x + sx;
        let y = piece.y + sy;
        if x < 0 || x >= 10 || y < 0 || y >= 20 {
            return true;
        }
        if field.cells[y as usize][x as usize].is_filled() {
            return true;
        }
    }
    false
}

pub fn draw_piece(piece: &Piece) {
    for &(sx, sy) in &piece.shape {
        let x = (piece.x + sx) as f32 * BLOCK;
        let y = (piece.y + sy) as f32 * BLOCK;
        draw_rectangle(x, y, BLOCK-1.0, BLOCK-1.0, piece.color);
    }
}