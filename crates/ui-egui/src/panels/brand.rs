//! The product's identity in the UI: its name, and the mark at the left of the title bar.
//!
//! This fork ships as LayerShop. The code and the translation catalogs it inherits say
//! "PhotoCraft"; [`display`] (in `photocraft-ui-base`, re-exported here) is the one place that
//! turns that into [`NAME`] on the way to the screen, so neither the catalogs nor upstream's
//! strings need editing.
//!
//! The mark is the app icon (`assets/app-icon/`, see its README), where Photoshop shows its
//! "Ps" tile. The PNG carries the icon's rounded corners; the framework `Picture` stores the
//! decoded image once and draws it at the title bar's icon size.

use craft::ui::display::Picture;
use egui::Color32;
use photocraft_codecs::{ChannelLayout, SampleType};

// The name and the renaming of the product in UI text live in `photocraft-ui-base`, where the
// translations need them (photocraft#15701 moved those there); the rest of the UI reads them here.
pub use photocraft_ui_base::brand::{BASED_ON, NAME, display, display_owned};

/// 128 px: sharp at 20 pt on a 3× display.
const ICON_PNG: &[u8] = include_bytes!("../../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.photocraft.png");

/// The key the picture store keeps the decoded icon under.
const KEY: u64 = 0x7068_6f74_6f63_7266;

/// The icon's pixels (one transparent pixel if it couldn't be decoded, which a test rules out).
pub(crate) fn icon_image() -> egui::ColorImage {
    decode()
}

fn decode() -> egui::ColorImage {
    let rgba = photocraft_codecs::decode(ICON_PNG).ok().map(|img| img.convert(ChannelLayout::Rgba, SampleType::U8));
    match rgba {
        Some(img) if img.data().len() == img.width() as usize * img.height() as usize * 4 => {
            egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.data())
        }
        _ => egui::ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// The brand mark as a decorative picture: the empty label keeps a screen reader from announcing it.
pub(crate) fn mark() -> Picture<'static> {
    Picture::new("", KEY, decode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_puts_the_products_name_in_ui_strings() {
        assert_eq!(display("About PhotoCraft"), format!("About {NAME}"));
        assert_eq!(display("PhotoCraft"), NAME);
        // A translation keeps its own words around the name.
        assert_eq!(display("Über PhotoCraft"), format!("Über {NAME}"));
        // Strings that don't name the product are handed back untouched, not copied.
        let plain = "Layer Style";
        assert!(std::ptr::eq(display(plain), plain));
        // The same string is rewritten once.
        assert!(std::ptr::eq(display("Quit PhotoCraft"), display("Quit PhotoCraft")));
    }

    #[test]
    fn the_icon_decodes_to_a_rounded_128_px_tile() {
        let img = decode();
        assert_eq!(img.size, [128, 128]);
        // Rounded corners: the corner pixel is transparent, the centre opaque.
        assert_eq!(img.pixels[0].a(), 0);
        assert_eq!(img.pixels[64 * 128 + 64].a(), 255);
    }
}
