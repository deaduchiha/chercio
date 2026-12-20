# Chercio

Chercio is an offline Persian and English practice app for League of Legends drafts. Edit two five-player teams, choose your side and compare up to three suggestions. Each choice includes a reason and a risk. The practice pool is synthetic and provides no measured win probabilities.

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

Select a numbered slot, then choose a champion or Unknown. Escape cancels the picker. The side control changes whose team you are evaluating while Blue stays on the left. Select a recommendation to expand its reason and risk. Switch languages with the header button or Ctrl+Shift+L. Compact mode shares draft state with the full view.

## Smoke tests

The default smoke check waits for a frame, sends Tab and Enter to the language button, then exits. The optional preview feature adds GPUI scene capture. Screenshots are taken before the language switch.

```sh
cargo run --locked -p chercio -- --smoke-test
cargo run --locked -p chercio --features preview -- --smoke-test --preview-png target/full.png
cargo run --locked -p chercio --features preview -- --smoke-test --preview-fa --preview-compact --preview-png target/compact.png
```

## Distribution

The app license remains undecided. Review the selected GPUI revision and its dependencies before shipping. Arad Regular is embedded. Include its [license](assets/fonts/arad/ofl.txt) and [provenance](assets/fonts/arad/source.md) with distributions. Riot review and notices remain release gates. Chercio is independent of Riot Games and iTero.
