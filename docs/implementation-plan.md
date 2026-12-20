# Chercio — implementation plan
Version 0.2 · 2026-12-20 · Internal product and engineering plan

Chercio is a lightweight, offline-first League draft practice companion for Persian-speaking players and anyone who wants an English UI. Design direction: the approved Draft Lab full/compact mockup. Start on macOS, ship Windows x64 first, validate on a weaker Windows PC, then consider macOS/Linux releases. This plan covers the first production release, operations, and gated expansion; it is not a claim that any of those releases have shipped.

## The decision today
- Use Rust 2024 and a Cargo workspace. Pin a tested Rust toolchain, a GPUI release or immutable revision, and Cargo.lock. Validate the same dependency set on macOS and Windows x64. Record SDK, GPU and driver versions for each host.
- Keep draft-core independent of graphics. The chercio desktop package uses GPUI for GPU rendering, focus and input. Route actions through a draft entity. Recompute rankings on the CPU only when inputs change. Keep validation, ranking and persistence out of render methods. Use local English and Persian catalogs with stable UI IDs, separate ranking reason codes and Arad for Persian.
- Python for the later off-client patch preparation pipeline, with DuckDB when aggregation warrants it. Client uses versioned compressed packs and local files. No cloud service, database daemon, ML inference, browser runtime, login, overlay, client integration or DNS service in the first vertical slice.
- Inspired by iTero’s draft feedback, not its visuals, proprietary model, data, copy, branding, or claimed win improvement. Public distribution requires Riot product registration/review as applicable.

## Priority and delivery gates
**P0:** release blocker for the phase. **P1:** required for public v1, may run in an approved parallel lane. **P2:** explicitly optional; never blocks the earlier phases. One card per branch, dependencies refer to task IDs. Do not start phase 4 paid work because the mockup looks ready. Ship offline proof first, then earn the right to add data and integration.

### Phase 1 — Foundation and offline vertical slice
| ID | Priority / depends on | Why and how | Definition of done |
|---|---|---|---|
| CH-101 | P0 / none | Create draft-core and chercio Cargo packages. Pin tools and dependencies, ignore target/, and open a GPUI window with a mixed Persian and English sample. Record SDK requirements and choose a repo license with the owner before public release. | A clean checkout runs core tests without GPUI. A Mac window renders a frame, accepts keyboard input and closes cleanly. Record GPU and any text shaping gaps. Track no secrets or generated build output. |
| CH-102 | P0 / 101 | Define draft types: blue/red stable side identity, 5 slots per side, candidates, bans, role and game context; a missing slot has no inferred identity. Seed authored/synthetic inputs only. | Typed contracts documented, test handles malformed, duplicate and banned picks, no fake match counts. |
| CH-103 | P0 / 102 | Ranked top 3 with stable IDs, deterministic ordering and transparent reasons. Render a neutral starter without pretending to know sparse matchups. | Same input gives same result; bans filter; relevant edits change the explanation; choice set can legitimately have fewer than 3 entries. |
| CH-104 | P0 / 102–103 | Build one GPUI board from the supplied concept with shared draft state across layouts, 5v5, up to three options, expanded top reason/risk, manual edit/clear/reset, full and compact layouts. Stub datasets clearly tagged. | Plays through a draft using mouse without League/account/network; results update immediately; no icon/text relies on color alone. |
| CH-105 | P0 / 104 | Add basic QA evidence: local build/test results, screenshots for full and compact, Git clean checkout, and exactly what remains unverified. | A Mac developer can reproduce the offline flow from README; Linux smoke ≠ Mac/Windows certification. |

### Phase 2 — Bilingual design, interaction and accessibility
| ID | Priority / depends on | Why and how | Definition of done |
|---|---|---|---|
| CH-201 | P0 / 104 | Freeze one visual system from the mockup: graphite backgrounds, muted teal focus, portrait chips, restrained motion, tokenized color/space/type. Design no data, invalid draft, stale pack and failure states. | Full and compact screenshots agree; no decorative blur, autoplay or always-on animation. |
| CH-202 | P0 / 104 | Bundle pinned upstream Arad and license, expose language toggle using local en/fa catalogs. Use owned Persian translations, not Arabic as fallback. Mirror reading flow where appropriate but preserve Blue/Red identity and numeric order. | Native reader approves Persian; mixed strings such as Samira (سمیرا) at 100/125/150% DPI, joins, caret, selection, copy, numbers and fallback verified on Mac and Windows. |
| CH-203 | P0 / 201–202 | Implement keyboard-first slot selection, champion search, clear/undo, focus indicators, accelerator hints; add screen reader names, contrast checks and reduced-motion behavior. | Keyboard-only route succeeds; no focus traps; screen reader labels and mirrored focus order checked; text survives resize. |
| CH-204 | P1 / 203 | Save minimal preferences and optional local comfort pool using a versioned settings adapter. Never require sign-in. | Last selection/locale recover; unknown/corrupt settings reset safely; user can clear local history/preferences. |
| CH-205 | P1 / 204 | Recruit a small group of players; test draft change, explanation comprehension and compact view in realistic short rounds. | Evidence logged; prioritize confusing interactions; never claim results without testing. |

### Phase 3 — Draft intelligence and patch pipeline
| ID | Priority / depends on | Why and how | Definition of done |
|---|---|---|---|
| CH-301 | P0 / 102 | Write Riot review submission materials, policy checklist, source/asset inventory and privacy boundary. Register before serving players as required; do not assume approval for any use case. | Owner has ready application and verifies product status, rules and eligible data use before public/API release. |
| CH-302 | P0 / 103 | Add evidence model: role, rank bracket only if known, patch, lane fit, ally synergy, composition gap, comfort, downside, sample count and confidence. Put rationale codes in engine output, localized copy in UI. | Fallback priority documented; missing data has no fabricated statistics; low coverage visibly weakens recommendation. |
| CH-303 | P1 / 301–302 | Design approved collection server-side: Match-V5 via regional routing as applicable, controlled sample plan, queue/patch filters, dedupe, exclude remakes/invalid roles and restrict custom matches. Data Dragon provides static IDs/assets, not matchup stats. | Provenance, rate limits, secret handling, data retention and cohort bias recorded; no public app-wide production key in builds, logs or prompts. |
| CH-304 | P1 / 303 | Aggregate in a batch job; version schema plus patch/region/source/counts, hash, enforce size limits; sign before public delivery. Use publish-by-pointer, atomic install and last-known-good rollback. | Pack contract and fixtures pass lint; tampered, corrupted, stale, incompatible or oversize data cannot take down drafting; offline launch still works. |
| CH-305 | P0 / 302 | Compare comfort-only and patch/role popularity or win-rate baselines with held-out, chronological samples. Evaluate actual partial drafts only when order is known; otherwise use explicitly synthetic partial fixtures. Avoid future-pick leakage or using today’s rank as historical rank. | Report per-coverage/subgroup notes, counts and reviewer feedback, not causal uplift or invented win chance; regression cases become fixtures. |
| CH-306 | P1 / 305 | Add explanatory UX: top 3 alternatives with concrete rank-change rationale, confidence, and current patch. Personal comfort list remains user-entered until a separate consent/access gate. | Rank is explainable and stable; no pressure to auto-pick; authored versus aggregate data clearly labeled. |

### Phase 4 — Distribution and Windows performance
| ID | Priority / depends on | Why and how | Definition of done |
|---|---|---|---|
| CH-401 | P0 / 105 | Add host-native Windows x64 and macOS CI (locked Cargo builds, rustfmt, Clippy, tests and GPUI smoke on graphics-capable hosts), pin toolchain/action versions and keep release secrets off untrusted branches. | Clean hosted runners produce repeatable artifacts; smoke fails on startup errors or first-frame timeout; no signing in fork/PR builds. |
| CH-402 | P0 / 203, 401 | Profile on actual older Windows iGPU/8 GB RAM class hardware with PresentMon + WPR/WPA. Compare same replay without Chercio, then open, minimized; warm up and repeat under same settings. Capture cold interactive time and total private working set. | Targets: <2 s cold interactive, <100 MB loaded private working set, no repeatable regression in p99 League frame time. Log config and data. A target is not a benchmark claim. |
| CH-403 | P0 / 402 | Remove overhead: scale thumbnails to display size; cache decoded assets; stop timers/media/animations when backgrounded; no polling; load patch updates outside draft. | Performance thresholds pass on reference low-end test; same draft functionality retained. |
| CH-404 | P1 / 401 | Create Windows packaging, test clean install/upgrade/uninstall on target OS and standard user, sign publisher artifacts after owner approval. Preserve settings or explicitly document removal. | Clean machine runs without SDK; signer/sha verification and rollback instructions captured. |
| CH-405 | P2 / 404 | Package macOS host-native (later notarize if distributing), then test one specified Linux baseline; publish support matrix. | Support only verified builds; don't claim cross-platform League hooks (or Linux game support) merely because desktop builds. |

### Phase 5 — Closed beta, then public v1
| ID | Priority / depends on | Why and how | Definition of done |
|---|---|---|---|
| CH-501 | P0 / 301, 404 | Review Riot policies, publisher disclaimer, asset permissions, GPUI and transitive dependency licenses, Arad OFL, privacy and test/release territory. V1 default: manual practice only; trusted signed download; no API keys/client modification. | Product approval/acknowledgement where applicable confirmed independently, owner signs off; no legal/availability assumption from targeting Iran. |
| CH-502 | P0 / 402, 501 | Closed beta with a handful of consenting players and common low-end systems. Offer explicit feedback diagnostics, scrub personal identifiers and do not upload match data by default. | No blocking issues across real Windows setups; Persian UX reviewed; testers can recover from bad data or failed update. |
| CH-503 | P0 / 502 | Freeze release scope, tag only approved build, verify installer on clean Windows, ship release notes, known issues, privacy, data freshness and rollback path. | Human approves publication; deployment has owner and recovery version; no public release while gates are red. |
| CH-504 | P1 / 503 | Operate patch updates: stage a new pack, evaluate fixture and aggregate drift, gate rollout, monitor feedback and roll back if stale/bad. | Updating does not interrupt a draft; previous good pack remains usable, error shown without forcing restart. |
| CH-505 | P1 / 503 | Measure product usefulness through opt-in feedback: understood pick reasons, usefulness of second choice, return rate if consented. | Do not optimize for claimed win lift without prospective evidence. Publish only honest aggregate claims. |

### Phase 6 — Optional expansion and Pro
| ID | Priority / depends on | Why and how | Definition of done |
|---|---|---|---|
| CH-601 | P2 / 503 | Improve local champion pool and scenario comparison first; gate extra depth/export or historical analysis as Pro only after demand and Riot monetization review. Keep core functionality free as required. | Clear paid value, support/refund plan, applicable Riot status and pricing approval; no pay-to-win promise. |
| CH-602 | P2 / 501, 503 | Explore official identity/match integration only if product value warrants it; consent, data retention/deletion, approved official API/RSO where required. Do not assume League Client API support or allowed live guidance. | Explicit approval verification; manual offline mode intact; no process reading, injection, hidden players, or auto actions. |
| CH-603 | P2 / 503 | Test opt-in Network Health separately: distinguish DNS resolve failures and timings from route latency, jitter and packet loss against an authorized endpoint. No machine settings changes. | Results show limits and communicate diagnostic confidence; no “stabilizes ping” claim. |
| CH-604 | P2 / 603 | Consider managed DNS only if diagnostics show a real need and partner/legal/privacy/eligibility review clears it. Treat public IP as neither identity nor subscription auth. Stop if there is no measured advantage. | Separate proof of value and cost/SLA abuse review; transparent fail-safe/rollback; no dependency injected into the main app. |
| CH-605 | P2 / 503 | Revisit Mac/Linux after Windows adoption; review distribution costs, UI fit, accessibility, localization and support coverage. | Stable Windows maintenance remains funded; owner approves support claims per platform. |

## Sources and release constraints
- Riot LoL developer policy, API and Data Dragon: https://developer.riotgames.com/docs/lol
- Riot key limits and portal: https://developer.riotgames.com/docs/portal
- Riot third-party policy: https://support.riotgames.com/en-us/riot/events/third-party-applications
- GPUI overview and examples — https://gpui.rs/
- GPUI API and crate metadata — https://docs.rs/gpui/
- Cargo workspaces — https://doc.rust-lang.org/cargo/reference/workspaces.html
- Arad exact source: https://github.com/MDarvishi5124/Arad
- PresentMon: https://github.com/GameTechDev/PresentMon
- Windows Performance Toolkit: https://learn.microsoft.com/en-us/windows-hardware/test/wpt/
- iTero reference: https://www.itero.gg/ — inspiration, not a dependency or data source.

Terms, SDK versions and platform behavior must be checked again before release. Treat production credential setup, signing, GitHub publishing, a Riot submission, and customer outreach as separate explicit actions.
