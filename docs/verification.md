# Verification record

- Public GitHub Chercio repo was empty when inspected on 2026-12-18. No credentials available to push from this environment. No checkout, machine or repository owned by the user was modified.
- Engine: Linux GNU C++ 14.2, CMake/Ninja Release, core-only Configure/Build/CTest passed, 1/1 CTest runner. The runner checks deterministic output, unsupported IDs, duplicate picks, bans, both sides, changing threat, unknown picks and exhausted recommendations.
- Assets: official Arad release archive downloaded; three TTFs and the exact release-tag OFL hashed and kept. Font files have Persian coverage; production rendering must still be tested across platforms.
- Manual review: this is a base offline shell for construction, not final design parity. Mockup champion artwork stays a design reference and is not rendered by the starter.
- Windows performance, installer, real Riot access, public-beta checks and Mac native build remain explicit gates.
- Desktop smoke: Qt 6.8.3 (Linux x86_64), release CMake build and desktop CTest passed. Qt Quick launched with the offscreen software backend, registered Arad, and rendered [full English](verification/linux-full-en.png) and [compact Persian](verification/linux-compact-fa.png) screenshots. This verifies program startup and two rendered states, not keyboard-only interaction or macOS/Windows performance.
- Reproduce an app render with `chercio --smoke-test --preview-png <path>` (add `--preview-fa --preview-compact` for the Persian compact state). On headless Linux set QT_QPA_PLATFORM=offscreen and QT_QUICK_BACKEND=software. Future user workloads still need native hardware tests.
