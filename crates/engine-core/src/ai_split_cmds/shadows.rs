//! Cast shadows the model left behind. Nano Banana 3 is asked for each object's shadow on the
//! object's own layer, and sometimes draws it there; on other pictures (a live split of a
//! breakfast table, 2026-12-11) it cuts the objects out hard and paints the shadows out of its
//! background. The layer's own pixels still have them: near an object, where the picture is darker
//! than the model's background and the model's is not darker there too, that darkness is the
//! object's shadow. It goes on the object's layer, as black at that strength, and comes out of the
//! background's pixels, so the group still looks as the layer did and the shadow moves with its
//! object.
//!
//! Shadows are soft, so they are found on a grid of cells a few pixels across, where the tiles,
//! grain and texture the model draws a little differently average out.

use super::{CLEAR, blur_lines, filled, smoothstep};

/// The grid is at most this many cells along the long side.
const CELLS: usize = 1024;
/// How far a shadow can reach from its object: a share of the short side.
const REACH: f32 = 0.08;
/// The blur (a share of the short side) over which the picture's and the model's brightness
/// are compared, so their textures average out.
const COMPARE: f32 = 0.006;
/// Darkening up to about this much is taken as the two pictures' noise, not a shadow; past
/// twice it, it counts in full.
const NOISE: f32 = 0.04;
/// A shadow is at most this dark.
const DARKEST: f32 = 0.85;
/// A layer whose soft pixels (neither clear nor solid) are at least this share of its solid ones
/// has its shadow from the model already.
const OWN_SHADOW: f32 = 0.08;

/// What one object's layer, as the model drew it, says about shadows.
pub(super) struct Object {
    /// Its alpha, a mean for each cell.
    cover: Vec<f32>,
    /// The model drew its shadow on its layer.
    own_shadow: bool,
}

/// The grid the shadows are found on, over a `w`×`h` layer.
#[derive(Clone, Copy)]
pub(super) struct Grid {
    cell: usize,
    w: usize,
    gw: usize,
    gh: usize,
}

impl Grid {
    pub(super) fn new((w, h): (usize, usize)) -> Self {
        let cell = w.max(h).div_ceil(CELLS).max(1);
        Self { cell, w, gw: w.div_ceil(cell), gh: h.div_ceil(cell) }
    }

    fn of(&self, i: usize) -> usize {
        (i / self.w / self.cell) * self.gw + (i % self.w) / self.cell
    }

    /// `r`, a share of the short side, in cells (at least one).
    fn cells(&self, share: f32) -> usize {
        ((self.gw.min(self.gh) as f32 * share).round() as usize).max(1)
    }
}

/// A box blur run twice each way: close to a Gaussian.
fn soft(v: &mut [f32], g: &Grid, r: usize) {
    for _ in 0..2 {
        blur_lines(v, (g.gw, g.gh), r, true);
        blur_lines(v, (g.gw, g.gh), r, false);
    }
}

fn luma(p: &[f32; 4]) -> f32 {
    0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
}

/// An object's layer as the model drew it (`drawn`, straight RGBA).
pub(super) fn object(g: &Grid, drawn: &[[f32; 4]]) -> Object {
    let mut cover = vec![0.0f32; g.gw * g.gh];
    let (mut soft_px, mut solid) = (0usize, 0usize);
    for (i, p) in drawn.iter().enumerate() {
        cover[g.of(i)] += p[3];
        match p[3] {
            a if a >= 0.9 => solid += 1,
            a if a > 0.05 => soft_px += 1,
            _ => {}
        }
    }
    let per = (g.cell * g.cell) as f32;
    cover.iter_mut().for_each(|c| *c /= per);
    Object { cover, own_shadow: solid > 0 && soft_px as f32 >= OWN_SHADOW * solid as f32 }
}

/// The shadows found, on the grid: how dark, and each object's share of that (smoothly, so two
/// objects' shadows meet without a seam), `None` for an object that has its own.
pub(super) struct Shadows {
    g: Grid,
    alpha: Vec<f32>,
    shares: Vec<Option<Vec<f32>>>,
}

impl Shadows {
    fn sample(&self, v: &[f32], i: usize) -> f32 {
        let g = &self.g;
        let (x, y) = (i % g.w, i / g.w);
        scalar(v, g, (x as f32 + 0.5) / g.cell as f32 - 0.5, (y as f32 + 0.5) / g.cell as f32 - 0.5)
    }

    /// How dark object `k`'s shadow is at the layer's pixel `i` (0 for none).
    pub(super) fn of(&self, i: usize, k: usize) -> f32 {
        match self.shares.get(k) {
            Some(Some(share)) => (self.sample(&self.alpha, i) * self.sample(share, i)).clamp(0.0, DARKEST),
            _ => 0.0,
        }
    }

    /// How dark all the shadows found are together at pixel `i`: what comes off the background.
    pub(super) fn all(&self, i: usize) -> f32 {
        if self.sample(&self.alpha, i) <= 0.0 {
            return 0.0;
        }
        1.0 - (0..self.shares.len()).map(|k| 1.0 - self.of(i, k)).product::<f32>()
    }
}

fn scalar(v: &[f32], g: &Grid, gx: f32, gy: f32) -> f32 {
    let (gx, gy) = (gx.clamp(0.0, (g.gw - 1) as f32), gy.clamp(0.0, (g.gh - 1) as f32));
    let (x0, y0) = (gx.floor() as usize, gy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(g.gw - 1), (y0 + 1).min(g.gh - 1));
    let (tx, ty) = (gx - x0 as f32, gy - y0 as f32);
    let at = |x: usize, y: usize| v[y * g.gw + x];
    let top = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
    let bottom = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
    top * (1.0 - ty) + bottom * ty
}

/// The shadows in the `original` pixels that the model's `background` does not have, near the
/// `objects` (indexed as the answer's pictures, `None` for the background's place), with `total`
/// the cover of all of them at each pixel. `None` when there are none, or the model's background
/// is too far from the picture to compare with.
pub(super) fn found(g: &Grid, original: &[[f32; 4]], background: &[[f32; 4]], total: &[f32], objects: &[Option<Object>]) -> Option<Shadows> {
    let n = g.gw * g.gh;
    // The brightness of both where nothing covers the background, a mean for each cell.
    let (mut lo, mut lb, mut seen) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]);
    let (mut apart, mut compared) = (0.0f64, 0usize);
    for (i, (o, b)) in original.iter().zip(background).enumerate() {
        let open = 1.0 - smoothstep(CLEAR, total[i]);
        if open <= 0.0 || o[3] < 0.99 || b[3] < 0.99 {
            continue;
        }
        let c = g.of(i);
        lo[c] += open * luma(o);
        lb[c] += open * luma(b);
        seen[c] += open;
        if open > 0.99 {
            apart += f64::from((o[0] - b[0]).abs() + (o[1] - b[1]).abs() + (o[2] - b[2]).abs()) / 3.0;
            compared += 1;
        }
    }
    // A background the model redrew says nothing about where the shadows were.
    if compared < super::MIN_COMPARED || apart / compared as f64 > f64::from(super::REDRAWN) {
        return None;
    }
    // Their brightness blurred, each cell as far as it is seen.
    let per = (g.cell * g.cell) as f32;
    seen.iter_mut().for_each(|s| *s /= per);
    let r = g.cells(COMPARE);
    let per_cell = |v: &mut Vec<f32>| {
        v.iter_mut().for_each(|x| *x /= per);
        soft(v, g, r);
    };
    per_cell(&mut lo);
    per_cell(&mut lb);
    let mut weight = seen.clone();
    soft(&mut weight, g, r);
    let ratio: Vec<Option<f32>> = (0..n).map(|c| (weight[c] > 0.05 && lb[c] > 0.03 * weight[c]).then(|| lo[c] / lb[c])).collect();

    // How near each cell is to the objects, and each one's pull on it.
    let reach = g.cells(REACH / 2.0).max(4);
    let mut near = vec![0.0f32; n];
    let mut sum = vec![0.0f32; n];
    let mut pulls: Vec<Option<Vec<f32>>> = Vec::with_capacity(objects.len());
    for object in objects {
        let Some(object) = object else {
            pulls.push(None);
            continue;
        };
        let mut pull = object.cover.clone();
        soft(&mut pull, g, reach);
        for c in 0..n {
            near[c] = near[c].max(pull[c]);
            sum[c] += pull[c];
        }
        pulls.push(Some(pull));
    }
    let near: Vec<f32> = near.iter().map(|&p| smoothstep((0.0005, 0.02), p)).collect();
    // Each object's share of a shadow: its pull over all of theirs. One with its own shadow
    // keeps its share out of what is found.
    let shares: Vec<Option<Vec<f32>>> = pulls
        .into_iter()
        .zip(objects)
        .map(|(pull, object)| {
            let (pull, object) = (pull?, object.as_ref()?);
            (!object.own_shadow).then(|| pull.iter().zip(&sum).map(|(p, s)| if *s > 0.0 { p / s } else { 0.0 }).collect())
        })
        .collect();
    if shares.iter().all(Option::is_none) {
        return None;
    }

    // The two pictures' brightness away from every object: what no shadow looks like.
    let (mut v, mut a) = (vec![[0.0f32; 3]; n], vec![0.0f32; n]);
    for c in 0..n {
        if let Some(q) = ratio[c]
            && near[c] == 0.0
            && weight[c] > 0.5
        {
            v[c][0] = q;
            a[c] = 1.0;
        }
    }
    if a.iter().all(|a| *a == 0.0) {
        return None;
    }
    let level = filled(&v, &a, (g.gw, g.gh));

    // The darkening near the objects, filled in under them so it is strongest at their edges.
    let (mut v, mut a) = (vec![[0.0f32; 3]; n], vec![0.0f32; n]);
    for c in 0..n {
        if let Some(q) = ratio[c] {
            let dark = 1.0 - q / level[c][0].max(1e-3);
            v[c][0] = (dark * smoothstep((NOISE, 2.0 * NOISE), dark)).clamp(0.0, DARKEST);
            a[c] = seen[c].min(1.0);
        }
    }
    let dark = filled(&v, &a, (g.gw, g.gh));
    let alpha: Vec<f32> = (0..n).map(|c| dark[c][0] * near[c]).collect();
    if alpha.iter().all(|a| *a < 0.05) {
        return None;
    }
    Some(Shadows { g: *g, alpha, shares })
}
