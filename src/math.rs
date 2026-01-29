use std::{fmt::Display, ops::{Add, AddAssign, Div, Mul, Sub, SubAssign}};

#[derive(Debug, Clone, Copy)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

macro_rules! vec2 {
    ($x:expr, $y:expr) => {
        Vec2 {
            x: $x as f32,
            y: $y as f32,
        }
    };
    ($v:expr) => {
        Vec2 {
            x: $v as f32,
            y: $v as f32,
        }
    };
}

impl Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.1}, {:.1}", self.x, self.y)
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Self) -> Self::Output {
        vec2![self.x + rhs.x, self.y + rhs.y]
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Self) -> Self::Output {
        vec2![self.x - rhs.x, self.y - rhs.y]
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Mul for Vec2 {
    type Output = f32;
    fn mul(self, rhs: Self) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, scale: f32) -> Self::Output {
        vec2![self.x * scale, self.y * scale]
    }
}

impl Div<f32> for Vec2 {
    type Output = Vec2;
    fn div(self, scale: f32) -> Self::Output {
        vec2![self.x / scale, self.y / scale]
    }
}
