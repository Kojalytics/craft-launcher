//! The Koja App Suite: the fourteen apps the launcher knows about.
//!
//! The list is data so a later version can fetch it from an API; [`SUITE`] is the built-in copy.
//!
//! Text here is English, the source the UI translates from: each `tagline` has a catalog row
//! keyed by the app id (`tr_ctx(app.id, app.tagline)` in `ui-egui`).

use serde::{Deserialize, Serialize};

/// Where an app stands on the launcher's start page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppGroup {
    /// The everyday office apps: the big tiles.
    Office,
    /// Photo, graphics, video and sound: the row of icons under them.
    Studio,
}

/// One app in the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftApp {
    /// Machine name: repo, binary, package and asset stem (`photocraft`).
    pub id: &'static str,
    /// Display name, as on kojalytics.com (`Koja Photo`).
    pub name: &'static str,
    /// What it's for, in a few words (English; the UI translates it by app id).
    pub tagline: &'static str,
    pub group: AppGroup,
    /// The app's colour (sRGB), as in its icon.
    pub color: [u8; 3],
    /// The light and the deep end of its colour: the top and the bottom of its tile.
    pub light: [u8; 3],
    pub deep: [u8; 3],
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// Older names its release assets may carry (PdfKoja shipped as PrintCraft until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (Koja PDF was PdfKoja, and PrintCraft until 0.2.1).
    pub former_names: &'static [&'static str],
}

impl CraftApp {
    /// `com.kojalytics.<id>`: macOS bundle id, Flatpak id and Linux desktop-file id.
    pub fn bundle_id(&self) -> String {
        format!("com.kojalytics.{}", self.id)
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// The app's page on kojalytics.com.
    pub fn website(&self) -> String {
        "https://www.kojalytics.com/koja-apps".to_string()
    }

    /// Asset stems this app's releases may use, current first.
    pub fn stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.id).chain(self.former_ids.iter().copied())
    }

    /// The name of its folders and bundles (`PhotoKoja.app`, `Program Files\PhotoKoja`): the
    /// one-word name it first shipped with, which renames leave alone so updates (older launchers'
    /// too), settings and other apps keep finding it. An app never renamed uses its name.
    pub fn folder_name(&self) -> &'static str {
        self.former_names.first().copied().unwrap_or(self.name)
    }

    /// Display names this app's installers may have registered, current first.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.former_names.iter().copied())
    }

    pub fn by_id(id: &str) -> Option<&'static CraftApp> {
        SUITE.iter().find(|a| a.id == id)
    }
}

const fn app(
    id: &'static str,
    name: &'static str,
    tagline: &'static str,
    group: AppGroup,
    [color, light, deep]: [[u8; 3]; 3],
    repo: &'static str,
) -> CraftApp {
    CraftApp { id, name, tagline, group, color, light, deep, repo, former_ids: &[], former_names: &[] }
}

/// The apps the launcher shows: those with a released Koja version. Add an app's id here once its
/// Kojalytics release is published; the others stay hidden until then.
pub const LISTED: &[&str] = &[
    "wordcraft",
    "gridcraft",
    "deckcraft",
    "pdfcraft",
    "photocraft",
    "lightcraft",
    "vectorcraft",
    "designcraft",
    "figcraft",
    "filmcraft",
    "effectcraft",
    "soundcraft",
    "cadcraft",
    "mailcraft",
];

/// The Koja App Suite, in display order: the office apps, then photo, graphics, video and sound.
/// The names are kojalytics.com's ("Koja Write"); the launcher sets them as the site does, the K
/// mark before the word.
pub const SUITE: [CraftApp; 14] = [
    CraftApp {
        former_names: &["WordKoja"],
        ..app(
            "wordcraft",
            "Koja Write",
            "Writing and document design",
            AppGroup::Office,
            [[0x3f, 0x74, 0xff], [0x5d, 0x90, 0xff], [0x1a, 0x49, 0xcf]],
            "Kojalytics/wordcraft",
        )
    },
    CraftApp {
        former_names: &["GridKoja"],
        ..app(
            "gridcraft",
            "Koja Tables",
            "Spreadsheets and data",
            AppGroup::Office,
            [[0x22, 0xb0, 0x6a], [0x4c, 0xc8, 0x8a], [0x0b, 0x6a, 0x3d]],
            "Kojalytics/gridcraft",
        )
    },
    CraftApp {
        former_names: &["DeckKoja"],
        ..app(
            "deckcraft",
            "Koja Present",
            "Presentations and slide shows",
            AppGroup::Office,
            [[0xff, 0x74, 0x33], [0xff, 0x9a, 0x63], [0xd4, 0x43, 0x0d]],
            "Kojalytics/deckcraft",
        )
    },
    app(
        "mailcraft",
        "Koja Mail",
        "Email, calendar and contacts",
        AppGroup::Office,
        [[0x16, 0xa8, 0xd8], [0x4c, 0xc6, 0xea], [0x0a, 0x6f, 0xa3]],
        "Kojalytics/mailcraft",
    ),
    CraftApp {
        former_ids: &["printcraft"],
        former_names: &["PdfKoja", "PrintCraft"],
        ..app(
            "pdfcraft",
            "Koja PDF",
            "Reading, organizing and protecting PDFs",
            AppGroup::Office,
            [[0xf2, 0x3c, 0x4b], [0xff, 0x70, 0x78], [0xb4, 0x0f, 0x22]],
            "Kojalytics/pdfcraft",
        )
    },
    CraftApp {
        former_names: &["PhotoKoja"],
        ..app(
            "photocraft",
            "Koja Photo",
            "Image editing",
            AppGroup::Studio,
            [[0x4a, 0xa0, 0xff], [0x8c, 0xc4, 0xff], [0x0f, 0x2f, 0x5c]],
            "Kojalytics/photocraft",
        )
    },
    CraftApp {
        former_names: &["LightKoja"],
        ..app(
            "lightcraft",
            "Koja RAW",
            "Photo library and raw development",
            AppGroup::Studio,
            [[0xff, 0xc7, 0x37], [0xff, 0xe0, 0x8a], [0x4a, 0x38, 0x05]],
            "Kojalytics/lightcraft",
        )
    },
    CraftApp {
        former_names: &["VectorKoja"],
        ..app(
            "vectorcraft",
            "Koja Vector",
            "Vector illustration",
            AppGroup::Studio,
            [[0xff, 0x94, 0x40], [0xff, 0xc0, 0x8a], [0x56, 0x29, 0x0a]],
            "Kojalytics/vectorcraft",
        )
    },
    CraftApp {
        former_names: &["DesignKoja"],
        ..app(
            "designcraft",
            "Koja Layout",
            "Page layout and publishing",
            AppGroup::Studio,
            [[0xff, 0x4a, 0x6e], [0xff, 0x93, 0xa8], [0x57, 0x0f, 0x22]],
            "Kojalytics/designcraft",
        )
    },
    CraftApp {
        former_names: &["FigKoja"],
        ..app(
            "figcraft",
            "Koja Interface",
            "Interface design and prototyping",
            AppGroup::Studio,
            [[0x35, 0xcf, 0xff], [0x93, 0xe6, 0xff], [0x0b, 0x42, 0x50]],
            "Kojalytics/figcraft",
        )
    },
    CraftApp {
        former_names: &["FilmKoja"],
        ..app(
            "filmcraft",
            "Koja Video",
            "Video editing, color and sound",
            AppGroup::Studio,
            [[0xff, 0x4d, 0xe6], [0xff, 0x9b, 0xf2], [0x56, 0x0c, 0x50]],
            "Kojalytics/filmcraft",
        )
    },
    CraftApp {
        former_names: &["EffectKoja"],
        ..app(
            "effectcraft",
            "Koja Motion",
            "Motion graphics and visual effects",
            AppGroup::Studio,
            [[0x8f, 0x57, 0xff], [0xc0, 0xa0, 0xff], [0x2c, 0x13, 0x66]],
            "Kojalytics/effectcraft",
        )
    },
    CraftApp {
        former_names: &["SoundKoja"],
        ..app(
            "soundcraft",
            "Koja Audio",
            "Recording, editing and mixing audio",
            AppGroup::Studio,
            [[0x38, 0xf0, 0xad], [0x9a, 0xf9, 0xd6], [0x0a, 0x4d, 0x37]],
            "Kojalytics/soundcraft",
        )
    },
    CraftApp {
        former_names: &["CADKoja"],
        ..app(
            "cadcraft",
            "Koja CAD",
            "Computer-aided design and drafting",
            AppGroup::Studio,
            [[0xa4, 0xf5, 0x3c], [0xd0, 0xfa, 0x94], [0x2f, 0x4d, 0x0c]],
            "Kojalytics/cadcraft",
        )
    },
];

/// Kojalytics's website.
pub const WEBSITE_URL: &str = "https://kojalytics.com";
/// The GitHub account every Craft App's repository lives under: the only one the launcher
/// installs from, whatever the release feed says.
pub const GITHUB_OWNER: &str = "Kojalytics";
/// Kojalytics on GitHub: every Craft App's source.
pub const GITHUB_URL: &str = "https://github.com/Kojalytics";
/// Kojalytics's social accounts: (service, URL), shown as small icons. Add them here.
pub const SOCIAL: [(&str, &str); 0] = [];

/// Kojalytics Launcher itself, described like a Craft App so it can update itself with the same
/// machinery (asset names `artcraft-launcher-<ver>-…`, bundle id `com.kojalytics.artcraft-launcher`,
/// `Kojalytics Launcher.app`). Not part of [`SUITE`].
pub const LAUNCHER: CraftApp = app(
    "artcraft-launcher",
    "Kojalytics Launcher",
    "Installs and updates the Koja App Suite",
    AppGroup::Office,
    [[0x6d, 0x6a, 0xf8], [0x8b, 0x8c, 0xff], [0x43, 0x38, 0xca]],
    "Kojalytics/craft-launcher",
);

/// The launcher's own repo, checked so it can say when a newer launcher is out.
pub const LAUNCHER_REPO: &str = "Kojalytics/craft-launcher";
/// The launcher's own asset stem.
pub const LAUNCHER_ID: &str = "artcraft-launcher";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_suite_is_five_office_apps_then_nine_others_with_unique_ids() {
        let groups: Vec<_> = SUITE.iter().map(|a| a.group).collect();
        assert_eq!(groups, [[AppGroup::Office; 5].as_slice(), &[AppGroup::Studio; 9]].concat());
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            assert_eq!(a.repo, format!("Kojalytics/{}", a.id));
            assert!(a.name.starts_with("Koja "), "{}", a.name);
            // The Craft apps' names before kojalytics.com's: WordKoja for wordcraft.
            if a.id != "mailcraft" {
                assert_eq!(a.former_names[0].to_lowercase().replace("koja", "craft"), a.id);
            }
        }
    }

    #[test]
    fn pdfcraft_also_answers_to_printcraft() {
        let pdf = CraftApp::by_id("pdfcraft").unwrap();
        assert_eq!(pdf.stems().collect::<Vec<_>>(), ["pdfcraft", "printcraft"]);
        assert_eq!(pdf.names().collect::<Vec<_>>(), ["Koja PDF", "PdfKoja", "PrintCraft"]);
        assert_eq!(pdf.website(), "https://www.kojalytics.com/koja-apps");
        assert_eq!(CraftApp::by_id("wordcraft").unwrap().website(), "https://www.kojalytics.com/koja-apps");
    }
}
