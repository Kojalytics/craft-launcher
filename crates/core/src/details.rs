//! Hand-written product pages: what each app is, in the launcher's own words.
//!
//! The text is compiled in, so it works offline and on the web, and nothing from the network is
//! ever shown as page copy. What changes with every release (version, date, size, notes) comes
//! from the GitHub release instead. An app without an entry here simply has no details page.
//!
//! The pictures are not compiled in: they are fetched when a page is opened (see
//! [`AppDetails::screenshot_url`]), so the repository and the binary stay small.

/// A screenshot: `key` names the file to fetch (`<app>/<key>.jpg` in the pictures repository).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    pub key: &'static str,
    pub caption: &'static str,
}

const fn shot(key: &'static str, caption: &'static str) -> Shot {
    Shot { key, caption }
}

/// The editorial half of an app's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppDetails {
    /// Matches [`crate::CraftApp::id`].
    pub id: &'static str,
    /// One line under the name.
    pub headline: &'static str,
    /// What it is for, in a sentence.
    pub about: &'static str,
    /// What it can do, a few words each.
    pub features: &'static [&'static str],
    /// The first is the lead picture. All are 8:5.
    pub shots: &'static [Shot],
}

/// Where the pictures live: one 1200 px wide, 8:5 JPEG per [`Shot`], at `<app>/<key>.jpg`.
///
/// Pinned to a tag (`SCREENSHOTS_REV`) so that what a launcher fetches never changes under it, and
/// so that a saved copy never goes stale. To change a picture, publish a new tag and bump the
/// revision: older launchers keep working from the tag they know.
pub const SCREENSHOTS_BASE: &str = "https://raw.githubusercontent.com/Kojalytics/craft-launcher-assets";

/// The tag of the pictures repository the launcher reads. Also part of the saved copies' path.
pub const SCREENSHOTS_REV: &str = "v2";

/// The largest picture the launcher accepts. The real ones are 60 to 150 KB.
pub const MAX_SCREENSHOT_BYTES: usize = 2 << 20;

/// True when `bytes` start like a JPEG file. A captive portal's login page, a proxy's error page or
/// a truncated answer is refused before it is saved or decoded.
pub fn looks_like_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF])
}

pub const DETAILS: [AppDetails; 14] = [
    AppDetails {
        id: "photocraft",
        headline: "Photos and layered files, exactly how you want them.",
        about: "Edit photos and PSD files with layers, masks and adjustment layers.",
        features: &[
            "Corrections that don't destroy anything",
            "PSD and PSB with layers",
            "Selections and masks",
            "Layer styles, even on text",
            "Filters with live preview",
            "Color management up to 32-bit",
        ],
        shots: &[
            shot("demo", "Curves and type layers"),
            shot("adjustments", "Levels with a live histogram"),
            shot("layer-styles", "Layer styles on live type"),
            shot("masks", "Selections and masked adjustments"),
        ],
    },
    AppDetails {
        id: "vectorcraft",
        headline: "Logos, icons and illustrations.",
        about: "Draw with the Pen tool, Pathfinder and Shape Builder, and keep every effect editable.",
        features: &[
            "Pen tool, Pathfinder, Shape Builder",
            "Effects that stay editable",
            "Turn images into vector paths",
            "Drawing on a perspective grid",
            "Smooth even with many shapes",
            "SVG and PDF, in and out",
        ],
        shots: &[
            shot("neon", "The Neon Drive poster"),
            shot("ribbons", "Live blends"),
            shot("sheet", "A feature sheet and the Layers panel"),
            shot("bezier", "Pathfinder and exact booleans"),
        ],
    },
    AppDetails {
        id: "filmcraft",
        headline: "Edit, color and mix in one place.",
        about: "Edit, grade and mix videos with Source and Program Monitors and a multitrack timeline.",
        features: &[
            "Multitrack timeline with every trim mode",
            "Color correction with scopes",
            "Keyframes with speed graph",
            "Titles and subtitles",
            "Loudness to EBU R128",
            "Export in the background",
        ],
        shots: &[
            shot("color", "The Color workspace, with scopes"),
            shot("assembly", "The Assembly workspace"),
            shot("keyframes", "Keyframes in Effect Controls"),
        ],
    },
    AppDetails {
        id: "lightcraft",
        headline: "Your RAW photos, developed on your computer.",
        about: "Manage your photos and develop RAW files without your originals ever being changed.",
        features: &[
            "A library for large photo collections",
            "Color and color grading",
            "Masks for sky, subject and gradients",
            "Light, curves and effects",
            "Presets and copying settings",
            "Crop, retouch, HDR, panorama",
        ],
        shots: &[
            shot("hero", "The Edit view"),
            shot("curve", "The tone curve"),
            shot("grading", "Color grading wheels"),
            shot("masking", "A radial mask over a sky mask"),
        ],
    },
    AppDetails {
        id: "pdfcraft",
        headline: "Everything you do with PDFs.",
        about: "Read, organize, merge and password-protect PDFs, offline and without an account.",
        features: &[
            "Organize, rotate, delete pages",
            "Merge and split PDFs",
            "Search as you type",
            "Forms, comments, layers",
            "Password protection up to AES-256",
            "Original data stays intact",
        ],
        shots: &[],
    },
    AppDetails {
        id: "effectcraft",
        headline: "Titles, animations and effects.",
        about: "Bring text, pictures and video to life, with layers, keyframes and a timeline.",
        features: &[
            "More than 250 effects",
            "Keyframes and Graph Editor",
            "Real 3D with cameras and lights",
            "Layers, text and shapes",
            "Expressions in JavaScript",
            "Lottie for websites and apps",
        ],
        shots: &[
            shot("hero", "An animated composition"),
            shot("graph", "The Graph Editor"),
            shot("effects", "Particles and Effect Controls"),
            shot("3d", "3D layers with cameras and lights"),
        ],
    },
    AppDetails {
        id: "designcraft",
        headline: "Flyers, brochures and magazines.",
        about: "Lay out pages with master pages and paragraph styles, and export them ready for print.",
        features: &[
            "Print-ready PDF with bleed",
            "Spreads and master pages",
            "Text that flows across columns and pages",
            "Paragraph and character styles",
            "Open and export IDML files",
            "Footnotes, index and books",
        ],
        shots: &[shot("spread", "A magazine spread with a threaded story")],
    },
    AppDetails {
        id: "wordcraft",
        headline: "Letters, reports and term papers.",
        about: "Write with the Ribbon you already know, and edit .docx files directly.",
        features: &[
            "Open and save .docx",
            "Track and review changes",
            "Tables of contents, footnotes, sources",
            "Page layout and images",
            "Tables and mail merge",
            "Spelling and grammar, offline",
        ],
        shots: &[
            shot("hero", "The Home tab and the Navigation pane"),
            shot("review", "Track Changes and comments"),
            shot("design", "The Design tab"),
            shot("layout", "The Layout tab"),
        ],
    },
    AppDetails {
        id: "deckcraft",
        headline: "Slides that hold attention.",
        about: "Open, edit and present PPTX files, with Morph and Presenter View.",
        features: &[
            "Open and save PPTX",
            "Presenting with Presenter View",
            "Slide masters, layouts and themes",
            "More than 150 shapes and connectors",
            "Transitions with Morph, and animations",
            "Export as PDF, image and GIF",
        ],
        shots: &[
            shot("editor", "Editing a slide, with sections and notes"),
            shot("shape", "The Shape Format tab"),
            shot("sorter", "The slide sorter"),
            shot("format", "The Format Shape pane"),
        ],
    },
    AppDetails {
        id: "gridcraft",
        headline: "Tables that do the math.",
        about: "Edit XLSX files with formulas, PivotTables and charts.",
        features: &[
            "More than 500 functions",
            "PivotTables with a field list",
            "17 chart types",
            "Conditional formatting",
            "Sort, filter, Flash Fill",
            "Printing and PDF export",
        ],
        shots: &[
            shot("hero", "A quarterly sales dashboard"),
            shot("budget", "A household budget"),
            shot("pivot", "A pivot table"),
            shot("chart", "Formatting a chart"),
        ],
    },
    AppDetails {
        id: "cadcraft",
        headline: "Floor plans and technical drawings.",
        about: "Create precise 2D drawings with a command line, common CAD aliases and DWG import.",
        features: &[
            "Command line with CAD aliases",
            "Precise with object snaps and grips",
            "Technical drawings with dimensions",
            "Layers and properties",
            "Layouts and plotting to PDF",
            "DXF and DWG files",
        ],
        shots: &[shot("apartment", "An apartment floor plan"), shot("bracket", "A mechanical bracket drawing"), shot("layout", "A layout sheet")],
    },
    AppDetails {
        id: "soundcraft",
        headline: "Music and podcasts, edited and mixed.",
        about: "Arrange in the Edit window, balance in the Mix window, and record every fader move.",
        features: &[
            "Recording with punch-in and loop recording",
            "Mixer with inserts, sends and VCAs",
            "Live automation for every parameter",
            "Built-in and third-party plugins",
            "MIDI, instruments and notation",
            "Loudness metering in LUFS",
        ],
        shots: &[
            shot("edit", "The Edit window with a nine-track session"),
            shot("mix", "The Mix window"),
            shot("automation", "Automation and memory locations"),
            shot("score", "The Score Editor"),
        ],
    },
    AppDetails {
        id: "figcraft",
        headline: "App and web interfaces.",
        about: "Design with Auto Layout, components and prototypes, offline and without an account.",
        features: &[
            "Auto Layout and layout grids",
            "Components with variants",
            "Variables with light and dark modes",
            "Clickable prototypes",
            "Code for CSS, React and SwiftUI",
            "Export at any size",
        ],
        shots: &[],
    },
    AppDetails {
        id: "mailcraft",
        headline: "Mail, calendar and contacts together.",
        about: "Your mail, appointments, contacts and tasks in one program.",
        features: &[
            "Works with your mail provider over IMAP",
            "Calendar with meetings and recurring events",
            "Writing with signatures and spell check",
            "Rules, search and tasks",
            "Bring .pst files along",
            "Sign and encrypt",
        ],
        shots: &[shot("inbox", "The inbox with its reading pane"), shot("calendar", "The calendar's week view"), shot("compose", "Writing a reply")],
    },
];

impl AppDetails {
    /// Where the picture `key` of this app is published, or `None` if the page has no such picture.
    /// The only way to turn a request into an address: callers never build one from their own text.
    pub fn screenshot_url(&self, key: &str) -> Option<String> {
        self.shots.iter().find(|s| s.key == key).map(|s| format!("{SCREENSHOTS_BASE}/{SCREENSHOTS_REV}/{}/{}.jpg", self.id, s.key))
    }

    pub fn by_id(id: &str) -> Option<&'static AppDetails> {
        DETAILS.iter().find(|d| d.id == id)
    }

    /// Every text of the page, for its translations.
    pub fn texts(&self) -> impl Iterator<Item = &'static str> {
        [self.headline, self.about].into_iter().chain(self.features.iter().copied()).chain(self.shots.iter().map(|s| s.caption))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CraftApp, SUITE};

    #[test]
    fn every_page_belongs_to_a_suite_app_once() {
        let mut ids: Vec<_> = DETAILS.iter().map(|d| d.id).collect();
        for id in &ids {
            assert!(CraftApp::by_id(id).is_some(), "{id}");
        }
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), DETAILS.len());
    }

    #[test]
    fn every_app_has_a_page() {
        for a in &SUITE {
            assert!(AppDetails::by_id(a.id).is_some(), "{}", a.id);
        }
    }

    #[test]
    fn picture_addresses_come_only_from_the_pages_own_pictures() {
        let page = AppDetails::by_id("photocraft").unwrap();
        assert_eq!(
            page.screenshot_url("demo").as_deref(),
            Some("https://raw.githubusercontent.com/Kojalytics/craft-launcher-assets/v2/photocraft/demo.jpg")
        );
        for key in ["", "nope", "../vectorcraft/neon", "demo/../masks", "demo.jpg", "/etc/passwd", "demo?x=1", "demo#"] {
            assert_eq!(page.screenshot_url(key), None, "{key:?}");
        }
        // Every picture of every page has an address of the one shape, with nothing to escape.
        for d in &DETAILS {
            for s in d.shots {
                let url = d.screenshot_url(s.key).unwrap();
                let path = url.strip_prefix(&format!("{SCREENSHOTS_BASE}/{SCREENSHOTS_REV}/")).unwrap();
                assert_eq!(path, format!("{}/{}.jpg", d.id, s.key));
                assert!(path.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '/' | '-' | '.')), "{path}");
            }
        }
    }

    #[test]
    fn only_jpeg_files_are_accepted() {
        assert!(looks_like_jpeg(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10]));
        assert!(!looks_like_jpeg(b""));
        assert!(!looks_like_jpeg(&[0xFF, 0xD8]));
        assert!(!looks_like_jpeg(b"<!DOCTYPE html>"));
        // A PNG's signature.
        assert!(!looks_like_jpeg(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]));
    }

    #[test]
    fn pages_are_filled_in() {
        for d in &DETAILS {
            assert_eq!(d.features.len(), 6, "{}: two columns of three", d.id);
            for text in d.texts() {
                assert!(!text.trim().is_empty() && text.chars().count() < 100, "{}: {text:?}", d.id);
            }
        }
    }
}
