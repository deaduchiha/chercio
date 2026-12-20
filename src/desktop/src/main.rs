#![forbid(unsafe_code)]
mod model;
mod sample;
mod ui;
use gpui::{prelude::*, *};
use std::borrow::Cow;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let fa = flag("--preview-fa");
    let compact = flag("--preview-compact");
    let smoke = flag("--smoke-test");
    let path = args
        .iter()
        .position(|a| a == "--preview-png")
        .map(|i| args.get(i + 1).expect("Expected PNG path").clone());
    if path.is_some() && !cfg!(feature = "preview") {
        panic!("Use --features preview for PNG capture")
    }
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
        let bounds = Bounds::centered(None, ui::dimensions(compact), cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Chercio".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(420.), px(520.))),
            ..Default::default()
        };
        let open = cx.open_window(options, move |w, cx| {
            let lab = cx.new(|cx| ui::Lab::new(fa, w, cx));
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
                            w.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
                            w.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
                            if view.read(cx).persian() == fa {
                                eprintln!("Keyboard locale toggle failed");
                                std::process::exit(2);
                            }
                            w.dispatch_keystroke(Keystroke::parse("5").unwrap(), cx);
                            if view.read(cx).editing() != Some(4) {
                                eprintln!("Slot shortcut failed");
                                std::process::exit(2)
                            }
                            w.on_next_frame(move |w, _| {
                                w.on_next_frame(move |w, cx| {
                                    w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
                                    if view.read(cx).editing().is_some() {
                                        eprintln!("Picker did not close");
                                        std::process::exit(2)
                                    }
                                    println!("GPUI keyboard and picker checks passed");
                                    cx.quit()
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
