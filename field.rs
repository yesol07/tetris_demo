use macroquad::prelude::*;
use crate::piece::BLOCK;

#[derive(Clone, Copy, PartialEq)]
pub enum Cell {
    Empty,
    Filled(Color),
}

impl Cell {
    pub fn is_filled(&self) -> bool {
        matches!(self, Cell::Filled(_))
    }
}

pub struct Field {
    pub cells: [[Cell; 10]; 20],
}

impl Field {
    pub fn new() -> Self {
        Field { cells: [[Cell::Empty; 10]; 20] }
    }
}

pub fn draw_field(field: &Field) {
    for y in 0..20 {
        for x in 0..10 {
            if let Cell::Filled(color) = field.cells[y][x] {
                draw_rectangle(x as f32 * BLOCK, y as f32 * BLOCK, BLOCK-1.0, BLOCK-1.0, color);
            }
        }
    }
}

pub fn clear_lines(field: &mut Field) -> usize {
    let mut write = 19;
    let mut cleared = 0;
    
    for read in (0..20).rev() {
        let full = field.cells[read].iter().all(|c| c.is_filled());
        
        if !full {
            field.cells[write] = field.cells[read];
            write = write.saturating_sub(1);
        } else {
            cleared += 1;
        }
    }
    
    for y in 0..cleared {
        field.cells[y] = [Cell::Empty; 10];
    }
    cleared
}

pub fn lock_piece(field: &mut Field, piece: &crate::piece::Piece) {
    for &(sx, sy) in &piece.shape {
        let x = (piece.x + sx) as usize;
        let y = (piece.y + sy) as usize;
        if x < 10 && y < 20 {
            field.cells[y][x] = Cell::Filled(piece.color);
        }
    }
}