# Chercio — Website & Riot Verification Specification

> **Hand-off brief for a web-building agent.**  
> Everything needed to design, build, deploy, and verify the official **Chercio** website (`chercio.nikzad.dev` or GitHub Pages) — including brand tokens, SVG assets, copy, dynamic GitHub Releases downloads, `/privacy`, `/compliance`, and `/riot.txt` verification for Riot Games Production API approval.

---

## 1. Agent Mission & Recommended Stack

Build a fast, lightweight, accessible, static marketing + download + Riot-compliance website for **Chercio**.

- **Creator:** Alireza Nikzad — [https://nikzad.dev](https://nikzad.dev)
- **Repository & Releases:** [https://github.com/deaduchiha/chercio](https://github.com/deaduchiha/chercio)
- **Recommended Hosting:** **Cloudflare Pages** (zero cost, global CDN, clean static `/riot.txt`, custom domain `https://chercio.nikzad.dev`).
  - *Alternative:* **GitHub Pages** (`https://deaduchiha.github.io/chercio`).
- **Recommended Stack:** Static HTML/CSS/JS or Astro / Vite + Tailwind / plain CSS. Zero backend, zero runtime database, zero trackers, zero cookies.
- **Core Goals:**
  1. Give players a crisp, trustworthy landing page to download Chercio for **macOS (Apple Silicon & Intel)** and **Windows (x64)**.
  2. Serve as the official **Product URL** for Riot Games Developer Portal review (Production API Key approval).
  3. Serve `/riot.txt` cleanly as plain text (`200 OK`, `text/plain`) with zero HTML or SPA rewrite interference.
  4. Provide clear `/privacy` and `/compliance` pages + Riot's mandatory Legal Jibber Jabber disclaimer.

---

## 2. Accurate Product Copy & Feature Breakdown

> **Important honesty rules:** Never claim win-rate uplift from observational stats, never promise auto-pick/auto-ban/auto-lock, never claim Riot endorsement, and never invent download counts or fake testimonials.

### Hero Copy
- **Name:** Chercio
- **Tagline (short):** Draft smarter. Stay offline-first.
- **Subtitle:** A lightweight native desktop companion for League of Legends drafting, team-aware builds & runes, and clean player lookup — built in Rust & GPUI.
- **Primary CTA:** Auto-detect OS (`Download for macOS (Apple Silicon)` / `Download for macOS (Intel)` / `Download for Windows (x64)`), linking directly to the latest GitHub Release asset.
- **Secondary CTA:** `All downloads & releases` → `#downloads` (or `https://github.com/deaduchiha/chercio/releases/latest`).
- **Trust Pills (compact, monochrome):** `Native Rust & GPUI` · `No account required` · `No overlays or auto-lock` · `Patch 16.24.1`

### Feature Cards (4 core pillars)

1. **Draft Lab (173 Champions)**
   - Offline-first 5v5 Blue vs. Red draft board with 10 ban slots, undo/reset, and instant keyboard search.
   - Real-time team composition analyzer (damage split AD/AP/Hybrid, frontline, engage, peel, hard CC, waveclear, early/mid/late curve, archetype detection, and gap warnings).
   - Smart filters: `Best fit`, `Safe blind`, `Need AP`, `Need engage`, `Tank shred`, and `My pool`.
   - Side-by-side champion comparison, comp-impact preview, gameplan summary, and ban advisor.

2. **Match Build & Runes Optimizer**
   - Both-teams-aware recommendations tailored to your exact champion, role, allies, and enemy threats.
   - Role-accurate starters (Jungle pets, Support World Atlas, lane starters), reactive boots, core items (1–2), early component alerts (anti-heal, QSS/Cleanse threats, armor/MR), situational slots (3–5), and swaps.
   - Includes skill order (`Lv 1–3` + max order), alternate playstyle variants for flex champs, summoner spells, full rune page + stat shards, and one-click `Copy build`.
   - Verified against Patch `16.24.1` item and rune catalogs.

3. **Player Lookup & Match History**
   - Search any Riot ID (`Name#TAG`) across **15 League platforms** (Europe & ME, Americas, Asia & Pacific).
   - Ranked Solo/Duo & Flex cards, role distribution, recent form, champion pool breakdown, and pinned Favorite players.
   - Click any match to expand a full **10-player scoreboard** with damage leaders, KDA, CS, vision, gold, and team objectives (towers, dragons, barons).
   - Connects directly to Draft Lab via **My pool**, with aggressive local disk + Cloudflare edge caching to stay fast and respect Riot rate limits.

4. **Always-On Read-Only League Client Sync**
   - Automatically connects whenever League of Legends opens — no setup toggle required.
   - Reads only the local Champ Select session (`GET /lol-champ-select/v1/session`) to mirror your side, role, picks, bans, and active build champion live.
   - **Strictly compliant:** Zero auto-pick, zero auto-ban, zero auto-lock, zero in-game overlays, and zero hidden lobby teammate/enemy scouting.

---

## 3. Brand & Design System (*Pure Monochrome Chrome + Signal Spark*)

Follow the approved **Rift Split (Concept B V2)** direction strictly. Keep the UI stark, calm, and high-contrast — **avoid generic purple/cyan/orange "AI slop" gradients**.

### Palette Tokens (WCAG 2.1 AA Verified `≥ 4.5:1`)

| Token | Dark Mode *(Default)* | Light Mode | Usage |
|---|---|---|---|
| `--bg` | `#09090B` | `#FFFFFF` | Page background (*Pitch Black* / *Pure White*) |
| `--surface` | `#111114` | `#F7F7F8` | Cards, nav pills, panels |
| `--surface-hover` | `#1C1C21` | `#EDEDF0` | Hover state on monochrome surfaces |
| `--elevated` | `#16161A` | `#FFFFFF` | Modals, popovers, header backdrop |
| `--border` | `#26262C` | `#E4E4E7` | Hairline 1px borders |
| `--divider` | `#1E1E24` | `#EDEDF0` | Section dividers |
| `--text` | `#FAFAFA` | `#09090B` | Primary text (19.06:1 dark / 19.90:1 light) |
| `--muted` | `#94949E` | `#64646E` | Secondary text (6.62:1 dark / 5.85:1 light) |
| `--accent-fill` | `#FAFAFA` | `#09090B` | Primary CTA button background |
| `--accent-hover` | `#E4E4E7` | `#27272A` | Primary CTA hover |
| `--accent-text` | `#09090B` | `#FFFFFF` | Primary CTA text |
| `--brand-spark` | `#FF4D2E` | `#D93016` | **Rare accent ONLY:** Rift Split upper arm & live status dot |
| `--blue` | `#6EA8FE` | `#2563EB` | Blue-team semantic accents only |
| `--red` | `#F0717E` | `#C92A42` | Red-team semantic accents only |
| `--creator-mark` | `#B6D6AD` | `#36573E` | Authentic `nikzad.dev` footer monogram |

### Design Rules
- Default to **Dark Mode (`#09090B`)** with a clean Light/Dark theme toggle respecting `prefers-color-scheme` and `localStorage`.
- **Keep `--brand-spark` rare:** Only use `#FF4D2E` / `#D93016` for the logo's upper-right diagonal arm and a single live/status dot. Primary buttons are pure white (on dark) or pure black (on light).
- **Typography:** `Inter, ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif` (optional `JetBrains Mono` / system monospace for SHA-256 checksums and Riot API route names).
- **Accessibility:** Semantic landmarks, skip-to-content link, visible focus rings, `aria-label` on icon buttons, full keyboard navigation, `prefers-reduced-motion` respected.

### Ready-to-Copy Brand Assets (`assets/brand/`)
Copy these into the website's `public/` directory:
- `assets/brand/web/favicon.svg`, `favicon.ico`, `favicon-16.png`, `favicon-32.png`, `favicon-48.png`
- `assets/brand/web/apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `maskable-512.png`, `site.webmanifest`
- `assets/brand/web/chercio-app-icon-256.png`, `chercio-app-icon-512.png`, `chercio-app-icon-1024.png` (good for social/OG image base)
- `assets/brand/chercio-horizontal-color-dark.svg` & `chercio-horizontal-color.svg`
- `assets/brand/chercio-stacked-color-dark.svg` & `chercio-stacked-color.svg`
- `assets/brand/creator/nikzad-mark-dark.svg` & `nikzad-mark-light.svg`

### Exact Inline SVGs

**Chercio Rift Split Symbol (Dark background):**
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="28" height="28" role="img" aria-label="Chercio">
  <path fill="#ff4d2e" d="M 57 39 L 72 24 H 184 L 232 72 V 94 H 180 L 162 76 H 94 Z"/>
  <path fill="#fafafa" d="M 39 57 L 76 94 V 162 L 94 180 H 162 L 180 162 H 232 V 184 L 184 232 H 72 L 24 184 V 72 Z"/>
</svg>
```

**Chercio Rift Split Symbol (Light background):**
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="28" height="28" role="img" aria-label="Chercio">
  <path fill="#d93016" d="M 57 39 L 72 24 H 184 L 232 72 V 94 H 180 L 162 76 H 94 Z"/>
  <path fill="#09090b" d="M 39 57 L 76 94 V 162 L 94 180 H 162 L 180 162 H 232 V 184 L 184 232 H 72 L 24 184 V 72 Z"/>
</svg>
```

**Creator Mark — Authentic `nikzad.dev` Split-Diagonal "N" (Dark `#b6d6ad` / Light `#36573e`):**
```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="18" height="18" role="img" aria-label="Alireza Nikzad">
  <path fill="#b6d6ad" d="M 44 202 V 54 H 77 L 119 96 L 96 119 L 76 99 V 202 Z"/>
  <path fill="#b6d6ad" d="M 114 137 L 137 114 L 180 157 V 54 H 212 V 202 H 179 Z"/>
</svg>
```

---

## 4. Page Architecture & Wireframe Spec

### `/` — Home & Downloads
1. **Top Nav (sticky, hairline bottom border):**
   - Left: Rift Split symbol + `Chercio` wordmark
   - Center/Right: `Features`, `Downloads`, `Fair Play`, `Privacy`, `GitHub ↗`, Theme toggle (Light/Dark)
2. **Hero:**
   - Status pill with `#FF4D2E` dot: `Patch 16.24.1 · Open Source Desktop App`
   - H1: `Draft smarter. Stay offline-first.`
   - Subcopy + OS-detected primary download button + secondary `View Releases` button
   - Framed desktop app mockup / screenshot gallery (Draft Lab + Build Optimizer + Player Lookup, dark/light toggleable)
3. **4-Pillar Feature Grid (`#features`):**
   - Draft Lab · Match Build & Runes Optimizer · Player Lookup & Match History · Read-Only LCU Sync
4. **How It Works & Trust Strip:**
   - 3 concise columns: `1. Offline-First Engine` · `2. Private Proxy Architecture` · `3. Riot Policy Aligned`
5. **Download Matrix (`#downloads`):**
   - Dynamically populated from GitHub Releases API (see Section 5):
     - **macOS (Apple Silicon — M1/M2/M3/M4):** `Chercio-<ver>-macos-arm64.dmg` (macOS 13+)
     - **macOS (Intel):** `Chercio-<ver>-macos-x64.dmg` (macOS 13+)
     - **Windows (x64 Installer):** `Chercio-<ver>-windows-x64-setup.exe` (Windows 10/11)
     - **Windows (x64 Portable):** `Chercio-<ver>-windows-x64.zip` (No install required)
     - **Verification:** `SHA256SUMS.txt` link
6. **FAQ (accordion using native `<details>`/`<summary>`):**
   - *Does Chercio auto-pick, auto-ban, or use overlays?* → No. Strictly manual/read-only.
   - *Is my Riot account login required?* → No. Draft Lab works completely offline with zero login.
   - *Why does macOS Gatekeeper / Windows SmartScreen warn on first launch?* → Builds are currently unsigned open-source binaries. Include concise steps:
     - macOS: Right-click `Chercio.app` → **Open** (or `xattr -cr /Applications/Chercio.app`).
     - Windows: Click **More info** → **Run anyway**.
   - *How do I verify my download?* → Compare `shasum -a 256` (macOS) or `Get-FileHash` (PowerShell) against `SHA256SUMS.txt`.
   - *Can Chercio reveal hidden teammates in Ranked Champ Select?* → Never. The optional LCU sync ignores all player identity fields.
7. **Footer:**
   - Left: `nikzad.dev` N monogram + `Created by Alireza Nikzad` (`https://nikzad.dev`)
   - Links: `GitHub`, `Privacy`, `Compliance`, `riot.txt`
   - Bottom legal block: Exact Riot Games disclaimer (see Section 6).

### `/privacy` — Privacy Policy (ready-to-use copy)
Cover these accurate facts:
- **No user accounts, tracking, ads, or analytics cookies** on the website or desktop app.
- **Local storage only on user's device (`~/.chercio/`):** App preferences (theme, default server, optional proxy URL), favorite player IDs, champion pool keys, and cached match/icon files.
- **Optional Riot API Proxy:** When Player Lookup or Meta Build Sync is used, requests go through the user-configured Cloudflare Worker proxy. The desktop app never ships a Riot API key.
- **Read-Only League Client (LCU) Sync:** Automatically watches locally for League of Legends when open and connects only to `127.0.0.1` (`GET /lol-champ-select/v1/session`) in memory; never reads or stores summoner names, PUUIDs, Riot IDs, chat logs, or lockfile passwords; never transmits LCU data to any external server.
- **Contact:** Alireza Nikzad — `https://nikzad.dev`

### `/compliance` — Riot Games API & Fair Play Compliance (ready-to-use copy)
- Explicitly list every Riot API used (`ACCOUNT-V1`, `SUMMONER-V4`, `LEAGUE-V4`, `MATCH-V5`) and Data Dragon static assets.
- Explicitly list what Chercio **never** does: no client hooks/memory injection, no overlays, no automated picks/bans/locks, no hidden lobby scouting, no MMR/win-rate uplift claims, no monetization/gambling/betting.
- Explain caching strategy: immutable match caching (disk + edge), 6-hour shared meta-builds cache, local icon caching.
- Include Riot's mandatory Legal Jibber Jabber disclaimer.

---

## 5. GitHub Releases Dynamic Download Wiring

Fetch the latest published release client-side with a clean static fallback so the page always works even if GitHub's anonymous API rate limit (`60 req/hr`) is hit.

- **Repo:** `deaduchiha/chercio`
- **API URL:** `https://api.github.com/repos/deaduchiha/chercio/releases/latest`
- **Fallback Releases Page:** `https://github.com/deaduchiha/chercio/releases/latest`

### Asset Naming Contract (matches `.github/workflows/release.yml`)
| Platform Target | Filename Pattern |
|---|---|
| macOS Apple Silicon (`.dmg`) | `Chercio-<version>-macos-arm64.dmg` |
| macOS Apple Silicon (`.zip`) | `Chercio-<version>-macos-arm64.zip` |
| macOS Intel (`.dmg`) | `Chercio-<version>-macos-x64.dmg` |
| macOS Intel (`.zip`) | `Chercio-<version>-macos-x64.zip` |
| Windows x64 Installer | `Chercio-<version>-windows-x64-setup.exe` |
| Windows x64 Portable | `Chercio-<version>-windows-x64.zip` |
| Checksums | `SHA256SUMS.txt` |

### Minimal JS Matching Snippet
```js
const FALLBACK_URL = "https://github.com/deaduchiha/chercio/releases/latest";

async function loadLatestRelease() {
  try {
    const res = await fetch("https://api.github.com/repos/deaduchiha/chercio/releases/latest", {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) return null;
    const data = await res.json();
    const assets = Array.isArray(data.assets) ? data.assets : [];
    const find = (re) => assets.find((a) => re.test(a.name))?.browser_download_url ?? FALLBACK_URL;
    return {
      version: data.tag_name ?? "latest",
      publishedAt: data.published_at ?? null,
      macosArm64Dmg: find(/-macos-arm64\.dmg$/i),
      macosArm64Zip: find(/-macos-arm64\.zip$/i),
      macosX64Dmg: find(/-macos-x64\.dmg$/i),
      macosX64Zip: find(/-macos-x64\.zip$/i),
      windowsSetup: find(/-windows-x64-setup\.exe$/i),
      windowsZip: find(/-windows-x64\.zip$/i),
      checksums: find(/^SHA256SUMS\.txt$/i),
    };
  } catch {
    return null;
  }
}
```

### OS Auto-Detection Logic (Hero Button)
- Check `navigator.userAgentData?.platform` / `navigator.userAgent`.
- On Windows → default primary button to `windowsSetup` (`Download for Windows (x64)`).
- On macOS → check `navigator.userAgentData?.getHighEntropyValues(["architecture"])` (or WebGL renderer heuristic if available) to pick `macosArm64Dmg` vs `macosX64Dmg`; show a small switch link for the other Mac chip right beneath.
- On Linux or unknown → link to `#downloads`.

---

## 6. Riot Games `/riot.txt` Verification & Production API Checklist

### `/riot.txt` File Requirement
When you register a **Production** (or verified) app in the [Riot Developer Portal](https://developer.riotgames.com/), Riot generates a unique verification UUID token (example format: `a1b2c3d4-e5f6-7890-abcd-ef1234567890`).

1. Place **only that exact token string** in `public/riot.txt` (UTF-8, no HTML tags, no extra spaces, optional trailing newline).
2. Verify it is served at **`https://<your-domain>/riot.txt`** with:
   - HTTP status **`200 OK`**
   - `Content-Type: text/plain; charset=utf-8`
   - **Zero** SPA fallback rewrites returning `index.html` for `/riot.txt`!
   - *Cloudflare Pages note:* Static files in `public/` take priority over `_redirects`. Still verify with `curl -i https://<your-domain>/riot.txt` after deploying.
3. Also add a `public/_headers` file on Cloudflare Pages if helpful:
   ```text
   /riot.txt
     Content-Type: text/plain; charset=utf-8
     Cache-Control: public, max-age=300
   ```

### Mandatory Riot Games Legal Jibber Jabber (Footer & `/compliance`)
Display this exact notice verbatim:
> Chercio isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.

### Riot Developer Portal Submission Checklist
- [ ] Website live over HTTPS (e.g. `https://chercio.nikzad.dev`)
- [ ] `https://<your-domain>/riot.txt` returns `200 OK` with exact portal token
- [ ] First public GitHub Release tagged (`v0.1.0`) so macOS & Windows downloads work
- [ ] `/privacy`, `/compliance`, and Riot Legal Jibber Jabber visible
- [ ] **Product Name:** `Chercio`
- [ ] **Product URL:** `https://chercio.nikzad.dev`
- [ ] **Product Game Focus:** `League of Legends`
- [ ] **Are you organizing tournaments?:** `No`
- [ ] **Product Description:** *(paste below)*

```text
Chercio is a lightweight, offline-first League of Legends desktop draft companion and player lookup application built in Rust for personal match review and champion select preparation.

How the Riot API is used:
All Riot API requests are routed exclusively through a private server-side Cloudflare Worker proxy (the API key is never shipped in the desktop binary) with aggressive edge and local caching to minimize API calls and respect rate limits.

1. Player Lookup & Match History: Users manually search a Riot ID (Name#TAG) and server to inspect ranked Solo/Duo and Flex standings, recent match history (with expandable 10-player damage/KDA/CS/objective breakdowns), role distribution, and personal champion pools that can optionally filter the Draft Lab's "My Pool" view.
2. Aggregate Meta Build Reference: Periodically samples recent high-elo Ranked Solo matches (cached for 6 hours at the edge, filtering out remakes) to refresh common core item builds per champion and role.
3. Static Assets: Champion, item, rune, and profile icons are fetched from Data Dragon and cached locally.

APIs used:
- ACCOUNT-V1 (resolve Riot ID to PUUID)
- SUMMONER-V4 (summoner level and profile icon)
- LEAGUE-V4 (ranked entries by PUUID and Challenger league list for aggregate core build sampling)
- MATCH-V5 (match ID lists and match details, cached immutably after completion)

Policy & Safety Compliance:
- Strictly non-automated: no auto-pick, auto-ban, auto-lock, or in-game overlays.
- Optional local LCU integration is strictly read-only on /lol-champ-select/v1/session (champion picks/bans/roles only) and never reveals or looks up anonymized lobby teammates or opponents.
- No monetization, gambling, or win-rate boosting claims.
```

---

## 7. Copy-Paste Prompt for the Website Agent

Give this prompt plus `docs/website-brief.md` and the `assets/brand/` folder to another agent:

```text
Build the official static website for Chercio following `docs/website-brief.md` strictly.

Requirements:
- Deploy-ready for Cloudflare Pages (include `public/riot.txt` placeholder with a clear comment/README note to replace with the Riot Developer Portal token, plus `public/_headers` serving `/riot.txt` as `text/plain; charset=utf-8`).
- Copy and use the brand assets from `assets/brand/` (`web/`, `creator/`, and SVG symbols).
- Follow the exact Pure Monochrome Chrome + Signal Spark design system (dark `#09090B` default + light `#FFFFFF` toggle). Keep `#FF4D2E`/`#D93016` strictly limited to the Rift Split logo arm and status dot — no flashy gradients or AI-slop styling.
- Build `/`, `/privacy`, and `/compliance` with full keyboard accessibility, WCAG AA contrast, responsive layout, OS-detecting download CTA, dynamic GitHub Releases wiring for `deaduchiha/chercio` (with graceful fallback), FAQ (including unsigned macOS/Windows first-launch notes), the exact Riot Games Legal Jibber Jabber disclaimer, and `Created by Alireza Nikzad · nikzad.dev` attribution using the authentic `nikzad-mark` SVG.
- Do not fabricate win-rate claims, download counts, or user testimonials.
```
