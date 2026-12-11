//! AI Split into Layers (`ai.splitLayers`): Nano Banana 3, in the cloud, takes a pixel layer
//! apart into a background with what stood on it painted out and one layer for each object (or
//! piece of text), in a new group above the layer, which is hidden and kept.
//!
//! - The layer is sent padded with grey to the nearest aspect ratio the model renders, so its
//!   answer, in that shape, maps back onto the layer without a shift. Each picture of the answer
//!   is stretched over the padded rectangle and cut back to the layer.
//! - What the layers are can be listed (back to front); without a list the model picks the main
//!   objects and the text, as many as asked for or as it sees fit.
//! - By default the layers keep the original pixels ([`Pixels::Original`]): an object's layer
//!   takes the layer's own pixels where the object is solid and nothing in front of it covers it,
//!   and the background takes them wherever no object covers it. Only soft edges, shadows and
//!   what was hidden are the model's. The group then looks like the layer did. A layer the model
//!   drew somewhere else, or redrew, keeps its own pixels instead, and the result says so.
//! - The answer is billed per picture; the result says what it cost.

use photocraft_aigen::split::{self, Count};
use photocraft_aigen::{Control, Model};
use photocraft_color::PixelFormat;
use photocraft_doc::{Layer, LayerContent, LayerId};
use photocraft_geom::Rect;
use photocraft_raster::Surface;
use serde_json::{Value, json};

use crate::ai_bg_cmds::{CLOUD_NAME, nano_banana_3};
use crate::ai_cmds::{ai_error, bad, opaque_png, picture_pixels, settings, transport};
use crate::commands::{CommandSpec, layer_param};
use crate::{EngineError, Result, Session};

pub const CMD: &str = "ai.splitLayers";
pub const LABEL: &str = "AI Split into Layers";

/// Where the model's alpha starts and ends counting as solid, for taking the original's pixels.
const SOLID: (f32, f32) = (0.85, 0.98);
/// How much cover by the layers in front still counts as none, and as all.
const CLEAR: (f32, f32) = (0.02, 0.1);
/// The mean colour difference (0..=1 a channel) from the original past which a layer is taken
/// as drawn somewhere else or redrawn. A layer in place measured 0.01 to 0.04 (2026-12-10).
const REDRAWN: f32 = 0.12;
/// The fewest solid, uncovered pixels a layer needs for that comparison to say anything.
const MIN_COMPARED: usize = 64;
/// The grey the margins are padded with.
const PAD: f32 = 0.5;

/// Whose pixels the layers have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixels {
    /// The layer's own where they are known ([module docs](self)), the model's elsewhere.
    Original,
    /// The model's everywhere: for a stylised split, or to see what it drew.
    Model,
}

/// What the job needs, read before it starts.
struct Plan {
    pixels: Surface,
    area: Rect,
    /// The layer's area grown to the model's aspect ratio: what the answer covers.
    padded: Rect,
    /// The size the padded area is sent at.
    size: (u32, u32),
    format: PixelFormat,
    model: Model,
    key: String,
    prompt: String,
    timeout_seconds: u64,
    mode: Pixels,
}

/// A layer the job made: its pixels, and whether they are the model's only because it drew
/// that layer somewhere else or redrew it.
struct Made {
    surface: Surface,
    redrawn: bool,
}

struct Done {
    layers: Vec<Made>,
    cost: Option<f64>,
}

/// `area` grown, about its centre, to the aspect ratio `ratio`.
fn padded_to(area: Rect, (rw, rh): (u32, u32)) -> Rect {
    let (w, h) = (f64::from(area.width()), f64::from(area.height()));
    let r = f64::from(rw.max(1)) / f64::from(rh.max(1));
    let (pw, ph) = if w / h > r { (w, (w / r).round().max(h)) } else { ((h * r).round().max(w), h) };
    let x0 = area.x0 - ((pw - w) / 2.0).floor() as i32;
    let y0 = area.y0 - ((ph - h) / 2.0).floor() as i32;
    Rect::new(x0, y0, x0 + pw as i32, y0 + ph as i32)
}

/// The picture sent: the padded area at `size`, the layer over white, grey in the margins.
fn sent_picture(plan: &Plan) -> Result<Vec<u8>> {
    let mut pixels = picture_pixels(&plan.pixels, plan.padded, plan.size)?;
    let (pw, ph) = (f64::from(plan.padded.width()), f64::from(plan.padded.height()));
    let (sw, sh) = (plan.size.0 as usize, plan.size.1 as usize);
    let inside = |i: usize, j: usize| {
        let x = f64::from(plan.padded.x0) + (i as f64 + 0.5) * pw / sw as f64;
        let y = f64::from(plan.padded.y0) + (j as f64 + 0.5) * ph / sh as f64;
        x >= f64::from(plan.area.x0) && x < f64::from(plan.area.x1) && y >= f64::from(plan.area.y0) && y < f64::from(plan.area.y1)
    };
    for (k, px) in pixels.iter_mut().enumerate() {
        if !inside(k % sw, k / sw) {
            *px = [PAD, PAD, PAD, 1.0];
        }
    }
    opaque_png(&pixels, plan.size, &[])
}

/// A picture of the answer (stretched over `padded`) at each pixel of `area`, straight alpha,
/// sampled bilinearly with premultiplied colours (no dark fringes at soft edges).
fn answer_layer(bytes: &[u8], padded: Rect, area: Rect) -> Result<Vec<[f32; 4]>> {
    let image = photocraft_codecs::decode(bytes).map_err(|e| EngineError::Other(format!("{CLOUD_NAME}'s answer is not an image PhotoCraft can read ({e})")))?;
    let (fw, fh) = image.dimensions();
    let rgba = image.to_rgba8();
    let (fw, fh) = (fw.max(1) as usize, fh.max(1) as usize);
    let at = |x: usize, y: usize| -> [f32; 4] {
        let i = (y.min(fh - 1) * fw + x.min(fw - 1)) * 4;
        let px = rgba.get(i..i + 4).unwrap_or(&[0, 0, 0, 0]);
        let a = f32::from(px[3]) / 255.0;
        [f32::from(px[0]) / 255.0 * a, f32::from(px[1]) / 255.0 * a, f32::from(px[2]) / 255.0 * a, a]
    };
    let (sx, sy) = (fw as f64 / f64::from(padded.width().max(1)), fh as f64 / f64::from(padded.height().max(1)));
    let mut out = Vec::with_capacity(area.width() as usize * area.height() as usize);
    for y in area.y0..area.y1 {
        let v = ((f64::from(y - padded.y0) + 0.5) * sy - 0.5).max(0.0);
        let (y0, ty) = (v.floor() as usize, (v - v.floor()) as f32);
        for x in area.x0..area.x1 {
            let u = ((f64::from(x - padded.x0) + 0.5) * sx - 0.5).max(0.0);
            let (x0, tx) = (u.floor() as usize, (u - u.floor()) as f32);
            let (p00, p10, p01, p11) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
            let mut p = [0.0f32; 4];
            for c in 0..4 {
                let top = p00[c] * (1.0 - tx) + p10[c] * tx;
                let bottom = p01[c] * (1.0 - tx) + p11[c] * tx;
                p[c] = top * (1.0 - ty) + bottom * ty;
            }
            let a = p[3];
            out.push(if a > 1e-6 { [p[0] / a, p[1] / a, p[2] / a, a] } else { [0.0; 4] });
        }
    }
    Ok(out)
}

fn smoothstep((lo, hi): (f32, f32), v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of the original each pixel of a layer takes: `alpha` the layer's (`None` for the
/// background, which is solid), `above` the cover in front of it.
fn original_share(alpha: Option<f32>, above: f32) -> f32 {
    alpha.map_or(1.0, |a| smoothstep(SOLID, a)) * (1.0 - smoothstep(CLEAR, above))
}

/// The layer from the model's picture `drawn` and the `original` pixels, `above` the cover of
/// the layers in front of it; `object` is false for the background. A layer whose pixels where it
/// takes the original's differ too much from them was drawn somewhere else, or redrawn: it keeps
/// the model's.
fn blended(drawn: &[[f32; 4]], original: &[[f32; 4]], above: &[f32], object: bool, mode: Pixels) -> (Vec<[f32; 4]>, bool) {
    let share = |i: usize| match mode {
        Pixels::Model => 0.0,
        Pixels::Original => original_share(object.then(|| drawn[i][3]), above[i]),
    };
    let (mut sum, mut n) = (0.0f64, 0usize);
    for (i, (d, o)) in drawn.iter().zip(original).enumerate() {
        if share(i) > 0.99 && o[3] > 0.99 {
            sum += f64::from((d[0] - o[0]).abs() + (d[1] - o[1]).abs() + (d[2] - o[2]).abs()) / 3.0;
            n += 1;
        }
    }
    let redrawn = mode == Pixels::Original && n >= MIN_COMPARED && sum / n as f64 > f64::from(REDRAWN);
    let out = drawn
        .iter()
        .zip(original)
        .enumerate()
        .map(|(i, (d, o))| {
            let w = if redrawn { 0.0 } else { share(i) };
            let mix = |a: f32, b: f32| a * (1.0 - w) + b * w;
            // Where the original is transparent, so is the layer.
            let alpha = if object { d[3] * mix(1.0, o[3]) } else { mix(d[3], o[3]) };
            [mix(d[0], o[0]), mix(d[1], o[1]), mix(d[2], o[2]), alpha]
        })
        .collect();
    (out, redrawn)
}

/// `pixels` (RGBA, straight, one for each pixel of `area`) as a surface of `format`.
fn surface_of(pixels: &[[f32; 4]], area: Rect, format: PixelFormat) -> Surface {
    let n = format.channels();
    let mut data = vec![0.0f32; pixels.len() * n];
    for (px, out) in pixels.iter().zip(data.chunks_exact_mut(n)) {
        photocraft_raster::from_rgba_into(&format, *px, out);
    }
    let mut surface = Surface::new(format);
    surface.write_region(area, &data);
    surface.prune();
    surface
}

/// The work: send, read every picture, and make the layers from the front back (each knows what
/// covers it), then the background.
fn work(transport: &dyn photocraft_aigen::Transport, plan: &Plan, ctx: &crate::jobs::JobCtx) -> Result<Done> {
    let control = Control { cancelled: &|| ctx.cancelled(), progress: &|f, m| ctx.progress(0.05 + f * 0.8, m), sleep: &|d| std::thread::sleep(d) };
    ctx.progress(0.01, "Preparing the picture\u{2026}");
    let image = sent_picture(plan)?;
    ctx.check()?;
    let answer = split::split(transport, &plan.model, &plan.key, (image, plan.size), &plan.prompt, plan.timeout_seconds, &control).map_err(ai_error)?;
    ctx.check()?;
    ctx.progress(0.86, "Placing the layers\u{2026}");
    let area = plan.area;
    let original = picture_pixels(&plan.pixels, area, (area.width(), area.height()))?;
    let mut above = vec![0.0f32; original.len()];
    let mut made = Vec::with_capacity(answer.layers.len());
    for (k, bytes) in answer.layers.iter().enumerate().rev() {
        ctx.check()?;
        let drawn = answer_layer(bytes, plan.padded, area)?;
        if drawn.len() != original.len() {
            return Err(EngineError::Other(format!("{CLOUD_NAME}'s answer could not be placed on the layer")));
        }
        let object = k > 0;
        let (pixels, redrawn) = blended(&drawn, &original, &above, object, plan.mode);
        if object {
            for (cover, px) in above.iter_mut().zip(&drawn) {
                *cover = 1.0 - (1.0 - *cover) * (1.0 - px[3].clamp(0.0, 1.0));
            }
        }
        made.push(Made { surface: surface_of(&pixels, area, plan.format), redrawn });
    }
    made.reverse();
    Ok(Done { layers: made, cost: answer.cost })
}

/// The names the layers get, from the bottom up: the background, then those listed, then
/// "Object 2", … for any the model added.
fn layer_names(count: usize, named: &[String]) -> Vec<String> {
    (0..count)
        .map(|k| match k {
            0 => "Background (filled)".to_string(),
            k => named.get(k - 1).map(|n| n.trim()).filter(|n| !n.is_empty()).map_or_else(|| format!("Object {k}"), str::to_string),
        })
        .collect()
}

/// `layers`: a list of what the layers are (strings, back to front), or one string of names
/// split at commas and new lines.
fn named_param(p: &Value) -> Result<Vec<String>> {
    let names: Vec<String> = match p.get("layers") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(s)) => s.split([',', '\n', ';']).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect(),
        Some(Value::Array(items)) => {
            let names: Option<Vec<String>> = items.iter().map(|v| v.as_str().map(|s| s.trim().to_string())).collect();
            names.ok_or_else(|| bad(CMD, "`layers` must be a list of names"))?.into_iter().filter(|s| !s.is_empty()).collect()
        }
        Some(_) => return Err(bad(CMD, "`layers` must be a list of names")),
    };
    if names.len() > split::MAX_NAMED {
        return Err(bad(CMD, format!("`layers` names at most {} objects: the background is a layer too", split::MAX_NAMED)));
    }
    if let Some(long) = names.iter().find(|n| n.chars().count() > 80) {
        return Err(bad(CMD, format!("`layers`: \"{}…\" is too long for a layer's name", long.chars().take(20).collect::<String>())));
    }
    Ok(names)
}

fn count_param(p: &Value) -> Result<Count> {
    match p.get("count") {
        None | Some(Value::Null) => Ok(Count::Auto),
        Some(Value::String(s)) if s == "auto" => Ok(Count::Auto),
        Some(v) => match v.as_u64() {
            Some(n) if (u64::from(split::MIN_LAYERS)..=u64::from(split::MAX_LAYERS)).contains(&n) => Ok(Count::Exactly(n as u32)),
            _ => Err(bad(CMD, format!("`count` must be \"auto\" or {} to {}", split::MIN_LAYERS, split::MAX_LAYERS))),
        },
    }
}

/// Where a split reads from: the pixels of an unlocked pixel layer inside the canvas.
fn target_layer<'a>(s: &'a Session, p: &Value) -> Result<(&'a Layer, Rect)> {
    let id = layer_param(s, p)?;
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    let layer = doc.layer(id).ok_or(EngineError::NoLayer(id))?;
    crate::cutout_cmds::check(doc, layer).map_err(EngineError::Other)?;
    let area = crate::cutout_cmds::subject_area(layer, doc.bounds(), false);
    let empty = layer.surface().is_none_or(|s| s.content_bounds().intersect(&area).is_empty());
    if area.is_empty() || empty {
        return Err(EngineError::Other("The layer has nothing on the canvas to split: choose the layer with the picture".into()));
    }
    Ok((layer, area))
}

fn split_layers(s: &mut Session, p: &Value) -> Result<Value> {
    let named = named_param(p)?;
    let count = count_param(p)?;
    let mode = match p.get("pixels").map(|v| v.as_str().unwrap_or("?")).unwrap_or("original") {
        "original" => Pixels::Original,
        "model" => Pixels::Model,
        _ => return Err(bad(CMD, "`pixels` must be original|model")),
    };
    let size = match p.get("size").map(|v| v.as_str().unwrap_or("?")).unwrap_or("2K") {
        // An answer of six 4K pictures would be larger than an answer may be.
        s @ ("1K" | "2K") => s,
        _ => return Err(bad(CMD, "`size` must be 1K|2K")),
    };
    let transport = transport(s)?;
    let (mut model, key) = nano_banana_3(s)?;
    model.image_size = size.to_string();
    let (id, name, area, pixels, format) = {
        let (layer, area) = target_layer(s, p)?;
        let pixels = layer.surface().cloned().ok_or_else(|| EngineError::Other("the layer has no pixels".into()))?;
        let fmt = s.active().ok_or(EngineError::NoDocument)?.doc.pixel_format();
        (layer.id, layer.name.clone(), area, pixels, PixelFormat::new(fmt.mode, fmt.sample, true))
    };
    let ratio = photocraft_aigen::cloud::gemini_ratio(&model, area.width(), area.height());
    let padded = padded_to(area, ratio);
    let sent = photocraft_aigen::source_size(&model, padded.width(), padded.height());
    let prompt = split::prompt(count, &named);
    let timeout_seconds = u64::from(settings(s).timeout_seconds);
    let plan = Plan { pixels, area, padded, size: sent, format, model, key, prompt, timeout_seconds, mode };
    crate::jobs::run(s, LABEL, true, move |ctx| work(transport.as_ref(), &plan, ctx), move |s, done: Done| place(s, id, &name, &named, mode, done))
}

/// The layers in a new group above the layer split, which is hidden: one undo step.
fn place(s: &mut Session, source: LayerId, name: &str, named: &[String], mode: Pixels, done: Done) -> Result<Value> {
    let names = layer_names(done.layers.len(), named);
    let redrawn: Vec<String> = done.layers.iter().zip(&names).filter(|(m, _)| m.redrawn).map(|(_, n)| n.clone()).collect();
    let children: Vec<Layer> = done.layers.into_iter().zip(&names).map(|(m, n)| Layer::new(n.clone(), LayerContent::Raster(m.surface))).collect();
    let ids: Vec<LayerId> = children.iter().map(|l| l.id).collect();
    let group = s.edit(LABEL, |doc, active| {
        let group = Layer::group(format!("{name} (split)"), children);
        let id = doc.insert_above(Some(source), group);
        if let Some(l) = doc.layer_mut(source) {
            l.visible = false;
        }
        doc.selection = None;
        *active = Some(id);
        Ok(id)
    })?;
    Ok(json!({
        "group": group.0,
        "layers": ids.iter().zip(&names).map(|(id, n)| json!({"id": id.0, "name": n})).collect::<Vec<_>>(),
        "source": source.0,
        "pixels": match mode { Pixels::Original => "original", Pixels::Model => "model" },
        // Layers that keep the model's pixels because it drew them somewhere else or redrew them.
        "redrawn": redrawn,
        // US dollars billed, when the answer said.
        "cost": done.cost,
    }))
}

/// Why this session can't split its active layer now, or `Ok`.
pub fn can_split(s: &Session) -> std::result::Result<(), String> {
    if s.ai.transport.is_none() {
        return Err("splitting into layers needs the desktop app".into());
    }
    let d = s.active().ok_or("no document open")?;
    crate::cutout_cmds::check(&d.doc, crate::active_layer_of(s)?)
}

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: CMD,
        label: LABEL,
        menu: &[],
        shortcut: None,
        params: r##"{"layer":id?,"layers":[str]|str? (what the layers are, back to front, at most 5: one layer each above the background; a string is split at commas and new lines; without it the model picks the main objects and the text),"count":"auto"|3..6="auto" (layers in all, the background included, when there is no list),"pixels":"original|model"="original" (original: each layer keeps the layer's own pixels where its object is solid and uncovered, so the group looks as the layer did; the model's pixels only at soft edges, shadows and what was hidden; model: the model's pixels everywhere),"size":"1K|2K"="2K" (the size the model draws at)} → {group,layers:[{id,name}] (bottom up: "Background (filled)" first),source,pixels,redrawn:[name] (layers that keep the model's pixels because it drew them elsewhere or redrew them),cost (USD billed, when the answer said)}: Nano Banana 3 in the cloud, with a Google Gemini key; billed per picture (about $0.29 for five layers at 2K). The layers go in a new group above the layer, which is hidden. A background job (cancellable, a minute or more), one undo step"##,
        enabled: can_split,
        run: split_layers,
        journal: false,
    }]
}

#[cfg(test)]
mod tests;
