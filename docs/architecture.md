# Chercio architecture and repository layout

## Target design
The C++ engine consumes a value-type draft snapshot and a patch-data view, and emits ranked recommendations with stable IDs and reason codes. It knows nothing about Qt, visual strings, files, API keys or the OS. The Qt desktop controller owns draft state, user commands, localized reason presentation and pack readiness. QML handles interaction, layout, focus, palette, and concise explanations; it does not implement ranking.

### Boundaries and lifecycle
1. Launch with the last verified local pack, falling back to a bundled offline practice fixture with a visible demo/stale state. Startup must not block on a network call.
2. A human manually changes a slot, role or candidate set. Validate and build a snapshot. Rank only when inputs change. Keep unknown slots neutral; clamp/filter duplicate, picked, banned or invalid candidates. Engine output includes candidate ID, evidence coverage and fallback reason.
3. Localize display content independently of ranking reason IDs; preserve semantic teams, mirror reading direction, and test mixed-script player/champion labels and numeric controls. Compact mode is a layout of the same state, not another app.
4. In a future backend, generate a static data pack off-client from approved sources. The desktop verifies and atomically activates it outside a draft. Keep a local prior pack and support offline use. Separate pack distribution from executable update/signing.
5. Measure resource use as a whole: app open, minimized and baseline on the same workload. Avoid resident timers, external analytics and login in the foundation. Strong performance means no repeatable impact on League, not just a fast UI animation.

## Suggested paths
| Path | Owns |
|---|---|
| src/draft-core/ | Pure C++20 draft state, fixtures and recommendation engine |
| src/desktop/ | Qt app entry point and adapter, resources, future persistence |
| src/desktop/qml/ | Main.qml first; split into DraftBoard.qml, ChampionSlot.qml, RecommendationCard.qml when repeated |
| assets/fonts/arad/ | Unmodified pinned desktop fonts, OFL and provenance |
| assets/champions/ | Future reviewed static assets; never use mockup portraits as distributable assets |
| translations/ | Future en and fa translation catalogs with stable IDs |
| tests/ | Engine tests, deterministic fixtures; future Qt/QML and integration checks |
| tools/patch-pipeline/ | Future off-client data ingestion and validation, isolated from the desktop build |
| packaging/ | Future release installers, CI smoke and explicit signing interface |
| docs/ | Plan, handoffs, architecture decisions, references and later verification evidence |
| .github/workflows/ | Future CI/release owner only; never co-edit with unrelated task |
| build/ | Local outputs; never tracked |

Keep shared types stable within a phase. Extract modules because responsibilities grew, not because filenames could be imagined. The bootstrap may keep a single core header and QML window; split after tests demonstrate a second concern. No hard-coded absolute paths, hidden global state, random tests, or silent fallback to fabricated stats.

## Deferred production contracts
- Candidate input: snapshot version, team/picks/bans, requested role, patch, region, confidence and user-entered comfort preference. Ranking output: champion ID, ordered signals, downside, coverage class, input snapshot version for stale/UI safety.
- Pack: schema version, dataset version, game patch, covered regions/roles/cohorts, build time, provenance, counts, file size and hashes. Use a separately pinned verification key and atomic rollback before remote use. Document every mismatch/error state. No player IDs or API keys in a pack.
- Release: host-native signed Windows binaries once owner approves; ship a checked installer and checksum with rollback path. Mac/Linux packages are distinct support targets. Never claim Windows performance from a Mac build.
