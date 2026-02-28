// Types for Board vocabulary

// A square on the board, 0 (a1) to 63 (h8)
// 8 |                           | 63
// 7 |
// 6 |
// 5 |
// 4 |
// 3 |
// 2 |
// 1 | 0 |
//   | A | B | C | D | E | F | G | H

/// A square on the board, 0 (a1) to 63 (h8).
/// Newtype over u8 so the compiler rejects raw u8 where a Square is expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Square(pub u8);

impl Square {
    /// Construct a square from a rank (0–7) and file (0–7).
    pub fn new(rank: u8, file: u8) -> Self {
        Square(rank * 8 + file)
    }

    /// The rank of this square (0 = rank 1, 7 = rank 8).
    pub fn rank(self) -> u8 {
        self.0 / 8
    }

    /// The file of this square (0 = file a, 7 = file h).
    pub fn file(self) -> u8 {
        self.0 % 8
    }

    /// Parse algebraic notation ("e4") into a Square.
    pub fn parse(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() < 2 {
            return None;
        }
        let file = bytes[0].checked_sub(b'a')?;
        let rank = bytes[1].checked_sub(b'1')?;
        if file > 7 || rank > 7 {
            return None;
        }
        Some(Square::new(rank, file))
    }
}

/// Convert a raw u8 into a Square.
impl From<u8> for Square {
    fn from(v: u8) -> Self {
        Square(v)
    }
}

/// Convert a Square into a usize for array indexing: `board[sq.into()]`
impl From<Square> for usize {
    fn from(sq: Square) -> Self {
        sq.0 as usize
    }
}

/// Display as algebraic notation: `format!("{}", sq)` → "e4"
impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let file = (b'a' + self.file()) as char;
        let rank = (b'1' + self.rank()) as char;
        write!(f, "{}{}", file, rank)
    }
}

// Castling squares — constants needed for move generation
pub const A1: Square = Square(0); // white queenside rook
pub const C1: Square = Square(2); // white queenside castle destination
pub const D1: Square = Square(3); // white queenside rook intermediate
pub const E1: Square = Square(4); // white king start
pub const F1: Square = Square(5); // white kingside rook intermediate
pub const G1: Square = Square(6); // white kingside castle destination
pub const H1: Square = Square(7); // white kingside rook

pub const A8: Square = Square(56); // black queenside rook
pub const C8: Square = Square(58); // black queenside castle destination
pub const D8: Square = Square(59); // black queenside rook intermediate
pub const E8: Square = Square(60); // black king start
pub const F8: Square = Square(61); // black kingside rook intermediate
pub const G8: Square = Square(62); // black kingside castle destination
pub const H8: Square = Square(63); // black kingside rook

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

impl PieceType {
    pub fn to_char(self) -> char {
        match self {
            PieceType::Pawn => 'p',
            PieceType::Knight => 'n',
            PieceType::Bishop => 'b',
            PieceType::Rook => 'r',
            PieceType::Queen => 'q',
            PieceType::King => 'k',
        }
    }
}

impl TryFrom<char> for PieceType {
    type Error = ();
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c.to_ascii_lowercase() {
            'p' => Ok(PieceType::Pawn),
            'n' => Ok(PieceType::Knight),
            'b' => Ok(PieceType::Bishop),
            'r' => Ok(PieceType::Rook),
            'q' => Ok(PieceType::Queen),
            'k' => Ok(PieceType::King),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for PieceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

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
        let color = if c.is_uppercase() {
            Color::White
        } else {
            Color::Black
        };

        let kind = PieceType::try_from(c).ok()?;

        Some(Piece { color, kind })
    }

    // To FEN character
    pub fn to_char(self) -> char {
        let c = self.kind.to_char();

        if self.color == Color::White {
            c.to_ascii_uppercase()
        } else {
            c
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Square arithmetic
    // -------------------------------------------------------------------------
    //

    #[test]
    fn test_rank() {
        assert_eq!(Square(0).rank(), 0); // a1
        assert_eq!(Square(7).rank(), 0); // h1
        assert_eq!(Square(8).rank(), 1); // a2
        assert_eq!(Square(63).rank(), 7); // h8
        assert_eq!(Square(28).rank(), 3); // e4
    }

    #[test]
    fn test_file() {
        assert_eq!(Square(0).file(), 0); // a1 → file a
        assert_eq!(Square(7).file(), 7); // h1 → file h
        assert_eq!(Square(8).file(), 0); // a2 → file a
        assert_eq!(Square(63).file(), 7); // h8 → file h
        assert_eq!(Square(28).file(), 4); // e4 → file e
    }

    #[test]
    fn test_sq_new() {
        assert_eq!(Square::new(0, 0), Square(0)); // a1
        assert_eq!(Square::new(0, 7), Square(7)); // h1
        assert_eq!(Square::new(7, 0), Square(56)); // a8
        assert_eq!(Square::new(7, 7), Square(63)); // h8
        assert_eq!(Square::new(3, 4), Square(28)); // e4
    }

    #[test]
    fn test_square_arithmetic() {
        assert_eq!(Square::new(0, 0), Square(0)); // a1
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

    /// rank() and file() must invert Square::new for all 64 squares.
    #[test]
    fn test_sq_new_rank_file_roundtrip() {
        for v in 0u8..64 {
            let sq = Square(v);
            assert_eq!(
                Square::new(sq.rank(), sq.file()),
                sq,
                "roundtrip failed for square {}",
                v
            );
        }
    }

    // -------------------------------------------------------------------------
    // Square::parse
    // -------------------------------------------------------------------------

    #[test]
    fn test_sq_parse_corners() {
        assert_eq!(Square::parse("a1"), Some(Square(0)));
        assert_eq!(Square::parse("h1"), Some(Square(7)));
        assert_eq!(Square::parse("a8"), Some(Square(56)));
        assert_eq!(Square::parse("h8"), Some(Square(63)));
    }

    #[test]
    fn test_sq_parse_midboard() {
        assert_eq!(Square::parse("e4"), Some(Square(28)));
        assert_eq!(Square::parse("d5"), Some(Square(35)));
    }

    #[test]
    fn test_sq_parse_too_short() {
        assert_eq!(Square::parse(""), None);
        assert_eq!(Square::parse("e"), None);
    }

    #[test]
    fn test_sq_parse_invalid_file() {
        assert_eq!(Square::parse("i4"), None); // file 'i' > 'h'
        assert_eq!(Square::parse("z4"), None);
    }

    #[test]
    fn test_sq_parse_invalid_rank() {
        assert_eq!(Square::parse("e9"), None); // rank '9' > '8'
        assert_eq!(Square::parse("e0"), None); // rank '0' < '1' (underflow)
    }

    #[test]
    fn test_sq_parse_non_ascii() {
        assert_eq!(Square::parse("A4"), None); // uppercase file
        assert_eq!(Square::parse("14"), None); // digit as file
    }

    // -------------------------------------------------------------------------
    // Square Display
    // -------------------------------------------------------------------------

    #[test]
    fn test_sq_display_corners() {
        assert_eq!(Square(0).to_string(), "a1");
        assert_eq!(Square(7).to_string(), "h1");
        assert_eq!(Square(56).to_string(), "a8");
        assert_eq!(Square(63).to_string(), "h8");
    }

    /// Display and parse must be inverses for all 64 squares.
    #[test]
    fn test_sq_display_parse_roundtrip() {
        for v in 0u8..64 {
            let sq = Square(v);
            let s = sq.to_string();
            assert_eq!(
                Square::parse(&s),
                Some(sq),
                "roundtrip failed for square {}: got '{}'",
                v,
                s
            );
        }
    }

    // -------------------------------------------------------------------------
    // Square From impls
    // -------------------------------------------------------------------------

    #[test]
    fn test_sq_from_u8() {
        assert_eq!(Square::from(0u8), Square(0));
        assert_eq!(Square::from(28u8), Square(28));
        assert_eq!(Square::from(63u8), Square(63));
    }

    #[test]
    fn test_sq_into_usize() {
        assert_eq!(usize::from(Square(0)), 0usize);
        assert_eq!(usize::from(Square(28)), 28usize);
        assert_eq!(usize::from(Square(63)), 63usize);
    }

    // -------------------------------------------------------------------------
    // Castling constants — verify values match Square::new expectations
    // -------------------------------------------------------------------------

    #[test]
    fn test_castling_constants() {
        assert_eq!(A1, Square::new(0, 0));
        assert_eq!(H1, Square::new(0, 7));
        assert_eq!(E1, Square::new(0, 4));
        assert_eq!(A8, Square::new(7, 0));
        assert_eq!(H8, Square::new(7, 7));
        assert_eq!(E8, Square::new(7, 4));
        assert_eq!(G1, Square::new(0, 6));
        assert_eq!(C1, Square::new(0, 2));
        assert_eq!(F1, Square::new(0, 5));
        assert_eq!(D1, Square::new(0, 3));
        assert_eq!(G8, Square::new(7, 6));
        assert_eq!(C8, Square::new(7, 2));
        assert_eq!(F8, Square::new(7, 5));
        assert_eq!(D8, Square::new(7, 3));
    }

    // -------------------------------------------------------------------------
    // Color
    // -------------------------------------------------------------------------

    #[test]
    fn test_color_flip() {
        assert_eq!(Color::White.flip(), Color::Black);
        assert_eq!(Color::Black.flip(), Color::White);
    }

    #[test]
    fn test_color_flip_involution() {
        // Flipping twice returns the original
        assert_eq!(Color::White.flip().flip(), Color::White);
        assert_eq!(Color::Black.flip().flip(), Color::Black);
    }

    // -------------------------------------------------------------------------
    // PieceType::to_char
    // -------------------------------------------------------------------------

    #[test]
    fn test_piecetype_to_char() {
        assert_eq!(PieceType::Pawn.to_char(), 'p');
        assert_eq!(PieceType::Knight.to_char(), 'n');
        assert_eq!(PieceType::Bishop.to_char(), 'b');
        assert_eq!(PieceType::Rook.to_char(), 'r');
        assert_eq!(PieceType::Queen.to_char(), 'q');
        assert_eq!(PieceType::King.to_char(), 'k');
    }

    // -------------------------------------------------------------------------
    // PieceType::try_from
    // -------------------------------------------------------------------------

    #[test]
    fn test_piecetype_try_from_lowercase() {
        assert_eq!(PieceType::try_from('p'), Ok(PieceType::Pawn));
        assert_eq!(PieceType::try_from('n'), Ok(PieceType::Knight));
        assert_eq!(PieceType::try_from('b'), Ok(PieceType::Bishop));
        assert_eq!(PieceType::try_from('r'), Ok(PieceType::Rook));
        assert_eq!(PieceType::try_from('q'), Ok(PieceType::Queen));
        assert_eq!(PieceType::try_from('k'), Ok(PieceType::King));
    }

    #[test]
    fn test_piecetype_try_from_uppercase() {
        // try_from lowercases before matching, so uppercase must also work
        assert_eq!(PieceType::try_from('P'), Ok(PieceType::Pawn));
        assert_eq!(PieceType::try_from('N'), Ok(PieceType::Knight));
        assert_eq!(PieceType::try_from('B'), Ok(PieceType::Bishop));
        assert_eq!(PieceType::try_from('R'), Ok(PieceType::Rook));
        assert_eq!(PieceType::try_from('Q'), Ok(PieceType::Queen));
        assert_eq!(PieceType::try_from('K'), Ok(PieceType::King));
    }

    #[test]
    fn test_piecetype_try_from_invalid() {
        assert_eq!(PieceType::try_from('x'), Err(()));
        assert_eq!(PieceType::try_from('1'), Err(()));
        assert_eq!(PieceType::try_from(' '), Err(()));
        assert_eq!(PieceType::try_from('-'), Err(()));
    }

    /// to_char and try_from must be inverses for all 6 piece types.
    #[test]
    fn test_piecetype_char_roundtrip() {
        let all = [
            PieceType::Pawn,
            PieceType::Knight,
            PieceType::Bishop,
            PieceType::Rook,
            PieceType::Queen,
            PieceType::King,
        ];
        for pt in all {
            let c = pt.to_char();
            assert_eq!(
                PieceType::try_from(c),
                Ok(pt),
                "roundtrip failed for {:?}",
                pt
            );
        }
    }

    // -------------------------------------------------------------------------
    // PieceType::Display
    // -------------------------------------------------------------------------

    #[test]
    fn test_piecetype_display() {
        assert_eq!(format!("{}", PieceType::Pawn), "p");
        assert_eq!(format!("{}", PieceType::Knight), "n");
        assert_eq!(format!("{}", PieceType::King), "k");
    }

    // -------------------------------------------------------------------------
    // Piece::new
    // -------------------------------------------------------------------------

    #[test]
    fn test_piece_new() {
        let p = Piece::new(Color::White, PieceType::Queen);
        assert_eq!(p.color, Color::White);
        assert_eq!(p.kind, PieceType::Queen);
    }

    // -------------------------------------------------------------------------
    // Piece::from_char
    // -------------------------------------------------------------------------

    #[test]
    fn test_piece_from_char_white() {
        let cases = [
            ('P', PieceType::Pawn),
            ('N', PieceType::Knight),
            ('B', PieceType::Bishop),
            ('R', PieceType::Rook),
            ('Q', PieceType::Queen),
            ('K', PieceType::King),
        ];
        for (c, kind) in cases {
            let p = Piece::from_char(c).unwrap_or_else(|| panic!("'{}' should be valid", c));
            assert_eq!(p.color, Color::White, "expected White for '{}'", c);
            assert_eq!(p.kind, kind, "wrong kind for '{}'", c);
        }
    }

    #[test]
    fn test_piece_from_char_black() {
        let cases = [
            ('p', PieceType::Pawn),
            ('n', PieceType::Knight),
            ('b', PieceType::Bishop),
            ('r', PieceType::Rook),
            ('q', PieceType::Queen),
            ('k', PieceType::King),
        ];
        for (c, kind) in cases {
            let p = Piece::from_char(c).unwrap_or_else(|| panic!("'{}' should be valid", c));
            assert_eq!(p.color, Color::Black, "expected Black for '{}'", c);
            assert_eq!(p.kind, kind, "wrong kind for '{}'", c);
        }
    }

    #[test]
    fn test_piece_from_char_invalid() {
        assert_eq!(Piece::from_char('x'), None);
        assert_eq!(Piece::from_char('1'), None);
        assert_eq!(Piece::from_char(' '), None);
        assert_eq!(Piece::from_char('-'), None);
    }

    // -------------------------------------------------------------------------
    // Piece::to_char
    // -------------------------------------------------------------------------

    #[test]
    fn test_piece_to_char_white_is_uppercase() {
        let all_types = [
            (PieceType::Pawn, 'P'),
            (PieceType::Knight, 'N'),
            (PieceType::Bishop, 'B'),
            (PieceType::Rook, 'R'),
            (PieceType::Queen, 'Q'),
            (PieceType::King, 'K'),
        ];
        for (kind, expected) in all_types {
            let p = Piece::new(Color::White, kind);
            assert_eq!(
                p.to_char(),
                expected,
                "White {:?} should be '{}'",
                kind,
                expected
            );
        }
    }

    #[test]
    fn test_piece_to_char_black_is_lowercase() {
        let all_types = [
            (PieceType::Pawn, 'p'),
            (PieceType::Knight, 'n'),
            (PieceType::Bishop, 'b'),
            (PieceType::Rook, 'r'),
            (PieceType::Queen, 'q'),
            (PieceType::King, 'k'),
        ];
        for (kind, expected) in all_types {
            let p = Piece::new(Color::Black, kind);
            assert_eq!(
                p.to_char(),
                expected,
                "Black {:?} should be '{}'",
                kind,
                expected
            );
        }
    }

    /// from_char and to_char must be inverses for all 12 piece/color combos.
    #[test]
    fn test_piece_char_roundtrip() {
        // All FEN characters, uppercase = white, lowercase = black
        let fen_chars = ['P', 'N', 'B', 'R', 'Q', 'K', 'p', 'n', 'b', 'r', 'q', 'k'];
        for c in fen_chars {
            let p = Piece::from_char(c).unwrap_or_else(|| panic!("'{}' should parse", c));
            assert_eq!(
                p.to_char(),
                c,
                "roundtrip failed: from_char('{}').to_char() = '{}'",
                c,
                p.to_char()
            );
        }
    }
}
