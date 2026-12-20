//! Put a picture an image model redrew back in register with the picture it was given.
//!
//! An edit model draws the whole picture again, and what it was not asked to change comes back a
//! few pixels off: moved, and stretched a little, by another amount for every seed. [`measure`]
//! finds that from the edges both pictures share, and [`undo`] takes it out.

use crate::par;

/// A tile's edge, in pixels of the level it is compared at.
const TILE: usize = 64;
/// About how many tiles are compared, at most, and how far apart they are at least.
const TILES: usize = 1200;
const MIN_STEP: usize = 24;
/// How far a tile is looked for at the coarsest level (a quarter of the size), and how far its
/// place is corrected at each finer one.
const REACH: i32 = 6;
const REFINE: i32 = 3;
/// How alike (correlation of their edges) a tile must be in both pictures to count.
const ALIKE: f32 = 0.6;
/// The least spread of a tile's edge strength (0..=255 a pixel): a flat tile has no place.
const TEXTURE: f32 = 1.0;
/// How sharply a tile's likeness must fall off around its place, in its least sharp direction: a
/// single straight edge can slide along itself.
const PINNED: f32 = 0.004;
/// Fewer tiles that agree than this, or less than this share of those found, say nothing.
const MIN_TILES: usize = 8;
const AGREE: f32 = 0.5;
/// How near (pixels) a tile must be to where the whole picture's drift puts it to agree with it.
const NEAR: f32 = 3.0;
/// A stretch is measured from this many tiles at least, this far apart (pixels); from fewer, or
/// closer together, only the move is.
const STRETCH_TILES: usize = 16;
const STRETCH_SPAN: f32 = 256.0;
/// Drift is slight. Past these (pixels, and a share of the size) the picture was changed so.
const MAX_MOVE: f32 = 24.0;
const MAX_STRETCH: f32 = 0.02;
/// Less than this (pixels) is not worth resampling the picture for.
const MIN_MOVE: f32 = 0.2;
/// Past a megapixel or two a drift also bends. What the tiles around a place say beyond the
/// move and the stretch is kept at this many places along each side, from the tiles within about
/// this share of the picture's longer side; `STEADY` tiles' worth of doubt keeps it small where
/// few are.
const BENDS: usize = 17;
const AROUND: f32 = 0.05;
const STEADY: f32 = 2.0;

/// Where the redrawn picture has what the given one has at a point: `offset`, plus `stretch`
/// times the point's distance from the middle, further along (x, y; pixels), and a little more
/// or less from place to place.
#[derive(Clone, Debug, PartialEq)]
pub struct Drift {
    pub offset: (f32, f32),
    pub stretch: (f32, f32),
    middle: (f32, f32),
    /// The rest, at [`BENDS`] × [`BENDS`] places evenly from corner to corner, by rows.
    bend: Vec<(f32, f32)>,
}

impl Drift {
    /// How far off what belongs at (`x`, `y`) is.
    pub fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let (bx, by) = self.bend_at(x, y);
        (self.offset.0 + self.stretch.0 * (x - self.middle.0) + bx, self.offset.1 + self.stretch.1 * (y - self.middle.1) + by)
    }

    /// The bend at (`x`, `y`): between the four places around it.
    fn bend_at(&self, x: f32, y: f32) -> (f32, f32) {
        let along = |v: f32, middle: f32| {
            let t = (v / (2.0 * middle).max(1.0)).clamp(0.0, 1.0) * (BENDS - 1) as f32;
            let i = (t as usize).min(BENDS - 2);
            (i, t - i as f32)
        };
        let ((i, u), (j, v)) = (along(x, self.middle.0), along(y, self.middle.1));
        let node = |i: usize, j: usize| self.bend.get(j * BENDS + i).copied().unwrap_or_default();
        let mix = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        mix(mix(node(i, j), node(i + 1, j), u), mix(node(i, j + 1), node(i + 1, j + 1), u), v)
    }

    /// The furthest off anything in the picture is, along either axis.
    pub fn largest(&self) -> f32 {
        let axis = |offset: f32, stretch: f32, middle: f32| offset.abs() + (stretch * middle).abs();
        let bend = self.bend.iter().fold(0.0f32, |m, b| m.max(b.0.abs()).max(b.1.abs()));
        bend + axis(self.offset.0, self.stretch.0, self.middle.0).max(axis(self.offset.1, self.stretch.1, self.middle.1))
    }
}

/// One channel of a picture.
struct Plane {
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Plane {
    /// The lightness of RGBA pixels, over white (0..=255).
    fn lightness(rgba: &[u8], w: usize, h: usize) -> Self {
        let v = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[r, g, b, a]| {
                let a = f32::from(a) / 255.0;
                (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)) * a + 255.0 * (1.0 - a)
            })
            .collect();
        Self { w, h, v }
    }

    /// Half the size, each pixel the mean of four.
    fn halved(&self) -> Self {
        let (w, h) = (self.w / 2, self.h / 2);
        let mut v = vec![0.0; w * h];
        par::chunks_mut(&mut v, w, true, |y, row| {
            let (a, b) = (&self.v[2 * y * self.w..][..self.w], &self.v[(2 * y + 1) * self.w..][..self.w]);
            for (x, out) in row.iter_mut().enumerate() {
                *out = (a[2 * x] + a[2 * x + 1] + b[2 * x] + b[2 * x + 1]) / 4.0;
            }
        });
        Self { w, h, v }
    }

    /// How strong the edge at each pixel is, whichever way it goes and whatever its colours: a
    /// thing painted another colour keeps its edges.
    fn edges(&self) -> Self {
        let (w, h) = (self.w, self.h);
        let mut v = vec![0.0; w * h];
        par::chunks_mut(&mut v, w, true, |y, row| {
            if y == 0 || y + 1 >= h {
                return;
            }
            let line = |y: usize| &self.v[y * w..][..w];
            let (a, b, c) = (line(y - 1), line(y), line(y + 1));
            for x in 1..w.saturating_sub(1) {
                let dx = (a[x + 1] - a[x - 1]) + 2.0 * (b[x + 1] - b[x - 1]) + (c[x + 1] - c[x - 1]);
                let dy = (c[x - 1] - a[x - 1]) + 2.0 * (c[x] - a[x]) + (c[x + 1] - a[x + 1]);
                row[x] = dx.hypot(dy) / 8.0;
            }
        });
        Self { w, h, v }
    }
}

/// How alike (-1..=1) the tile of `a` at (`x`, `y`) and the one of `b` moved by (`dx`, `dy`) are.
/// `None` where either is flat or not all in its picture.
fn likeness(a: &Plane, b: &Plane, (x, y): (i32, i32), (dx, dy): (i32, i32)) -> Option<f32> {
    let start = |p: &Plane, x: i32, y: i32| {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x + TILE <= p.w && y + TILE <= p.h).then_some(y * p.w + x)
    };
    let (ia, ib) = (start(a, x, y)?, start(b, x + dx, y + dy)?);
    let (mut sa, mut sb, mut saa, mut sbb, mut sab) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for row in 0..TILE {
        let (ra, rb) = (&a.v[ia + row * a.w..][..TILE], &b.v[ib + row * b.w..][..TILE]);
        // Eight sums side by side, so the compiler can vectorise them.
        let mut s = [[0.0f32; 8]; 5];
        for (pa, pb) in ra.as_chunks::<8>().0.iter().zip(rb.as_chunks::<8>().0) {
            for i in 0..8 {
                s[0][i] += pa[i];
                s[1][i] += pb[i];
                s[2][i] += pa[i] * pa[i];
                s[3][i] += pb[i] * pb[i];
                s[4][i] += pa[i] * pb[i];
            }
        }
        let [ta, tb, taa, tbb, tab] = s.map(|s| s.iter().sum::<f32>());
        (sa, sb, saa, sbb, sab) = (sa + ta, sb + tb, saa + taa, sbb + tbb, sab + tab);
    }
    let n = (TILE * TILE) as f32;
    let (va, vb) = (saa - sa * sa / n, sbb - sb * sb / n);
    let flat = TEXTURE * TEXTURE * n;
    (va > flat && vb > flat).then(|| (sab - sa * sb / n) / (va * vb).sqrt())
}

/// The whole-pixel move within `reach` of `from` at which the tile is most alike, when that is
/// not at the rim of what was looked at (its place may be further out).
fn best_move(a: &Plane, b: &Plane, at: (i32, i32), from: (i32, i32), reach: i32) -> Option<(i32, i32)> {
    let mut best: Option<((i32, i32), f32)> = None;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let Some(v) = likeness(a, b, at, (from.0 + dx, from.1 + dy)) else { continue };
            if best.is_none_or(|(_, seen)| v > seen) {
                best = Some(((dx, dy), v));
            }
        }
    }
    let ((dx, dy), _) = best?;
    (dx.abs() < reach && dy.abs() < reach).then_some((from.0 + dx, from.1 + dy))
}

/// Where the tile whose middle is at (`cx`, `cy`) went, to a fraction of a pixel. `levels` hold
/// both pictures' edges, the full size first and each next at half of it.
fn find(levels: &[(Plane, Plane)], (cx, cy): (f32, f32)) -> Option<(f32, f32)> {
    let mut moved = (0, 0);
    for (i, (a, b)) in levels.iter().enumerate().rev() {
        let scale = (1u32 << i) as f32;
        // A tile near the picture's edge is compared as near to it as it fits.
        let start = |c: f32, edge: usize| ((c / scale).round() as i32 - TILE as i32 / 2).clamp(0, (edge.max(TILE) - TILE) as i32);
        let at = (start(cx, a.w), start(cy, a.h));
        let reach = if i + 1 == levels.len() { REACH } else { REFINE };
        match best_move(a, b, at, moved, reach) {
            Some(found) => moved = found,
            // Nothing to go by at a coarse level: the finer one looks around where it was.
            None if i > 0 => {}
            None => return None,
        }
        if i > 0 {
            moved = (moved.0 * 2, moved.1 * 2);
            continue;
        }
        // The top of the curved surface through the likenesses around the best one.
        let v = |dx: i32, dy: i32| likeness(a, b, at, (moved.0 + dx, moved.1 + dy));
        let m = v(0, 0).filter(|m| *m >= ALIKE)?;
        let (l, r, u, d) = (v(-1, 0)?, v(1, 0)?, v(0, -1)?, v(0, 1)?);
        let (xx, yy) = (2.0 * m - l - r, 2.0 * m - u - d);
        let xy = (v(1, -1)? + v(-1, 1)? - v(1, 1)? - v(-1, -1)?) / 4.0;
        let least = (xx + yy) / 2.0 - ((xx - yy) / 2.0).hypot(xy);
        if least < PINNED {
            return None;
        }
        let (gx, gy) = ((r - l) / 2.0, (d - u) / 2.0);
        let det = xx * yy - xy * xy;
        let (fx, fy) = ((yy * gx - xy * gy) / det, (xx * gy - xy * gx) / det);
        return (fx.abs() <= 1.0 && fy.abs() <= 1.0).then_some((moved.0 as f32 + fx, moved.1 as f32 + fy));
    }
    None
}

fn median(v: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = v.collect();
    let mid = v.len() / 2;
    if v.is_empty() { 0.0 } else { *v.select_nth_unstable_by(mid, f32::total_cmp).1 }
}

/// `moved` along one axis as an offset and a stretch by how far from the middle (`from`) it was,
/// leaving out the tiles that went their own way.
fn fit(from: &[f32], moved: &[f32]) -> (f32, f32) {
    let (mut offset, mut stretch) = (median(moved.iter().copied()), 0.0);
    for _ in 0..8 {
        let off: Vec<f32> = from.iter().zip(moved).map(|(x, d)| (d - offset - stretch * x).abs()).collect();
        let limit = (2.5 * median(off.iter().copied())).clamp(0.4, NEAR);
        let agree: Vec<bool> = off.iter().map(|e| *e <= limit).collect();
        let (mut n, mut sx, mut sd) = (0.0f32, 0.0f32, 0.0f32);
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for ((x, d), _) in from.iter().zip(moved).zip(&agree).filter(|(_, a)| **a) {
            (n, sx, sd) = (n + 1.0, sx + x, sd + d);
            (low, high) = (low.min(*x), high.max(*x));
        }
        if n < 1.0 {
            break;
        }
        let (mx, md) = (sx / n, sd / n);
        let (mut xx, mut xd) = (0.0f32, 0.0f32);
        for ((x, d), _) in from.iter().zip(moved).zip(&agree).filter(|(_, a)| **a) {
            xx += (x - mx) * (x - mx);
            xd += (x - mx) * (d - md);
        }
        stretch = if n >= STRETCH_TILES as f32 && high - low >= STRETCH_SPAN && xx > 0.0 { xd / xx } else { 0.0 };
        offset = md - stretch * mx;
    }
    (offset, stretch)
}

/// What the tiles of `rest` (where they are from the middle, and how far each is from where the
/// whole drift puts it) say around each place of [`Drift::bend`].
fn bends(rest: &[[f32; 4]], middle: (f32, f32)) -> Vec<(f32, f32)> {
    let around = 2.0 * middle.0.max(middle.1) * AROUND;
    par::map(BENDS * BENDS, true, |i| {
        let place = |i: usize, middle: f32| (2.0 * i as f32 / (BENDS - 1) as f32 - 1.0) * middle;
        let (x, y) = (place(i % BENDS, middle.0), place(i / BENDS, middle.1));
        let near: Vec<(f32, &[f32; 4])> =
            rest.iter().map(|r| ((-((r[0] - x).powi(2) + (r[1] - y).powi(2)) / (2.0 * around * around)).exp(), r)).filter(|(k, _)| *k > 0.01).collect();
        let (mut bx, mut by) = (0.0, 0.0);
        // From the tiles near what the others say, so one that went its own way doesn't pull it.
        for pass in 0..4 {
            let limit = if pass == 0 { NEAR } else { NEAR / 2.0 };
            let (mut n, mut sx, mut sy) = (STEADY, 0.0, 0.0);
            for (k, r) in near.iter().filter(|(_, r)| (r[2] - bx).hypot(r[3] - by) <= limit) {
                (n, sx, sy) = (n + k, sx + k * r[2], sy + k * r[3]);
            }
            (bx, by) = (sx / n, sy / n);
        }
        (bx, by)
    })
}

/// How far `result` drifted from `source`: RGBA pictures, both `width` × `height`. `painted`
/// (0..=1 a pixel) is where the model painted, when that is not everywhere: only what is wholly
/// inside counts, as the rest came back as it was. `None` when too little of the picture is
/// still there to tell, when what is doesn't agree, or when it is in place.
pub fn measure(source: &[u8], result: &[u8], width: u32, height: u32, painted: Option<&[f32]>) -> Option<Drift> {
    let (w, h) = (width as usize, height as usize);
    let pixels = w.checked_mul(h)?;
    if w < TILE || h < TILE || source.len() != pixels.checked_mul(4)? || result.len() != source.len() || painted.is_some_and(|p| p.len() != pixels) {
        return None;
    }
    let mut light = (Plane::lightness(source, w, h), Plane::lightness(result, w, h));
    let mut levels = vec![(light.0.edges(), light.1.edges())];
    while levels.len() < 3 && light.0.w.min(light.0.h) >= 2 * TILE {
        light = (light.0.halved(), light.1.halved());
        levels.push((light.0.edges(), light.1.edges()));
    }
    // Every eighth pixel tells whether a tile is all painted; its last row and column too.
    let whole = |x: usize, y: usize| {
        let steps = || (0..TILE).step_by(8).chain([TILE - 1]);
        painted.is_none_or(|p| steps().all(|dy| steps().all(|dx| p[(y + dy) * w + x + dx] >= 0.98)))
    };
    let area = painted.map_or(pixels, |p| p.iter().filter(|v| **v >= 0.98).count());
    let step = ((area as f64 / TILES as f64).sqrt() as usize).max(MIN_STEP);
    let tiles: Vec<(usize, usize)> =
        (0..=h - TILE).step_by(step).flat_map(|y| (0..=w - TILE).step_by(step).map(move |x| (x, y))).filter(|t| whole(t.0, t.1)).collect();
    let half = TILE as f32 / 2.0;
    let middle = (w as f32 / 2.0, h as f32 / 2.0);
    let found: Vec<[f32; 4]> = par::map(tiles.len(), true, |i| {
        let (x, y) = (tiles[i].0 as f32 + half, tiles[i].1 as f32 + half);
        find(&levels, (x, y)).map(|(dx, dy)| [x - middle.0, y - middle.1, dx, dy])
    })
    .into_iter()
    .flatten()
    .collect();
    if found.len() < MIN_TILES {
        return None;
    }
    let column = |i: usize| found.iter().map(|f| f[i]).collect::<Vec<f32>>();
    let (dx, sx) = fit(&column(0), &column(2));
    let (dy, sy) = fit(&column(1), &column(3));
    let rest: Vec<[f32; 4]> = found.iter().map(|[x, y, mx, my]| [*x, *y, mx - dx - sx * x, my - dy - sy * y]).collect();
    let agree = rest.iter().filter(|r| r[2].hypot(r[3]) <= NEAR).count();
    let drift = Drift { offset: (dx, dy), stretch: (sx, sy), middle, bend: bends(&rest, middle) };
    let slight = dx.abs().max(dy.abs()) <= MAX_MOVE && sx.abs().max(sy.abs()) <= MAX_STRETCH;
    (slight && agree >= MIN_TILES && agree as f32 >= AGREE * found.len() as f32 && drift.largest() >= MIN_MOVE).then_some(drift)
}

/// The Lanczos filter's weights for the six pixels around a point `t` (0..1) past the third.
fn lanczos(t: f32) -> [f32; 6] {
    use std::f32::consts::PI;
    let mut w = [0.0; 6];
    for (i, w) in w.iter_mut().enumerate() {
        let x = (i as f32 - 2.0 - t) * PI;
        *w = if x.abs() < 1e-4 { 1.0 } else { 3.0 * x.sin() * (x / 3.0).sin() / (x * x) };
    }
    let sum: f32 = w.iter().sum();
    w.map(|v| v / sum)
}

/// `result` (RGBA, `width` × `height`) with `drift` taken out. Where nothing was `painted` it
/// stays as it is, and in between it is moved in part. So it is at the picture's edges: nothing
/// was drawn beyond them to move in.
pub fn undo(result: &[u8], width: u32, height: u32, drift: &Drift, painted: Option<&[f32]>) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = result.to_vec();
    if w == 0 || h == 0 || Some(result.len()) != w.checked_mul(h).and_then(|n| n.checked_mul(4)) || painted.is_some_and(|p| p.len() != w * h) {
        return out;
    }
    let src = result.as_chunks::<4>().0;
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let rim = 4.0 * drift.largest() + 8.0;
    par::chunks_mut(&mut out, w * 4, true, |y, row| {
        for (x, px) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let edge = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32;
            let share = ease((edge / rim).min(1.0)) * painted.map_or(1.0, |p| p[y * w + x].clamp(0.0, 1.0));
            let (dx, dy) = drift.at(x as f32 + 0.5, y as f32 + 0.5);
            let (dx, dy) = (dx * share, dy * share);
            if dx.abs().max(dy.abs()) < 0.01 {
                continue;
            }
            let (fx, fy) = (x as f32 + dx, y as f32 + dy);
            let (wx, wy) = (lanczos(fx - fx.floor()), lanczos(fy - fy.floor()));
            let within = |at: f32, i: usize, edge: usize| (at.floor() as i64 + i as i64 - 2).clamp(0, edge as i64 - 1) as usize;
            let columns: [usize; 6] = std::array::from_fn(|i| within(fx, i, w));
            let mut sum = [0.0f32; 4];
            for (j, wy) in wy.iter().enumerate() {
                let line = &src[within(fy, j, h) * w..][..w];
                for (column, wx) in columns.iter().zip(&wx) {
                    let [r, g, b, a] = line[*column].map(f32::from);
                    // Colours count by their opacity: none bleeds out of what is transparent.
                    let k = wx * wy * a / 255.0;
                    for (s, v) in sum.iter_mut().zip([r * k, g * k, b * k, 255.0 * k]) {
                        *s += v;
                    }
                }
            }
            let alpha = sum[3] / 255.0;
            if alpha > 1e-3 {
                let [r, g, b, a] = sum;
                *px = [r / alpha, g / alpha, b / alpha, a].map(|v| v.round().clamp(0.0, 255.0) as u8);
            } else {
                px[3] = 0;
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (u32, u32) = (640, 448);

    /// A busy picture, as lightness at a point: blocks of many sizes with slanted sides.
    fn scene(x: f32, y: f32) -> f32 {
        let block = |x: f32, y: f32, size: f32, salt: f32| {
            let (i, j) = ((x / size).floor(), (y / size).floor());
            ((i * 12.9898 + j * 78.233 + salt).sin() * 43_758.547).rem_euclid(1.0)
        };
        let (u, v) = (x * 0.94 + y * 0.34, y * 0.94 - x * 0.34);
        0.5 * block(u, v, 37.0, 1.0) + 0.3 * block(x, y, 23.0, 2.0) + 0.2 * block(v, u, 61.0, 3.0)
    }

    /// The scene in `colour`, each point taken from where `from` says, smoothed over a pixel.
    fn picture(colour: [f32; 3], from: impl Fn(f32, f32) -> (f32, f32)) -> Vec<u8> {
        let (w, h) = SIZE;
        let mut out = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let mut v = 0.0;
                for i in 0..16 {
                    let (fx, fy) = from(x as f32 + (i % 4) as f32 / 4.0 + 0.125, y as f32 + (i / 4) as f32 / 4.0 + 0.125);
                    v += scene(fx, fy) / 16.0;
                }
                out.extend(colour.map(|c| (v * c) as u8));
                out.push(255);
            }
        }
        out
    }

    fn given() -> Vec<u8> {
        picture([255.0; 3], |x, y| (x, y))
    }

    /// The scene drifted and recoloured, as an edit returns it.
    fn drifted() -> Vec<u8> {
        picture([90.0, 140.0, 250.0], |x, y| (320.0 + (x - 320.0 - 3.4) / 1.004, 224.0 + (y - 224.0 + 1.7) / 0.997))
    }

    #[test]
    fn a_drift_is_measured_and_undone_under_a_change_of_colour() {
        let (w, h) = SIZE;
        let (source, result) = (given(), drifted());
        let drift = measure(&source, &result, w, h, None).unwrap();
        let ((dx, dy), (sx, sy)) = (drift.offset, drift.stretch);
        assert!((dx - 3.4).abs() < 0.15 && (dy + 1.7).abs() < 0.15, "{drift:?}");
        assert!((sx - 0.004).abs() < 0.001 && (sy + 0.003).abs() < 0.001, "{drift:?}");
        let fixed = undo(&result, w, h, &drift, None);
        let left = measure(&source, &fixed, w, h, None).map_or(0.0, |d| d.largest());
        assert!(left < drift.largest() / 8.0, "{left} left of {}", drift.largest());
    }

    #[test]
    fn something_taken_out_does_not_count() {
        let (w, h) = SIZE;
        let mut result = drifted();
        for y in 60..330usize {
            for px in result[(y * w as usize + 80) * 4..][..260 * 4].as_chunks_mut::<4>().0 {
                *px = [40, 90, 60, 255];
            }
        }
        let drift = measure(&given(), &result, w, h, None).unwrap();
        assert!((drift.offset.0 - 3.4).abs() < 0.2 && (drift.offset.1 + 1.7).abs() < 0.2, "{drift:?}");
    }

    #[test]
    fn a_picture_in_place_or_another_picture_is_left_alone() {
        let (w, h) = SIZE;
        assert_eq!(measure(&given(), &given(), w, h, None), None);
        let other = picture([255.0; 3], |x, y| (x + 9_000.0, y * 1.31 + 5_000.0));
        assert_eq!(measure(&given(), &other, w, h, None), None);
        let flat = [120u8, 130, 140, 255].repeat((w * h) as usize);
        assert_eq!(measure(&given(), &flat, w, h, None), None);
    }

    #[test]
    fn a_masked_drift_is_undone_inside_the_mask_alone() {
        let (w, h) = SIZE;
        let (source, moved) = (given(), drifted());
        let inside = |i: usize| (120..520).contains(&(i % w as usize)) && (70..380).contains(&(i / w as usize));
        let painted: Vec<f32> = (0..(w * h) as usize).map(|i| f32::from(u8::from(inside(i)))).collect();
        let mut result = source.clone();
        for (i, px) in result.as_chunks_mut::<4>().0.iter_mut().enumerate().filter(|(i, _)| inside(*i)) {
            px.copy_from_slice(&moved[i * 4..][..4]);
        }
        let drift = measure(&source, &result, w, h, Some(&painted)).unwrap();
        assert!((drift.offset.0 - 3.4).abs() < 0.3 && (drift.offset.1 + 1.7).abs() < 0.3, "{drift:?}");
        let fixed = undo(&result, w, h, &drift, Some(&painted));
        assert!(fixed.as_chunks::<4>().0.iter().zip(source.as_chunks::<4>().0).enumerate().all(|(i, (f, s))| inside(i) || f == s));
        assert_ne!(fixed, result);
    }

    #[test]
    fn odd_sizes_are_no_drift() {
        for (w, h) in [(0, 0), (1, 1), (63, 900), (64, 64), (65, 130)] {
            let px = [9u8, 8, 7, 255].repeat((w * h) as usize);
            assert_eq!(measure(&px, &px, w, h, None), None);
            let drift = Drift { offset: (5.0, -40.0), stretch: (0.02, f32::NAN), middle: (0.0, 0.0), bend: Vec::new() };
            assert_eq!(undo(&px, w, h, &drift, None).len(), px.len());
        }
        // Buffers that are not the size they are said to be.
        assert_eq!(measure(&[0; 8], &[0; 8], 640, 480, None), None);
        assert_eq!(measure(&[0; 8], &[0; 8], u32::MAX, u32::MAX, None), None);
    }
}
