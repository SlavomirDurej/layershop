//! Split a picture into layers with Nano Banana 3 through the engine, without the app: the same
//! `ai.splitLayers` the AI Gen panel's Split runs, against Google's live API (billed: about $0.29
//! for five layers at 2K).
//!
//! ```sh
//! GEMINI_API_KEY=… cargo run -p photocraft-engine --example ai_split -- photo.jpg out-dir ["mug, plant, sign"] [original|model] [1K|2K]
//! ```
//!
//! Every answer is saved in the output folder (`answer-0.json`, …); `REPLAY=<folder>` answers
//! from a folder's saved answers instead of calling Google (free), to try the placing again.
//!
//! Writes each layer of the group as a PNG (`00-background-filled.png`, …), the group flattened
//! (`stacked.png`), the original (`original.png`), and `result.json`; prints how far the stacked
//! layers are from the original.
use std::sync::Arc;

use std::sync::Mutex;

use photocraft_aigen::{Request, Response, Transport, UreqTransport};
use photocraft_codecs::{ChannelLayout, EncodeOptions, Format, Image};
use photocraft_engine::Session;
use serde_json::{Value, json};

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

/// Google, with each answer saved; or, with `replay`, the saved answers in turn.
struct Recorded {
    live: Option<UreqTransport>,
    folder: std::path::PathBuf,
    next: Mutex<usize>,
}

impl Transport for Recorded {
    fn send(&self, request: &Request) -> photocraft_aigen::Result<Response> {
        let mut next = self.next.lock().map_err(|_| photocraft_aigen::Error::Network("poisoned".into()))?;
        let path = self.folder.join(format!("answer-{next}.json"));
        *next += 1;
        match &self.live {
            Some(live) => {
                let response = live.send(request)?;
                let saved = serde_json::json!({"status": response.status, "body": String::from_utf8_lossy(&response.body)});
                std::fs::write(&path, saved.to_string()).map_err(|e| photocraft_aigen::Error::Network(e.to_string()))?;
                Ok(response)
            }
            None => {
                let saved: Value = serde_json::from_slice(&std::fs::read(&path).map_err(|e| photocraft_aigen::Error::Network(format!("{}: {e}", path.display())))?)
                    .map_err(|e| photocraft_aigen::Error::Network(e.to_string()))?;
                Ok(Response { status: saved["status"].as_u64().unwrap_or(0) as u16, body: saved["body"].as_str().unwrap_or("").as_bytes().to_vec() })
            }
        }
    }
}

fn png(path: &std::path::Path, w: u32, h: u32, rgba: &[[f32; 4]]) -> Result<(), String> {
    let bytes: Vec<u8> = rgba.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect();
    let image = Image::from_u8(w, h, ChannelLayout::Rgba, bytes).map_err(|e| e.to_string())?;
    let data = photocraft_codecs::encode(&image, Format::Png, &EncodeOptions::default()).map_err(|e| e.to_string())?;
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

/// `inspect a.png [b.png]`: how much of a picture is see-through, and, with a second one, how far
/// its colours are from it where both are solid.
fn inspect(args: &[String]) -> Result<(), String> {
    let load = |p: &String| -> Result<(u32, u32, Vec<u8>), String> {
        let image = photocraft_codecs::decode(&std::fs::read(p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| e.to_string())?;
        let (w, h) = image.dimensions();
        Ok((w, h, image.to_rgba8()))
    };
    let (w, h, a) = load(args.first().ok_or("missing the picture")?)?;
    let n = (w * h) as usize;
    let mut buckets = [0usize; 5];
    for px in a.as_chunks::<4>().0 {
        let k = match px[3] {
            255 => 0,
            200..=254 => 1,
            50..=199 => 2,
            1..=49 => 3,
            0 => 4,
        };
        buckets[k] += 1;
    }
    let pct = |c: usize| c as f64 * 100.0 / n as f64;
    println!("{w}x{h}: alpha 255 {:.2}%, 200-254 {:.2}%, 50-199 {:.2}%, 1-49 {:.2}%, 0 {:.2}%", pct(buckets[0]), pct(buckets[1]), pct(buckets[2]), pct(buckets[3]), pct(buckets[4]));
    if let Some(other) = args.get(1) {
        let (_, _, b) = load(other)?;
        let (mut sum, mut far, mut m) = (0.0f64, 0usize, 0usize);
        for (p, q) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
            if p[3] == 255 && q[3] == 255 {
                let d = (0..3).map(|c| f64::from((i16::from(p[c]) - i16::from(q[c])).unsigned_abs())).sum::<f64>() / 3.0;
                sum += d;
                far += usize::from(d > 24.0);
                m += 1;
            }
        }
        println!("vs {other}: mean {:.2}/255 over {m} solid pixels, {:.2}% off by more than 24/255", sum / m.max(1) as f64, far as f64 * 100.0 / m.max(1) as f64);
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("inspect") {
        return inspect(&args[1..]);
    }
    // `crop x,y,w,h out.png a.png b.png …`: the same part of each, side by side, over light grey.
    if args.first().map(String::as_str) == Some("crop") {
        let r: Vec<u32> = args.get(1).ok_or("missing x,y,w,h")?.split(',').filter_map(|v| v.parse().ok()).collect();
        let [x, y, cw, ch] = r[..] else { return Err("x,y,w,h".into()) };
        let pictures = &args[3..];
        let mut out = vec![[0.0f32; 4]; (cw as usize * pictures.len()) * ch as usize];
        let stride = cw as usize * pictures.len();
        for (k, p) in pictures.iter().enumerate() {
            let image = photocraft_codecs::decode(&std::fs::read(p).map_err(|e| format!("{p}: {e}"))?).map_err(|e| e.to_string())?;
            let (w, _) = image.dimensions();
            let px = image.to_rgba8();
            for j in 0..ch {
                for i in 0..cw {
                    let at = (((y + j) * w + x + i) * 4) as usize;
                    let a = f32::from(px[at + 3]) / 255.0;
                    let rgb = [0, 1, 2].map(|c| f32::from(px[at + c]) / 255.0 * a + 0.8 * (1.0 - a));
                    out[j as usize * stride + k * cw as usize + i as usize] = [rgb[0], rgb[1], rgb[2], 1.0];
                }
            }
        }
        return png(std::path::Path::new(args.get(2).ok_or("missing out.png")?), stride as u32, ch, &out);
    }
    let arg = |i: usize, what: &str| args.get(i).cloned().ok_or_else(|| format!("missing {what}"));
    let (image, out) = (arg(0, "the picture")?, std::path::PathBuf::from(arg(1, "the output folder")?));
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let replay = std::env::var("REPLAY").ok();
    let key = match &replay {
        Some(_) => "replay".to_string(),
        None => std::env::var("GEMINI_API_KEY").map_err(|_| "set GEMINI_API_KEY (or REPLAY)".to_string())?,
    };
    let transport = Recorded {
        live: replay.is_none().then(UreqTransport::new),
        folder: replay.map_or_else(|| out.clone(), std::path::PathBuf::from),
        next: Mutex::new(0),
    };

    let mut s = Session::new();
    s.ai.transport = Some(Arc::new(transport));
    let run = |s: &mut Session, id: &str, params| s.execute(id, params).map_err(|e| format!("{id}: {e}"));
    run(&mut s, "ai.setKey", json!({"provider": "gemini", "key": key}))?;
    run(&mut s, "file.openAs", json!({"path": image}))?;
    let mut params = json!({"pixels": args.get(3).map_or("original", String::as_str), "size": args.get(4).map_or("2K", String::as_str)});
    if let Some(names) = args.get(2).filter(|n| !n.trim().is_empty()) {
        params["layers"] = json!(names);
    }
    let started = std::time::Instant::now();
    let result: Value = run(&mut s, "ai.splitLayers", params)?;
    println!("{result}\ntook {:.1} s", started.elapsed().as_secs_f64());
    std::fs::write(out.join("result.json"), serde_json::to_string_pretty(&result).unwrap_or_default()).map_err(|e| e.to_string())?;

    let d = s.active().ok_or("no document")?;
    let bounds = d.doc.bounds();
    let (w, h) = (bounds.width(), bounds.height());
    let read = |l: &photocraft_doc::Layer| -> Vec<[f32; 4]> {
        let Some(surface) = l.surface() else { return vec![[0.0; 4]; (w * h) as usize] };
        let fmt = surface.format();
        surface.read_region(bounds).chunks_exact(fmt.channels()).map(|px| photocraft_raster::to_rgba(&fmt, px)).collect()
    };
    let source = d.doc.layer(photocraft_doc::LayerId(result["source"].as_u64().ok_or("no source")?)).ok_or("no source layer")?;
    let original = read(source);
    png(&out.join("original.png"), w, h, &original)?;
    let mut stacked = vec![[0.0f32; 4]; original.len()];
    for (i, entry) in result["layers"].as_array().ok_or("no layers")?.iter().enumerate() {
        let id = photocraft_doc::LayerId(entry["id"].as_u64().ok_or("no layer id")?);
        let layer = d.doc.layer(id).ok_or("a layer is missing")?;
        let px = read(layer);
        let name: String = entry["name"].as_str().unwrap_or("layer").chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        png(&out.join(format!("{i:02}-{}.png", name.trim_matches('-'))), w, h, &px)?;
        // Source-over, straight alpha.
        for (dst, src) in stacked.iter_mut().zip(&px) {
            let a = src[3] + dst[3] * (1.0 - src[3]);
            if a > 0.0 {
                for c in 0..3 {
                    dst[c] = (src[c] * src[3] + dst[c] * dst[3] * (1.0 - src[3])) / a;
                }
            }
            dst[3] = a;
        }
    }
    png(&out.join("stacked.png"), w, h, &stacked)?;
    let diffs: Vec<f32> = stacked.iter().zip(&original).map(|(s, o)| (0..3).map(|c| (s[c] - o[c]).abs()).sum::<f32>() / 3.0).collect();
    let mean = diffs.iter().sum::<f32>() / diffs.len().max(1) as f32;
    let far = diffs.iter().filter(|d| **d > 32.0 / 255.0).count() as f64 / diffs.len().max(1) as f64;
    let exact = diffs.iter().filter(|d| **d < 1.5 / 255.0).count() as f64 / diffs.len().max(1) as f64;
    println!("stacked vs original: mean {:.2}/255, {:.1}% within 1/255, {:.2}% off by more than 32/255", mean * 255.0, exact * 100.0, far * 100.0);
    println!("wrote {}", out.display());
    Ok(())
}
