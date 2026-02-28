# CrabMate: Building a Chess Engine in Rust
### A Perft-Driven, From-Scratch Learning Guide

---

## How to Use This Guide

This guide is **sequential**. Every section builds on the previous one. The golden rule is:

> **Do not move to the next section until your Perft numbers match.**

Perft (performance test) counts the exact number of leaf nodes reachable from a position at a given depth. Published perft values are ground truth. If yours match — your move generator is correct. If they don't — you have a bug, and you need to find it before moving on. This discipline saves enormous debugging pain later.

Each section follows this pattern:
1. **Why** — the concept and why it matters
2. **How** — the Rust implementation
3. **Rust Notes** — Rust-specific things you'll learn
4. **Tests** — what to verify before moving on

---

## Project Structure

Before writing any code, establish your module layout. A clean structure makes the project manageable.

```
src/
├── main.rs          # entry point, UCI loop
├── types.rs         # Color, PieceType, Piece, Square
├── board.rs         # Position struct, FEN parsing
├── movegen.rs       # move generation
├── moves.rs         # Move type and MoveList
├── search.rs        # minimax, alpha-beta
├── eval.rs          # static evaluation
└── perft.rs         # perft testing
```

In `main.rs`, declare these modules:
```rust
mod types;
mod board;
mod moves;
mod movegen;
mod eval;
mod search;
mod perft;
```

**Rust Note:** `mod foo;` tells Rust to look for `src/foo.rs` and compile it as a submodule. Types defined in `types.rs` can be used in `board.rs` with `use crate::types::*;`.

---

## Section 1: Core Types

### Why

Before you can represent a board, you need the vocabulary: colors, piece types, pieces, and squares. Getting these right pays dividends everywhere else. Rust's enums are perfect here — they're not just constants, they carry meaning and the compiler enforces exhaustive handling.

### The Square

A square is a number 0–63. We'll use a simple convention:

```
Square 0  = a1 (bottom-left from White's perspective)
Square 7  = h1
Square 56 = a8 (top-left)
Square 63 = h8

rank = square / 8      (0 = rank 1, 7 = rank 8)
file = square % 8      (0 = file a, 7 = file h)
square = rank * 8 + file
```

```rust
// src/types.rs

/// A square on the board, 0 (a1) to 63 (h8).
/// Newtype over u8 so the compiler rejects a raw u8 where a Square is expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Square(pub u8);

impl Square {
    pub fn new(rank: u8, file: u8) -> Self { Square(rank * 8 + file) }
    pub fn rank(self) -> u8 { self.0 / 8 }
    pub fn file(self) -> u8 { self.0 % 8 }

    /// Parse algebraic notation ("e4") into a Square.
    pub fn parse(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() < 2 { return None; }
        let file = bytes[0].checked_sub(b'a')?;
        let rank = bytes[1].checked_sub(b'1')?;
        if file > 7 || rank > 7 { return None; }
        Some(Square::new(rank, file))
    }
}

impl From<u8> for Square {
    fn from(v: u8) -> Self { Square(v) }
}

/// Enables board array indexing: `squares[usize::from(sq)]`
impl From<Square> for usize {
    fn from(sq: Square) -> Self { sq.0 as usize }
}

/// Display as algebraic notation: `format!("{}", sq)` → "e4"
impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", (b'a' + self.file()) as char, (b'1' + self.rank()) as char)
    }
}

// Castling squares — only the squares we actually refer to by name
pub const A1: Square = Square(0);
pub const E1: Square = Square(4);
pub const H1: Square = Square(7);
pub const A8: Square = Square(56);
pub const E8: Square = Square(60);
pub const H8: Square = Square(63);
// Intermediate castling squares
pub const C1: Square = Square(2);
pub const D1: Square = Square(3);
pub const F1: Square = Square(5);
pub const G1: Square = Square(6);
pub const C8: Square = Square(58);
pub const D8: Square = Square(59);
pub const F8: Square = Square(61);
pub const G8: Square = Square(62);
```

### Color and PieceType

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn flip(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}
```

### Piece

A piece is a color + type pair. We combine them into one enum for ergonomic matching:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceType,
}

impl Piece {
    pub fn new(color: Color, kind: PieceType) -> Self {
        Piece { color, kind }
    }

    /// Parse a FEN character like 'P', 'p', 'N', 'n', etc.
    pub fn from_char(c: char) -> Option<Self> {
        let color = if c.is_uppercase() { Color::White } else { Color::Black };
        let kind = match c.to_ascii_lowercase() {
            'p' => PieceType::Pawn,
            'n' => PieceType::Knight,
            'b' => PieceType::Bishop,
            'r' => PieceType::Rook,
            'q' => PieceType::Queen,
            'k' => PieceType::King,
            _   => return None,
        };
        Some(Piece { color, kind })
    }

    pub fn to_char(self) -> char {
        let c = match self.kind {
            PieceType::Pawn   => 'p',
            PieceType::Knight => 'n',
            PieceType::Bishop => 'b',
            PieceType::Rook   => 'r',
            PieceType::Queen  => 'q',
            PieceType::King   => 'k',
        };
        if self.color == Color::White { c.to_ascii_uppercase() } else { c }
    }
}
```

**Rust Notes:**
- `#[derive(Copy)]` means the type is cheaply duplicated by value (no heap allocation). A `Piece` is just 2 bytes — always copy it, never borrow it.
- `#[derive(PartialEq, Eq)]` lets you use `==` to compare pieces.
- `match` in Rust is exhaustive — the compiler will error if you forget a variant. This is enormously valuable.

### Tests for Section 1

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_arithmetic() {
        assert_eq!(Square::new(0, 0), Square(0));  // a1
        assert_eq!(Square::new(7, 7), Square(63)); // h8
        assert_eq!(Square(63).rank(), 7);
        assert_eq!(Square(63).file(), 7);
    }

    #[test]
    fn test_sq_parse() {
        assert_eq!(Square::parse("a1"), Some(Square(0)));
        assert_eq!(Square::parse("e4"), Some(Square(28)));
        assert_eq!(Square::parse("h8"), Some(Square(63)));
        assert_eq!(Square::parse("z9"), None);
    }

    #[test]
    fn test_sq_roundtrip() {
        for v in 0u8..64 {
            let sq = Square(v);
            assert_eq!(Square::parse(&sq.to_string()), Some(sq));
        }
    }

    #[test]
    fn test_piece_chars() {
        let p = Piece::from_char('K').unwrap();
        assert_eq!(p.color, Color::White);
        assert_eq!(p.kind, PieceType::King);
        assert_eq!(p.to_char(), 'K');

        let p = Piece::from_char('q').unwrap();
        assert_eq!(p.color, Color::Black);
        assert_eq!(p.kind, PieceType::Queen);
        assert_eq!(p.to_char(), 'q');
    }

    #[test]
    fn test_color_flip() {
        assert_eq!(Color::White.flip(), Color::Black);
        assert_eq!(Color::Black.flip(), Color::White);
    }
}
```

Run with: `cargo test`

---

## Section 2: The Board (Mailbox Representation)

### Why

The **mailbox** is the simplest mental model: a 64-element array where each slot holds an `Option<Piece>`. `None` means empty; `Some(piece)` means occupied.

```
Index layout (square = rank*8 + file):

rank 8 | 56 57 58 59 60 61 62 63
rank 7 | 48 49 50 51 52 53 54 55
rank 6 | 40 41 42 43 44 45 46 47
rank 5 | 32 33 34 35 36 37 38 39
rank 4 | 24 25 26 27 28 29 30 31
rank 3 | 16 17 18 19 20 21 22 23
rank 2 |  8  9 10 11 12 13 14 15
rank 1 |  0  1  2  3  4  5  6  7
          a  b  c  d  e  f  g  h
```

### The Position Struct

```rust
// src/board.rs
use crate::types::*;

#[derive(Clone)]
pub struct Position {
    /// The 64-square board. Index = rank*8 + file.
    pub squares: [Option<Piece>; 64],

    /// Which side moves next.
    pub side_to_move: Color,

    /// Castling rights, stored as 4 bits:
    ///   bit 0 = White kingside  (K)
    ///   bit 1 = White queenside (Q)
    ///   bit 2 = Black kingside  (k)
    ///   bit 3 = Black queenside (q)
    pub castling_rights: u8,

    /// If the last move was a double pawn push, this holds the
    /// en passant target square (the square the capturing pawn
    /// moves TO, not the captured pawn's square).
    pub en_passant: Option<Square>,

    /// Halfmove clock: plies since last capture or pawn move.
    /// Used for the 50-move draw rule.
    pub halfmove_clock: u8,

    /// Full move counter. Starts at 1, increments after Black moves.
    pub fullmove_number: u16,
}

// Castling rights bitmasks
pub const CASTLE_WK: u8 = 0b0001;
pub const CASTLE_WQ: u8 = 0b0010;
pub const CASTLE_BK: u8 = 0b0100;
pub const CASTLE_BQ: u8 = 0b1000;
```

### FEN Parsing and Generation

FEN (Forsyth-Edwards Notation) is the standard way to represent any chess position as a string. The starting position is:

```
rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
```

The 6 space-separated fields are:
1. **Piece placement** — ranks 8 to 1, files a to h, `/` separates ranks, digits = empty squares
2. **Side to move** — `w` or `b`
3. **Castling rights** — `KQkq` or any subset, `-` if none
4. **En passant target square** — `-` or a square like `e3`
5. **Halfmove clock**
6. **Fullmove number**

Rather than a custom `from_fen` method, we implement the standard Rust traits:
- `FromStr` — enables `"fen string".parse::<Position>()?`
- `Display` — enables `format!("{}", pos)` to produce a FEN string

This is the idiomatic Rust approach for any type that has a canonical string representation: `FromStr` and `Display` are inverses of each other.

```rust
impl Position {
    pub const STARTPOS: &'static str =
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    pub fn startpos() -> Self {
        // .parse() calls our FromStr impl below.
        // expect() is safe here because STARTPOS is a compile-time constant
        // we control — if it ever fails, that's a programming error not a
        // runtime one.
        Self::STARTPOS.parse().expect("STARTPOS is always valid")
    }

    /// Find the king's square for the given color.
    pub fn king_square(&self, color: Color) -> Option<Square> {
        let king = Piece::new(color, PieceType::King);
        self.squares
            .iter()
            .position(|&s| s == Some(king))
            .map(|i| Square::from(i as u8))
    }

    /// Pretty-print the board to stdout (useful for debugging).
    pub fn debug_print(&self) {
        println!("  a b c d e f g h");
        for rank in (0..8u8).rev() {
            print!("{} ", rank + 1);
            for file in 0..8u8 {
                let sq = Square::new(rank, file);
                match self.squares[usize::from(sq)] {
                    Some(p) => print!("{} ", p.to_char()),
                    None    => print!(". "),
                }
            }
            println!();
        }
        println!();
        println!("FEN: {}", self); // uses our Display impl
    }
}
```

#### `FromStr` — parsing FEN into a Position

`FromStr` is the standard trait for parsing a type from a string. Implementing it means `str.parse::<Position>()` works automatically, and the `?` operator propagates parse errors up the call stack.

```rust
use std::str::FromStr;

impl FromStr for Position {
    type Err = String;

    fn from_str(fen: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(format!("FEN too short: '{}'", fen));
        }

        let mut squares = [None; 64];

        // Field 1: piece placement. FEN starts at rank 8 and descends.
        let mut rank: i8 = 7;
        let mut file: i8 = 0;
        for ch in parts[0].chars() {
            match ch {
                '/' => { rank -= 1; file = 0; }
                '1'..='8' => { file += (ch as i8) - ('0' as i8); }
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
            _   => return Err(format!("Invalid side to move: '{}'", parts[1])),
        };

        // Field 3: castling rights
        let mut castling_rights = 0u8;
        if parts[2] != "-" {
            for ch in parts[2].chars() {
                castling_rights |= match ch {
                    'K' => CASTLE_WK,
                    'Q' => CASTLE_WQ,
                    'k' => CASTLE_BK,
                    'q' => CASTLE_BQ,
                    _   => 0,
                };
            }
        }

        // Field 4: en passant target square
        let en_passant = if parts[3] == "-" {
            None
        } else {
            Square::parse(parts[3])
        };

        // Fields 5 & 6: clocks (optional — some FEN strings omit them)
        let halfmove_clock = parts.get(4)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let fullmove_number = parts.get(5)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        Ok(Position {
            squares,
            side_to_move,
            castling_rights,
            en_passant,
            halfmove_clock,
            fullmove_number,
        })
    }
}
```

#### `Display` — generating FEN from a Position

`Display` is the inverse: it converts a `Position` back to its FEN string. Implementing `Display` automatically gives you `.to_string()` for free via the blanket `impl ToString for T where T: Display`.

```rust
impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Field 1: piece placement
        for rank in (0..8u8).rev() {
            let mut empty = 0u8;
            for file in 0..8u8 {
                let sq = Square::new(rank, file);
                match self.squares[usize::from(sq)] {
                    None => empty += 1,
                    Some(piece) => {
                        if empty > 0 {
                            write!(f, "{}", empty)?;
                            empty = 0;
                        }
                        write!(f, "{}", piece.to_char())?;
                    }
                }
            }
            if empty > 0 { write!(f, "{}", empty)?; }
            if rank > 0  { write!(f, "/")?; }
        }

        // Field 2: side to move
        let stm = match self.side_to_move {
            Color::White => 'w',
            Color::Black => 'b',
        };
        write!(f, " {}", stm)?;

        // Field 3: castling rights
        if self.castling_rights == 0 {
            write!(f, " -")?;
        } else {
            write!(f, " ")?;
            if self.castling_rights & CASTLE_WK != 0 { write!(f, "K")?; }
            if self.castling_rights & CASTLE_WQ != 0 { write!(f, "Q")?; }
            if self.castling_rights & CASTLE_BK != 0 { write!(f, "k")?; }
            if self.castling_rights & CASTLE_BQ != 0 { write!(f, "q")?; }
        }

        // Field 4: en passant
        match self.en_passant {
            None     => write!(f, " -")?,
            Some(sq) => write!(f, " {}", sq)?, // Square implements Display
        }

        // Fields 5 & 6: clocks
        write!(f, " {} {}", self.halfmove_clock, self.fullmove_number)
    }
}
```

**Rust Notes:**
- `FromStr` is in `std::str::FromStr` — bring it into scope with `use std::str::FromStr;` in `board.rs`.
- `impl Display` automatically provides `.to_string()` for free via a blanket impl in std.
- `write!(f, ...)?` — the `?` operator works inside `fmt` methods because `fmt` returns `std::fmt::Result`.
- `parts.get(4).and_then(|s| s.parse().ok())` — chains two `Option` operations: safe indexing then fallible parse, returning `None` if either fails.
- The `FromStr`/`Display` pair is the standard Rust pattern for any type with a canonical string form. You'll see it on `IpAddr`, `SocketAddr`, `PathBuf`, and many more in std.

### Tests for Section 2

The tests now use `.parse()` everywhere instead of a custom method, and verify the `Display` → `FromStr` roundtrip.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_startpos_pieces() {
        let pos = Position::startpos();
        assert_eq!(pos.squares[usize::from(A1)], Some(Piece::new(Color::White, PieceType::Rook)));
        assert_eq!(pos.squares[usize::from(E8)], Some(Piece::new(Color::Black, PieceType::King)));
        assert_eq!(pos.squares[usize::from(Square::new(3, 4))], None); // e4 is empty
    }

    #[test]
    fn test_startpos_state() {
        let pos = Position::startpos();
        assert_eq!(pos.side_to_move, Color::White);
        assert_eq!(pos.castling_rights, CASTLE_WK | CASTLE_WQ | CASTLE_BK | CASTLE_BQ);
        assert_eq!(pos.en_passant, None);
        assert_eq!(pos.halfmove_clock, 0);
        assert_eq!(pos.fullmove_number, 1);
    }

    #[test]
    fn test_parse_position_after_e4() {
        let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        let pos: Position = fen.parse().unwrap();
        // e4 pawn is on the board
        assert_eq!(
            pos.squares[usize::from(Square::new(3, 4))],
            Some(Piece::new(Color::White, PieceType::Pawn))
        );
        // e2 is now empty
        assert_eq!(pos.squares[usize::from(Square::new(1, 4))], None);
        assert_eq!(pos.side_to_move, Color::Black);
        assert_eq!(pos.en_passant, Square::parse("e3"));
    }

    #[test]
    fn test_king_square() {
        let pos = Position::startpos();
        assert_eq!(pos.king_square(Color::White), Some(E1));
        assert_eq!(pos.king_square(Color::Black), Some(E8));
    }

    #[test]
    fn test_parse_error() {
        assert!("not a fen".parse::<Position>().is_err());
        assert!("rnbq/pppp".parse::<Position>().is_err()); // too few fields
    }

    /// Display and FromStr must be inverses: parsing a FEN and re-serialising
    /// must reproduce the original string exactly.
    #[test]
    fn test_fen_display_roundtrip() {
        let fens = [
            Position::STARTPOS,
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        ];
        for fen in fens {
            let pos: Position = fen.parse().expect(fen);
            assert_eq!(pos.to_string(), fen, "roundtrip failed for: {}", fen);
        }
    }
}
```

---

## Section 3: Moves

### Why

Before generating moves, you need a type to represent them. A move needs to encode:
- Where the piece is coming from
- Where it's going
- Any special context: castling, en passant, promotion

We also need a `MoveList` — a simple fixed-capacity list to hold generated moves without heap allocation during search (performance matters later).

### The Move Type

```rust
// src/moves.rs
use crate::types::*;

/// Flags for special move types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveFlag {
    Normal,
    DoublePush,          // pawn advances two squares
    CastleKingside,
    CastleQueenside,
    EnPassant,
    Promotion(PieceType), // the piece type being promoted to
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub flag: MoveFlag,
}

impl Move {
    pub fn new(from: Square, to: Square) -> Self {
        Move { from, to, flag: MoveFlag::Normal }
    }

    pub fn with_flag(from: Square, to: Square, flag: MoveFlag) -> Self {
        Move { from, to, flag }
    }

    pub fn is_promotion(&self) -> bool {
        matches!(self.flag, MoveFlag::Promotion(_))
    }

    /// Format in UCI notation: "e2e4", "e7e8q" for promotion.
    pub fn to_uci(&self) -> String {
        let base = format!("{}{}", self.from, self.to); // Square implements Display
        match self.flag {
            MoveFlag::Promotion(pt) => {
                let c = match pt {
                    PieceType::Queen  => 'q',
                    PieceType::Rook   => 'r',
                    PieceType::Bishop => 'b',
                    PieceType::Knight => 'n',
                    _ => '?',
                };
                format!("{}{}", base, c)
            }
            _ => base,
        }
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_uci())
    }
}
```

### MoveList

During move generation you'll be adding moves to a list. Using a fixed-size array avoids heap allocation in the hot path. 256 is more than enough for any legal chess position (theoretical max is ~218).

```rust
pub const MAX_MOVES: usize = 256;

pub struct MoveList {
    moves: [Move; MAX_MOVES],
    count: usize,
}

impl MoveList {
    pub fn new() -> Self {
        MoveList {
            // Safety: Move is Copy, but we need to initialize the array.
            // We use a dummy move since we'll only ever read up to `count`.
            moves: [Move::new(A1, A1); MAX_MOVES],
            count: 0,
        }
    }

    pub fn push(&mut self, m: Move) {
        debug_assert!(self.count < MAX_MOVES, "MoveList overflow");
        self.moves[self.count] = m;
        self.count += 1;
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn as_slice(&self) -> &[Move] {
        &self.moves[..self.count]
    }

    pub fn iter(&self) -> impl Iterator<Item = &Move> {
        self.moves[..self.count].iter()
    }
}
```

**Rust Notes:**
- `[Move::new(0,0); MAX_MOVES]` — array initialization requires the element type to be `Copy`.
- `debug_assert!` only runs in debug builds (`cargo test`, `cargo run`). In release builds (`cargo build --release`) it's compiled away — a free safety check during development.
- `impl Iterator<Item = &Move>` — returning an iterator by `impl Trait` without naming the concrete type.

---

## Section 4: Move Generation

### Why

Move generation is the heart of a chess engine. The approach:
1. Generate **pseudo-legal moves** — moves that follow piece movement rules but may leave your king in check.
2. Filter down to **legal moves** by actually making each move and checking if your king is attacked.

This two-step approach is simpler to implement correctly than trying to generate only legal moves directly.

### Structure

```rust
// src/movegen.rs
use crate::types::*;
use crate::board::*;
use crate::moves::*;

pub fn generate_moves(pos: &Position) -> MoveList {
    let mut list = MoveList::new();
    let us = pos.side_to_move;

    for v in 0u8..64 {
        let sq = Square(v);
        if let Some(piece) = pos.squares[usize::from(sq)] {
            if piece.color == us {
                match piece.kind {
                    PieceType::Pawn   => gen_pawn_moves(pos, sq, &mut list),
                    PieceType::Knight => gen_knight_moves(pos, sq, &mut list),
                    PieceType::Bishop => gen_sliding_moves(pos, sq, &BISHOP_DIRS, &mut list),
                    PieceType::Rook   => gen_sliding_moves(pos, sq, &ROOK_DIRS, &mut list),
                    PieceType::Queen  => {
                        gen_sliding_moves(pos, sq, &BISHOP_DIRS, &mut list);
                        gen_sliding_moves(pos, sq, &ROOK_DIRS, &mut list);
                    }
                    PieceType::King   => gen_king_moves(pos, sq, &mut list),
                }
            }
        }
    }

    list
}
```

### Directions

Sliding piece movement is defined by direction vectors on the board. A direction is a signed offset added to a square index. The tricky part: you must not wrap around the board edges.

```rust
// Direction offsets: (rank_delta, file_delta) → index delta
// rank +1 = +8, file +1 = +1

pub const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
pub const ROOK_DIRS:   [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
pub const KING_DIRS:   [(i8, i8); 8] = [
    (1, 0), (-1, 0), (0, 1), (0, -1),
    (1, 1), (1, -1), (-1, 1), (-1, -1),
];
pub const KNIGHT_DELTAS: [(i8, i8); 8] = [
    (2, 1), (2, -1), (-2, 1), (-2, -1),
    (1, 2), (1, -2), (-1, 2), (-1, -2),
];

/// Safely move from a square in a direction, returning None if we'd fall off the board.
/// The key invariant: if the file changes by more than 1, we've wrapped.
pub fn step(sq: Square, dr: i8, df: i8) -> Option<Square> {
    let r = sq.rank() as i8 + dr;
    let f = sq.file() as i8 + df;
    if r < 0 || r > 7 || f < 0 || f > 7 {
        None
    } else {
        Some(Square::new(r as u8, f as u8))
    }
}
```

### Sliding Pieces (Rook, Bishop, Queen)

Sliding pieces move along rays until they hit another piece or the edge of the board. If they hit a friendly piece, stop. If an enemy piece, include that square (capture) then stop.

```rust
fn gen_sliding_moves(
    pos: &Position,
    from: Square,
    dirs: &[(i8, i8)],
    list: &mut MoveList,
) {
    let us = pos.side_to_move;

    for &(dr, df) in dirs {
        let mut sq = from;
        loop {
            match step(sq, dr, df) {
                None => break, // hit the edge
                Some(next) => {
                    sq = next;
                    match pos.squares[usize::from(sq)] {
                        None => {
                            // Empty square — add the move and keep going
                            list.push(Move::new(from, sq));
                        }
                        Some(piece) => {
                            if piece.color != us {
                                // Enemy piece — capture and stop
                                list.push(Move::new(from, sq));
                            }
                            // Friendly or enemy: stop the ray either way
                            break;
                        }
                    }
                }
            }
        }
    }
}
```

### Knight Moves

Knights jump — they don't slide. No ray casting needed.

```rust
fn gen_knight_moves(pos: &Position, from: Square, list: &mut MoveList) {
    let us = pos.side_to_move;
    for &(dr, df) in &KNIGHT_DELTAS {
        if let Some(to) = step(from, dr, df) {
            match pos.squares[usize::from(to)] {
                None => list.push(Move::new(from, to)),
                Some(p) if p.color != us => list.push(Move::new(from, to)),
                _ => {} // friendly piece, skip
            }
        }
    }
}
```

### King Moves

King moves are like knight moves (single steps), plus castling which we handle separately.

```rust
fn gen_king_moves(pos: &Position, from: Square, list: &mut MoveList) {
    let us = pos.side_to_move;

    // Normal king moves
    for &(dr, df) in &KING_DIRS {
        if let Some(to) = step(from, dr, df) {
            match pos.squares[usize::from(to)] {
                None => list.push(Move::new(from, to)),
                Some(p) if p.color != us => list.push(Move::new(from, to)),
                _ => {}
            }
        }
    }

    // Castling
    gen_castling_moves(pos, from, list);
}

fn gen_castling_moves(pos: &Position, king_sq: Square, list: &mut MoveList) {
    let us = pos.side_to_move;
    let (rank, wk, wq, bk, bq) = (
        if us == Color::White { 0 } else { 7 },
        CASTLE_WK, CASTLE_WQ, CASTLE_BK, CASTLE_BQ,
    );

    let (ks_right, qs_right) = if us == Color::White {
        (wk, wq)
    } else {
        (bk, bq)
    };

    // Expected king square for this color
    let expected_king = Square::new(rank, 4); // e1 or e8
    if king_sq != expected_king { return; }

    // Kingside: king travels e→g, rook f→h must be empty
    if pos.castling_rights & ks_right != 0 {
        let f_sq = Square::new(rank, 5);
        let g_sq = Square::new(rank, 6);
        if pos.squares[usize::from(f_sq)].is_none() && pos.squares[usize::from(g_sq)].is_none() {
            list.push(Move::with_flag(king_sq, g_sq, MoveFlag::CastleKingside));
        }
    }

    // Queenside: king travels e→c, squares b/c/d must be empty
    if pos.castling_rights & qs_right != 0 {
        let b_sq = Square::new(rank, 1);
        let c_sq = Square::new(rank, 2);
        let d_sq = Square::new(rank, 3);
        if pos.squares[usize::from(b_sq)].is_none()
            && pos.squares[usize::from(c_sq)].is_none()
            && pos.squares[usize::from(d_sq)].is_none()
        {
            list.push(Move::with_flag(king_sq, c_sq, MoveFlag::CastleQueenside));
        }
    }
}
```

**Important:** At this stage, castling doesn't check if the king passes through check. That's handled in the legality filter in Section 5.

### Pawn Moves

Pawns are the most complex piece because they:
- Move forward (direction depends on color)
- Capture diagonally
- Can double-push from the starting rank
- Can capture en passant
- Promote on the back rank

```rust
fn gen_pawn_moves(pos: &Position, from: Square, list: &mut MoveList) {
    let us = pos.side_to_move;
    let (forward, start_rank, promo_rank) = match us {
        Color::White => (1i8,  1u8, 6u8), // white moves +rank, starts rank 1, promotes from rank 6→7
        Color::Black => (-1i8, 6u8, 1u8), // black moves -rank, starts rank 6, promotes from rank 1→0
    };

    // Single push
    if let Some(to) = step(from, forward, 0) {
        if pos.squares[usize::from(to)].is_none() {
            if from.rank() == promo_rank {
                // Promotion: generate all 4 options
                for pt in [PieceType::Queen, PieceType::Rook, PieceType::Bishop, PieceType::Knight] {
                    list.push(Move::with_flag(from, to, MoveFlag::Promotion(pt)));
                }
            } else {
                list.push(Move::new(from, to));

                // Double push (only possible if single push is clear)
                if from.rank() == start_rank {
                    if let Some(to2) = step(to, forward, 0) {
                        if pos.squares[usize::from(to2)].is_none() {
                            list.push(Move::with_flag(from, to2, MoveFlag::DoublePush));
                        }
                    }
                }
            }
        }
    }

    // Captures (diagonal)
    for df in [-1i8, 1i8] {
        if let Some(to) = step(from, forward, df) {
            // Normal capture
            if let Some(target) = pos.squares[usize::from(to)] {
                if target.color != us {
                    if from.rank() == promo_rank {
                        for pt in [PieceType::Queen, PieceType::Rook, PieceType::Bishop, PieceType::Knight] {
                            list.push(Move::with_flag(from, to, MoveFlag::Promotion(pt)));
                        }
                    } else {
                        list.push(Move::new(from, to));
                    }
                }
            }
            // En passant capture
            if pos.en_passant == Some(to) {
                list.push(Move::with_flag(from, to, MoveFlag::EnPassant));
            }
        }
    }
}
```

---

## Section 5: Make and Unmake Move

### Why

To check if a move is legal (doesn't leave the king in check), you need to:
1. Apply the move to the board (`make_move`)
2. Check if your king is now under attack
3. Undo the move (`unmake_move`)

The unmake step must perfectly restore the position. This is harder than it sounds — en passant target, castling rights, halfmove clock, and captured pieces all need to be restored.

### The Unmake Record

Every piece of state that changes on a move needs to be saved before the move and restored after:

```rust
// src/board.rs (add to existing file)

/// Saved state needed to undo a move.
#[derive(Clone, Copy)]
pub struct UndoInfo {
    pub captured: Option<Piece>,
    pub castling_rights: u8,
    pub en_passant: Option<Square>,
    pub halfmove_clock: u8,
}
```

### make_move

```rust
impl Position {
    pub fn make_move(&mut self, m: Move) -> UndoInfo {
        use crate::moves::MoveFlag::*;

        let undo = UndoInfo {
            captured: self.squares[usize::from(m.to)],
            castling_rights: self.castling_rights,
            en_passant: self.en_passant,
            halfmove_clock: self.halfmove_clock,
        };

        let moving_piece = self.squares[usize::from(m.from)]
            .expect("make_move: no piece on from square");

        // Clear en passant (set fresh below if needed)
        self.en_passant = None;

        // Update halfmove clock
        self.halfmove_clock += 1;
        if undo.captured.is_some() || moving_piece.kind == PieceType::Pawn {
            self.halfmove_clock = 0;
        }

        match m.flag {
            Normal | DoublePush => {
                self.squares[usize::from(m.to)] = self.squares[usize::from(m.from)];
                self.squares[usize::from(m.from)] = None;
                if m.flag == DoublePush {
                    // Set en passant target: square behind the pawn
                    let ep_rank = if self.side_to_move == Color::White {
                        m.from.rank() + 1
                    } else {
                        m.from.rank() - 1
                    };
                    self.en_passant = Some(Square::new(ep_rank, m.to.file()));
                }
            }

            EnPassant => {
                // Move the pawn
                self.squares[usize::from(m.to)] = self.squares[usize::from(m.from)];
                self.squares[usize::from(m.from)] = None;
                // Remove the captured pawn (it's on the same file as `to`, same rank as `from`)
                let captured_pawn_sq = Square::new(m.from.rank(), m.to.file());
                self.squares[usize::from(captured_pawn_sq)] = None;
            }

            CastleKingside => {
                let rank = m.from.rank();
                // Move king
                self.squares[usize::from(Square::new(rank, 6))] = self.squares[usize::from(m.from)];
                self.squares[usize::from(m.from)] = None;
                // Move rook from h-file to f-file
                self.squares[usize::from(Square::new(rank, 5))] = self.squares[usize::from(Square::new(rank, 7))];
                self.squares[usize::from(Square::new(rank, 7))] = None;
            }

            CastleQueenside => {
                let rank = m.from.rank();
                // Move king
                self.squares[usize::from(Square::new(rank, 2))] = self.squares[usize::from(m.from)];
                self.squares[usize::from(m.from)] = None;
                // Move rook from a-file to d-file
                self.squares[usize::from(Square::new(rank, 3))] = self.squares[usize::from(Square::new(rank, 0))];
                self.squares[usize::from(Square::new(rank, 0))] = None;
            }

            Promotion(pt) => {
                // Place the promoted piece on `to`, remove pawn from `from`
                self.squares[usize::from(m.to)] = Some(Piece::new(moving_piece.color, pt));
                self.squares[usize::from(m.from)] = None;
            }
        }

        // Update castling rights: if a rook or king moves, lose the relevant rights
        self.update_castling_rights(m.from, m.to);

        // Switch side to move
        if self.side_to_move == Color::Black {
            self.fullmove_number += 1;
        }
        self.side_to_move = self.side_to_move.flip();

        undo
    }

    pub fn unmake_move(&mut self, m: Move, undo: UndoInfo) {
        use crate::moves::MoveFlag::*;

        // Restore side to move FIRST (so we know which color is moving back)
        self.side_to_move = self.side_to_move.flip();
        if self.side_to_move == Color::Black {
            self.fullmove_number -= 1;
        }

        // Restore saved state
        self.castling_rights = undo.castling_rights;
        self.en_passant = undo.en_passant;
        self.halfmove_clock = undo.halfmove_clock;

        let color = self.side_to_move;

        match m.flag {
            Normal | DoublePush => {
                self.squares[usize::from(m.from)] = self.squares[usize::from(m.to)];
                self.squares[usize::from(m.to)] = undo.captured;
            }

            EnPassant => {
                // Restore the pawn
                self.squares[usize::from(m.from)] = self.squares[usize::from(m.to)];
                self.squares[usize::from(m.to)] = None;
                // Restore the captured pawn
                let captured_sq = Square::new(m.from.rank(), m.to.file());
                self.squares[usize::from(captured_sq)] = Some(Piece::new(color.flip(), PieceType::Pawn));
            }

            CastleKingside => {
                let rank = m.from.rank();
                // Restore king
                self.squares[usize::from(m.from)] = self.squares[usize::from(Square::new(rank, 6))];
                self.squares[usize::from(Square::new(rank, 6))] = None;
                // Restore rook
                self.squares[usize::from(Square::new(rank, 7))] = self.squares[usize::from(Square::new(rank, 5))];
                self.squares[usize::from(Square::new(rank, 5))] = None;
            }

            CastleQueenside => {
                let rank = m.from.rank();
                // Restore king
                self.squares[usize::from(m.from)] = self.squares[usize::from(Square::new(rank, 2))];
                self.squares[usize::from(Square::new(rank, 2))] = None;
                // Restore rook
                self.squares[usize::from(Square::new(rank, 0))] = self.squares[usize::from(Square::new(rank, 3))];
                self.squares[usize::from(Square::new(rank, 3))] = None;
            }

            Promotion(_) => {
                // Restore the pawn to `from`, restore captured piece to `to`
                self.squares[usize::from(m.from)] = Some(Piece::new(color, PieceType::Pawn));
                self.squares[usize::from(m.to)] = undo.captured;
            }
        }
    }

    /// Revoke castling rights when rooks or kings move or are captured.
    fn update_castling_rights(&mut self, from: Square, to: Square) {
        // These are the squares that affect castling rights
        const ROOK_SQUARES: [(Square, u8); 4] = [
            (A1, CASTLE_WQ),
            (H1, CASTLE_WK),
            (A8, CASTLE_BQ),
            (H8, CASTLE_BK),
        ];
        for &(sq, mask) in &ROOK_SQUARES {
            if from == sq || to == sq {
                self.castling_rights &= !mask;
            }
        }
        // King moves revoke both rights for that color
        if from == E1 { self.castling_rights &= !(CASTLE_WK | CASTLE_WQ); }
        if from == E8 { self.castling_rights &= !(CASTLE_BK | CASTLE_BQ); }
    }
}
```

---

## Section 6: Attack Detection & Legal Move Filtering

### Why

A move is illegal if it leaves your own king in check. To detect this, you need to know if a given square is attacked by a given color. You also need this to:
- Validate that castling doesn't pass through check
- Eventually detect checkmate and stalemate

### is_square_attacked

This function answers: "Is `square` attacked by `attacker` color in position `pos`?"

The key insight: **attack relationships are symmetric**. A queen on d4 attacks h8 if and only if a queen on h8 would attack d4. So you can check if a square is attacked by pretending you're a piece of each type sitting on that square, and seeing if you'd hit an enemy piece of that type.

```rust
// src/movegen.rs (add to existing file)

/// Returns true if `sq` is attacked by any piece of `attacker` color.
pub fn is_square_attacked(pos: &Position, sq: Square, attacker: Color) -> bool {
    // Check for attacking pawns
    let pawn_attack_rank_delta: i8 = if attacker == Color::White { -1 } else { 1 };
    for df in [-1i8, 1i8] {
        if let Some(s) = step(sq, pawn_attack_rank_delta, df) {
            if pos.squares[usize::from(s)] == Some(Piece::new(attacker, PieceType::Pawn)) {
                return true;
            }
        }
    }

    // Check for attacking knights
    for &(dr, df) in &KNIGHT_DELTAS {
        if let Some(s) = step(sq, dr, df) {
            if pos.squares[usize::from(s)] == Some(Piece::new(attacker, PieceType::Knight)) {
                return true;
            }
        }
    }

    // Check for attacking king
    for &(dr, df) in &KING_DIRS {
        if let Some(s) = step(sq, dr, df) {
            if pos.squares[usize::from(s)] == Some(Piece::new(attacker, PieceType::King)) {
                return true;
            }
        }
    }

    // Check for attacking bishops or queens (diagonal rays)
    for &(dr, df) in &BISHOP_DIRS {
        let mut s = sq;
        loop {
            match step(s, dr, df) {
                None => break,
                Some(next) => {
                    s = next;
                    match pos.squares[usize::from(s)] {
                        Some(p) if p.color == attacker
                            && (p.kind == PieceType::Bishop || p.kind == PieceType::Queen) =>
                        {
                            return true;
                        }
                        Some(_) => break, // blocked by any piece
                        None => {}        // keep going
                    }
                }
            }
        }
    }

    // Check for attacking rooks or queens (orthogonal rays)
    for &(dr, df) in &ROOK_DIRS {
        let mut s = sq;
        loop {
            match step(s, dr, df) {
                None => break,
                Some(next) => {
                    s = next;
                    match pos.squares[usize::from(s)] {
                        Some(p) if p.color == attacker
                            && (p.kind == PieceType::Rook || p.kind == PieceType::Queen) =>
                        {
                            return true;
                        }
                        Some(_) => break,
                        None => {}
                    }
                }
            }
        }
    }

    false
}

pub fn is_in_check(pos: &Position, color: Color) -> bool {
    match pos.king_square(color) {
        Some(king_sq) => is_square_attacked(pos, king_sq, color.flip()),
        None => false, // shouldn't happen in a valid position
    }
}
```

### Legal Move Generation

Wrap pseudo-legal generation with a legality filter:

```rust
pub fn generate_legal_moves(pos: &mut Position) -> MoveList {
    let pseudo = generate_moves(pos);
    let mut legal = MoveList::new();
    let us = pos.side_to_move;

    for &m in pseudo.iter() {
        let undo = pos.make_move(m);

        // After making the move, check if OUR king is in check
        if !is_in_check(pos, us) {
            // Also: castling is illegal if the king passes through check
            let castling_legal = match m.flag {
                MoveFlag::CastleKingside => {
                    let rank = if us == Color::White { 0 } else { 7 };
                    // King must not be in check on e, f, or g
                    !is_square_attacked(pos, Square::new(rank, 4), us.flip())
                    && !is_square_attacked(pos, Square::new(rank, 5), us.flip())
                }
                MoveFlag::CastleQueenside => {
                    let rank = if us == Color::White { 0 } else { 7 };
                    // King must not be in check on e, d, or c
                    !is_square_attacked(pos, Square::new(rank, 4), us.flip())
                    && !is_square_attacked(pos, Square::new(rank, 3), us.flip())
                }
                _ => true,
            };

            if castling_legal {
                legal.push(m);
            }
        }

        pos.unmake_move(m, undo);
    }

    legal
}
```

**Note:** The castling check also verifies the king's starting square isn't in check (can't castle out of check). The square *after* making the move is already validated by `is_in_check`. You only need to check the intermediate squares `f1`/`d1` (or `f8`/`d8`).

### Tests for Sections 4-6

These tests are crucial. Write them carefully.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Position;

    #[test]
    fn test_startpos_move_count() {
        let mut pos = Position::startpos();
        let moves = generate_legal_moves(&mut pos);
        // White has exactly 20 legal moves from the starting position
        assert_eq!(moves.len(), 20);
    }

    #[test]
    fn test_en_passant_generation() {
        // After 1.e4 e5 2.e5 d5 — white can capture en passant
        let fen = "rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3";
        let mut pos = fen.parse::<Position>().unwrap();
        let moves = generate_legal_moves(&mut pos);
        let ep_move = moves.iter().find(|m| m.flag == MoveFlag::EnPassant);
        assert!(ep_move.is_some(), "En passant capture should be generated");
    }

    #[test]
    fn test_promotion_count() {
        // Pawn on 7th rank about to promote
        let fen = "8/P7/8/8/8/8/8/K6k w - - 0 1";
        let mut pos = fen.parse::<Position>().unwrap();
        let moves = generate_legal_moves(&mut pos);
        // 4 promotions + king moves
        let promos: Vec<_> = moves.iter().filter(|m| m.is_promotion()).collect();
        assert_eq!(promos.len(), 4);
    }

    #[test]
    fn test_check_evasion() {
        // King in check — must have evasion moves only
        let fen = "8/8/8/8/8/8/6q1/K6k b - - 0 1";
        // White king is in check — let's flip to test white must evade
        let fen = "8/8/8/8/8/1q6/8/K6k w - - 0 1";
        let mut pos = fen.parse::<Position>().unwrap();
        let moves = generate_legal_moves(&mut pos);
        // King must move out of check
        for m in moves.iter() {
            let undo = pos.make_move(*m);
            assert!(!is_in_check(&pos, Color::White));
            pos.unmake_move(*m, undo);
        }
    }

    #[test]
    fn test_castling_not_through_check() {
        // King cannot castle kingside because f1 is attacked
        let fen = "rnbqk2r/pppppppp/8/8/8/8/PPPPPPPP/RNBQK2R w KQkq - 0 1";
        // This is just a placeholder — design your own FEN where f1 is attacked
        // and verify kingside castling is not in the legal move list
    }

    #[test]
    fn test_attack_detection() {
        let pos = Position::startpos();
        // From starting position, white attacks e3 with a pawn (e2 pawn)
        assert!(is_square_attacked(&pos, Square::parse("e3").unwrap(), Color::White));
        // White does not attack e4 yet
        assert!(!is_square_attacked(&pos, Square::parse("e4").unwrap(), Color::White));
    }
}
```

---

## Section 7: Perft — Your Most Valuable Tool

### What is Perft?

Perft (short for **perf**ormance **t**est) counts the number of leaf nodes at a given depth from a position, using only legal moves. It has no heuristics or evaluation — it's a pure, exhaustive enumeration of the game tree.

Because the expected values are mathematically derived from the rules of chess, perft is an **oracle**: if your numbers match, your move generator is correct.

### The Perft Function

```rust
// src/perft.rs
use crate::board::Position;
use crate::movegen::generate_legal_moves;

/// Count leaf nodes at `depth` from `pos`.
pub fn perft(pos: &mut Position, depth: u32) -> u64 {
    if depth == 0 { return 1; }

    let moves = generate_legal_moves(pos);
    let mut count = 0u64;

    for &m in moves.iter() {
        let undo = pos.make_move(m);
        count += perft(pos, depth - 1);
        pos.unmake_move(m, undo);
    }

    count
}

/// Perft with a breakdown per move at the root (called "divide").
/// Extremely useful for debugging — compare per-move counts against a reference engine.
pub fn perft_divide(pos: &mut Position, depth: u32) {
    let moves = generate_legal_moves(pos);
    let mut total = 0u64;

    let mut move_counts: Vec<(String, u64)> = Vec::new();

    for &m in moves.iter() {
        let undo = pos.make_move(m);
        let count = perft(pos, depth - 1);
        pos.unmake_move(m, undo);
        move_counts.push((m.to_uci(), count));
        total += count;
    }

    // Sort alphabetically for easier comparison with reference engines
    move_counts.sort_by_key(|(mv, _)| mv.clone());
    for (mv, count) in &move_counts {
        println!("{}: {}", mv, count);
    }
    println!("\nTotal: {}", total);
}
```

### Standard Perft Test Positions

These are the ground truth. All values are verified against Stockfish and multiple independent implementations.

#### Position 1: Starting Position
```
rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
```

| Depth | Nodes       |
|-------|-------------|
| 1     | 20          |
| 2     | 400         |
| 3     | 8,902       |
| 4     | 197,281     |
| 5     | 4,865,609   |
| 6     | 119,060,324 |

#### Position 2: Kiwipete (stress-tests castling and en passant)
```
r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1
```

| Depth | Nodes       |
|-------|-------------|
| 1     | 48          |
| 2     | 2,039       |
| 3     | 97,862      |
| 4     | 4,085,603   |
| 5     | 193,690,690 |

#### Position 3: Rook endgame (tests promotions and en passant edge cases)
```
8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -
```

| Depth | Nodes      |
|-------|------------|
| 1     | 14         |
| 2     | 191        |
| 3     | 2,812      |
| 4     | 43,238     |
| 5     | 674,624    |
| 6     | 11,030,083 |

#### Position 4: Promotion stress test
```
r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1
```

| Depth | Nodes      |
|-------|------------|
| 1     | 6          |
| 2     | 264        |
| 3     | 9,467      |
| 4     | 422,333    |
| 5     | 15,833,292 |

#### Position 5: TalkChess position
```
rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8
```

| Depth | Nodes      |
|-------|------------|
| 1     | 44         |
| 2     | 1,486      |
| 3     | 62,379     |
| 4     | 2,103,487  |
| 5     | 89,941,194 |

#### Position 6: Complex middlegame
```
r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10
```

| Depth | Nodes       |
|-------|-------------|
| 1     | 46          |
| 2     | 2,079       |
| 3     | 89,890      |
| 4     | 3,894,594   |
| 5     | 164,075,551 |

### Perft Tests in Code

```rust
// src/perft.rs (add test module)

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Position;

    fn run_perft(fen: &str, depth: u32, expected: u64) {
        let mut pos = fen.parse::<Position>().unwrap();
        let result = perft(&mut pos, depth);
        assert_eq!(
            result, expected,
            "Perft({}) for FEN '{}' expected {} got {}",
            depth, fen, expected, result
        );
    }

    // Position 1: Starting position
    #[test]
    fn perft_startpos_d1() { run_perft(Position::STARTPOS, 1, 20); }
    #[test]
    fn perft_startpos_d2() { run_perft(Position::STARTPOS, 2, 400); }
    #[test]
    fn perft_startpos_d3() { run_perft(Position::STARTPOS, 3, 8902); }
    #[test]
    fn perft_startpos_d4() { run_perft(Position::STARTPOS, 4, 197281); }
    #[test]
    fn perft_startpos_d5() { run_perft(Position::STARTPOS, 5, 4865609); }

    // Position 2: Kiwipete
    const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    #[test]
    fn perft_kiwipete_d1() { run_perft(KIWIPETE, 1, 48); }
    #[test]
    fn perft_kiwipete_d2() { run_perft(KIWIPETE, 2, 2039); }
    #[test]
    fn perft_kiwipete_d3() { run_perft(KIWIPETE, 3, 97862); }
    #[test]
    fn perft_kiwipete_d4() { run_perft(KIWIPETE, 4, 4085603); }

    // Position 3
    const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -";
    #[test]
    fn perft_pos3_d1() { run_perft(POS3, 1, 14); }
    #[test]
    fn perft_pos3_d2() { run_perft(POS3, 2, 191); }
    #[test]
    fn perft_pos3_d3() { run_perft(POS3, 3, 2812); }
    #[test]
    fn perft_pos3_d5() { run_perft(POS3, 5, 674624); }

    // Position 4
    const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
    #[test]
    fn perft_pos4_d1() { run_perft(POS4, 1, 6); }
    #[test]
    fn perft_pos4_d2() { run_perft(POS4, 2, 264); }
    #[test]
    fn perft_pos4_d4() { run_perft(POS4, 4, 422333); }
}
```

### Debugging Perft Failures: The Divide Technique

When perft fails, the workflow is:
1. Run `perft_divide` on your engine at depth N
2. Run the same position through a reference engine (Stockfish with `go perft N`)
3. Find the move where counts diverge
4. Recurse: apply that move to both engines and run perft at depth N-1
5. Repeat until you find depth 1 — at depth 1, every legal move should appear exactly once

This binary-search approach isolates bugs to a single move within a few iterations.

```rust
// In main.rs, add a debug perft command:
pub fn debug_perft(fen: &str, depth: u32) {
    println!("Perft divide for depth {}:", depth);
    println!("FEN: {}", fen);
    let mut pos = fen.parse::<Position>().expect("invalid FEN");
    perft_divide(&mut pos, depth);
}
```

### Common Perft Bug Sources

| Symptom | Likely Cause |
|---------|--------------|
| Count too low at d1 | Missing moves (check evasions, special moves) |
| Count too high at d1 | Generating illegal moves (not filtering check) |
| Off by exactly 1 | Missing or double-counting a castling move |
| Off by 4 | Promotion generates wrong number of pieces |
| Count correct at d1, wrong at d2 | En passant square not correctly set or cleared after make/unmake |
| Kiwipete fails, startpos passes | Castling rights bug in make/unmake |
| Pos3 fails | En passant edge case (capture reveals check on own king) |

---

## Section 8: Simple Evaluation

### Why

Once your move generator is verified by perft, you can attach a static evaluator. This scores a position from the perspective of the side to move: positive = good for side-to-move, negative = bad.

### Material Values

Standard centipawn values:

```rust
// src/eval.rs
use crate::types::*;
use crate::board::Position;

pub fn piece_value(pt: PieceType) -> i32 {
    match pt {
        PieceType::Pawn   => 100,
        PieceType::Knight => 320,
        PieceType::Bishop => 330,
        PieceType::Rook   => 500,
        PieceType::Queen  => 900,
        PieceType::King   => 20000, // effectively infinite
    }
}
```

### Piece-Square Tables

These encode positional bonuses/penalties for each piece on each square. Values are in centipawns.

```rust
// Tables from White's perspective (index 0 = a1, 63 = h8)
// For Black, mirror vertically: mirror_sq = (7 - rank) * 8 + file

pub const PAWN_TABLE: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 25, 25, 10,  5,  5,
     0,  0,  0, 20, 20,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];

pub const KNIGHT_TABLE: [i32; 64] = [
    -50,-40,-30,-30,-30,-30,-40,-50,
    -40,-20,  0,  0,  0,  0,-20,-40,
    -30,  0, 10, 15, 15, 10,  0,-30,
    -30,  5, 15, 20, 20, 15,  5,-30,
    -30,  0, 15, 20, 20, 15,  0,-30,
    -30,  5, 10, 15, 15, 10,  5,-30,
    -40,-20,  0,  5,  5,  0,-20,-40,
    -50,-40,-30,-30,-30,-30,-40,-50,
];

pub const BISHOP_TABLE: [i32; 64] = [
    -20,-10,-10,-10,-10,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5, 10, 10,  5,  0,-10,
    -10,  5,  5, 10, 10,  5,  5,-10,
    -10,  0, 10, 10, 10, 10,  0,-10,
    -10, 10, 10, 10, 10, 10, 10,-10,
    -10,  5,  0,  0,  0,  0,  5,-10,
    -20,-10,-10,-10,-10,-10,-10,-20,
];

pub const ROOK_TABLE: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];

pub const QUEEN_TABLE: [i32; 64] = [
    -20,-10,-10, -5, -5,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5,  5,  5,  5,  0,-10,
     -5,  0,  5,  5,  5,  5,  0, -5,
      0,  0,  5,  5,  5,  5,  0, -5,
    -10,  5,  5,  5,  5,  5,  0,-10,
    -10,  0,  5,  0,  0,  0,  0,-10,
    -20,-10,-10, -5, -5,-10,-10,-20,
];

pub const KING_MIDDLEGAME_TABLE: [i32; 64] = [
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -20,-30,-30,-40,-40,-30,-30,-20,
    -10,-20,-20,-20,-20,-20,-20,-10,
     20, 20,  0,  0,  0,  0, 20, 20,
     20, 30, 10,  0,  0, 10, 30, 20,
];

fn mirror_sq(sq: Square) -> usize {
    let rank = 7 - sq.rank();
    (rank * 8 + sq.file()) as usize
}

fn pst_score(piece: Piece, sq: Square) -> i32 {
    let idx = if piece.color == Color::White {
        usize::from(sq)
    } else {
        mirror_sq(sq)
    };
    match piece.kind {
        PieceType::Pawn   => PAWN_TABLE[idx],
        PieceType::Knight => KNIGHT_TABLE[idx],
        PieceType::Bishop => BISHOP_TABLE[idx],
        PieceType::Rook   => ROOK_TABLE[idx],
        PieceType::Queen  => QUEEN_TABLE[idx],
        PieceType::King   => KING_MIDDLEGAME_TABLE[idx],
    }
}

/// Static evaluation. Positive = good for side to move.
pub fn evaluate(pos: &Position) -> i32 {
    let mut score = 0i32;

    for i in 0u8..64 {
        if let Some(piece) = pos.squares[i as usize] {
            let sq = Square(i);
            let val = piece_value(piece.kind) + pst_score(piece, sq);
            if piece.color == pos.side_to_move {
                score += val;
            } else {
                score -= val;
            }
        }
    }

    score
}
```

---

## Section 9: Search

### Why

The engine needs to look ahead to find good moves. We'll implement **minimax with alpha-beta pruning**.

### Minimax: The Core Idea

In minimax, you assume:
- The side to move picks the move that **maximizes** their score
- The opponent picks the move that **minimizes** your score

Because we evaluate from the perspective of the current side to move, we can use a **negamax** formulation: at every node, negate the returned score and maximize. This is equivalent to minimax but much cleaner to implement.

### Alpha-Beta Pruning

Alpha-beta prunes branches that can't affect the result:
- `alpha`: the best score the current player is guaranteed to achieve
- `beta`: the best score the opponent is guaranteed to achieve

If you find a move where `score >= beta`, the opponent will never let this position arise — prune immediately.

```rust
// src/search.rs
use crate::board::Position;
use crate::eval::evaluate;
use crate::movegen::{generate_legal_moves, is_in_check};

pub const INF: i32 = 1_000_000;
pub const MATE_SCORE: i32 = 900_000;

pub struct SearchResult {
    pub best_move: Option<crate::moves::Move>,
    pub score: i32,
    pub nodes: u64,
}

pub fn search(pos: &mut Position, depth: u32) -> SearchResult {
    let mut nodes = 0u64;
    let score = negamax(pos, depth, -INF, INF, &mut nodes);
    // To find the best move, re-search at depth 1 with the returned score
    // (or track it during search — see below)
    SearchResult { best_move: None, score, nodes }
}

fn negamax(pos: &mut Position, depth: u32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32 {
    *nodes += 1;

    if depth == 0 {
        return evaluate(pos);
    }

    let moves = generate_legal_moves(pos);

    if moves.is_empty() {
        // No legal moves: checkmate or stalemate
        if is_in_check(pos, pos.side_to_move) {
            // Checkmate: return a very negative score (we lost)
            // Subtract depth so faster mates score higher
            return -(MATE_SCORE - depth as i32);
        } else {
            // Stalemate: draw
            return 0;
        }
    }

    let mut best = -INF;

    for &m in moves.iter() {
        let undo = pos.make_move(m);
        let score = -negamax(pos, depth - 1, -beta, -alpha, nodes);
        pos.unmake_move(m, undo);

        if score > best {
            best = score;
        }
        if score > alpha {
            alpha = score;
        }
        if alpha >= beta {
            break; // Beta cutoff — prune remaining moves
        }
    }

    best
}

/// Search and return the best move.
pub fn find_best_move(pos: &mut Position, depth: u32) -> SearchResult {
    let moves = generate_legal_moves(pos);
    if moves.is_empty() {
        return SearchResult { best_move: None, score: 0, nodes: 0 };
    }

    let mut best_move = moves.as_slice()[0];
    let mut best_score = -INF;
    let mut total_nodes = 0u64;

    for &m in moves.iter() {
        let undo = pos.make_move(m);
        let mut nodes = 0u64;
        let score = -negamax(pos, depth - 1, -INF, INF, &mut nodes);
        pos.unmake_move(m, undo);

        total_nodes += nodes;

        if score > best_score {
            best_score = score;
            best_move = m;
        }
    }

    SearchResult {
        best_move: Some(best_move),
        score: best_score,
        nodes: total_nodes,
    }
}
```

### Iterative Deepening

Instead of searching at a fixed depth, search at depth 1, then 2, then 3, etc. The previous iteration's result can be used to order moves better (moves found to be best at depth N-1 are tried first at depth N). This dramatically improves alpha-beta pruning effectiveness.

```rust
pub fn iterative_deepening(pos: &mut Position, max_depth: u32) -> SearchResult {
    let mut result = SearchResult { best_move: None, score: 0, nodes: 0 };

    for depth in 1..=max_depth {
        let r = find_best_move(pos, depth);
        result = r;
        println!(
            "info depth {} score cp {} nodes {} pv {}",
            depth,
            result.score,
            result.nodes,
            result.best_move.map(|m| m.to_uci()).unwrap_or_default()
        );
    }

    result
}
```

---

## Section 10: UCI Protocol

### Why

To connect your engine to any chess GUI (Arena, ChessBase, Lichess Bot, etc.), you implement the **Universal Chess Interface** (UCI) protocol. It's a simple stdin/stdout text protocol.

### Key Commands

```
GUI → Engine:
  uci                          → engine responds with "id" and "uciok"
  isready                      → engine responds "readyok"
  position startpos            → set position to starting position
  position fen <fen>           → set position from FEN
  position startpos moves e2e4 → set position and apply moves
  go movetime 1000             → search for 1000ms
  go depth 5                   → search to depth 5
  stop                         → stop searching
  quit                         → exit

Engine → GUI:
  id name CrabMate
  id author You
  uciok
  readyok
  info depth 3 score cp 15 nodes 12345 pv e2e4 e7e5
  bestmove e2e4
```

### Implementation

```rust
// src/main.rs
mod types;
mod board;
mod moves;
mod movegen;
mod eval;
mod search;
mod perft;

use std::io::{self, BufRead};
use board::Position;
use search::iterative_deepening;

fn main() {
    let stdin = io::stdin();
    let mut pos = Position::startpos();

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() { continue; }

        match tokens[0] {
            "uci" => {
                println!("id name CrabMate");
                println!("id author You");
                println!("uciok");
            }

            "isready" => println!("readyok"),

            "position" => {
                pos = parse_position(&tokens[1..]);
            }

            "go" => {
                let depth = parse_go_depth(&tokens[1..]);
                let result = iterative_deepening(&mut pos, depth);
                match result.best_move {
                    Some(m) => println!("bestmove {}", m.to_uci()),
                    None    => println!("bestmove (none)"),
                }
            }

            "perft" => {
                if let Some(d) = tokens.get(1).and_then(|s| s.parse::<u32>().ok()) {
                    let mut nodes = 0u64;
                    let moves = movegen::generate_legal_moves(&mut pos);
                    for &m in moves.iter() {
                        let undo = pos.make_move(m);
                        let n = perft::perft(&mut pos, d - 1);
                        pos.unmake_move(m, undo);
                        println!("{}: {}", m.to_uci(), n);
                        nodes += n;
                    }
                    println!("\nNodes: {}", nodes);
                }
            }

            "quit" => break,
            "d"    => pos.display(), // debug: print board
            _      => {}
        }
    }
}

fn parse_position(tokens: &[&str]) -> Position {
    let mut pos = Position::startpos();
    let mut i = 0;

    if tokens.get(i) == Some(&"startpos") {
        i += 1;
    } else if tokens.get(i) == Some(&"fen") {
        i += 1;
        // Consume up to 6 FEN tokens
        let fen_tokens: Vec<&str> = tokens[i..].iter()
            .take_while(|&&t| t != "moves")
            .cloned()
            .collect();
        let fen = fen_tokens.join(" ");
        i += fen_tokens.len();
        pos = fen.parse::<Position>().unwrap_or_else(|_| Position::startpos());
    }

    if tokens.get(i) == Some(&"moves") {
        i += 1;
        for &mv_str in &tokens[i..] {
            if let Some(m) = parse_uci_move(&pos, mv_str) {
                pos.make_move(m);
            }
        }
    }

    pos
}

fn parse_uci_move(pos: &mut Position, mv_str: &str) -> Option<crate::moves::Move> {
    let moves = movegen::generate_legal_moves(pos);
    moves.iter().find(|m| m.to_uci() == mv_str).copied()
}

fn parse_go_depth(tokens: &[&str]) -> u32 {
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i] == "depth" {
            if let Some(d) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
                return d;
            }
        }
        i += 1;
    }
    5 // default depth
}
```

---

## Section 11: Build Order & Milestones

Work through these gates in order. Do not advance until the gate passes.

### Gate 0: Types compile
```bash
cargo build
```
All types compile with no warnings.

### Gate 1: FEN round-trip
```bash
cargo test --lib board
```
All board tests pass.

### Gate 2: Move count sanity
```bash
cargo test test_startpos_move_count
```
20 legal moves from starting position.

### Gate 3: Perft depth 1-3 on all positions
```bash
cargo test perft_startpos_d1 perft_startpos_d2 perft_startpos_d3
cargo test perft_kiwipete_d1 perft_kiwipete_d2 perft_kiwipete_d3
cargo test perft_pos3_d1 perft_pos3_d2 perft_pos3_d3
```

### Gate 4: Perft depth 4 on all positions
Deeper tests find bugs that shallow ones miss. Kiwipete d4 and Pos3 d5 are particularly thorough.

### Gate 5: Engine plays a legal game
Connect to a GUI or play via the UCI interface manually. Verify no crashes, no illegal moves accepted.

### Gate 6: Perft depth 5 (optional but satisfying)
```bash
cargo test perft_startpos_d5  # 4,865,609 nodes — takes a few seconds
```

---

## Section 12: Key Rust Concepts You'll Learn

This project naturally teaches these Rust fundamentals:

| Concept | Where You'll Use It |
|---------|-------------------|
| Enums with `match` | Color, PieceType, MoveFlag — exhaustive pattern matching |
| `Option<T>` | Empty squares, en passant square, search results |
| `Result<T, E>` | FEN parsing — fallible operations |
| `Copy` vs `Clone` | Piece and Move are Copy; Position is Clone |
| Borrowing & `&mut` | `make_move(&mut self)` vs `is_in_check(&self)` |
| Arrays vs Vec | `[Option<Piece>; 64]` for board, `MoveList` with fixed array |
| Iterators | `.iter()`, `.find()`, `.filter()`, `.map()` |
| `#[cfg(test)]` | Unit test modules inline with code |
| `debug_assert!` | Zero-cost debug checks in hot paths |
| `impl Trait` | Returning iterators without naming the type |
| Newtype pattern | `type Square = u8` — when to use vs `struct Square(u8)` |
| Lifetime basics | When borrowing position in search |

---

## Appendix: Quick Reference

### Square Numbering
```
8 | 56 57 58 59 60 61 62 63
7 | 48 49 50 51 52 53 54 55
6 | 40 41 42 43 44 45 46 47
5 | 32 33 34 35 36 37 38 39
4 | 24 25 26 27 28 29 30 31
3 | 16 17 18 19 20 21 22 23
2 |  8  9 10 11 12 13 14 15
1 |  0  1  2  3  4  5  6  7
     a  b  c  d  e  f  g  h
```

### FEN Parsing Cheat Sheet
- Field 1: Piece placement, rank 8 first, `/` separates ranks, digits = empty count
- Field 2: `w` or `b`
- Field 3: Castling `KQkq`, `-` if none
- Field 4: En passant target square, `-` if none
- Field 5: Halfmove clock (50-move rule)
- Field 6: Fullmove number

### Castling Rights Bits
```
bit 0 (0b0001): White kingside  (K)
bit 1 (0b0010): White queenside (Q)
bit 2 (0b0100): Black kingside  (k)
bit 3 (0b1000): Black queenside (q)
```

### Evaluation Sign Convention
- Positive: good for the side to move
- Negative: bad for the side to move
- ±MATE_SCORE (±900,000): checkmate
- 0: stalemate or equal position

### Running Perft Interactively (via UCI)
```
$ cargo run
position startpos
perft 5
```

### Useful `cargo` Commands
```bash
cargo build          # debug build
cargo build --release # optimized build (use for perft timing)
cargo test           # run all tests
cargo test perft     # run tests whose name contains "perft"
cargo test -- --nocapture  # show println! output during tests
```
