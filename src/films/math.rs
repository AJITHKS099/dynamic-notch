//! The little that the films' choreography needs to count with. Names and results are those of the shaders' `common.hlsli`.

use std::ops::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}
pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
pub const fn v4(x: f32, y: f32, z: f32, w: f32) -> V4 {
    V4 { x, y, z, w }
}
macro_rules! sums {
    ($v:ident $($f:ident)*) => {
        impl Add for $v { type Output = $v; fn add(self, o: $v) -> $v { $v { $($f: self.$f + o.$f),* } } }
        impl Sub for $v { type Output = $v; fn sub(self, o: $v) -> $v { $v { $($f: self.$f - o.$f),* } } }
        impl Mul for $v { type Output = $v; fn mul(self, o: $v) -> $v { $v { $($f: self.$f * o.$f),* } } }
        impl Mul<f32> for $v { type Output = $v; fn mul(self, o: f32) -> $v { $v { $($f: self.$f * o),* } } }
        impl Mul<$v> for f32 { type Output = $v; fn mul(self, o: $v) -> $v { o * self } }
        impl Div<f32> for $v { type Output = $v; fn div(self, o: f32) -> $v { $v { $($f: self.$f / o),* } } }
        impl Neg for $v { type Output = $v; fn neg(self) -> $v { $v { $($f: -self.$f),* } } }
        impl AddAssign for $v { fn add_assign(&mut self, o: $v) { *self = *self + o } }
        impl SubAssign for $v { fn sub_assign(&mut self, o: $v) { *self = *self - o } }
        impl MulAssign<f32> for $v { fn mul_assign(&mut self, o: f32) { *self = *self * o } }
        impl $v {
            pub fn dot(self, o: $v) -> f32 { 0.0 $(+ self.$f * o.$f)* }
            pub fn len(self) -> f32 { self.dot(self).sqrt() }
            pub fn unit(self) -> $v { self / self.len().max(1e-9) }
            pub const fn splat(v: f32) -> $v { $v { $($f: v),* } }
        }
        impl Each for $v {
            fn each(self, f: impl Fn(f32) -> f32) -> $v { $v { $($f: f(self.$f)),* } }
            fn with(self, o: $v, f: impl Fn(f32, f32) -> f32) -> $v { $v { $($f: f(self.$f, o.$f)),* } }
        }
    };
}
sums!(V2 x y);
sums!(V3 x y z);
sums!(V4 x y z w);

/// Numbers, one or several at once, as shaders count with them.
pub trait Each: Copy {
    fn each(self, f: impl Fn(f32) -> f32) -> Self;
    fn with(self, o: Self, f: impl Fn(f32, f32) -> f32) -> Self;
}
impl Each for f32 {
    fn each(self, f: impl Fn(f32) -> f32) -> f32 {
        f(self)
    }
    fn with(self, o: f32, f: impl Fn(f32, f32) -> f32) -> f32 {
        f(self, o)
    }
}
macro_rules! each {
    ($($n:ident $f:expr,)*) => { $(pub fn $n<T: Each>(x: T) -> T { x.each($f) })* };
}
each! {
    sin f32::sin, cos f32::cos, abs f32::abs, sqrt |x: f32| x.max(0.0).sqrt(),
    exp f32::exp, floor f32::floor, frac |x: f32| x - x.floor(), sat |x: f32| x.clamp(0.0, 1.0),
}
macro_rules! both {
    ($($n:ident $f:expr,)*) => { $(pub fn $n<T: Each>(a: T, b: T) -> T { a.with(b, $f) })* };
}
both! {
    min f32::min, max f32::max, fmod |a: f32, b: f32| a % b, step |e: f32, x: f32| on(x >= e),
}
pub fn cross(a: V3, b: V3) -> V3 {
    v3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}
impl V2 {
    /// A quarter turn to the left.
    pub fn left(self) -> V2 {
        v2(-self.y, self.x)
    }
    pub fn turn(self, a: f32) -> V2 {
        let (s, c) = a.sin_cos();
        v2(c * self.x - s * self.y, s * self.x + c * self.y)
    }
    /// The point at an angle, one away from the middle.
    pub fn at(a: f32) -> V2 {
        v2(a.cos(), a.sin())
    }
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }
}

/// What can be mixed.
pub trait Mix: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<f32, Output = Self> {}
impl<T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>> Mix for T {}
pub fn lerp<T: Mix>(a: T, b: T, k: f32) -> T {
    a + (b - a) * k
}
pub fn sq(x: f32) -> f32 {
    x * x
}
/// Smoothly from 0 at a to 1 at b; b may be the smaller one.
pub fn ss(a: f32, b: f32, x: f32) -> f32 {
    let p = sat((x - a) / (b - a));
    p * p * (3.0 - 2.0 * p)
}
/// How far x is from a to b, evenly.
pub fn way(a: f32, b: f32, x: f32) -> f32 {
    sat((x - a) / (b - a))
}
/// Goes up at a, stays, and comes down at b.
pub fn during(x: f32, a: f32, b: f32, w: f32) -> f32 {
    ss(a, a + w, x) * (1.0 - ss(b - w, b, x))
}
pub fn on(b: bool) -> f32 {
    b as i32 as f32
}

/// Chance that is always the same.
pub fn h11(p: f32) -> f32 {
    let mut p = frac(p * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    frac(p)
}
pub fn h21(p: V2) -> f32 {
    let (x, y, z) = (frac(p.x * 0.1031), frac(p.y * 0.1031), frac(p.x * 0.1031));
    let d = x * (y + 33.33) + y * (z + 33.33) + z * (x + 33.33);
    frac((x + d + y + d) * (z + d))
}
pub fn h22(p: V2) -> V2 {
    let (x, y, z) = (frac(p.x * 0.1031), frac(p.y * 0.1030), frac(p.x * 0.0973));
    let d = x * (y + 33.33) + y * (z + 33.33) + z * (x + 33.33);
    let (x, y, z) = (x + d, y + d, z + d);
    v2(frac((x + y) * z), frac((x + z) * y))
}
pub fn n1(x: f32) -> f32 {
    let (i, f) = (x.floor(), frac(x));
    lerp(h11(i), h11(i + 1.0), f * f * (3.0 - 2.0 * f))
}

/// A colour as on the web, as the light it stands for.
pub const fn hex(c: u32) -> V3 {
    const fn part(c: u32) -> f32 {
        let v = (c & 255) as f32 / 255.0;
        v * v * (v * 0.305306 + 0.682171) + v * 0.012523
    }
    v3(part(c >> 16), part(c >> 8), part(c))
}
