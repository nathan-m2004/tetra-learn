#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Piece {
    I = 0,
    O = 1,
    T = 2,
    S = 3,
    Z = 4,
    J = 5,
    L = 6,
}

impl Piece {
    pub const ALL: [Piece; 7] = [
        Piece::I,
        Piece::O,
        Piece::T,
        Piece::S,
        Piece::Z,
        Piece::J,
        Piece::L,
    ];

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn color_id(self) -> u8 {
        (self as u8) + 1
    }

    #[inline]
    pub const fn from_color_id(id: u8) -> Option<Piece> {
        match id {
            1 => Some(Piece::I),
            2 => Some(Piece::O),
            3 => Some(Piece::T),
            4 => Some(Piece::S),
            5 => Some(Piece::Z),
            6 => Some(Piece::J),
            7 => Some(Piece::L),
            _ => None,
        }
    }

    #[inline]
    pub const fn mirror(self) -> Piece {
        match self {
            Piece::S => Piece::Z,
            Piece::Z => Piece::S,
            Piece::J => Piece::L,
            Piece::L => Piece::J,
            other => other,
        }
    }

    /// Relative `(dx, dy)` cell offsets from pivot `(x, y)` in bottom-up coordinates (`+y` = up).
    #[inline]
    pub const fn cells(self, rot: Rotation) -> [(i8, i8); 4] {
        use Piece::*;
        use Rotation::*;
        match (self, rot) {
            (I, North) => [(-1, 0), (0, 0), (1, 0), (2, 0)],
            (I, East) => [(1, 1), (1, 0), (1, -1), (1, -2)],
            (I, South) => [(-1, -1), (0, -1), (1, -1), (2, -1)],
            (I, West) => [(0, 1), (0, 0), (0, -1), (0, -2)],

            (O, _) => [(0, 0), (1, 0), (0, 1), (1, 1)],

            (T, North) => [(-1, 0), (0, 0), (1, 0), (0, 1)],
            (T, East) => [(0, 1), (0, 0), (0, -1), (1, 0)],
            (T, South) => [(-1, 0), (0, 0), (1, 0), (0, -1)],
            (T, West) => [(0, 1), (0, 0), (0, -1), (-1, 0)],

            (S, North) => [(-1, 0), (0, 0), (0, 1), (1, 1)],
            (S, East) => [(0, 1), (0, 0), (1, 0), (1, -1)],
            (S, South) => [(-1, -1), (0, -1), (0, 0), (1, 0)],
            (S, West) => [(-1, 1), (-1, 0), (0, 0), (0, -1)],

            (Z, North) => [(-1, 1), (0, 1), (0, 0), (1, 0)],
            (Z, East) => [(1, 1), (1, 0), (0, 0), (0, -1)],
            (Z, South) => [(-1, 0), (0, 0), (0, -1), (1, -1)],
            (Z, West) => [(0, 1), (0, 0), (-1, 0), (-1, -1)],

            (J, North) => [(-1, 1), (-1, 0), (0, 0), (1, 0)],
            (J, East) => [(0, 1), (1, 1), (0, 0), (0, -1)],
            (J, South) => [(-1, 0), (0, 0), (1, 0), (1, -1)],
            (J, West) => [(0, 1), (0, 0), (0, -1), (-1, -1)],

            (L, North) => [(-1, 0), (0, 0), (1, 0), (1, 1)],
            (L, East) => [(0, 1), (0, 0), (0, -1), (1, -1)],
            (L, South) => [(-1, -1), (-1, 0), (0, 0), (1, 0)],
            (L, West) => [(-1, 1), (0, 1), (0, 0), (0, -1)],
        }
    }

    pub const fn color_hex(self) -> &'static str {
        match self {
            Piece::I => "#38bdf8",
            Piece::O => "#facc15",
            Piece::T => "#c084fc",
            Piece::S => "#4ade80",
            Piece::Z => "#f87171",
            Piece::J => "#60a5fa",
            Piece::L => "#fb923c",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Rotation {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl Rotation {
    #[inline]
    pub const fn cw(self) -> Rotation {
        match self {
            Rotation::North => Rotation::East,
            Rotation::East => Rotation::South,
            Rotation::South => Rotation::West,
            Rotation::West => Rotation::North,
        }
    }

    #[inline]
    pub const fn ccw(self) -> Rotation {
        match self {
            Rotation::North => Rotation::West,
            Rotation::East => Rotation::North,
            Rotation::South => Rotation::East,
            Rotation::West => Rotation::South,
        }
    }

    #[inline]
    pub const fn flip180(self) -> Rotation {
        match self {
            Rotation::North => Rotation::South,
            Rotation::East => Rotation::West,
            Rotation::South => Rotation::North,
            Rotation::West => Rotation::East,
        }
    }

    #[inline]
    pub const fn mirror(self) -> Rotation {
        match self {
            Rotation::East => Rotation::West,
            Rotation::West => Rotation::East,
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Placement {
    pub piece: Piece,
    pub rot: Rotation,
    pub x: i8,
    pub y: i8,
}
