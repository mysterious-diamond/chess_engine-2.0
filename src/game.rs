use macroquad::{
    color::{Color, RED, WHITE},
    input::{MouseButton, is_mouse_button_pressed, mouse_position},
    miniquad,
    shapes::{draw_circle, draw_rectangle, draw_rectangle_lines},
    texture::{Texture2D, draw_texture},
    window::Conf,
};

use crate::{
    board::Board,
    engine::{decode_castle_flags, decode_move_data, encode_castle_flags},
};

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

#[derive(Clone)]
pub struct GameFlags {
    pub is_placing: bool,
    pub is_en_passant_available: bool,
    pub is_in_check: bool,
    pub is_white_turn: bool,
    pub castle_flags: u8,
    pub selected_piece: Option<Piece>,
    pub selected_legal_moves: Option<Vec<u32>>,
    pub selected_cell: u16,
}

#[derive(Clone, Copy, PartialEq)]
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
    pub fn render_step(&self) {
        self.draw_board();

        if self.game_flags.is_placing {
            self.render_legal_moves();
        }

        self.render_pieces();
    }

    fn render_pieces(&self) {
        for i in 0..64 {
            // If piece on this cell is being placed, draw it on the camera pos instead
            if self.game_flags.is_placing && i == self.game_flags.selected_cell {
                continue;
            }

            let x: f32 = (i % 8) as f32 * CELL_SIZE;
            let y: f32 = (7.0 - (i / 8) as f32) * CELL_SIZE;

            let board = &self.board;

            let piece = board.get_piece_on_cell(i);
            if let Some(p) = piece {
                draw_texture(&self.get_piece_texture(p), x, y, WHITE);

                let king_cell = self.board.get_king_cell(self.game_flags.is_white_turn);
                if self.game_flags.is_in_check && king_cell == i {
                    draw_rectangle_lines(x, y, CELL_SIZE, CELL_SIZE, 15.0, RED);
                }
            }
        }

        if self.game_flags.is_placing {
            self.draw_selected_piece();
        }
    }
    fn render_legal_moves(&self) {
        let legal_moves = self.game_flags.selected_legal_moves.clone().unwrap();

        for move_data in legal_moves {
            let (_, target, _, _, _, _) = decode_move_data(move_data);

            let x = (target % 8) as f32 * CELL_SIZE + CELL_SIZE / 2.0;
            let y = (7 - target / 8) as f32 * CELL_SIZE + CELL_SIZE / 2.0;
            draw_circle(x, y, CELL_SIZE / 2.0 - 20.0, Color::new(0.0, 0.0, 0.0, 0.3));
        }
    }
    fn draw_board(&self) {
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
    fn draw_selected_piece(&self) {
        let (x, y) = mouse_position();

        let selected_piece = self.game_flags.selected_piece.unwrap();
        draw_texture(
            &self.get_piece_texture(selected_piece),
            x - CELL_SIZE / 2.0,
            y - CELL_SIZE / 2.0,
            WHITE,
        );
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
        let (x, y) = mouse_position();
        let y = HEIGHT - y;

        let cell = (x / CELL_SIZE) as u16 + (y / CELL_SIZE) as u16 * 8;
        let piece = self.board.get_piece_on_cell(cell);

        if self.game_flags.is_placing {
            self.place_piece(cell);
        } else if let Some(val) = piece {
            if self.board.is_piece_white(val) != self.game_flags.is_white_turn {
                return;
            }

            let legal_moves = self.board.get_strictly_legal_moves_of_piece(
                val,
                cell,
                self.game_flags.castle_flags,
            );
            self.game_flags.change_flags(
                Some(true),
                None,
                None,
                None,
                None,
                Some(Some(val)),
                Some(Some(legal_moves)),
                Some(cell),
            );
        }
    }

    fn place_piece(&mut self, cell: u16) {
        let selected_piece = self.game_flags.selected_piece.unwrap();
        let selected_legal_moves = self.game_flags.selected_legal_moves.clone().unwrap();
        let selected_cell = self.game_flags.selected_cell;

        let mut moved = false;
        let mut enable_en_passant = false;

        for move_data in selected_legal_moves {
            let (origin, target, is_castle, _, _, _) = decode_move_data(move_data);
            if target as u16 != cell {
                continue;
            }

            self.board.move_piece(selected_piece, move_data);
            moved = true;

            let is_pawn = selected_piece == Piece::WhitePawn || selected_piece == Piece::BlackPawn;
            let is_moved_2_rows_front = origin.abs_diff(target) == 16;

            if is_pawn && is_moved_2_rows_front {
                enable_en_passant = true;
            }

            if is_castle {
                let first_pos = target - 2;
                let second_pos = target + 1;

                let mut rook = self.board.get_piece_on_cell(first_pos as u16);
                if let Some(p) = rook {
                    self.board.toggle_piece_on_cell(p, first_pos as u16);
                    self.board.toggle_piece_on_cell(p, second_pos as u16);
                } else {
                    rook = self.board.get_piece_on_cell(second_pos as u16);
                    self.board
                        .toggle_piece_on_cell(rook.unwrap(), second_pos as u16);
                    self.board
                        .toggle_piece_on_cell(rook.unwrap(), first_pos as u16 + 1);
                }
            }

            break;
        }

        let is_white_turn = if moved {
            !self.game_flags.is_white_turn
        } else {
            self.game_flags.is_white_turn
        };

        // abbreviations, first letter is team, w = white, b = black.
        // second letter is type of castle, l = long, s = short.
        let (mut ws_castle, mut wl_castle, mut bs_castle, mut bl_castle) =
            decode_castle_flags(self.game_flags.castle_flags);

        if selected_piece == Piece::WhiteKing && moved {
            ws_castle = false;
            wl_castle = false;
        }

        if selected_piece == Piece::BlackKing && moved {
            bs_castle = false;
            bl_castle = false;
        }

        if selected_piece == Piece::WhiteRook && moved {
            if selected_cell == 0 {
                wl_castle = false;
            }

            if selected_cell == 7 {
                ws_castle = false;
            }
        }

        if selected_piece == Piece::BlackRook && moved {
            if selected_cell == 56 {
                bl_castle = false;
            }

            if selected_cell == 63 {
                bs_castle = false;
            }
        }

        let castle_flags = encode_castle_flags(ws_castle, wl_castle, bs_castle, bl_castle);

        self.game_flags.change_flags(
            Some(false),
            Some(enable_en_passant),
            Some(self.board.is_in_check(is_white_turn, castle_flags)),
            Some(is_white_turn),
            Some(castle_flags),
            Some(None),
            Some(None),
            Some(0),
        );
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
            is_en_passant_available: false,
            is_in_check: false,
            is_white_turn: true,
            castle_flags: encode_castle_flags(true, true, true, true),
            selected_piece: None,
            selected_legal_moves: None,
            selected_cell: 0,
        }
    }
    pub fn change_flags(
        &mut self,
        is_placing: Option<bool>,
        is_en_passant_available: Option<bool>,
        is_in_check: Option<bool>,
        is_white_turn: Option<bool>,
        castle_flags: Option<u8>,
        selected_piece: Option<Option<Piece>>,
        selected_legal_moves: Option<Option<Vec<u32>>>,
        selected_cell: Option<u16>,
    ) {
        if let Some(val) = is_placing {
            self.is_placing = val;
        }

        if let Some(val) = is_en_passant_available {
            self.is_en_passant_available = val;
        }

        if let Some(val) = is_in_check {
            self.is_in_check = val;
        }

        if let Some(val) = is_white_turn {
            self.is_white_turn = val;
        }

        if let Some(val) = castle_flags {
            self.castle_flags = val;
        }

        if let Some(val) = selected_piece {
            self.selected_piece = val;
        }

        if let Some(val) = selected_legal_moves {
            self.selected_legal_moves = val;
        }

        if let Some(val) = selected_cell {
            self.selected_cell = val;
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
