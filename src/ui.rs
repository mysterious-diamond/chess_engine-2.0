use macroquad::{
    color::{Color, WHITE},
    input::{MouseButton, is_mouse_button_pressed, mouse_position},
    miniquad,
    shapes::draw_rectangle,
    texture::{Texture2D, draw_texture},
    window::Conf,
};

use crate::board::Board;

pub const CELL_SIZE: f32 = 100.0;
pub const HEIGHT: f32 = 8.0 * CELL_SIZE;
pub const WIDTH: f32 = 8.0 * CELL_SIZE;

pub struct Game {
    pub board: Board,
    pub game_flags: GameFlags,
    pub textures: Textures,
}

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

pub struct GameFlags {
    pub is_placing: bool,
    pub selected_piece: Option<Piece>,
    pub selected_cell: u16,
}

#[derive(Clone, Copy)]
pub enum Piece {
    WhitePawn,
    WhiteKnight,
    WhiteBishop,
    WhiteRook,
    WhiteQueen,
    WhiteKing,
    BlackPawn,
    BlackKnight,
    BlackBishop,
    BlackRook,
    BlackQueen,
    BlackKing,
}

impl Game {
    pub fn new() -> Game {
        Game {
            board: Board::new(),
            textures: Textures::new(),
            game_flags: GameFlags::new(),
        }
    }
    pub fn step(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) {
            self.handle_placement();
        }
    }
    pub fn render_pieces(&self) {
        for i in 0..64 {
            // If piece on this cell is being placed, draw it on the camera pos instead
            if self.game_flags.is_placing && i == self.game_flags.selected_cell {
                self.draw_selected_piece();
                continue;
            }

            let x: f32 = (i % 8) as f32 * CELL_SIZE;
            let y: f32 = (i / 8) as f32 * CELL_SIZE;

            let board = &self.board;

            let piece = board.get_piece_on_cell(i);
            if piece.is_none() {
                continue;
            }

            let piece = piece.unwrap();
            draw_texture(&self.get_piece_texture(piece), x, y, WHITE);
        }
    }
    pub fn draw_board(&self) {
        for i in 0..64 {
            let col = i % 8;
            let row = i / 8;

            let x: f32 = col as f32 * CELL_SIZE;
            let y: f32 = row as f32 * CELL_SIZE;
            let color: Color = if (i % 2 == 0 && row % 2 == 0) || (i % 2 == 1 && row % 2 == 1) {
                Color::new(0.4627, 0.5882, 0.3373, 1.0)
            } else {
                Color::new(0.9333, 0.9333, 0.8235, 1.0)
            };

            draw_rectangle(x, y, CELL_SIZE, CELL_SIZE, color);
        }
    }

    fn get_piece_texture(&self, piece: Piece) -> Texture2D {
        match piece {
            Piece::WhitePawn => self.textures.wp.clone(),
            Piece::WhiteKnight => self.textures.wn.clone(),
            Piece::WhiteBishop => self.textures.wb.clone(),
            Piece::WhiteRook => self.textures.wr.clone(),
            Piece::WhiteQueen => self.textures.wq.clone(),
            Piece::WhiteKing => self.textures.wk.clone(),
            Piece::BlackPawn => self.textures.bp.clone(),
            Piece::BlackKnight => self.textures.bn.clone(),
            Piece::BlackBishop => self.textures.bb.clone(),
            Piece::BlackRook => self.textures.br.clone(),
            Piece::BlackQueen => self.textures.bq.clone(),
            Piece::BlackKing => self.textures.bk.clone(),
        }
    }
    fn handle_placement(&mut self) {
        let game_flags = &mut self.game_flags;
        let (x, y) = mouse_position();

        let (column, row) = ((x / CELL_SIZE) as u16, (y / CELL_SIZE) as u16);
        let cell = column + row * 8;
        let piece = self.board.get_piece_on_cell(cell);

        if game_flags.is_placing {
            let selected_piece = game_flags.selected_piece.unwrap();
            let selected_cell = game_flags.selected_cell;

            self.board
                .toggle_piece_on_cell(selected_piece, selected_cell);
            self.board.toggle_piece_on_cell(selected_piece, cell);

            game_flags.is_placing = false;
            game_flags.selected_piece = None;
        }

        if let Some(val) = piece {
            game_flags.is_placing = true;
            game_flags.selected_piece = Some(val);
            game_flags.selected_cell = cell;
        }
    }
    fn draw_selected_piece(&self) {
        let (x, y) = mouse_position();

        let selected_piece = self.game_flags.selected_piece.unwrap();
        draw_texture(&self.get_piece_texture(selected_piece), x, y, WHITE);
    }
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

impl GameFlags {
    pub fn new() -> GameFlags {
        GameFlags {
            is_placing: false,
            selected_piece: None,
            selected_cell: 0,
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
