//! The models a user has set up, as stored in the preferences (`integrations.ai`).

use serde::{Deserialize, Serialize};

/// Where a model runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Provider {
    /// A local model run by a ComfyUI server.
    #[default]
    Comfy,
    /// OpenAI's image API (GPT Image); needs an API key.
    Openai,
    /// Google's Gemini image API (Nano Banana); needs an API key.
    Gemini,
    /// xAI's image API (Grok Imagine); needs an API key.
    Xai,
    /// Meta's Model API (Muse Image); needs an API key.
    Meta,
    /// Black Forest Labs' API (FLUX): a job is submitted, then polled; needs an API key.
    Bfl,
    /// OpenRouter's images API: one key for image models from several providers, paid for
    /// from the credits on the user's OpenRouter account.
    Openrouter,
}

impl Provider {
    pub const ALL: [Provider; 7] = [Provider::Comfy, Provider::Openai, Provider::Gemini, Provider::Xai, Provider::Meta, Provider::Bfl, Provider::Openrouter];

    pub fn key(self) -> &'static str {
        match self {
            Provider::Comfy => "comfy",
            Provider::Openai => "openai",
            Provider::Gemini => "gemini",
            Provider::Xai => "xai",
            Provider::Meta => "meta",
            Provider::Bfl => "bfl",
            Provider::Openrouter => "openrouter",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::Comfy => "Local (ComfyUI)",
            Provider::Openai => "OpenAI",
            Provider::Gemini => "Google Gemini",
            Provider::Xai => "xAI",
            Provider::Meta => "Meta",
            Provider::Bfl => "Black Forest Labs",
            Provider::Openrouter => "OpenRouter",
        }
    }

    /// The cloud providers' keys, as `ai.setKey` takes them: `openai|gemini|…`.
    pub fn cloud_keys() -> String {
        Provider::ALL.into_iter().filter(|p| !p.is_local()).map(Provider::key).collect::<Vec<_>>().join("|")
    }

    /// Runs on this machine, without an API key.
    pub fn is_local(self) -> bool {
        self == Provider::Comfy
    }

    /// The environment variable read when no key is stored.
    pub fn key_env(self) -> Option<&'static str> {
        match self {
            Provider::Comfy => None,
            Provider::Openai => Some("OPENAI_API_KEY"),
            Provider::Gemini => Some("GEMINI_API_KEY"),
            Provider::Xai => Some("XAI_API_KEY"),
            Provider::Meta => Some("META_API_KEY"),
            Provider::Bfl => Some("BFL_API_KEY"),
            Provider::Openrouter => Some("OPENROUTER_API_KEY"),
        }
    }
}

/// The architecture of a local model: which ComfyUI nodes load and sample it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Family {
    #[default]
    ZImage,
    Krea2,
    /// FLUX.3 Klein: its own text encoder type and a plain sampler (ComfyUI's FLUX 3 Image Klein
    /// templates). Text to image only: see [`Family::edits`].
    Flux3,
    Flux2,
    Flux1,
    Ernie,
    HidreamO1,
    HidreamI1,
    Ideogram4,
    /// Ideogram 4.6 dev: Ideogram 4's network with reference images, without guidance in 12
    /// steps on its own schedule (one model, no unconditional one). Needs ComfyUI 0.48 or later.
    Ideogram46,
    QwenImage,
    /// Qwen Image 2.1: a different text encoder, VAE and prompt node from Qwen Image.
    QwenImage21,
    /// Ming Image (0.2 Design): a model for layouts with text (pages, posters, UI). It generates
    /// and edits with the same weights, and can render a transparent background.
    MingImage,
    /// MOSS Image (SFT, Base): text to image from a layout prompt, JSON that places what it
    /// describes in boxes on the canvas ([`crate::comfy`] writes one for a typed prompt).
    MossImage,
    /// FIBO 2 (Bria): one model that generates and edits, in FLUX.2's latent space, with its own
    /// prompt node. It reads plain prompts and instructions, and Bria's structured captions (VGL).
    Fibo2,
    /// MiniMax H3 Image: one few-step model that generates and edits, with its own conditioning
    /// node, which is given the pictures it may refer to as `<Picture 1>`, `<Picture 2>`, … It
    /// was tuned at about four megapixels and does poorly much below that.
    MinimaxH3Image,
    /// SenseNova U1.6: one checkpoint (model, text encoder and pixel decoder) that generates and
    /// edits, through its own conditioning node. Its 8-step LoRA ([`Model::lora`]) makes it
    /// fast; without it the model runs 50 steps with guidance.
    SenseNovaU1,
    /// FLUX.1 Fill (Fill Dev, OneReward): BFL's inpainting model. It is given the picture and
    /// the mask as conditioning, so it knows where it paints; it can't generate from text alone.
    Flux1Fill,
    /// Qwen Image steered by InstantX's inpainting ControlNet, which is given the picture and
    /// the mask. Inpainting only.
    QwenInpaint,
    /// Qwen Image Edit (2509, 2511): an edit model. It is given a picture, up to two more for
    /// reference, and an instruction; it can't generate from a prompt alone.
    QwenEdit,
    /// An all-in-one checkpoint (Stable Diffusion, SDXL, …).
    Checkpoint,
    /// The user's own workflow (API format) with `%prompt%`-style placeholders.
    Custom,
}

impl Family {
    pub const ALL: [Family; 22] = [
        Family::ZImage,
        Family::Krea2,
        Family::Flux3,
        Family::Flux2,
        Family::Flux1,
        Family::Ernie,
        Family::HidreamO1,
        Family::HidreamI1,
        Family::Ideogram4,
        Family::Ideogram46,
        Family::QwenImage,
        Family::QwenImage21,
        Family::MingImage,
        Family::MossImage,
        Family::Fibo2,
        Family::MinimaxH3Image,
        Family::SenseNovaU1,
        Family::Flux1Fill,
        Family::QwenInpaint,
        Family::QwenEdit,
        Family::Checkpoint,
        Family::Custom,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Family::ZImage => "zImage",
            Family::Krea2 => "krea2",
            Family::Flux3 => "flux3",
            Family::Flux2 => "flux2",
            Family::Flux1 => "flux1",
            Family::Ernie => "ernie",
            Family::HidreamO1 => "hidreamO1",
            Family::HidreamI1 => "hidreamI1",
            Family::Ideogram4 => "ideogram4",
            Family::Ideogram46 => "ideogram46",
            Family::QwenImage => "qwenImage",
            Family::QwenImage21 => "qwenImage21",
            Family::MingImage => "mingImage",
            Family::MossImage => "mossImage",
            Family::Fibo2 => "fibo2",
            Family::MinimaxH3Image => "minimaxH3Image",
            Family::SenseNovaU1 => "senseNovaU1",
            Family::Flux1Fill => "flux1Fill",
            Family::QwenInpaint => "qwenInpaint",
            Family::QwenEdit => "qwenEdit",
            Family::Checkpoint => "checkpoint",
            Family::Custom => "custom",
        }
    }

    pub fn from_key(key: &str) -> Option<Family> {
        Family::ALL.into_iter().find(|f| f.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Family::ZImage => "Z-Image",
            Family::Krea2 => "Krea 2",
            Family::Flux3 => "FLUX.3",
            Family::Flux2 => "FLUX.2",
            Family::Flux1 => "FLUX.1",
            Family::Ernie => "Ernie Image",
            Family::HidreamO1 => "HiDream O1",
            Family::HidreamI1 => "HiDream I1",
            Family::Ideogram4 => "Ideogram 4",
            Family::Ideogram46 => "Ideogram 4.6",
            Family::QwenImage => "Qwen Image",
            Family::QwenImage21 => "Qwen Image 2.1",
            Family::MingImage => "Ming Image",
            Family::MossImage => "MOSS Image",
            Family::Fibo2 => "FIBO 2",
            Family::MinimaxH3Image => "MiniMax H3 Image",
            Family::SenseNovaU1 => "SenseNova U1.6",
            Family::Flux1Fill => "FLUX.1 Fill (inpainting)",
            Family::QwenInpaint => "Qwen Image + InstantX ControlNet (inpainting)",
            Family::QwenEdit => "Qwen Image Edit (editing)",
            Family::Checkpoint => "Checkpoint (SD / SDXL)",
            Family::Custom => "Custom workflow",
        }
    }

    /// Loads everything from one checkpoint file instead of separate model / encoder / VAE files.
    pub fn uses_checkpoint(self) -> bool {
        matches!(self, Family::HidreamO1 | Family::SenseNovaU1 | Family::Checkpoint)
    }

    /// How many text encoder files the family loads (0: they come with the checkpoint).
    pub fn text_encoders(self) -> usize {
        match self {
            Family::HidreamO1 | Family::SenseNovaU1 | Family::Checkpoint | Family::Custom => 0,
            Family::Flux1 | Family::Flux1Fill => 2,
            Family::HidreamI1 => 4,
            _ => 1,
        }
    }

    /// Has a "shift" (model sampling) control.
    pub fn has_shift(self) -> bool {
        matches!(self, Family::ZImage | Family::HidreamI1 | Family::Ideogram4 | Family::QwenImage | Family::QwenInpaint | Family::QwenEdit | Family::HidreamO1)
    }

    /// The multiple each edge of the rendered image must be.
    pub fn size_multiple(self) -> u32 {
        // HiDream O1 works on pixels in patches of 32.
        // MiniMax H3 Image's canvas is a multiple of 32 (its conditioning node's step), and
        // SenseNova's (the step of its empty latent node). Ideogram 4.6's template puts the
        // pictures it is shown on a 32-pixel grid: a picture already on it is taken as it is.
        if matches!(self, Family::QwenImage21 | Family::HidreamO1 | Family::MinimaxH3Image | Family::SenseNovaU1 | Family::Ideogram46) { 32 } else { 16 }
    }

    /// The size a text-to-image for a `width` × `height` selection is rendered at:
    /// [`crate::size::render_size`], but HiDream O1 only does well at the sizes it was trained
    /// at, so it gets the one closest in shape whatever `megapixels` says (0 still renders at
    /// the selection's own size: the user's to choose).
    pub fn render_size(self, width: u32, height: u32, megapixels: f64) -> (u32, u32) {
        use crate::size::{HIDREAM_O1_SIZES, nearest_ratio, render_size};
        // MOSS Image renders any shape at its own size from 0.25 to 4 megapixels (its authors'
        // range): the selection's size within it, and the nearest end of it outside.
        if self == Family::MossImage && !(megapixels.is_finite() && megapixels > 0.0) {
            let area = f64::from(width.max(1)) * f64::from(height.max(1)) / 1e6;
            let (low, high) = MOSS_MEGAPIXELS;
            let megapixels = if (low..=high).contains(&area) { 0.0 } else { area.clamp(low, high) };
            return render_size(width, height, megapixels, self.size_multiple());
        }
        if self == Family::HidreamO1
            && megapixels.is_finite()
            && megapixels > 0.0
            && let Some(size) = nearest_ratio(width, height, &HIDREAM_O1_SIZES)
        {
            return size;
        }
        render_size(width, height, megapixels, self.size_multiple())
    }

    /// The megapixels a picture this family is given (to edit, restyle or inpaint) is worked on
    /// at, when it renders text to image at `megapixels`. Ming Image can be raised to four, but
    /// a picture doubles what it attends to: on an RTX 4090 an edit at four megapixels took 45 s
    /// against 17 s at two, and one stalled for ten minutes encoding the picture beside the
    /// 18 GB text encoder. 0 (the selection's own size) is the user's to choose.
    ///
    /// FIBO 2 was trained at about one megapixel: above it the model's coordinates stay anchored
    /// top left, and the instruction is followed less (its ComfyUI template's notes).
    pub fn source_megapixels(self, megapixels: f64) -> f64 {
        match self {
            Family::MingImage if megapixels > 2.0 => 2.0,
            Family::Fibo2 if megapixels > 1.0 => 1.0,
            // 4 to 8 megapixels are practical on a 24 GB card; past 4 each step costs much more
            // (attention over every token of the picture and the result).
            Family::Ideogram46 if megapixels > 4.0 => 4.0,
            _ => megapixels,
        }
    }

    /// Has a distilled-guidance control (FLUX), separate from CFG.
    pub fn has_guidance(self) -> bool {
        matches!(self, Family::Flux1 | Family::Flux2 | Family::Flux1Fill)
    }

    /// Answers a prompt its training flags with a picture of the words "Image blocked by safety
    /// filter" instead of an image. Ideogram 4 does: the words are drawn by the weights (the
    /// graph has no filter node), and a seed that draws them for a harmless prompt draws a
    /// normal image on the next. The engine recognises the picture and tries another seed.
    pub fn draws_refusal(self) -> bool {
        self == Family::Ideogram4
    }

    /// A dedicated inpainting model: it is given the picture and the mask as conditioning, so it
    /// paints what belongs inside the mask, and it can't generate from a prompt alone. These are
    /// the models of ComfyUI's own inpainting templates; the settings list them on their own page
    /// and the panel offers them on the Edit tab only.
    pub fn inpaint_only(self) -> bool {
        matches!(self, Family::Flux1Fill | Family::QwenInpaint)
    }

    /// Offered for inpainting unless the user says otherwise ([`Model::can_inpaint`]): the
    /// dedicated inpainting models, and FLUX.2, an edit model that is given the picture as a
    /// reference. The built-in workflow runs with every other architecture too (encode the
    /// picture, denoise only the masked part), but those don't know where the mask is: tried
    /// against ComfyUI 0.39 they paint a picture of their own inside it, or leave seams.
    pub fn inpaints(self) -> bool {
        self.inpaint_only() || self == Family::Flux2
    }

    /// A dedicated edit model: it changes a picture it is given, following an instruction, and
    /// can't generate from a prompt alone. The panel offers it on the Edit tab only.
    pub fn edit_only(self) -> bool {
        self == Family::QwenEdit
    }

    /// Outpaints from the picture in place on the whole area, told to replace the empty margins,
    /// rather than shown the picture alone. Qwen Image 2.1 lines its result up with image 1 only
    /// when that is the size it renders (ComfyUI's node: "any other size shifts the edit"), so a
    /// picture cut to its bounds came back out of register with what it extends.
    pub fn outpaints_in_place(self) -> bool {
        self == Family::QwenImage21
    }

    /// Gives an edited picture back a few pixels off, by another amount for every seed, where it
    /// was not asked to change it: the result is put back in place. Qwen Image 2.1, though its
    /// pictures are the size it renders (measured on a street, two edits and three seeds: 0.6 to
    /// 2.5 pixels in the middle at one megapixel, 3.6 to 4.7 at four; its VAE alone, none).
    pub fn edits_drift(self) -> bool {
        self == Family::QwenImage21
    }

    /// Edits a picture following an instruction (the panel's Edit tab): the edit models, and
    /// the models that generate and edit with the same weights (Qwen Image 2.1, Ming Image,
    /// FLUX.2, FIBO 2, MiniMax H3 Image, SenseNova U1.6, Ideogram 4.6). They are shown the picture
    /// whole, as a reference, and render a new one from it.
    ///
    /// Not FLUX.3 Klein, though its templates edit: asked to add a deer to a meadow (2026-10-16,
    /// ComfyUI 0.39, the template's graph) it drew heads growing from chests, fused bodies and
    /// rocks turned half into animals at CFG 3.5, and at the template's CFG 1 no deer or a
    /// shapeless one.
    pub fn edits(self) -> bool {
        matches!(self, Family::QwenImage21 | Family::MingImage | Family::QwenEdit | Family::Flux2 | Family::Fibo2 | Family::MinimaxH3Image | Family::SenseNovaU1 | Family::Ideogram46)
    }

    /// Places what a prompt describes in boxes ("regions", the panel's Create › Regions tab): the
    /// layout format the family was trained on, or `None` when it reads layouts as plain words.
    /// Only models trained on boxes are offered regions; FLUX.2, Qwen Image and the like read
    /// "left side" as prose (the research of 2026-10-30, `docs/ai-generation.md`).
    pub fn layout(self) -> Option<crate::layout::LayoutFormat> {
        use crate::layout::LayoutFormat;
        match self {
            Family::MossImage => Some(LayoutFormat::Moss),
            Family::Ideogram4 | Family::Ideogram46 => Some(LayoutFormat::Ideogram),
            Family::Flux3 => Some(LayoutFormat::Flux3),
            Family::Fibo2 => Some(LayoutFormat::Fibo),
            _ => None,
        }
    }

    /// How many pictures an edit takes besides the one it edits. Qwen Image Edit's encoder has
    /// three image inputs in all; MiniMax H3 Image was trained on up to 16 pictures (its authors'
    /// card), the one it edits and fifteen more. SenseNova U1.6 takes up to five pictures (its
    /// ComfyUI guide), the one it edits and four more. Ideogram 4.6 was trained on more, within a
    /// budget of reference tokens that large pictures use up: five in all is what it was tried
    /// with. The others take [`DEFAULT_REFERENCES`]: what they
    /// were tried with.
    pub fn max_references(self) -> usize {
        match self {
            Family::QwenEdit => 2,
            Family::MinimaxH3Image => MAX_REFERENCES,
            Family::SenseNovaU1 | Family::Ideogram46 => 4,
            _ => DEFAULT_REFERENCES,
        }
    }

    /// A model of this family with the settings its reference workflow uses. File names are the
    /// ones the ComfyUI templates download; the user picks their own in the settings.
    pub fn preset(self) -> Model {
        let base = Model { provider: Provider::Comfy, family: self, name: self.label().to_string(), ..Model::default() };
        match self {
            // CFG 2, not the template's 1: the setting the comparison of 2026-10-13 was judged at.
            Family::ZImage => Model {
                name: "Z-Image Turbo".into(),
                unet: "z_image_turbo_bf16.safetensors".into(),
                clip: "qwen_3_4b.safetensors".into(),
                vae: "ae.safetensors".into(),
                steps: 8,
                cfg: 2.0,
                sampler: "res_multistep".into(),
                scheduler: "simple".into(),
                shift: 3.0,
                ..base
            },
            Family::Krea2 => Model {
                name: "Krea 2 Turbo".into(),
                unet: "krea2_turbo_fp8_scaled.safetensors".into(),
                clip: "qwen3vl_4b_fp8_scaled.safetensors".into(),
                vae: "qwen_image_vae.safetensors".into(),
                steps: 8,
                cfg: 1.0,
                ..base
            },
            // ComfyUI's FLUX 3 Image Klein text-to-image template, undistilled "base" model. The
            // template can also rewrite the prompt with a 9B prompt upsampler first; that is
            // left out.
            Family::Flux3 => Model {
                name: "FLUX.3 Klein".into(),
                unet: "flux3_image_klein_base_int8_convrot.safetensors".into(),
                clip: "qwen3vl_4b_int8_convrot.safetensors".into(),
                vae: "flux2-vae.safetensors".into(),
                steps: 50,
                cfg: 3.5,
                ..base
            },
            Family::Flux2 => Model {
                name: "FLUX.2 Klein 9B".into(),
                unet: "flux-2-klein-base-9b-fp8.safetensors".into(),
                clip: "qwen_3_8b_fp8mixed.safetensors".into(),
                vae: "flux2-vae.safetensors".into(),
                steps: 20,
                cfg: 5.0,
                guidance: 0.0,
                ..base
            },
            Family::Flux1 => Model {
                name: "FLUX.1 Dev".into(),
                unet: "flux1-dev.safetensors".into(),
                clip: "clip_l.safetensors".into(),
                clip2: "t5xxl_fp8_e4m3fn_scaled.safetensors".into(),
                vae: "ae.safetensors".into(),
                steps: 20,
                cfg: 1.0,
                guidance: 3.5,
                ..base
            },
            Family::Ernie => Model {
                name: "Ernie Image".into(),
                unet: "ernie-image.safetensors".into(),
                clip: "ministral-3-3b.safetensors".into(),
                vae: "flux2-vae.safetensors".into(),
                steps: 40,
                cfg: 4.0,
                ..base
            },
            // ComfyUI's HiDream O1 template, size included: 4.2 megapixels is its 2048 x 2048 for
            // a square. At one megapixel the picture came out soft (2026-10-12).
            Family::HidreamO1 => Model {
                name: "HiDream O1".into(),
                checkpoint: "hidream_o1_image_bf16.safetensors".into(),
                steps: 40,
                cfg: 5.0,
                sampler: "dpmpp_2m_sde_gpu".into(),
                scheduler: "normal".into(),
                shift: 8.0,
                megapixels: 4.2,
                ..base
            },
            Family::HidreamI1 => Model {
                name: "HiDream I1".into(),
                unet: "hidream_i1_full_fp8.safetensors".into(),
                clip: "clip_l_hidream.safetensors".into(),
                clip2: "clip_g_hidream.safetensors".into(),
                clip3: "t5xxl_fp8_e4m3fn_scaled.safetensors".into(),
                clip4: "llama_3.1_8b_instruct_fp8_scaled.safetensors".into(),
                vae: "ae.safetensors".into(),
                steps: 50,
                cfg: 5.0,
                sampler: "uni_pc".into(),
                shift: 3.0,
                ..base
            },
            Family::Ideogram4 => Model {
                name: "Ideogram 4".into(),
                unet: "ideogram4_fp8_scaled.safetensors".into(),
                unet2: "ideogram4_unconditional_fp8_scaled.safetensors".into(),
                clip: "qwen3vl_8b_fp8_scaled.safetensors".into(),
                vae: "flux2-vae.safetensors".into(),
                steps: 28,
                // 5, not the template's 7: the setting the comparison of 2026-10-13 was judged at.
                cfg: 5.0,
                shift: 5.0,
                ..base
            },
            // Ideogram's sampler preset for 4.6 dev: 12 steps without guidance. Its schedule
            // ([`IDEOGRAM_46_SCHEDULE`]) is set on the graph's scheduler, not picked by name.
            Family::Ideogram46 => Model {
                name: "Ideogram 4.6".into(),
                unet: IDEOGRAM_46_UNET.into(),
                clip: "qwen3vl_8b_fp8_scaled.safetensors".into(),
                vae: "flux2-vae.safetensors".into(),
                steps: 12,
                cfg: 1.0,
                sampler: "euler".into(),
                ..base
            },
            Family::QwenImage => Model {
                name: "Qwen Image".into(),
                unet: "qwen_image_2512_fp8_e4m3fn.safetensors".into(),
                clip: "qwen_2.5_vl_7b_fp8_scaled.safetensors".into(),
                vae: "qwen_image_vae.safetensors".into(),
                steps: 20,
                cfg: 2.5,
                shift: 3.1,
                ..base
            },
            Family::QwenImage21 => Model {
                name: "Qwen Image 2.1".into(),
                unet: "qwen_image_2.1_int8_convrot.safetensors".into(),
                clip: "qwen3vl_8b_fp8_scaled.safetensors".into(),
                vae: "qwen_image_2.1_vae_bf16.safetensors".into(),
                steps: 25,
                cfg: 1.0,
                ..base
            },
            // Two megapixels, as ComfyUI's template renders it: small type is garbled at one
            // megapixel, and a transparent background rarely comes out there (measured: 1 of 7 at
            // 1024 x 1024, 14 of 20 above it). At four (2672 x 1504) a photographic scene came out
            // waxy, with a third person the prompt did not ask for; the same graph and seed at
            // 1928 x 1088 matched the template's result.
            // ComfyUI's MOSS Image templates (SFT): faster than its authors' 50 steps at CFG 3
            // with the Euler sampler, the authors' negative prompt. 0 megapixels: the
            // selection's own size ([`Family::render_size`]).
            Family::MossImage => Model {
                name: "MOSS Image".into(),
                unet: "moss_image_sft_int8_convrot.safetensors".into(),
                clip: "qwen3.5_9b_w4a8_gptq.safetensors".into(),
                vae: "flux2-vae_small.safetensors".into(),
                steps: 25,
                cfg: 2.5,
                sampler: "er_sde".into(),
                scheduler: "simple".into(),
                negative_prompt: MOSS_NEGATIVE.into(),
                megapixels: 0.0,
                ..base
            },
            // ComfyUI's FIBO 2 Edit (Dev) template, without its prompt enhancer: the full,
            // undistilled model at Bria's 50 steps and CFG 5, with the template's structured
            // negative. A plain instruction ("add a red deer in the meadow") was followed without
            // the enhancer's rewriting, the rest of the picture kept pixel for pixel (2026-10-30,
            // RTX 4090: 50 s for an edit at one megapixel, 24 s for a text to image). The int8
            // text encoder, not the template's bf16 one: the same edits came out the same at the
            // same speed, and FLUX.3 Klein downloads it already.
            Family::Fibo2 => Model {
                name: "FIBO 2 Dev".into(),
                unet: "fibo2_dev_int8_convrot.safetensors".into(),
                clip: "qwen3vl_4b_int8_convrot.safetensors".into(),
                vae: "flux2-vae.safetensors".into(),
                steps: 50,
                cfg: 5.0,
                negative_prompt: FIBO2_NEGATIVE.into(),
                ..base
            },
            // ComfyUI's MiniMax H3 Image templates (ComfyUI 0.45.0): six steps without guidance,
            // at the templates' four megapixels (their notes: the model works from about 4 to 20
            // megapixels and does poorly below). The templates' prompt writer (Qwen 3.5 9B) is
            // left out, as FIBO 2's is: the panel's Enhance does that job.
            Family::MinimaxH3Image => Model {
                name: "MiniMax H3 Image".into(),
                unet: "minimax_h3_image_pruned_int8_convrot.safetensors".into(),
                clip: "qwen3vl_32b_minimax_h3_int8_convrot.safetensors".into(),
                vae: "minimax_h3_image_vae_fp16.safetensors".into(),
                steps: 6,
                cfg: 1.0,
                sampler: "euler".into(),
                scheduler: "simple".into(),
                megapixels: 4.0,
                ..base
            },
            // ComfyUI's SenseNova U1.6 templates in their Turbo mode: the int8 checkpoint with the
            // 8-step LoRA, without guidance, at the templates' four megapixels. Without the LoRA
            // (their Quality mode) it is 50 steps at CFG 4. The templates' prompt writer and
            // self-correction passes are left out: the panel's Enhance does the first.
            Family::SenseNovaU1 => Model {
                name: "SenseNova U1.6".into(),
                checkpoint: SENSENOVA_CHECKPOINT.into(),
                lora: SENSENOVA_TURBO_LORA.into(),
                lora_strength: 1.0,
                steps: 8,
                cfg: 1.0,
                sampler: "euler".into(),
                scheduler: "simple".into(),
                megapixels: 4.0,
                ..base
            },
            Family::MingImage => Model {
                name: "Ming Image 0.2 Design".into(),
                unet: "ming_image_0.2_design_int8_convrot.safetensors".into(),
                clip: "ming_image_0.2_ling_mini_2.0_int8_convrot.safetensors".into(),
                vae: "ming_image_vae_bf16.safetensors".into(),
                steps: 12,
                cfg: 1.0,
                megapixels: 2.0,
                alpha: true,
                ..base
            },
            Family::Flux1Fill => Model {
                name: "FLUX.1 Fill Dev".into(),
                unet: "flux1-fill-dev.safetensors".into(),
                clip: "clip_l.safetensors".into(),
                clip2: "t5xxl_fp16.safetensors".into(),
                vae: "ae.safetensors".into(),
                steps: 20,
                cfg: 1.0,
                guidance: 30.0,
                scheduler: "normal".into(),
                ..base
            },
            Family::QwenInpaint => Model {
                name: "Qwen Image InstantX Inpainting".into(),
                unet: "qwen_image_fp8_e4m3fn.safetensors".into(),
                clip: "qwen_2.5_vl_7b_fp8_scaled.safetensors".into(),
                vae: "qwen_image_vae.safetensors".into(),
                controlnet: "Qwen-Image-InstantX-ControlNet-Inpainting.safetensors".into(),
                steps: 20,
                cfg: 2.5,
                shift: 3.1,
                ..base
            },
            Family::QwenEdit => Model {
                name: "Qwen Image Edit 2511".into(),
                unet: "qwen_image_edit_2511_bf16.safetensors".into(),
                clip: "qwen_2.5_vl_7b_fp8_scaled.safetensors".into(),
                vae: "qwen_image_vae.safetensors".into(),
                steps: 20,
                cfg: 2.5,
                shift: 3.0,
                ..base
            },
            Family::Checkpoint => Model { steps: 25, cfg: 7.0, scheduler: "normal".into(), ..base },
            Family::Custom => base,
        }
    }
}

/// Ideogram 4.6 dev's diffusion model as Ideogram publishes it for ComfyUI
/// (ideogram-ai/Ideogram-4.6-dev-Comfy). Its VAE is FLUX.2's: ComfyUI 0.48 applies 4.6's own
/// latent statistics itself, so a VAE with them built in (as LayerShop used before 0.48)
/// decodes its pictures washed out.
pub const IDEOGRAM_46_UNET: &str = "ideogram_4.6_int8_convrot.safetensors";
/// Ideogram 4.6 dev's schedule, its `V4_6_TURBO_12` preset as `(mu, std, alpha)`: a logit-normal
/// schedule whose mean is `mu` plus `alpha` times the log of the pixel count over 512².
pub const IDEOGRAM_46_SCHEDULE: (f64, f64, f64) = (1.25, 2.25, 0.25);

/// Is the LoRA in `file` Ideogram 4.6's prompt writer ([`IDEOGRAM_46_MAGIC_LORA`] and others
/// named like it)? It changes the text encoder so that it writes captions, and does
/// nothing to the picture as an image model's LoRA: it belongs in Ideogram 4.6's
/// [`Model::enhancer`].
pub fn writes_prompts(file: &str) -> bool {
    let name = file.rsplit(['/', '\\']).next().unwrap_or(file).to_ascii_lowercase();
    ["magic_prompt", "magic-prompt", "magicprompt"].iter().any(|n| name.contains(n))
}

/// Ideogram 4.6's Magic Prompt LoRA as Ideogram publishes it (ideogram-ai/Ideogram-4.6-dev-Comfy,
/// `models/loras`), its size, and its key in the Local AI setup's manifest: Magic Prompt's file
/// ([`Model::enhancer`], [`writes_prompts`]).
pub const IDEOGRAM_46_MAGIC_LORA: &str = "qwen3vl_8b_ideogram_4.6_magic_prompt_lora_bf16.safetensors";
pub const IDEOGRAM_46_MAGIC_LORA_SIZE: u64 = 840_052_936;
pub fn ideogram_46_magic_key() -> String {
    format!("loras/{IDEOGRAM_46_MAGIC_LORA}")
}

/// The files LayerShop 0.24.4 Preview 1 set Ideogram 4.6 up with, before ComfyUI ran it: a
/// repack of the early-access weights that was never published, and a VAE with 4.6's latent
/// statistics built in (which ComfyUI 0.48 applies again, washing pictures out). Each with the
/// file Ideogram publishes for ComfyUI that takes its place.
const RETIRED_IDEOGRAM_46_FILES: [(&str, &str, &str); 2] =
    [("unet", "ideogram4.6_dev_fp8_scaled.safetensors", IDEOGRAM_46_UNET), ("vae", "ideogram4.6_vae.safetensors", "flux2-vae.safetensors")];

/// Saved settings (`integrations.ai`, as JSON) brought up to date: an Ideogram 4.6 model still on
/// Preview 1's files ([`RETIRED_IDEOGRAM_46_FILES`]) is given the published ones. Its old file
/// can't be downloaded anywhere, so it could only ever show as missing; with the published file
/// the model settings offer to install it. Anything else is left as it is.
pub fn migrate_saved(ai: &mut serde_json::Value) {
    let Some(models) = ai.get_mut("models").and_then(serde_json::Value::as_array_mut) else { return };
    for model in models.iter_mut().filter_map(serde_json::Value::as_object_mut) {
        if model.get("family").and_then(serde_json::Value::as_str) != Some(Family::Ideogram46.key()) {
            continue;
        }
        for (key, old, new) in RETIRED_IDEOGRAM_46_FILES {
            if model.get(key).and_then(serde_json::Value::as_str).is_some_and(|f| f.trim() == old) {
                model.insert(key.into(), new.into());
            }
        }
    }
}

/// [`migrate_saved`] for models already read: the settings file (`config.toml`) is read into
/// [`Model`]s by the settings store, not as JSON, so its load applies this.
pub fn migrate_models(models: &mut [Model]) {
    for model in models.iter_mut().filter(|m| m.family == Family::Ideogram46) {
        for (key, old, new) in RETIRED_IDEOGRAM_46_FILES {
            let file = match key {
                "unet" => &mut model.unet,
                "vae" => &mut model.vae,
                _ => continue,
            };
            if file.trim() == old {
                *file = new.into();
            }
        }
    }
}

/// SenseNova U1.6's checkpoint as ComfyUI's templates name it, and its 8-step LoRA.
pub const SENSENOVA_CHECKPOINT: &str = "sensenova_u1.6_8b_mot_int8_convrot.safetensors";
pub const SENSENOVA_TURBO_LORA: &str = "sensenova_u1.6_8b_mot_8step_lora_bf16.safetensors";
/// SenseNova U1.6's steps and CFG without its 8-step LoRA (the templates' Quality mode).
pub const SENSENOVA_QUALITY: (u32, f64) = (50, 4.0);

/// The sizes MOSS Image renders well, in megapixels: its authors' range.
pub const MOSS_MEGAPIXELS: (f64, f64) = (0.25, 4.0);
/// MOSS Image's negative prompt, as its authors recommend it.
pub const MOSS_NEGATIVE: &str = "nsfw, worst quality, bad anatomy, watermark, jpeg artifact";
/// FIBO 2 Dev's negative prompt, a structured caption of what to steer away from (ComfyUI's
/// FIBO 2 Edit template). Only CFG above 1 reads it: the distilled Turbo model runs without.
pub const FIBO2_NEGATIVE: &str = r#"{"short_description":"","objects":[{"description":"the main subject","texture":"smooth, featureless, plastic-like, airbrushed, no fine surface detail","appearance_details":"soft blurred edges, simplified shapes, no fine detail","skin_tone_and_texture":"waxy airbrushed skin, poreless, plastic smooth"}],"background_setting":"a plain seamless studio backdrop, perfectly smooth gradient, blurred and featureless, no visible texture","lighting":{},"aesthetics":{"artifacts":["oversaturated colours","neon colour cast","overexposed highlights","lens flare","slight blur","motion blur","haze"]},"photographic_characteristics":{"depth_of_field":"shallow, heavy bokeh obscuring most of the frame","focus":"soft, slightly out of focus, lacking fine texture"},"style_medium":"","context":"","artistic_style":""}"#;

/// The most reference pictures any model is given besides the one it edits, and the most a
/// document keeps (`ai.generate`'s `references`, `ai.setReferences`, the Edit tab's chips). Each
/// model takes its own number ([`Model::max_references`]): this is MiniMax H3 Image's.
pub const MAX_REFERENCES: usize = 15;
/// The reference pictures a model takes unless it is known to take more or fewer
/// ([`Family::max_references`]), the cloud models among them.
pub const DEFAULT_REFERENCES: usize = 3;
/// Nano Banana 3's: fourteen pictures in all, less the one it edits and its mask.
const NANO_BANANA_3_REFERENCES: usize = 12;
/// Muse Image 2's: ten pictures in all, less the one it edits.
const MUSE_IMAGE_2_REFERENCES: usize = 9;

/// The most LoRAs one generation stacks (`ai.generate`'s `loras`, the panel's Advanced rows).
pub const MAX_LORAS: usize = 5;
/// The strengths a LoRA may be given (the panel's slider and field): below 0 steers away from
/// what the LoRA learnt.
pub const LORA_STRENGTHS: std::ops::RangeInclusive<f64> = -10.0..=10.0;

/// A LoRA a local model offers the AI Gen panel ([`Model::loras`]): set up once in the model's
/// settings, then added to a generation with a strength of its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Lora {
    /// The file, as ComfyUI names it under `models/loras` (with its subfolder, if any).
    pub file: String,
    /// Shown in the panel; empty: [`Lora::label`] makes one from the file.
    pub name: String,
    /// The strength it starts at when added to a generation.
    pub strength: f64,
    /// Words the LoRA was trained to answer to, added to the prompt while it is used.
    pub trigger: String,
}

impl Default for Lora {
    fn default() -> Self {
        Lora { file: String::new(), name: String::new(), strength: 1.0, trigger: String::new() }
    }
}

impl Lora {
    /// Its name, or one made from its file: no folder or extension, `_` and `-` as spaces
    /// (`styles/ghibli_style-v2.safetensors` is "ghibli style v2").
    pub fn label(&self) -> String {
        label_of(&self.name, &self.file)
    }
}

/// A LoRA's name, or one made from its file ([`Lora::label`]).
pub fn label_of(name: &str, file: &str) -> String {
    let name = name.trim();
    if !name.is_empty() {
        return name.to_string();
    }
    let base = file.trim().rsplit(['/', '\\']).next().unwrap_or("");
    let stem = base.rsplit_once('.').filter(|(stem, ext)| !stem.is_empty() && !ext.contains(' ')).map_or(base, |(stem, _)| stem);
    stem.split(['_', '-']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The model an edit runs when the user chose none, among `offered` (in the panel's order): a
/// local Qwen Image 2.1, the recommended edit model (the user's call, 2026-10-16), ahead of the
/// cloud models listed first; else the first offered.
pub fn preferred_edit<'a>(offered: impl IntoIterator<Item = &'a Model>) -> Option<&'a Model> {
    let offered: Vec<&Model> = offered.into_iter().collect();
    offered.iter().copied().find(|m| m.provider.is_local() && m.family == Family::QwenImage21).or_else(|| offered.first().copied())
}

/// One image generator and its rendering parameters. Every field is stored for every model so
/// the settings stay a flat record; a family or provider reads only the ones it needs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Model {
    /// Stable id (`ai.generate {"model": id}`); unique among the user's models.
    pub id: String,
    /// Shown in the AI Gen panel's model list.
    pub name: String,
    pub provider: Provider,
    /// Listed in the AI Gen panel.
    pub enabled: bool,

    // ----- local (ComfyUI) -----
    pub family: Family,
    /// Diffusion model file (`models/diffusion_models` or `models/unet`).
    pub unet: String,
    /// Second diffusion model: Ideogram 4's unconditional model.
    pub unet2: String,
    /// All-in-one checkpoint file (`models/checkpoints`), for checkpoint families.
    pub checkpoint: String,
    /// Text encoder files (`models/text_encoders`); families use the first one, two or four.
    pub clip: String,
    pub clip2: String,
    pub clip3: String,
    pub clip4: String,
    /// VAE file (`models/vae`).
    pub vae: String,
    /// ControlNet file (`models/controlnet`): the inpainting ControlNet of [`Family::QwenInpaint`].
    pub controlnet: String,
    /// Optional LoRA file (`models/loras`) and its strength, always applied: the speed LoRA a
    /// few-step schedule needs (Qwen's Lightning), which `steps` and `cfg` are set for.
    pub lora: String,
    pub lora_strength: f64,
    /// The LoRAs the AI Gen panel offers for this model, each added to a generation with its
    /// own strength ([`crate::Job::loras`]). Not for checkpoint-less custom workflows.
    pub loras: Vec<Lora>,
    /// HiDream O1, text to image: a text encoder that can write (Gemma 4, `models/text_encoders`).
    /// It rewrites the prompt as the one descriptive paragraph the model was trained on before
    /// the picture is rendered. Ideogram 4.6, text to image and edits: Ideogram's prompt-writing
    /// LoRA (`models/loras`, [`writes_prompts`]), which rewrites the prompt as the caption the
    /// model was trained on. Empty: the prompt goes in as typed.
    pub enhancer: String,
    /// HiDream O1, text to image: the Z-Image Turbo files (diffusion model, text encoder, VAE)
    /// that go over the result once more at `refine_strength` (a denoise, 0..=1), which gives
    /// skin and fabric their fine texture. An empty `refiner` leaves the pass out.
    pub refiner: String,
    pub refiner_clip: String,
    pub refiner_vae: String,
    pub refine_strength: f64,
    pub steps: u32,
    pub cfg: f64,
    pub sampler: String,
    pub scheduler: String,
    /// Model sampling shift (families with [`Family::has_shift`]); HiDream O1's noise scale.
    pub shift: f64,
    /// Distilled guidance (FLUX); 0 leaves the node out.
    pub guidance: f64,
    /// Fixed seed, or -1 for a new one each time.
    pub seed: i64,
    pub negative_prompt: String,
    /// Custom family: the workflow in ComfyUI's API format (Workflow › Export (API)), with
    /// `%prompt%`, `%negative%`, `%width%`, `%height%`, `%seed%`, `%steps%` and `%cfg%` where
    /// those values go; for inpainting also `%image%` and `%mask%` (the names of the uploaded
    /// image and mask, for Load Image nodes) and `%denoise%`.
    pub workflow: String,

    // ----- both -----
    /// The size the model renders at, in megapixels, with the selection's aspect ratio; the
    /// result is then fitted to the selection. 0 renders at the selection's own size.
    pub megapixels: f64,
    /// An OpenAI model can return a transparent background (it is sent `background:
    /// transparent`). Other models ignore it: [`Model::can_alpha`] decides from what each request
    /// can ask for, so settings that marked a model that can't (older versions let any be
    /// ticked) don't offer the Alpha Channel box for it.
    pub alpha: bool,
    /// Offered for inpainting (the panel's Edit tab). `None`: what its architecture or
    /// provider can do ([`Model::can_inpaint`]); the settings' checkbox overrides that.
    pub inpaint: Option<bool>,

    // ----- cloud -----
    /// The provider's model id (`gpt-image-2.5-sunburst`, `gemini-3-pro-image-preview`, …). For
    /// Black Forest Labs it is the endpoint (`flux-3-image`).
    pub api_model: String,
    /// OpenAI: `auto`, `low`, `medium`, `high`, and for GPT Image 2.5 `xhigh` or `max`. xAI:
    /// `auto`, `low` or `medium`.
    pub quality: String,
    /// Gemini and Black Forest Labs: `1K`, `2K` or `4K`. xAI: `1K` or `2K`.
    pub image_size: String,

    /// Named sets of this model's settings the user saved ("Max Quality", "Fast Draft", …), to
    /// load back with one choice ([`Model::with_preset`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub presets: Vec<ModelPreset>,
}

/// A named set of a model's settings ([`Model::presets`]): every setting but those that make the
/// model what it is ([`PRESET_KEPT`]). Settings a preset doesn't name (one saved before they
/// existed) keep the model's values when it is loaded.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModelPreset {
    pub name: String,
    /// The settings, keyed as the model's own (`steps`, `cfg`, `sampler`, `quality`, …).
    pub settings: serde_json::Map<String, serde_json::Value>,
}

/// The settings (by their keys in the preferences) a preset leaves as they are: the model's
/// identity, its kind and file set-up that would make it another model, whether it is offered,
/// its LoRA library and its presets themselves.
pub const PRESET_KEPT: [&str; 10] = ["id", "name", "provider", "enabled", "family", "apiModel", "workflow", "inpaint", "loras", "presets"];

/// The longest a preset's name may be, in characters.
pub const PRESET_NAME_MAX: usize = 64;

/// The most presets a model keeps.
pub const MAX_PRESETS: usize = 50;

impl Default for Model {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            provider: Provider::Comfy,
            enabled: true,
            family: Family::ZImage,
            unet: String::new(),
            unet2: String::new(),
            checkpoint: String::new(),
            clip: String::new(),
            clip2: String::new(),
            clip3: String::new(),
            clip4: String::new(),
            vae: String::new(),
            controlnet: String::new(),
            lora: String::new(),
            lora_strength: 1.0,
            loras: Vec::new(),
            enhancer: String::new(),
            refiner: String::new(),
            refiner_clip: String::new(),
            refiner_vae: String::new(),
            refine_strength: 0.35,
            steps: 20,
            cfg: 1.0,
            sampler: "euler".into(),
            scheduler: "simple".into(),
            shift: 3.0,
            guidance: 0.0,
            seed: -1,
            negative_prompt: String::new(),
            workflow: String::new(),
            megapixels: 1.0,
            alpha: false,
            inpaint: None,
            api_model: String::new(),
            quality: "auto".into(),
            image_size: "1K".into(),
            presets: Vec::new(),
        }
    }
}

impl Model {
    /// The settings a preset saved now would hold: all of them but [`PRESET_KEPT`].
    pub fn preset_settings(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut settings = match serde_json::to_value(self) {
            Ok(serde_json::Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        };
        for key in PRESET_KEPT {
            settings.remove(key);
        }
        settings
    }

    /// This model with `preset`'s settings in place of its own; what makes it this model
    /// ([`PRESET_KEPT`]) and the settings the preset doesn't name stay. A setting the preset
    /// holds a value of the wrong kind for (a hand-edited file) leaves the model as it is.
    pub fn with_preset(&self, preset: &ModelPreset) -> Model {
        let Ok(serde_json::Value::Object(mut map)) = serde_json::to_value(self) else { return self.clone() };
        for (key, value) in &preset.settings {
            if !PRESET_KEPT.contains(&key.as_str()) && map.contains_key(key) {
                map.insert(key.clone(), value.clone());
            }
        }
        serde_json::from_value(serde_json::Value::Object(map)).unwrap_or_else(|_| self.clone())
    }

    /// The preset named `name` (case and surrounding spaces aside).
    pub fn preset(&self, name: &str) -> Option<&ModelPreset> {
        let name = name.trim();
        self.presets.iter().find(|p| p.name.trim().eq_ignore_ascii_case(name))
    }

    /// The first preset whose settings this model has now: the one last loaded, unless a
    /// setting was changed since.
    pub fn matching_preset(&self) -> Option<&ModelPreset> {
        self.presets.iter().find(|p| self.with_preset(p) == *self)
    }

    /// Saves the model's settings as preset `name`, in place of one of that name, else after
    /// the others. Errors for an empty or overlong name, or when [`MAX_PRESETS`] are kept.
    pub fn save_preset(&mut self, name: &str) -> std::result::Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("a preset needs a name".into());
        }
        if name.chars().count() > PRESET_NAME_MAX || name.chars().any(char::is_control) {
            return Err(format!("a preset's name is at most {PRESET_NAME_MAX} characters, on one line"));
        }
        let preset = ModelPreset { name: name.to_string(), settings: self.preset_settings() };
        let full = self.presets.len() >= MAX_PRESETS;
        match self.presets.iter_mut().find(|p| p.name.trim().eq_ignore_ascii_case(name)) {
            Some(slot) => *slot = preset,
            None if full => return Err(format!("a model keeps {MAX_PRESETS} presets at most: delete one first")),
            None => self.presets.push(preset),
        }
        Ok(())
    }

    /// Removes preset `name`. Returns whether there was one.
    pub fn delete_preset(&mut self, name: &str) -> bool {
        let name = name.trim();
        let before = self.presets.len();
        self.presets.retain(|p| !p.name.trim().eq_ignore_ascii_case(name));
        self.presets.len() != before
    }

    /// A cloud model with the provider's defaults.
    pub fn cloud(provider: Provider, name: &str, api_model: &str, alpha: bool) -> Model {
        Model { provider, name: name.into(), api_model: api_model.into(), alpha, ..Model::default() }
    }

    /// Offered for inpainting: the user's choice when they made one, else what the model does
    /// well. Local: [`Family::inpaints`], and a custom workflow that takes an `%image%`. Cloud
    /// models can be sent the picture and a mask, but repaint more than was asked: off unless
    /// the user ticks the box.
    pub fn can_inpaint(&self) -> bool {
        // Nano Banana 3 too: its hard mask serves a Change with a selection, which then paints only
        // there, so a second way (Fill) would only add a choice. Ticking the box still offers it.
        self.inpaint.unwrap_or(match self.provider {
            Provider::Comfy if self.family == Family::Custom => self.workflow.contains("%image%"),
            Provider::Comfy => self.family.inpaints(),
            Provider::Openai | Provider::Gemini | Provider::Xai | Provider::Meta | Provider::Bfl | Provider::Openrouter => false,
        })
    }

    /// Generates from a prompt alone (the panel's Create tab): everything but the dedicated
    /// inpainting and edit models.
    pub fn can_generate(&self) -> bool {
        !(self.provider.is_local() && (self.family.inpaint_only() || self.family.edit_only()))
    }

    /// Edits a picture following an instruction (the panel's Edit tab). Local:
    /// [`Family::edits`]. Cloud models are sent the picture and the instruction.
    pub fn can_edit(&self) -> bool {
        match self.provider {
            Provider::Comfy => self.family.edits(),
            Provider::Openai | Provider::Gemini | Provider::Xai | Provider::Meta | Provider::Bfl | Provider::Openrouter => true,
        }
    }

    /// Returns a transparent background when a job asks for one ([`crate::Job::alpha`], the
    /// panel's Alpha Channel box). Local: Ming Image and Qwen Image 2.1, the architectures whose
    /// workflows here ask for it in the model's own words (their VAEs decode RGBA); the others'
    /// graphs decode RGB. Cloud: an OpenAI model marked [`Model::alpha`] (the GPT Image models,
    /// sent `background: transparent`), an OpenRouter model marked for it (its endpoint lists
    /// `background`), and Nano Banana 3 ([`Model::is_nano_banana_3`]), the only Gemini model that
    /// takes `background`; the other providers' requests have no way to ask.
    pub fn can_alpha(&self) -> bool {
        match self.provider {
            Provider::Comfy => matches!(self.family, Family::MingImage | Family::QwenImage21),
            Provider::Openai | Provider::Openrouter => self.alpha,
            Provider::Gemini => self.is_nano_banana_3(),
            Provider::Xai | Provider::Meta | Provider::Bfl => false,
        }
    }

    /// Google's Nano Banana 3 (`gemini-nano-banana-3`): asked through the Interactions API, which
    /// returns lossless PNG, takes a transparent background and more aspect ratios, and reports
    /// the tokens it billed ([`crate::cloud::nano_banana_3_request`]).
    pub fn is_nano_banana_3(&self) -> bool {
        self.provider == Provider::Gemini && self.api_model.trim().starts_with("gemini-nano-banana-3")
    }

    /// Meta's Muse Image 2 (`muse-image-2.0`): renders the pixel size it is asked for (Muse
    /// Image 1 takes only a shape from it), in shapes up to 4:1, and takes nine references,
    /// which its prompt calls `@Image2`, `@Image3`, … ([`crate::cloud::meta_request`]).
    pub fn is_muse_image_2(&self) -> bool {
        self.provider == Provider::Meta && self.api_model.trim().starts_with("muse-image-2")
    }

    /// Can return an animated GIF ([`crate::Job::animation`]): OpenAI's GPT Image 2.6 models.
    pub fn can_animate(&self) -> bool {
        self.provider == Provider::Openai && self.api_model.trim().starts_with("gpt-image-2.6")
    }

    /// The layout format the model reads its regions in ([`Family::layout`]); of the cloud
    /// models, Black Forest Labs' FLUX 3 endpoints. `None`: the model is offered no regions.
    pub fn layout(&self) -> Option<crate::layout::LayoutFormat> {
        match self.provider {
            Provider::Comfy => self.family.layout(),
            Provider::Bfl if self.api_model.trim().starts_with("flux-3") => Some(crate::layout::LayoutFormat::Flux3),
            Provider::Openai | Provider::Gemini | Provider::Xai | Provider::Meta | Provider::Bfl | Provider::Openrouter => None,
        }
    }

    /// LoRAs can be added to its generations ([`Model::loras`]): a local model whose graph is
    /// built here and loads a diffusion model or an all-in-one checkpoint of its own (not a
    /// custom workflow, and not the checkpoint families with graphs of their own).
    pub fn takes_loras(&self) -> bool {
        self.provider.is_local() && self.family != Family::Custom && (!self.family.uses_checkpoint() || self.family == Family::Checkpoint)
    }

    /// The LoRA of [`Model::loras`] that `wanted` names, by file or by name (ignoring case).
    pub fn lora(&self, wanted: &str) -> Option<&Lora> {
        let wanted = wanted.trim();
        self.loras.iter().find(|l| l.file.trim() == wanted).or_else(|| self.loras.iter().find(|l| l.label().eq_ignore_ascii_case(wanted)))
    }

    /// How many reference pictures an edit with this model takes ([`MAX_REFERENCES`] at most).
    /// Nano Banana 3 takes 14 pictures in all: the one it edits, its mask and twelve more;
    /// Muse Image 2 ten: the one it edits and nine more.
    pub fn max_references(&self) -> usize {
        if self.provider.is_local() {
            self.family.max_references()
        } else if self.is_nano_banana_3() {
            NANO_BANANA_3_REFERENCES
        } else if self.is_muse_image_2() {
            MUSE_IMAGE_2_REFERENCES
        } else {
            DEFAULT_REFERENCES
        }
    }

    /// Is told where to paint by a mask of its own (`reference_type: mask`), and leaves the
    /// rest of the picture as it was: Nano Banana 3. Its mask ([`crate::Source::mask`]) is then
    /// opaque, white where it may paint and black where the picture stays, and it is given the
    /// prompt as typed. Other cloud models are shown a mask as a second picture with an
    /// instruction, and the layer's mask hides what they change outside it.
    pub fn takes_hard_mask(&self) -> bool {
        self.is_nano_banana_3()
    }

    /// The cloud models offered by "Add Model". GPT Image 2.5 and 2 stay offered beside 2.6, the
    /// default: some prefer the look of their pictures.
    pub fn cloud_presets() -> Vec<Model> {
        vec![
            Model::cloud(Provider::Openai, "GPT Image 2.6 Sunburst", "gpt-image-2.6-sunburst", true),
            Model::cloud(Provider::Openai, "GPT Image 2.6 Flare", "gpt-image-2.6-flare", true),
            Model::cloud(Provider::Openai, "GPT Image 2.5 Sunburst", "gpt-image-2.5-sunburst", true),
            Model::cloud(Provider::Openai, "GPT Image 2.5 Flare", "gpt-image-2.5-flare", true),
            Model::cloud(Provider::Openai, "GPT Image 2", "gpt-image-2", false),
            Model::cloud(Provider::Gemini, "Nano Banana 3", "gemini-nano-banana-3", true),
            Model::cloud(Provider::Gemini, "Nano Banana 2.1", "gemini-nano-banana-2.1", false),
            Model::cloud(Provider::Gemini, "Nano Banana Pro", "gemini-3-pro-image-preview", false),
            Model::cloud(Provider::Gemini, "Nano Banana 2", "gemini-3.1-flash-image-preview", false),
            Model::cloud(Provider::Xai, "Grok Imagine Image 2.0", "grok-imagine-image-2.0", false),
            // About two megapixels: the size the default models were compared at (1920 × 1080).
            Model { megapixels: 2.0, ..Model::cloud(Provider::Meta, "Muse Image 2", "muse-image-2.0", false) },
            Model::cloud(Provider::Meta, "Muse Image", "muse-image-1.0", false),
            Model::cloud(Provider::Bfl, "FLUX 3 Image", "flux-3-image", false),
            // Through OpenRouter: one key for all of these. Each is marked `alpha` when its
            // endpoint takes `background: transparent`.
            Model::cloud(Provider::Openrouter, "Qwen Image 2.1 Pro (OpenRouter)", "qwen/qwen-image-2.1-pro", false),
            Model::cloud(Provider::Openrouter, "GPT Image 2.6 Sunburst (OpenRouter)", "openai/gpt-image-2.6-sunburst", true),
            Model::cloud(Provider::Openrouter, "Nano Banana 3 (OpenRouter)", "google/gemini-nano-banana-3", true),
            Model::cloud(Provider::Openrouter, "FLUX 3 Image (OpenRouter)", "black-forest-labs/flux-3-image", false),
            Model::cloud(Provider::Openrouter, "Seedream 5.5 (OpenRouter)", "bytedance-seed/seedream-5-5", true),
        ]
    }

    /// The four-step Klein. Keep the family's manual preset on the undistilled 9B.
    pub(crate) fn flux2_klein_4b() -> Model {
        Model {
            name: "FLUX.2 Klein 4B".into(),
            unet: "flux-2-klein-4b-fp8.safetensors".into(),
            clip: "qwen_3_4b.safetensors".into(),
            steps: 4,
            cfg: 1.0,
            ..Family::Flux2.preset()
        }
    }

    /// The models a new installation lists, best and newest first: the cloud models (in the
    /// order of Artificial Analysis' text-to-image board of 2026-10-13, with GPT Image 2.6 in
    /// place of 2.5 since 2026-11-26), then the local ones.
    /// Each has the settings it was judged at: one prompt rendered by every model at
    /// 1920 x 1080 on 2026-10-13. The local entries name the files that comparison ran; Scan
    /// Server points an entry at the file the user's server has of the same model
    /// ([`crate::detect::same_variant`]).
    pub fn defaults() -> Vec<Model> {
        let cloud = |name: &str| Model::cloud_presets().into_iter().find(|m| m.name == name);
        let local = |family: Family, name: &str| Model { name: name.into(), ..family.preset() };
        let models = [
            // In place of 2.5 since 2026-11-26: newer, and they also make animated GIFs (Animate
            // (GIF)). 2.5 stays under Add Model.
            cloud("GPT Image 2.6 Sunburst"),
            cloud("GPT Image 2.6 Flare"),
            cloud("Grok Imagine Image 2.0"),
            cloud("Nano Banana 2"),
            cloud("FLUX 3 Image"),
            // In place of Muse Image since 2026-12-18: newer, renders the size it is asked for, and
            // takes nine references; tried against the live API that day. Muse Image stays under
            // Add Model.
            cloud("Muse Image 2"),
            cloud("Nano Banana Pro"),
            Some(local(Family::QwenImage21, "Qwen Image 2.1")),
            Some(Model { unet: "krea2_turbo_int8_convrot.safetensors".into(), ..local(Family::Krea2, "Krea 2 Turbo") }),
            Some(Model { unet: "z_image_turbo_int8_convrot.safetensors".into(), ..local(Family::ZImage, "Z-Image Turbo") }),
            // In place of FLUX.2 Klein 9B since 2026-10-16 (not in that comparison): tried
            // against it on the same server, faster and as good, at its template's settings.
            Some(local(Family::Flux3, "FLUX.3 Klein")),
            // Added 2026-10-18 (not in that comparison): renders at the selection's own size and
            // places its subject to fill it.
            Some(local(Family::MossImage, "MOSS Image")),
            // Added 2026-10-30 (not in that comparison): edits as well as it generates, beside
            // Qwen Image 2.1, which stays the recommended edit model ([`preferred_edit`]).
            Some(local(Family::Fibo2, "FIBO 2 Dev")),
            // Added 2026-11-12 (not in that comparison): generates and edits in six steps, with up
            // to three references; Qwen Image 2.1 stays the recommended edit model.
            Some(local(Family::MinimaxH3Image, "MiniMax H3 Image")),
            // Added 2026-12-01 (not in that comparison): generates and edits in eight steps with
            // its Turbo LoRA, with up to four references; Qwen Image 2.1 stays the recommended
            // edit model.
            Some(local(Family::SenseNovaU1, "SenseNova U1.6")),
            Some(Model::flux2_klein_4b()),
            // Added 2026-12-10 (not in that comparison), on ComfyUI's own nodes for it (0.48):
            // lettering like Ideogram 4, and edits with up to four references; Qwen Image 2.1
            // stays the recommended edit model.
            Some(local(Family::Ideogram46, "Ideogram 4.6")),
            Some(local(Family::Ideogram4, "Ideogram 4")),
            // With its prompt written by Gemma 4 and the result refined by Z-Image Turbo.
            Some(Model {
                enhancer: "gemma4_e4b_it_fp8_scaled.safetensors".into(),
                refiner: "z_image_turbo_bf16.safetensors".into(),
                refiner_clip: "qwen_3_4b.safetensors".into(),
                refiner_vae: "ae.safetensors".into(),
                ..local(Family::HidreamO1, "HiDream O1")
            }),
            Some(Model { unet: "ernie-image-turbo.safetensors".into(), steps: 8, cfg: 1.0, megapixels: 2.0, ..local(Family::Ernie, "Ernie Image Turbo") }),
            Some(local(Family::MingImage, "Ming Image 0.2 Design")),
        ];
        let mut settings = Settings::default_without_models();
        for mut model in models.into_iter().flatten() {
            model.id = settings.unique_id(&model.name);
            settings.models.push(model);
        }
        settings.models
    }

    /// Where the model stands in the recommended order: lower is better and newer. Cloud models
    /// by their place on Artificial Analysis' text-to-image board (2026-10-13), local ones by
    /// architecture (the text-to-image ones as the comparison of that day left them, then the
    /// older ones and those that only edit or inpaint). A model this table doesn't know comes
    /// after the ones it does, among its own kind.
    pub fn rank(&self) -> usize {
        /// Model ids by their beginning: `gemini-3.1-flash-image` is also its `-preview`.
        const CLOUD: [&str; 16] = [
            // Released 2026-11-04, after that board: ahead of 2.5, which it follows.
            "gpt-image-2.6-sunburst",
            "gpt-image-2.6-flare",
            "gpt-image-2.5-sunburst",
            "gpt-image-2.5-flare",
            "gpt-image-2",
            // Released 2026-12-08, after that board: ahead of 2.1, which it follows.
            "gemini-nano-banana-3",
            "gemini-nano-banana-2.1",
            "grok-imagine-image-2",
            "gemini-3.1-flash-image",
            "flux-3",
            // Released 2026-12-16, after that board: ahead of Muse Image 1, which it follows.
            "muse-image-2",
            "muse-image",
            "gpt-image-1.5",
            "gemini-3-pro-image",
            "flux-2",
            "grok-imagine",
        ];
        const LOCAL: [Family; 22] = [
            Family::QwenImage21,
            Family::Krea2,
            Family::ZImage,
            Family::Flux3,
            Family::MossImage,
            Family::Fibo2,
            Family::MinimaxH3Image,
            Family::SenseNovaU1,
            Family::Flux2,
            Family::Ideogram46,
            Family::Ideogram4,
            Family::HidreamO1,
            Family::Ernie,
            Family::MingImage,
            Family::QwenImage,
            Family::HidreamI1,
            Family::Flux1,
            Family::Checkpoint,
            Family::QwenEdit,
            Family::Flux1Fill,
            Family::QwenInpaint,
            Family::Custom,
        ];
        if self.provider.is_local() {
            LOCAL.iter().position(|f| *f == self.family).unwrap_or(LOCAL.len())
        } else {
            let id = self.api_model.trim();
            CLOUD.iter().position(|known| id.starts_with(known)).unwrap_or(CLOUD.len())
        }
    }

    /// The file that makes a local model what it is: its checkpoint, else its diffusion model.
    pub fn main_file(&self) -> &str {
        if self.checkpoint.trim().is_empty() { self.unet.trim() } else { self.checkpoint.trim() }
    }

    /// Its files come from one checkpoint (`models/checkpoints`) that holds the diffusion model,
    /// the text encoder and the VAE: the families that only come that way, and Qwen Image Edit
    /// given an all-in-one merge (such as Phr00t's Qwen Image Edit Rapid AIO) as its checkpoint.
    pub fn loads_checkpoint(&self) -> bool {
        self.family.uses_checkpoint() || (self.family == Family::QwenEdit && !self.checkpoint.trim().is_empty())
    }
}

/// `integrations.ai` in the preferences. API keys are not part of it: they are kept apart from
/// the preferences (which agents can read with `prefs.get`), see the engine's `ai_cmds`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// The ComfyUI server that runs local models.
    pub comfy_url: String,
    /// Start ComfyUI when a local model is used and no server answers at `comfy_url` (and stop it
    /// again when the app quits). A server that is already running is used as it is.
    pub comfy_autostart: bool,
    /// Also start it when the app starts (with [`Self::comfy_autostart`] on), in the background,
    /// so it is ready by the first local generation instead of starting then.
    pub comfy_start_with_app: bool,
    /// How to start it (see [`crate::launch`]).
    pub comfy_launch: crate::launch::Launch,
    /// The user sets up local AI themselves (their own ComfyUI, their own models): the app
    /// doesn't offer its setup wizard, and takes local models as set up.
    pub setup_manual: bool,
    /// Give up on a generation after this long.
    pub timeout_seconds: u32,
    /// Offer cloud models in the AI Gen panel's model lists.
    pub show_cloud: bool,
    /// Offer local models in the AI Gen panel's model lists.
    pub show_local: bool,
    /// The groups of Preferences › Manage Models' list that are folded away (`cloud`,
    /// `internal`, `external`, `missing`): the user's view of the list, kept across launches.
    pub list_collapsed: Vec<String>,
    /// The models, in the order the user gave them: the panel lists the cloud ones first, then
    /// the local ones, each kind in this order ([`Settings::listed`]).
    pub models: Vec<Model>,
    /// Prompt enhancement: the text model that rewrites the AI Gen panel's prompt.
    pub enhance: crate::enhance::EnhanceSettings,
    /// Generative Fill: the model Edit › Fill's AI Gen contents runs, and how.
    pub fill: crate::fill::FillSettings,
    /// AI upscaling in Free Transform: its model, and whether it is on.
    pub upscale: crate::upscale::UpscaleSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self { models: Model::defaults(), ..Self::default_without_models() }
    }
}

impl Settings {
    /// The defaults with an empty model list.
    pub fn default_without_models() -> Self {
        Self {
            comfy_url: "http://127.0.0.1:8188".into(),
            comfy_autostart: false,
            comfy_start_with_app: false,
            comfy_launch: Default::default(),
            setup_manual: false,
            timeout_seconds: 600,
            show_cloud: true,
            show_local: true,
            list_collapsed: Vec::new(),
            models: Vec::new(),
            enhance: Default::default(),
            fill: Default::default(),
            upscale: Default::default(),
        }
    }

    /// The positions in `models` of the models of one kind (`local` or cloud), in their order.
    pub fn kind(&self, local: bool) -> impl Iterator<Item = usize> + '_ {
        self.models.iter().enumerate().filter(move |(_, m)| m.provider.is_local() == local).map(|(i, _)| i)
    }

    /// The models the AI Gen panel offers, in its order: the ticked models of the kinds that are
    /// shown, cloud before local, each kind in the order of `models`.
    pub fn listed(&self) -> Vec<&Model> {
        [(false, self.show_cloud), (true, self.show_local)]
            .into_iter()
            .filter(|(_, shown)| *shown)
            .flat_map(|(local, _)| self.kind(local))
            .filter_map(|i| self.models.get(i))
            .filter(|m| m.enabled)
            .collect()
    }

    /// Put the models of each kind in the recommended order ([`Model::rank`]). Models of the
    /// same rank keep the order they had.
    pub fn sort_recommended(&mut self) {
        // Cloud before local in the list itself too, so its order reads as the panel's.
        self.models.sort_by_key(|m| (m.provider.is_local(), m.rank()));
    }

    /// The model with this id, or for an empty id the first the panel offers ([`Self::listed`]).
    pub fn model(&self, id: &str) -> Option<&Model> {
        if id.is_empty() { self.listed().into_iter().next() } else { self.models.iter().find(|m| m.id == id) }
    }

    /// The model with this id, or for an empty id the edit model the panel offers first
    /// ([`preferred_edit`] of [`Self::listed`]): what an edit runs when none was chosen. With no
    /// model that edits, the first listed, so the edit is refused in words.
    pub fn edit_model(&self, id: &str) -> Option<&Model> {
        if !id.is_empty() {
            return self.model(id);
        }
        preferred_edit(self.listed().into_iter().filter(|m| m.can_edit())).or_else(|| self.model(""))
    }

    /// An id for a new model named `name` that no existing model has.
    pub fn unique_id(&self, name: &str) -> String {
        let mut slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        while slug.contains("--") {
            slug = slug.replace("--", "-");
        }
        let slug = slug.trim_matches('-');
        let slug = if slug.is_empty() { "model" } else { slug };
        let mut id = slug.to_string();
        let mut n = 2u32;
        while self.models.iter().any(|m| m.id == id) {
            id = format!("{slug}-{n}");
            n = n.saturating_add(1);
        }
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_brings_back_the_settings_it_saved_and_leaves_what_makes_the_model() {
        let mut m = Model { id: "z".into(), name: "Z-Image".into(), steps: 8, cfg: 1.0, loras: vec![Lora { file: "ink.safetensors".into(), ..Lora::default() }], ..Family::ZImage.preset() };
        m.save_preset("Max Speed").unwrap();
        m.steps = 40;
        m.cfg = 4.5;
        m.megapixels = 2.0;
        m.save_preset("Max Quality").unwrap();
        assert_eq!(m.matching_preset().map(|p| p.name.as_str()), Some("Max Quality"));
        // Renamed and given another LoRA library since: a preset doesn't take those back.
        m.name = "Mine".into();
        m.loras.clear();
        let fast = m.with_preset(m.preset("max speed").unwrap());
        assert_ne!((fast.steps, fast.megapixels), (m.steps, m.megapixels), "loading changes the settings");
        assert_eq!((fast.name.as_str(), fast.id.as_str(), fast.loras.len(), fast.presets.len()), ("Mine", "z", 0, 2));
        assert_eq!(fast.matching_preset().map(|p| p.name.as_str()), Some("Max Speed"));
        // A setting the preset doesn't name (saved before it existed) keeps the model's value.
        let mut old = m.preset("Max Speed").unwrap().clone();
        old.settings.remove("megapixels");
        assert_eq!(m.with_preset(&old).megapixels, m.megapixels);
        // Saving under a name a preset has replaces it; names need words, on one line.
        m.save_preset(" MAX SPEED ").unwrap();
        assert_eq!(m.presets.len(), 2);
        assert!(m.save_preset("  ").is_err() && m.save_preset("a\nb").is_err() && m.save_preset(&"x".repeat(PRESET_NAME_MAX + 1)).is_err());
        assert!(m.delete_preset("max quality") && !m.delete_preset("max quality"));
        // A model without presets stores none.
        let plain = serde_json::to_value(Model::default()).unwrap();
        assert!(plain.get("presets").is_none());
    }

    #[test]
    fn a_lora_is_named_after_its_file_until_it_is_given_a_name() {
        let lora = |name: &str, file: &str| Lora { name: name.into(), file: file.into(), ..Lora::default() };
        assert_eq!(lora("", "styles/ghibli_style-v2.safetensors").label(), "ghibli style v2");
        assert_eq!(lora("", r"sub\Qwen-Image-Lightning-4steps-V1.0.safetensors").label(), "Qwen Image Lightning 4steps V1.0");
        assert_eq!(lora("  Ghibli ", "x.safetensors").label(), "Ghibli");
        assert_eq!((lora("", "").label(), lora("", ".hidden").label(), lora("", "a__b").label()), (String::new(), ".hidden".into(), "a b".into()));
        assert_eq!(Lora::default().strength, 1.0);
        // Found by file, else by name.
        let m = Model { loras: vec![lora("Ink", "ink_v1.safetensors"), lora("", "oil_paint.safetensors")], ..Model::default() };
        assert_eq!(m.lora("ink_v1.safetensors").map(Lora::label), Some("Ink".into()));
        assert_eq!(m.lora("OIL PAINT").map(|l| l.file.as_str()), Some("oil_paint.safetensors"));
        assert!(m.lora("watercolour").is_none());
        // Settings saved before LoRA lists existed load with none.
        let old: Model = serde_json::from_str(r#"{"id":"q","lora":"l.safetensors"}"#).unwrap();
        assert!(old.loras.is_empty() && old.lora == "l.safetensors");
        let saved = serde_json::to_value(&m).unwrap();
        assert_eq!(saved["loras"][0], serde_json::json!({"file": "ink_v1.safetensors", "name": "Ink", "strength": 1.0, "trigger": ""}));
    }

    #[test]
    fn loras_are_for_the_local_graphs_built_here() {
        assert!(Family::QwenImage21.preset().takes_loras() && Family::Checkpoint.preset().takes_loras());
        assert!(!Family::Custom.preset().takes_loras() && !Family::HidreamO1.preset().takes_loras());
        assert!(!Model::cloud(Provider::Openai, "GPT", "gpt-image-2", false).takes_loras());
    }

    #[test]
    fn settings_round_trip_and_tolerate_missing_and_unknown_keys() {
        let mut s = Settings::default_without_models();
        s.models.push(Model { id: "z".into(), ..Family::ZImage.preset() });
        let json = serde_json::to_value(&s).unwrap();
        assert_eq!(json["models"][0]["family"], "zImage");
        assert_eq!(serde_json::from_value::<Settings>(json).unwrap(), s);
        let old: Settings = serde_json::from_str(r#"{"models":[{"id":"a","provider":"openai","future":1}]}"#).unwrap();
        assert_eq!(old.models[0].provider, Provider::Openai);
        assert_eq!(old.models[0].steps, 20);
        assert_eq!(old.comfy_url, "http://127.0.0.1:8188");
    }

    #[test]
    fn ids_are_unique_slugs() {
        let mut s = Settings::default_without_models();
        assert_eq!(s.unique_id("Z-Image Turbo"), "z-image-turbo");
        s.models.push(Model { id: "z-image-turbo".into(), ..Model::default() });
        assert_eq!(s.unique_id("Z-Image Turbo"), "z-image-turbo-2");
        assert_eq!(s.unique_id("***"), "model");
    }

    #[test]
    fn the_first_enabled_model_is_the_default() {
        let mut s = Settings::default_without_models();
        assert!(s.model("").is_none());
        s.models.push(Model { id: "a".into(), enabled: false, ..Model::default() });
        s.models.push(Model { id: "b".into(), ..Model::default() });
        assert_eq!(s.model("").map(|m| m.id.as_str()), Some("b"));
        assert_eq!(s.model("a").map(|m| m.id.as_str()), Some("a"));
        assert!(s.model("zz").is_none());
    }

    #[test]
    fn inpainting_follows_the_architecture_unless_the_user_says_otherwise() {
        for f in Family::ALL {
            let want = matches!(f, Family::Flux2 | Family::Flux1Fill | Family::QwenInpaint);
            assert_eq!(f.preset().can_inpaint(), want, "{f:?}");
            // A dedicated inpainting model does nothing else.
            assert_eq!(f.preset().can_generate(), !matches!(f, Family::Flux1Fill | Family::QwenInpaint | Family::QwenEdit), "{f:?}");
        }
        assert!(Model { inpaint: Some(true), ..Family::HidreamO1.preset() }.can_inpaint());
        assert!(!Model { inpaint: Some(false), ..Family::Flux2.preset() }.can_inpaint());
        let custom = Model { family: Family::Custom, workflow: r#"{"1":{"inputs":{"image":"%image%"}}}"#.into(), ..Model::default() };
        assert!(custom.can_inpaint() && !Family::Custom.preset().can_inpaint());
        // Cloud models generate; they inpaint only when the user says so.
        assert!(Model::cloud_presets().iter().all(|m| m.can_generate() && !m.can_inpaint()));
        assert!(Model { inpaint: Some(true), ..Model::cloud(Provider::Openai, "GPT Image 2", "gpt-image-2", false) }.can_inpaint());
        // Models saved before the setting existed have none: they get their architecture's.
        let old: Model = serde_json::from_str(r#"{"id":"a","family":"flux2"}"#).unwrap();
        assert_eq!((old.inpaint, old.can_inpaint()), (None, true));
    }

    #[test]
    fn editing_follows_the_architecture() {
        for f in Family::ALL {
            let want = matches!(f, Family::QwenImage21 | Family::MingImage | Family::QwenEdit | Family::Flux2 | Family::Fibo2 | Family::MinimaxH3Image | Family::SenseNovaU1 | Family::Ideogram46);
            assert_eq!((f.preset().can_edit(), f.edits()), (want, want), "{f:?}");
            assert!(f.max_references() <= MAX_REFERENCES && (!f.edit_only() || f.edits()), "{f:?}");
        }
        // An edit model does nothing else; Qwen Image Edit has room for two references.
        let edit = Family::QwenEdit.preset();
        assert!(edit.can_edit() && !edit.can_generate() && !edit.can_inpaint() && edit.max_references() == 2);
        // Cloud models are sent the picture and the instruction; Nano Banana 3 takes more references.
        assert!(Model::cloud_presets().iter().all(|m| m.can_edit() && m.max_references() >= DEFAULT_REFERENCES && m.max_references() <= MAX_REFERENCES));
        assert!(Model::cloud_presets().iter().filter(|m| !m.is_nano_banana_3() && !m.is_muse_image_2()).all(|m| m.max_references() == DEFAULT_REFERENCES));
        // Muse Image 2 takes more than Muse Image 1, which isn't it.
        let muse = |id: &str| Model::cloud(Provider::Meta, "Muse", id, false);
        assert!(muse("muse-image-2.0").max_references() > muse("muse-image-1.0").max_references());
        assert!(!muse("muse-image-1.0").is_muse_image_2() && !Model::cloud(Provider::Openai, "x", "muse-image-2.0", false).is_muse_image_2());
        // Ming Image generates and edits, at its reference size, and can render transparency.
        let ming = Family::MingImage.preset();
        assert!(ming.can_generate() && ming.can_edit() && !ming.can_inpaint() && ming.alpha);
        assert_eq!((ming.steps, ming.cfg, ming.megapixels, ming.max_references()), (12, 1.0, 2.0, DEFAULT_REFERENCES));
        // Raised to four, it is still given pictures at two; other models, and a lower size, are left.
        assert_eq!(
            (Family::MingImage.source_megapixels(4.0), Family::MingImage.source_megapixels(1.0), Family::MingImage.source_megapixels(0.0)),
            (2.0, 1.0, 0.0)
        );
        assert_eq!(Family::Flux2.source_megapixels(4.0), 4.0);
        assert!(Family::MingImage.source_megapixels(f64::NAN).is_nan());
        // MiniMax H3 Image generates and edits at its templates' four megapixels, edges a
        // multiple of 32, in six steps without guidance; it neither inpaints nor takes regions.
        // It takes the most references: fifteen besides the picture, sixteen pictures in all.
        let minimax = Family::MinimaxH3Image.preset();
        assert!(minimax.can_generate() && minimax.can_edit() && !minimax.can_inpaint() && minimax.layout().is_none());
        assert_eq!((minimax.steps, minimax.cfg, minimax.megapixels, minimax.max_references()), (6, 1.0, 4.0, 15));
        assert_eq!(MAX_REFERENCES, Family::ALL.into_iter().map(Family::max_references).max().unwrap());
        assert_eq!((Family::MinimaxH3Image.source_megapixels(4.0), Family::MinimaxH3Image.size_multiple()), (4.0, 32));
        assert_eq!(Family::from_key("minimaxH3Image"), Some(Family::MinimaxH3Image));
        // SenseNova U1.6 generates and edits from one checkpoint, through its Turbo LoRA, with
        // four references besides the picture; it neither inpaints nor takes regions.
        let sensenova = Family::SenseNovaU1.preset();
        assert!(sensenova.can_generate() && sensenova.can_edit() && !sensenova.can_inpaint() && sensenova.layout().is_none());
        assert!(sensenova.loads_checkpoint() && !sensenova.takes_loras() && !sensenova.lora.is_empty());
        assert!(sensenova.max_references() < MAX_REFERENCES && sensenova.max_references() > DEFAULT_REFERENCES);
        assert_eq!(Family::from_key("senseNovaU1"), Some(Family::SenseNovaU1));
        // The other local presets don't claim transparency.
        assert!(Family::ALL.into_iter().all(|f| f == Family::MingImage || !f.preset().alpha));
    }

    #[test]
    fn only_models_whose_request_asks_for_it_can_return_transparency() {
        // Settings saved by older versions marked local models that can't (FLUX.3 Klein, MOSS
        // Image, FIBO 2, Ideogram 4): their graphs decode RGB, so the mark is ignored. Only Ming
        // Image's and Qwen Image 2.1's workflows ask for alpha, marked or not.
        for family in Family::ALL {
            let can = matches!(family, Family::MingImage | Family::QwenImage21);
            assert_eq!(Model { alpha: true, ..family.preset() }.can_alpha(), can, "{family:?}");
            assert_eq!(Model { alpha: false, ..family.preset() }.can_alpha(), can, "{family:?}");
        }
        // Cloud: the OpenAI GPT Image models marked for it (sent `background: transparent`), and
        // Nano Banana 3, the one Gemini model that takes `background`, marked or not; the other
        // providers' requests can't ask, whatever their settings say.
        let presets = Model::cloud_presets();
        let alpha: Vec<&str> = presets.iter().filter(|m| m.can_alpha()).map(|m| m.api_model.as_str()).collect();
        assert_eq!(
            alpha,
            [
                "gpt-image-2.6-sunburst",
                "gpt-image-2.6-flare",
                "gpt-image-2.5-sunburst",
                "gpt-image-2.5-flare",
                "gemini-nano-banana-3",
                "openai/gpt-image-2.6-sunburst",
                "google/gemini-nano-banana-3",
                "bytedance-seed/seedream-5-5",
            ]
        );
        assert!(Model::cloud(Provider::Gemini, "Added by hand", "gemini-nano-banana-3", false).can_alpha());
        for provider in [Provider::Gemini, Provider::Xai, Provider::Meta, Provider::Bfl] {
            assert!(!Model::cloud(provider, "Marked", "some-model", true).can_alpha(), "{provider:?}");
        }
        assert!(!Model::cloud(Provider::Gemini, "Marked", "gemini-nano-banana-2.1", true).can_alpha());
        assert!(Model::cloud(Provider::Openai, "GPT Image 1.5", "gpt-image-1.5", true).can_alpha());
    }

    #[test]
    fn a_new_installation_lists_the_models_that_were_compared() {
        let s = Settings::default();
        let ids: Vec<&str> = s.models.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "gpt-image-2-6-sunburst",
                "gpt-image-2-6-flare",
                "grok-imagine-image-2-0",
                "nano-banana-2",
                "flux-3-image",
                "muse-image-2",
                "nano-banana-pro",
                "qwen-image-2-1",
                "krea-2-turbo",
                "z-image-turbo",
                "flux-3-klein",
                "moss-image",
                "fibo-2-dev",
                "minimax-h3-image",
                "sensenova-u1-6",
                "flux-2-klein-4b",
                "ideogram-4-6",
                "ideogram-4",
                "hidream-o1",
                "ernie-image-turbo",
                "ming-image-0-2-design",
            ]
        );
        // That is the recommended order: cloud first, each kind best and newest first.
        let mut sorted = s.clone();
        sorted.models.reverse();
        sorted.sort_recommended();
        assert_eq!(sorted.models, s.models);
        assert!(s.models.windows(2).all(|w| (w[0].provider.is_local(), w[0].rank()) < (w[1].provider.is_local(), w[1].rank())));
        // Every one generates from a prompt and is listed; the first is what an empty id means.
        assert!(s.models.iter().all(|m| m.enabled && m.can_generate() && !m.name.is_empty()));
        assert_eq!(s.model("").map(|m| m.api_model.as_str()), Some("gpt-image-2.6-sunburst"));
        // An edit without a model is Qwen Image 2.1's, though the cloud models are listed first;
        // without it, the first that edits (a cloud model; FLUX.3 Klein doesn't).
        assert_eq!(s.edit_model("").map(|m| m.id.as_str()), Some("qwen-image-2-1"));
        assert_eq!(s.edit_model("ming-image-0-2-design").map(|m| m.id.as_str()), Some("ming-image-0-2-design"));
        let mut without = s.clone();
        without.models.iter_mut().filter(|m| m.family == Family::QwenImage21).for_each(|m| m.enabled = false);
        assert_eq!(without.edit_model("").map(|m| m.id.as_str()), Some("gpt-image-2-6-sunburst"));
        without.show_cloud = false;
        assert_eq!(without.edit_model("").map(|m| m.id.as_str()), Some("fibo-2-dev"));
        assert_eq!(s.edit_model("fibo-2-dev").map(|m| m.id.as_str()), Some("fibo-2-dev"));
        assert_eq!(preferred_edit([]), None);
        // Nothing that edits: the first listed, which refuses in words.
        without.models.retain(|m| m.provider.is_local() && !m.can_edit());
        assert_eq!(without.edit_model("").map(|m| m.id.as_str()), without.model("").map(|m| m.id.as_str()));
        assert!(without.edit_model("").is_some());
    }

    #[test]
    fn the_listed_models_keep_the_settings_they_were_compared_at() {
        let s = Settings::default();
        // The settings the comparison was judged at.
        let by = |id: &str| s.model(id).unwrap();
        assert_eq!((by("z-image-turbo").steps, by("z-image-turbo").cfg, by("z-image-turbo").sampler.as_str()), (8, 2.0, "res_multistep"));
        assert_eq!((by("ideogram-4").steps, by("ideogram-4").cfg, by("ideogram-4").shift), (28, 5.0, 5.0));
        assert_eq!((by("flux-3-klein").steps, by("flux-3-klein").cfg), (50, 3.5));
        assert_eq!((by("ernie-image-turbo").steps, by("ernie-image-turbo").cfg, by("ernie-image-turbo").megapixels), (8, 1.0, 2.0));
        assert_eq!((by("hidream-o1").steps, by("hidream-o1").refiner.as_str()), (40, "z_image_turbo_bf16.safetensors"));
        assert_eq!((by("ming-image-0-2-design").megapixels, by("ming-image-0-2-design").alpha), (2.0, true));
        assert!(s.models.iter().filter(|m| !m.provider.is_local()).all(|m| m.quality == "auto" && m.image_size == "1K"));
        assert_eq!(by("hidream-o1").main_file(), "hidream_o1_image_bf16.safetensors");
        assert_eq!(by("krea-2-turbo").main_file(), "krea2_turbo_int8_convrot.safetensors");
        // The newer cloud models are offered, not listed until they have been tried.
        let offered: Vec<String> = Model::cloud_presets().into_iter().map(|m| m.api_model).collect();
        assert!(offered.contains(&"gemini-nano-banana-2.1".to_string()) && offered.contains(&"gpt-image-2".to_string()));
        assert!(!s.models.iter().any(|m| m.api_model == "gemini-nano-banana-2.1" || m.api_model == "gpt-image-2"));
        for id in ["grok-imagine-image-2.0", "muse-image-2.0", "muse-image-1.0", "flux-3-image"] {
            assert!(offered.contains(&id.to_string()), "{id}");
        }
        // Every provider has a key of its own, a label, and but for the local one an environment variable.
        assert_eq!(Provider::cloud_keys(), "openai|gemini|xai|meta|bfl|openrouter");
        for p in Provider::ALL {
            assert_eq!(serde_json::to_value(p).unwrap(), p.key());
            assert!(!p.label().is_empty() && p.key_env().is_some() != p.is_local(), "{p:?}");
        }
        assert_eq!(serde_json::from_str::<Settings>(r#"{"models":[]}"#).unwrap().models, []);
    }

    #[test]
    fn the_panel_lists_cloud_models_first_in_the_users_order_and_only_the_kinds_shown() {
        let cloud = |id: &str, api: &str| Model { id: id.into(), ..Model::cloud(Provider::Openai, id, api, false) };
        let local = |id: &str, family: Family| Model { id: id.into(), ..family.preset() };
        let mut s = Settings::default_without_models();
        s.models = vec![
            local("ernie", Family::Ernie),
            cloud("pro", "gemini-3-pro-image-preview"),
            local("qwen", Family::QwenImage21),
            cloud("mine", "my-own-model"),
            Model { enabled: false, ..cloud("off", "gpt-image-2") },
            cloud("sunburst", "gpt-image-2.5-sunburst"),
        ];
        let ids = |s: &Settings| s.listed().into_iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        // Cloud before local, each kind in the order it has in the settings; unticked ones left out.
        assert_eq!(ids(&s), ["pro", "mine", "sunburst", "ernie", "qwen"]);
        assert_eq!(s.model("").map(|m| m.id.as_str()), Some("pro"));
        assert_eq!((s.kind(false).collect::<Vec<_>>(), s.kind(true).collect::<Vec<_>>()), (vec![1, 3, 4, 5], vec![0, 2]));
        // A kind that is switched off is not offered, and is not what an empty id means; a model
        // of it can still be asked for by its id.
        s.show_cloud = false;
        assert_eq!(ids(&s), ["ernie", "qwen"]);
        assert_eq!((s.model("").map(|m| m.id.as_str()), s.model("pro").map(|m| m.id.as_str())), (Some("ernie"), Some("pro")));
        s.show_local = false;
        assert!(ids(&s).is_empty() && s.model("").is_none());
        // The recommended order: by rank within each kind, a model the table doesn't know last
        // of its kind, and the unticked one in its place.
        (s.show_cloud, s.show_local) = (true, true);
        s.sort_recommended();
        assert_eq!(s.models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["sunburst", "off", "pro", "mine", "qwen", "ernie"]);
        assert!(
            cloud("x", "").rank() > cloud("x", "grok-imagine-image").rank()
                && cloud("x", "gemini-3.1-flash-image").rank() == cloud("x", "gemini-3.1-flash-image-preview").rank()
                && cloud("x", "muse-image-2.0").rank() < cloud("x", "muse-image-1.0").rank()
        );
        // Settings saved before these switches existed show both kinds.
        let old: Settings = serde_json::from_str(r#"{"models":[]}"#).unwrap();
        assert!(old.show_cloud && old.show_local);
        assert_eq!(serde_json::to_value(&old).unwrap()["showCloud"], true);
    }

    #[test]
    fn only_models_trained_on_boxes_take_regions() {
        use crate::layout::LayoutFormat;
        let local: Vec<(Family, LayoutFormat)> = Family::ALL.into_iter().filter_map(|f| f.preset().layout().map(|l| (f, l))).collect();
        assert_eq!(
            local,
            [
                (Family::Flux3, LayoutFormat::Flux3),
                (Family::Ideogram4, LayoutFormat::Ideogram),
                (Family::Ideogram46, LayoutFormat::Ideogram),
                (Family::MossImage, LayoutFormat::Moss),
                (Family::Fibo2, LayoutFormat::Fibo)
            ]
        );
        let cloud: Vec<String> = Model::cloud_presets().into_iter().filter(|m| m.layout().is_some()).map(|m| m.api_model).collect();
        assert_eq!(cloud, ["flux-3-image"]);
        assert_eq!(Model::cloud(Provider::Bfl, "Klein", " flux-3-image-klein", false).layout(), Some(LayoutFormat::Flux3));
        assert_eq!(Model::cloud(Provider::Bfl, "FLUX.2", "flux-2-pro", false).layout(), None);
        assert_eq!(Model { family: Family::Custom, workflow: "%prompt%".into(), ..Model::default() }.layout(), None);
    }

    #[test]
    fn every_family_has_a_preset_and_a_key() {
        for f in Family::ALL {
            assert_eq!(Family::from_key(f.key()), Some(f));
            assert_eq!(f.preset().family, f);
        }
    }
}
