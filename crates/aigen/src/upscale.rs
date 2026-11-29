//! Upscaling on the local engine (ComfyUI), with nodes that ship with it.
//!
//! These kinds of model make a picture larger:
//!
//! - **Upscaling networks** (Real-ESRGAN, Phips' Nomos models, UltraSharp V2) run in one pass on
//!   `ImageUpscaleWithModel`. They are fast and never invent a face: what they add is edge and
//!   texture. Each has a scale of its own (all here are 4×); a smaller one is the 4× answer
//!   scaled down on the engine.
//! - **SeedVR2** restores as it enlarges: a diffusion model that takes one step, so it adds real
//!   detail and stays close to the picture. Its colours are matched back to the picture's own.
//! - **Kandinsky ImageSR 2.0** is a one-step diffusion model too, 2× or 4×, with a calibrated
//!   control from faithful (keeps faces and fine detail) to creative (adds texture). ComfyUI has
//!   no nodes of its own for it: it runs on the KSR-Unofficial node pack ([`KSR_NODES`]).
//! - **Steppe** (TensorForger) is a small one-step generative upscaler that works on the FLUX.2
//!   VAE's latents, 2× a pass: the picture is encoded, upscaled once or twice and decoded. It
//!   runs on its maker's node pack ([`STEPPE_NODES`]).
//! - **SUPIR** paints new texture with SDXL under the picture's control: the most detail, and the
//!   most change. It is optional and non-commercial.
//!
//! The engine sends one tile at a time ([`tile_side`]): a whole picture at four times its size
//! would be too large for the graphics card and for one answer. The weights are pinned with
//! checksums in the Local AI setup's manifest. The two node packs, the only installs that add code
//! to the engine, are pinned here, file by file with commit and checksum, and each is installed
//! only with its model.
//!
//! The way the picture is sent and transparency rebuilt follows Daniel's upscale proposal
//! (PR #13 of the fork), with his permission.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::bg_removal::Shared;
use crate::comfy::{self, History};
use crate::{Control, Error, Request, Result, Transport};

/// The model used when none is named.
pub const DEFAULT: &str = "seedvr2-3b";
/// The scales offered: every model has these unless it says otherwise ([`UpscaleModel::scales`]).
pub const SCALES: [u32; 3] = [2, 3, 4];
/// Kandinsky ImageSR's: it was trained for these two.
const TWO_AND_FOUR: [u32; 2] = [2, 4];
/// Kandinsky ImageSR's creativity: 0 (faithful) to 8 (creative), its calibrated levels.
pub const CREATIVITY: std::ops::RangeInclusive<u8> = 0..=8;
/// The level the model is calibrated around.
pub const DEFAULT_CREATIVITY: u8 = 4;

/// One pass of a model over a tile: how much larger, and how creative (for a model that has a
/// creativity, [`UpscaleModel::has_creativity`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pass {
    pub scale: u32,
    pub creativity: u8,
}

impl Pass {
    /// `scale` times larger at the default creativity.
    pub fn at(scale: u32) -> Self {
        Self { scale, creativity: DEFAULT_CREATIVITY }
    }
}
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
/// Steppe's target amount of fine detail, 0 to 1 (its `hff`): the maker's recommended value.
const STEPPE_DETAIL: f64 = 0.9;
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
    /// Kandinsky ImageSR 2.0 on the KSR-Unofficial nodes: one step, 2× or 4×, with a creativity.
    Kandinsky,
    /// Steppe on its own nodes: one step on FLUX.2 VAE latents, 2× a pass, 4× in two.
    Steppe,
}

/// `integrations.ai.upscale` in the preferences: AI upscaling in Free Transform.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UpscaleSettings {
    /// The model Free Transform's AI toggle runs (the radio buttons of Preferences › Generative AI
    /// › Upscale, and the toggle's menu).
    pub transform_model: String,
    /// Free Transform opens with AI on: a box that makes a pixel layer larger runs AI Upscale.
    pub transform_ai: bool,
}

impl Default for UpscaleSettings {
    fn default() -> Self {
        Self { transform_model: DEFAULT.to_string(), transform_ai: false }
    }
}

/// One file of a node pack, as its commit has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackFile {
    /// Its path inside the pack, with `/`.
    pub path: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// A ComfyUI node pack a model runs on, pinned to one commit: only these files are installed, each
/// checked against its checksum, into the engine's `custom_nodes/<folder>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodePack {
    pub name: &'static str,
    /// Its folder under `custom_nodes`.
    pub folder: &'static str,
    /// `owner/repository` on GitHub.
    pub repo: &'static str,
    pub commit: &'static str,
    pub licence: &'static str,
    /// The files the nodes run with and their licences; the rest of the repository (pictures,
    /// example workflows, tools) is not installed.
    pub files: &'static [PackFile],
}

impl NodePack {
    /// Where `file` is downloaded from: the pinned commit's own bytes.
    pub fn url(&self, file: &PackFile) -> String {
        format!("https://raw.githubusercontent.com/{}/{}/{}", self.repo, self.commit, file.path)
    }

    /// The pack's page.
    pub fn page(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// Its size in bytes.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// the-aSak's KSR-Unofficial (MIT): Kandinsky ImageSR 2.0 on ComfyUI's own memory management, with
/// no Python packages of its own. Reviewed at this commit (2026-11-28): it imports only torch,
/// safetensors, tqdm and ComfyUI, loads weights with `safe_load`, reaches no network and writes
/// no file. A new commit is reviewed again before it is pinned.
pub const KSR_NODES: NodePack = NodePack {
    name: "KSR-Unofficial",
    folder: "ComfyUI-KSR-Unofficial",
    repo: "the-aSak/ComfyUI-KSR-Unofficial",
    commit: "d4d6038c91edf41ce6785ab36b848fe557d4c55e",
    licence: "MIT",
    files: &[
        PackFile { path: "__init__.py", size: 132, sha256: "4c0f96b0f0006df5a559d09d44b8d521a32d7992383223310b5ba2a3f88e3e42" },
        PackFile { path: "nodes.py", size: 12_937, sha256: "85412b34c8084e8e46b642db217f3c35d202b433e6a002afbc9d020ffbf0e4f2" },
        PackFile { path: "native/__init__.py", size: 0, sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" },
        PackFile { path: "native/model.py", size: 9_621, sha256: "72caf58b3def0db07481124fed33ce97f5f0fd1312d7c7f9109c8ecc52a4ff79" },
        PackFile { path: "kandinsky_vendor/__init__.py", size: 229, sha256: "80bbf79602c05200ed13418b7e612171b0d9e07ea9446cba6ca47e709a4f7525" },
        PackFile { path: "kandinsky_vendor/tiling.py", size: 1_347, sha256: "e98523b79175789b692d70993fd92a501ee55a3cee887540b2e1fd31d54f3e32" },
        PackFile { path: "kandinsky_vendor/LICENSE", size: 1_069, sha256: "a899e75d557c2ac94c999268539fffc736499a19ad4fd89a2bbba4dfee5a8b2b" },
        PackFile { path: "LICENSE", size: 1_065, sha256: "8f7b785ed91ac83fb9ef7f728d9356d94406483968a2326ae54b09bbff3bcf36" },
        PackFile { path: "LICENSE-APACHE-2.0", size: 11_358, sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30" },
        PackFile { path: "NOTICE.md", size: 2_681, sha256: "ce492414d62fd753a6771ef7dbe2beda1fd6042338c5b9eed46f1980e6f19fc2" },
    ],
};

/// TensorForger's ComfyUI-Steppe (MIT): Steppe's latent upscaler on ComfyUI's own memory
/// management, with no Python packages of its own. Reviewed at this commit (2026-11-29): it
/// imports only torch, safetensors and ComfyUI, and loads weights with safetensors. It reaches the
/// network (huggingface_hub) only to fetch a released model that is missing, or, for a weight file
/// under its released name, to look for a newer one: the weights are saved under LayerShop's own
/// name, so it does neither. A new commit is reviewed again before it is pinned.
pub const STEPPE_NODES: NodePack = NodePack {
    name: "ComfyUI-Steppe",
    folder: "ComfyUI-Steppe",
    repo: "TensorForger/ComfyUI-Steppe",
    commit: "df0ab4ba218e5b7509a6c30ecf0db55a0b17ab83",
    licence: "MIT",
    files: &[
        PackFile { path: "__init__.py", size: 132, sha256: "4c0f96b0f0006df5a559d09d44b8d521a32d7992383223310b5ba2a3f88e3e42" },
        PackFile { path: "nodes.py", size: 15_573, sha256: "3f2ecada467a8a29fd35fcc8d4c0889691108408912b34ea5eafe4bfc28e9c27" },
        PackFile { path: "steppe/__init__.py", size: 1_173, sha256: "ac930ae845a95ee9a0d2b60424376ebfe85d7bbefe781567f892add6a683f718" },
        PackFile { path: "steppe/catalog.py", size: 4_398, sha256: "99f5b803d6acb163e4defbd9fce1a8ac2788d8f833120109c761ac65e9e1d4ae" },
        PackFile { path: "steppe/flux_transformer.py", size: 16_924, sha256: "5d09b9a8e38bd54d4b900d7dccb62857a07e4a2c742708397f761ae449e603d7" },
        PackFile { path: "steppe/hff.py", size: 3_725, sha256: "e6f5cf4d795ebb612138b7fd1525d4289875d37b78e7221ec0fa1a3cfdfdb04b" },
        PackFile { path: "steppe/latent_spaces.py", size: 5_347, sha256: "1110fee43c64ecbaf3f0da22e0b0875ce4d602444b7aca19962afb9e2743d237" },
        PackFile { path: "steppe/model.py", size: 8_341, sha256: "6b5a282a06da64a45e889169a3003ef32a87f0b583fb3e7e53ceb86608404faa" },
        PackFile { path: "steppe/sampling.py", size: 11_486, sha256: "3a09881aee5f0f3a2d3c106952c12d232e1ca716f9d49b47b75983dfb341169c" },
        PackFile { path: "steppe/wan_transformer.py", size: 23_089, sha256: "e2bbb2fa77e26fda7d44c0d23a6677428b7e984674b7010680429113eddc732d" },
        PackFile { path: "LICENSE", size: 1_069, sha256: "a4ad169ad362f28bac97c03ebec4fbb520b9f51a4a3ad8770672ad9bcdf06767" },
        PackFile { path: "NOTICE", size: 1_455, sha256: "ee5c699111de60ab30102630df03953be1a3dcaf7b8ef13435afc9c618882ece" },
    ],
};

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
    /// The engine nodes it runs on, when ComfyUI has none of its own.
    pub nodes: Option<&'static NodePack>,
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

    /// The scales it makes.
    pub fn scales(&self) -> &'static [u32] {
        match self.kind {
            Kind::Kandinsky | Kind::Steppe => &TWO_AND_FOUR,
            _ => &SCALES,
        }
    }

    /// The shortest side a picture needs: under it the model distorts what it is sent (faces
    /// first). Steppe was trained on 256 px and up.
    pub fn min_side(&self) -> Option<u32> {
        (self.kind == Kind::Steppe).then_some(256)
    }

    /// Is a picture of `size` too small for it ([`Self::min_side`])?
    pub fn too_small(&self, size: (u32, u32)) -> bool {
        self.min_side().is_some_and(|min| size.0.min(size.1) < min)
    }

    /// Does it take a creativity ([`CREATIVITY`])?
    pub fn has_creativity(&self) -> bool {
        self.kind == Kind::Kandinsky
    }

    /// The smallest of its scales that makes a side `need` times larger, or its largest.
    pub fn scale_for(&self, need: f64) -> u32 {
        let scales = self.scales();
        let largest = scales.iter().copied().max().unwrap_or(2);
        // A hair over a scale is that scale: the box was dragged by hand.
        scales.iter().copied().filter(|k| f64::from(*k) + 1e-3 >= need).min().unwrap_or(largest)
    }
}

/// SeedVR2's video autoencoder, which both sizes use.
const SEEDVR2_VAE: [Shared; 1] = [Shared { folder: "vae", file: "seedvr2_ema_vae_fp16.safetensors", size: 501_324_814 }];
/// The FLUX.1 autoencoder Kandinsky ImageSR was trained with (FLUX and Z-Image use it too).
const FLUX_VAE: [Shared; 1] = [Shared { folder: "vae", file: "ae.safetensors", size: 335_304_388 }];
/// The FLUX.2 autoencoder, whose latents Steppe upscales (Remove BG and several models use it too).
const FLUX2_VAE: [Shared; 1] = [Shared { folder: "vae", file: "flux2-vae.safetensors", size: 336_213_556 }];
/// The SDXL checkpoint SUPIR controls.
const SUPIR_BASE: [Shared; 1] = [Shared { folder: "checkpoints", file: "sd_xl_base_1.0.safetensors", size: 6_938_078_334 }];

/// Every model, in the order the panel and the settings list them: the free ones first, the
/// default at their head.
pub const MODELS: [UpscaleModel; 10] = [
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
        nodes: None,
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
        nodes: None,
    },
    UpscaleModel {
        id: "kandinsky",
        name: "Kandinsky ImageSR 2.0",
        role: "Photos, art and renders, 2× or 4×: from faithful, which keeps faces and fine detail, to creative, which adds texture. Best with a 12 GB card.",
        kind: Kind::Kandinsky,
        folder: "diffusion_models",
        file: "kandinsky_imagesr_2.0.safetensors",
        size: 10_250_310_160,
        licence: "MIT",
        licence_url: "https://huggingface.co/kandinskylab/Kandinsky-ImageSR-2.0",
        page: "https://github.com/kandinskylab/kandinsky-image-sr",
        shared: &FLUX_VAE,
        non_commercial: false,
        nodes: Some(&KSR_NODES),
    },
    UpscaleModel {
        id: "steppe",
        name: "Steppe",
        role: "Pictures from 256 px up, 2× or 4×: adds detail in one quick step. On smaller ones it distorts faces: use SeedVR2.",
        kind: Kind::Steppe,
        folder: "latent_upscale_models",
        // The released file under a name of LayerShop's own (see STEPPE_NODES).
        file: "steppe_flux2_200M_1step.safetensors",
        size: 385_123_048,
        licence: "MIT",
        licence_url: "https://huggingface.co/TensorForger/Steppe-Flux.2",
        page: "https://github.com/TensorForger/ComfyUI-Steppe",
        shared: &FLUX2_VAE,
        non_commercial: false,
        nodes: Some(&STEPPE_NODES),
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
        nodes: None,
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
        nodes: None,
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
        nodes: None,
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
        nodes: None,
    },
    UpscaleModel {
        id: "ultrasharp-v2",
        name: "UltraSharp V2",
        role: "AI art, illustrations and renders: crisp lines and detail.",
        kind: Kind::Network(4),
        folder: "upscale_models",
        file: "4x-UltraSharpV2.safetensors",
        size: 139_792_588,
        licence: "CC BY-NC-SA 4.0",
        licence_url: "https://huggingface.co/Kim2091/UltraSharpV2",
        page: "https://huggingface.co/Kim2091/UltraSharpV2",
        shared: &[],
        non_commercial: true,
        nodes: None,
    },
    UpscaleModel {
        id: "supir",
        name: "SUPIR",
        role: "Invents new texture with SDXL: the most detail, and it can change faces. Slow.",
        kind: Kind::Supir,
        folder: "model_patches",
        file: "SUPIR-v0Q_fp16.safetensors",
        size: 2_664_858_464,
        licence: "SUPIR licence (non-commercial)",
        licence_url: "https://github.com/Fanghua-Yu/SUPIR/blob/master/LICENSE",
        page: "https://github.com/Fanghua-Yu/SUPIR",
        shared: &SUPIR_BASE,
        non_commercial: true,
        nodes: None,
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
        Kind::SeedVr2 | Kind::Steppe => 2048,
        Kind::Supir => 1280,
        // Its node cuts 1024 px tiles of its own and blends them.
        Kind::Kandinsky => 4096,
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

/// The workflow that makes the uploaded `image`, which is `size`, `pass.scale` times larger with
/// `model`. Its one output is the picture at exactly that size.
pub fn workflow(model: &UpscaleModel, image: &str, size: (u32, u32), pass: Pass) -> Value {
    let scale = pass.scale;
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
        Kind::Kandinsky => {
            nodes["2"] = json!({"class_type": "KandinskySRModelLoader", "inputs": {"model_name": model.file, "weight_dtype": "default"}});
            nodes["3"] = json!({"class_type": "VAELoader", "inputs": {"vae_name": model.shared[0].file}});
            nodes["4"] = json!({"class_type": "KandinskySRUpscale", "inputs": {
                "sr_model": link("2", 0), "vae": link("3", 0), "image": link("1", 0), "upscale_factor": scale.to_string(),
                "creativity": pass.creativity.min(*CREATIVITY.end()), "overlap": 0.25, "tile_batch_size": 1,
            }});
            "4"
        }
        Kind::Steppe => {
            nodes["2"] = json!({"class_type": "VAELoader", "inputs": {"vae_name": model.shared[0].file}});
            nodes["3"] = json!({"class_type": "VAEEncode", "inputs": {"pixels": link("1", 0), "vae": link("2", 0)}});
            nodes["4"] = json!({"class_type": "SteppeLoadUpscaler", "inputs": {"model_name": model.file, "dtype": "auto"}});
            let doubled = |latent: Value| {
                json!({"class_type": "SteppeUpscaleLatent", "inputs": {
                    "upscaler": link("4", 0), "latent": latent, "spatial": true, "temporal": false,
                    "hff": STEPPE_DETAIL, "guidance": 1.0, "steps": 0, "seed": SEED,
                }})
            };
            nodes["5"] = doubled(link("3", 0));
            // A pass doubles: 4× is a second one on the latent, decoded once.
            let last = if scale == 4 {
                nodes["6"] = doubled(link("5", 0));
                "6"
            } else {
                "5"
            };
            // A plain decode: tiled, it took about three times as long at 2048 px (ComfyUI falls back
            // to tiles by itself when the card runs out of memory).
            nodes["7"] = json!({"class_type": "VAEDecode", "inputs": {"samples": link(last, 0), "vae": link("2", 0)}});
            // Steppe drifts in colour and contrast: match it back to the picture's own, as SeedVR2's
            // is (a core node, whatever its name says).
            nodes["8"] = resized(size, scale, link("1", 0));
            nodes["9"] = json!({"class_type": "SeedVR2PostProcessing", "inputs": {"images": link("7", 0), "original_resized_images": link("8", 0), "color_correction_method": "lab"}});
            "9"
        }
    };
    nodes["99"] = json!({"class_type": "PreviewImage", "inputs": {"images": link(out, 0)}});
    nodes
}

/// `e`, the engine's refusal, in words someone can act on: a file it doesn't have, or a node an
/// older ComfyUI doesn't know.
fn explained(model: &UpscaleModel, e: Error) -> Error {
    match e {
        Error::Server(msg) if msg.contains("does not exist") && model.nodes.is_some() => {
            let pack = model.nodes.map_or("", |p| p.name);
            Error::Server(format!(
                "This ComfyUI doesn't have the {pack} nodes {} runs on. For the engine File › Set Up Local AI installed, install {} again in Preferences › Generative AI › Upscale; to your own ComfyUI, add {pack} with its manager. ({msg})",
                model.name, model.name
            ))
        }
        Error::Server(msg) if msg.contains("does not exist") => Error::Server(format!(
            "This ComfyUI has no {} node: update it (for the one File › Set Up Local AI installed, run that again). ({msg})",
            match model.kind {
                Kind::Network(_) => "Upscale Image (using Model)",
                Kind::SeedVr2 => "SeedVR2",
                Kind::Supir => "SUPIR",
                Kind::Kandinsky => "Kandinsky ImageSR",
                Kind::Steppe => "Steppe",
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

/// `picture` (a PNG of `size`, its sides multiples of [`STEP`]) made `pass.scale` times larger
/// by `model`, as the PNG the engine answers with. `base` must answer: the caller starts the
/// engine.
pub fn upscale(transport: &dyn Transport, base: &str, model: &UpscaleModel, picture: &[u8], size: (u32, u32), pass: Pass, control: &Control<'_>) -> Result<Vec<u8>> {
    let scale = pass.scale;
    if !model.scales().contains(&scale) {
        return Err(Error::Config(format!("{} makes pictures {:?} times larger, not {scale}", model.name, model.scales())));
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
    let graph = workflow(model, &name, size, pass);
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
            for &scale in m.scales() {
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
        let w = workflow(m, "in.png", (64, 32), Pass::at(4));
        assert_eq!(w["2"]["inputs"]["model_name"], "RealESRGAN_x4plus.safetensors");
        assert_eq!(w["99"]["inputs"]["images"], json!(["3", 0]));
        assert!(w.get("4").is_none());
        let w = workflow(m, "in.png", (64, 32), Pass::at(2));
        assert_eq!(w["99"]["inputs"]["images"], json!(["4", 0]));
        assert_eq!((&w["4"]["inputs"]["width"], &w["4"]["inputs"]["height"]), (&json!(128), &json!(64)));
    }

    #[test]
    fn seedvr2_restores_the_resized_picture_and_matches_its_colours() {
        let m = find("seedvr2-7b").unwrap();
        let w = workflow(m, "in.png", (48, 32), Pass::at(3));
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
        let w = workflow(m, "in.png", (32, 32), Pass::at(2));
        assert_eq!(w["2"]["inputs"]["ckpt_name"], "sd_xl_base_1.0.safetensors");
        assert_eq!(w["3"]["inputs"]["name"], "SUPIR-v0Q_fp16.safetensors");
        assert_eq!(w["5"]["inputs"]["image"], json!(["4", 0]));
        assert_eq!(w["9"]["inputs"]["model"], json!(["5", 0]));
        assert_eq!(w["8"]["inputs"]["pixels"], json!(["4", 0]));
        assert_eq!(w["99"]["inputs"]["images"], json!(["10", 0]));
    }

    #[test]
    fn kandinsky_runs_on_its_pinned_nodes_at_two_or_four_with_a_creativity() {
        let m = find("kandinsky").unwrap();
        assert_eq!(m.scales(), &[2, 4]);
        assert!(m.has_creativity() && !MODELS[0].has_creativity());
        let w = workflow(m, "in.png", (64, 32), Pass { scale: 2, creativity: 7 });
        assert_eq!(w["2"]["inputs"]["model_name"], "kandinsky_imagesr_2.0.safetensors");
        assert_eq!(w["3"]["inputs"]["vae_name"], "ae.safetensors");
        assert_eq!((&w["4"]["inputs"]["upscale_factor"], &w["4"]["inputs"]["creativity"]), (&json!("2"), &json!(7)));
        assert_eq!(w["99"]["inputs"]["images"], json!(["4", 0]));
        // Past the calibrated levels is the last of them.
        assert_eq!(workflow(m, "in.png", (64, 32), Pass { scale: 4, creativity: 20 })["4"]["inputs"]["creativity"], json!(8));
        let pack = m.nodes.unwrap();
        assert!(pack.url(&pack.files[1]).ends_with(&format!("{}/nodes.py", pack.commit)) && pack.commit.len() == 40);
        assert!(pack.files.iter().all(|f| f.sha256.len() == 64), "every file is pinned");
        assert!(MODELS.iter().filter(|m| m.nodes.is_some()).all(|m| !m.non_commercial));
    }

    #[test]
    fn steppe_doubles_the_latent_once_or_twice_decodes_the_last_and_matches_its_colours() {
        let m = find("steppe").unwrap();
        assert_eq!(m.scales(), &[2, 4]);
        let two = workflow(m, "in.png", (64, 32), Pass::at(2));
        assert_eq!(two["5"]["inputs"]["latent"], json!(["3", 0]), "the encoded picture");
        assert!(two.get("6").is_none());
        assert_eq!(two["7"]["inputs"]["samples"], json!(["5", 0]));
        let four = workflow(m, "in.png", (64, 32), Pass::at(4));
        assert_eq!(four["6"]["inputs"]["latent"], json!(["5", 0]));
        assert_eq!(four["7"]["inputs"]["samples"], json!(["6", 0]));
        assert_eq!((&four["9"]["inputs"]["images"], &four["9"]["inputs"]["original_resized_images"]), (&json!(["7", 0]), &json!(["8", 0])));
        assert_eq!((&four["8"]["inputs"]["width"], &four["8"]["inputs"]["height"]), (&json!(256), &json!(128)));
        assert_eq!(four["99"]["inputs"]["images"], json!(["9", 0]));
        // Under its released name the node pack would ask Hugging Face for a newer file on every load.
        assert_ne!(four["4"]["inputs"]["model_name"], "steppe_flux_2_200M_1step.safetensors");
    }

    #[test]
    fn a_free_scale_takes_the_smallest_scale_that_is_large_enough() {
        let four_only = find("kandinsky").unwrap();
        let any = find("realesrgan").unwrap();
        assert_eq!((any.scale_for(1.2), any.scale_for(2.5), any.scale_for(3.0004), any.scale_for(9.0)), (2, 3, 3, 4));
        assert_eq!((four_only.scale_for(2.5), four_only.scale_for(2.0)), (4, 2));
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
        let got = upscale(&t, "http://127.0.0.1:8188", find("nomos-webphoto").unwrap(), b"png", (16, 16), Pass::at(4), &control(&|| false)).unwrap();
        assert_eq!(got, b"the picture");
        assert!(t.urls.lock().unwrap().last().unwrap().contains("/view?filename=u.png"));
    }

    #[test]
    fn a_missing_file_says_where_to_install_it() {
        let t = engine(r#"{"error":{"message":"invalid"},"node_errors":{"2":{"class_type":"UpscaleModelLoader","errors":[{"message":"Value not in list","details":"model_name: '4xNomosWebPhoto_RealPLKSR.safetensors' not in []"}]}}}"#);
        let e = upscale(&t, "http://127.0.0.1:8188", find("nomos-webphoto").unwrap(), b"png", (16, 16), Pass::at(4), &control(&|| false)).unwrap_err().to_string();
        assert!(e.contains("Nomos WebPhoto is not installed") && e.contains("Upscale"), "{e}");
    }

    #[test]
    fn a_network_is_not_asked_past_its_own_scale_and_cancelling_stops_the_engine() {
        let t = engine(r#"{"prompt_id":"j"}"#);
        let two = UpscaleModel { kind: Kind::Network(2), ..*find("nomos-webphoto").unwrap() };
        assert!(matches!(upscale(&t, "http://127.0.0.1:8188", &two, b"png", (16, 16), Pass::at(3), &control(&|| false)), Err(Error::Config(_))));
        let asked = std::sync::atomic::AtomicUsize::new(0);
        let cancelled = || asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 1;
        assert_eq!(upscale(&t, "http://127.0.0.1:8188", &MODELS[0], b"png", (16, 16), Pass::at(2), &control(&cancelled)), Err(Error::Cancelled));
        assert!(t.urls.lock().unwrap().iter().any(|u| u.ends_with("/interrupt")));
    }
}
