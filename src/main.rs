use macroquad::{
    self,
    color::BLACK,
    window::{clear_background, next_frame},
};

use crate::ui::{Board, Textures, chess_window, draw_board};

mod ui;

#[macroquad::main(chess_window)]
async fn main() {
    let mut board: Board = Board::new();
    let textures: Textures = Textures::new();

    loop {
        clear_background(BLACK);
        draw_board();
        board.render_pieces(&textures);
        next_frame().await;
    }
}
