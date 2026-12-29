use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound, play_sound, play_sound_once},
    color::{Color, RED, WHITE},
    input::{MouseButton, is_mouse_button_pressed, mouse_position},
    miniquad,
    shapes::{draw_circle, draw_rectangle, draw_rectangle_lines},
    texture::{Texture2D, draw_texture},
    window::Conf,
};

use crate::{
    board::Board,
    engine::{decode_move_data, get_engine_move},
};

pub const CELL_SIZE: f32 = 100.0;
pub const HEIGHT: f32 = 8.0 * CELL_SIZE;
pub const WIDTH: f32 = 8.0 * CELL_SIZE;

pub struct Game {
    pub board: Board,
    pub placement_flags: PlacementFlags,
    pub textures: Textures,
    pub sounds: Sounds,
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
pub struct Sounds {
    pub place_sound: Sound,
    pub capture_sound: Sound,
    pub castle_sound: Sound,
    pub illegal_sound: Sound,
    pub game_start_sound: Sound,
    pub game_end_sound: Sound,
}

#[derive(Clone)]
pub struct PlacementFlags {
    pub is_placing: bool,
    pub is_waiting_for_engine: bool,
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
    pub async fn new() -> Game {
        Game {
            board: Board::new(),
            textures: Textures::new(),
            placement_flags: PlacementFlags::new(),
            sounds: Sounds::new().await,
        }
    }
    pub fn step(&mut self) {
        if self.board.game_flags.is_game_ended {
            return;
        }

        if self.placement_flags.is_waiting_for_engine {
            let move_data = get_engine_move(self.board, 3, false);
            self.board.handle_move(move_data);
            self.placement_flags.is_waiting_for_engine = false;
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            self.handle_placement();
        }
    }
    pub fn render_step(&self) {
        self.draw_board();

        if self.placement_flags.is_placing {
            self.render_legal_moves();
        }

        self.render_pieces();
    }

    fn render_pieces(&self) {
        for i in 0..64 {
            // If piece on this cell is being placed, draw it on the camera pos instead
            if self.placement_flags.is_placing && i == self.placement_flags.selected_cell {
                continue;
            }

            let x: f32 = (i % 8) as f32 * CELL_SIZE;
            let y: f32 = (7.0 - (i / 8) as f32) * CELL_SIZE;

            let board = &self.board;

            let piece = board.get_piece_on_cell(i);
            if let Some(p) = piece {
                draw_texture(&self.get_piece_texture(p), x, y, WHITE);

                let king_cell = self.board.get_king_cell(board.game_flags.is_white_turn);
                if board.game_flags.is_in_check && king_cell == i {
                    draw_rectangle_lines(x, y, CELL_SIZE, CELL_SIZE, 15.0, RED);
                }
            }
        }

        if self.placement_flags.is_placing {
            self.draw_selected_piece();
        }
    }
    fn render_legal_moves(&self) {
        let legal_moves = self.placement_flags.selected_legal_moves.clone().unwrap();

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

        let selected_piece = self.placement_flags.selected_piece.unwrap();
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
        let game_flags = self.board.game_flags;

        if self.placement_flags.is_placing {
            self.place_piece(cell);
        } else if let Some(val) = piece {
            if self.board.is_piece_white(val) != game_flags.is_white_turn {
                return;
            }

            let legal_moves = self.board.get_strictly_legal_moves_of_piece(val, cell);

            self.placement_flags.change_placement_flags(
                Some(true),
                None,
                Some(Some(val)),
                Some(Some(legal_moves)),
                Some(cell),
            );
        }
    }

    fn place_piece(&mut self, cell: u16) {
        let selected_legal_moves = self.placement_flags.selected_legal_moves.clone().unwrap();
        let mut moved = false;
        let params = PlaySoundParams {
            looped: false,
            volume: 20.0,
        };

        for move_data in selected_legal_moves {
            let (_, target, is_castle, _, is_capture, _) = decode_move_data(move_data);
            if target as u16 != cell {
                continue;
            }

            moved = true;
            self.board.handle_move(move_data);

            if is_capture {
                play_sound(&self.sounds.capture_sound, params);
            } else if is_castle {
                play_sound(&self.sounds.castle_sound, params);
            } else {
                play_sound(&self.sounds.place_sound, params);
            }

            if self.board.game_flags.is_game_ended {
                play_sound_once(&self.sounds.game_end_sound);
            }
            break;
        }

        if !moved {
            play_sound_once(&self.sounds.illegal_sound);
        }

        self.placement_flags.change_placement_flags(
            Some(false),
            Some(moved),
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

impl Sounds {
    pub async fn new() -> Sounds {
        Sounds {
            place_sound: load_sound("./assets/move.wav").await.unwrap(),
            capture_sound: load_sound("./assets/capture.wav").await.unwrap(),
            castle_sound: load_sound("./assets/castle.wav").await.unwrap(),
            illegal_sound: load_sound("./assets/illegal.wav").await.unwrap(),
            game_start_sound: load_sound("./assets/game-start.wav").await.unwrap(),
            game_end_sound: load_sound("./assets/game-end.wav").await.unwrap(),
        }
    }
}

impl PlacementFlags {
    pub fn new() -> PlacementFlags {
        PlacementFlags {
            is_placing: false,
            is_waiting_for_engine: false,
            selected_piece: None,
            selected_legal_moves: None,
            selected_cell: 0,
        }
    }
    pub fn change_placement_flags(
        &mut self,
        is_placing: Option<bool>,
        is_waiting_for_engine: Option<bool>,
        selected_piece: Option<Option<Piece>>,
        selected_legal_moves: Option<Option<Vec<u32>>>,
        selected_cell: Option<u16>,
    ) {
        if let Some(val) = is_placing {
            self.is_placing = val;
        }

        if let Some(val) = is_waiting_for_engine {
            self.is_waiting_for_engine = val;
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
