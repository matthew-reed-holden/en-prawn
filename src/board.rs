use std::fmt::format;

use crate::types::*;

/**
* The Mailbox model
* Index layout (square = rank*8 + file):
*
* rank 8 | 56 57 58 59 60 61 62 63
* rank 7 | 48 49 50 51 52 53 54 55
* rank 6 | 40 41 42 43 44 45 46 47
* rank 5 | 32 33 34 35 36 37 38 39
* rank 4 | 24 25 26 27 28 29 30 31
* rank 3 | 16 17 18 19 20 21 22 23
* rank 2 |  8  9 10 11 12 13 14 15
* rank 1 |  0  1  2  3  4  5  6  7
*           a  b  c  d  e  f  g  h
**/

#[derive(Clone)]
pub struct Position {
    // The 64-square board. Index = rank*8 + file;
    pub squares: [Option<Piece>; 64],

    // Which side moves next
    pub side_to_move: Color,

    // Castling rights, stored as 4 bits
    //   bit 0 = White kingside (K)
    //   bit 1 = White queenside (Q)
    //   bit 2 = Black kingside (k)
    //   bit 3 = Black queenside (q)
    pub castling_rights: u8,

    /// If the last move was a double pawn push, this holds the
    /// en passant target square (the square the capturing pawn
    /// moves TO, not the captured pawn's square).
    pub en_passant: Option<Square>,

    // Halfmove clock: plies since last capture or pawn move.
    // Used for the 50-move draw rule
    pub halfmove_clock: u8,

    // Full move counter. Starts at 1, increments after Black moves
    pub fullmove_number: u16,
}

// Castling rights bitmasks
pub const CASTLE_WK: u8 = 0b0001;
pub const CASTLE_WQ: u8 = 0b0010;
pub const CASTLE_BK: u8 = 0b0100;
pub const CATCLE_BQ: u8 = 0b1000;

// FEN Notation
// rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
//
// The 6 space-separated fields are:
// 1. **Piece placement** — ranks 8 to 1, files a to h, `/` separates ranks, digits = empty squares
// 2. **Side to move** — `w` or `b`
// 3. **Castling rights** — `KQkq` or any subset, `-` if none
// 4. **En passant target square** — `-` or a square like `e3`
// 5. **Halfmove clock**
// 6. **Fullmove number

impl std::str::FromStr for Position {
    type Err = String;

    fn from_str(fen: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(format!("Invalid FEN. Too Short: '{}'", fen));
        }

        let mut squares = [None; 64];
    }
}

impl Position {
    pub const STARTPOS: &'static str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    pub fn start_pos() -> Self {
        Position::STARTPOS
            .parse()
            .expect("startpos is always valid")
    }
}
