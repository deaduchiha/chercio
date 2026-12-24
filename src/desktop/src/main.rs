#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod builds_pack;
mod lcu;
mod model;
mod player;
mod sample;
mod ui;
mod updater;
use gpui::{prelude::*, *};
use std::borrow::Cow;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let compact = flag("--preview-compact");
    let light = flag("--preview-light");
    let open_settings = flag("--preview-settings");
    let preview_player = flag("--preview-player");
    let preview_player_details = flag("--preview-player-details");
    let preview_build = cfg!(feature = "preview") && flag("--preview-build");
    #[cfg(not(feature = "preview"))]
    let _ = preview_build;
    let preview_support = cfg!(feature = "preview") && flag("--preview-support");
    #[cfg(not(feature = "preview"))]
    let _ = preview_support;
    let preview_mains = cfg!(feature = "preview") && flag("--preview-mains");
    #[cfg(not(feature = "preview"))]
    let _ = preview_mains;
    let preview_mains_draft = cfg!(feature = "preview") && flag("--preview-mains-draft");
    #[cfg(not(feature = "preview"))]
    let _ = preview_mains_draft;
    let preview_update = cfg!(feature = "preview") && flag("--preview-update");
    #[cfg(not(feature = "preview"))]
    let _ = preview_update;
    let preview_tall = cfg!(feature = "preview") && flag("--preview-tall");
    let preview_player_servers = flag("--preview-player-servers");
    let initial_page = if preview_player || preview_player_details {
        ui::AppPage::Player
    } else {
        ui::AppPage::Draft
    };
    let initial_slot = flag("--preview-picker").then_some(3);
    let initial_query = args
        .iter()
        .position(|a| a == "--preview-query")
        .map(|i| args.get(i + 1).expect("Expected query text").clone());
    let smoke = flag("--smoke-test");
    let path = args
        .iter()
        .position(|a| a == "--preview-png")
        .map(|i| args.get(i + 1).expect("Expected PNG path").clone());
    if path.is_some() && !cfg!(feature = "preview") {
        panic!("Use --features preview for PNG capture")
    }
    let persist = !smoke && path.is_none();
    let theme_override = if smoke {
        Some(model::ThemeMode::Dark)
    } else if light {
        Some(model::ThemeMode::Light)
    } else {
        None
    };
    if smoke {
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(30));
            eprintln!("GPUI smoke test timed out");
            std::process::exit(3)
        });
    }
    gpui_platform::application().run(move |cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(
                include_bytes!("../../../assets/fonts/arad/arad-regular.ttf").as_slice(),
            )])
            .expect("Failed to load bundled Arad");
        assert!(
            cx.text_system()
                .all_font_names()
                .iter()
                .any(|s| s == "Arad"),
            "Arad was not registered"
        );
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let win_size = if preview_tall {
            size(px(1100.), px(1620.))
        } else {
            ui::dimensions(compact)
        };
        let bounds = Bounds::centered(None, win_size, cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Chercio".into()),
                appears_transparent: cfg!(target_os = "macos"),
                traffic_light_position: cfg!(target_os = "macos")
                    .then_some(point(px(14.), px(20.))),
            }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(420.), px(520.))),
            ..Default::default()
        };
        let open = cx.open_window(options, move |w, cx| {
            let lab = cx.new(|cx| {
                #[allow(unused_mut)]
                let mut lab = ui::Lab::new(
                    theme_override,
                    open_settings,
                    initial_slot,
                    initial_query,
                    initial_page,
                    preview_player_servers,
                    persist,
                    w,
                    cx,
                );
                #[cfg(feature = "preview")]
                if preview_player_details {
                    lab.load_synthetic_player_preview(w, cx);
                }
                #[cfg(feature = "preview")]
                if preview_build {
                    lab.open_build_preview(preview_support, cx);
                }
                #[cfg(feature = "preview")]
                if preview_update {
                    lab.set_preview_update(cx);
                }
                #[cfg(feature = "preview")]
                if preview_mains {
                    lab.load_preview_mains(true, draft_core::Role::Bottom, cx);
                }
                #[cfg(feature = "preview")]
                if preview_mains_draft {
                    lab.load_preview_mains(false, draft_core::Role::Bottom, cx);
                }
                lab
            });
            if smoke || path.is_some() {
                let view = lab.clone();
                w.on_next_frame(move |w, _| {
                    w.on_next_frame(move |w, cx| {
                        if let Some(gpu) = w.gpu_specs() {
                            println!(
                                "GPU {} software={}",
                                gpu.device_name, gpu.is_software_emulated
                            )
                        }
                        #[cfg(feature = "preview")]
                        if let Some(path) = path {
                            w.render_to_image()
                                .expect("Capture frame")
                                .save(path)
                                .expect("Write PNG")
                        }
                        if smoke {
                            let step = view.clone();
                            let start_theme = step.read(cx).theme();
                            if !preview_player && step.read(cx).player_initialized() {
                                eprintln!("Player state should be lazily initialized");
                                std::process::exit(2);
                            }
                            // Tab from root: nav-draft -> nav-build -> nav-player -> nav-mains -> theme-toggle -> settings, then open Settings.
                            for _ in 0..6 {
                                w.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
                            }
                            w.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
                            if !step.read(cx).settings_open() {
                                eprintln!("Settings popover did not open");
                                std::process::exit(2);
                            }
                            w.on_next_frame(move |w, _| {
                                w.on_next_frame(move |w, cx| {
                                    // Inside Settings: tab past close button to theme-light and toggle theme.
                                    w.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
                                    w.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
                                    w.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
                                    if step.read(cx).theme() == start_theme {
                                        eprintln!("Theme toggle inside settings failed");
                                        std::process::exit(2);
                                    }
                                    w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
                                    if step.read(cx).settings_open() {
                                        eprintln!("Settings popover did not close on Escape");
                                        std::process::exit(2);
                                    }
                                    w.on_next_frame(move |w, _| {
                                        w.on_next_frame(move |w, cx| {
                                            w.dispatch_keystroke(
                                                Keystroke::parse("5").unwrap(),
                                                cx,
                                            );
                                            if step.read(cx).editing() != Some(4) {
                                                eprintln!("Slot shortcut failed");
                                                std::process::exit(2)
                                            }
                                            if !step.read(cx).search_focused(w) {
                                                eprintln!("Search input was not auto-focused");
                                                std::process::exit(2)
                                            }
                                            w.on_next_frame(move |w, _| {
                                                w.on_next_frame(move |w, cx| {
                                                    for key in ["t", "a", "n", "k"] {
                                                        w.dispatch_keystroke(
                                                            Keystroke::parse(key).unwrap(),
                                                            cx,
                                                        );
                                                    }
                                                    if step.read(cx).query() != "tank" {
                                                        eprintln!("Search typing failed");
                                                        std::process::exit(2)
                                                    }
                                                    w.dispatch_keystroke(
                                                        Keystroke::parse("escape").unwrap(),
                                                        cx,
                                                    );
                                                    if !step.read(cx).query().is_empty()
                                                        || step.read(cx).editing() != Some(4)
                                                    {
                                                        eprintln!(
                                                            "First Escape did not clear search query"
                                                        );
                                                        std::process::exit(2)
                                                    }
                                                    w.dispatch_keystroke(
                                                        Keystroke::parse("escape").unwrap(),
                                                        cx,
                                                    );
                                                    if step.read(cx).editing().is_some() {
                                                        eprintln!("Picker did not close");
                                                        std::process::exit(2)
                                                    }
                                                    // Verify Build & Runes shortcut does not allocate Player state, then lazy Player Lookup switch, native TextInput IME typing, smart # jump, and Favorites.
                                                    w.dispatch_keystroke(
                                                        Keystroke::parse("ctrl-2").unwrap(),
                                                        cx,
                                                    );
                                                    if !step.read(cx).build_tab_active()
                                                        || step.read(cx).player_initialized()
                                                    {
                                                        eprintln!(
                                                            "Build & Runes tab switch failed"
                                                        );
                                                        std::process::exit(2);
                                                    }
                                                    w.dispatch_keystroke(
                                                        Keystroke::parse("ctrl-3").unwrap(),
                                                        cx,
                                                    );
                                                    if !step.read(cx).on_player_page()
                                                        || !step.read(cx).player_initialized()
                                                    {
                                                        eprintln!(
                                                            "Lazy player page switch failed"
                                                        );
                                                        std::process::exit(2);
                                                    }
                                                    if !step.read(cx).player_name_focused(w, cx) {
                                                        eprintln!(
                                                            "Player game-name input was not auto-focused"
                                                        );
                                                        std::process::exit(2);
                                                    }
                                                    w.on_next_frame(move |w, _| {
                                                        w.on_next_frame(move |w, cx| {
                                                            for key in
                                                                ["F", "a", "k", "e", "r", "#"]
                                                            {
                                                                w.dispatch_keystroke(
                                                                    Keystroke::parse(key).unwrap(),
                                                                    cx,
                                                                );
                                                            }
                                                            if step.read(cx).player_name(cx)
                                                                != "Faker"
                                                            {
                                                                eprintln!(
                                                                    "Native text input typing failed: {:?}",
                                                                    step.read(cx).player_name(cx)
                                                                );
                                                                std::process::exit(2);
                                                            }
                                                            w.on_next_frame(move |w, _| {
                                                                w.on_next_frame(move |w, cx| {
                                                                    if !step
                                                                        .read(cx)
                                                                        .player_tag_focused(w, cx)
                                                                    {
                                                                        eprintln!(
                                                                            "Smart # jump to tag input failed"
                                                                        );
                                                                        std::process::exit(2);
                                                                    }
                                                                    for key in ["K", "R", "1"] {
                                                                        w.dispatch_keystroke(
                                                                            Keystroke::parse(key)
                                                                                .unwrap(),
                                                                            cx,
                                                                        );
                                                                    }
                                                                    if step.read(cx).player_tag(cx)
                                                                        != "KR1"
                                                                    {
                                                                        eprintln!(
                                                                            "Tag input typing failed: {:?}",
                                                                            step.read(cx)
                                                                                .player_tag(cx)
                                                                        );
                                                                        std::process::exit(2);
                                                                    }
                                                                    step.update(cx, |lab, cx| {
                                                                        lab.toggle_current_favorite_for_test(w, cx);
                                                                    });
                                                                    if step
                                                                        .read(cx)
                                                                        .player_favorite_count()
                                                                        != 1
                                                                    {
                                                                        eprintln!(
                                                                            "Pinning favorite player failed"
                                                                        );
                                                                        std::process::exit(2);
                                                                    }
                                                                    w.dispatch_keystroke(
                                                                        Keystroke::parse("ctrl-a")
                                                                            .unwrap(),
                                                                        cx,
                                                                    );
                                                                    w.dispatch_keystroke(
                                                                        Keystroke::parse(
                                                                            "backspace",
                                                                        )
                                                                        .unwrap(),
                                                                        cx,
                                                                    );
                                                                    if !step
                                                                        .read(cx)
                                                                        .player_tag(cx)
                                                                        .is_empty()
                                                                    {
                                                                        eprintln!(
                                                                            "Select-all + backspace on tag failed"
                                                                        );
                                                                        std::process::exit(2);
                                                                    }
                                                                    w.dispatch_keystroke(
                                                                        Keystroke::parse(
                                                                            "backspace",
                                                                        )
                                                                        .unwrap(),
                                                                        cx,
                                                                    );
                                                                    w.on_next_frame(move |w, _| {
                                                                        w.on_next_frame(
                                                                            move |w, cx| {
                                                                                if !step
                                                                                    .read(cx)
                                                                                    .player_name_focused(
                                                                                        w, cx,
                                                                                    )
                                                                                {
                                                                                    eprintln!(
                                                                                        "Backspace on empty tag did not jump back to name"
                                                                                    );
                                                                                    std::process::exit(2);
                                                                                }
                                                                                w.dispatch_keystroke(
                                                                                    Keystroke::parse("ctrl-4").unwrap(),
                                                                                    cx,
                                                                                );
                                                                                if !step
                                                                                    .read(cx)
                                                                                    .on_mains_page()
                                                                                {
                                                                                    eprintln!(
                                                                                        "Switch to Champion Pool page failed"
                                                                                    );
                                                                                    std::process::exit(2);
                                                                                }
                                                                                w.dispatch_keystroke(
                                                                                    Keystroke::parse("/").unwrap(),
                                                                                    cx,
                                                                                );
                                                                                if !step
                                                                                    .read(cx)
                                                                                    .mains_search_focused(w, cx)
                                                                                {
                                                                                    eprintln!(
                                                                                        "Champion Pool search did not focus on /"
                                                                                    );
                                                                                    std::process::exit(2);
                                                                                }
                                                                                w.on_next_frame(move |w, _| {
                                                                                    w.on_next_frame(move |w, cx| {
                                                                                        for key in ["j", "i", "n", "x"] {
                                                                                            w.dispatch_keystroke(
                                                                                                Keystroke::parse(key).unwrap(),
                                                                                                cx,
                                                                                            );
                                                                                        }
                                                                                        if step.read(cx).mains_search_text(cx) != "jinx" {
                                                                                            eprintln!(
                                                                                                "Champion Pool search typing failed: {:?}",
                                                                                                step.read(cx).mains_search_text(cx)
                                                                                            );
                                                                                            std::process::exit(2);
                                                                                        }
                                                                                        w.dispatch_keystroke(
                                                                                            Keystroke::parse("enter").unwrap(),
                                                                                            cx,
                                                                                        );
                                                                                        w.on_next_frame(move |w, _| {
                                                                                            w.on_next_frame(move |w, cx| {
                                                                                                if step.read(cx).mains_count_for_active_role() != 1 {
                                                                                                    eprintln!(
                                                                                                        "Champion Pool Enter did not add top match (search={:?})",
                                                                                                        step.read(cx).mains_search_text(cx)
                                                                                                    );
                                                                                                    std::process::exit(2);
                                                                                                }
                                                                                                if !step.read(cx).mains_search_text(cx).is_empty() {
                                                                                                    eprintln!(
                                                                                                        "Champion Pool search did not clear after selecting champion"
                                                                                                    );
                                                                                                    std::process::exit(2);
                                                                                                }
                                                                                                if !step.read(cx).mains_search_focused(w, cx) {
                                                                                                    eprintln!(
                                                                                                        "Champion Pool search did not retain focus after selecting champion"
                                                                                                    );
                                                                                                    std::process::exit(2);
                                                                                                }
                                                                                                w.dispatch_keystroke(
                                                                                                    Keystroke::parse("ctrl-1").unwrap(),
                                                                                                    cx,
                                                                                                );
                                                                                                if step.read(cx).on_player_page()
                                                                                                    || step.read(cx).on_mains_page()
                                                                                                {
                                                                                                    eprintln!(
                                                                                                        "Switch back to Draft failed"
                                                                                                    );
                                                                                                    std::process::exit(2);
                                                                                                }
                                                                                                println!(
                                                                                                    "GPUI production checks passed (settings, picker, native input, favorites, champion pool)"
                                                                                                );
                                                                                                cx.quit()
                                                                                            })
                                                                                        });
                                                                                    })
                                                                                });
                                                                            },
                                                                        )
                                                                    });
                                                                })
                                                            });
                                                        })
                                                    });
                                                })
                                            });
                                        })
                                    });
                                })
                            });
                            return;
                        }
                        println!("GPUI frame complete");
                        cx.quit()
                    })
                });
            }
            lab
        });
        cx.spawn(async move |cx| {
            open.await.expect("Open Chercio window");
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}
