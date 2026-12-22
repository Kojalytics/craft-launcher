# Attribution

Every non-code asset in this repository, with its author, source and license. ArtCraft
Launcher's own code and original assets are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)). When you add an asset, add a row here
in the same change; third-party assets must be permissively licensed and keep their license file
next to them.

## Bundled in the app

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icon/` (all files) | ArtCraft Launcher app icon: the ArtCraft "A" mark in blue (getartcraft.com's favicon) | ArtCraft Team | Rendered unmodified from `docs/brand/artcraft-mark.svg` by `packaging/icons.sh`, see [`assets/app-icon/README.md`](assets/app-icon/README.md) | **Not open source; not MIT or Apache-2.0.** ArtCraft trademark, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| `packaging/macos/dmg/` (all files) | macOS DMG window background and layout | ArtCraft Launcher contributors, with the ArtCraft mark | Original work, see [`packaging/macos/dmg/README.md`](packaging/macos/dmg/README.md); the mark is `docs/brand/artcraft-mark-black.svg`, linked from `background.svg` and rendered unmodified into `background.tiff` | MIT OR Apache-2.0, like the code; the ArtCraft mark in it stays an ArtCraft trademark ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)). The TIFF carries LittleCMS's built-in sRGB profile ("No copyright, use freely") |
| `assets/social/linkedin.svg` | LinkedIn logo, linking to ArtCraft's company page | Fonticons, Inc. ([Font Awesome Free](https://fontawesome.com) 6.7.2) | Font Awesome Free `svgs/brands/linkedin.svg`; white fill and a square view box, see [`assets/social/README.md`](assets/social/README.md) | CC BY 4.0. The logo is a trademark of LinkedIn Corporation. |
| `assets/social/x.svg`, `youtube.svg`, `tiktok.svg`, `instagram.svg` | X, YouTube, TikTok and Instagram logos, linking to ArtCraft's accounts | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons, `fill` set to white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0. The logos are trademarks of X Corp., Google LLC, TikTok / ByteDance and Meta Platforms, Inc. |
| `docs/screenshots/artcraft-launcher-grid.png`, `artcraft-launcher-table.png` | Screenshots of ArtCraft Launcher (macOS: grid view in dark theme, table view in light theme), used in the README | ArtCraft Launcher contributors | Captured from the app | MIT OR Apache-2.0 for the screenshot itself; the ArtCraft logo in it stays an ArtCraft trademark ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)) and the app icons in it keep their own licenses (above) |
| (not bundled) the pictures on each app's details page | Screenshots of the Craft Apps, fetched when a page is opened and kept in the launcher's cache folder | The apps' contributors | [storytold/craft-launcher-assets](https://github.com/storytold/craft-launcher-assets), pinned to a tag (`SCREENSHOTS_REV` in `crates/core/src/details.rs`); each picture's source and license are listed in that repository's `ATTRIBUTION.md` | Each app's own license for the interface (MIT OR Apache-2.0); the work shown in them is public domain or made in the app, as that file says |
| `docs/brand/artcraft-logo.svg`, `artcraft-logo-white.svg` | ArtCraft wordmark, shown in the window header | ArtCraft Team | Supplied brand files, unmodified (same as PhotoCraft's `docs/brand/`) | **Not open source; not MIT or Apache-2.0.** ArtCraft trademark, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| `docs/brand/artcraft-mark-64.png`, `artcraft-mark-black-44.png` | ArtCraft "A" mark, the tray / menu-bar icon | ArtCraft Team | Rendered unmodified from `docs/brand/artcraft-mark.svg` and `artcraft-mark-black.svg` by `packaging/icons.sh` | **Not open source; not MIT or Apache-2.0.** ArtCraft trademark, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| `assets/fonts/Inter-Variable.ttf` | Inter 4.001, variable (body text) | The Inter Project Authors (Rasmus Andersson) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/inter> (`Inter[opsz,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) |
| `assets/fonts/Archivo-Variable.ttf` | Archivo 2.001, variable (headings and app names) | The Archivo Project Authors (Omnibus-Type) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/archivo> (`Archivo[wdth,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Archivo.txt`](assets/fonts/OFL-Archivo.txt) |
| `assets/fonts/GeistMono-Variable.ttf` | Geist Mono 1.701, variable (labels and buttons) | The Geist Project Authors (Vercel) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/geistmono> (`GeistMono[wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-GeistMono.txt`](assets/fonts/OFL-GeistMono.txt) |

### Koja app icons and the K mark

The launcher shows each Koja app with the icon kojalytics.com shows for it, and sets the K mark of
the Koja Office box before each app's word, as the site does. Refresh them from the site, never
redraw them.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icons/photocraft.png` | Koja Photo app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/photo-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/vectorcraft.png` | Koja Vector app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/vector-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/filmcraft.png` | Koja Video app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/film-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/lightcraft.png` | Koja RAW app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/light-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/pdfcraft.png` | Koja PDF app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/pdf-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/effectcraft.png` | Koja Motion app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/effect-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/designcraft.png` | Koja Layout app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/design-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/wordcraft.png` | Koja Write app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/word-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/deckcraft.png` | Koja Present app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/deck-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/gridcraft.png` | Koja Tables app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/grid-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/cadcraft.png` | Koja CAD app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/cad-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/soundcraft.png` | Koja Audio app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/sound-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/figcraft.png` | Koja Interface app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/fig-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/app-icons/mailcraft.png` | Koja Mail app icon, 128 px | Kojalytics | kojalytics.com, `public/apps/mail-koja/icon.webp`, scaled to 128 px | Kojalytics; not open source |
| `assets/koja-k-mark.png`, `assets/koja-k-mark-light.png` | Koja K mark (dark and light), set before each app's word | Kojalytics | kojalytics.com, `public/office/koja-k-mark.webp` and `koja-k-mark-light.webp` | Kojalytics; not open source |

## Documentation and README

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/brand/` (all files) | ArtCraft name, wordmark and mark | ArtCraft Team | getartcraft.com (via `craftrules/assets/brand/`) | Not open source; trademarks of the ArtCraft Team, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| README app icons (linked, not copied) | Each Craft app's 64 px icon | ArtCraft Team and each app's contributors | `raw.githubusercontent.com/storytold/<app>/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.<app>.png` | MIT OR Apache-2.0 (each app's license) |
