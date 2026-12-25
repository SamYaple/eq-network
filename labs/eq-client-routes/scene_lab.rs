//! LOCAL ONLY: random scenes of floors, blocks, ramps, stairs, ladders, walls,
//! doors, lifts, pads, water and broken triangles.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use glam::Vec3;
use std::ops::Range;

/// The top and the four sides of a box.
pub fn block(low: Vec3, high: Vec3) -> Vec<Tri> {
    let ring = [
        Vec3::new(low.x, low.y, low.z),
        Vec3::new(high.x, low.y, low.z),
        Vec3::new(high.x, low.y, high.z),
        Vec3::new(low.x, low.y, high.z),
    ];
    let up = |at: Vec3| at.with_y(high.y);
    let mut faces = quad(up(ring[0]), up(ring[3]), up(ring[2]), up(ring[1])).to_vec();
    for side in 0..4 {
        let (a, b) = (ring[side], ring[(side + 1) % 4]);
        faces.extend(quad(a, up(a), up(b), b));
    }
    faces
}

pub type Tri = [[f32; 3]; 3];

pub struct Dice(pub u64);
impl Dice {
    pub fn new(seed: u64) -> Self {
        Self((seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03) | 1)
    }
    pub fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn unit(&mut self) -> f32 {
        (self.roll() >> 40) as f32 / (1_u64 << 24) as f32
    }
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
    pub fn below(&mut self, count: usize) -> usize {
        (self.roll() >> 33) as usize % count
    }
    pub fn one_in(&mut self, count: usize) -> bool {
        self.below(count) == 0
    }
    /// A place within the span, often on a round number.
    pub fn at(&mut self, low: f32, high: f32) -> f32 {
        let place = self.between(low, high);
        match self.below(5) {
            0 => place.round(),
            1 => (place / 4.0).round() * 4.0,
            2 => (place / 16.0).round() * 16.0,
            _ => place,
        }
    }
    pub fn spot(&mut self, reach: f32, low: f32, high: f32) -> Vec3 {
        Vec3::new(
            self.at(-reach, reach),
            self.at(low, high),
            self.at(-reach, reach),
        )
    }
}

pub fn quad(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> [Tri; 2] {
    [[a, b, c], [a, c, d]].map(|corners| corners.map(|at| at.to_array()))
}

/// A box with all its six sides, facing out.
pub fn solid(low: Vec3, high: Vec3) -> Vec<Tri> {
    let mut faces = block(low, high);
    let at = |x: f32, z: f32| Vec3::new(x, low.y, z);
    faces.extend(quad(
        at(low.x, low.z),
        at(high.x, low.z),
        at(high.x, high.z),
        at(low.x, high.z),
    ));
    faces
}

pub const REACH: f32 = 32.0;

pub struct Scene {
    pub ground: Vec<Tri>,
    pub ladders: Vec<Range<u32>>,
    pub water: Vec<(Vec3, Vec3, bool)>,
    pub doors: Vec<(u8, Vec<Tri>)>,
    pub lifts: Vec<(Vec3, Vec<Tri>, f32)>,
    pub pads: Vec<(Vec3, Vec3)>,
    pub shift: Vec3,
}

pub fn scene(dice: &mut Dice) -> Scene {
    let mut ground: Vec<Tri> = Vec::new();
    let mut heights = vec![0.0];
    match dice.below(5) {
        0 => {
            let at = |x: f32, z: f32| Vec3::new(x * REACH, 0.0, z * REACH);
            ground.extend(quad(
                at(-1.0, -1.0),
                at(-1.0, 1.0),
                at(1.0, 1.0),
                at(1.0, -1.0),
            ));
        }
        1 | 2 => {
            // A field of hills, some of its squares missing.
            let side = [4.0, 8.0, 16.0][dice.below(3)];
            let rough = dice.between(0.0, 14.0);
            let count = (2.0 * REACH / side) as usize;
            let mut level = vec![vec![0.0_f32; count + 1]; count + 1];
            for row in &mut level {
                for at in row {
                    *at = dice.at(-rough, rough);
                    if dice.one_in(6) {
                        *at = 0.0;
                    }
                }
            }
            let holes = 3 + dice.below(20);
            for i in 0..count {
                for j in 0..count {
                    if dice.one_in(holes) {
                        continue;
                    }
                    let at = |i: usize, j: usize| {
                        Vec3::new(
                            i as f32 * side - REACH,
                            level[i][j],
                            j as f32 * side - REACH,
                        )
                    };
                    ground.extend(quad(at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)));
                }
            }
        }
        3 => {
            // Platforms only.
            for _ in 0..3 + dice.below(8) {
                let low = dice.spot(REACH, -10.0, 20.0);
                let size = Vec3::new(dice.at(2.0, 24.0), dice.at(0.5, 6.0), dice.at(2.0, 24.0));
                heights.push(low.y + size.y);
                ground.extend(solid(low, low + size.max(Vec3::splat(0.01))));
            }
        }
        _ => {
            // Strips with gaps between them.
            let mut x = -REACH;
            while x < REACH {
                let wide = dice.at(2.0, 20.0).max(0.5);
                let y = if dice.one_in(3) {
                    dice.at(-6.0, 6.0)
                } else {
                    0.0
                };
                heights.push(y);
                let low = Vec3::new(x, y - 3.0, -REACH);
                ground.extend(solid(low, Vec3::new(x + wide, y, REACH)));
                x += wide + dice.at(0.0, 14.0).max(0.0);
            }
            if dice.one_in(2) {
                let at = |x: f32, z: f32| Vec3::new(x * REACH, -25.0, z * REACH);
                ground.extend(quad(
                    at(-1.0, -1.0),
                    at(-1.0, 1.0),
                    at(1.0, 1.0),
                    at(1.0, -1.0),
                ));
            }
        }
    }
    let mut ladders = Vec::new();
    let mut water = Vec::new();
    let mut doors = Vec::new();
    let mut lifts = Vec::new();
    let mut pads = Vec::new();
    for _ in 0..dice.below(16) {
        let level = heights[dice.below(heights.len())];
        match dice.below(15) {
            0..=2 => {
                let mut low = dice.spot(REACH, level - 1.0, level + 6.0);
                if dice.one_in(2) {
                    low.y = level;
                }
                let size = Vec3::new(dice.at(0.0, 14.0), dice.at(0.0, 14.0), dice.at(0.0, 14.0));
                heights.push(low.y + size.y);
                ground.extend(solid(low, low + size));
            }
            3 => {
                // A ramp.
                let from = dice.spot(REACH, level, level);
                let run = Vec3::new(dice.at(-20.0, 20.0), dice.at(-16.0, 16.0), 0.0);
                let wide = Vec3::Z * dice.at(1.0, 10.0);
                let (a, b) = if run.x > 0.0 {
                    (from, from + run)
                } else {
                    (from + run, from)
                };
                heights.push(level + run.y);
                ground.extend(quad(a, a + wide, b + wide, b));
            }
            4 => {
                // Stairs.
                let (rise, tread) = (dice.between(0.3, 4.0), dice.between(0.3, 5.0));
                let foot = dice.spot(REACH, level, level);
                let wide = dice.between(1.0, 10.0);
                for step in 0..2 + dice.below(10) {
                    let step = step as f32;
                    let low = foot + Vec3::new(step * tread, 0.0, 0.0);
                    ground.extend(solid(
                        low,
                        low + Vec3::new(tread, (step + 1.0) * rise, wide),
                    ));
                    heights.push(level + (step + 1.0) * rise);
                }
            }
            5 => {
                // Loose triangles, some of them flat, tiny or needles.
                for _ in 0..1 + dice.below(12) {
                    let a = dice.spot(REACH, level - 4.0, level + 8.0);
                    let small = [0.0, 0.001, 0.1, 1.0, 10.0, 40.0][dice.below(6)];
                    let mut b = a + dice.spot(1.0, -1.0, 1.0) * small;
                    let c = a + dice.spot(1.0, -1.0, 1.0) * small;
                    match dice.below(6) {
                        0 => b = a,
                        1 => b = a.lerp(c, dice.unit()),
                        2 => b = c + Vec3::splat(1e-4),
                        _ => (),
                    }
                    ground.push([a, b, c].map(|at| at.to_array()));
                }
            }
            6 => {
                // A ceiling.
                let low = dice.spot(REACH, level + 1.0, level + 9.0);
                let size = Vec3::new(dice.at(1.0, 30.0), 0.5, dice.at(1.0, 30.0));
                ground.extend(solid(low, low + size));
            }
            7 => {
                // A thin wall, with a doorway and perhaps a door.
                let x = dice.at(-REACH, REACH);
                let (gap, wide) = (dice.at(-REACH, REACH), dice.at(0.2, 8.0));
                let thick = dice.between(0.0, 1.0);
                let part = |from: f32, to: f32, ground: &mut Vec<Tri>| {
                    if to > from {
                        ground.extend(solid(
                            Vec3::new(x, level, from),
                            Vec3::new(x + thick, level + 12.0, to),
                        ));
                    }
                };
                part(-REACH, gap, &mut ground);
                part(gap + wide, REACH, &mut ground);
                if dice.one_in(2) {
                    let id = doors.len() as u8 + 1;
                    let leaf = solid(
                        Vec3::new(x, level, gap),
                        Vec3::new(x + thick.max(0.05), level + 10.0, gap + wide),
                    );
                    doors.push((id, leaf));
                }
            }
            8 | 9 => {
                // A ladder at a block's side.
                let foot = dice.spot(REACH, level, level);
                let high = dice.at(3.0, 40.0).max(0.5);
                let top = foot + Vec3::new(dice.at(3.0, 16.0), high, dice.at(3.0, 16.0));
                ground.extend(solid(foot, top));
                heights.push(level + high);
                let first = ground.len() as u32;
                let (out, wide) = (dice.between(0.05, 1.5), dice.between(0.5, 4.0));
                let rungs = dice.one_in(2);
                if rungs {
                    let mut y = foot.y;
                    while y < top.y + 1.0 {
                        let low = Vec3::new(foot.x - out, y, foot.z + 1.0);
                        ground.extend(solid(low, low + Vec3::new(out, 0.2, wide)));
                        y += dice.between(0.6, 2.5);
                    }
                } else {
                    let low = Vec3::new(foot.x - out, foot.y, foot.z + 1.0);
                    let over = dice.at(-2.0, 4.0);
                    ground.extend(solid(
                        low,
                        low + Vec3::new(out, (high + over).max(0.1), wide),
                    ));
                }
                ladders.push(first..ground.len() as u32);
            }
            10 | 11 => {
                let low = dice.spot(REACH, level - 20.0, level - 1.0);
                let size = Vec3::new(dice.at(4.0, 64.0), 0.0, dice.at(4.0, 64.0));
                let top = dice.at(low.y, level + 6.0);
                water.push((low, (low + size).with_y(top), dice.one_in(6)));
            }
            12 => {
                let deck = dice.spot(REACH, level, level);
                let wide = Vec3::new(dice.at(2.0, 14.0), 0.5, dice.at(2.0, 14.0));
                lifts.push((deck, solid(deck, deck + wide), dice.at(-30.0, 40.0)));
            }
            13 => pads.push((
                dice.spot(REACH, level, level),
                dice.spot(REACH, level, level + 6.0),
            )),
            _ => {
                // Triangles that are there twice, or turned round.
                for _ in 0..dice.below(6) {
                    if ground.is_empty() {
                        break;
                    }
                    let [a, b, c] = ground[dice.below(ground.len())];
                    ground.push(if dice.one_in(2) { [a, b, c] } else { [a, c, b] });
                }
            }
        }
    }
    let shift = match dice.below(6) {
        0 => dice.spot(8_000.0, -2_000.0, 2_000.0),
        1 => dice.spot(30_000.0, -10_000.0, 10_000.0),
        _ => Vec3::ZERO,
    };
    let moved = |triangles: &mut Vec<Tri>| {
        for triangle in triangles {
            *triangle = triangle.map(|at| (Vec3::from_array(at) + shift).to_array());
        }
    };
    moved(&mut ground);
    for (_, leaf) in &mut doors {
        moved(leaf);
    }
    for (at, deck, _) in &mut lifts {
        *at += shift;
        moved(deck);
    }
    for pad in &mut pads {
        *pad = (pad.0 + shift, pad.1 + shift);
    }
    for at in &mut water {
        at.0 += shift;
        at.1 += shift;
    }
    Scene {
        ground,
        ladders,
        water,
        doors,
        lifts,
        pads,
        shift,
    }
}
