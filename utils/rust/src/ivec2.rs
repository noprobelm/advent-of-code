use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// A 2D integer vector. `y` grows downwards, matching the order lines are read in.
#[derive(Debug, Default, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct IVec2 {
    pub x: i32,
    pub y: i32,
}

impl IVec2 {
    pub const ZERO: Self = Self::new(0, 0);
    pub const UP: Self = Self::new(0, -1);
    pub const DOWN: Self = Self::new(0, 1);
    pub const LEFT: Self = Self::new(-1, 0);
    pub const RIGHT: Self = Self::new(1, 0);

    /// The four orthogonal directions, clockwise from up.
    pub const DIRECTIONS_4: [Self; 4] = [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];

    /// The orthogonal and diagonal directions, clockwise from up.
    pub const DIRECTIONS_8: [Self; 8] = [
        Self::UP,
        Self::new(1, -1),
        Self::RIGHT,
        Self::new(1, 1),
        Self::DOWN,
        Self::new(-1, 1),
        Self::LEFT,
        Self::new(-1, -1),
    ];

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Rotates a quarter turn clockwise, as seen on screen.
    pub const fn turn_right(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// Rotates a quarter turn counterclockwise, as seen on screen.
    pub const fn turn_left(self) -> Self {
        Self::new(self.y, -self.x)
    }

    /// Manhattan distance to another point.
    pub const fn manhattan(self, other: Self) -> u32 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

impl Add for IVec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for IVec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<i32> for IVec2 {
    type Output = Self;

    fn mul(self, scale: i32) -> Self {
        Self::new(self.x * scale, self.y * scale)
    }
}

impl Neg for IVec2 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl AddAssign for IVec2 {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl SubAssign for IVec2 {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns() {
        assert_eq!(IVec2::UP.turn_right(), IVec2::RIGHT);
        assert_eq!(IVec2::RIGHT.turn_right(), IVec2::DOWN);
        for direction in IVec2::DIRECTIONS_8 {
            assert_eq!(direction.turn_right().turn_left(), direction);
        }
    }

    #[test]
    fn arithmetic() {
        let mut v = IVec2::new(1, 2) + IVec2::RIGHT * 3;
        assert_eq!(v, IVec2::new(4, 2));
        v -= IVec2::new(5, 5);
        assert_eq!(v, IVec2::new(-1, -3));
        assert_eq!(v.manhattan(IVec2::ZERO), 4);
    }
}
