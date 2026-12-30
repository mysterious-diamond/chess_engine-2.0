// TODO :
// TIDY UP CODE

use crate::{
    engine::{decode_castle_flags, decode_move_data, encode_castle_flags, generate_move},
    game::Piece,
};

#[derive(Clone, Copy)]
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
    pub game_flags: GameFlags,
}

#[derive(Clone, Copy)]
pub struct GameFlags {
    pub is_in_check: bool,
    pub is_white_turn: bool,
    pub is_promotion_available: bool,
    pub is_game_ended: bool,
    pub castle_flags: u8,
    pub pawn_moved_2_steps: Option<u16>,
}

impl Board {
    pub fn new() -> Board {
        Board {
            wp: 65280,
            wn: 66,
            wb: 36,
            wr: 129,
            wq: 8,
            wk: 16,
            bp: 71776119061217280,
            bn: 4755801206503243776,
            bb: 2594073385365405696,
            br: 9295429630892703744,
            bq: 576460752303423488,
            bk: 1152921504606846976,
            game_flags: GameFlags::new(),
        }
    }

    pub fn get_piece_on_cell(&self, cell: u16) -> Option<Piece> {
        let cell = cell as u64;

        if self.wp & (1u64 << cell) != 0 {
            Some(Piece::WhitePawn)
        } else if self.wn & (1u64 << cell) != 0 {
            Some(Piece::WhiteKnight)
        } else if self.wb & (1u64 << cell) != 0 {
            Some(Piece::WhiteBishop)
        } else if self.wr & (1u64 << cell) != 0 {
            Some(Piece::WhiteRook)
        } else if self.wq & (1u64 << cell) != 0 {
            Some(Piece::WhiteQueen)
        } else if self.wk & (1u64 << cell) != 0 {
            Some(Piece::WhiteKing)
        } else if self.bp & (1u64 << cell) != 0 {
            Some(Piece::BlackPawn)
        } else if self.bn & (1u64 << cell) != 0 {
            Some(Piece::BlackKnight)
        } else if self.bb & (1u64 << cell) != 0 {
            Some(Piece::BlackBishop)
        } else if self.br & (1u64 << cell) != 0 {
            Some(Piece::BlackRook)
        } else if self.bq & (1u64 << cell) != 0 {
            Some(Piece::BlackQueen)
        } else if self.bk & (1u64 << cell) != 0 {
            Some(Piece::BlackKing)
        } else {
            None
        }
    }
    pub fn handle_move(&mut self, move_data: u32) {
        if self.game_flags.is_promotion_available {
            return;
        }

        let (origin, target, _, is_promote, _, _) = decode_move_data(move_data);
        let piece = self.get_piece_on_cell(origin as u16).unwrap();

        self.move_piece(piece, move_data);
        let is_white_turn = !self.game_flags.is_white_turn;
        let is_check = self.is_in_check(is_white_turn);

        let castle_flags = self.get_new_castling_flags(piece, origin as u16);
        let pawn_moved_2_steps = if origin.abs_diff(target) == 16 {
            Some(target as u16)
        } else {
            None
        };

        self.game_flags.change_game_flags(
            is_check,
            is_white_turn,
            is_promote,
            self.has_game_ended(),
            castle_flags,
            pawn_moved_2_steps,
        );
    }
    pub fn move_piece(&mut self, piece: Piece, move_data: u32) {
        let (origin, target, is_castle, _, is_capture, is_en_passant) = decode_move_data(move_data);

        if is_capture {
            self.toggle_piece_on_cell(
                self.get_piece_on_cell(target as u16).unwrap(),
                target as u16,
            );
        }

        self.toggle_piece_on_cell(piece, origin as u16);
        self.toggle_piece_on_cell(piece, target as u16);

        if is_castle {
            self.handle_castling(target as u16);
        }

        if is_en_passant {
            self.handle_en_passant();
        }
    }
    pub fn promote_pawn(&mut self, new_piece: Piece) {
        if !self.game_flags.is_promotion_available {
            panic!("promote_pawn func called while promotion flag is off");
        }

        let cell = self
            .get_promotion_pawn_cell()
            .expect("No pawn found in promotion row");
        let pawn = self.get_piece_on_cell(cell).unwrap();

        self.toggle_piece_on_cell(pawn, cell);
        self.toggle_piece_on_cell(new_piece, cell);
        self.game_flags.is_promotion_available = false;
    }

    pub fn is_piece_white(&self, piece: Piece) -> bool {
        matches!(
            piece,
            Piece::WhitePawn
                | Piece::WhiteKnight
                | Piece::WhiteBishop
                | Piece::WhiteRook
                | Piece::WhiteQueen
                | Piece::WhiteKing
        )
    }
    pub fn get_king_cell(&self, is_white: bool) -> u16 {
        for i in 0u16..64 {
            let piece = self.get_piece_on_cell(i);
            if let Some(p) = piece
                && (is_white && p == Piece::WhiteKing || !is_white && p == Piece::BlackKing)
            {
                return i;
            }
        }

        0
    }

    pub fn get_strictly_legal_moves_of_piece(&self, piece: Piece, pos: u16) -> Vec<u32> {
        let moves = self.get_legal_moves_of_piece(piece, pos);
        let mut new_moves: Vec<u32> = Vec::new();

        for move_data in moves {
            let mut test_board = *self;
            test_board.move_piece(piece, move_data);

            if !test_board.is_in_check(self.is_piece_white(piece)) {
                new_moves.push(move_data);
            }
        }

        new_moves
    }
    pub fn is_in_check(&self, is_white: bool) -> bool {
        let moves = self.get_all_legal_moves_of_team(!is_white);
        for move_data in moves {
            let (_, target, _, _, _, _) = decode_move_data(move_data);
            let king_cell = self.get_king_cell(is_white);

            if target as u16 == king_cell {
                return true;
            }
        }

        false
    }
    pub fn get_all_strictly_legal_moves_of_team(&self, is_white: bool) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();

        for cell in 0u16..64 {
            let piece = self.get_piece_on_cell(cell);

            if let Some(val) = piece
                && self.is_piece_white(val) == is_white
            {
                moves.append(&mut self.get_strictly_legal_moves_of_piece(val, cell));
            }
        }

        moves
    }

    fn has_game_ended(&self) -> bool {
        let moves = self.get_all_strictly_legal_moves_of_team(self.game_flags.is_white_turn);
        moves.is_empty()
    }
    fn get_all_legal_moves_of_team(&self, is_white: bool) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();

        for cell in 0u16..64 {
            let piece = self.get_piece_on_cell(cell);

            if let Some(val) = piece
                && self.is_piece_white(val) == is_white
            {
                moves.append(&mut self.get_legal_moves_of_piece(val, cell));
            }
        }

        moves
    }
    fn get_legal_moves_of_piece(&self, piece: Piece, pos: u16) -> Vec<u32> {
        match piece {
            Piece::WhitePawn | Piece::BlackPawn => self.get_pawn_legal_moves(pos),
            Piece::WhiteKnight | Piece::BlackKnight => self.get_knight_legal_moves(pos),
            Piece::WhiteBishop | Piece::BlackBishop => self.get_bishop_legal_moves(pos),
            Piece::WhiteRook | Piece::BlackRook => self.get_rook_legal_moves(pos),
            Piece::WhiteQueen | Piece::BlackQueen => self.get_queen_legal_moves(pos),
            Piece::WhiteKing | Piece::BlackKing => self.get_king_legal_moves(pos),
        }
    }

    fn get_pawn_legal_moves(&self, pos: u16) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();
        let is_white = self.is_piece_white(self.get_piece_on_cell(pos).unwrap());
        let dir: i8 = if is_white { 1 } else { -1 };

        self.insert_pawn_forward_moves(&mut moves, pos);
        self.insert_pawn_diag_moves(&mut moves, pos);

        if let Some(moved_pos) = self.game_flags.pawn_moved_2_steps
            && pos.abs_diff(moved_pos) == 1
        {
            let target = (moved_pos as i8 + 8 * dir) as u8;
            if self.get_piece_on_cell(target as u16).is_none() && pos / 8 == moved_pos / 8 {
                moves.push(generate_move(pos as u8, target, false, false, false, true));
            }
        }

        moves
    }
    fn get_knight_legal_moves(&self, pos: u16) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();
        let possible_targets: Vec<u16> = self.get_knight_possible_targets(pos);

        let piece = self.get_piece_on_cell(pos).unwrap();
        let team = self.is_piece_white(piece);

        for target in possible_targets {
            let piece_on_target = self.get_piece_on_cell(target);
            let is_capture = if let Some(p) = piece_on_target {
                if team == self.is_piece_white(p) {
                    continue;
                }

                true
            } else {
                false
            };

            moves.push(generate_move(
                pos as u8,
                target as u8,
                false,
                false,
                is_capture,
                false,
            ));
        }

        moves
    }
    fn get_bishop_legal_moves(&self, pos: u16) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();
        let ranges: [(u16, u16); 4] = [(0, 0), (7, 0), (0, 7), (7, 7)];

        // left upper diagonal
        for range in ranges {
            let mut col: u16 = pos % 8;
            let mut row: u16 = pos / 8;

            let is_col_limit =
                |col: u16| -> bool { (range.0 == 7 && col == 0) || (range.0 == 0 && col == 7) };
            let is_row_limit =
                |row: u16| -> bool { (range.1 == 7 && row == 0) || (range.1 == 0 && row == 7) };

            while !is_col_limit(col) && !is_row_limit(row) {
                col = if range.0 == 0 { col + 1 } else { col - 1 };
                row = if range.1 == 0 { row + 1 } else { row - 1 };

                let stop = self.insert_rook_or_bishop_moves(&mut moves, col, row, pos);
                if stop {
                    break;
                }
            }
        }

        moves
    }
    fn get_rook_legal_moves(&self, pos: u16) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();

        let original_row = pos / 8;
        let original_column = pos % 8;

        for row in original_row + 1..=7 {
            let stop = self.insert_rook_or_bishop_moves(&mut moves, original_column, row, pos);
            if stop {
                break;
            }
        }

        if original_row != 0 {
            for row in (0..=original_row - 1).rev() {
                let stop = self.insert_rook_or_bishop_moves(&mut moves, original_column, row, pos);
                if stop {
                    break;
                }
            }
        }

        for column in original_column + 1..=7 {
            let stop = self.insert_rook_or_bishop_moves(&mut moves, column, original_row, pos);
            if stop {
                break;
            }
        }

        if original_column != 0 {
            for column in (0..=original_column - 1).rev() {
                let stop = self.insert_rook_or_bishop_moves(&mut moves, column, original_row, pos);
                if stop {
                    break;
                }
            }
        }

        moves
    }
    fn get_queen_legal_moves(&self, pos: u16) -> Vec<u32> {
        let mut moves = self.get_bishop_legal_moves(pos);
        let rook_moves = self.get_rook_legal_moves(pos);

        for move_data in rook_moves {
            moves.push(move_data);
        }

        moves
    }
    fn get_king_legal_moves(&self, pos: u16) -> Vec<u32> {
        let mut moves: Vec<u32> = Vec::new();

        self.insert_king_normal_moves(&mut moves, pos);

        let piece = self.get_piece_on_cell(pos).unwrap();
        let is_team_white = self.is_piece_white(piece);

        let castle_flags = self.game_flags.castle_flags;
        let (ws_castle, wl_castle, bs_castle, bl_castle) = decode_castle_flags(castle_flags);
        let flags = [ws_castle, wl_castle, bs_castle, bl_castle];
        let numbers: Vec<(u16, u16, u8)> = vec![(4, 7, 6), (4, 0, 2), (60, 63, 62), (60, 56, 58)];

        for i in 0..flags.len() {
            if !flags[i] || (is_team_white && i >= 2) || (!is_team_white && i <= 1) {
                continue;
            }

            let king_cell = numbers[i].0;

            if self.is_castle_type_available(numbers[i]) {
                moves.push(generate_move(
                    king_cell as u8,
                    numbers[i].2,
                    true,
                    false,
                    false,
                    false,
                ));
            }
        }

        moves
    }

    fn handle_en_passant(&mut self) {
        let capture_cell = self.game_flags.pawn_moved_2_steps;
        let capture_cell = if let Some(val) = capture_cell {
            val
        } else {
            return;
        };

        let capture_piece = self
            .get_piece_on_cell(capture_cell)
            .expect("No pawn found on en passant cell");

        self.toggle_piece_on_cell(capture_piece, capture_cell);
    }
    fn handle_castling(&mut self, target: u16) {
        let first_pos = target - 2;
        let second_pos = target + 1;

        let mut rook = self.get_piece_on_cell(first_pos);
        if let Some(p) = rook {
            self.toggle_piece_on_cell(p, first_pos);
            self.toggle_piece_on_cell(p, second_pos);
        } else {
            rook = self.get_piece_on_cell(second_pos);
            self.toggle_piece_on_cell(rook.unwrap(), second_pos);
            self.toggle_piece_on_cell(rook.unwrap(), first_pos + 1);
        }
    }
    fn toggle_piece_on_cell(&mut self, piece: Piece, cell: u16) {
        match piece {
            Piece::WhitePawn => self.wp ^= 1u64 << cell,
            Piece::WhiteKnight => self.wn ^= 1u64 << cell,
            Piece::WhiteBishop => self.wb ^= 1u64 << cell,
            Piece::WhiteRook => self.wr ^= 1u64 << cell,
            Piece::WhiteQueen => self.wq ^= 1u64 << cell,
            Piece::WhiteKing => self.wk ^= 1u64 << cell,
            Piece::BlackPawn => self.bp ^= 1u64 << cell,
            Piece::BlackKnight => self.bn ^= 1u64 << cell,
            Piece::BlackBishop => self.bb ^= 1u64 << cell,
            Piece::BlackRook => self.br ^= 1u64 << cell,
            Piece::BlackQueen => self.bq ^= 1u64 << cell,
            Piece::BlackKing => self.bk ^= 1u64 << cell,
        }
    }
    fn get_new_castling_flags(&self, piece: Piece, cell: u16) -> u8 {
        // abbreviations, first letter is team, w = white, b = black.
        // second letter is type of castle, l = long, s = short.
        let (mut ws_castle, mut wl_castle, mut bs_castle, mut bl_castle) =
            decode_castle_flags(self.game_flags.castle_flags);

        if piece == Piece::WhiteKing {
            ws_castle = false;
            wl_castle = false;
        }

        if piece == Piece::BlackKing {
            bs_castle = false;
            bl_castle = false;
        }

        if piece == Piece::WhiteRook {
            if cell == 0 {
                wl_castle = false;
            }

            if cell == 7 {
                ws_castle = false;
            }
        }

        if piece == Piece::BlackRook {
            if cell == 56 {
                bl_castle = false;
            }

            if cell == 63 {
                bs_castle = false;
            }
        }

        encode_castle_flags(ws_castle, wl_castle, bs_castle, bl_castle)
    }

    fn insert_pawn_forward_moves(&self, moves: &mut Vec<u32>, pos: u16) {
        let piece = self.get_piece_on_cell(pos).expect("No pawn here somehow");
        let is_white = self.is_piece_white(piece);
        let dir = if is_white { 1 } else { -1 };
        let promotion_row = if is_white { 7 } else { 0 };

        let offsets = vec![8 * dir, 16 * dir];
        for offset in offsets {
            let target = (pos as i8 + offset) as u16;
            let is_empty = self.get_piece_on_cell(target).is_none();

            if !is_empty {
                break;
            }
            let is_moved = (pos / 8) != if is_white { 1 } else { 6 };
            let is_promote = (target / 8) == promotion_row;

            if offset.abs() == 16 && is_moved {
                continue;
            }

            moves.push(generate_move(
                pos as u8,
                target as u8,
                false,
                is_promote,
                false,
                false,
            ));
        }
    }
    fn insert_pawn_diag_moves(&self, moves: &mut Vec<u32>, pos: u16) {
        let piece = self.get_piece_on_cell(pos).expect("No pawn here somehow");
        let is_white = self.is_piece_white(piece);
        let dir = if is_white { 1 } else { -1 };
        let promotion_row = if is_white { 7 } else { 0 };
        let offsets = vec![7 * dir, 9 * dir];

        for offset in offsets {
            let target = (pos as i8 + offset) as u16;

            let piece_on_target = self.get_piece_on_cell(target);
            let is_enemy_on_target = !piece_on_target.is_none()
                && self.is_piece_white(piece_on_target.unwrap()) != is_white;

            if (target / 8).abs_diff(pos / 8) == 1 && is_enemy_on_target {
                let is_promote = target / 8 == promotion_row;

                moves.push(generate_move(
                    pos as u8,
                    target as u8,
                    false,
                    is_promote,
                    true,
                    false,
                ));
            }
        }
    }

    fn get_knight_possible_targets(&self, pos: u16) -> Vec<u16> {
        let col = pos % 8;
        let row = pos / 8;
        let mut possible_targets: Vec<u16> = Vec::new();

        if col > 0 {
            if row > 1 {
                possible_targets.push(pos - 17);
            }

            if row < 6 {
                possible_targets.push(pos + 15);
            }
        }

        if col < 7 {
            if row > 1 {
                possible_targets.push(pos - 15);
            }

            if row < 6 {
                possible_targets.push(pos + 17);
            }
        }

        if col > 1 {
            if row > 0 {
                possible_targets.push(pos - 10);
            }

            if row < 7 {
                possible_targets.push(pos + 6);
            }
        }

        if col < 6 {
            if row > 0 {
                possible_targets.push(pos - 6);
            }

            if row < 7 {
                possible_targets.push(pos + 10);
            }
        }

        possible_targets
    }

    // Return type is to determine if should exit loop
    fn insert_rook_or_bishop_moves(
        &self,
        moves: &mut Vec<u32>,
        col: u16,
        row: u16,
        pos: u16,
    ) -> bool {
        let cell = col + row * 8;
        let piece_on_cell = self.get_piece_on_cell(cell);
        let is_white = self.is_piece_white(self.get_piece_on_cell(pos).unwrap());

        let is_capture = if let Some(p) = piece_on_cell {
            if is_white == self.is_piece_white(p) {
                return true;
            }

            true
        } else {
            false
        };

        moves.push(generate_move(
            pos as u8, cell as u8, false, false, is_capture, false,
        ));

        is_capture
    }

    fn insert_king_normal_moves(&self, moves: &mut Vec<u32>, pos: u16) {
        let neighbors: Vec<Vec<i8>> = vec![vec![7, 8, 9], vec![-1, 1], vec![-7, -8, -9]];
        let is_team_white = self.is_piece_white(self.get_piece_on_cell(pos).unwrap());
        let row = pos / 8;

        for relative_row in 0..3 {
            let supposed_row = ((row + 1) as i8 - relative_row).max(0) as u16;

            for offset in neighbors[relative_row as usize].clone() {
                let target = (pos as i8 + offset) as u16;
                if target > 63 {
                    continue;
                }

                let target_row = target / 8;
                if target_row != supposed_row {
                    continue;
                }

                let piece_on_target = self.get_piece_on_cell(target);
                let is_capture = if let Some(p) = piece_on_target {
                    if is_team_white == self.is_piece_white(p) {
                        continue;
                    }

                    true
                } else {
                    false
                };

                moves.push(generate_move(
                    pos as u8,
                    target as u8,
                    false,
                    false,
                    is_capture,
                    false,
                ));
            }
        }
    }
    fn is_castle_type_available(&self, numbers: (u16, u16, u8)) -> bool {
        let rook_cell = numbers.1;

        let piece_on_rook_cell = self.get_piece_on_cell(rook_cell);
        let is_piece_there = !piece_on_rook_cell.is_none();
        let is_rook_there = is_piece_there
            && (piece_on_rook_cell.unwrap() == Piece::WhiteRook
                || piece_on_rook_cell.unwrap() == Piece::BlackRook);

        let (max, min) = (numbers.0.max(numbers.1), numbers.0.min(numbers.1));

        let mut is_path_clear = true;
        for j in (min + 1)..=(max - 1) {
            if !self.get_piece_on_cell(j).is_none() {
                is_path_clear = false;
                break;
            }
        }

        is_rook_there && is_path_clear
    }
    fn get_promotion_pawn_cell(&self) -> Option<u16> {
        for i in 56..64 {
            let piece = self.get_piece_on_cell(i);
            if let Some(val) = piece
                && val == Piece::WhitePawn
            {
                return Some(i);
            }
        }

        for i in 0..8 {
            let piece = self.get_piece_on_cell(i);
            if let Some(val) = piece
                && val == Piece::WhitePawn
            {
                return Some(i);
            }
        }

        None
    }
}

impl GameFlags {
    pub fn new() -> GameFlags {
        GameFlags {
            is_in_check: false,
            is_white_turn: true,
            is_promotion_available: false,
            is_game_ended: false,
            castle_flags: encode_castle_flags(true, true, true, true),
            pawn_moved_2_steps: None,
        }
    }
    pub fn change_game_flags(
        &mut self,
        is_in_check: bool,
        is_white_turn: bool,
        is_promotion_available: bool,
        is_game_ended: bool,
        castle_flags: u8,
        pawn_moved_2_steps: Option<u16>,
    ) {
        self.is_in_check = is_in_check;
        self.is_white_turn = is_white_turn;
        self.is_promotion_available = is_promotion_available;
        self.is_game_ended = is_game_ended;
        self.castle_flags = castle_flags;
        self.pawn_moved_2_steps = pawn_moved_2_steps;
    }
}
