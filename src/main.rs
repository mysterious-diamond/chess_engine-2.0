use macroquad::{
    self,
    audio::play_sound_once,
    color::BLACK,
    window::{clear_background, next_frame},
};

use crate::game::{Game, chess_window};

mod board;
mod engine;
mod game;
mod pst;

#[macroquad::main(chess_window)]
async fn main() {
    let mut game: Game = Game::new().await;
    play_sound_once(&game.sounds.game_start_sound);

    loop {
        game.step();
        clear_background(BLACK);

        game.render_step();
        next_frame().await;
    }
}
