//! Splitting a picture into layers with Nano Banana 3: one request, answered with several
//! full-size pictures in place. The first is the background with what stood on it painted out,
//! and each after it one object (or piece of text) on a transparent background, from the back to
//! the front. Nothing in the answer names or outlines the layers: what they are is asked for in
//! the prompt ([`prompt`]), in the order they are to come back.
//!
//! The answer's pictures are as large as the size class asked for, in the shape of the picture
//! sent. Putting them back onto the document is the caller's work.

use crate::http::Transport;
use crate::model::Model;
use crate::run::{Control, Job, Source};
use crate::{Error, Result, cloud};

/// The fewest and most layers a split asks for, the background included (Google's guide: three
/// to six).
pub const MIN_LAYERS: u32 = 3;
pub const MAX_LAYERS: u32 = 6;
/// The most objects a list may name: one layer each, above the background.
pub const MAX_NAMED: usize = MAX_LAYERS as usize - 1;
/// The shortest wait for a split, in seconds: a five-layer split of 4 megapixels took 96, and
/// Google's guide says to allow 300.
pub const MIN_TIMEOUT_SECONDS: u64 = 300;

/// What a split returned.
#[derive(Clone, Debug, PartialEq)]
pub struct Split {
    /// The pictures, encoded (PNG), from the bottom up: the background first.
    pub layers: Vec<Vec<u8>>,
    /// What it cost in US dollars, from the tokens the answer says it billed.
    pub cost: Option<f64>,
}

/// How many layers to ask for: `Some(n)` (the background included), or the model's choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Auto,
    Exactly(u32),
}

/// What Nano Banana 3 is told: Google's form for a layer split ("Decompose this image into …
/// full-canvas registered layers"), the layers numbered from the background up, with each cast
/// shadow kept on its object's layer (without that the shadows are lost: the background paints
/// them out, and no object layer has them). `named` lists the objects, back to front; empty, it
/// is asked for the main objects and the text, `count` layers in all.
pub fn prompt(count: Count, named: &[String]) -> String {
    let named: Vec<&str> = named.iter().map(|n| n.trim()).filter(|n| !n.is_empty()).take(MAX_NAMED).collect();
    let rules = "Every layer is the full size of the image. Each object stays exactly where it is in the image, at the same position and scale, on a fully transparent background, with soft natural edges. Keep each object's cast shadow and contact shadow on that object's own layer, as soft partly transparent pixels. Do not add, move, restyle or redraw anything. Return the layers in this order, from the bottom up.";
    let background = "(1) the clean background, with every object below removed and the parts they covered fully inpainted";
    if !named.is_empty() {
        let objects: Vec<String> = named.iter().enumerate().map(|(i, n)| format!("({}) the {n}", i + 2)).collect();
        return format!("Decompose this image into {} separate full-canvas registered layers: {background}, {}. {rules}", named.len() + 1, objects.join(", "));
    }
    let how_many = match count {
        Count::Exactly(n) => format!("{} separate", n.clamp(MIN_LAYERS, MAX_LAYERS)),
        Count::Auto => format!("between {MIN_LAYERS} and {MAX_LAYERS} separate"),
    };
    format!(
        "Decompose this image into {how_many} full-canvas registered layers: {background}, then one layer for each main object or piece of text, from the back to the front. Put objects that touch or overlap on separate layers when they are separate things. {rules}"
    )
}

/// Ask `model` (Nano Banana 3) to split `picture` (an opaque PNG, and its size) as `prompt` says. Blocks
/// until the answer arrives, the timeout passes (at least [`MIN_TIMEOUT_SECONDS`]), or `control`
/// reports a cancel.
pub fn split(transport: &dyn Transport, model: &Model, key: &str, (image, size): (Vec<u8>, (u32, u32)), prompt: &str, timeout_seconds: u64, control: &Control<'_>) -> Result<Split> {
    if !model.is_nano_banana_3() {
        return Err(Error::Config(format!("{} can't split a picture into layers; Nano Banana 3 can", model.name)));
    }
    if (control.cancelled)() {
        return Err(Error::Cancelled);
    }
    let source = Source { image, mask: Vec::new(), width: size.0, height: size.1, strength: 1.0, edit: true, references: Vec::new(), shown: Vec::new(), outpaint: false };
    let job = Job { prompt: prompt.to_string(), width: size.0, height: size.1, seed: 0, alpha: true, source: Some(source), loras: Vec::new(), animation: None };
    let request = cloud::nano_banana_3_request(model, &job, key, timeout_seconds.clamp(MIN_TIMEOUT_SECONDS, 3600))?;
    (control.progress)(0.0, "Waiting for Nano Banana 3 to split the picture\u{2026} (a minute or two)");
    let response = transport.send(&request).map_err(|e| Error::Network(format!("Could not reach Gemini: {e}")))?;
    if (control.cancelled)() {
        return Err(Error::Cancelled);
    }
    let (layers, usage) = cloud::parse_nano_banana_3_images(response.status, &response.body)?;
    if layers.len() < 2 {
        return Err(Error::Server("Nano Banana 3 answered with one picture, not layers: try again, or list what the layers are".into()));
    }
    Ok(Split { layers, cost: usage.as_ref().and_then(crate::pricing::nano_banana_3_billed) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::{Request, Response};
    use crate::model::Provider;
    use serde_json::{Value, json};
    use std::sync::Mutex;

    struct Fake {
        answer: Value,
        sent: Mutex<Vec<Request>>,
    }

    impl Transport for Fake {
        fn send(&self, r: &Request) -> crate::Result<Response> {
            self.sent.lock().unwrap().push(r.clone());
            Ok(Response { status: 200, body: self.answer.to_string().into_bytes() })
        }
    }

    fn control() -> Control<'static> {
        Control { cancelled: &|| false, progress: &|_, _| {}, sleep: &|_| {} }
    }

    fn nb3() -> Model {
        Model::cloud(Provider::Gemini, "Nano Banana 3", "gemini-nano-banana-3", true)
    }

    fn image(b: &[u8]) -> Value {
        json!({"type": "image", "mime_type": "image/png", "data": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b)})
    }

    #[test]
    fn the_prompt_numbers_the_layers_from_the_background_up() {
        let named = prompt(Count::Auto, &["mug".into(), " ".into(), "plant".into()]);
        assert!(named.contains("into 3 separate") && named.contains("(1) the clean background") && named.contains("(2) the mug, (3) the plant"), "{named}");
        assert!(named.contains("shadow"), "shadows are asked for on their objects: {named}");
        // A count beyond what the model splits into is brought within it; a list is cut to fit.
        assert!(prompt(Count::Exactly(9), &[]).contains("into 6 separate"));
        let many: Vec<String> = (0..9).map(|i| format!("thing {i}")).collect();
        assert!(prompt(Count::Auto, &many).contains("into 6 separate"));
        assert!(prompt(Count::Auto, &[]).contains("between 3 and 6"));
    }

    #[test]
    fn every_picture_comes_back_in_order_with_what_it_cost() {
        let usage = json!({"total_input_tokens": 1150, "total_output_tokens": 5040, "total_thought_tokens": 4000,
            "output_tokens_by_modality": [{"modality": "image", "tokens": 5040}]});
        let answer = json!({"steps": [{"type": "model_output", "content": [image(b"bg"), {"type": "text", "text": "here"}, image(b"one"), image(b"two")]}], "usage": usage});
        let fake = Fake { answer, sent: Mutex::new(Vec::new()) };
        let done = split(&fake, &nb3(), "k", (b"png".to_vec(), (1024, 768)), "split it", 60, &control()).unwrap();
        assert_eq!(done.layers, [b"bg".to_vec(), b"one".to_vec(), b"two".to_vec()]);
        assert!(done.cost.is_some_and(|c| c > 0.0));
        let sent = fake.sent.lock().unwrap();
        let body: Value = serde_json::from_slice(&sent[0].body).unwrap();
        // The objects come back on a transparent background, as lossless PNG.
        assert_eq!((&body["response_format"]["background"], &body["response_format"]["mime_type"]), (&json!("transparent"), &json!("image/png")));
        assert!(sent[0].timeout_seconds >= MIN_TIMEOUT_SECONDS, "a split takes minutes");
    }

    #[test]
    fn one_picture_or_another_model_is_no_split() {
        let fake = Fake { answer: json!({"steps": [{"type": "model_output", "content": [image(b"flat")]}]}), sent: Mutex::new(Vec::new()) };
        let e = split(&fake, &nb3(), "k", (b"png".to_vec(), (512, 512)), "split", 60, &control()).unwrap_err().to_string();
        assert!(e.contains("one picture"), "{e}");
        let other = Model::cloud(Provider::Gemini, "Nano Banana 2", "gemini-3.1-flash-image-preview", false);
        assert!(split(&fake, &other, "k", (b"png".to_vec(), (512, 512)), "split", 60, &control()).is_err());
        assert_eq!(fake.sent.lock().unwrap().len(), 1, "nothing is sent for a model that can't split");
    }
}
