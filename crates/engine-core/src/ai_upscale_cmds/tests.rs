use std::sync::{Arc, Mutex};

use photocraft_aigen::{Request, Response, Transport};
use photocraft_codecs::{ChannelLayout, EncodeOptions, Format, Image};
use photocraft_geom::Rect;
use serde_json::{Value, json};

use super::spans;
use crate::Session;

/// A ComfyUI that answers each tile with a flat colour at `scale` times its size: the colour of
/// `colours` at the tile's place in the order they came (the last one past the end).
struct FakeEngine {
    scale: u32,
    colours: Vec<[u8; 3]>,
    /// The sizes uploaded, and the workflows queued.
    sizes: Mutex<Vec<(u32, u32)>>,
    queued: Mutex<Vec<Value>>,
}

impl FakeEngine {
    fn new(scale: u32, colours: &[[u8; 3]]) -> Arc<Self> {
        Arc::new(Self { scale, colours: colours.to_vec(), sizes: Mutex::new(Vec::new()), queued: Mutex::new(Vec::new()) })
    }
}

impl Transport for FakeEngine {
    fn send(&self, r: &Request) -> photocraft_aigen::Result<Response> {
        let body = if r.url.ends_with("/upload/image") {
            let at = r.body.windows(4).position(|w| w == b"\x89PNG").unwrap();
            let size = photocraft_codecs::decode(&r.body[at..]).unwrap().dimensions();
            self.sizes.lock().unwrap().push(size);
            br#"{"name":"in.png","subfolder":""}"#.to_vec()
        } else if r.url.ends_with("/prompt") {
            let sent: Value = serde_json::from_slice(&r.body).unwrap();
            self.queued.lock().unwrap().push(sent["prompt"].clone());
            br#"{"prompt_id":"j"}"#.to_vec()
        } else if r.url.contains("/history/") {
            br#"{"j":{"status":{"status_str":"success","completed":true},"outputs":{"99":{"images":[{"filename":"u.png","subfolder":"","type":"temp"}]}}}}"#.to_vec()
        } else {
            let sizes = self.sizes.lock().unwrap();
            let (w, h) = *sizes.last().unwrap();
            let c = self.colours[(sizes.len() - 1).min(self.colours.len() - 1)];
            let (w, h) = (w * self.scale, h * self.scale);
            let rgb: Vec<u8> = (0..w * h).flat_map(|_| c).collect();
            photocraft_codecs::encode(&Image::from_u8(w, h, ChannelLayout::Rgb, rgb).unwrap(), Format::Png, &EncodeOptions::default()).unwrap()
        };
        Ok(Response { status: 200, body })
    }
}

/// A document of `w` × `h` whose one layer is grey and opaque in `opaque` and empty elsewhere.
fn session(fake: &Arc<FakeEngine>, w: u32, h: u32, opaque: Rect, extra: Value) -> Session {
    let mut s = crate::install::session();
    s.ai.transport = Some(fake.clone());
    let mut new = json!({"width": w, "height": h, "depth": 8, "background": "transparent"});
    if let (Some(o), Some(e)) = (new.as_object_mut(), extra.as_object()) {
        o.extend(e.clone());
    }
    s.execute("file.new", new).unwrap();
    s.edit("paint", |doc, _| {
        let layer = doc.layers[0].surface_mut().unwrap();
        let one = photocraft_raster::from_rgba(&layer.format(), [0.5, 0.5, 0.5, 1.0]);
        let px: Vec<f32> = (0..opaque.width() * opaque.height()).flat_map(|_| one.iter().copied()).collect();
        layer.write_region(opaque, &px);
        Ok(())
    })
    .unwrap();
    s
}

fn layer_bounds(s: &Session) -> Rect {
    s.active().unwrap().doc.layers[0].surface().unwrap().content_bounds()
}

/// The layer's pixel at (x, y) as straight RGBA.
fn rgba_at(s: &Session, x: i32, y: i32) -> [f32; 4] {
    let surface = s.active().unwrap().doc.layers[0].surface().unwrap();
    let px = surface.read_region(Rect::new(x, y, x + 1, y + 1));
    photocraft_raster::to_rgba(&surface.format(), &px)
}

#[test]
fn tiles_cover_the_side_and_overlap_by_at_least_what_was_asked() {
    for (length, side, overlap) in [(10, 64, 16), (64, 64, 16), (65, 64, 16), (1000, 320, 32), (4097, 1024, 16)] {
        let spans = spans(length, side, overlap);
        assert_eq!(spans.first().map(|s| s.0), Some(0), "{length}");
        let last = spans.last().unwrap();
        assert_eq!(last.0 + last.1, length, "{length}: reaches the end");
        assert!(spans.iter().all(|s| s.1 <= side), "{length}: no tile is larger than asked");
        for pair in spans.windows(2) {
            assert!(pair[0].0 + pair[0].1 >= pair[1].0 + overlap, "{length}: {pair:?} overlap");
        }
    }
}

#[test]
fn growing_the_image_takes_the_models_colours_and_keeps_the_layers_transparency() {
    let fake = FakeEngine::new(2, &[[255, 0, 0]]);
    let mut s = session(&fake, 80, 40, Rect::new(10, 10, 50, 30), json!({}));
    let r = s.execute("ai.upscale", json!({"scale": 2, "model": "realesrgan"})).unwrap();
    assert_eq!((r["width"].as_u64(), r["height"].as_u64(), r["result"].as_str()), (Some(160), Some(80), Some("image")));
    let inside = rgba_at(&s, 60, 40);
    assert!(inside[0] > 0.95 && inside[1] < 0.05 && inside[3] > 0.99, "the model's red, opaque: {inside:?}");
    assert!(rgba_at(&s, 5, 5)[3] < 0.01, "what was empty stays empty");
    let b = layer_bounds(&s);
    assert!(b.x0 >= 18 && b.x1 <= 102 && b.y0 >= 18 && b.y1 <= 62, "the layer's pixels scaled with the canvas: {b:?}");
    // The model was sent the layer's pixels in whole steps, not the empty canvas around them.
    assert_eq!(fake.sizes.lock().unwrap().as_slice(), [(48, 32)]);
    // One undo takes it all back.
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(s.active().unwrap().doc.size.width, 80);
}

#[test]
fn a_layer_alone_grows_around_its_centre_on_the_same_canvas() {
    let fake = FakeEngine::new(3, &[[0, 0, 255]]);
    let mut s = session(&fake, 80, 40, Rect::new(30, 15, 50, 25), json!({}));
    let r = s.execute("ai.upscale", json!({"scale": 3, "result": "layer", "model": "nomos-span"})).unwrap();
    assert_eq!((r["width"].as_u64(), r["height"].as_u64()), (Some(80), Some(40)), "the canvas stays");
    let b = layer_bounds(&s);
    assert!(b.width() >= 58 && b.width() <= 62 && b.height() >= 28 && b.height() <= 32, "three times larger: {b:?}");
    assert!(((b.x0 + b.x1) - 80).abs() <= 2 && ((b.y0 + b.y1) - 40).abs() <= 2, "around the same centre: {b:?}");
    let centre = rgba_at(&s, 40, 20);
    assert!(centre[2] > 0.95 && centre[0] < 0.05, "the model's blue: {centre:?}");
}

#[test]
fn tiles_are_blended_across_their_overlap() {
    // SUPIR at 4× is sent 320 px at most: a 400 px wide layer is two tiles.
    let fake = FakeEngine::new(4, &[[255, 0, 0], [0, 0, 255]]);
    let mut s = session(&fake, 400, 32, Rect::new(0, 0, 400, 32), json!({}));
    s.execute("ai.upscale", json!({"scale": 4, "model": "supir"})).unwrap();
    assert_eq!(fake.queued.lock().unwrap().len(), 2);
    let (left, right) = (rgba_at(&s, 40, 64), rgba_at(&s, 1560, 64));
    assert!(left[0] > 0.95 && right[2] > 0.95, "each end is its own tile's: {left:?} {right:?}");
    // The second tile starts at 80 px of the layer, the first ends at 320: the seam is between.
    let seam = rgba_at(&s, 200 * 4, 64);
    assert!(seam[0] > 0.1 && seam[2] > 0.1, "blended, not cut: {seam:?}");
}

#[test]
fn any_colour_mode_is_upscaled_in_its_own() {
    let fake = FakeEngine::new(2, &[[200, 200, 200]]);
    let mut s = session(&fake, 32, 32, Rect::new(0, 0, 32, 32), json!({"mode": "gray", "depth": 16}));
    let mode = s.active().unwrap().doc.mode;
    s.execute("ai.upscale", json!({"model": "realesrgan"})).unwrap();
    let d = s.active().unwrap();
    assert_eq!((d.doc.mode, d.doc.size.width), (mode, 64));
    let px = rgba_at(&s, 30, 30);
    assert!((px[0] - 200.0 / 255.0).abs() < 0.02, "the model's grey: {px:?}");
}

#[test]
fn a_locked_layer_alone_is_refused_before_the_model_runs() {
    let fake = FakeEngine::new(2, &[[0, 0, 0]]);
    let mut s = session(&fake, 32, 32, Rect::new(0, 0, 16, 16), json!({}));
    s.edit("lock", |doc, _| {
        doc.layers[0].locks.position = true;
        Ok(())
    })
    .unwrap();
    let e = s.execute("ai.upscale", json!({"result": "layer"})).unwrap_err().to_string();
    assert!(e.contains("locked"), "{e}");
    assert!(fake.queued.lock().unwrap().is_empty());
    assert!(s.execute("ai.upscale", json!({"target": "image", "result": "layer"})).is_err(), "the whole image always grows");
}

#[test]
fn a_free_scale_runs_the_model_at_the_scale_that_reaches_the_box_and_fills_it() {
    // 2.5× wide and 3× tall: the model makes 3×, and resampling takes it onto the box.
    let fake = FakeEngine::new(3, &[[0, 255, 0]]);
    let mut s = session(&fake, 80, 40, Rect::new(30, 15, 50, 25), json!({}));
    let r = s.execute("ai.upscale", json!({"result": "free", "x": 5, "y": 4, "width": 50, "height": 30, "model": "nomos-span"})).unwrap();
    assert_eq!((r["scale"].as_u64(), r["result"].as_str(), r["width"].as_u64()), (Some(3), Some("free"), Some(80)), "{r}");
    let b = layer_bounds(&s);
    assert!((b.x0 - 5).abs() <= 1 && (b.y0 - 4).abs() <= 1 && (b.x1 - 55).abs() <= 1 && (b.y1 - 34).abs() <= 1, "on the box: {b:?}");
    let inside = rgba_at(&s, 30, 19);
    assert!(inside[1] > 0.95 && inside[0] < 0.05 && inside[3] > 0.99, "the model's green: {inside:?}");
    let edge = rgba_at(&s, 6, 5);
    assert!(edge[1] > 0.9 && edge[3] > 0.9, "its colours reach the box's edge: {edge:?}");
}

#[test]
fn a_free_scale_no_larger_than_the_layer_is_refused_before_the_model_runs() {
    let fake = FakeEngine::new(2, &[[0, 0, 0]]);
    let mut s = session(&fake, 80, 40, Rect::new(30, 15, 50, 25), json!({}));
    let e = s.execute("ai.upscale", json!({"result": "free", "x": 0, "y": 0, "width": 20, "height": 10})).unwrap_err().to_string();
    assert!(e.contains("larger"), "{e}");
    assert!(s.execute("ai.upscale", json!({"result": "free", "width": 40})).is_err(), "the box needs all four");
    assert!(fake.queued.lock().unwrap().is_empty());
}

#[test]
fn kandinsky_makes_two_or_four_at_the_creativity_asked() {
    let fake = FakeEngine::new(4, &[[10, 20, 30]]);
    let mut s = session(&fake, 32, 32, Rect::new(0, 0, 32, 32), json!({}));
    let e = s.execute("ai.upscale", json!({"model": "kandinsky", "scale": 3})).unwrap_err().to_string();
    assert!(e.contains("2 or 4"), "{e}");
    assert!(s.execute("ai.upscale", json!({"model": "kandinsky", "scale": 4, "creativity": 9})).is_err(), "past the calibrated levels");
    let r = s.execute("ai.upscale", json!({"model": "kandinsky", "scale": 4, "creativity": 1})).unwrap();
    assert_eq!(r["creativity"].as_u64(), Some(1));
    let sent = fake.queued.lock().unwrap()[0].clone();
    assert_eq!((sent["4"]["class_type"].as_str(), &sent["4"]["inputs"]["creativity"], &sent["4"]["inputs"]["upscale_factor"]), (Some("KandinskySRUpscale"), &json!(1), &json!("4")));
    // A free scale of 2.5× with it runs at 4×, its next scale up.
    let fake = FakeEngine::new(4, &[[10, 20, 30]]);
    let mut s = session(&fake, 80, 40, Rect::new(30, 15, 50, 25), json!({}));
    let r = s.execute("ai.upscale", json!({"model": "kandinsky", "result": "free", "x": 15, "y": 7, "width": 50, "height": 25})).unwrap();
    assert_eq!(r["scale"].as_u64(), Some(4));
}

#[test]
fn a_picture_under_the_models_smallest_side_is_upscaled_with_a_warning() {
    let run = |side: u32, model: &str| {
        let fake = FakeEngine::new(2, &[[10, 20, 30]]);
        let mut s = session(&fake, side, side, Rect::new(0, 0, side as i32, side as i32), json!({}));
        s.execute("ai.upscale", json!({"model": model, "scale": 2})).unwrap()
    };
    assert!(run(100, "steppe")["warning"].as_str().unwrap().contains("SeedVR2"));
    assert!(run(300, "steppe").get("warning").is_none());
    assert!(run(100, "seedvr2-3b").get("warning").is_none(), "only a model with a smallest side warns");
}

#[test]
fn a_faint_haze_over_the_canvas_is_not_what_the_layer_shows() {
    // A cut-out that left 1 % opacity everywhere: the model is sent the object, not the canvas.
    let fake = FakeEngine::new(2, &[[0, 255, 0]]);
    let mut s = session(&fake, 80, 40, Rect::new(30, 15, 50, 25), json!({}));
    s.edit("haze", |doc, _| {
        let layer = doc.layers[0].surface_mut().unwrap();
        let faint = photocraft_raster::from_rgba(&layer.format(), [0.5, 0.5, 0.5, 0.01]);
        let row: Vec<f32> = (0..80).flat_map(|_| faint.iter().copied()).collect();
        layer.write_region(Rect::new(0, 0, 80, 1), &row);
        Ok(())
    })
    .unwrap();
    assert_eq!(super::shown_area(s.active().unwrap().doc.layers[0].surface().unwrap()), Rect::new(30, 15, 50, 25));
    let r = s.execute("ai.upscale", json!({"result": "free", "x": 20, "y": 10, "width": 40, "height": 20, "model": "nomos-span"})).unwrap();
    assert_eq!(r["scale"].as_u64(), Some(2), "the object grows 2×, not the canvas");
    assert_eq!(fake.sizes.lock().unwrap().as_slice(), [(32, 16)], "the object's pixels in whole steps");
}

#[test]
fn a_free_transform_frame_maps_onto_the_box_and_the_object_lands_where_it_maps() {
    // Free Transform framed the whole canvas (a faint haze): the frame doubles, so the object at
    // 30..50 × 15..25 lands at 60..100 × 30..50, and the model is still sent the object alone.
    let fake = FakeEngine::new(2, &[[0, 0, 255]]);
    let mut s = session(&fake, 120, 60, Rect::new(30, 15, 50, 25), json!({}));
    let r = s.execute("ai.upscale", json!({"result": "free", "from": [0, 0, 60, 30], "x": 0, "y": 0, "width": 120, "height": 60, "model": "nomos-span"})).unwrap();
    assert_eq!(r["scale"].as_u64(), Some(2));
    let b = layer_bounds(&s);
    assert!((b.x0 - 60).abs() <= 1 && (b.y0 - 30).abs() <= 1 && (b.x1 - 100).abs() <= 1 && (b.y1 - 50).abs() <= 1, "{b:?}");
    let px = rgba_at(&s, 80, 40);
    assert!(px[2] > 0.95 && px[3] > 0.99, "the model's blue where the object landed: {px:?}");
    assert_eq!(fake.sizes.lock().unwrap().as_slice(), [(32, 16)]);
    assert!(s.execute("ai.upscale", json!({"result": "free", "from": [5, 5, 5, 9], "x": 0, "y": 0, "width": 10, "height": 10})).is_err(), "an empty frame");
}
