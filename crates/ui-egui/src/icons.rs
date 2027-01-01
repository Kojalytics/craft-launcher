//! Bundled images: each app's icon and the launcher's own.

use egui::ImageSource;

/// The 256 px icon of an app.
pub fn app(id: &str) -> Option<ImageSource<'static>> {
    Some(match id {
        "photocraft" => egui::include_image!("../../../assets/app-icons/photocraft.png"),
        "vectorcraft" => egui::include_image!("../../../assets/app-icons/vectorcraft.png"),
        "filmcraft" => egui::include_image!("../../../assets/app-icons/filmcraft.png"),
        "lightcraft" => egui::include_image!("../../../assets/app-icons/lightcraft.png"),
        "pdfcraft" => egui::include_image!("../../../assets/app-icons/pdfcraft.png"),
        "effectcraft" => egui::include_image!("../../../assets/app-icons/effectcraft.png"),
        "designcraft" => egui::include_image!("../../../assets/app-icons/designcraft.png"),
        "wordcraft" => egui::include_image!("../../../assets/app-icons/wordcraft.png"),
        "deckcraft" => egui::include_image!("../../../assets/app-icons/deckcraft.png"),
        "gridcraft" => egui::include_image!("../../../assets/app-icons/gridcraft.png"),
        "cadcraft" => egui::include_image!("../../../assets/app-icons/cadcraft.png"),
        "soundcraft" => egui::include_image!("../../../assets/app-icons/soundcraft.png"),
        "figcraft" => egui::include_image!("../../../assets/app-icons/figcraft.png"),
        "mailcraft" => egui::include_image!("../../../assets/app-icons/mailcraft.png"),
        _ => return None,
    })
}

/// Starts decoding the app icons, so they are ready when the first window draws them.
pub fn warm(ctx: &egui::Context) {
    for app in &artcraft_launcher_core::SUITE {
        if let Some(source) = self::app(app.id) {
            let _ = egui::Image::new(source).load_for_size(ctx, egui::Vec2::splat(256.0));
        }
    }
}

/// The launcher's line symbols (`assets/icons`), white for tinting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Search,
    Settings,
    Download,
    Check,
    Close,
    Pause,
    More,
    List,
    Tiles,
    Refresh,
    Link,
    Window,
}

impl Icon {
    pub fn source(self) -> ImageSource<'static> {
        match self {
            Self::Search => egui::include_image!("../../../assets/icons/search.svg"),
            Self::Settings => egui::include_image!("../../../assets/icons/settings.svg"),
            Self::Download => egui::include_image!("../../../assets/icons/download.svg"),
            Self::Check => egui::include_image!("../../../assets/icons/check.svg"),
            Self::Close => egui::include_image!("../../../assets/icons/close.svg"),
            Self::Pause => egui::include_image!("../../../assets/icons/pause.svg"),
            Self::More => egui::include_image!("../../../assets/icons/more.svg"),
            Self::List => egui::include_image!("../../../assets/icons/list.svg"),
            Self::Tiles => egui::include_image!("../../../assets/icons/tiles.svg"),
            Self::Refresh => egui::include_image!("../../../assets/icons/refresh.svg"),
            Self::Link => egui::include_image!("../../../assets/icons/link.svg"),
            Self::Window => egui::include_image!("../../../assets/icons/window.svg"),
        }
    }

    /// Paints it `size` points large in the middle of `rect`.
    pub fn paint(self, ui: &egui::Ui, rect: egui::Rect, size: f32, color: egui::Color32) {
        let at = egui::Rect::from_center_size(rect.center(), egui::vec2(size, size));
        egui::Image::new(self.source()).tint(color).paint_at(ui, at);
    }
}

/// A social service's logo (Simple Icons, white, for tinting), by its name in `catalog::SOCIAL`.
pub fn social(service: &str) -> Option<ImageSource<'static>> {
    Some(match service {
        "X" => egui::include_image!("../../../assets/social/x.svg"),
        "YouTube" => egui::include_image!("../../../assets/social/youtube.svg"),
        "TikTok" => egui::include_image!("../../../assets/social/tiktok.svg"),
        "Instagram" => egui::include_image!("../../../assets/social/instagram.svg"),
        "LinkedIn" => egui::include_image!("../../../assets/social/linkedin.svg"),
        _ => return None,
    })
}

/// The K mark of the Koja Office box (kojalytics.com's `public/office/koja-k-mark*.webp`), set
/// before an app's word wherever the launcher names an app, as the site does. The light one is for
/// dark backgrounds.
pub fn koja_k_mark(dark_background: bool) -> ImageSource<'static> {
    if dark_background {
        egui::include_image!("../../../assets/koja-k-mark-light.png")
    } else {
        egui::include_image!("../../../assets/koja-k-mark.png")
    }
}

/// The Kojalytics "K" mark: the launcher's app icon.
pub fn kojalytics_mark() -> ImageSource<'static> {
    egui::include_image!("../../../docs/brand/kojalytics-mark.svg")
}
