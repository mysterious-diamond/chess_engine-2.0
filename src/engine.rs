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
