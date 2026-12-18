# Chercio

A lightweight Persian/English desktop practice companion for League drafts. Draft Lab is the first workflow: edit a simulated draft and compare up to three champion choices with a reason and a tradeoff.

**Current milestone:** Phase 1 starter, not a production build. It uses an authored synthetic ADC practice pool; it is not a predictor of game outcomes. The supplied design board is a visual target, not a screenshot of this starter. The real app has no live League integration, login, overlay or network calls. Artwork and polished components, formal translation catalogs, real data and signed packages are later tasks. No app license is selected yet; bundled Arad has its own included OFL terms.

## Start here
1. Read [Implementation plan](docs/implementation-plan.md) for priority, task dependencies, exact outcomes and release gates.
2. Read [Architecture](docs/architecture.md) for module boundaries and naming rules.
3. Use [Agent handoffs](docs/agent-handoffs.md) and [AGENTS.md](AGENTS.md) for Codex, Antigravity and Claude Code.
4. See the [full and compact design board](docs/reference/draft-lab-desktop-concepts.png).

## Develop on a MacBook

Install Apple Xcode (open it once), CMake 3.22+, Ninja, and an official desktop Qt 6.8+ kit with Qt Quick/Quick Controls. Check the [Qt macOS support matrix](https://doc.qt.io/qt-6/macos.html). In Qt Creator, open CMakeLists.txt, choose the matching desktop Mac kit, then Build and Run. The kit supplies Qt's path.

From a terminal, replace the Qt path with your actual kit (its folder contains lib/cmake/Qt6):

    cmake --preset desktop -DCMAKE_PREFIX_PATH="$HOME/Qt/6.8.3/macos"
    cmake --build --preset desktop
    ctest --preset desktop
    open build/desktop/chercio.app

If you instead use Windows, run the same presets with the installed MSVC Qt directory from an x64 Visual Studio developer shell. Target binaries and installer behavior need verification on that Windows host.

## Test the portable ranking engine without Qt

    cmake --preset core
    cmake --build --preset core
    ctest --preset core

The Qt executable also has a --smoke-test argument that opens the GUI, checks that Arad registers, and exits shortly after startup. Running without that flag opens the draft interface. The proof-of-concept switch covers EN/FA display strings. Production translation, focus order, visual parity and native Windows testing are explicitly tracked in the phased plan.

## Import into the empty GitHub repository

Clone the repo on the Mac using your normal authorized GitHub session. Copy the contents of the starter folder, **including the hidden .gitignore**, into the checkout. Do not copy or replace the checkout’s .git directory. If the repo is no longer empty, stop and use a feature branch; don't overwrite another baseline. Run the core test and Mac preview before committing and pushing. Do not blindly initialize, overwrite, or force-push a working tree.

The user-provided repository is https://github.com/deaduchiha/chercio. Nothing in this bundle is already deployed or published there.

## Credits
Arad font from https://github.com/MDarvishi5124/Arad, version 1.0.1v. See [font provenance](assets/fonts/arad/source.md) and the [OFL text](assets/fonts/arad/ofl.txt). Riot product registration and required publication notices are release gates. Chercio is independent and is not endorsed by Riot Games or iTero.
