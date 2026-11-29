//! AI Gen › Edit › Upscale and Image › AI Upscale: pixels made larger by models on the local
//! engine, with detail they add rather than the blur of resampling.
//!
//! - `ai.upscale` runs as a background job, one undo step. It upscales one pixel layer or every
//!   pixel layer of the image (`target`), 2, 3 or 4 times (`scale`; Kandinsky ImageSR and Steppe
//!   make 2 or 4, Kandinsky at a `creativity`). For one layer, `result` says what grows: the whole image (the
//!   default: the canvas and every layer scale as Image Size does, and this layer gets the
//!   model's pixels), the layer alone, larger on the same canvas around its centre, as Free
//!   Transform would make it, or (`free`) the layer onto a box of any size: the model runs at the
//!   smallest of its scales that reaches the box, and resampling takes it the rest of the way.
//! - The model is sent the layer a tile at a time ([`photocraft_aigen::upscale::tile_side`]),
//!   its colours only, carried out over where the layer is empty: a model has no transparency.
//!   Tiles overlap and are blended across the overlap. The layer's transparency, mask, vector
//!   mask, effects and blending are what resampling or the transform makes of them; only the
//!   colours come from the model. Any colour mode and depth: the model sees 8-bit RGB, and its
//!   answer is written back in the layer's own.
//! - `ai.upscaleModels` lists the models and which are installed; `ai.upscaleInstall`
//!   downloads one, with the Local AI setup's downloader and the checksums of its manifest.
//!   Kandinsky ImageSR and Steppe also get their node packs, pinned in
//!   [`photocraft_aigen::upscale`], into each engine the setup installed; the engine is restarted
//!   to load them.
//!
//! Sending the colours with the empty part filled and taking transparency from the layer is the
//! approach of Daniel's upscale proposal (PR #13 of the fork), reused with his permission.

use photocraft_aigen::Control;
use photocraft_aigen::upscale::{self, Pass, UpscaleModel};
use photocraft_algo::resample::{Resample, resize_surface_in_canvas, translate_surface};
use photocraft_algo::transform::Interp;
use photocraft_doc::{LayerContent, LayerId};
use photocraft_geom::{Affine, Rect};
use photocraft_raster::Surface;
use serde_json::{Value, json};

use crate::ai_cmds::{ai_error, bad, extended, picture_pixels, settings, transport};
use crate::commands::{CommandSpec, layer_param};
use crate::{EngineError, Result, Session};

pub const CMD: &str = "ai.upscale";
/// History label, and the job's name.
pub const LABEL: &str = "AI Upscale";

/// What is upscaled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Layer,
    Image,
}

/// What grows when one layer is upscaled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grow {
    /// The canvas and every layer, as Image Size makes them.
    Image,
    /// The layer alone, around its centre.
    Layer,
    /// The layer alone, onto this box.
    Free(Placed),
}

/// Where a free scale puts the layer's pixels: a box in document pixels, and the frame it maps
/// onto it (`None`: what the layer shows, [`shown_area`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placed {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    from: Option<Rect>,
}

impl Grow {
    fn key(self) -> &'static str {
        match self {
            Grow::Image => "image",
            Grow::Layer => "layer",
            Grow::Free(_) => "free",
        }
    }
}

/// A layer to send the model, read before the job starts.
struct Source {
    id: LayerId,
    name: String,
    /// The part of it upscaled, in document pixels.
    area: Rect,
    pixels: Surface,
}

/// The model's colours for one layer: `area` times the scale, in the layer's pixel format, its
/// origin at `area`'s times the scale.
struct Upscaled {
    id: LayerId,
    area: Rect,
    colours: Surface,
}

/// Where tiles of `side` start along `length` so that they overlap by at least `overlap`, each
/// `side` long (one shorter tile when `length` is): `(start, length)` of each.
fn spans(length: u32, side: u32, overlap: u32) -> Vec<(u32, u32)> {
    if length <= side {
        return vec![(0, length)];
    }
    let stride = side.saturating_sub(overlap).max(1);
    let count = (length - overlap).div_ceil(stride).max(2);
    let room = f64::from(length - side);
    (0..count).map(|i| ((room * f64::from(i) / f64::from(count - 1)).round() as u32, side)).collect()
}

/// `v` rounded up to a multiple of `step`.
fn whole_steps(v: u32, step: u32) -> u32 {
    v.div_ceil(step.max(1)).saturating_mul(step.max(1))
}

/// One tile's picture for the model: the layer's colours in `rect` (`size` holds whole steps, and
/// may reach past it), opaque, the empty part filled with the colours around it.
fn tile_png(pixels: &Surface, rect: Rect, size: (u32, u32)) -> Result<Vec<u8>> {
    let read = Rect::new(rect.x0, rect.y0, rect.x0.saturating_add(size.0 as i32), rect.y0.saturating_add(size.1 as i32));
    let px = picture_pixels(pixels, read, size)?;
    let solid = px.iter().all(|p| p[3] >= 1.0);
    let around = if solid { Vec::new() } else { extended(&px, size.0 as usize, size.1 as usize) };
    let mut rgb = Vec::with_capacity(px.len() * 3);
    for (i, [r, g, b, a]) in px.iter().enumerate() {
        let under = around.get(i).copied().unwrap_or([1.0; 3]);
        rgb.extend([*r, *g, *b].into_iter().zip(under).map(|(c, u)| byte(c * a + u * (1.0 - a))));
    }
    let image = photocraft_codecs::Image::from_u8(size.0, size.1, photocraft_codecs::ChannelLayout::Rgb, rgb).map_err(|e| EngineError::Other(format!("could not prepare the tile ({e})")))?;
    photocraft_codecs::encode(&image, photocraft_codecs::Format::Png, &Default::default()).map_err(|e| EngineError::Other(format!("could not prepare the tile ({e})")))
}

fn byte(v: f32) -> u8 {
    if v.is_finite() { (v.clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 }
}

/// How much of a tile's pixel `i` of `n` (along one side) is the tile's, against what is there:
/// a ramp across `lead` pixels at its start, when a tile came before it there.
fn ramp(i: u32, lead: u32) -> f32 {
    if lead == 0 { 1.0 } else { ((i as f32 + 0.5) / lead as f32).min(1.0) }
}

/// Write `answer` (RGBA bytes, `answer_size`) into `out` at `at` for `size` pixels, blended with
/// what is there over the first `lead` pixels of each side.
fn blend_tile(out: &mut Surface, answer: &[u8], answer_size: (u32, u32), at: (i32, i32), size: (u32, u32), lead: (u32, u32)) {
    let fmt = out.format();
    let channels = fmt.channels();
    let rect = Rect::new(at.0, at.1, at.0 + size.0 as i32, at.1 + size.1 as i32);
    let mut region = if lead == (0, 0) { vec![0.0; size.0 as usize * size.1 as usize * channels] } else { out.read_region(rect) };
    let mut px = vec![0.0f32; channels];
    let (aw, ah) = (answer_size.0.max(1) as usize, answer_size.1.max(1) as usize);
    for y in 0..size.1 {
        let wy = ramp(y, lead.1);
        let row = (y as usize).min(ah - 1) * aw;
        for x in 0..size.0 {
            let k = (row + (x as usize).min(aw - 1)) * 4;
            let Some(c) = answer.get(k..k + 3) else { continue };
            let rgba = [f32::from(c[0]) / 255.0, f32::from(c[1]) / 255.0, f32::from(c[2]) / 255.0, 1.0];
            photocraft_raster::from_rgba_into(&fmt, rgba, &mut px);
            let w = ramp(x, lead.0) * wy;
            let at = (y as usize * size.0 as usize + x as usize) * channels;
            for (slot, v) in region[at..at + channels].iter_mut().zip(&px) {
                *slot = *slot * (1.0 - w) + v * w;
            }
        }
    }
    out.write_region(rect, &region);
}

/// The model's colours for `src`, a tile at a time.
fn upscale_layer(transport: &dyn photocraft_aigen::Transport, base: &str, model: &UpscaleModel, pass: Pass, src: &Source, tiles: (usize, usize), ctx: &crate::jobs::JobCtx) -> Result<Upscaled> {
    let control = Control { cancelled: &|| ctx.cancelled(), progress: &|_, _| {}, sleep: &|d| std::thread::sleep(d) };
    let scale = pass.scale;
    let (side, overlap) = (upscale::tile_side(model, scale), upscale::overlap(model));
    let area = src.area;
    let mut format = src.pixels.format();
    format.alpha = true;
    let mut colours = Surface::new(format);
    let (xs, ys) = (spans(area.width(), side, overlap), spans(area.height(), side, overlap));
    let k = scale as i32;
    let mut done = tiles.0;
    let mut previous_row_end = 0u32;
    for (row, (ty, th)) in ys.iter().copied().enumerate() {
        let mut previous_end = 0u32;
        for (column, (tx, tw)) in xs.iter().copied().enumerate() {
            ctx.check()?;
            done += 1;
            let total = tiles.1.max(1);
            ctx.progress(0.05 + 0.9 * (done - 1) as f32 / total as f32, &format!("Upscaling {} with {}\u{2026} tile {done} of {total}", src.name, model.name));
            let rect = Rect::new(area.x0 + tx as i32, area.y0 + ty as i32, area.x0 + (tx + tw) as i32, area.y0 + (ty + th) as i32);
            let sent = (whole_steps(tw, upscale::STEP), whole_steps(th, upscale::STEP));
            let png = tile_png(&src.pixels, rect, sent)?;
            let answer = upscale::upscale(transport, base, model, &png, sent, pass, &control).map_err(ai_error)?;
            let image = photocraft_codecs::decode(&answer).map_err(|e| EngineError::Other(format!("the engine's answer is not an image PhotoCraft can read ({e})")))?;
            let got = image.dimensions();
            let want = (sent.0 * scale, sent.1 * scale);
            // SeedVR2 trims an odd pixel; anything more is another picture.
            if got.0 + 2 < want.0 || got.1 + 2 < want.1 || got.0 > want.0 || got.1 > want.1 {
                return Err(EngineError::Other(format!("{} answered with a picture of {}×{}, not {}×{}", model.name, got.0, got.1, want.0, want.1)));
            }
            let rgba = image.to_rgba8();
            let lead_x = if column == 0 { 0 } else { previous_end.saturating_sub(tx) * scale };
            let lead_y = if row == 0 { 0 } else { previous_row_end.saturating_sub(ty) * scale };
            let at = ((area.x0 + tx as i32) * k, (area.y0 + ty as i32) * k);
            blend_tile(&mut colours, &rgba, got, at, (tw * scale, th * scale), (lead_x, lead_y));
            previous_end = tx + tw;
        }
        previous_row_end = ty + th;
    }
    Ok(Upscaled { id: src.id, area, colours })
}

/// `dest`'s colours replaced by `colours` where `colours` has them; its transparency kept.
fn take_colours(dest: &mut Surface, colours: &Surface) {
    let rect = colours.content_bounds();
    if rect.is_empty() {
        return;
    }
    let (fmt, from) = (dest.format(), colours.format());
    let n = fmt.mode.color_channels();
    let (dc, fc) = (fmt.channels(), from.channels());
    for y in rect.y0..rect.y1 {
        let line = Rect::new(rect.x0, y, rect.x1, y + 1);
        let mut row = dest.read_region(line);
        let src = colours.read_region(line);
        for (d, c) in row.chunks_exact_mut(dc).zip(src.chunks_exact(fc)) {
            d[..n].copy_from_slice(&c[..n]);
        }
        dest.write_region(line, &row);
    }
}

/// Pixels less opaque than this don't count as what a layer shows: a cut-out can leave a faint
/// haze over the whole canvas, which would otherwise frame the layer as the whole canvas.
const SHOWN_ALPHA: f32 = 0.02;

/// The bounds of what `pixels` shows: its pixels at least [`SHOWN_ALPHA`] opaque (all its content
/// for a surface without transparency). AI Upscale's Free scale box frames this, and it is what
/// the model is sent.
pub fn shown_area(pixels: &Surface) -> Rect {
    let bounds = pixels.content_bounds();
    let fmt = pixels.format();
    if bounds.is_empty() || !fmt.alpha {
        return bounds;
    }
    let (channels, a) = (fmt.channels(), fmt.channels() - 1);
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for y in bounds.y0..bounds.y1 {
        let row = pixels.read_region(Rect::new(bounds.x0, y, bounds.x1, y + 1));
        let shown = |px: &[f32]| px.get(a).is_some_and(|v| *v >= SHOWN_ALPHA);
        let Some(first) = row.chunks_exact(channels).position(shown) else { continue };
        let last = row.chunks_exact(channels).rposition(shown).unwrap_or(first);
        (x0, x1) = (x0.min(bounds.x0 + first as i32), x1.max(bounds.x0 + last as i32 + 1));
        (y0, y1) = (y0.min(y), y + 1);
    }
    if x0 >= x1 { Rect::EMPTY } else { Rect::new(x0, y0, x1, y1) }
}

/// The pixel layer `id` and what of it is upscaled: what it shows ([`shown_area`]) inside
/// `within` (all of it without).
fn source(s: &Session, id: LayerId, within: Option<Rect>) -> Result<Option<Source>> {
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    let layer = doc.layer(id).ok_or(EngineError::NoLayer(id))?;
    let LayerContent::Raster(pixels) = &layer.content else {
        return Err(EngineError::Other(format!(
            "\u{201c}{}\u{201d} isn't a pixel layer: AI Upscale works on pixels. Rasterize it, or upscale the whole image",
            layer.name
        )));
    };
    if layer.video.is_some() || layer.frame.is_some() {
        return Err(EngineError::Other("Video layers and frame contents can't be upscaled".into()));
    }
    let bounds = shown_area(pixels);
    let area = within.map_or(bounds, |w| bounds.intersect(&w));
    if area.is_empty() {
        return Ok(None);
    }
    Ok(Some(Source { id, name: layer.name.clone(), area, pixels: pixels.clone() }))
}

/// Every pixel layer of the document, in groups too.
fn pixel_layers(layers: &[photocraft_doc::Layer], out: &mut Vec<LayerId>) {
    for l in layers {
        match &l.content {
            LayerContent::Raster(_) if l.video.is_none() && l.frame.is_none() => out.push(l.id),
            LayerContent::Group(g) => pixel_layers(&g.children, out),
            _ => {}
        }
    }
}

/// The affine that makes `area` `scale` times larger around its centre, on whole pixels.
fn around_centre(area: Rect, scale: u32) -> Affine {
    let k = f64::from(scale);
    let grow = |start: i32, length: u32| f64::from(start) - (f64::from(length) * (k - 1.0) / 2.0).floor();
    let (x0, y0) = (grow(area.x0, area.width()), grow(area.y0, area.height()));
    Affine { m: [k, 0.0, 0.0, k, x0 - k * f64::from(area.x0), y0 - k * f64::from(area.y0)] }
}

/// How the frame `from` maps onto the box `to`: its scales, and the affine.
fn box_map(from: Rect, to: Placed) -> (f64, f64, Affine) {
    let (sx, sy) = (f64::from(to.width) / f64::from(from.width().max(1)), f64::from(to.height) / f64::from(from.height().max(1)));
    (sx, sy, Affine { m: [sx, 0.0, 0.0, sy, f64::from(to.x) - sx * f64::from(from.x0), f64::from(to.y) - sy * f64::from(from.y0)] })
}

/// The affine that puts the frame `from` onto the box `to`, and the model's colours for `up`
/// (`scale` times its area) resampled to where the affine puts that area: what the model made is
/// taken the rest of the way with Lanczos.
fn onto_box(up: &Upscaled, scale: u32, from: Rect, to: Placed) -> (Affine, Surface) {
    let area = up.area;
    let (sx, sy, a) = box_map(from, to);
    let k = scale as i32;
    let (gw, gh) = (area.width().saturating_mul(scale), area.height().saturating_mul(scale));
    let at_origin = translate_surface(&up.colours, -area.x0 * k, -area.y0 * k);
    // Its edges repeat outwards, so the resample doesn't fade the colours at the border.
    let grown = Rect::new(0, 0, gw as i32, gh as i32);
    let sized = resize_surface_in_canvas(&at_origin, sx / f64::from(scale), sy / f64::from(scale), Resample::Lanczos, grown);
    let at = |v: f64| if v.is_finite() { v.round() as i32 } else { 0 };
    (a, translate_surface(&sized, at(a.m[0] * f64::from(area.x0) + a.m[4]), at(a.m[3] * f64::from(area.y0) + a.m[5])))
}

/// A whole number in `p[key]`.
fn int(p: &Value, key: &str) -> Option<i64> {
    p.get(key).and_then(|v| v.as_i64().or_else(|| v.as_f64().filter(|f| f.is_finite() && f.fract() == 0.0).map(|f| f as i64)))
}

/// `result: free`'s box: `width`, `height`, `x` and `y`, and the optional `from` frame.
fn placed(p: &Value) -> Result<Placed> {
    let side = |key: &str| int(p, key).and_then(|v| u32::try_from(v).ok()).filter(|v| (1..=300_000).contains(v));
    let at = |key: &str| int(p, key).and_then(|v| i32::try_from(v).ok()).filter(|v| v.abs() <= 1_000_000);
    let from = match p.get("from") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let n: Option<Vec<i32>> = v.as_array().and_then(|a| a.iter().map(|n| n.as_f64().filter(|f| f.is_finite() && f.abs() <= 1e6).map(|f| f.round() as i32)).collect::<Option<Vec<_>>>());
            match n.as_deref() {
                Some(&[x0, y0, x1, y1]) if x1 > x0 && y1 > y0 => Some(Rect::new(x0, y0, x1, y1)),
                _ => return Err(bad(CMD, "`from` is the frame mapped onto the box: [x0, y0, x1, y1] (px), not empty")),
            }
        }
    };
    match (side("width"), side("height"), at("x"), at("y")) {
        (Some(width), Some(height), Some(x), Some(y)) => Ok(Placed { x, y, width, height, from }),
        _ => Err(bad(CMD, "`result` free needs the box: `width` and `height` (px, 1 or more) and `x` and `y` (its top left, px)")),
    }
}

fn upscale_cmd(s: &mut Session, p: &Value) -> Result<Value> {
    let model_id = p.get("model").map_or(Some(upscale::DEFAULT), Value::as_str).unwrap_or("?");
    let ids = upscale::MODELS.map(|m| m.id).join("|");
    let model = upscale::find(model_id).ok_or_else(|| bad(CMD, format!("`model` must be {ids}")))?;
    let scales = model.scales().iter().map(u32::to_string).collect::<Vec<_>>().join(" or ");
    let mut scale = match p.get("scale") {
        None => model.scales()[0],
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| model.scales().contains(n))
            .ok_or_else(|| bad(CMD, format!("`scale` must be {scales} for {}", model.name)))?,
    };
    let creativity = match p.get("creativity") {
        None => upscale::DEFAULT_CREATIVITY,
        Some(v) => v
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| upscale::CREATIVITY.contains(n))
            .ok_or_else(|| bad(CMD, "`creativity` must be 0 (faithful) to 8 (creative)"))?,
    };
    let target = match p.get("target").map(|v| v.as_str().unwrap_or("?")).unwrap_or("layer") {
        "layer" => Target::Layer,
        "image" => Target::Image,
        _ => return Err(bad(CMD, "`target` must be layer|image")),
    };
    let grow = match p.get("result").map(|v| v.as_str().unwrap_or("?")) {
        None | Some("image") => Grow::Image,
        Some("layer") if target == Target::Layer => Grow::Layer,
        Some("free") if target == Target::Layer => Grow::Free(placed(p)?),
        Some("layer" | "free") => return Err(bad(CMD, "`result` layer and free are for one layer: the whole image always grows")),
        _ => return Err(bad(CMD, "`result` must be image|layer|free")),
    };
    let transport = transport(s)?;
    let (canvas, size) = {
        let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
        (doc.bounds(), doc.size)
    };
    let ids: Vec<LayerId> = match target {
        Target::Layer => vec![layer_param(s, p)?],
        Target::Image => {
            let mut out = Vec::new();
            pixel_layers(&s.active().ok_or(EngineError::NoDocument)?.doc.layers, &mut out);
            out
        }
    };
    // A layer alone keeps what reaches past the canvas; the image grows only what shows on it.
    let within = matches!(grow, Grow::Image).then_some(canvas);
    let mut sources = Vec::new();
    for id in ids {
        if let Some(src) = source(s, id, within)? {
            sources.push(src);
        }
    }
    if sources.is_empty() {
        return Err(EngineError::Other(match target {
            Target::Layer => "The layer is empty where it would be upscaled".into(),
            Target::Image => "The image has no pixel layers to upscale: Image Size enlarges type, shapes and smart objects without losing detail".into(),
        }));
    }
    if let Grow::Free(to) = grow {
        // The model runs at the smallest of its scales that reaches the box; resampling does the rest.
        let from = to.from.unwrap_or(sources[0].area);
        let need = (f64::from(to.width) / f64::from(from.width().max(1))).max(f64::from(to.height) / f64::from(from.height().max(1)));
        if need <= 1.0 + 1e-3 {
            return Err(EngineError::Other("The box isn't larger than the layer: AI Upscale makes a layer larger. Free Transform makes it smaller".into()));
        }
        scale = model.scale_for(need);
    }
    let pass = Pass { scale, creativity };
    let (nw, nh) = (size.width.saturating_mul(scale), size.height.saturating_mul(scale));
    match grow {
        Grow::Image => {
            let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
            crate::image_cmds::check_resample_budget(CMD, doc, nw, nh, ", or upscale one layer alone")?;
            crate::memory_gate::ensure(&format!("upscale the image to {nw} x {nh} px"), crate::memory_gate::image_size_need(doc, nw, nh))?;
        }
        Grow::Layer | Grow::Free(_) => {
            let src = &sources[0];
            // Refused now rather than after the model has run: the transform would refuse it.
            let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
            let locks = crate::transform_cmds::group_locks(doc, src.id);
            let own = doc.layer(src.id).map(|l| l.locks).unwrap_or_default();
            if !doc.is_background(src.id) && (own.position || own.all || locks.position || locks.all) {
                return Err(EngineError::Other(format!("\u{201c}{}\u{201d} is locked: unlock its position to make it larger, or grow the whole image", src.name)));
            }
            let bytes = src.pixels.format().bytes_per_pixel().max(1) as u64;
            let model_made = u64::from(src.area.width() * scale) * u64::from(src.area.height() * scale) * bytes;
            let need = match grow {
                Grow::Free(to) => model_made.saturating_add(u64::from(to.width) * u64::from(to.height) * bytes * 3),
                _ => model_made.saturating_mul(3),
            };
            crate::memory_gate::ensure("upscale the layer", need)?;
        }
    }
    crate::ai_bg_cmds::refresh_engine_paths(s)?;
    // Said in the result: it runs all the same, but what comes back may be distorted.
    let small = sources.iter().find(|src| model.too_small((src.area.width(), src.area.height()))).map(|src| {
        let min = model.min_side().unwrap_or_default();
        format!("\u{201c}{}\u{201d} is {} \u{d7} {} px: under {min} px {} can distort faces. SeedVR2 handles small pictures", src.name, src.area.width(), src.area.height(), model.name)
    });
    let ai = settings(s);
    let server = s.ai.server.clone();
    let tiles: usize = sources
        .iter()
        .map(|src| {
            let (side, overlap) = (upscale::tile_side(model, scale), upscale::overlap(model));
            spans(src.area.width(), side, overlap).len() * spans(src.area.height(), side, overlap).len()
        })
        .sum();
    crate::jobs::run(
        s,
        LABEL,
        true,
        move |ctx| {
            if let Some(server) = &server {
                ctx.progress(0.01, "Starting the local engine\u{2026}");
                let control = Control { cancelled: &|| ctx.cancelled(), progress: &|f, m| ctx.progress(f.min(0.04), m), sleep: &|d| std::thread::sleep(d) };
                server.ensure(transport.as_ref(), &ai, &control).map_err(ai_error)?;
            }
            let mut done = Vec::with_capacity(sources.len());
            let mut so_far = 0;
            for src in &sources {
                let up = upscale_layer(transport.as_ref(), &ai.comfy_url, model, pass, src, (so_far, tiles), ctx)?;
                let (side, overlap) = (upscale::tile_side(model, scale), upscale::overlap(model));
                so_far += spans(src.area.width(), side, overlap).len() * spans(src.area.height(), side, overlap).len();
                done.push(up);
            }
            ctx.progress(0.97, "Placing the upscaled pixels\u{2026}");
            Ok(done)
        },
        move |s, done: Vec<Upscaled>| {
            match grow {
                Grow::Image => {
                    let (sx, sy) = (f64::from(nw) / f64::from(size.width.max(1)), f64::from(nh) / f64::from(size.height.max(1)));
                    s.set_sampler_map(Affine { m: [sx, 0.0, 0.0, sy, 0.0, 0.0] });
                    s.edit(LABEL, |doc, _| {
                        // As Image Size: the selection is dropped, not scaled.
                        doc.selection = None;
                        crate::canvas_geom::keeping_count_points(doc, |doc| crate::image_cmds::resample_doc(doc, CMD, nw, nh, Resample::Lanczos))?;
                        for up in &done {
                            let surface = doc.layer_mut(up.id).and_then(|l| l.surface_mut()).ok_or(EngineError::NoLayer(up.id))?;
                            take_colours(surface, &up.colours);
                        }
                        Ok(())
                    })?;
                }
                Grow::Layer | Grow::Free(_) => {
                    let up = done.first().ok_or_else(|| EngineError::Other("nothing was upscaled".into()))?;
                    let (a, colours) = match grow {
                        Grow::Free(to) => onto_box(up, scale, to.from.unwrap_or(up.area), to),
                        _ => {
                            let a = around_centre(up.area, scale);
                            let colours = translate_surface(&up.colours, a.m[4] as i32, a.m[5] as i32);
                            (a, colours)
                        }
                    };
                    let h = crate::smart_cmds::affine_homography(&a);
                    s.edit(LABEL, |doc, active| {
                        crate::extra_cmds::background_to_layer(doc, up.id);
                        let group = crate::transform_cmds::group_locks(doc, up.id);
                        let dpi = doc.resolution_dpi;
                        let layer = doc.layer_mut(up.id).ok_or(EngineError::NoLayer(up.id))?;
                        crate::transform_cmds::transform_layer(None, group, layer, &h, Some(a), Interp::Bicubic)?;
                        crate::canvas_geom::transform_layer_geometry(layer, &a, false, dpi);
                        let surface = layer.surface_mut().ok_or(EngineError::NoLayer(up.id))?;
                        take_colours(surface, &colours);
                        *active = Some(up.id);
                        Ok(())
                    })?;
                }
            }
            let size = s.active().ok_or(EngineError::NoDocument)?.doc.size;
            let mut out = json!({
                "model": model.id,
                "scale": scale,
                "target": if target == Target::Image { "image" } else { "layer" },
                "result": grow.key(),
                "layers": done.iter().map(|u| u.id.0).collect::<Vec<_>>(),
                "width": size.width,
                "height": size.height,
                "tiles": tiles,
            });
            if model.has_creativity() {
                out["creativity"] = json!(creativity);
            }
            if let Some(warning) = small {
                out["warning"] = json!(warning);
            }
            Ok(out)
        },
    )
}

/// Where a model's node pack goes: its folder under `custom_nodes` in each engine File › Set Up
/// Local AI installed. `None` for a ComfyUI of the user's own, which LayerShop doesn't change:
/// its nodes are the user's to add.
#[cfg(not(target_arch = "wasm32"))]
fn pack_dirs(s: &Session, pack: &upscale::NodePack) -> Option<Vec<std::path::PathBuf>> {
    use photocraft_aisetup::{plan, runtime, state};
    let record = s.ai_setup.record();
    let engine_dir = record.choices.engine_dir.trim().to_string();
    if record.phase != state::Phase::Done || record.choices.route != plan::Route::Managed || engine_dir.is_empty() {
        return None;
    }
    let engines = runtime::installed_engines(std::path::Path::new(&engine_dir));
    Some(engines.into_iter().map(|(root, _)| root.join("ComfyUI").join("custom_nodes").join(pack.folder)).collect())
}

/// The files of `model`'s node pack missing from `dirs` (or not at their pinned size): where each
/// goes, and what it is.
#[cfg(not(target_arch = "wasm32"))]
fn pack_missing(model: &UpscaleModel, dirs: Option<&[std::path::PathBuf]>) -> Vec<(std::path::PathBuf, &'static upscale::PackFile)> {
    let (Some(pack), Some(dirs)) = (model.nodes, dirs) else { return Vec::new() };
    let mut out = Vec::new();
    for dir in dirs {
        for file in pack.files {
            let path = file.path.split('/').fold(dir.clone(), |p, part| p.join(part));
            if std::fs::metadata(&path).map(|m| m.len()).ok() != Some(file.size) {
                out.push((path, file));
            }
        }
    }
    out
}

/// Is `model` ready to run: its file, those it shares with other models, and its node pack in
/// `packs` (each engine's folder for it, when the engine is the setup's)?
#[cfg(not(target_arch = "wasm32"))]
fn on_disk(model: &UpscaleModel, dirs: &[std::path::PathBuf], server: Option<&std::collections::BTreeMap<String, Vec<String>>>, packs: Option<&[std::path::PathBuf]>) -> bool {
    use crate::ai_bg_cmds::has_file;
    has_file(model.folder, model.file, Some(model.size), dirs, server)
        && model.shared.iter().all(|f| has_file(f.folder, f.file, None, dirs, server))
        && pack_missing(model, packs).is_empty()
}

/// How many bytes `model` still has to download.
#[cfg(not(target_arch = "wasm32"))]
fn left_to_fetch(model: &UpscaleModel, dirs: &[std::path::PathBuf], server: Option<&std::collections::BTreeMap<String, Vec<String>>>, packs: Option<&[std::path::PathBuf]>) -> u64 {
    use crate::ai_bg_cmds::has_file;
    let own = if has_file(model.folder, model.file, Some(model.size), dirs, server) { 0 } else { model.size };
    let nodes: u64 = pack_missing(model, packs).iter().map(|(_, f)| f.size).sum();
    own + nodes + model.shared.iter().filter(|f| !has_file(f.folder, f.file, None, dirs, server)).map(|f| f.size).sum::<u64>()
}

/// Each model with the engine folders for its node pack (see [`pack_dirs`]).
#[cfg(not(target_arch = "wasm32"))]
fn with_packs(s: &Session) -> Vec<(&'static UpscaleModel, Option<Vec<std::path::PathBuf>>)> {
    upscale::MODELS.iter().map(|m| (m, m.nodes.and_then(|pack| pack_dirs(s, pack)))).collect()
}

/// Which of the models are installed, by id. It reads the disk: not for every frame.
#[cfg(not(target_arch = "wasm32"))]
pub fn installed(s: &Session) -> Vec<(&'static str, bool)> {
    let (dirs, server) = (crate::ai_enhance_cmds::model_dirs(s), s.ai_setup.record().choices.server_files);
    with_packs(s).into_iter().map(|(m, packs)| (m.id, on_disk(m, &dirs, server.as_ref(), packs.as_deref()))).collect()
}

/// What each model still has to download, by id. It reads the disk: not for every frame.
#[cfg(not(target_arch = "wasm32"))]
pub fn to_download(s: &Session) -> Vec<(&'static str, u64)> {
    let (dirs, server) = (crate::ai_enhance_cmds::model_dirs(s), s.ai_setup.record().choices.server_files);
    with_packs(s).into_iter().map(|(m, packs)| (m.id, left_to_fetch(m, &dirs, server.as_ref(), packs.as_deref()))).collect()
}

/// Which of the models are installed, by id: none in the browser.
#[cfg(target_arch = "wasm32")]
pub fn installed(_: &Session) -> Vec<(&'static str, bool)> {
    upscale::MODELS.iter().map(|m| (m.id, false)).collect()
}

/// What each model has to download, by id: all of it in the browser.
#[cfg(target_arch = "wasm32")]
pub fn to_download(_: &Session) -> Vec<(&'static str, u64)> {
    upscale::MODELS.iter().map(|m| (m.id, m.size + m.shared.iter().map(|f| f.size).sum::<u64>())).collect()
}

fn list_models(s: &mut Session, _: &Value) -> Result<Value> {
    let have = installed(s);
    let models: Vec<Value> = upscale::MODELS
        .iter()
        .map(|m| {
            let on = have.iter().any(|(id, yes)| *id == m.id && *yes);
            let kind = match m.kind {
                upscale::Kind::Network(_) => "network",
                upscale::Kind::SeedVr2 | upscale::Kind::Kandinsky | upscale::Kind::Steppe => "restore",
                upscale::Kind::Supir => "generate",
            };
            let mut out = json!({"id": m.id, "name": m.name, "role": m.role, "kind": kind, "file": m.file, "folder": m.folder, "size": m.size,
                "licence": m.licence, "licenceUrl": m.licence_url, "page": m.page, "nonCommercial": m.non_commercial, "installed": on,
                "scales": m.scales(), "creativity": m.has_creativity()});
            if let Some(min) = m.min_side() {
                out["minSide"] = json!(min);
            }
            if let Some(pack) = m.nodes {
                out["nodes"] = json!({"name": pack.name, "page": pack.page(), "commit": pack.commit, "licence": pack.licence});
            }
            out
        })
        .collect();
    Ok(json!({"models": models, "default": upscale::DEFAULT, "scales": upscale::SCALES}))
}

#[cfg(not(target_arch = "wasm32"))]
fn install(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "ai.upscaleInstall";
    let ids = upscale::MODELS.map(|m| m.id).join("|");
    let id = p.get("model").and_then(Value::as_str).ok_or_else(|| bad(cmd, format!("missing `model`: {ids}")))?;
    let model = upscale::find(id).ok_or_else(|| bad(cmd, format!("`model` must be {ids}")))?;
    let dirs = crate::ai_enhance_cmds::model_dirs(s);
    let server = s.ai_setup.record().choices.server_files;
    let packs = model.nodes.and_then(|pack| pack_dirs(s, pack));
    if on_disk(model, &dirs, server.as_ref(), packs.as_deref()) {
        return Ok(json!({"model": model.id, "installed": true, "downloaded": false}));
    }
    let shared: Vec<(&'static str, &'static str)> = model.shared.iter().map(|f| (f.folder, f.file)).collect();
    // The node pack's files, each from the pinned commit with its checksum.
    let nodes: Vec<(std::path::PathBuf, photocraft_aisetup::manifest::FileEntry)> = match model.nodes {
        Some(pack) => pack_missing(model, packs.as_deref())
            .into_iter()
            .map(|(dest, f)| (dest, photocraft_aisetup::manifest::FileEntry { url: pack.url(f), size: f.size, sha256: f.sha256.to_string(), gated: false }))
            .collect(),
        None => Vec::new(),
    };
    // An engine of the user's own gets no nodes from LayerShop: they add the pack themselves.
    let own_engine = model.nodes.filter(|_| packs.is_none()).map(|pack| pack.name);
    crate::ai_bg_cmds::fetch_model(s, "Install Upscale Model", model.name, (model.folder, model.file, model.size), &shared, nodes, move |path| {
        let mut out = json!({"model": model.id, "installed": true, "downloaded": true, "path": path});
        if let Some(name) = own_engine {
            out["nodes"] = json!(format!("Add the {name} nodes to your ComfyUI (its manager lists them): this model runs on them"));
        }
        out
    })
}

#[cfg(target_arch = "wasm32")]
fn install(_: &mut Session, _: &Value) -> Result<Value> {
    Err(EngineError::Other("Installing models needs the desktop app".into()))
}

/// Why this session can't upscale now, or `Ok`.
pub fn can_upscale(s: &Session) -> std::result::Result<(), String> {
    if s.ai.transport.is_none() {
        return Err("AI upscaling needs the desktop app".into());
    }
    s.active().ok_or("no document open")?;
    Ok(())
}

fn can_install(s: &Session) -> std::result::Result<(), String> {
    if s.ai.transport.is_none() {
        return Err("installing models needs the desktop app".into());
    }
    Ok(())
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: CMD,
            label: LABEL,
            menu: &[],
            shortcut: None,
            params: r##"{"target":"layer|image"="layer" (layer: one pixel layer; image: every pixel layer, the canvas growing),"layer":id? (for target layer; the active one without),"scale":2|3|4=2 (kandinsky and steppe: 2|4),"result":"image|layer|free"="image" (for target layer: image grows the canvas and every layer as Image Size does, this layer getting the model's pixels; layer makes the layer alone larger on the same canvas, around its centre; free puts the layer onto the box width,height,x,y (px) on the same canvas: the model runs at the smallest of its scales that reaches the box (scale is ignored) and Lanczos takes it the rest of the way, also to another aspect ratio; the box must be larger than the layer),"width":px?,"height":px?,"x":px?,"y":px? (result free: the box),"from":[x0,y0,x1,y1]? (result free: the frame mapped onto the box, as a Free Transform box's source frame; without, what the layer shows: its pixels at least 2 % opaque),"creativity":0..8=4 (kandinsky only: 0 faithful, keeps faces and fine detail; 8 creative, adds texture),"model":"seedvr2-3b|seedvr2-7b|kandinsky|steppe|nomos-webphoto|nomos-hat|realesrgan|nomos-span|ultrasharp-v2|supir"="seedvr2-3b" (SeedVR2 restores detail and keeps faces; Kandinsky ImageSR 2.0 restores from faithful to creative; Steppe adds detail in one quick step on the FLUX.2 VAE, weak on small text and faces; the networks are fast; UltraSharp V2 (CC BY-NC-SA 4.0) and SUPIR (non-commercial, invents texture) are for non-commercial use)} → {model,scale (the model's),target,result,layers:[id],width,height (the document's, after),tiles,creativity?,warning? (the picture is under the model's minSide)}: runs on the local engine a tile at a time, which is started if need be. The model gives the colours; transparency, masks and effects follow resampling or the transform. Any colour mode and depth. A background job (cancellable), one undo step. Models: ai.upscaleModels"##,
            enabled: can_upscale,
            run: upscale_cmd,
            journal: false,
        },
        CommandSpec {
            id: "ai.upscaleModels",
            label: "Upscale Models",
            menu: &[],
            shortcut: None,
            params: r##"{} → {models:[{id,name,role,kind ("network": fast, one pass; "restore": SeedVR2, Kandinsky and Steppe; "generate": SUPIR),file,folder,size (bytes),licence,licenceUrl,page,nonCommercial,installed,scales:[n],creativity (takes one),minSide? (px: a picture with a shorter side under it is distorted),nodes?:{name,page,commit,licence} (the pinned ComfyUI node pack it runs on)}],default,scales}"##,
            enabled: |_| Ok(()),
            run: list_models,
            journal: false,
        },
        CommandSpec {
            id: "ai.upscaleInstall",
            label: "Install Upscale Model",
            menu: &[],
            shortcut: None,
            params: r##"{"model":"seedvr2-3b|seedvr2-7b|kandinsky|steppe|nomos-webphoto|nomos-hat|realesrgan|nomos-span|ultrasharp-v2|supir"} → {model,installed:true,downloaded (false: it was there already),path?,nodes? (what to add to a ComfyUI of your own)}: downloads a model, and any file it runs with that is missing (SeedVR2's VAE, SUPIR's SDXL checkpoint, Kandinsky's FLUX VAE, Steppe's FLUX.2 VAE), into the engine's models folder with the Local AI setup's downloader: each file is pinned with its checksum, and a stopped download resumes. Kandinsky and Steppe also get their node packs (KSR-Unofficial, ComfyUI-Steppe; pinned by commit and checksum) in the engine the setup installed, which then restarts. A background job (cancellable)"##,
            enabled: can_install,
            run: install,
            journal: false,
        },
    ]
}

#[cfg(test)]
mod tests;
