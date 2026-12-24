pub fn generate_move(
    origin: u8,
    target: u8,
    is_castle: bool,
    is_promote: bool,
    is_capture: bool,
    is_en_passant: bool,
) -> u32 {
    let mut move_data: u32 = 0;

    move_data ^= (origin as u32) << 12;
    move_data ^= (target as u32) << 4;
    move_data ^= if is_castle { 8 } else { 0 };
    move_data ^= if is_promote { 4 } else { 0 };
    move_data ^= if is_capture { 2 } else { 0 };
    move_data ^= if is_en_passant { 1 } else { 0 };

    move_data
}
pub fn decode_move_data(move_data: u32) -> (u8, u8, bool, bool, bool, bool) {
    let origin = (move_data >> 12) as u8;
    let target = (move_data >> 4) as u8;
    let is_castle = move_data & 8 != 0;
    let is_promote = move_data & 4 != 0;
    let is_capture = move_data & 2 != 0;
    let is_en_passant = move_data & 1 != 0;

    (
        origin,
        target,
        is_castle,
        is_promote,
        is_capture,
        is_en_passant,
    )
}

pub fn encode_castle_flags(
    white_short_castle: bool,
    white_long_castle: bool,
    black_short_castle: bool,
    black_long_castle: bool,
) -> u8 {
    let mut res: u8 = 0;

    if white_short_castle {
        res |= 1
    }
    if white_long_castle {
        res |= 2
    }
    if black_short_castle {
        res |= 4
    }
    if black_long_castle {
        res |= 8
    }

    res
}
pub fn decode_castle_flags(castle_flags: u8) -> (bool, bool, bool, bool) {
    (
        castle_flags & 1 != 0,
        castle_flags & 2 != 0,
        castle_flags & 4 != 0,
        castle_flags & 8 != 0,
    )
}
