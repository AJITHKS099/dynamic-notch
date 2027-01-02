//! The films that play on the closed notch. Each is a picture that the graphics chip works out for every pixel, moment by
//! moment: nothing in it is a file, and no part of its story comes twice. What is the same for the whole picture (the
//! camera, where everything is) is worked out here, once for each picture, and handed over as the numbers `K`.

mod figures;
mod party;
pub mod math;
use math::*;

/// How many numbers of four a film may hand over.
pub const KEPT: usize = 256;

/// What a film is told, and where its numbers go.
pub struct Stage<'a> {
    /// Seconds since it began. It goes on counting when the story starts over.
    pub t: f32,
    /// How far the picture reaches to either side, in heights: 1 on the small strip, nearly 3 on the whole notch.
    pub half: f32,
    /// The colours of the country, for its national day.
    pub flag: [V3; 3],
    pub k: &'a mut [[f32; 4]; KEPT],
}
impl Stage<'_> {
    pub fn put(&mut self, i: usize, v: impl Into<Four>) {
        self.k[i] = v.into().0;
    }
    /// Hands over many small things at `at`, sorted into 32 columns a quarter wide, so that a pixel looks only at those
    /// of its own: where each one is, how far it reaches, and its numbers. `table` takes 16 entries; at most `room` fit.
    pub fn sort(&mut self, table: usize, at: usize, room: usize, things: &[(V2, f32, Four)]) {
        let column = |x: f32| ((x + 4.0) * 4.0).clamp(0.0, 31.0) as usize;
        let seen: Vec<_> = things.iter().filter(|t| t.0.x.abs() < self.half + t.1 + 0.05).collect();
        let mut n = 0;
        for c in 0..32 {
            let from = n;
            for t in seen.iter().filter(|t| column(t.0.x - t.1) <= c && c <= column(t.0.x + t.1)) {
                #[cfg(any(test, debug_assertions))]
                assert!(n < room, "more things than there is room for");
                if n < room {
                    self.k[at + n] = t.2 .0;
                    n += 1;
                }
            }
            let v = &mut self.k[table + c / 2];
            (v[c % 2 * 2], v[c % 2 * 2 + 1]) = ((at + from) as f32, (at + n) as f32);
        }
    }
    /// The whole notch is the picture, and not a strip in its middle.
    pub fn wide(&self) -> bool {
        self.half > 1.3
    }
}
/// Four numbers, put together from what there is.
pub struct Four([f32; 4]);
impl From<(f32, f32, f32, f32)> for Four {
    fn from(v: (f32, f32, f32, f32)) -> Four {
        Four([v.0, v.1, v.2, v.3])
    }
}
impl From<(V2, V2)> for Four {
    fn from(v: (V2, V2)) -> Four {
        Four([v.0.x, v.0.y, v.1.x, v.1.y])
    }
}
impl From<(V2, f32, f32)> for Four {
    fn from(v: (V2, f32, f32)) -> Four {
        Four([v.0.x, v.0.y, v.1, v.2])
    }
}
impl From<(V3, f32)> for Four {
    fn from(v: (V3, f32)) -> Four {
        Four([v.0.x, v.0.y, v.0.z, v.1])
    }
}
impl From<V4> for Four {
    fn from(v: V4) -> Four {
        Four([v.x, v.y, v.z, v.w])
    }
}
impl From<V3> for Four {
    fn from(v: V3) -> Four {
        Four([v.x, v.y, v.z, 0.0])
    }
}

/// Where the camera is at a moment. The keys hold (second, x, y, how near as a power of two).
pub struct Cam {
    pub at: V2,
    pub near: f32,
}
pub fn shot(keys: &[V4], t: f32) -> Cam {
    let i = keys[1..keys.len() - 1].iter().rposition(|k| t >= k.x).map_or(0, |i| i + 1);
    let (a, b) = (keys[i], keys[i + 1]);
    let at = lerp(a, b, ss(a.x, b.x, t));
    Cam { at: v2(at.y, at.z), near: at.w }
}
impl Cam {
    /// Turns toward something else, as far as `much`.
    pub fn follow(&mut self, at: V2, near: f32, much: f32) {
        self.at = lerp(self.at, at, much);
        self.near = lerp(self.near, near, much);
    }
    /// For `LOOK(p)`: where it is, how near, and the width of a pixel is left to the shader. A hand holds it.
    pub fn held(&self, t: f32) -> (V2, f32, f32) {
        let near = self.near.exp2();
        (self.at + v2((t * 0.43).sin(), (t * 0.31 + 1.0).sin()) * 0.010 / near, near, 0.0)
    }
}

pub struct Film {
    pub name: &'static str,
    /// Its shader, packed. A film with `PARTS` has one for each place it plays at, one after the other; `cast` then says
    /// where it is in the second number of the first four.
    pub pack: &'static [u8],
    /// How many seconds its story takes.
    pub round: f32,
    /// A good moment to stand still at.
    pub still: f32,
    /// Much moves in it, so it gets more pictures a second.
    pub quick: bool,
    pub cast: fn(&mut Stage),
}
macro_rules! films {
    ($($name:ident $round:literal $still:literal $quick:literal,)*) => {
        $(mod $name;)*
        pub static FILMS: [Film; [$($round),*].len()] = [$(Film { name: stringify!($name), pack: include_bytes!(concat!(stringify!($name), ".cso.z")), round: $round, still: $still, quick: $quick, cast: $name::cast }),*];
    };
}
films![
    vishu 150.0 68.0 true,
    onam 150.0 27.0 true,
    candles 150.0 66.0 false,
    clover 150.0 56.0 true,
    leaves 150.0 16.0 false,
    banners 150.0 52.0 true,
    confetti 150.0 54.0 true,
    water 150.0 50.0 true,
    blossom 150.0 30.0 false,
    pumpkins 150.0 34.0 true,
    eggs 150.0 62.0 false,
    crescent 150.0 60.0 false,
    lanterns 150.0 44.0 true,
    diwali 150.0 130.0 true,
    holi 150.0 66.0 true,
    hearts 150.0 40.0 false,
    colours 150.0 32.0 false,
    kites 150.0 41.0 false,
    fireworks 150.0 38.0 true,
    snow 150.0 42.0 false,
    boxing 150.0 52.75 true,
    tennis 150.0 45.5 true,
    racers 150.0 60.0 true,
    football 150.0 90.6 true,
    sabers 150.0 28.3 true,
    ninjas 150.0 47.0 true,
    curses 150.0 64.0 true,
    duel 150.0 29.5 true,
    plane 7200.0 5.2 false,
    clockwork 150.0 9.0 true,
    jellyfish 150.0 9.0 false,
    aurora 150.0 33.0 false,
    lighthouse 150.0 27.0 false,
    planets 165.0 45.0 false,
    balloons 150.0 46.0 false,
    blackhole 150.0 39.0 false,
    rocket 150.0 76.0 true,
    fish 150.0 78.0 true,
    campfire 150.0 29.0 true,
    seasons 150.0 77.0 false,
    origami 150.0 15.0 false,
    butterfly 150.0 95.0 true,
    heartbeat 150.0 9.0 true,
    race 150.0 27.0 true,
    hokusai 150.0 27.5 false,
    train 167.741_94 24.0 true,
    tire 150.0 9.0 true,
    whale 150.0 21.0 false,
    window 150.0 90.0 false,
    koi 150.0 15.0 false,
    dragon 150.0 20.0 true,
    ball 135.0 21.0 true,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every film over its whole story, on the small strip and on notches of several lengths: all that is in it has to fit,
    /// and to be a number.
    #[test]
    fn every_story_fits() {
        let mut k = Box::new([[0.0; 4]; KEPT]);
        for f in &FILMS {
            for half in [1.0, 1.86, 2.84, 4.3] {
                for i in 0..500 {
                    let t = f.round * (i as f32 + 0.37) / 500.0;
                    (f.cast)(&mut Stage { t, half, flag: Default::default(), k: &mut k });
                    assert!(k.iter().flatten().all(|v| v.is_finite()), "{} at {t} s, {half} wide", f.name);
                }
            }
        }
    }
}
