# Chercio — Brand Guidelines

> **Version 1.0 · Approved direction: Rift Split (Concept B V2)**  
> Created by **Alireza Nikzad** ([nikzad.dev](https://nikzad.dev))

---

## 1. Brand Overview

**Chercio** is a lightweight, native Rust/GPUI desktop companion for League of Legends drafting and live player lookup. Its identity follows the engineering philosophy of [nikzad.dev](https://nikzad.dev): **calm interfaces, sharp detail, zero bloat, and honest restraint.**

- **Character:** Precise · Tactical · Calm · Minimal · Modern
- **What we avoid:** Glowing esports crests, swords/shields, neon cyan/purple gradients, and cluttered gaming overlays.
- **Visual rule of thumb:** Monochrome neutral structure (`Carbon` in dark mode, `Paper` in light mode) with **one decisive Ember Vermilion accent** reserved for brand moments, active focus, and primary calls to action. Blue and Red remain strictly semantic draft-team colors.

---

## 2. The Logo — *Rift Split*

**Idea:** A chamfered octagonal letter **C** sliced cleanly along the **45° Summoner's Rift diagonal**. The upper-right Ember arm and lower-left neutral body echo opposing sides of the map without resorting to cliché shields or crests.

### Geometric Specification (`viewBox="0 0 256 256"`)
| Parameter | Standard Master | Small-Size Cut (`≤ 24 px`) |
|---|---|---|
| Outer bounds | `x ∈ [24, 232]`, `y ∈ [24, 232]` (`208 × 208`) | `x ∈ [24, 232]`, `y ∈ [24, 232]` |
| Uniform wall width | `52` units | `52` units |
| Outer 45° bevel | `48` units | `48` units |
| Rift diagonal channel | `y = x ± 18` (`25.46` units perpendicular) | `y = x ± 21` (`29.70` units perpendicular) |
| Right mouth opening | `y ∈ [94, 162]` (`68` units) | `y ∈ [94, 162]` (`68` units) |
| Exact SVG paths | Upper: `M 57 39 L 72 24 H 184 L 232 72 V 94 H 180 L 162 76 H 94 Z`<br>Lower: `M 39 57 L 76 94 V 162 L 94 180 H 162 L 180 162 H 232 V 184 L 184 232 H 72 L 24 184 V 72 Z` | Upper: `M 58.5 37.5 L 72 24 H 184 L 232 72 V 94 H 180 L 162 76 H 97 Z`<br>Lower: `M 37.5 58.5 L 76 97 V 162 L 94 180 H 162 L 180 162 H 232 V 184 L 184 232 H 72 L 24 184 V 72 Z` |

Every master SVG uses pure vector `<path>` geometry (zero `<text>`, zero `<filter>`, zero strokes) and scored **100/100** on `svg_audit.py`.

### Master File Inventory (`assets/brand/`)
| File | Purpose |
|---|---|
| `chercio-symbol-color.svg` | Two-tone symbol for light backgrounds (`#C93B10` + `#111113`) |
| `chercio-symbol-color-dark.svg` | Two-tone symbol for dark backgrounds (`#F25C2A` + `#F4F4F5`) |
| `chercio-symbol-small.svg` | Optical small-size cut (`≤ 24 px`) for light backgrounds |
| `chercio-symbol-small-dark.svg` | Optical small-size cut (`≤ 24 px`) for dark backgrounds |
| `chercio-horizontal-color.svg` | Primary horizontal lockup (`843 × 256`) for light backgrounds |
| `chercio-horizontal-color-dark.svg` | Primary horizontal lockup for dark backgrounds |
| `chercio-stacked-color.svg` | Stacked lockup (`560 × 400`) for splash screens, docs, and square frames |
| `chercio-stacked-color-dark.svg` | Stacked lockup for dark backgrounds |
| `chercio-wordmark-black.svg` | Outlined lowercase `chercio` wordmark (`#111113`) |
| `chercio-wordmark-white.svg` | Outlined lowercase `chercio` wordmark (`#F4F4F5`) |
| `variants/` | One-color `black`, `white`, `mono-c93b10`, `square`, `favicon` SVGs + `64/256/512/1024 px` PNGs |
| `web/` | Obsidian app icon (`chercio-app-icon.svg` + PNGs), `favicon.svg`, `favicon.ico`, `favicon-16/32/48.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `maskable-512.png`, `site.webmanifest`, `head-snippet.html` |
| `creator/` | Authentic **Alireza Nikzad** (`nikzad.dev`) split-diagonal **N** mark (`nikzad-mark-light.svg`, `nikzad-mark-dark.svg`, `nikzad-mark-black.svg`, `nikzad-mark-white.svg`) |

---

## 3. Clear Space & Minimum Size

### Clear Space
Define `1x` as the **wall width `w`** of the Rift Split symbol (`52/208 = 25%` of the symbol's height). Always keep a clear zone of at least **`1x`** on all four sides of any symbol or lockup. Because `x` scales proportionally with the mark, never substitute a fixed pixel or millimeter value.

### Minimum Sizes
| Version | Screen | Print | Notes |
|---|---|---|---|
| Symbol (`Rift Split`) | `16 px` | `6 mm` | Use `chercio-symbol-small*.svg` or `web/favicon*` at `≤ 24 px` |
| Horizontal lockup | `96 px` wide | `25 mm` wide | Switch to symbol-only below `96 px` |
| Stacked lockup | `64 px` wide | `18 mm` wide | Best on square cards, README banners, and social covers |
| Wordmark-only | `72 px` wide | `20 mm` wide | Never re-type using a system font |

---

## 4. Color System

All neutral and accent colors were checked against WCAG 2.1 contrast thresholds (**≥ 4.5:1 AA** for every interactive/readable foreground pair; body text exceeds **AAA**).

### Brand Palette
| Name | HEX | RGB | CMYK (approx.) | Pantone (approx.) | Role |
|---|---|---|---|---|---|
| **Ember Signal** | `#C93B10` | `201, 59, 16` | `0, 71, 92, 21` | `1665 C` | Primary brand mark (light), solid CTA fill, light-mode accent |
| **Ember Glow** | `#F25C2A` | `242, 92, 42` | `0, 62, 83, 5` | `1655 C` | Primary brand mark (dark), dark-mode accent text & active states |
| **Carbon Ink** | `#111113` | `17, 17, 19` | `11, 11, 0, 93` | `Black 6 C` | Primary text (light), app-icon tile, light-mode logo body |
| **Carbon Base** | `#0D0D0F` | `13, 13, 15` | `13, 13, 0, 94` | `Black 7 C` | Dark-mode application background |
| **Chalk** | `#F4F4F5` | `244, 244, 245` | `0, 0, 0, 4` | `Cool Gray 1 C` | Dark-mode primary text & logo body |
| **Paper** | `#FFFFFF` | `255, 255, 255` | `0, 0, 0, 0` | `White` | Light-mode application background & button text on Ember Signal |

*(Pantone equivalents are visual approximations — verify against a physical swatch guide before offset print production.)*

### UI Theme Tokens (`src/desktop/src/ui/theme.rs`)
| Token | Dark Mode (*Carbon*) | Light Mode (*Paper*) | Verified Contrast |
|---|---|---|---|
| `bg` | `#0D0D0F` | `#FFFFFF` | — |
| `surface` | `#141417` | `#F7F7F8` | — |
| `surface_hover` | `#1E1E23` | `#EEEEF0` | — |
| `elevated` | `#1A1A1E` | `#FFFFFF` | — |
| `border` | `#27272C` | `#E4E4E7` | — |
| `divider` | `#202025` | `#ECECEF` | — |
| `text` | `#F4F4F5` | `#111113` | **17.66:1** (dark) · **18.86:1** (light) |
| `muted` | `#9B9BA6` | `#63636E` | **7.06:1** (dark) · **5.93:1** (light) |
| `accent` | `#F25C2A` | `#C93B10` | **5.86:1** (dark) · **5.10:1** (light) |
| `accent_fill` | `#C93B10` | `#C93B10` | `#FFFFFF` text: **5.10:1** |
| `accent_hover` | `#BD350D` | `#B8340C` | `#FFFFFF` text: **5.71:1** (dark) · **5.94:1** (light) |
| `accent_soft` | `#24140F` | `#FFF3EE` | `accent` text: **5.36:1** (dark) · **4.69:1** (light) |
| `accent_border` | `#6E2914` | `#F6C1AE` | — |
| `blue` *(Blue team)* | `#6BA6FA` | `#2563EB` | **7.82:1** (dark) · **5.17:1** (light) |
| `red` *(Red team)* | `#E56B7A` | `#C62E45` | **6.21:1** (dark) · **5.42:1** (light) |

### Proportion Rule (`~85 / 10 / 5`)
- **~85%** Neutral surfaces (`bg`, `surface`, `elevated`, `border`)
- **~10%** Typography and semantic draft indicators (`text`, `muted`, restrained `blue` / `red` team badges)
- **~5%** Primary accent (`Ember Signal` / `Ember Glow`) — never flood whole cards or pages with orange.

---

## 5. Approved Backgrounds & Optical Rules

- **Light surfaces (`#FFFFFF` / `#F7F7F8`):** Use `chercio-*-color.svg` (`#C93B10` + `#111113`) or `*-black.svg`.
- **Dark surfaces (`#0D0D0F` / `#111113` / `#141417`):** Use `chercio-*-color-dark.svg` (`#F25C2A` + `#F4F4F5`) or `*-white.svg`.
- **Browser tabs & app icons:** Always place the dark-mode two-tone mark inside the **Carbon Ink `#111113` rounded-square tile** (`rx = 56` on `256 × 256`, symbol scaled to `64%`) so it stays crisp on both light and dark operating systems.
- **Photography / busy backgrounds:** Use the monochrome white/black version over a calm region or inside the Carbon Ink app-icon container.
- **Single-color production (print/engraving/embroidery):** Use `variants/*-black.svg`, `*-white.svg`, or `*-mono-c93b10.svg`.

---

## 6. Typography

- **Logotype (`chercio`):** Custom outlined geometric lowercase `<path>` lettering matching the mark's circular counters, uniform stroke weight (`19` units), and `±2`-unit round-letter overshoot. Always use the SVG file; never re-set it in another font.
- **Desktop UI font:** Bundled `Arad` (registered in GPUI via `assets/fonts/arad/arad-regular.ttf`).
- **Web / Docs fallback stack:** `Inter, ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`.
- **Numbers / stats (KDA, rank, pick index):** Use clean, aligned weights (`MEDIUM`/`SEMIBOLD`) with restrained color contrast.

---

## 7. Creator Attribution — Alireza Nikzad · `nikzad.dev`

Chercio is an endorsed product created by **Alireza Nikzad** ([nikzad.dev](https://nikzad.dev)). Attribution uses his **authentic `nikzad.dev` split-diagonal "N" monogram** (`viewBox="0 0 256 256"`), which shares a natural **45°-diagonal split kinship** with Chercio's *Rift Split* **C** mark while staying distinct in color and placement.

### Authentic `nikzad.dev` Creator Mark Colors
| Mode | HEX | Source | Verified Contrast |
|---|---|---|---|
| **Light** (forest green) | `#36573E` | `https://nikzad.dev/brand-mark.svg` | **8.11:1** on `#FFFFFF` |
| **Dark** (soft sage) | `#B6D6AD` | `https://nikzad.dev/brand-mark-light.svg` | **12.21:1** on `#0D0D0F` |

### Placement Rules
- **Master assets:** `assets/brand/creator/nikzad-mark-{light,dark,black,white}.svg` (`theme.rs` token: `creator_mark`).
- **Desktop App — Settings → About colophon:**
  - Placed below a hairline divider at the bottom of Settings.
  - Shows an `18 px` `nikzad.dev` split-diagonal **N** mark (`#36573E` light / `#B6D6AD` dark) + `Created by Alireza Nikzad` + clickable `nikzad.dev ↗` link opening `https://nikzad.dev`.
- **Desktop App — Footer colophon:**
  - Quiet clickable creator badge beside the patch version (`16.24.1`): `14 px` `nikzad.dev` **N** mark + `Created by Alireza Nikzad` (`nikzad.dev` on compact widths).
- **Web / Docs / Releases:**
  - Footer line: `Chercio — Created by Alireza Nikzad · nikzad.dev`
  - Tagline pairing: `Calm League draft lab & player scout · by nikzad.dev`

---

## 8. Do's & Don'ts

**Do:**
- Keep at least `1x` clear space around every lockup.
- Use the `-dark` files on dark surfaces and standard color files on light surfaces.
- Use the small-size optical cut (`chercio-symbol-small*.svg`) or Obsidian tile favicons at `≤ 24 px`.
- Keep Ember Vermilion focused on key actions, active navigation, and the upper Rift arm.

**Don't:**
- Don't stretch, skew, rotate, or change the `45°` Rift cut angle.
- Don't add drop shadows, outer glows, bevels, strokes, or gradients.
- Don't swap the upper-right Ember arm with Blue/Red team colors — keep team colors strictly inside the draft board.
- Don't place the light-mode mark on dark backgrounds or the Chalk mark directly on white backgrounds without the `#111113` tile.
- Don't recreate the `chercio` wordmark by typing it in a different font.
- Don't claim trademark clearance solely from these design guidelines.

---

## 9. Maintainer & Master Files

- **Creator & Maintainer:** Alireza Nikzad — [https://nikzad.dev](https://nikzad.dev)
- **Master vector files:** `assets/brand/`
- **Desktop theme tokens:** `src/desktop/src/ui/theme.rs`
- **Desktop vector mark helper:** `src/desktop/src/ui/mod.rs` (`brand_mark`)
