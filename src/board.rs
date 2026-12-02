use crate::ui::Piece;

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

    fn get_legal_moves_of_piece(piece: Piece, pos: u16) -> Vec<u32> {}
}

pub fn generate_move(
    origin: u8,
    target: u8,
    is_castle: bool,
    is_promote: bool,
    is_capture: bool,
    is_en_passant: bool,
) -> u32 {
    let mut move_data: u32 = 0;

    move_data ^= (origin << 12) as u32;
    move_data ^= (target << 4) as u32;
    move_data ^= if is_castle { 8 } else { 0 };
    move_data ^= if is_promote { 4 } else { 0 };
    move_data ^= if is_capture { 2 } else { 0 };
    move_data ^= if is_en_passant { 1 } else { 0 };

    move_data
}
