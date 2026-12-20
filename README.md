# Chercio

Chercio is an offline Persian and English practice app for League of Legends drafts. Edit two five-player teams, choose your side and compare up to three suggestions. The patch 16.24.1 roster includes 173 champions and five positions. Suggestions combine observed role popularity with a team composition rule. Percentages describe play rates, never predicted wins.

**Chercio uses Rust with [GPUI](https://gpui.rs/) for GPU rendering.** Rust ranks candidates on the CPU when a pick changes. GPUI draws the board, manages input and presents the same draft in full and compact layouts. Practice requires no account, game client or network access.

## Current status

The Rust workspace contains the draft-core library and the chercio desktop binary. The app supports ten manual picks, duplicate rejection, team switching, reset, clear, and expandable recommendations in two layouts. The [approved concept](docs/reference/draft-lab-desktop-concepts.png) guides the design. [Full English](docs/verification/macos-full-en.png) and [compact Persian](docs/verification/macos-compact-fa.png) screenshots and test results are recorded in [verification](docs/verification.md).

## Development

Start with the [implementation plan](docs/implementation-plan.md), [Rust and GPUI architecture](docs/architecture.md), [agent handoffs](docs/agent-handoffs.md) and [repository instructions](AGENTS.md). Use the [verification matrix](docs/verification.md) to record results.

Use rustup to select the Rust 1.100.1 toolchain pinned in `rust-toolchain.toml`. The workspace requires Rust 1.100 or newer. When Homebrew and rustup coexist, put rustup first in the current terminal before running Cargo.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
rustc -V
cargo -V
```

The project tracks tested stable releases. The toolchain pin and Cargo.lock make builds repeatable without promising upstream long-term support. Review stable updates together with the lockfile and run the checks below before adopting them.

On macOS use Xcode. GPUI 0.3.0 compiles Metal shaders at runtime. Windows x64 with the Rust MSVC target and Windows SDK remains unverified. The first build needs registry access unless dependencies are already cached.

```sh
cargo test --locked -p draft-core
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked -p chercio
```

## Practice

Select Top, Jungle, Mid, Bot or Support above the recommendations. To edit a slot manually click it or press 1–5 for the active side. Type an English or Persian name to filter the picker, use Backspace to edit and Prev/Next to browse. The picker marks occupied champions and lets you remove a pick. Escape cancels. Switch sides to evaluate the other team. Blue stays on the left in the full view and at the top in compact mode.

Expand a suggestion and choose **Add pick** for an empty position or **Replace** to change its occupant. The example draft is illustrative. Undo reverses draft edits, including clear and reset, for up to 32 changes. Use Cmd+Z or Ctrl+Z. Switch language with Ctrl+Shift+L. Set `CHERCIO_REDUCED_MOTION=1` to skip the brief reveal animation.

## Where suggestions come from

The app embeds [Riot Data Dragon](https://developer.riotgames.com/docs/lol#data-dragon) artwork, names, IDs and classes plus a [patch-matched role table](docs/match-data.md) mirrored by CommunityDragon. These are available immediately. The role table is a historical snapshot with no published sample size. An optional Match-V5 collector can supplement it with observed picks from your authorized sample. The footer shows which data source is active. No API credentials, player lookup or network access are needed to run Draft Lab.

See [data sources, ranking rules, caching and Match-V5 setup](docs/match-data.md).

## Smoke tests

The default smoke check waits for a frame, switches languages with Tab and Enter, opens slot 5 and closes the picker with Escape. The optional preview feature adds GPUI scene capture. Screenshots are taken before the language switch.

```sh
cargo run --locked -p chercio -- --smoke-test
cargo run --locked -p chercio --features preview -- --smoke-test --preview-png target/full.png
cargo run --locked -p chercio --features preview -- --smoke-test --preview-fa --preview-compact --preview-png target/compact.png
```

## Distribution

The app license remains undecided. Review the selected GPUI revision and its dependencies before shipping. Arad Regular is embedded. Include its [license](assets/fonts/arad/ofl.txt) and [provenance](assets/fonts/arad/source.md) with distributions. Riot review and notices remain release gates. Chercio is independent of Riot Games and iTero.
