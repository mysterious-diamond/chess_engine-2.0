use macroquad::{
    color::{Color, WHITE},
    miniquad,
    shapes::draw_rectangle,
    texture::{Texture2D, draw_texture},
    window::Conf,
};

pub const CELL_SIZE: f32 = 100.0;
pub const HEIGHT: f32 = 8.0 * CELL_SIZE;
pub const WIDTH: f32 = 8.0 * CELL_SIZE;

pub struct Textures {
    pub wp: Texture2D,
    pub wn: Texture2D,
    pub wb: Texture2D,
    pub wr: Texture2D,
    pub wq: Texture2D,
    pub wk: Texture2D,
    pub bp: Texture2D,
    pub bn: Texture2D,
    pub bb: Texture2D,
    pub br: Texture2D,
    pub bq: Texture2D,
    pub bk: Texture2D,
}

pub struct Board {
    pub wp: u64,
    pub wn: u64,
    pub wb: u64,
    pub wr: u64,
    pub wq: u64,
    pub wk: u64,
    pub bp: u64,
    pub bb: u64,
    pub bn: u64,
    pub br: u64,
    pub bq: u64,
    pub bk: u64,
}

impl Textures {
    pub fn new() -> Textures {
        Textures {
            wp: Texture2D::from_file_with_format(include_bytes!("../assets/wp.png"), None),
            wn: Texture2D::from_file_with_format(include_bytes!("../assets/wn.png"), None),
            wb: Texture2D::from_file_with_format(include_bytes!("../assets/wb.png"), None),
            wr: Texture2D::from_file_with_format(include_bytes!("../assets/wr.png"), None),
            wq: Texture2D::from_file_with_format(include_bytes!("../assets/wq.png"), None),
            wk: Texture2D::from_file_with_format(include_bytes!("../assets/wk.png"), None),
            bp: Texture2D::from_file_with_format(include_bytes!("../assets/bp.png"), None),
            bn: Texture2D::from_file_with_format(include_bytes!("../assets/bn.png"), None),
            bb: Texture2D::from_file_with_format(include_bytes!("../assets/bb.png"), None),
            br: Texture2D::from_file_with_format(include_bytes!("../assets/br.png"), None),
            bq: Texture2D::from_file_with_format(include_bytes!("../assets/bq.png"), None),
            bk: Texture2D::from_file_with_format(include_bytes!("../assets/bk.png"), None),
        }
    }
}

impl Board {
    pub fn new() -> Board {
        Board {
            wp: 71776119061217280,
            wn: 4755801206503243776,
            wb: 2594073385365405696,
            wr: 9295429630892703744,
            wq: 576460752303423488,
            wk: 1152921504606846976,
            bp: 65280,
            bn: 66,
            bb: 36,
            br: 129,
            bq: 8,
            bk: 16,
        }
    }

    pub fn render_pieces(&self, textures: &Textures) {
        for i in 0..64 {
            let x: f32 = (i % 8) as f32 * CELL_SIZE;
            let y: f32 = (i / 8) as f32 * CELL_SIZE;

            if self.wp & (1u64 << i) != 0 {
                draw_texture(&textures.wp, x, y, WHITE);
            } else if self.wn & (1u64 << i) != 0 {
                draw_texture(&textures.wn, x, y, WHITE);
            } else if self.wb & (1u64 << i) != 0 {
                draw_texture(&textures.wb, x, y, WHITE);
            } else if self.wr & (1u64 << i) != 0 {
                draw_texture(&textures.wr, x, y, WHITE);
            } else if self.wq & (1u64 << i) != 0 {
                draw_texture(&textures.wq, x, y, WHITE);
            } else if self.wk & (1u64 << i) != 0 {
                draw_texture(&textures.wk, x, y, WHITE);
            } else if self.bp & (1u64 << i) != 0 {
                draw_texture(&textures.bp, x, y, WHITE);
            } else if self.bn & (1u64 << i) != 0 {
                draw_texture(&textures.bn, x, y, WHITE);
            } else if self.bb & (1u64 << i) != 0 {
                draw_texture(&textures.bb, x, y, WHITE);
            } else if self.br & (1u64 << i) != 0 {
                draw_texture(&textures.br, x, y, WHITE);
            } else if self.bq & (1u64 << i) != 0 {
                draw_texture(&textures.bq, x, y, WHITE);
            } else if self.bk & (1u64 << i) != 0 {
                draw_texture(&textures.bk, x, y, WHITE);
            }
        }
    }
}

pub fn chess_window() -> Conf {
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

pub fn draw_board() {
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
