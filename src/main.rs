use macroquad::{
    self,
    color::BLACK,
    window::{clear_background, next_frame},
};

use crate::ui::{Game, chess_window};

mod board;
mod engine;
mod ui;

#[macroquad::main(chess_window)]
async fn main() {
    let mut game: Game = Game::new();

    loop {
        game.step();
        clear_background(BLACK);

        game.render_step();
        next_frame().await;
    }
}
