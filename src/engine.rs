use crate::{
    board::Board,
    game::Piece,
    pst::{PST_BISHOP, PST_KING, PST_KNIGHT, PST_PAWN, PST_QUEEN, PST_ROOK},
};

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

pub fn get_engine_move(board: Board, search_depth: u8, is_white: bool) -> u32 {
    let mut alpha = f64::NEG_INFINITY;
    let beta = f64::INFINITY;

    let mut moves = board.get_all_strictly_legal_moves_of_team(is_white);
    moves.sort_by_key(|m| if m & 2 == 2 { 0 } else { 1 });

    let mut chosen_move: u32 = 0;
    for move_data in moves {
        let mut new_board = board;
        new_board.handle_move(move_data);

        let score = -search(new_board, search_depth - 1, -beta, -alpha, !is_white);
        if score > alpha {
            alpha = score;
            chosen_move = move_data;
        }
    }

    chosen_move
}

fn search(board: Board, search_depth: u8, mut alpha: f64, beta: f64, is_white: bool) -> f64 {
    if board.game_flags.is_game_ended {
        return f64::NEG_INFINITY;
    }

    if search_depth == 0 {
        return quiescence(board, alpha, beta, is_white);
    }

    let mut moves = board.get_all_strictly_legal_moves_of_team(is_white);
    moves.sort_by_key(|m| -score_move(*m, board));

    for move_data in moves {
        let mut new_board = board;

        let (origin, _, _, is_promote, _, _) = decode_move_data(move_data);
        let piece = new_board
            .get_piece_on_cell(origin as u16)
            .expect("no piece in origin");

        new_board.handle_move(move_data);
        if new_board.game_flags.is_game_ended {
            continue;
        }

        if is_promote {
            new_board.promote_pawn(if new_board.is_piece_white(piece) {
                Piece::WhiteQueen
            } else {
                Piece::BlackQueen
            });
        }

        let score: f64 = -search(new_board, search_depth - 1, -beta, -alpha, !is_white);

        if score >= beta {
            return beta;
        }

        if score > alpha {
            alpha = score;
        }
    }

    alpha
}
fn quiescence(board: Board, mut alpha: f64, beta: f64, is_white: bool) -> f64 {
    if board.game_flags.is_game_ended {
        return f64::NEG_INFINITY;
    }
    let eval = evaluate_board(board, is_white);

    if eval >= beta {
        return beta;
    }

    if eval > alpha {
        alpha = eval;
    }

    let moves = board.get_all_strictly_legal_moves_of_team(is_white);
    let captures: Vec<u32> = moves.into_iter().filter(|&m| m & 1 == 1).collect();

    for move_data in captures {
        let mut new_board = board;

        let (origin, _, _, is_promote, _, _) = decode_move_data(move_data);
        let piece = new_board
            .get_piece_on_cell(origin as u16)
            .expect("no piece in origin");

        new_board.handle_move(move_data);

        if is_promote {
            new_board.promote_pawn(if new_board.is_piece_white(piece) {
                Piece::WhiteQueen
            } else {
                Piece::BlackQueen
            });
        }

        let score: f64 = -quiescence(new_board, -beta, -alpha, !is_white);

        if score >= beta {
            return beta;
        }

        if score > alpha {
            alpha = score;
        }
    }

    alpha
}

fn evaluate_board(board: Board, is_white: bool) -> f64 {
    let mut score: f64 = 0.0;
    for cell in 0..64 {
        let piece = board.get_piece_on_cell(cell);
        if let Some(val) = piece {
            let value = get_piece_value(board, cell) as f64;
            let is_white = board.is_piece_white(val);

            score += if is_white { value } else { -value };
        }
    }

    score += 20.0;
    score -= get_double_pawn_penalty(board, is_white);
    score += get_double_pawn_penalty(board, !is_white);
    if is_white { score } else { -score }
}
fn score_move(move_data: u32, board: Board) -> i64 {
    let (origin, target, _, _, is_capture, _) = decode_move_data(move_data);
    if !is_capture {
        return 0;
    }

    let victim = get_material_score_of_piece(board, origin as u16);
    let attacker = get_material_score_of_piece(board, target as u16);

    victim * 10 - attacker
}

fn get_piece_value(board: Board, cell: u16) -> i64 {
    get_pst_value_of_piece(board, cell) + get_material_score_of_piece(board, cell)
}
fn get_pst_value_of_piece(board: Board, cell: u16) -> i64 {
    let piece = board
        .get_piece_on_cell(cell)
        .expect("No piece given to piece_value func");

    let is_white = board.is_piece_white(piece);
    let pst_index: usize = if is_white {
        cell as usize
    } else {
        (cell ^ 56) as usize
    };
    let game_phase = get_game_phase(board);

    let (mid, late) = if piece == Piece::WhitePawn || piece == Piece::BlackPawn {
        if !(8..=55).contains(&pst_index) {
            (100, 100)
        } else {
            PST_PAWN[pst_index - 8]
        }
    } else if piece == Piece::WhiteKnight || piece == Piece::BlackKnight {
        PST_KNIGHT[pst_index]
    } else if piece == Piece::WhiteBishop || piece == Piece::BlackBishop {
        PST_BISHOP[pst_index]
    } else if piece == Piece::WhiteRook || piece == Piece::BlackRook {
        PST_ROOK[pst_index]
    } else if piece == Piece::WhiteQueen || piece == Piece::BlackQueen {
        PST_QUEEN[pst_index]
    } else if piece == Piece::WhiteKing || piece == Piece::BlackKing {
        PST_KING[pst_index]
    } else {
        (0, 0)
    };

    let (mid, late): (i64, i64) = (mid as i64, late as i64);
    (mid * (256 - game_phase) / 256) + (late * game_phase / 256)
}
fn get_material_score_of_piece(board: Board, cell: u16) -> i64 {
    let pawn_material_score = 100;
    let rook_material_score = 500;
    let knight_material_score = 320;
    let bishop_material_score = 330;
    let queen_material_score = 900;

    let piece = board
        .get_piece_on_cell(cell)
        .expect("No piece given to material score");

    if piece == Piece::WhitePawn || piece == Piece::BlackPawn {
        pawn_material_score
    } else if piece == Piece::WhiteKnight || piece == Piece::BlackKnight {
        knight_material_score
    } else if piece == Piece::WhiteBishop || piece == Piece::BlackBishop {
        bishop_material_score
    } else if piece == Piece::WhiteRook || piece == Piece::BlackRook {
        rook_material_score
    } else if piece == Piece::WhiteQueen || piece == Piece::BlackQueen {
        queen_material_score
    } else {
        0
    }
}
fn get_double_pawn_penalty(board: Board, is_white: bool) -> f64 {
    let mut penalty: f64 = 0.0;
    let pawns = if is_white { board.wp } else { board.bp };

    for file in 0..8 {
        let count = (pawns & (0x0101010101010101 << file)).count_ones();
        if count > 1 {
            penalty += (count - 1) as f64 * 20.0;
        }
    }

    penalty
}

fn get_game_phase(board: Board) -> i64 {
    let mut pawns = 0;
    let mut rooks = 0;
    let mut knights = 0;
    let mut bishops = 0;
    let mut queens = 0;

    for cell in 0..64 {
        let piece = board.get_piece_on_cell(cell);
        if piece.is_none() {
            continue;
        }

        let piece = piece.unwrap();
        if piece == Piece::WhitePawn || piece == Piece::BlackPawn {
            pawns += 1;
        } else if piece == Piece::WhiteKnight || piece == Piece::BlackKnight {
            knights += 1;
        } else if piece == Piece::WhiteBishop || piece == Piece::BlackBishop {
            bishops += 1;
        } else if piece == Piece::WhiteRook || piece == Piece::BlackRook {
            rooks += 1;
        } else if piece == Piece::WhiteQueen || piece == Piece::BlackQueen {
            queens += 1;
        }
    }

    let mut game_phase = pawns + knights + bishops + rooks * 2 + queens * 4;
    game_phase = 24 - game_phase;
    game_phase = game_phase.clamp(0, 24);

    // Scale from 0-24 range to 0-256 range proportionally
    (game_phase * 256) / 24
}
