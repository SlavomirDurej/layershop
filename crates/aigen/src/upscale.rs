//! Upscaling on the local engine (ComfyUI), with nodes that ship with it.
//!
//! Three kinds of model make a picture larger:
//!
//! - **Upscaling networks** (Real-ESRGAN, Phips' Nomos models, UltraSharp V2) run in one pass on
//!   `ImageUpscaleWithModel`. They are fast and never invent a face: what they add is edge and
//!   texture. Each has a scale of its own (all here are 4×); a smaller one is the 4× answer
//!   scaled down on the engine.
//! - **SeedVR2** restores as it enlarges: a diffusion model that takes one step, so it adds real
//!   detail and stays close to the picture. Its colours are matched back to the picture's own.
//! - **SUPIR** paints new texture with SDXL under the picture's control: the most detail, and the
//!   most change. It is optional and non-commercial.
//!
//! The engine sends one tile at a time ([`tile_side`]): a whole picture at four times its size
//! would be too large for the graphics card and for one answer. Only weights are installed; the
//! files are pinned with checksums in the Local AI setup's manifest.
//!
//! The way the picture is sent and transparency rebuilt follows Daniel's upscale proposal
//! (PR #13 of the fork), with his permission.

use std::time::Duration;

use serde_json::{Value, json};

use crate::bg_removal::Shared;
use crate::comfy::{self, History};
use crate::{Control, Error, Request, Result, Transport};

/// The model used when none is named.
pub const DEFAULT: &str = "seedvr2-3b";
/// The scales offered.
pub const SCALES: [u32; 3] = [2, 3, 4];
/// A tile's sides are multiples of this, before scaling: SeedVR2 pads to 16 and SDXL's latent
/// is an eighth of the picture, so neither changes the size of what it is sent.
pub const STEP: u32 = 16;

/// How long one tile may take, the model's first load from disk included.
const TIMEOUT: Duration = Duration::from_secs(900);
/// How often the engine is asked whether the tile is ready.
const POLL: Duration = Duration::from_millis(250);
/// Failed polls in a row before the engine is taken for lost.
const MAX_POLL_FAILURES: u32 = 20;
/// The id the engine's queue knows these requests by.
const CLIENT: &str = "photocraft-upscale";
/// The name a tile is uploaded under (overwritten by the next one).
const UPLOAD: &str = "photocraft_upscale.png";
/// The seed every tile is rendered with, so neighbouring tiles agree.
const SEED: u64 = 42;
/// What SUPIR is asked for, the same for every picture: it describes quality, not content.
const SUPIR_PROMPT: &str = "high quality, highly detailed, sharp focus, clean, natural texture, professional photograph";
const SUPIR_NEGATIVE: &str = "blurry, low quality, out of focus, jpeg artifacts, noise, oversmoothed, painting, cartoon, deformed, watermark, text";

/// How a model makes the picture larger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An upscaling network on `ImageUpscaleWithModel`, at this scale of its own.
    Network(u32),
    /// SeedVR2 on its own nodes: one step of a diffusion model, any scale.
    SeedVr2,
    /// SUPIR's control on SDXL: thirty steps, any scale.
    Supir,
}

/// A model upscaling can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpscaleModel {
    pub id: &'static str,
    pub name: &'static str,
    /// What it is for, as the panel and the settings say it.
    pub role: &'static str,
    pub kind: Kind,
    /// Its folder among the engine's models.
    pub folder: &'static str,
    pub file: &'static str,
    /// The file's size in bytes.
    pub size: u64,
    pub licence: &'static str,
    pub licence_url: &'static str,
    /// The maker's page for the model.
    pub page: &'static str,
    /// Files it runs with that other models may use too.
    pub shared: &'static [Shared],
    /// Its licence allows only non-commercial use: it is offered, never chosen for anyone.
    pub non_commercial: bool,
}

impl UpscaleModel {
    /// Its file's key in the Local AI setup's manifest.
    pub fn manifest_key(&self) -> String {
        format!("{}/{}", self.folder, self.file)
    }

    /// Is it a diffusion model: slower, with more detail of its own?
    pub fn restores(&self) -> bool {
        !matches!(self.kind, Kind::Network(_))
    }
}

/// SeedVR2's video autoencoder, which both sizes use.
const SEEDVR2_VAE: [Shared; 1] = [Shared { folder: "vae", file: "seedvr2_ema_vae_fp16.safetensors", size: 501_324_814 }];
/// The SDXL checkpoint SUPIR controls.
const SUPIR_BASE: [Shared; 1] = [Shared { folder: "checkpoints", file: "sd_xl_base_1.0.safetensors", size: 6_938_078_334 }];

/// Every model, in the order the panel and the settings list them: the free ones first, the
/// default at their head.
pub const MODELS: [UpscaleModel; 8] = [
    UpscaleModel {
        id: DEFAULT,
        name: "SeedVR2 3B",
        role: "Photos: restores real detail and keeps faces as they are. The best for its size.",
        kind: Kind::SeedVr2,
        folder: "diffusion_models",
        file: "seedvr2_3b_int8_convrot.safetensors",
        size: 3_458_259_704,
        licence: "Apache-2.0",
        licence_url: "https://huggingface.co/ByteDance-Seed/SeedVR2-3B",
        page: "https://github.com/ByteDance-Seed/SeedVR",
        shared: &SEEDVR2_VAE,
        non_commercial: false,
    },
    UpscaleModel {
        id: "seedvr2-7b",
        name: "SeedVR2 7B",
        role: "Photos: the most faithful restoration. Needs a card with 12 GB or more.",
        kind: Kind::SeedVr2,
        folder: "diffusion_models",
        file: "seedvr2_7b_int8_convrot.safetensors",
        size: 8_334_897_976,
        licence: "Apache-2.0",
        licence_url: "https://huggingface.co/ByteDance-Seed/SeedVR2-7B",
        page: "https://github.com/ByteDance-Seed/SeedVR",
        shared: &SEEDVR2_VAE,
        non_commercial: false,
    },
    UpscaleModel {
        id: "nomos-webphoto",
        name: "Nomos WebPhoto",
        role: "Photos from the web or a phone: cleans compression and noise. Fast.",
        kind: Kind::Network(4),
        folder: "upscale_models",
        file: "4xNomosWebPhoto_RealPLKSR.safetensors",
        size: 29_590_440,
        licence: "CC-BY-4.0",
        licence_url: "https://huggingface.co/Phips/4xNomosWebPhoto_RealPLKSR",
        page: "https://huggingface.co/Phips/4xNomosWebPhoto_RealPLKSR",
        shared: &[],
        non_commercial: false,
    },
    UpscaleModel {
        id: "nomos-hat",
        name: "Nomos HAT-L",
        role: "Clean photos: the sharpest of the fast ones, slower than they are.",
        kind: Kind::Network(4),
        folder: "upscale_models",
        file: "4xNomos8kSCHAT-L.safetensors",
        size: 165_299_372,
        licence: "CC-BY-4.0",
        licence_url: "https://huggingface.co/Phips/4xNomos8kSCHAT-L",
        page: "https://huggingface.co/Phips/4xNomos8kSCHAT-L",
        shared: &[],
        non_commercial: false,
    },
    UpscaleModel {
        id: "realesrgan",
        name: "Real-ESRGAN x4plus",
        role: "Anything, quickly, on a small card.",
        kind: Kind::Network(4),
        folder: "upscale_models",
        file: "RealESRGAN_x4plus.safetensors",
        size: 66_857_836,
        licence: "BSD-3-Clause",
        licence_url: "https://github.com/xinntao/Real-ESRGAN/blob/master/LICENSE",
        page: "https://github.com/xinntao/Real-ESRGAN",
        shared: &[],
        non_commercial: false,
    },
    UpscaleModel {
        id: "nomos-span",
        name: "NomosUni SPAN",
        role: "The fastest and smallest: a quick look, or a slow computer.",
        kind: Kind::Network(4),
        folder: "upscale_models",
        file: "4xNomosUni_span_multijpg.safetensors",
        size: 4_492_232,
        licence: "CC-BY-4.0",
        licence_url: "https://huggingface.co/Phips/4xNomosUni_span_multijpg",
        page: "https://huggingface.co/Phips/4xNomosUni_span_multijpg",
        shared: &[],
        non_commercial: false,
    },
    UpscaleModel {
        id: "ultrasharp-v2",
        name: "UltraSharp V2",
        role: "AI art, illustrations and renders: crisp lines and detail. Non-commercial use only.",
        kind: Kind::Network(4),
        folder: "upscale_models",
        file: "4x-UltraSharpV2.safetensors",
        size: 139_792_588,
        licence: "CC BY-NC-SA 4.0",
        licence_url: "https://huggingface.co/Kim2091/UltraSharpV2",
        page: "https://huggingface.co/Kim2091/UltraSharpV2",
        shared: &[],
        non_commercial: true,
    },
    UpscaleModel {
        id: "supir",
        name: "SUPIR",
        role: "Invents new texture with SDXL: the most detail, and it can change faces. Slow. Non-commercial use only.",
        kind: Kind::Supir,
        folder: "model_patches",
        file: "SUPIR-v0Q_fp16.safetensors",
        size: 2_664_858_464,
        licence: "SUPIR licence (non-commercial)",
        licence_url: "https://github.com/Fanghua-Yu/SUPIR/blob/master/LICENSE",
        page: "https://github.com/Fanghua-Yu/SUPIR",
        shared: &SUPIR_BASE,
        non_commercial: true,
    },
];

/// The model with this id.
pub fn find(id: &str) -> Option<&'static UpscaleModel> {
    MODELS.iter().find(|m| m.id == id.trim())
}

/// The longest side of a tile `model` is sent at `scale`, a multiple of [`STEP`]: as much as the
/// model's answer may be on a side. A network's engine node tiles again on its own, so a network
/// is sent more; a diffusion model works on the whole tile at once.
pub fn tile_side(model: &UpscaleModel, scale: u32) -> u32 {
    let answer = match model.kind {
        Kind::Network(_) => 4096,
        Kind::SeedVr2 => 2048,
        Kind::Supir => 1280,
    };
    ((answer / scale.max(1)) / STEP * STEP).max(STEP * 4)
}

/// How far tiles overlap, in pixels of the picture sent: their seams are blended across it.
pub fn overlap(model: &UpscaleModel) -> u32 {
    if model.restores() { 32 } else { 16 }
}

/// `node`'s output, as the API format links it.
fn link(node: &str, slot: u32) -> Value {
    json!([node, slot])
}

/// The picture at `from` resized with Lanczos to `scale` times `size`.
fn resized(size: (u32, u32), scale: u32, from: Value) -> Value {
    json!({"class_type": "ImageScale", "inputs": {"image": from, "upscale_method": "lanczos", "width": size.0 * scale, "height": size.1 * scale, "crop": "disabled"}})
}

/// The workflow that makes the uploaded `image`, which is `size`, `scale` times larger with
/// `model`. Its one output is the picture at exactly that size.
pub fn workflow(model: &UpscaleModel, image: &str, size: (u32, u32), scale: u32) -> Value {
    let mut nodes = json!({"1": {"class_type": "LoadImage", "inputs": {"image": image}}});
    let out = match model.kind {
        Kind::Network(own) => {
            nodes["2"] = json!({"class_type": "UpscaleModelLoader", "inputs": {"model_name": model.file}});
            nodes["3"] = json!({"class_type": "ImageUpscaleWithModel", "inputs": {"upscale_model": link("2", 0), "image": link("1", 0)}});
            if own == scale {
                "3"
            } else {
                // The network's answer is `own` times larger: Lanczos takes it to `scale`.
                nodes["4"] = resized(size, scale, link("3", 0));
                "4"
            }
        }
        Kind::SeedVr2 => {
            let vae = model.shared[0].file;
            let tiled = |inputs: Value| {
                let mut i = inputs;
                for (k, v) in [("tile_size", 512), ("overlap", 128), ("temporal_size", 4096), ("temporal_overlap", 8)] {
                    i[k] = json!(v);
                }
                i
            };
            nodes["2"] = json!({"class_type": "UNETLoader", "inputs": {"unet_name": model.file, "weight_dtype": "default"}});
            nodes["3"] = json!({"class_type": "VAELoader", "inputs": {"vae_name": vae}});
            nodes["4"] = resized(size, scale, link("1", 0));
            nodes["5"] = json!({"class_type": "SeedVR2Preprocess", "inputs": {"resized_images": link("4", 0)}});
            nodes["6"] = json!({"class_type": "VAEEncodeTiled", "inputs": tiled(json!({"pixels": link("5", 0), "vae": link("3", 0)}))});
            nodes["7"] = json!({"class_type": "SeedVR2Conditioning", "inputs": {"model": link("2", 0), "vae_conditioning": link("6", 0)}});
            nodes["8"] = json!({"class_type": "KSampler", "inputs": {
                "model": link("2", 0), "positive": link("7", 0), "negative": link("7", 1), "latent_image": link("6", 0),
                "seed": SEED, "steps": 1, "cfg": 1.0, "sampler_name": "euler", "scheduler": "simple", "denoise": 1.0,
            }});
            nodes["9"] = json!({"class_type": "VAEDecodeTiled", "inputs": tiled(json!({"samples": link("8", 0), "vae": link("3", 0)}))});
            // Lab keeps every tile's colours on the picture's own, so tiles agree at their seams.
            nodes["10"] = json!({"class_type": "SeedVR2PostProcessing", "inputs": {"images": link("9", 0), "original_resized_images": link("4", 0), "color_correction_method": "lab"}});
            "10"
        }
        Kind::Supir => {
            let base = model.shared[0].file;
            nodes["2"] = json!({"class_type": "CheckpointLoaderSimple", "inputs": {"ckpt_name": base}});
            nodes["3"] = json!({"class_type": "ModelPatchLoader", "inputs": {"name": model.file}});
            nodes["4"] = resized(size, scale, link("1", 0));
            nodes["5"] = json!({"class_type": "SUPIRApply", "inputs": {
                "model": link("2", 0), "model_patch": link("3", 0), "vae": link("2", 2), "image": link("4", 0),
                "strength_start": 1.0, "strength_end": 1.0, "restore_cfg": 4.0, "restore_cfg_s_tmin": 0.05,
            }});
            nodes["6"] = json!({"class_type": "CLIPTextEncode", "inputs": {"text": SUPIR_PROMPT, "clip": link("2", 1)}});
            nodes["7"] = json!({"class_type": "CLIPTextEncode", "inputs": {"text": SUPIR_NEGATIVE, "clip": link("2", 1)}});
            nodes["8"] = json!({"class_type": "VAEEncode", "inputs": {"pixels": link("4", 0), "vae": link("2", 2)}});
            nodes["9"] = json!({"class_type": "KSampler", "inputs": {
                "model": link("5", 0), "positive": link("6", 0), "negative": link("7", 0), "latent_image": link("8", 0),
                "seed": SEED, "steps": 30, "cfg": 4.0, "sampler_name": "dpmpp_2m", "scheduler": "karras", "denoise": 1.0,
            }});
            nodes["10"] = json!({"class_type": "VAEDecode", "inputs": {"samples": link("9", 0), "vae": link("2", 2)}});
            "10"
        }
    };
    nodes["99"] = json!({"class_type": "PreviewImage", "inputs": {"images": link(out, 0)}});
    nodes
}

/// `e`, the engine's refusal, in words someone can act on: a file it doesn't have, or a node an
/// older ComfyUI doesn't know.
fn explained(model: &UpscaleModel, e: Error) -> Error {
    match e {
        Error::Server(msg) if msg.contains("does not exist") => Error::Server(format!(
            "This ComfyUI has no {} node: update it (for the one File › Set Up Local AI installed, run that again). ({msg})",
            match model.kind {
                Kind::Network(_) => "Upscale Image (using Model)",
                Kind::SeedVr2 => "SeedVR2",
                Kind::Supir => "SUPIR",
            }
        )),
        Error::Server(msg) if ["model_name", "unet_name", "vae_name", "ckpt_name", "\"name\"", "name:", model.file].iter().any(|w| msg.contains(w)) => Error::Server(format!(
            "{} is not installed: the engine has no {}. Install it in Preferences › Generative AI › Upscale ({msg})",
            model.name, model.file
        )),
        e => e,
    }
}

/// Best effort: stop the engine's work on `job` and take it off the queue.
fn stop(transport: &dyn Transport, base: &str, job: &str) {
    let _ = transport.send(&Request::post_json(format!("{base}/interrupt"), b"{}".to_vec()).timeout(5));
    let _ = transport.send(&Request::post_json(format!("{base}/queue"), json!({"delete": [job]}).to_string().into_bytes()).timeout(5));
}

/// `picture` (a PNG of `size`, its sides multiples of [`STEP`]) made `scale` times larger by
/// `model`, as the PNG the engine answers with. `base` must answer: the caller starts the engine.
pub fn upscale(transport: &dyn Transport, base: &str, model: &UpscaleModel, picture: &[u8], size: (u32, u32), scale: u32, control: &Control<'_>) -> Result<Vec<u8>> {
    if !SCALES.contains(&scale) {
        return Err(Error::Config(format!("the scale must be one of {SCALES:?}")));
    }
    if let Kind::Network(own) = model.kind
        && scale > own
    {
        return Err(Error::Config(format!("{} makes pictures {own} times larger, not {scale}", model.name)));
    }
    let base = comfy::base_url(base)?;
    let unreachable = |e: Error| Error::Network(format!("Could not reach the local engine at {base}. Is it running? ({e})"));
    let sent = transport.send(&comfy::upload_request(&base, UPLOAD, picture)).map_err(unreachable)?;
    let name = comfy::parse_uploaded(sent.status, &sent.body)?;
    if (control.cancelled)() {
        return Err(Error::Cancelled);
    }
    let graph = workflow(model, &name, size, scale);
    let queued = transport.send(&Request::post_json(format!("{base}/prompt"), comfy::queue_body(&graph, CLIENT)).timeout(30)).map_err(unreachable)?;
    let job = comfy::parse_queued(queued.status, &queued.body).map_err(|e| explained(model, e))?;
    let polls = (TIMEOUT.as_millis() / POLL.as_millis().max(1)).max(1) as u64;
    let mut failures = 0u32;
    for _ in 0..polls {
        if (control.cancelled)() {
            stop(transport, &base, &job);
            return Err(Error::Cancelled);
        }
        (control.sleep)(POLL);
        let history = match transport.send(&Request::get(format!("{base}/history/{job}")).timeout(20)) {
            Ok(r) if r.ok() => comfy::parse_history(&r.body, &job).map_err(|e| explained(model, e))?,
            Ok(_) | Err(_) => {
                failures += 1;
                if failures > MAX_POLL_FAILURES {
                    return Err(Error::Network(format!("Lost the connection to the local engine at {base} while it was upscaling")));
                }
                continue;
            }
        };
        failures = 0;
        if let History::Done(image) = history {
            let r = transport
                .send(&Request::get(comfy::view_url(&base, &image)).timeout(300))
                .map_err(|e| Error::Network(format!("Could not download the upscaled picture from the engine: {e}")))?;
            if !r.ok() || r.body.is_empty() {
                return Err(Error::Server(format!("The engine could not serve the upscaled picture (HTTP {})", r.status)));
            }
            return Ok(r.body);
        }
    }
    stop(transport, &base, &job);
    Err(Error::Server(format!("{} did not finish a tile within {} seconds", model.name, TIMEOUT.as_secs())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Response;
    use std::sync::Mutex;

    #[test]
    fn a_non_commercial_model_is_never_the_default() {
        let default = find(DEFAULT).unwrap();
        assert!(!default.non_commercial);
        assert_eq!(MODELS[0].id, DEFAULT, "the default leads the list");
        let first_restricted = MODELS.iter().position(|m| m.non_commercial).unwrap();
        assert!(MODELS[first_restricted..].iter().all(|m| m.non_commercial), "the non-commercial ones come after every free one");
    }

    #[test]
    fn tiles_fit_the_model_and_stay_whole_steps() {
        for m in &MODELS {
            for scale in SCALES {
                let side = tile_side(m, scale);
                assert_eq!(side % STEP, 0, "{} at {scale}", m.id);
                assert!(side > 2 * overlap(m), "{} at {scale}: room inside the overlap", m.id);
            }
            assert!(tile_side(m, 4) < tile_side(m, 2), "{}: a larger scale is sent less", m.id);
        }
        let seed = find(DEFAULT).unwrap();
        assert!(tile_side(seed, 4) * 4 <= 2048);
    }

    #[test]
    fn a_network_runs_at_its_own_scale_and_is_resized_for_another() {
        let m = find("realesrgan").unwrap();
        let w = workflow(m, "in.png", (64, 32), 4);
        assert_eq!(w["2"]["inputs"]["model_name"], "RealESRGAN_x4plus.safetensors");
        assert_eq!(w["99"]["inputs"]["images"], json!(["3", 0]));
        assert!(w.get("4").is_none());
        let w = workflow(m, "in.png", (64, 32), 2);
        assert_eq!(w["99"]["inputs"]["images"], json!(["4", 0]));
        assert_eq!((&w["4"]["inputs"]["width"], &w["4"]["inputs"]["height"]), (&json!(128), &json!(64)));
    }

    #[test]
    fn seedvr2_restores_the_resized_picture_and_matches_its_colours() {
        let m = find("seedvr2-7b").unwrap();
        let w = workflow(m, "in.png", (48, 32), 3);
        assert_eq!(w["2"]["inputs"]["unet_name"], "seedvr2_7b_int8_convrot.safetensors");
        assert_eq!(w["3"]["inputs"]["vae_name"], "seedvr2_ema_vae_fp16.safetensors");
        assert_eq!((&w["4"]["inputs"]["width"], &w["4"]["inputs"]["height"]), (&json!(144), &json!(96)));
        assert_eq!((&w["8"]["inputs"]["steps"], &w["8"]["inputs"]["cfg"]), (&json!(1), &json!(1.0)));
        assert_eq!(w["10"]["inputs"]["original_resized_images"], json!(["4", 0]));
        assert_eq!(w["10"]["inputs"]["color_correction_method"], "lab");
        assert_eq!(w["99"]["inputs"]["images"], json!(["10", 0]));
    }

    #[test]
    fn supir_controls_sdxl_with_the_resized_picture() {
        let m = find("supir").unwrap();
        let w = workflow(m, "in.png", (32, 32), 2);
        assert_eq!(w["2"]["inputs"]["ckpt_name"], "sd_xl_base_1.0.safetensors");
        assert_eq!(w["3"]["inputs"]["name"], "SUPIR-v0Q_fp16.safetensors");
        assert_eq!(w["5"]["inputs"]["image"], json!(["4", 0]));
        assert_eq!(w["9"]["inputs"]["model"], json!(["5", 0]));
        assert_eq!(w["8"]["inputs"]["pixels"], json!(["4", 0]));
        assert_eq!(w["99"]["inputs"]["images"], json!(["10", 0]));
    }

    /// What the fake engine answers a URL with.
    type Answer = Box<dyn Fn(&str) -> crate::Result<Response> + Send + Sync>;

    struct Fake {
        urls: Mutex<Vec<String>>,
        answer: Answer,
    }

    impl Transport for Fake {
        fn send(&self, r: &Request) -> crate::Result<Response> {
            self.urls.lock().unwrap().push(r.url.clone());
            (self.answer)(&r.url)
        }
    }

    fn body(text: &str) -> crate::Result<Response> {
        Ok(Response { status: 200, body: text.as_bytes().to_vec() })
    }

    fn engine(queue: &'static str) -> Fake {
        Fake {
            urls: Mutex::new(Vec::new()),
            answer: Box::new(move |url| {
                if url.contains("/upload/image") {
                    body(r#"{"name":"in.png","subfolder":""}"#)
                } else if url.ends_with("/prompt") {
                    body(queue)
                } else if url.contains("/history/") {
                    body(r#"{"j":{"status":{"completed":true},"outputs":{"99":{"images":[{"filename":"u.png","subfolder":"","type":"temp"}]}}}}"#)
                } else {
                    body("the picture")
                }
            }),
        }
    }

    fn control<'a>(cancelled: &'a (dyn Fn() -> bool + Sync)) -> Control<'a> {
        Control { cancelled, progress: &|_, _| {}, sleep: &|_| {} }
    }

    #[test]
    fn a_tile_is_uploaded_queued_and_brought_back() {
        let t = engine(r#"{"prompt_id":"j"}"#);
        let got = upscale(&t, "http://127.0.0.1:8188", &MODELS[2], b"png", (16, 16), 4, &control(&|| false)).unwrap();
        assert_eq!(got, b"the picture");
        assert!(t.urls.lock().unwrap().last().unwrap().contains("/view?filename=u.png"));
    }

    #[test]
    fn a_missing_file_says_where_to_install_it() {
        let t = engine(r#"{"error":{"message":"invalid"},"node_errors":{"2":{"class_type":"UpscaleModelLoader","errors":[{"message":"Value not in list","details":"model_name: '4xNomosWebPhoto_RealPLKSR.safetensors' not in []"}]}}}"#);
        let e = upscale(&t, "http://127.0.0.1:8188", &MODELS[2], b"png", (16, 16), 4, &control(&|| false)).unwrap_err().to_string();
        assert!(e.contains("Nomos WebPhoto is not installed") && e.contains("Upscale"), "{e}");
    }

    #[test]
    fn a_network_is_not_asked_past_its_own_scale_and_cancelling_stops_the_engine() {
        let t = engine(r#"{"prompt_id":"j"}"#);
        let two = UpscaleModel { kind: Kind::Network(2), ..MODELS[2] };
        assert!(matches!(upscale(&t, "http://127.0.0.1:8188", &two, b"png", (16, 16), 3, &control(&|| false)), Err(Error::Config(_))));
        let asked = std::sync::atomic::AtomicUsize::new(0);
        let cancelled = || asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 1;
        assert_eq!(upscale(&t, "http://127.0.0.1:8188", &MODELS[0], b"png", (16, 16), 2, &control(&cancelled)), Err(Error::Cancelled));
        assert!(t.urls.lock().unwrap().iter().any(|u| u.ends_with("/interrupt")));
    }
}
