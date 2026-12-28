//! The product's name in UI text: this fork ships as LayerShop, while the code and the
//! translation catalogs it inherits say "PhotoCraft". [`display`] is the one place that turns that
//! into [`NAME`] on the way to the screen, so neither the catalogs nor upstream's strings need
//! editing. Here, beside the translations, which every lookup passes through it; the title bar's
//! mark is in `photocraft-ui-egui`'s `brand`, which re-exports these.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

/// The product's name as users see it.
pub const NAME: &str = "LayerShop";

/// The name the UI strings and their translations were written with.
const SOURCE_NAME: &str = "PhotoCraft";

/// The credit the About window gives the project this one is built from. Shown as written: it
/// does not pass through [`display`], which would put this build's own name in it.
pub const BASED_ON: &str = "Based on PhotoCraft by the ArtCraft team.";

/// At most this many distinct strings are rewritten and kept. UI strings that name the product
/// number in the low hundreds; the cap is for text that turns out not to be a fixed UI string.
const MAX_RENAMED: usize = 4096;

/// `s` as this build shows it: with [`NAME`] where the string names the product. Strings that
/// don't name it come back as they are. Each distinct string that does is rewritten once and
/// kept for the life of the process, which is what lets this hand back a plain `&str` on the
/// path every label takes every frame.
pub fn display(s: &str) -> &str {
    if NAME == SOURCE_NAME || !s.contains(SOURCE_NAME) {
        return s;
    }
    static RENAMED: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut renamed = RENAMED.get_or_init(Default::default).lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(done) = renamed.get(s) {
        return done;
    }
    if renamed.len() >= MAX_RENAMED {
        return s;
    }
    let done: &'static str = Box::leak(s.replace(SOURCE_NAME, NAME).into_boxed_str());
    renamed.insert(s.to_string(), done);
    done
}

/// [`display`] for text made at run time (a plural with its count filled in): renamed in place,
/// and not kept, since each count would be a new string.
pub fn display_owned(s: String) -> String {
    if NAME == SOURCE_NAME || !s.contains(SOURCE_NAME) {
        return s;
    }
    s.replace(SOURCE_NAME, NAME)
}
