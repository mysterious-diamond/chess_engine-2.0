use macroquad::{
    self,
    color::{BLACK, Color},
    miniquad,
    shapes::draw_rectangle,
    window::{Conf, clear_background, next_frame},
};

const CELL_SIZE: f32 = 100.0;
const HEIGHT: f32 = 8.0 * CELL_SIZE;
const WIDTH: f32 = 8.0 * CELL_SIZE;

fn chess_window() -> Conf {
    Conf {
        window_title: "Chess engine".to_owned(),
        window_height: HEIGHT as i32,
        window_width: WIDTH as i32,
        window_resizable: false,
        platform: miniquad::conf::Platform {
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(chess_window)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_board();
        next_frame().await;
    }
}

fn draw_board() {
    for i in 0..64 {
        let col = i % 8;
        let row = i / 8;

        let x: f32 = col as f32 * CELL_SIZE;
        let y: f32 = row as f32 * CELL_SIZE;
        if (i % 2 == 0 && row % 2 == 0) || (i % 2 == 1 && row % 2 == 1) {
            draw_rectangle(
                x,
                y,
                CELL_SIZE,
                CELL_SIZE,
                Color::new(0.4627, 0.5882, 0.3373, 1.0),
            );
        } else {
            draw_rectangle(
                x,
                y,
                CELL_SIZE,
                CELL_SIZE,
                Color::new(0.9333, 0.9333, 0.8235, 1.0),
            );
        }
    }
}
