use std::sync::OnceLock;

use cpui::Bitmap;

/// Embedded 256×256 transparent PNG application icon for DS4 Inspector.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/ds4-icon.png");

/// Returns the cached decoded `Bitmap` for DS4 Inspector's application icon.
pub fn app_icon() -> Option<&'static Bitmap> {
    static ICON: OnceLock<Option<Bitmap>> = OnceLock::new();
    ICON.get_or_init(|| Bitmap::from_png(APP_ICON_PNG).ok())
        .as_ref()
}
