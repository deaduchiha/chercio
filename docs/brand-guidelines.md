# Chercio — Brand Guidelines

> **Version 3.0 · Approved direction: Rift Split (Concept B V2) · Pure Monochrome Chrome + Signal Spark**  
> Created by **Alireza Nikzad** ([nikzad.dev](https://nikzad.dev))

---

## 1. Brand Overview

**Chercio** is a lightweight, native Rust/GPUI desktop companion for League of Legends drafting and live player lookup. Its visual system uses **Pure Monochrome Chrome** — stark `#09090B` pitch surfaces in dark mode, pure `#FFFFFF` in light mode, and crisp black/white interactive controls — with **one sharp red-orange Signal Spark** reserved strictly for the *Rift Split* logo arm and live status indicator.

- **Character:** Precise · Stark · Timeless · Calm · Modern
- **What we avoid:** Dusty/muted gradients, neon esports cyan/purple, rainbow UI chrome, and overly colorful buttons competing with champion portraits.
- **Hierarchy rule:** Because League champion splash portraits and Blue/Red team markers already carry rich color, keeping the entire application chrome pure black and white makes every portrait and action pop cleanly.

---

## 2. The Logo — *Rift Split*

**Idea:** A chamfered octagonal letter **C** sliced cleanly along the **45° Summoner's Rift diagonal**. The upper-right Signal Spark arm and lower-left monochrome body stay razor-sharp from `16 px` favicons to retina desktop headers.

### Geometric Specification (`viewBox="0 0 256 256"`)
| Parameter | Standard Master | Small-Size Cut (`≤ 24 px`) |
|---|---|---|
| Outer bounds | `x ∈ [24, 232]`, `y ∈ [24, 232]` (`208 × 208`) | `x ∈ [24, 232]`, `y ∈ [24, 232]` |
| Uniform wall width | `52` units | `52` units |
| Outer 45° bevel | `48` units | `48` units |
| Rift diagonal channel | `y = x ± 18` (`25.46` units perpendicular) | `y = x ± 21` (`29.70` units perpendicular) |
| Right mouth opening | `y ∈ [94, 162]` (`68` units) | `y ∈ [94, 162]` (`68` units) |

Every master SVG uses pure vector `<path>` geometry (zero `<text>`, zero `<filter>`, zero strokes) and scored **100/100** on `svg_audit.py`.

### Master File Inventory (`assets/brand/`)
| File | Purpose |
|---|---|
| `chercio-symbol-color.svg` | Two-tone symbol for light backgrounds (`#D93016` + `#09090B`) |
| `chercio-symbol-color-dark.svg` | Two-tone symbol for dark backgrounds (`#FF4D2E` + `#FAFAFA`) |
| `chercio-symbol-small.svg` | Optical small-size cut (`≤ 24 px`) for light backgrounds |
| `chercio-symbol-small-dark.svg` | Optical small-size cut (`≤ 24 px`) for dark backgrounds |
| `chercio-horizontal-color.svg` | Primary horizontal lockup (`843 × 256`) for light backgrounds |
| `chercio-horizontal-color-dark.svg` | Primary horizontal lockup for dark backgrounds |
| `chercio-stacked-color.svg` | Stacked lockup (`560 × 400`) for splash screens, docs, and square frames |
| `chercio-stacked-color-dark.svg` | Stacked lockup for dark backgrounds |
| `chercio-wordmark-black.svg` | Outlined lowercase `chercio` wordmark (`#09090B`) |
| `chercio-wordmark-white.svg` | Outlined lowercase `chercio` wordmark (`#FAFAFA`) |
| `variants/` | One-color `black`, `white`, `mono-d93016`, `square`, `favicon` SVGs + `64/256/512/1024 px` PNGs |
| `web/` | Pitch Black app icon (`chercio-app-icon.svg` + PNGs), `favicon.svg`, `favicon.ico`, `favicon-16/32/48.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `maskable-512.png`, `site.webmanifest`, `head-snippet.html` |
| `creator/` | Authentic **Alireza Nikzad** (`nikzad.dev`) split-diagonal **N** mark (`nikzad-mark-light.svg`, `nikzad-mark-dark.svg`, `nikzad-mark-black.svg`, `nikzad-mark-white.svg`) |

---

## 3. Clear Space & Minimum Size

### Clear Space
Keep at least **`1x`** clear space on all four sides (`1x` = wall width `w`, `25%` of symbol height).

### Minimum Sizes
| Version | Screen | Print | Notes |
|---|---|---|---|
| Symbol (`Rift Split`) | `16 px` | `6 mm` | Use `chercio-symbol-small*.svg` or `web/favicon*` at `≤ 24 px` |
| Horizontal lockup | `96 px` wide | `25 mm` wide | Switch to symbol-only below `96 px` |
| Stacked lockup | `64 px` wide | `18 mm` wide | Best on square cards, README banners, and social covers |
| Wordmark-only | `72 px` wide | `20 mm` wide | Never re-type using a system font |

---

## 4. Color System — *Pure Monochrome Chrome + Signal Spark*

Every foreground/background pair passes **WCAG 2.1 AA (`≥ 4.5:1`)**, enforced by unit tests in `src/desktop/src/ui/theme.rs` (36 checked pairs).

### Brand Palette
| Name | HEX | RGB | CMYK (approx.) | Pantone (approx.) | Role |
|---|---|---|---|---|---|
| **Signal Spark (Dark)** | `#FF4D2E` | `255, 77, 46` | `0, 70, 82, 0` | `172 C` | Rift Split logo arm & status dot on dark surfaces |
| **Signal Spark (Light)** | `#D93016` | `217, 48, 22` | `0, 78, 90, 15` | `1795 C` | Rift Split logo arm & status dot on light surfaces |
| **Pitch Black** | `#09090B` | `9, 9, 11` | `18, 18, 0, 96` | `Black 6 C` | Dark bg, light text/buttons, app-icon tile |
| **Chalk White** | `#FAFAFA` | `250, 250, 250` | `0, 0, 0, 2` | `Cool Gray 1 C` | Dark text, dark primary CTA buttons, dark logo body |
| **Pure White** | `#FFFFFF` | `255, 255, 255` | `0, 0, 0, 0` | `White` | Light bg & text on black CTA buttons |

*(Pantone equivalents are visual approximations — verify against a physical swatch guide before print production.)*

### UI Theme Tokens (`src/desktop/src/ui/theme.rs`)
| Token | Dark Mode (*Pitch*) | Light Mode (*Pure White*) | Verified Contrast |
|---|---|---|---|
| `bg` | `#09090B` | `#FFFFFF` | — |
| `surface` | `#111114` | `#F7F7F8` | — |
| `surface_hover` | `#1C1C21` | `#EDEDF0` | — |
| `elevated` | `#16161A` | `#FFFFFF` | — |
| `border` | `#26262C` | `#E4E4E7` | — |
| `divider` | `#1E1E24` | `#EDEDF0` | — |
| `text` | `#FAFAFA` | `#09090B` | **19.06:1** (dark) · **19.90:1** (light) |
| `muted` | `#94949E` | `#64646E` | **6.62:1** (dark) · **5.85:1** (light) |
| `accent` | `#FAFAFA` | `#09090B` | **19.06:1** (dark) · **19.90:1** (light) |
| `accent_fill` | `#FAFAFA` | `#09090B` | `accent_text`: **19.06:1** (dark) · **19.90:1** (light) |
| `accent_hover` | `#E4E4E7` | `#27272A` | `accent_text`: **15.68:1** (dark) · **14.89:1** (light) |
| `accent_soft` | `#1E1E24` | `#F0F0F3` | `accent`: **15.89:1** (dark) · **17.49:1** (light) |
| `accent_border` | `#3F3F46` | `#D4D4D8` | — |
| `brand_spark` | `#FF4D2E` | `#D93016` | **6.02:1** (dark) · **4.79:1** (light) |
| `blue` *(Blue team)* | `#6EA8FE` | `#2563EB` | **8.24:1** (dark) · **5.17:1** (light) |
| `red` *(Red team)* | `#F0717E` | `#C92A42` | **6.98:1** (dark) · **5.39:1** (light) |
| `creator_mark` | `#B6D6AD` | `#36573E` | **12.52:1** (dark) · **8.11:1** (light) |

---

## 5. Approved Backgrounds & Optical Rules

- **Light surfaces (`#FFFFFF` / `#F7F7F8`):** Use `chercio-*-color.svg` (`#D93016` + `#09090B`) or `*-black.svg`.
- **Dark surfaces (`#09090B` / `#111114` / `#16161A`):** Use `chercio-*-color-dark.svg` (`#FF4D2E` + `#FAFAFA`) or `*-white.svg`.
- **Browser tabs & app icons:** Place the dark-mode mark inside the **Pitch Black `#09090B` rounded-square tile** (`rx = 56` on `256 × 256`, symbol scaled to `64%`).
- **Single-color production:** Use `variants/*-black.svg`, `*-white.svg`, or `*-mono-d93016.svg`.

---

## 6. Typography

- **Logotype (`chercio`):** Custom outlined geometric lowercase `<path>` lettering. Always use the SVG file; never re-set it in another font.
- **Desktop UI font:** Bundled `Arad` (registered in GPUI via `assets/fonts/arad/arad-regular.ttf`).
- **Web / Docs fallback stack:** `Inter, ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`.

---

## 7. Creator Attribution — Alireza Nikzad · `nikzad.dev`

Chercio is created by **Alireza Nikzad** ([nikzad.dev](https://nikzad.dev)). Attribution uses his **authentic `nikzad.dev` split-diagonal "N" monogram** (`viewBox="0 0 256 256"`), preserving its authentic brand colors (`#36573E` light / `#B6D6AD` dark) inside **Settings → About** and the **footer colophon**.

- **Master assets:** `assets/brand/creator/nikzad-mark-{light,dark,black,white}.svg` (`theme.rs` token: `creator_mark`).
- **Contrast:** `#36573E` on `#FFFFFF` = **8.11:1**; `#B6D6AD` on `#09090B` = **12.52:1**.

---

## 8. Do's & Don'ts

**Do:** Keep `brand_spark` rare (logo arm + status dot only), keep primary buttons pure black/white, maintain `1x` clear space, and pair Blue/Red team colors with `B`/`R` shape cues.  
**Don't:** Flood cards or buttons with orange/red, alter the `45°` Rift cut angle, add shadows/gradients/strokes to the logo, or claim trademark clearance solely from these guidelines.

---

## 9. Maintainer & Master Files

- **Creator & Maintainer:** Alireza Nikzad — [https://nikzad.dev](https://nikzad.dev)
- **Master vector files:** `assets/brand/`
- **Desktop theme tokens:** `src/desktop/src/ui/theme.rs`
- **Desktop vector helpers:** `src/desktop/src/ui/mod.rs` (`brand_mark`, `nikzad_mark`, `settings_icon`)
