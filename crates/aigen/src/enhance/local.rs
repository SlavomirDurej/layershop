//! Prompt enhancement on this computer: a small text model run by the local engine (ComfyUI)
//! rewrites the prompt, with no key, no account and nothing sent away.
//!
//! The engine runs a three-node workflow ([`crate::comfy::text_workflow`]): Load CLIP with the
//! model's file, Generate Text (thinking off, the answer capped by the length setting) and
//! Preview as Text, whose output is read back from the history. No image model runs. The
//! instructions are the cloud services' ([`super::instructions`]): the task, the image model,
//! the length and the style preset are added to them in the same way.
//!
//! The models offered are text encoders the engine can also write with: checked against the
//! pinned engine (ComfyUI 0.43.0), whose loader recognises Gemma 4 E2B and E4B and Qwen3 4B and
//! whose Generate Text runs them without thinking. Their files are pinned, with checksums, in
//! the Local AI setup's manifest (`text_encoders/<file>`).
//!
//! Any other file in the engine's `text_encoders` folder can be chosen too ([`own_id`]): the
//! engine tells what it is, and says so when it is a model that cannot write (an image model's
//! T5 or CLIP encoder), which the error passes on ([`Writer`]).

use std::time::Duration;

use serde_json::json;

use super::{Ask, EnhanceSettings, Enhanced, MAX_PROMPT, TextProvider, clean, instructions, keep_quotes, reminder, without_style};
use crate::{Control, Error, Request, Result, Transport, comfy};

/// The engine's folder the models' files are in.
pub const FOLDER: &str = "text_encoders";
/// The model used when the settings name none.
pub const DEFAULT: &str = "gemma-4-e2b";
/// How often the engine is asked whether the text is ready.
const POLL: Duration = Duration::from_millis(250);
/// Failed polls in a row before the engine is taken for lost.
const MAX_POLL_FAILURES: u32 = 20;
/// The id the engine's queue knows these requests by.
const CLIENT: &str = "photocraft-enhance";

/// A text model the engine can enhance with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalModel {
    /// Its id in the settings (`integrations.ai.enhance.models.local`).
    pub id: &'static str,
    pub name: &'static str,
    /// How fast it writes, beside the others (measured on the pinned engine, 2026-11-05).
    pub speed: &'static str,
    /// What it is for, as the settings say it.
    pub role: &'static str,
    /// Its file in the engine's `text_encoders` folder.
    pub file: &'static str,
    /// The file's size in bytes.
    pub size: u64,
}

/// The models offered, the default first.
pub const MODELS: [LocalModel; 3] = [
    LocalModel {
        id: "gemma-4-e2b",
        name: "Gemma 4 E2B IT",
        speed: "Fastest",
        role: "The smallest: for everyday use.",
        file: "gemma4_e2b_it_int8_convrot.safetensors",
        size: 5_199_997_904,
    },
    LocalModel {
        id: "qwen3-4b",
        name: "Qwen3 4B",
        speed: "Slowest",
        role: "Another voice, to compare its writing.",
        file: "qwen_3_4b_fp8_mixed.safetensors",
        size: 5_631_994_051,
    },
    LocalModel {
        id: "gemma-4-e4b",
        name: "Gemma 4 E4B IT",
        speed: "Slower, more detail",
        role: "Larger: needs more memory.",
        file: "gemma4_e4b_it_fp8_scaled.safetensors",
        size: 9_057_782_194,
    },
];

/// The model with this id.
pub fn find(id: &str) -> Option<&'static LocalModel> {
    MODELS.iter().find(|m| m.id == id.trim())
}

/// How a file of the user's own is named in the settings: this, then its name in the
/// `text_encoders` folder.
pub const OWN: &str = "file:";

/// The id that chooses `file`, a file in the engine's `text_encoders` folder.
pub fn own_id(file: &str) -> String {
    format!("{OWN}{}", file.trim())
}

/// The extensions the engine's Load CLIP lists.
const EXTENSIONS: [&str; 7] = ["safetensors", "sft", "ckpt", "pt", "pt2", "pth", "bin"];

/// Can `name`, a file in the `text_encoders` folder, be chosen? One the engine's loader lists
/// (not GGUF, which needs a node pack), named inside the folder.
pub fn is_choosable(name: &str) -> bool {
    let name = name.trim();
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    !name.is_empty()
        && name.len() <= 255
        && EXTENSIONS.contains(&ext.as_str())
        && !name.starts_with(['/', '\\'])
        && !name.contains(':')
        && !name.split(['/', '\\']).any(|part| part == ".." || part.is_empty())
        && !name.chars().any(char::is_control)
}

/// The text model a local enhancement runs: one of [`MODELS`], or a file of the user's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Writer {
    /// Its id in the settings.
    pub id: String,
    pub name: String,
    /// Its file in the engine's `text_encoders` folder.
    pub file: String,
    /// One of [`MODELS`] (installed from the settings), not a file of the user's own.
    pub offered: bool,
}

/// The text model `id` chooses: one of [`MODELS`], or `file:<name>` ([`own_id`]).
pub fn writer(id: &str) -> Option<Writer> {
    let id = id.trim();
    if let Some(m) = find(id) {
        return Some(Writer { id: m.id.to_string(), name: m.name.to_string(), file: m.file.to_string(), offered: true });
    }
    let file = id.strip_prefix(OWN)?.trim();
    if !is_choosable(file) {
        return None;
    }
    let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let name = base.rsplit_once('.').map_or(base, |(stem, _)| stem).to_string();
    Some(Writer { id: own_id(file), name, file: file.to_string(), offered: false })
}

impl LocalModel {
    /// Its file's key in the Local AI setup's manifest: `text_encoders/<file>`.
    pub fn manifest_key(&self) -> String {
        format!("{FOLDER}/{}", self.file)
    }
}

/// The most tokens the answer may take for a prompt of at most about `words` words: room for
/// the words (a word is a token and a bit) and a little more, so the cap ends a run-on answer
/// without cutting a fitting one short.
pub fn max_tokens(words: u32) -> u32 {
    words.saturating_mul(8).saturating_div(5).saturating_add(64).clamp(64, 1024)
}

/// The workflow that rewrites `ask.prompt` with `model`, as `settings` say. A style preset's
/// rules are also put after the prompt ([`reminder`]): a small model follows them better there.
pub fn workflow(model: &Writer, settings: &EnhanceSettings, ask: &Ask, seed: u64) -> serde_json::Value {
    let prompt = match reminder(ask) {
        Some(rules) => format!("{}\n\n{rules}", ask.prompt.trim()),
        None => ask.prompt.trim().to_string(),
    };
    comfy::text_workflow(&model.file, &instructions(settings, ask), &prompt, max_tokens(settings.words()), seed, &settings.sampling)
}

/// Rewrite `ask.prompt` with the local model `settings` name, on the engine at `base` (which
/// must answer: the caller starts it). Blocks until the text is ready, the timeout passes or
/// `control` reports a cancel; a cancel stops the engine's work and takes it off the queue.
pub fn enhance(transport: &dyn Transport, base: &str, settings: &EnhanceSettings, ask: &Ask, seed: u64, control: &Control<'_>) -> Result<Enhanced> {
    let id = settings.model(TextProvider::Local);
    let model = writer(&id).ok_or_else(|| {
        Error::Config(format!("`{}` is not a local model to enhance with: choose one in Preferences › Generative AI › Prompt Enhancement", id.chars().take(60).collect::<String>()))
    })?;
    let model = &model;
    let prompt = ask.prompt.trim();
    if prompt.is_empty() {
        return Err(Error::Config("write a prompt first".into()));
    }
    if prompt.chars().count() > MAX_PROMPT {
        return Err(Error::Config(format!("the prompt is longer than {MAX_PROMPT} characters")));
    }
    let base = comfy::base_url(base)?;
    let workflow = workflow(model, settings, ask, seed);
    if (control.cancelled)() {
        return Err(Error::Cancelled);
    }
    (control.progress)(0.03, &format!("Loading {}…", model.name));
    let unreachable = |e: Error| Error::Network(format!("Could not reach the local engine at {base}. Is it running? ({e})"));
    let queued = transport.send(&Request::post_json(format!("{base}/prompt"), comfy::queue_body(&workflow, CLIENT)).timeout(30)).map_err(unreachable)?;
    let job = comfy::parse_queued(queued.status, &queued.body).map_err(|e| missing(model, e))?;
    let timeout = settings.timeout();
    let polls = (timeout.saturating_mul(1000) / POLL.as_millis().max(1) as u64).max(1);
    let mut failures = 0u32;
    for n in 0..polls {
        if (control.cancelled)() {
            stop(transport, &base, &job);
            return Err(Error::Cancelled);
        }
        let seconds = n as f32 * POLL.as_secs_f32();
        (control.progress)(super::creep(seconds), &format!("Writing with {}… {} s of {timeout} s", model.name, seconds as u64));
        (control.sleep)(POLL);
        let text = match transport.send(&Request::get(format!("{base}/history/{job}")).timeout(20)) {
            Ok(r) if r.ok() => comfy::parse_text_history(&r.body, &job).map_err(|e| cannot_write(model, e))?,
            Ok(_) | Err(_) => {
                failures += 1;
                if failures > MAX_POLL_FAILURES {
                    return Err(Error::Network(format!("Lost the connection to the local engine at {base} while it was writing")));
                }
                continue;
            }
        };
        failures = 0;
        let Some(text) = text else { continue };
        (control.progress)(0.97, "Reading the answer…");
        let mut prompt = keep_quotes(&ask.prompt, &clean(&text));
        if let Some(style) = ask.style {
            prompt = without_style(&prompt, style);
        }
        if prompt.is_empty() {
            return Err(Error::BadResponse(format!("{} wrote nothing: try again, or choose another model", model.name)));
        }
        return Ok(Enhanced { prompt, provider: TextProvider::Local, model: model.id.clone() });
    }
    stop(transport, &base, &job);
    Err(Error::Server(format!("{} did not finish within {timeout} seconds: raise the timeout in Preferences › Generative AI › Prompt Enhancement › Settings", model.name)))
}

/// Best effort: stop the engine's work on `job` and take it off the queue.
fn stop(transport: &dyn Transport, base: &str, job: &str) {
    let _ = transport.send(&Request::post_json(format!("{base}/interrupt"), b"{}".to_vec()).timeout(5));
    let _ = transport.send(&Request::post_json(format!("{base}/queue"), json!({"delete": [job]}).to_string().into_bytes()).timeout(5));
}

/// `e`, the engine's refusal, saying what to do when it is because the model's file is missing
/// (Load CLIP lists only the files it has).
fn missing(model: &Writer, e: Error) -> Error {
    match e {
        Error::Server(msg) if msg.contains("clip_name") || msg.contains(&model.file) => {
            let fix = if model.offered {
                "Install it in Preferences › Generative AI › Prompt Enhancement › Local Models"
            } else {
                "Choose another file in Preferences › Generative AI › Prompt Enhancement › Local Models"
            };
            Error::Server(format!("{} is not installed: the engine has no {} in its text_encoders folder. {fix} ({msg})", model.name, model.file))
        }
        e => e,
    }
}

/// `e`, the engine's failure while it wrote: for a file of the user's own, most likely a model
/// that cannot write, which is said.
fn cannot_write(model: &Writer, e: Error) -> Error {
    match missing(model, e) {
        Error::Server(msg) if !model.offered => Error::Server(format!(
            "{} could not write the prompt. It may not be a text model the engine can write with (Gemma, Qwen3 and Llama-type models can; an image model's T5 or CLIP encoder can't): choose another in Preferences › Generative AI › Prompt Enhancement › Local Models ({msg})",
            model.name
        )),
        e => e,
    }
}

#[cfg(test)]
mod tests;
