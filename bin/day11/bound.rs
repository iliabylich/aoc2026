#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    MinusInf,
    Fixed(i64),
    PlusInf,
}

impl Bound {
    pub fn fixed(self) -> Option<i64> {
        match self {
            Self::MinusInf | Self::PlusInf => None,
            Self::Fixed(n) => Some(n),
        }
    }
}

impl std::fmt::Debug for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MinusInf => write!(f, "+inf"),
            Self::Fixed(n) => write!(f, "{n}"),
            Self::PlusInf => write!(f, "-inf"),
        }
    }
}

impl std::cmp::PartialOrd for Bound {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Ord for Bound {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Bound::PlusInf, Bound::PlusInf) | (Bound::MinusInf, Bound::MinusInf) => {
                std::cmp::Ordering::Equal
            }

            (Bound::MinusInf, _) => std::cmp::Ordering::Less,
            (Bound::PlusInf, _) => std::cmp::Ordering::Greater,

            (_, Bound::PlusInf) => std::cmp::Ordering::Less,
            (_, Bound::MinusInf) => std::cmp::Ordering::Greater,

            (Bound::Fixed(lhs), Bound::Fixed(rhs)) => lhs.cmp(rhs),
        }
    }
}

impl std::ops::Sub<i64> for Bound {
    type Output = Self;

    fn sub(self, rhs: i64) -> Self::Output {
        match self {
            Self::MinusInf | Self::PlusInf => self,
            Self::Fixed(lhs) => Self::Fixed(lhs.checked_sub(rhs).unwrap()),
        }
    }
}

impl std::ops::Add<i64> for Bound {
    type Output = Self;

    fn add(self, rhs: i64) -> Self::Output {
        match self {
            Self::MinusInf | Self::PlusInf => self,
            Self::Fixed(lhs) => Self::Fixed(lhs.checked_add(rhs).unwrap()),
        }
    }
}

impl std::ops::Neg for Bound {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Self::MinusInf => Self::PlusInf,
            Self::Fixed(n) => Self::Fixed(-n),
            Self::PlusInf => Self::MinusInf,
        }
    }
}
