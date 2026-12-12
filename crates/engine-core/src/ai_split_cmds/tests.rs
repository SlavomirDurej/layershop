use std::sync::{Arc, Mutex};

use photocraft_aigen::{Request, Response, Transport};
use photocraft_codecs::{ChannelLayout, EncodeOptions, Format, Image};
use photocraft_geom::Rect;
use serde_json::{Value, json};

use super::padded_to;
use crate::Session;

const W: u32 = 80;
const H: u32 = 40;

/// A Google that splits what it is sent into a flat green background and, above it, the part of
/// the picture inside a box (as shares of the picture) on transparency, answering at half the
/// size it was sent. `paint` replaces that part's colour (a model that redrew the object);
/// `tint` makes the background the picture lighter by that much everywhere, the object's part
/// filled in perfectly (a model whose background is a shade off, as Nano Banana 3's was);
/// `lift` paints the shadow in [`SHADE`] out of the background and leaves it off the object (a
/// model that dropped the shadow, as Nano Banana 3 did on a live split); with `own_shadow` too,
/// it draws the near half of that shadow on the object's layer, far fainter than it is (as it
/// drew a mug's on another picture).
struct FakeGoogle {
    paint: Option<[u8; 3]>,
    tint: Option<u8>,
    lift: bool,
    own_shadow: bool,
    /// How much light the shadow lets through, each channel.
    shade: [f32; 3],
    sent: Mutex<Vec<Value>>,
}

const BOX: [f32; 4] = [0.25, 0.3, 0.6, 0.7];
const FILL: [u8; 3] = [10, 200, 10];
/// A shadow beside the box, on its right (as shares of the picture), and how much light it lets
/// through.
const SHADE: [f32; 4] = [BOX[2], BOX[1], BOX[2] + 0.1, BOX[3]];
const SHADE_LIGHT: f32 = 0.6;
/// The alpha of the shadow the fake draws with `own_shadow`: a third of the picture's.
const FAINT: u8 = 34;

fn png(w: u32, h: u32, layout: ChannelLayout, data: Vec<u8>) -> String {
    let bytes = photocraft_codecs::encode(&Image::from_u8(w, h, layout, data).unwrap(), Format::Png, &EncodeOptions::default()).unwrap();
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes)
}

fn picture(part: &Value) -> Image {
    let bytes = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, part["data"].as_str().unwrap()).unwrap();
    photocraft_codecs::decode(&bytes).unwrap()
}

impl Transport for FakeGoogle {
    fn send(&self, r: &Request) -> photocraft_aigen::Result<Response> {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        let sent = picture(&body["input"][0]);
        self.sent.lock().unwrap().push(body);
        let (sw, sh) = sent.dimensions();
        let rgb = sent.to_rgba8();
        let (w, h) = (sw / 2, sh / 2);
        let in_box = |i: u32| {
            let (fx, fy) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
            (BOX[0]..BOX[2]).contains(&fx) && (BOX[1]..BOX[3]).contains(&fy)
        };
        let in_shade = |i: u32| {
            let (fx, fy) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
            (SHADE[0]..SHADE[2]).contains(&fx) && (SHADE[1]..SHADE[3]).contains(&fy)
        };
        let sent_at = |i: u32| {
            let at = (((i / w) * 2 * sw + (i % w) * 2) * 4) as usize;
            let px = [rgb[at], rgb[at + 1], rgb[at + 2]];
            if self.lift && in_shade(i) { [0, 1, 2].map(|c| (f32::from(px[c]) / self.shade[c]).round().min(255.0) as u8) } else { px }
        };
        // The background: the picture, with the object painted out.
        let background: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let [r, g, b] = match self.tint {
                    Some(t) => sent_at(i).map(|v| v.saturating_add(t)),
                    None if in_box(i) => FILL,
                    None => sent_at(i),
                };
                [r, g, b, 255]
            })
            .collect();
        let object: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                if in_box(i) {
                    let [r, g, b] = self.paint.unwrap_or(sent_at(i));
                    [r, g, b, 255]
                } else if self.own_shadow && in_shade(i) && ((i % w) as f32 / w as f32) < (SHADE[0] + SHADE[2]) / 2.0 {
                    [0, 0, 0, FAINT]
                } else {
                    [0, 0, 0, 0]
                }
            })
            .collect();
        let image = |data| json!({"type": "image", "mime_type": "image/png", "data": png(w, h, ChannelLayout::Rgba, data)});
        let usage = json!({"total_input_tokens": 1150, "total_output_tokens": 2240, "total_thought_tokens": 4000,
            "output_tokens_by_modality": [{"modality": "image", "tokens": 2240}]});
        let answer = json!({"steps": [{"type": "model_output", "content": [image(background), image(object)]}], "usage": usage});
        Ok(Response { status: 200, body: answer.to_string().into_bytes() })
    }
}

/// A document whose picture is a smooth ramp: red across, green down.
fn session(google: &Arc<FakeGoogle>) -> Session {
    let mut s = crate::install::session();
    s.ai.transport = Some(google.clone());
    s.execute("file.new", json!({"width": W, "height": H, "depth": 8})).unwrap();
    s.edit("paint", |doc, _| {
        let bg = doc.layers[0].surface_mut().unwrap();
        let n = bg.channels();
        let px: Vec<f32> = (0..W * H).flat_map(|i| [(i % W) as f32 / W as f32, (i / W) as f32 / H as f32, 0.3, 1.0].into_iter().take(n)).collect();
        bg.write_region(Rect::new(0, 0, W as i32, H as i32), &px);
        Ok(())
    })
    .unwrap();
    s
}

fn with_key(google: &Arc<FakeGoogle>) -> Session {
    let mut s = session(google);
    s.execute("ai.setKey", json!({"provider": "gemini", "key": "test"})).unwrap();
    s
}

/// The RGBA of a layer at a document pixel.
fn rgba(s: &Session, id: u64, x: i32, y: i32) -> [f32; 4] {
    let doc = &s.active().unwrap().doc;
    let layer = doc.walk().into_iter().map(|(_, _, l)| l).find(|l| l.id.0 == id).unwrap();
    let surface = layer.surface().unwrap();
    photocraft_raster::to_rgba(&surface.format(), &surface.read_region(Rect::new(x, y, x + 1, y + 1)))
}

fn original(x: i32, y: i32) -> [f32; 3] {
    [x as f32 / W as f32, y as f32 / H as f32, 0.3]
}

fn near(a: [f32; 4], b: [f32; 3], within: f32) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= within)
}

/// A document pixel well inside the fake's box, and one well outside it, in the padded picture.
fn inside_and_outside(s: &Session) -> ((i32, i32), (i32, i32)) {
    let model = photocraft_aigen::Model::cloud(photocraft_aigen::Provider::Gemini, "NB3", "gemini-nano-banana-3", true);
    let padded = padded_to(Rect::new(0, 0, W as i32, H as i32), photocraft_aigen::cloud::gemini_ratio(&model, W, H));
    let _ = s;
    let at = |fx: f32, fy: f32| (padded.x0 + (fx * padded.width() as f32) as i32, padded.y0 + (fy * padded.height() as f32) as i32);
    (at((BOX[0] + BOX[2]) / 2.0, (BOX[1] + BOX[3]) / 2.0), at(0.9, 0.5))
}

#[test]
fn the_layers_go_in_a_group_above_and_keep_the_original_pixels() {
    let google = Arc::new(FakeGoogle { paint: None, tint: None, lift: false, own_shadow: false, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let mut s = session(&google);
    let e = s.execute("ai.splitLayers", json!({})).unwrap_err().to_string();
    assert!(e.contains("Gemini API key"), "{e}");
    s.execute("ai.setKey", json!({"provider": "gemini", "key": "test"})).unwrap();
    let source = s.active().unwrap().doc.layers[0].id;

    let r = s.execute("ai.splitLayers", json!({"layers": "mug", "size": "1K"})).unwrap();
    assert!(r["cost"].as_f64().is_some_and(|c| c > 0.0), "{r}");
    let names: Vec<&str> = r["layers"].as_array().unwrap().iter().map(|l| l["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Background (filled)", "mug"]);
    assert_eq!(r["redrawn"], json!([]));
    {
        let d = s.active().unwrap();
        let group = d.doc.layer(photocraft_doc::LayerId(r["group"].as_u64().unwrap())).unwrap();
        assert!(group.is_group() && d.active_layer == Some(group.id));
        // Bottom up: the background first.
        assert_eq!(group.children().unwrap().iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), names);
        assert!(!d.doc.layer(source).unwrap().visible, "the layer split is hidden, and kept");
    }
    // The prompt names the layers, from the background up.
    let text = google.sent.lock().unwrap()[0]["input"][1]["text"].as_str().unwrap().to_string();
    assert!(text.contains("(1) the clean background") && text.contains("(2) the mug"), "{text}");

    let (bg, mug) = (r["layers"][0]["id"].as_u64().unwrap(), r["layers"][1]["id"].as_u64().unwrap());
    let ((ix, iy), (ox, oy)) = inside_and_outside(&s);
    // The object keeps the layer's own pixels where it is solid, and is empty elsewhere.
    assert!(near(rgba(&s, mug, ix, iy), original(ix, iy), 1.0 / 255.0), "{:?} against {:?}", rgba(&s, mug, ix, iy), original(ix, iy));
    assert!(rgba(&s, mug, ox, oy)[3] < 0.05);
    // The background is the layer's own where nothing stood, and the model's fill under the object.
    assert!(near(rgba(&s, bg, ox, oy), original(ox, oy), 1.0 / 255.0));
    let fill = FILL.map(|v| f32::from(v) / 255.0);
    assert!(near(rgba(&s, bg, ix, iy), fill, 0.02), "{:?}", rgba(&s, bg, ix, iy));

    s.execute("edit.undo", json!({})).unwrap();
    let d = s.active().unwrap();
    assert_eq!(d.doc.layers.len(), 1, "one undo takes it away");
    assert!(d.doc.layers[0].visible);
}

#[test]
fn the_answer_lands_where_it_was_drawn_through_the_padding() {
    let google = Arc::new(FakeGoogle { paint: None, tint: None, lift: false, own_shadow: false, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let mut s = with_key(&google);
    // The model's own pixels: what it drew over the picture it was sent, put back in place.
    let r = s.execute("ai.splitLayers", json!({"pixels": "model", "size": "1K"})).unwrap();
    let object = r["layers"][1]["id"].as_u64().unwrap();
    let ((ix, iy), _) = inside_and_outside(&s);
    for (dx, dy) in [(0, 0), (-3, -2), (3, 2)] {
        let (x, y) = (ix + dx, iy + dy);
        assert!(near(rgba(&s, object, x, y), original(x, y), 0.02), "at {x},{y}: {:?} against {:?}", rgba(&s, object, x, y), original(x, y));
    }
    // It was sent in a shape it renders, with grey margins where the layer isn't.
    let sent = google.sent.lock().unwrap();
    let image = picture(&sent[0]["input"][0]);
    let (w, h) = image.dimensions();
    let model = photocraft_aigen::Model::cloud(photocraft_aigen::Provider::Gemini, "NB3", "gemini-nano-banana-3", true);
    let (rw, rh) = photocraft_aigen::cloud::gemini_ratio(&model, W, H);
    assert!((f64::from(w) / f64::from(h) - f64::from(rw) / f64::from(rh)).abs() < 0.02, "{w}x{h} against {rw}:{rh}");
    let px = image.to_rgba8();
    let at = |x: u32, y: u32| px[((y * w + x) * 4) as usize..][..3].to_vec();
    assert_eq!(at(w / 2, 1), [128, 128, 128], "a margin is grey");
    assert_ne!(at(w / 2, h / 2), [128, 128, 128]);
    assert!(sent[0]["input"][1]["text"].as_str().unwrap().contains("between 3 and 6"));
}

#[test]
fn a_layer_the_model_redrew_keeps_its_pixels_and_says_so() {
    let google =
        Arc::new(FakeGoogle { paint: Some([250, 0, 250]), tint: None, lift: false, own_shadow: false, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let mut s = with_key(&google);
    let r = s.execute("ai.splitLayers", json!({"layers": ["sign"], "size": "1K"})).unwrap();
    assert_eq!(r["redrawn"], json!(["sign"]));
    let ((ix, iy), _) = inside_and_outside(&s);
    let sign = r["layers"][1]["id"].as_u64().unwrap();
    assert!(near(rgba(&s, sign, ix, iy), [250.0 / 255.0, 0.0, 250.0 / 255.0], 0.02), "{:?}", rgba(&s, sign, ix, iy));
}

#[test]
fn the_fill_is_matched_to_the_picture_around_it() {
    // The model's background is a shade lighter than the picture: its fill under the object
    // would show as a lighter patch once the object is hidden.
    let google = Arc::new(FakeGoogle { paint: None, tint: Some(24), lift: false, own_shadow: false, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let mut s = with_key(&google);
    let r = s.execute("ai.splitLayers", json!({"layers": "mug", "size": "1K"})).unwrap();
    assert_eq!(r["redrawn"], json!([]));
    let bg = r["layers"][0]["id"].as_u64().unwrap();
    let ((ix, iy), (ox, oy)) = inside_and_outside(&s);
    // Where nothing stood it is the layer's own; under the object it meets it.
    assert!(near(rgba(&s, bg, ox, oy), original(ox, oy), 1.0 / 255.0));
    for (dx, dy) in [(0, 0), (-4, 0), (4, 2)] {
        let (x, y) = (ix + dx, iy + dy);
        assert!(near(rgba(&s, bg, x, y), original(x, y), 0.03), "at {x},{y}: {:?} against {:?}", rgba(&s, bg, x, y), original(x, y));
    }
}

/// The padded picture's shares (`fx`, `fy`) as a document pixel.
fn at_share(fx: f32, fy: f32) -> (i32, i32) {
    let model = photocraft_aigen::Model::cloud(photocraft_aigen::Provider::Gemini, "NB3", "gemini-nano-banana-3", true);
    let padded = padded_to(Rect::new(0, 0, W as i32, H as i32), photocraft_aigen::cloud::gemini_ratio(&model, W, H));
    (padded.x0 + (fx * padded.width() as f32) as i32, padded.y0 + (fy * padded.height() as f32) as i32)
}

/// A session whose picture has the box's shadow beside it, and the shadow's corners.
fn shaded(google: &Arc<FakeGoogle>) -> (Session, (i32, i32), (i32, i32)) {
    let mut s = with_key(google);
    let ((x0, y0), (x1, y1)) = (at_share(SHADE[0], SHADE[1]), at_share(SHADE[2], SHADE[3]));
    s.edit("shade", |doc, _| {
        let bg = doc.layers[0].surface_mut().unwrap();
        let area = Rect::new(x0, y0, x1, y1);
        let n = bg.channels();
        let mut px = bg.read_region(area);
        for p in px.chunks_exact_mut(n) {
            p.iter_mut().take(3).zip(google.shade).for_each(|(v, light)| *v *= light);
        }
        bg.write_region(area, &px);
        Ok(())
    })
    .unwrap();
    (s, (x0, y0), (x1, y1))
}

#[test]
fn a_shadow_the_model_left_out_goes_on_its_object() {
    let google = Arc::new(FakeGoogle { paint: None, tint: None, lift: true, own_shadow: false, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let (mut s, (x0, y0), (x1, y1)) = shaded(&google);
    let r = s.execute("ai.splitLayers", json!({"layers": "mug", "size": "1K"})).unwrap();
    assert_eq!(r["shadows"], json!(["mug"]), "{r}");
    let (bg, mug) = (r["layers"][0]["id"].as_u64().unwrap(), r["layers"][1]["id"].as_u64().unwrap());
    let (x, y) = ((x0 + x1) / 2, (y0 + y1) / 2);
    // The object's layer has the shadow, dark and partly see-through; the background has it taken off.
    let shadow = rgba(&s, mug, x, y);
    assert!((0.2..0.6).contains(&shadow[3]) && shadow[0] < 0.05, "{shadow:?}");
    let ground = rgba(&s, bg, x, y);
    assert!(near(ground, original(x, y), 0.06), "{ground:?} against {:?}", original(x, y));
    // Stacked, they are the picture again.
    let stacked = [0, 1, 2].map(|c| ground[c] * (1.0 - shadow[3]) + shadow[c] * shadow[3]);
    assert!(near([stacked[0], stacked[1], stacked[2], 1.0], original(x, y).map(|v| v * SHADE_LIGHT), 0.02), "{stacked:?}");
    // Away from the object there is none.
    let ((_, _), (ox, oy)) = inside_and_outside(&s);
    assert!(rgba(&s, mug, ox, oy)[3] < 0.02);
}

#[test]
fn a_shadow_the_model_drew_is_made_as_dark_and_long_as_the_pictures() {
    let google = Arc::new(FakeGoogle { paint: None, tint: None, lift: true, own_shadow: true, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let (mut s, (x0, y0), (x1, y1)) = shaded(&google);
    let r = s.execute("ai.splitLayers", json!({"layers": "mug", "size": "1K"})).unwrap();
    assert_eq!(r["shadows"], json!(["mug"]), "{r}");
    let (bg, mug) = (r["layers"][0]["id"].as_u64().unwrap(), r["layers"][1]["id"].as_u64().unwrap());
    let y = (y0 + y1) / 2;
    // Where the model drew its faint shadow, and past where it ends, the layer's shadow is as
    // dark as the picture's (once, not on top of the model's); the background is without it, and
    // the two stacked are the picture. (Each half is a few pixels across, about the width the
    // brightness is compared over, hence the margins.)
    for x in [x0 + 1, x1 - 3] {
        let shadow = rgba(&s, mug, x, y);
        assert!((shadow[3] - (1.0 - SHADE_LIGHT)).abs() < 0.08 && shadow[0] < 0.05, "at {x}: {shadow:?}");
        let ground = rgba(&s, bg, x, y);
        assert!(near(ground, original(x, y), 0.08), "at {x}: {ground:?} against {:?}", original(x, y));
        let stacked = [0, 1, 2].map(|c| ground[c] * (1.0 - shadow[3]) + shadow[c] * shadow[3]);
        assert!(near([stacked[0], stacked[1], stacked[2], 1.0], original(x, y).map(|v| v * SHADE_LIGHT), 0.05), "at {x}: {stacked:?}");
    }
}

#[test]
fn a_deep_shadow_of_another_colour_leaves_the_ground_its_own() {
    // Deep in a shadow the light is the floor's own, thrown back: warmer than the light that
    // casts it, so the shadow is tinted, not only darker. Lifting it would leave the background
    // in that tint once the object is moved.
    let shade = [0.5, 0.3, 0.2];
    let google = Arc::new(FakeGoogle { paint: None, tint: None, lift: true, own_shadow: false, shade, sent: Mutex::new(Vec::new()) });
    let (mut s, (x0, y0), (x1, y1)) = shaded(&google);
    let r = s.execute("ai.splitLayers", json!({"layers": "mug", "size": "1K"})).unwrap();
    assert_eq!(r["shadows"], json!(["mug"]), "{r}");
    let (bg, mug) = (r["layers"][0]["id"].as_u64().unwrap(), r["layers"][1]["id"].as_u64().unwrap());
    let (x, y) = ((x0 + x1) / 2, (y0 + y1) / 2);
    let ground = rgba(&s, bg, x, y);
    assert!(near(ground, original(x, y), 0.06), "{ground:?} against {:?}", original(x, y));
    // The shadow carries the tint, and the two stacked are the picture.
    let shadow = rgba(&s, mug, x, y);
    assert!(shadow[3] > 0.5, "{shadow:?}");
    let stacked = [0, 1, 2].map(|c| ground[c] * (1.0 - shadow[3]) + shadow[c] * shadow[3]);
    let shaded = [0, 1, 2].map(|c| original(x, y)[c] * shade[c]);
    assert!(near([stacked[0], stacked[1], stacked[2], 1.0], shaded, 0.03), "{stacked:?} against {shaded:?}");
}

#[test]
fn bad_params_are_refused_and_nothing_is_sent() {
    let google = Arc::new(FakeGoogle { paint: None, tint: None, lift: false, own_shadow: false, shade: [SHADE_LIGHT; 3], sent: Mutex::new(Vec::new()) });
    let mut s = with_key(&google);
    for p in [
        json!({"count": 9}),
        json!({"count": "some"}),
        json!({"layers": ["a", "b", "c", "d", "e", "f"]}),
        json!({"layers": [1, 2]}),
        json!({"layers": "x".repeat(200)}),
        json!({"pixels": "mine"}),
        json!({"size": "4K"}),
        json!({"layer": 999_999}),
    ] {
        assert!(s.execute("ai.splitLayers", p.clone()).is_err(), "{p}");
    }
    assert!(google.sent.lock().unwrap().is_empty());
    assert_eq!(s.active().unwrap().doc.layers.len(), 1);
}

#[test]
fn padding_grows_the_short_side_about_the_centre() {
    let area = Rect::new(10, 20, 110, 70);
    let wide = padded_to(area, (16, 9));
    assert!(wide.contains_rect(&area) && wide.width() == area.width() && wide.height() > area.height());
    assert!((f64::from(wide.width()) / f64::from(wide.height()) - 16.0 / 9.0).abs() < 0.03);
    let tall = padded_to(area, (1, 1));
    assert!(tall.contains_rect(&area) && tall.width() == tall.height());
    assert!((area.y0 - tall.y0 - (tall.y1 - area.y1)).abs() <= 1, "centred: {tall:?}");
}
