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
        const TABLE: [[[(i8, i8); 4]; 4]; 7] = [
            // I
            [
                [(-1, 0), (0, 0), (1, 0), (2, 0)],
                [(1, 1), (1, 0), (1, -1), (1, -2)],
                [(-1, -1), (0, -1), (1, -1), (2, -1)],
                [(0, 1), (0, 0), (0, -1), (0, -2)],
            ],
            // O
            [
                [(0, 0), (1, 0), (0, 1), (1, 1)],
                [(0, 0), (1, 0), (0, 1), (1, 1)],
                [(0, 0), (1, 0), (0, 1), (1, 1)],
                [(0, 0), (1, 0), (0, 1), (1, 1)],
            ],
            // T
            [
                [(-1, 0), (0, 0), (1, 0), (0, 1)],
                [(0, 1), (0, 0), (0, -1), (1, 0)],
                [(-1, 0), (0, 0), (1, 0), (0, -1)],
                [(0, 1), (0, 0), (0, -1), (-1, 0)],
            ],
            // S
            [
                [(-1, 0), (0, 0), (0, 1), (1, 1)],
                [(0, 1), (0, 0), (1, 0), (1, -1)],
                [(-1, -1), (0, -1), (0, 0), (1, 0)],
                [(-1, 1), (-1, 0), (0, 0), (0, -1)],
            ],
            // Z
            [
                [(-1, 1), (0, 1), (0, 0), (1, 0)],
                [(1, 1), (1, 0), (0, 0), (0, -1)],
                [(-1, 0), (0, 0), (0, -1), (1, -1)],
                [(0, 1), (0, 0), (-1, 0), (-1, -1)],
            ],
            // J
            [
                [(-1, 1), (-1, 0), (0, 0), (1, 0)],
                [(0, 1), (1, 1), (0, 0), (0, -1)],
                [(-1, 0), (0, 0), (1, 0), (1, -1)],
                [(0, 1), (0, 0), (0, -1), (-1, -1)],
            ],
            // L
            [
                [(-1, 0), (0, 0), (1, 0), (1, 1)],
                [(0, 1), (0, 0), (0, -1), (1, -1)],
                [(-1, -1), (-1, 0), (0, 0), (1, 0)],
                [(-1, 1), (0, 1), (0, 0), (0, -1)],
            ],
        ];
        TABLE[self as usize][rot as usize]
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

impl Placement {
    #[inline]
    pub const fn new(piece: Piece, rot: Rotation, x: i8, y: i8) -> Self {
        Self { piece, rot, x, y }
    }

    #[inline]
    pub const fn cells(self) -> [(i8, i8); 4] {
        let rel = self.piece.cells(self.rot);
        [
            (self.x + rel[0].0, self.y + rel[0].1),
            (self.x + rel[1].0, self.y + rel[1].1),
            (self.x + rel[2].0, self.y + rel[2].1),
            (self.x + rel[3].0, self.y + rel[3].1),
        ]
    }

    #[inline]
    pub const fn mirror(self) -> Self {
        let mx = match self.piece {
            Piece::I | Piece::O => 8 - self.x,
            _ => 9 - self.x,
        };
        Self {
            piece: self.piece.mirror(),
            rot: self.rot.mirror(),
            x: mx,
            y: self.y,
        }
    }

    /// True if both placements occupy the exact same 4 board cells (order-independent).
    pub fn same_cells(self, other: Placement) -> bool {
        let a = self.cells();
        let b = other.cells();
        let mut i = 0;
        while i < 4 {
            let mut found = false;
            let mut j = 0;
            while j < 4 {
                if a[i] == b[j] {
                    found = true;
                    break;
                }
                j += 1;
            }
            if !found {
                return false;
            }
            i += 1;
        }
        true
    }
}
