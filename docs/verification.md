# Rust and GPUI verification matrix

## Local run on 2026-12-20

Base `fce604c`, native aarch64 macOS 27.2.1 on Apple M2 Pro, Xcode 27.0, Rust 1.100.1, GPUI 0.3.0, debug profile. The macOS platform returned no adapter details from gpu_specs. Driver and GPU performance have not been independently measured.

The [full English frame](verification/macos-full-en.png) and [compact Persian frame](verification/macos-compact-fa.png) were captured with GPUI scene rendering. Blue stays on the left in full mode and above Red in compact mode. The smoke check verifies startup, Arad registration, frame callbacks, the keyboard language toggle, slot 5 and Escape. See the [reproduction commands](../README.md#smoke-tests).

| Check | Evidence required | GPUI migration status |
|---|---|---|
| Engine | Test both sides, invalid and duplicate edits, bans, ties, unknown slots and exhausted choices without desktop dependencies | 3 core tests passed |
| Desktop startup | Clean locked build, first rendered frame, keyboard response and clean exit on macOS and Windows x64. Fail on timeout or graphics initialization error | macOS passed, Windows pending |
| Offline practice | Launch without network or login. Edit, reject duplicate, switch side, clear, reset and confirm explanations update | 3 board tests passed, manual offline session pending |
| Layout | Capture English and Persian in full and compact sizes. Confirm Blue and Red retain identity through resize and language changes | All four macOS layout and locale pairs inspected. Live resize remains pending |
| Persian input | Check Arad registration, missing-font diagnostic, mixed Samira (سمیرا) text, joining, numbers, caret, selection and copy at 100%, 125% and 150% scaling | Pending |
| Accessibility | Keyboard-only flow, visible focus, screen reader labels, contrast and reduced motion on each OS | Pending |
| Performance | Compare identical replay runs with app closed, open and minimized on an older Windows iGPU with 8 GB RAM. Record cold start, private working set and p99 frame time | Pending |

CH-402 targets under two seconds to interaction, under 100 MB loaded private working set and no repeatable regression in League p99 frame time. Report measured results separately. An offscreen run cannot establish GPU performance.

## Historical evidence

The earlier Linux record reported one passing engine test runner and a software-rendered smoke run on the previous UI. Its [English full view](verification/linux-full-en.png) and [Persian compact view](verification/linux-compact-fa.png) remain visual references. The integration checkout lacks the referenced test source and bundled fonts.

A separate uncommitted Rust engine experiment with the previous UI on macOS passed three engine tests and rendered both layouts through Metal on an Apple M2 Pro using an Intel build. That experiment used locally installed AradVF. GPUI rendering, native ARM builds and Windows behavior still require independent checks.
