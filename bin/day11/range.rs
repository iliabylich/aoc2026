use crate::bound::Bound;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
// inclusive on both ends
pub struct Range {
    start: Bound,
    end: Bound,
}

impl Range {
    pub fn new(start: Bound, end: Bound) -> Self {
        assert!(start <= end);
        Self { start, end }
    }

    pub fn start(self) -> Bound {
        self.start
    }

    pub fn end(self) -> Bound {
        self.end
    }

    pub fn contains(&self, bound: Bound) -> bool {
        self.start <= bound && bound <= self.end
    }

    pub(crate) fn union_overlapping(prev: Self, next: Self) -> Self {
        assert!((prev & next).is_some());

        let start = std::cmp::min(prev.start(), next.start());
        let end = std::cmp::max(prev.end(), next.end());
        Self::new(start, end)
    }

    pub(crate) fn len(self) -> Option<u64> {
        Some(self.start().fixed()?.abs_diff(self.end().fixed()?) + 1)
    }
}

impl std::fmt::Debug for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{:?}, {:?}]", self.start(), self.end())
    }
}

impl std::ops::Sub<i64> for Range {
    type Output = Self;

    fn sub(self, rhs: i64) -> Self::Output {
        Self::new(self.start() - rhs, self.end() - rhs)
    }
}

impl std::ops::Add<i64> for Range {
    type Output = Self;

    fn add(self, rhs: i64) -> Self::Output {
        Self::new(self.start() + rhs, self.end() + rhs)
    }
}

impl std::ops::Neg for Range {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.end(), -self.start())
    }
}

impl std::ops::BitAnd for Range {
    type Output = Option<Self>;

    fn bitand(self, rhs: Self) -> Self::Output {
        let has_overlap = [
            (self.start(), rhs),
            (self.end(), rhs),
            (rhs.start(), self),
            (rhs.end(), self),
        ]
        .into_iter()
        .any(|(bound, range)| range.contains(bound));

        if !has_overlap {
            return None;
        }

        let start = std::cmp::max(self.start(), rhs.start());
        let end = std::cmp::min(self.end(), rhs.end());

        Some(Self::new(start, end))
    }
}
