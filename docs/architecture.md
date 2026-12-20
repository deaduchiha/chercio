# Chercio architecture and repository layout

## Target design
The Rust 2024 Cargo workspace has two packages. The desktop binary `chercio` depends on the library `draft-core`. Only the desktop package depends on [GPUI](https://gpui.rs/). Pin a tested toolchain and GPUI release or immutable revision and commit Cargo.lock. Core tests should run without a display, network, filesystem or GPU.

### From a pick to a frame

1. A GPUI action identifies a slot by team and index. Mouse and keyboard dispatch the same command to the draft entity.
2. The entity asks the engine to validate the proposed change. On rejection keep the previous state and focus, and expose a localized error. On success recompute the shortlist once on the CPU.
3. Store the snapshot and ranked IDs together. Present role evidence and the class-coverage signal using localized messages. See [match data](match-data.md). Notify the affected view through `cx.notify()`.
4. The GPUI `Render` implementation reads state and builds elements. Keep ranking, disk access and network work out of rendering. Reuse the same entity across resize and locale changes. Preserve focus by slot identity.
5. For future pack loading, perform blocking work off the UI thread. Check the draft revision before applying results. Avoid continuous redraws when idle or minimized.

### Rendering risks

Verify the graphics device on each target. Capture initialization failures with an actionable diagnostic. Test missing Arad explicitly and surface a font error. Check Persian joins, bidirectional runs, caret position, selection and screen reader access on real hosts before committing to reusable input controls. See the [verification matrix](verification.md).

### Boundaries and lifecycle
1. Launch with the last verified local pack, falling back to a bundled patch role table with a visible source label. Startup must not block on a network call.
2. A human manually changes a slot, role or candidate set. Validate and build a snapshot. Rank only when inputs change. Keep unknown slots neutral; clamp/filter duplicate, picked, banned or invalid candidates. Engine output includes candidate ID, evidence coverage and fallback reason.
3. Localize display content independently of ranking reason IDs; preserve semantic teams, mirror reading direction, and test mixed-script player/champion labels and numeric controls. Compact mode is a layout of the same state, not another app.
4. The optional batch collector generates a local Match-V5 aggregate outside the desktop app. The desktop verifies and atomically activates it outside a draft. Keep a local prior pack and support offline use. Separate pack distribution from executable update/signing.
5. Measure resource use as a whole: app open, minimized and baseline on the same workload. Avoid resident timers, external analytics and login in the foundation. Strong performance means no repeatable impact on League, not just a fast UI animation.

## Workspace and future paths
| Path | Owns |
|---|---|
| src/draft-core/ | draft-core package with src/lib.rs, domain types, role ranking and test fixtures |
| src/desktop/ | chercio package with src/main.rs, application state, actions and resources |
| src/desktop/src/ui/ | GPUI views and reusable Rust components for slots, cards, focus and layout |
| assets/fonts/arad/ | Unmodified pinned desktop fonts, OFL and provenance |
| assets/champions/ | Future reviewed static assets; never use mockup portraits as distributable assets |
| translations/ | Future external catalogs. The built-in catalog currently lives in src/desktop/src/ui/strings.rs |
| src/draft-core/tests/ and src/desktop/tests/ | Engine integration tests and planned GPUI integration tests. Current command tests live in src/desktop/src/model.rs |
| tools/patch-pipeline/ | Future off-client data ingestion and validation, isolated from the desktop build |
| packaging/ | Future release installers, CI smoke and explicit signing interface |
| docs/ | Plan, handoffs, architecture decisions, references and later verification evidence |
| .github/workflows/ | Future CI/release owner only; never co-edit with unrelated task |
| target/ | Local outputs; never tracked |

Keep shared types stable within a phase. Extract modules because responsibilities grew, not because filenames could be imagined. The bootstrap may keep a single library module and GPUI window; split after tests demonstrate a second concern. No hard-coded absolute paths, hidden global state, random tests, or silent fallback to fabricated stats.

## Deferred production contracts
- Candidate input: snapshot version, team/picks/bans, requested role, patch, region, confidence and user-entered comfort preference. Ranking output: champion ID, ordered signals, downside, coverage class, input snapshot version for stale/UI safety.
- Pack: schema version, dataset version, game patch, covered regions/roles/cohorts, build time, provenance, counts, file size and hashes. Use a separately pinned verification key and atomic rollback before remote use. Document every mismatch/error state. No player IDs or API keys in a pack.
- Release: host-native signed Windows binaries once owner approves; ship a checked installer and checksum with rollback path. Mac/Linux packages are distinct support targets. Never claim Windows performance from a Mac build.
