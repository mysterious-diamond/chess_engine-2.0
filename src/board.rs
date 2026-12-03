use crate::{engine::generate_move, ui::Piece};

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

impl Board {
    pub fn new() -> Board {
        Board {
            wp: 71776119061217280,
            wn: 4755801206503243776,
            wb: 2594073385365405696,
            wr: 9295429630892703744,
            wq: 1152921504606846976,
            wk: 576460752303423488,
            bp: 65280,
            bn: 66,
            bb: 36,
            br: 129,
            bq: 16,
            bk: 8,
        }
    }
    pub fn get_piece_on_cell(&self, cell: u16) -> Option<Piece> {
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
    pub fn toggle_piece_on_cell(&mut self, piece: Piece, cell: u16) {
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

    pub fn get_legal_moves_of_piece(&self, piece: Piece, pos: u16) -> Vec<u32> {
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
        println!("ye");
        let mut moves: Vec<u32> = Vec::new();
        let is_white = self.is_piece_white(self.get_piece_on_cell(pos).unwrap());
        let dir: i8 = if is_white { 1 } else { -1 };
        let promotion_row = if is_white { 7 } else { 0 };

        let target = (pos as i8 + 8 * dir) as u16;
        println!("{}", target);
        // forward path
        if self.get_piece_on_cell(target).is_none() {
            let is_promote = (target / 8) == promotion_row;
            moves.push(generate_move(
                pos as u8,
                target as u8,
                false,
                is_promote,
                false,
                false,
            ));

            let target: u16 = (target as i8 + 8 * dir) as u16;
            let is_empty = self.get_piece_on_cell(target).is_none();
            let is_moved = (pos / 8) != if is_white { 1 } else { 6 };

            if !is_promote && is_empty && !is_moved {
                let is_promote = (target / 8) == promotion_row;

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

        // diag - 1
        let target = (pos as i8 + 7 * dir) as u16;
        let piece_on_target = self.get_piece_on_cell(target);
        let is_enemy_on_target =
            !piece_on_target.is_none() && self.is_piece_white(piece_on_target.unwrap()) != is_white;

        if target / 8 == pos / 8 && is_enemy_on_target {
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

        // diag - 2
        let target = (pos as i8 + 9 * dir) as u16;
        let piece_on_target = self.get_piece_on_cell(target);
        let is_enemy_on_target =
            !piece_on_target.is_none() && self.is_piece_white(piece_on_target.unwrap()) != is_white;

        if target / 8 == pos / 8 && is_enemy_on_target {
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

        moves
    }
    fn get_knight_legal_moves(&self, pos: u16) -> Vec<u32> {
        vec![]
    }
    fn get_bishop_legal_moves(&self, pos: u16) -> Vec<u32> {
        vec![]
    }
    fn get_rook_legal_moves(&self, pos: u16) -> Vec<u32> {
        vec![]
    }
    fn get_queen_legal_moves(&self, pos: u16) -> Vec<u32> {
        vec![]
    }
    fn get_king_legal_moves(&self, pos: u16) -> Vec<u32> {
        vec![]
    }

    fn is_piece_white(&self, piece: Piece) -> bool {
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
}
