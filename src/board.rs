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
pub const CASTLE_BQ: u8 = 0b1000;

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

impl Position {
    pub const STARTPOS: &'static str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    pub fn start_pos() -> Self {
        Self::STARTPOS.parse().expect("startpos is always valid")
    }

    // Find the king's square for the given color
    pub fn king_square(&self, color: Color) -> Option<Square> {
        let king = Piece::new(color, PieceType::King);
        self.squares
            .iter()
            .position(|&s| s == Some(king))
            .map(|i| Square::from(i as u8))
    }

    // Pretty-print the board to stdout (useful for debugging).
    pub fn debug_print(&self) {
        println!("  a b c d e f g h");
        for rank in (0..8u8).rev() {
            print!("{} ", rank + 1);
            for file in 0..8u8 {
                let sq = Square::new(rank, file);
                match self.squares[usize::from(sq)] {
                    Some(p) => print!("{} ", p.to_char()),
                    None => print!(". "),
                }
            }
            println!();
        }
        println!();
        println!("FEN: {}", self); // uses our Display impl
    }
}

impl std::str::FromStr for Position {
    type Err = String;

    fn from_str(fen: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(format!("Invalid FEN. Too Short: '{}'", fen));
        }

        let mut squares = [None; 64];

        // Field 1: piece placement. FEN starts ar rank 8 and descends
        let mut rank: i8 = 7;
        let mut file: i8 = 0;
        for ch in parts[0].chars() {
            match ch {
                '/' => {
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => {
                    file += (ch as i8) - ('0' as i8);
                }
                _ => {
                    let sq = Square::new(rank as u8, file as u8);
                    squares[usize::from(sq)] = Piece::from_char(ch);
                    file += 1;
                }
            }
        }

        // Field 2: side to move
        let side_to_move = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(format!("Invalid side to move: '{}'", parts[1])),
        };

        // FIeld 3: castling rights
        let mut castling_rights = 0u8;
        if parts[2] != "-" {
            for ch in parts[2].chars() {
                castling_rights |= match ch {
                    'K' => CASTLE_WK,
                    'Q' => CASTLE_WQ,
                    'k' => CASTLE_BK,
                    'q' => CASTLE_BQ,
                    _ => 0,
                };
            }
        }
    }
}
