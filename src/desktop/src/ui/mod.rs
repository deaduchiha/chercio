mod player;
mod portraits;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Duration,
};
mod strings;
mod text_input;
mod theme;
use crate::{
    lcu::{self, LcuSnapshot, LcuStatus},
    model::{
        Action, Board, DraftRightTab, EditTarget, MainAvailability, MainVerdict, ThemeMode,
        filter_champions,
    },
    player::{
        PlayerState,
        cache::{self, AppSettings, MAX_MAINS_PER_ROLE},
        client as player_client,
    },
    updater::{self, CURRENT_VERSION, InstallOutcome, RELEASES_PAGE_URL, UpdateStatus},
};
use draft_core::{
    BLIND_SAFE, BanReason, BuildPriority, BuildReason, BuildSlotKind, BuildVariant, BuyTiming,
    CHAMPIONS, CompArchetype, CompMatchupEdge, CompWarning, DRAFT_FILTERS, DamageKind, DraftFilter,
    DraftReason, DraftRisk, EnemyFocus, GamePhase, LaneEdge, MatchupThreat, ROLES, Role,
    RunePageReason, SpellReason, SummonerSpell, champion_profile, item_info, rune_info,
    rune_tree_info,
};
use gpui::{prelude::*, *};
use strings::Label::{self, *};
use text_input::{InputEvent, TextInput};
use theme::Palette;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppPage {
    Draft,
    Player,
    Mains,
}

pub struct Lab {
    board: Board,
    settings: AppSettings,
    persist: bool,
    icons: RefCell<Vec<Option<Arc<RenderImage>>>>,
    profile_icons: HashMap<u32, Option<Arc<RenderImage>>>,
    loading_profile_icons: HashSet<u32>,
    item_icons: RefCell<HashMap<u32, Option<Arc<RenderImage>>>>,
    loading_item_icons: HashSet<u32>,
    rune_icons: RefCell<HashMap<u32, Option<Arc<RenderImage>>>>,
    loading_rune_icons: HashSet<u32>,
    spell_icons: RefCell<HashMap<u32, Option<Arc<RenderImage>>>>,
    loading_spell_icons: HashSet<u32>,
    animate: bool,
    copied_draft: bool,
    copied_build: bool,
    syncing_meta: bool,
    importing_lcu: bool,
    lcu_import_feedback: Option<(String, bool)>,
    lcu_import_gen: u64,
    show_guide: bool,
    guide_dismissed: bool,
    show_bans: bool,
    comp_expanded: bool,
    lcu_status: LcuStatus,
    lcu_polling: bool,
    last_lcu_snapshot: Option<LcuSnapshot>,
    update_status: UpdateStatus,
    update_dismissed: bool,
    update_opened_installer: bool,
    query: String,
    page: usize,
    page_tab: AppPage,
    player: Option<PlayerState>,
    player_inputs: Option<(Entity<TextInput>, Entity<TextInput>)>,
    player_subscriptions: Vec<Subscription>,
    proxy_input: Entity<TextInput>,
    proxy_feedback: Option<(bool, Label)>,
    _proxy_subscription: Subscription,
    build_search_input: Entity<TextInput>,
    _build_search_subscription: Subscription,
    build_role_filter: Option<Role>,
    mains_role: Role,
    mains_only_role: bool,
    mains_search_input: Entity<TextInput>,
    _mains_search_subscription: Subscription,
    mains_grid_scroll: UniformListScrollHandle,
    mains_selected_scroll: ScrollHandle,
    font_slider_bounds: RefCell<Option<Bounds<Pixels>>>,
    dragging_font_slider: bool,
    focus: FocusHandle,
    search_focus: FocusHandle,
}

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn column() -> Div {
    div().flex().flex_col().gap_2()
}
fn heading(text: &'static str) -> Div {
    div()
        .text_lg()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
fn dot(color: u32, size_px: f32) -> Div {
    div()
        .size(px(size_px))
        .flex_none()
        .rounded_full()
        .bg(rgb(color))
}
fn brand_mark(size_px: f32, body_color: u32, ember_color: u32) -> Div {
    let s = size_px / 256.;
    let pt = move |origin: Point<Pixels>, x: f32, y: f32| {
        point(origin.x + px(x * s), origin.y + px(y * s))
    };
    div().size(px(size_px)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                // Concept B V2 "Rift Split" — upper-right Ember arm
                let mut upper = PathBuilder::fill();
                upper.move_to(pt(o, 57., 39.));
                upper.line_to(pt(o, 72., 24.));
                upper.line_to(pt(o, 184., 24.));
                upper.line_to(pt(o, 232., 72.));
                upper.line_to(pt(o, 232., 94.));
                upper.line_to(pt(o, 180., 94.));
                upper.line_to(pt(o, 162., 76.));
                upper.line_to(pt(o, 94., 76.));
                upper.close();
                if let Ok(path) = upper.build() {
                    window.paint_path(path, rgb(ember_color));
                }
                // Concept B V2 "Rift Split" — lower-left body
                let mut lower = PathBuilder::fill();
                lower.move_to(pt(o, 39., 57.));
                lower.line_to(pt(o, 76., 94.));
                lower.line_to(pt(o, 76., 162.));
                lower.line_to(pt(o, 94., 180.));
                lower.line_to(pt(o, 162., 180.));
                lower.line_to(pt(o, 180., 162.));
                lower.line_to(pt(o, 232., 162.));
                lower.line_to(pt(o, 232., 184.));
                lower.line_to(pt(o, 184., 232.));
                lower.line_to(pt(o, 72., 232.));
                lower.line_to(pt(o, 24., 184.));
                lower.line_to(pt(o, 24., 72.));
                lower.close();
                if let Ok(path) = lower.build() {
                    window.paint_path(path, rgb(body_color));
                }
            },
        )
        .size_full(),
    )
}
fn nikzad_mark(size_px: f32, color: u32) -> Div {
    let s = size_px / 256.;
    let pt = move |origin: Point<Pixels>, x: f32, y: f32| {
        point(origin.x + px(x * s), origin.y + px(y * s))
    };
    div().size(px(size_px)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                // Authentic nikzad.dev split-diagonal "N" mark — left half
                let mut left = PathBuilder::fill();
                left.move_to(pt(o, 44., 202.));
                left.line_to(pt(o, 44., 54.));
                left.line_to(pt(o, 77., 54.));
                left.line_to(pt(o, 119., 96.));
                left.line_to(pt(o, 96., 119.));
                left.line_to(pt(o, 76., 99.));
                left.line_to(pt(o, 76., 202.));
                left.close();
                if let Ok(path) = left.build() {
                    window.paint_path(path, rgb(color));
                }
                // Authentic nikzad.dev split-diagonal "N" mark — right half
                let mut right = PathBuilder::fill();
                right.move_to(pt(o, 114., 137.));
                right.line_to(pt(o, 137., 114.));
                right.line_to(pt(o, 180., 157.));
                right.line_to(pt(o, 180., 54.));
                right.line_to(pt(o, 212., 54.));
                right.line_to(pt(o, 212., 202.));
                right.line_to(pt(o, 179., 202.));
                right.close();
                if let Ok(path) = right.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn settings_icon(color: u32) -> Div {
    div().size(px(16.)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let cx = bounds.origin.x + px(8.);
                let cy = bounds.origin.y + px(8.);
                let circle_path = |r: f32, stroke: f32, segs: usize| {
                    let mut b = PathBuilder::stroke(px(stroke));
                    for i in 0..segs {
                        let a = (i as f32) * std::f32::consts::TAU / (segs as f32);
                        let p = point(cx + px(r * a.cos()), cy + px(r * a.sin()));
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    b.close();
                    b.build()
                };
                if let Ok(outer) = circle_path(4.6, 1.5, 32) {
                    window.paint_path(outer, rgb(color));
                }
                let mut teeth = PathBuilder::stroke(px(2.0));
                for i in 0..8 {
                    let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                    let (cos_a, sin_a) = (a.cos(), a.sin());
                    teeth.move_to(point(cx + px(4.8 * cos_a), cy + px(4.8 * sin_a)));
                    teeth.line_to(point(cx + px(7.0 * cos_a), cy + px(7.0 * sin_a)));
                }
                if let Ok(path) = teeth.build() {
                    window.paint_path(path, rgb(color));
                }
                if let Ok(hub) = circle_path(2.0, 1.4, 24) {
                    window.paint_path(hub, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn swap_icon(color: u32) -> Div {
    div().size(px(12.)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
                let mut b = PathBuilder::stroke(px(1.3));
                // Top right-pointing arrow
                b.move_to(pt(1.8, 4.0));
                b.line_to(pt(10.0, 4.0));
                b.move_to(pt(7.6, 1.9));
                b.line_to(pt(10.0, 4.0));
                b.line_to(pt(7.6, 6.1));
                // Bottom left-pointing arrow
                b.move_to(pt(10.2, 8.0));
                b.line_to(pt(2.0, 8.0));
                b.move_to(pt(4.4, 5.9));
                b.line_to(pt(2.0, 8.0));
                b.line_to(pt(4.4, 10.1));
                if let Ok(path) = b.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn import_icon(color: u32) -> Div {
    div().size(px(14.)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
                let mut arrow = PathBuilder::stroke(px(1.4));
                arrow.move_to(pt(7.0, 2.0));
                arrow.line_to(pt(7.0, 9.2));
                arrow.move_to(pt(4.2, 6.6));
                arrow.line_to(pt(7.0, 9.4));
                arrow.line_to(pt(9.8, 6.6));
                if let Ok(path) = arrow.build() {
                    window.paint_path(path, rgb(color));
                }
                let mut tray = PathBuilder::stroke(px(1.4));
                tray.move_to(pt(2.0, 9.5));
                tray.line_to(pt(2.0, 12.0));
                tray.line_to(pt(12.0, 12.0));
                tray.line_to(pt(12.0, 9.5));
                if let Ok(path) = tray.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn theme_icon(is_dark: bool, color: u32) -> Div {
    div().size(px(14.)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let cx = o.x + px(7.0);
                let cy = o.y + px(7.0);
                if is_dark {
                    // Sun icon when Dark mode is active.
                    let mut core = PathBuilder::stroke(px(1.35));
                    for i in 0..24 {
                        let a = (i as f32) * std::f32::consts::TAU / 24.0;
                        let pt = point(cx + px(2.6 * a.cos()), cy + px(2.6 * a.sin()));
                        if i == 0 {
                            core.move_to(pt);
                        } else {
                            core.line_to(pt);
                        }
                    }
                    core.close();
                    if let Ok(path) = core.build() {
                        window.paint_path(path, rgb(color));
                    }
                    let mut rays = PathBuilder::stroke(px(1.35));
                    for i in 0..8 {
                        let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                        let (ca, sa) = (a.cos(), a.sin());
                        rays.move_to(point(cx + px(4.4 * ca), cy + px(4.4 * sa)));
                        rays.line_to(point(cx + px(5.8 * ca), cy + px(5.8 * sa)));
                    }
                    if let Ok(path) = rays.build() {
                        window.paint_path(path, rgb(color));
                    }
                } else {
                    // Exact two-circle crescent moon (belly bottom-left, concave cutout upper-right).
                    let mut moon = PathBuilder::stroke(px(1.35));
                    let outer_r = 5.0_f32;
                    for i in 0..=24 {
                        let t = i as f32 / 24.0;
                        let a = (8.3_f32 + t * (261.7_f32 - 8.3_f32)).to_radians();
                        let pt = point(cx + px(outer_r * a.cos()), cy + px(outer_r * a.sin()));
                        if i == 0 {
                            moon.move_to(pt);
                        } else {
                            moon.line_to(pt);
                        }
                    }
                    let inner_cx = cx + px(3.0);
                    let inner_cy = cy - px(3.0);
                    let inner_r = 4.2_f32;
                    for i in 0..=18 {
                        let t = i as f32 / 18.0;
                        let a = (207.7_f32 - t * (207.7_f32 - 62.3_f32)).to_radians();
                        let pt = point(
                            inner_cx + px(inner_r * a.cos()),
                            inner_cy + px(inner_r * a.sin()),
                        );
                        moon.line_to(pt);
                    }
                    moon.close();
                    if let Ok(path) = moon.build() {
                        window.paint_path(path, rgb(color));
                    }
                }
            },
        )
        .size_full(),
    )
}
fn players_icon(color: u32) -> Div {
    div().size(px(14.)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let hx = o.x + px(7.0);
                let hy = o.y + px(4.6);
                let mut head = PathBuilder::stroke(px(1.35));
                for i in 0..20 {
                    let a = (i as f32) * std::f32::consts::TAU / 20.0;
                    let pt = point(hx + px(2.6 * a.cos()), hy + px(2.6 * a.sin()));
                    if i == 0 {
                        head.move_to(pt);
                    } else {
                        head.line_to(pt);
                    }
                }
                head.close();
                if let Ok(path) = head.build() {
                    window.paint_path(path, rgb(color));
                }
                let mut shoulders = PathBuilder::stroke(px(1.35));
                for i in 0..=16 {
                    let t = i as f32 / 16.0;
                    let a = std::f32::consts::PI + t * std::f32::consts::PI;
                    let pt = point(
                        o.x + px(7.0 + 4.8 * a.cos()),
                        o.y + px(12.2 + 3.4 * a.sin()),
                    );
                    if i == 0 {
                        shoulders.move_to(pt);
                    } else {
                        shoulders.line_to(pt);
                    }
                }
                if let Ok(path) = shoulders.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn layout_toggle_icon(compact: bool, color: u32) -> Div {
    div().size(px(15.)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
                let mut frame = PathBuilder::stroke(px(1.35));
                frame.move_to(pt(1.8, 2.8));
                frame.line_to(pt(13.2, 2.8));
                frame.line_to(pt(13.2, 12.2));
                frame.line_to(pt(1.8, 12.2));
                frame.close();
                if let Ok(path) = frame.build() {
                    window.paint_path(path, rgb(color));
                }
                let mut inner = PathBuilder::stroke(px(1.35));
                if compact {
                    // Expand arrow indicator (top-right diagonal)
                    inner.move_to(pt(5.5, 9.5));
                    inner.line_to(pt(10.0, 5.0));
                    inner.move_to(pt(6.8, 5.0));
                    inner.line_to(pt(10.0, 5.0));
                    inner.line_to(pt(10.0, 8.2));
                } else {
                    // Sidebar / compact column split
                    inner.move_to(pt(9.2, 2.8));
                    inner.line_to(pt(9.2, 12.2));
                }
                if let Ok(path) = inner.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn kbd(text: &'static str, p: Palette) -> Div {
    div()
        .px(px(6.))
        .py(px(2.))
        .flex_none()
        .rounded(px(5.))
        .bg(rgb(p.elevated))
        .border_1()
        .border_color(rgb(p.border))
        .text_xs()
        .line_height(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(p.muted))
        .child(text)
}
fn search_icon(color: u32) -> Div {
    div()
        .relative()
        .size(px(16.))
        .flex_none()
        .child(
            div()
                .absolute()
                .top(px(1.))
                .left(px(1.))
                .size(px(10.))
                .rounded_full()
                .border_1()
                .border_color(rgb(color)),
        )
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let mut builder = PathBuilder::stroke(px(1.5));
                    builder.move_to(point(bounds.origin.x + px(9.5), bounds.origin.y + px(9.5)));
                    builder.line_to(point(
                        bounds.origin.x + px(14.5),
                        bounds.origin.y + px(14.5),
                    ));
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, rgb(color));
                    }
                },
            )
            .size_full(),
        )
}
fn lane_icon(role: Role, size_px: f32, color: u32) -> Div {
    let s = size_px / 16.;
    let pt = move |origin: Point<Pixels>, x: f32, y: f32| {
        point(origin.x + px(x * s), origin.y + px(y * s))
    };
    div().size(px(size_px)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let stroke = (1.5 * s).max(1.1);
                let mut b = PathBuilder::stroke(px(stroke));
                match role {
                    Role::Top => {
                        b.move_to(pt(o, 2.5, 13.5));
                        b.line_to(pt(o, 2.5, 2.5));
                        b.line_to(pt(o, 13.5, 2.5));
                        if let Ok(path) = b.build() {
                            window.paint_path(path, rgb(color));
                        }
                        let mut sq = PathBuilder::fill();
                        sq.move_to(pt(o, 6.2, 6.2));
                        sq.line_to(pt(o, 10.2, 6.2));
                        sq.line_to(pt(o, 10.2, 10.2));
                        sq.line_to(pt(o, 6.2, 10.2));
                        sq.close();
                        if let Ok(path) = sq.build() {
                            window.paint_path(path, rgb(color));
                        }
                    }
                    Role::Jungle => {
                        b.move_to(pt(o, 4.0, 2.5));
                        b.line_to(pt(o, 8.0, 9.5));
                        b.line_to(pt(o, 12.0, 2.5));
                        b.move_to(pt(o, 8.0, 9.5));
                        b.line_to(pt(o, 8.0, 14.0));
                        b.move_to(pt(o, 4.5, 13.5));
                        b.line_to(pt(o, 6.8, 10.5));
                        b.move_to(pt(o, 11.5, 13.5));
                        b.line_to(pt(o, 9.2, 10.5));
                        if let Ok(path) = b.build() {
                            window.paint_path(path, rgb(color));
                        }
                    }
                    Role::Mid => {
                        b.move_to(pt(o, 2.5, 13.5));
                        b.line_to(pt(o, 13.5, 2.5));
                        if let Ok(path) = b.build() {
                            window.paint_path(path, rgb(color));
                        }
                        let mut c1 = PathBuilder::fill();
                        c1.move_to(pt(o, 2.5, 2.5));
                        c1.line_to(pt(o, 7.2, 2.5));
                        c1.line_to(pt(o, 2.5, 7.2));
                        c1.close();
                        if let Ok(path) = c1.build() {
                            window.paint_path(path, rgb(color));
                        }
                        let mut c2 = PathBuilder::fill();
                        c2.move_to(pt(o, 13.5, 13.5));
                        c2.line_to(pt(o, 8.8, 13.5));
                        c2.line_to(pt(o, 13.5, 8.8));
                        c2.close();
                        if let Ok(path) = c2.build() {
                            window.paint_path(path, rgb(color));
                        }
                    }
                    Role::Bottom => {
                        b.move_to(pt(o, 13.5, 2.5));
                        b.line_to(pt(o, 13.5, 13.5));
                        b.line_to(pt(o, 2.5, 13.5));
                        if let Ok(path) = b.build() {
                            window.paint_path(path, rgb(color));
                        }
                        let mut sq = PathBuilder::fill();
                        sq.move_to(pt(o, 5.8, 5.8));
                        sq.line_to(pt(o, 9.8, 5.8));
                        sq.line_to(pt(o, 9.8, 9.8));
                        sq.line_to(pt(o, 5.8, 9.8));
                        sq.close();
                        if let Ok(path) = sq.build() {
                            window.paint_path(path, rgb(color));
                        }
                    }
                    Role::Support => {
                        b.move_to(pt(o, 2.0, 5.0));
                        b.line_to(pt(o, 5.5, 9.0));
                        b.line_to(pt(o, 8.0, 3.0));
                        b.line_to(pt(o, 10.5, 9.0));
                        b.line_to(pt(o, 14.0, 5.0));
                        b.move_to(pt(o, 8.0, 9.5));
                        b.line_to(pt(o, 8.0, 14.0));
                        if let Ok(path) = b.build() {
                            window.paint_path(path, rgb(color));
                        }
                    }
                }
            },
        )
        .size_full(),
    )
}
fn ban_slash(color: u32) -> Div {
    div().absolute().inset_0().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let mut b = PathBuilder::stroke(px(2.0));
                b.move_to(point(bounds.origin.x + px(3.), bounds.origin.y + px(3.)));
                b.line_to(point(
                    bounds.origin.x + bounds.size.width - px(3.),
                    bounds.origin.y + bounds.size.height - px(3.),
                ));
                if let Ok(path) = b.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}
fn fit_ring(score: u8, size_px: f32, active_color: u32, track_color: u32, text_color: u32) -> Div {
    let pct = (f32::from(score) / 100.0).clamp(0.0, 1.0);
    div()
        .relative()
        .size(px(size_px))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div().absolute().inset_0().child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let cx = bounds.origin.x + bounds.size.width * 0.5;
                        let cy = bounds.origin.y + bounds.size.height * 0.5;
                        let r = (size_px * 0.5) - 2.5;
                        let segs = 36usize;
                        let mut track = PathBuilder::stroke(px(2.5));
                        for i in 0..segs {
                            let a = (i as f32) * std::f32::consts::TAU / (segs as f32);
                            let pt = point(cx + px(r * a.cos()), cy + px(r * a.sin()));
                            if i == 0 {
                                track.move_to(pt);
                            } else {
                                track.line_to(pt);
                            }
                        }
                        track.close();
                        if let Ok(path) = track.build() {
                            window.paint_path(path, rgb(track_color));
                        }
                        let arc_segs = ((segs as f32) * pct).round().max(1.0) as usize;
                        if pct > 0.0 {
                            let mut arc = PathBuilder::stroke(px(2.8));
                            for i in 0..=arc_segs {
                                let t = (i as f32) / (arc_segs as f32);
                                let a =
                                    -std::f32::consts::FRAC_PI_2 + t * pct * std::f32::consts::TAU;
                                let pt = point(cx + px(r * a.cos()), cy + px(r * a.sin()));
                                if i == 0 {
                                    arc.move_to(pt);
                                } else {
                                    arc.line_to(pt);
                                }
                            }
                            if let Ok(path) = arc.build() {
                                window.paint_path(path, rgb(active_color));
                            }
                        }
                    },
                )
                .size_full(),
            ),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(text_color))
                .child(format!("{score}")),
        )
}
const BASE_REM_PX: f32 = 17.5;

pub fn dimensions(compact: bool) -> Size<Pixels> {
    if compact {
        size(px(460.), px(730.))
    } else {
        size(px(1200.), px(760.))
    }
}
impl Lab {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        theme_override: Option<ThemeMode>,
        open_settings: bool,
        initial_slot: Option<usize>,
        initial_query: Option<String>,
        initial_page: AppPage,
        open_player_servers: bool,
        persist: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut settings = if persist {
            cache::load_settings()
        } else {
            AppSettings::default()
        };
        if let Some(t) = theme_override {
            settings.theme = t;
        }
        let palette = Palette::for_mode(settings.theme);
        let focus = cx.focus_handle();
        let search_focus = cx.focus_handle().tab_index(0).tab_stop(true);
        let proxy_input = cx.new(|cx| {
            TextInput::new(
                "settings-proxy-input",
                128,
                false,
                false,
                false,
                gpui::Role::TextInput,
                palette,
                cx,
            )
        });
        if let Some(url) = settings.proxy_url.clone() {
            proxy_input.update(cx, |ti, cx| ti.set_text(url, window, cx));
        }
        let proxy_subscription = cx.subscribe_in(
            &proxy_input,
            window,
            |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Submit => this.save_proxy_url(cx),
                InputEvent::Escape => this.dispatch(Action::Cancel, w, cx),
                InputEvent::Changed if this.proxy_feedback.is_some() => {
                    this.proxy_feedback = None;
                    cx.notify();
                }
                _ => (),
            },
        );
        let build_search_input = cx.new(|cx| {
            TextInput::new(
                "build-search-input",
                48,
                false,
                false,
                false,
                gpui::Role::Search,
                palette,
                cx,
            )
        });
        let build_search_subscription = cx.subscribe_in(
            &build_search_input,
            window,
            |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Changed => cx.notify(),
                InputEvent::Submit => {
                    if let Some(first_id) = this.build_filtered_champions(cx).first().copied() {
                        this.inspect_build_champion(first_id, cx);
                    }
                }
                InputEvent::Escape => {
                    let has_text = !this.build_search_input.read(cx).text().is_empty();
                    if has_text {
                        this.build_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                    } else {
                        w.focus(&this.focus, cx);
                    }
                    cx.notify();
                }
                _ => (),
            },
        );
        let mains_search_input = cx.new(|cx| {
            TextInput::new(
                "mains-search-input",
                48,
                false,
                false,
                false,
                gpui::Role::Search,
                palette,
                cx,
            )
        });
        let mains_search_subscription = cx.subscribe_in(
            &mains_search_input,
            window,
            |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Changed => {
                    this.reset_mains_scroll(false);
                    cx.notify();
                }
                InputEvent::Submit => {
                    if let Some(first_id) = this.mains_filtered_champions(cx).first().copied() {
                        this.select_main_from_catalog(first_id, w, cx);
                    }
                }
                InputEvent::Escape => {
                    let has_text = !this.mains_search_input.read(cx).text().is_empty();
                    if has_text {
                        this.mains_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                        this.reset_mains_scroll(false);
                    } else {
                        w.focus(&this.focus, cx);
                    }
                    cx.notify();
                }
                _ => (),
            },
        );
        let mut board = Board::with_core_sample(
            settings.theme,
            crate::sample::load(),
            crate::builds_pack::load(),
        );
        if !settings.my_pool.is_empty() {
            board.set_my_pool_keys(&settings.my_pool);
        }
        if settings.mains_by_role.iter().any(|l| !l.is_empty()) {
            board.set_mains_by_role_keys(&settings.mains_by_role);
        }
        board.settings = open_settings;
        let mut query = String::new();
        let mut player = None;
        if initial_page == AppPage::Player {
            let mut state = PlayerState::new(settings.default_platform, persist);
            state.server_menu = open_player_servers;
            player = Some(state);
        } else if let Some(slot) = initial_slot {
            board.apply(Action::Open(slot));
            query = initial_query.unwrap_or_default();
            window.focus(&search_focus, cx);
        } else {
            window.focus(&focus, cx);
        }
        let mut this = Self {
            board,
            settings,
            persist,
            query,
            page: 0,
            page_tab: initial_page,
            player,
            player_inputs: None,
            player_subscriptions: Vec::new(),
            proxy_input,
            proxy_feedback: None,
            _proxy_subscription: proxy_subscription,
            build_search_input,
            _build_search_subscription: build_search_subscription,
            build_role_filter: None,
            mains_role: Role::Top,
            mains_only_role: true,
            mains_search_input,
            _mains_search_subscription: mains_search_subscription,
            mains_grid_scroll: UniformListScrollHandle::new(),
            mains_selected_scroll: ScrollHandle::new(),
            font_slider_bounds: RefCell::new(None),
            dragging_font_slider: false,
            icons: RefCell::new(portraits::empty()),
            profile_icons: HashMap::new(),
            loading_profile_icons: HashSet::new(),
            item_icons: RefCell::new(HashMap::new()),
            loading_item_icons: HashSet::new(),
            rune_icons: RefCell::new(HashMap::new()),
            loading_rune_icons: HashSet::new(),
            spell_icons: RefCell::new(HashMap::new()),
            loading_spell_icons: HashSet::new(),
            animate: false,
            copied_draft: false,
            copied_build: false,
            syncing_meta: false,
            importing_lcu: false,
            lcu_import_feedback: None,
            lcu_import_gen: 0,
            show_guide: false,
            guide_dismissed: false,
            show_bans: false,
            comp_expanded: false,
            lcu_status: LcuStatus::WaitingForClient,
            lcu_polling: false,
            last_lcu_snapshot: None,
            update_status: UpdateStatus::Idle,
            update_dismissed: false,
            update_opened_installer: false,
            focus,
            search_focus,
        };
        if initial_page == AppPage::Player {
            let (name_ent, _) = this.ensure_player_inputs(window, cx);
            let fh = name_ent.read(cx).focus_handle().clone();
            window.focus(&fh, cx);
            if persist {
                this.ensure_favorite_icons(cx);
            }
        }
        if persist && crate::builds_pack::is_stale(6 * 3600) {
            this.sync_meta_builds(cx);
        }
        if persist {
            this.start_lcu_polling(cx);
            this.check_for_updates(false, cx);
        }
        window.set_rem_size(px(
            BASE_REM_PX * (f32::from(this.settings.font_scale_pct) / 100.0)
        ));
        this
    }
    #[cfg(feature = "preview")]
    pub fn set_preview_update(&mut self, cx: &mut Context<Self>) {
        self.update_status = UpdateStatus::Available(updater::ReleaseUpdate {
            version: "0.3.2".into(),
            tag: "v0.3.2".into(),
            patch: "16.24.1".into(),
            release_url: "https://github.com/deaduchiha/chercio/releases/tag/v0.3.2".into(),
            download_url: Some(
                "https://github.com/deaduchiha/chercio/releases/download/v0.3.2/Chercio-0.3.2-macos-arm64.dmg"
                    .into(),
            ),
            asset_name: Some("Chercio-0.3.2-macos-arm64.dmg".into()),
            sha256: Some("0".repeat(64)),
            size_bytes: Some(18_400_000),
        });
        self.update_dismissed = false;
        self.update_opened_installer = false;
        cx.notify();
    }
    #[cfg(feature = "preview")]
    pub fn open_build_preview(&mut self, support_slot: bool, cx: &App) {
        if support_slot {
            self.board.apply(Action::Select(Role::Support));
        }
        let preview_id = self.board.draft.picks()[self.board.target()]
            .or_else(|| self.board.choices.first().map(|c| c.id));
        if let Some(id) = preview_id {
            self.board.apply(Action::InspectBuild(id));
        } else {
            self.board.apply(Action::SetRightTab(DraftRightTab::Build));
        }
        if let Some(build) = self.board.active_build.clone() {
            let ids: Vec<u32> = std::iter::once(build.starter)
                .chain(build.support_item.iter().map(|s| s.id))
                .chain(build.core.iter().map(|i| i.id))
                .chain(std::iter::once(build.boots.id))
                .chain(build.early_alerts.iter().map(|i| i.id))
                .chain(build.situational.iter().map(|i| i.id))
                .chain(build.swaps.iter().map(|i| i.id))
                .collect();
            let base = player_client::resolve_proxy_url(self.settings.proxy_url.as_deref());
            for id in ids {
                if self.item_icons.borrow().contains_key(&id) {
                    continue;
                }
                let png = cache::load_item_icon(id).or_else(|| {
                    let fetched = player_client::fetch_item_icon(base.as_deref(), id)?;
                    cache::save_item_icon(id, &fetched);
                    Some(fetched)
                });
                if let Some(bytes) = png
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, bytes).to_image_data(cx.svg_renderer())
                {
                    self.item_icons.borrow_mut().insert(id, Some(rendered));
                }
            }
            let rids: Vec<u32> = build
                .rune_page
                .primary
                .iter()
                .chain(build.rune_page.secondary.iter())
                .copied()
                .collect();
            for rid in rids {
                if self.rune_icons.borrow().contains_key(&rid) {
                    continue;
                }
                let Some(info) = rune_info(rid) else {
                    continue;
                };
                let png = cache::load_rune_icon(rid).or_else(|| {
                    let fetched = player_client::fetch_rune_icon(info.icon)?;
                    cache::save_rune_icon(rid, &fetched);
                    Some(fetched)
                });
                if let Some(bytes) = png
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, bytes).to_image_data(cx.svg_renderer())
                {
                    self.rune_icons.borrow_mut().insert(rid, Some(rendered));
                }
            }
            let alt_iter = build
                .spell_plan
                .alternate
                .into_iter()
                .flat_map(|(pair, _)| pair);
            for spell in build.summoners.into_iter().chain(alt_iter) {
                let sid = player_client::spell_id(spell);
                if self.spell_icons.borrow().contains_key(&sid) {
                    continue;
                }
                let png = cache::load_spell_icon(sid).or_else(|| {
                    let fetched = player_client::fetch_spell_icon(spell)?;
                    cache::save_spell_icon(sid, &fetched);
                    Some(fetched)
                });
                if let Some(bytes) = png
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, bytes).to_image_data(cx.svg_renderer())
                {
                    self.spell_icons.borrow_mut().insert(sid, Some(rendered));
                }
            }
        }
    }
    pub fn editing(&self) -> Option<usize> {
        match self.board.editing {
            Some(EditTarget::Pick(slot)) => Some(slot),
            _ => None,
        }
    }
    pub fn theme(&self) -> ThemeMode {
        self.board.theme
    }
    pub fn settings_open(&self) -> bool {
        self.board.settings
    }
    pub fn query(&self) -> &str {
        &self.query
    }
    pub fn search_focused(&self, window: &Window) -> bool {
        self.search_focus.is_focused(window)
    }
    pub fn on_player_page(&self) -> bool {
        self.page_tab == AppPage::Player
    }
    pub fn build_tab_active(&self) -> bool {
        self.page_tab == AppPage::Draft && self.board.right_tab == DraftRightTab::Build
    }
    fn select_top_tab(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        match idx {
            0 => {
                self.board.apply(Action::SetRightTab(DraftRightTab::Picks));
                self.switch_page(AppPage::Draft, window, cx);
            }
            1 => {
                self.board.apply(Action::SetRightTab(DraftRightTab::Build));
                self.switch_page(AppPage::Draft, window, cx);
            }
            2 => {
                self.switch_page(AppPage::Player, window, cx);
            }
            _ => {
                self.switch_page(AppPage::Mains, window, cx);
            }
        }
    }
    #[cfg(feature = "preview")]
    pub fn load_preview_mains(&mut self, open_page: bool, role: Role, cx: &mut Context<Self>) {
        let sample_mains: [Vec<u16>; 5] = [
            vec![86, 516, 122, 82],  // Top: Garen, Ornn, Darius, Mordekaiser
            vec![254, 64, 113],      // Jungle: Vi, Lee Sin, Sejuani
            vec![103, 61, 134],      // Mid: Ahri, Orianna, Syndra
            vec![145, 222, 360, 81], // Bot: Kai'Sa, Jinx, Samira, Ezreal
            vec![117, 201, 89],      // Support: Lulu, Braum, Leona
        ];
        self.settings.mains_by_role = sample_mains.clone();
        self.board.set_mains_by_role_keys(&sample_mains);
        self.board.apply(Action::Select(role));
        self.mains_role = role;
        if !open_page {
            // Ban Ezreal on draft preview so the Banned verdict state is visible too.
            if let Some(ez) = draft_core::index(81) {
                self.board.apply(Action::OpenBan(0));
                self.board.apply(Action::Pick(Some(ez)));
            }
        } else {
            self.page_tab = AppPage::Mains;
        }
        cx.notify();
    }
    fn mains_filtered_champions(&self, cx: &App) -> Vec<usize> {
        let query = self.mains_search_input.read(cx).text().trim();
        let role_idx = self.mains_role as usize;
        let selected = self.board.role_mains(self.mains_role);
        let mut ids = if !query.is_empty() {
            filter_champions(query)
        } else if self.mains_only_role {
            let mut role_ids: Vec<usize> = (0..CHAMPIONS.len())
                .filter(|&id| CHAMPIONS[id].rates[role_idx] > 0 || selected.contains(&id))
                .collect();
            role_ids.sort_by_key(|&id| {
                (
                    std::cmp::Reverse(selected.contains(&id)),
                    std::cmp::Reverse(CHAMPIONS[id].rates[role_idx]),
                    CHAMPIONS[id].en,
                )
            });
            role_ids
        } else {
            let mut all_ids: Vec<usize> = (0..CHAMPIONS.len()).collect();
            all_ids
                .sort_by_key(|&id| (std::cmp::Reverse(selected.contains(&id)), CHAMPIONS[id].en));
            all_ids
        };
        if !query.is_empty() {
            ids.sort_by_key(|&id| std::cmp::Reverse(selected.contains(&id)));
        }
        ids
    }
    pub fn on_mains_page(&self) -> bool {
        self.page_tab == AppPage::Mains
    }
    pub fn mains_search_text(&self, cx: &App) -> String {
        self.mains_search_input.read(cx).text().to_owned()
    }
    pub fn mains_search_focused(&self, window: &Window, cx: &App) -> bool {
        self.mains_search_input
            .read(cx)
            .focus_handle()
            .is_focused(window)
    }
    pub fn mains_count_for_active_role(&self) -> usize {
        self.board.role_mains(self.mains_role).len()
    }
    fn reset_mains_scroll(&self, reset_selected: bool) {
        self.mains_grid_scroll
            .scroll_to_item(0, ScrollStrategy::Top);
        if reset_selected {
            self.mains_selected_scroll.set_offset(point(px(0.), px(0.)));
        }
    }
    fn set_mains_role(&mut self, role: Role, cx: &mut Context<Self>) {
        self.mains_role = role;
        self.reset_mains_scroll(true);
        cx.notify();
    }
    fn toggle_main(&mut self, role: Role, champ_id: usize, cx: &mut Context<Self>) -> bool {
        if champ_id >= CHAMPIONS.len() {
            return false;
        }
        let key = CHAMPIONS[champ_id].key;
        let list = &mut self.settings.mains_by_role[role as usize];
        if let Some(pos) = list.iter().position(|&k| k == key) {
            list.remove(pos);
        } else if list.len() < MAX_MAINS_PER_ROLE {
            list.push(key);
        } else {
            return false;
        }
        self.board
            .set_mains_by_role_keys(&self.settings.mains_by_role);
        if self.persist {
            cache::save_settings(&self.settings);
        }
        cx.notify();
        true
    }
    fn select_main_from_catalog(
        &mut self,
        champ_id: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let had_query = !self.mains_search_input.read(cx).text().trim().is_empty();
        if self.toggle_main(self.mains_role, champ_id, cx) && had_query {
            self.mains_search_input.update(cx, |ti, cx| ti.clear(w, cx));
            self.reset_mains_scroll(false);
            let fh = self.mains_search_input.read(cx).focus_handle().clone();
            w.focus(&fh, cx);
            cx.notify();
        }
    }
    fn clear_mains_for_role(&mut self, role: Role, cx: &mut Context<Self>) {
        self.settings.mains_by_role[role as usize].clear();
        self.board
            .set_mains_by_role_keys(&self.settings.mains_by_role);
        if self.persist {
            cache::save_settings(&self.settings);
        }
        self.reset_mains_scroll(true);
        cx.notify();
    }
    fn open_mains_for_role(&mut self, role: Role, w: &mut Window, cx: &mut Context<Self>) {
        self.mains_role = role;
        self.reset_mains_scroll(true);
        self.switch_page(AppPage::Mains, w, cx);
    }
    pub fn player_initialized(&self) -> bool {
        self.player.is_some()
    }
    pub fn player_favorite_count(&self) -> usize {
        self.player.as_ref().map_or(0, |s| s.favorites.len())
    }
    pub fn toggle_current_favorite_for_test(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_input_favorite(window, cx);
    }
    pub fn player_name(&self, cx: &App) -> String {
        self.player_inputs
            .as_ref()
            .map(|(n, _)| n.read(cx).text().to_owned())
            .unwrap_or_default()
    }
    pub fn player_tag(&self, cx: &App) -> String {
        self.player_inputs
            .as_ref()
            .map(|(_, t)| t.read(cx).text().to_owned())
            .unwrap_or_default()
    }
    pub fn player_name_focused(&self, window: &Window, cx: &App) -> bool {
        self.player_inputs
            .as_ref()
            .is_some_and(|(n, _)| n.read(cx).focus_handle().is_focused(window))
    }
    pub fn player_tag_focused(&self, window: &Window, cx: &App) -> bool {
        self.player_inputs
            .as_ref()
            .is_some_and(|(_, t)| t.read(cx).focus_handle().is_focused(window))
    }
    fn palette(&self) -> Palette {
        Palette::for_mode(self.board.theme)
    }
    fn apply_rem_size(&self, w: &mut Window) {
        let pct = cache::clamp_font_scale_pct(self.settings.font_scale_pct);
        w.set_rem_size(px(BASE_REM_PX * (f32::from(pct) / 100.0)));
    }
    fn set_font_scale_pct(&mut self, pct: u8, w: &mut Window, cx: &mut Context<Self>) {
        let next = cache::clamp_font_scale_pct(pct);
        if self.settings.font_scale_pct == next {
            return;
        }
        self.settings.font_scale_pct = next;
        self.apply_rem_size(w);
        if self.persist {
            cache::save_settings(&self.settings);
        }
        cx.notify();
    }
    fn set_font_scale_from_x(&mut self, mouse_x: Pixels, w: &mut Window, cx: &mut Context<Self>) {
        let bounds_opt = *self.font_slider_bounds.borrow();
        let Some(bounds) = bounds_opt else {
            return;
        };
        let width = f32::from(bounds.size.width);
        if width <= 1.0 {
            return;
        }
        let ratio = ((f32::from(mouse_x - bounds.origin.x)) / width).clamp(0.0, 1.0);
        let span = f32::from(cache::FONT_SCALE_MAX - cache::FONT_SCALE_MIN);
        let raw = (f32::from(cache::FONT_SCALE_MIN) + ratio * span).round() as u8;
        self.set_font_scale_pct(raw, w, cx);
    }
    fn t(&self, label: Label) -> &'static str {
        label.get()
    }
    fn role(&self, role: Role) -> &'static str {
        role_label_for(role).get()
    }
    fn tag_label(&self, id: usize) -> &'static str {
        match CHAMPIONS[id].tags[0] {
            "Fighter" => self.t(Fighter),
            "Mage" => self.t(Mage),
            "Tank" => self.t(Tank),
            "Marksman" => self.t(Marksman),
            "Support" => self.t(Support),
            "Assassin" => self.t(Assassin),
            other => other,
        }
    }
    fn name(&self, id: Option<usize>) -> &'static str {
        match id {
            None => self.t(Unknown),
            Some(i) => CHAMPIONS[i].en,
        }
    }
    fn start_lcu_polling(&mut self, cx: &mut Context<Self>) {
        if self.lcu_polling {
            return;
        }
        self.lcu_polling = true;
        let mut prev_status = self.lcu_status;
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            loop {
                let (status, snap, delay_ms) =
                    bg.spawn(async move { lcu::poll_once(prev_status) }).await;
                prev_status = status;
                let alive = this
                    .update(cx, |lab, cx| {
                        let mut dirty = lab.lcu_status != status;
                        lab.lcu_status = status;
                        match snap {
                            Some(next) if lab.last_lcu_snapshot.as_ref() != Some(&next) => {
                                lab.board.apply_lcu_snapshot(&next);
                                lab.last_lcu_snapshot = Some(next);
                                dirty = true;
                            }
                            None if status != LcuStatus::InChampSelect
                                && lab.last_lcu_snapshot.is_some() =>
                            {
                                lab.last_lcu_snapshot = None;
                                lab.board.clear_lcu_live_state();
                                dirty = true;
                            }
                            _ => (),
                        }
                        if dirty {
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !alive {
                    break;
                }
                bg.timer(Duration::from_millis(delay_ms)).await;
            }
        })
        .detach();
    }
    fn sync_meta_builds(&mut self, cx: &mut Context<Self>) {
        if self.syncing_meta {
            return;
        }
        let Some(base_url) = player_client::resolve_proxy_url(self.settings.proxy_url.as_deref())
        else {
            return;
        };
        let platform = self.settings.default_platform;
        self.syncing_meta = true;
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let sample = bg
                .spawn(async move {
                    let body = player_client::fetch_meta_builds(&base_url, platform)?;
                    crate::builds_pack::save_verified(&body)
                })
                .await;
            let _ = this.update(cx, |lab, cx| {
                lab.syncing_meta = false;
                if let Some(pack) = sample {
                    lab.board.set_core_sample(pack);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn filter_label(&self, filter: DraftFilter) -> &'static str {
        match filter {
            DraftFilter::BestFit => self.t(FilterBestFit),
            DraftFilter::SafeBlind => self.t(FilterSafeBlind),
            DraftFilter::NeedAp => self.t(FilterNeedAp),
            DraftFilter::NeedEngage => self.t(FilterNeedEngage),
            DraftFilter::TankShred => self.t(FilterTankShred),
            DraftFilter::MyPool => self.t(FilterMyPool),
        }
    }
    fn archetype_label(&self, arch: CompArchetype) -> &'static str {
        match arch {
            CompArchetype::HardEngage => self.t(ArchHardEngage),
            CompArchetype::FrontToBack => self.t(ArchFrontToBack),
            CompArchetype::Pick => self.t(ArchPick),
            CompArchetype::PokeSiege => self.t(ArchPokeSiege),
            CompArchetype::SplitPush => self.t(ArchSplitPush),
            CompArchetype::ProtectCarry => self.t(ArchProtectCarry),
            CompArchetype::Balanced => self.t(ArchBalanced),
        }
    }
    fn warning_label(&self, warning: CompWarning) -> &'static str {
        warning_label_for(warning).get()
    }
    fn damage_label(&self, dmg: DamageKind) -> &'static str {
        damage_label_for(dmg).get()
    }
    fn reason_text(&self, reason: DraftReason) -> String {
        format_reason_text(reason)
    }
    fn risk_text(&self, risk: DraftRisk) -> String {
        format_risk_text(risk)
    }
    fn champ_tooltip_builder(
        &self,
        blue: bool,
        role: Role,
        champ_id: usize,
        note: Option<&'static str>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let draft = self.board.draft.clone();
        let bans = self.board.ban_mask();
        let palette = self.palette();
        move |_window: &mut Window, cx: &mut App| {
            let pick = draft
                .evaluate_pick(blue, role, champ_id, &bans, None)
                .unwrap_or_else(|| draft_core::DraftPick {
                    id: champ_id,
                    fit_score: 50,
                    breakdown: draft_core::ScoreBreakdown {
                        comp: 50,
                        counter: 50,
                        synergy: 50,
                        viability: 50,
                    },
                    share: CHAMPIONS[champ_id].rates[role as usize],
                    observed: 0,
                    damage: champion_profile(champ_id).damage_kind(),
                    reasons: Vec::new(),
                    risks: Vec::new(),
                });
            let delta = draft.preview_pick(blue, role, champ_id);
            cx.new(|_| ChampTooltipView {
                palette,
                blue,
                role,
                champ_id,
                pick,
                delta,
                note,
            })
            .into()
        }
    }
    fn ban_reason_short(&self, reason: BanReason) -> String {
        match reason {
            BanReason::DeniesEnemyDuo(id) => format!("Breaks {} duo", self.name(Some(id))),
            BanReason::DeniesEnemyComp => "Denies enemy comp enabler".to_owned(),
            BanReason::CountersYourPick(id) => format!("Counters your {}", self.name(Some(id))),
            BanReason::ThreatensYourCarry(id) => format!("Threatens {}", self.name(Some(id))),
            BanReason::ShutsDownYourDive(id) => format!("Stops {} dive", self.name(Some(id))),
            BanReason::HighMetaThreat => "High meta priority".to_owned(),
            BanReason::TargetsEnemyOpenRole(id) => {
                format!("Open-role counter to {}", self.name(Some(id)))
            }
        }
    }
    fn gameplan_text(&self) -> Option<String> {
        let wp = self.board.win_plan?;
        let phase_str = match wp.phase {
            GamePhase::EarlyTempo => "Play for early tempo & plates",
            GamePhase::MidSpike => "Force mid-game objective fights",
            GamePhase::LateScaling => "Scale safely into late teamfights",
            GamePhase::EvenCurve => "Trade objectives on an even curve",
        };
        let enemy_str = match wp.enemy_focus {
            EnemyFocus::WatchEngage => "respect their hard engage",
            EnemyFocus::WatchDive => "peel against their dive threat",
            EnemyFocus::WatchPoke => "avoid getting poked off objectives",
            EnemyFocus::WatchFrontline => "kite & shred their frontline",
            EnemyFocus::WatchScaling => "close before they outscale",
        };
        Some(format!(
            "{phase_str} ({}) — {enemy_str}.",
            self.archetype_label(wp.style)
        ))
    }
    fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(
            self.update_status,
            UpdateStatus::Checking | UpdateStatus::Downloading(_) | UpdateStatus::Installing(_)
        ) {
            return;
        }
        if manual {
            self.update_status = UpdateStatus::Checking;
            self.update_opened_installer = false;
            cx.notify();
        }
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let status = bg.spawn(async { updater::check_latest() }).await;
            let _ = this.update(cx, |lab, cx| {
                match status {
                    UpdateStatus::Error(_) if !manual => {
                        if !matches!(lab.update_status, UpdateStatus::Available(_)) {
                            lab.update_status = UpdateStatus::Idle;
                        }
                    }
                    UpdateStatus::Available(_) => {
                        lab.update_dismissed = false;
                        lab.update_status = status;
                    }
                    other => {
                        lab.update_status = other;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn start_update_download(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.update_status,
            UpdateStatus::Downloading(_) | UpdateStatus::Installing(_)
        ) {
            return;
        }
        let Some(update) = self.update_status.available_update().cloned() else {
            return;
        };
        if update.download_url.is_none() || update.sha256.is_none() {
            cx.open_url(&update.release_url);
            return;
        }
        self.update_status = UpdateStatus::Downloading(update.clone());
        self.update_opened_installer = false;
        cx.notify();
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let dl_update = update.clone();
            let dl_res = bg
                .spawn(async move { updater::download_and_verify(&dl_update) })
                .await;
            let path = match dl_res {
                Ok(p) => p,
                Err(msg) => {
                    let _ = this.update(cx, |lab, cx| {
                        lab.update_status = UpdateStatus::Error(msg);
                        cx.notify();
                    });
                    return;
                }
            };
            let _ = this.update(cx, |lab, cx| {
                lab.update_status = UpdateStatus::Installing(update.clone());
                cx.notify();
            });
            let install_path = path.clone();
            let install_res = bg
                .spawn(async move { updater::install_and_restart(&install_path) })
                .await;
            match install_res {
                Ok(InstallOutcome::Restarting) => {
                    bg.timer(Duration::from_millis(250)).await;
                    cx.update(|app| app.quit());
                }
                Ok(InstallOutcome::OpenedInstaller) => {
                    let _ = this.update(cx, |lab, cx| {
                        lab.update_opened_installer = true;
                        lab.update_status = UpdateStatus::Ready {
                            update,
                            installer_path: path,
                        };
                        cx.notify();
                    });
                }
                Err(msg) => {
                    let _ = this.update(cx, |lab, cx| {
                        lab.update_status = UpdateStatus::Error(msg);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
    fn open_ready_installer(&mut self, cx: &mut Context<Self>) {
        let (update, path, fallback_url) = match &self.update_status {
            UpdateStatus::Ready {
                update,
                installer_path,
            } => (
                update.clone(),
                installer_path.clone(),
                update.release_url.clone(),
            ),
            _ => return,
        };
        self.update_status = UpdateStatus::Installing(update.clone());
        cx.notify();
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let install_path = path.clone();
            let res = bg
                .spawn(async move { updater::install_and_restart(&install_path) })
                .await;
            match res {
                Ok(InstallOutcome::Restarting) => {
                    bg.timer(Duration::from_millis(250)).await;
                    cx.update(|app| app.quit());
                }
                Ok(InstallOutcome::OpenedInstaller) => {
                    let _ = this.update(cx, |lab, cx| {
                        lab.update_opened_installer = true;
                        lab.update_status = UpdateStatus::Ready {
                            update,
                            installer_path: path,
                        };
                        cx.notify();
                    });
                }
                Err(msg) => {
                    let _ = this.update(cx, |lab, cx| {
                        lab.update_status = UpdateStatus::Error(msg);
                        cx.open_url(&fallback_url);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
    fn update_banner(&self, compact: bool, cx: &mut Context<Self>) -> Option<Div> {
        if self.update_dismissed {
            return None;
        }
        let update = self.update_status.available_update()?;
        let p = self.palette();
        let tab_enabled = !self.board.settings;
        let is_downloading = matches!(self.update_status, UpdateStatus::Downloading(_));
        let is_installing = matches!(self.update_status, UpdateStatus::Installing(_));
        let is_busy = is_downloading || is_installing;
        let is_ready = matches!(self.update_status, UpdateStatus::Ready { .. });
        let release_url = update.release_url.clone();
        let message = if is_installing {
            if compact {
                format!("Installing v{}…", update.version)
            } else {
                format!("Installing v{} & restarting…", update.version)
            }
        } else if is_downloading {
            if compact {
                format!("Downloading v{}…", update.version)
            } else {
                format!("Downloading Chercio v{}…", update.version)
            }
        } else if is_ready {
            if self.update_opened_installer {
                if compact {
                    format!("v{} ready (opened)", update.version)
                } else {
                    format!("Chercio v{} verified — installer opened", update.version)
                }
            } else if compact {
                format!("v{} ready", update.version)
            } else {
                format!("Chercio v{} verified — ready to install", update.version)
            }
        } else if compact {
            format!("v{} available", update.version)
        } else {
            format!("Chercio v{} is available", update.version)
        };
        let action_label = if is_installing {
            self.t(UpdateInstallingBtn).to_owned()
        } else if is_downloading {
            self.t(UpdateDownloadingBtn).to_owned()
        } else if is_ready {
            self.t(UpdateOpenInstallerBtn).to_owned()
        } else if compact {
            self.t(UpdateDownloadBtn).to_owned()
        } else {
            format!("{} v{}", self.t(UpdateDownloadBtn), update.version)
        };
        Some(
            row()
                .w_full()
                .flex_none()
                .px(px(if compact { 12. } else { 20. }))
                .py(px(7.))
                .bg(rgb(p.surface))
                .border_b_1()
                .border_color(rgb(p.accent_border))
                .justify_between()
                .gap_2()
                .child(
                    row()
                        .min_w_0()
                        .gap_2()
                        .child(dot(p.brand_spark, 7.))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .text_ellipsis()
                                .child(message),
                        )
                        .when(!compact && !is_busy && !is_ready, |d| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(format!("Current v{CURRENT_VERSION}")),
                            )
                        }),
                )
                .child(
                    row()
                        .flex_none()
                        .gap(px(6.))
                        .child(
                            row()
                                .id("update-banner-action")
                                .when(tab_enabled && !is_busy, |d| d.tab_index(0))
                                .when(!tab_enabled || is_busy, |d| d.tab_stop(false))
                                .role(gpui::Role::Button)
                                .h(px(26.))
                                .px(px(10.))
                                .rounded_md()
                                .bg(rgb(if is_busy {
                                    p.surface_hover
                                } else {
                                    p.primary_fill
                                }))
                                .border_1()
                                .border_color(rgb(if is_busy { p.border } else { p.primary_fill }))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(if is_busy { p.muted } else { p.primary_text }))
                                .when(!is_busy, |d| {
                                    d.cursor_pointer()
                                        .hover(move |s| s.bg(rgb(p.primary_hover)))
                                        .focus_visible(move |s| s.border_color(rgb(p.text)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if is_ready {
                                                this.open_ready_installer(cx);
                                            } else {
                                                this.start_update_download(cx);
                                            }
                                        }))
                                })
                                .child(action_label),
                        )
                        .when(!compact, |d| {
                            d.child(
                                row()
                                    .id("update-banner-notes")
                                    .when(tab_enabled, |b| b.tab_index(0))
                                    .when(!tab_enabled, |b| b.tab_stop(false))
                                    .role(gpui::Role::Button)
                                    .h(px(26.))
                                    .px(px(8.))
                                    .rounded_md()
                                    .bg(rgb(p.bg))
                                    .border_1()
                                    .border_color(rgb(p.border))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.muted))
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                                    })
                                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        cx.open_url(&release_url);
                                    }))
                                    .child(format!("{} ↗", self.t(UpdateReleaseNotesBtn))),
                            )
                        })
                        .child(
                            row()
                                .id("update-banner-dismiss")
                                .when(tab_enabled, |b| b.tab_index(0))
                                .when(!tab_enabled, |b| b.tab_stop(false))
                                .role(gpui::Role::Button)
                                .aria_label(self.t(UpdateDismissAria))
                                .size(px(24.))
                                .justify_center()
                                .rounded_md()
                                .text_sm()
                                .text_color(rgb(p.muted))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                                .focus_visible(move |s| s.border_1().border_color(rgb(p.accent)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.update_dismissed = true;
                                    cx.notify();
                                }))
                                .child("×"),
                        ),
                ),
        )
    }
    fn save_proxy_url(&mut self, cx: &mut Context<Self>) {
        let raw = self.proxy_input.read(cx).text().trim().to_owned();
        if raw.is_empty() {
            self.settings.proxy_url = None;
            if self.persist {
                cache::save_settings(&self.settings);
            }
            self.proxy_feedback = Some((true, ProxySaved));
            cx.notify();
            return;
        }
        if let Some(valid) = player_client::validate_proxy_url(&raw) {
            self.settings.proxy_url = Some(valid);
            if self.persist {
                cache::save_settings(&self.settings);
            }
            self.proxy_feedback = Some((true, ProxySaved));
        } else {
            self.proxy_feedback = Some((false, ProxyInvalidUrl));
        }
        cx.notify();
    }
    fn trigger_lcu_import(&mut self, cx: &mut Context<Self>) {
        if self.importing_lcu {
            return;
        }
        let Some(build) = self.board.active_build.clone() else {
            return;
        };
        self.importing_lcu = true;
        self.lcu_import_feedback = None;
        self.lcu_import_gen = self.lcu_import_gen.wrapping_add(1);
        let import_gen = self.lcu_import_gen;
        cx.notify();
        let swap_spells = self.settings.swap_spells;
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let result = bg
                .spawn(async move { lcu::import_build(&build, swap_spells) })
                .await;
            let _ = this.update(cx, |lab, cx| {
                lab.importing_lcu = false;
                let (msg, is_err) = match result {
                    Ok(report)
                        if report.runes_ok
                            && report.items_ok
                            && report.spells == lcu::SpellsImportState::Imported =>
                    {
                        (lab.t(ImportedToLolMsg).to_owned(), false)
                    }
                    Ok(report)
                        if report.runes_ok
                            && report.items_ok
                            && report.spells == lcu::SpellsImportState::NotInChampSelect =>
                    {
                        (lab.t(ImportedNoSpellsMsg).to_owned(), false)
                    }
                    Ok(report) if report.runes_ok && !report.items_ok => {
                        (lab.t(ImportedRunesOnlyMsg).to_owned(), true)
                    }
                    Ok(report) if !report.runes_ok && report.items_ok => {
                        (lab.t(ImportedItemsOnlyMsg).to_owned(), true)
                    }
                    Ok(_) => (lab.t(ImportedPartialMsg).to_owned(), true),
                    Err(lcu::LcuImportError::ClientNotRunning) => {
                        (lab.t(ImportNeedClientMsg).to_owned(), true)
                    }
                    Err(_) => (lab.t(ImportFailedMsg).to_owned(), true),
                };
                lab.lcu_import_feedback = Some((msg, is_err));
                cx.notify();
            });
            bg.timer(Duration::from_millis(3500)).await;
            let _ = this.update(cx, |lab, cx| {
                if lab.lcu_import_gen == import_gen {
                    lab.lcu_import_feedback = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn flash_copied(&mut self, is_build: bool, cx: &mut Context<Self>) {
        if is_build {
            self.copied_build = true;
        } else {
            self.copied_draft = true;
        }
        cx.notify();
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            bg.timer(std::time::Duration::from_millis(1600)).await;
            let _ = this.update(cx, |lab, cx| {
                if is_build {
                    lab.copied_build = false;
                } else {
                    lab.copied_draft = false;
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn guide_visible(&self) -> bool {
        self.show_guide
            || (!self.guide_dismissed && self.board.draft.picks().iter().all(Option::is_none))
    }
    fn dispatch(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        self.copied_draft = false;
        self.copied_build = false;
        if action == Action::Resize {
            window.resize(dimensions(window.viewport_size().width >= px(820.)));
        }
        self.animate = matches!(
            action,
            Action::Expand(_) | Action::Open(_) | Action::OpenBan(_)
        ) && std::env::var_os("CHERCIO_REDUCED_MOTION").is_none();
        let before_editing = self.board.editing;
        let before_settings = self.board.settings;
        self.board.apply(action);
        if let Action::SetTheme(mode) = action {
            self.settings.theme = mode;
            if self.persist {
                cache::save_settings(&self.settings);
            }
        }
        if before_editing != self.board.editing {
            self.query.clear();
            self.page = 0;
            if self.board.editing.is_some() {
                window.focus(&self.search_focus, cx);
            } else {
                window.focus(&self.focus, cx);
            }
        }
        if before_settings != self.board.settings {
            if !self.board.settings {
                self.proxy_feedback = None;
            }
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }
    pub(super) fn button(
        &self,
        id: impl Into<ElementId>,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_primary = matches!(action, Action::Accept(_));
        self.button_with_style(id, action, is_primary, cx)
    }
    pub(super) fn primary_button(
        &self,
        id: impl Into<ElementId>,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.button_with_style(id, action, true, cx)
    }
    fn button_with_style(
        &self,
        id: impl Into<ElementId>,
        action: Action,
        is_primary: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let is_solid = match action {
            Action::Accept(_) => true,
            Action::SetFilter(f) => f == self.board.filter,
            Action::InspectBuild(id) => {
                self.board.right_tab == DraftRightTab::Build
                    && self
                        .board
                        .active_build
                        .as_ref()
                        .is_some_and(|b| b.champ_id == id)
            }
            Action::Select(r) => r == self.board.role,
            Action::SetRightTab(t) => t == self.board.right_tab,
            Action::Settings => self.board.settings,
            _ => false,
        };
        let tab_enabled = !self.board.settings;
        row()
            .id(id)
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .justify_center()
            .rounded_md()
            .px_2()
            .py_1()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .cursor_pointer()
            .hover(move |s| {
                if is_primary {
                    s.bg(rgb(p.primary_hover))
                        .border_color(rgb(p.primary_hover))
                } else if is_solid {
                    s.bg(rgb(p.accent_hover)).border_color(rgb(p.accent_hover))
                } else {
                    s.bg(rgb(p.surface_hover))
                }
            })
            .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
            .on_click(cx.listener(move |this, _, w, cx| this.dispatch(action, w, cx)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.dispatch(action, w, cx);
                    cx.stop_propagation()
                }
            }))
    }
    fn popover_button(
        &self,
        id: impl Into<ElementId>,
        action: Action,
        hover_bg: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        row()
            .id(id)
            .tab_index(0)
            .role(gpui::Role::Button)
            .justify_center()
            .rounded_md()
            .px_2()
            .py_1()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(hover_bg)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
            .on_click(cx.listener(move |this, _, w, cx| this.dispatch(action, w, cx)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.dispatch(action, w, cx);
                    cx.stop_propagation()
                }
            }))
    }
    fn portrait(&self, id: usize, edge: f32, cx: &App) -> Div {
        let image = portraits::get(&mut self.icons.borrow_mut(), id, cx);
        div()
            .size(px(edge))
            .flex_none()
            .rounded_lg()
            .overflow_hidden()
            .child(img(image).size_full())
    }
    fn signal_chip(
        &self,
        id_key: (&'static str, usize),
        champ_id: Option<usize>,
        label: &'static str,
        tooltip_text: String,
        tone: SignalTone,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let (bg, border, fg) = match tone {
            SignalTone::Risk => (p.red_soft, p.red_border, p.red),
            SignalTone::Accent => (p.accent_soft, p.accent_border, p.accent),
            SignalTone::Neutral => (p.surface, p.border, p.text),
        };
        row()
            .id(id_key)
            .h(px(22.))
            .px(px(if champ_id.is_some() { 4. } else { 7. }))
            .pr(px(7.))
            .gap(px(4.))
            .items_center()
            .rounded_full()
            .bg(rgb(bg))
            .border_1()
            .border_color(rgb(border))
            .tooltip(move |_, cx| {
                cx.new(|_| TextTooltip {
                    text: tooltip_text.clone(),
                    bg: p.elevated,
                    border: p.border,
                    fg: p.text,
                })
                .into()
            })
            .when_some(champ_id, |d, id| {
                d.child(
                    div()
                        .size(px(16.))
                        .flex_none()
                        .rounded_full()
                        .overflow_hidden()
                        .child(self.portrait(id, 16., cx)),
                )
            })
            .when(tone == SignalTone::Risk && champ_id.is_none(), |d| {
                d.child(dot(p.red, 4.))
            })
            .child(
                div()
                    .text_size(rems(11.5 / 16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(fg))
                    .child(label),
            )
    }
    fn mini_signal_pill(
        &self,
        champ_id: Option<usize>,
        label: &'static str,
        is_risk: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let (bg, border, fg) = if is_risk {
            (p.red_soft, p.red_border, p.red)
        } else {
            (p.surface, p.border, p.muted)
        };
        row()
            .flex_none()
            .h(px(20.))
            .px(px(if champ_id.is_some() { 3. } else { 6. }))
            .pr(px(6.))
            .gap(px(4.))
            .items_center()
            .rounded_full()
            .bg(rgb(bg))
            .border_1()
            .border_color(rgb(border))
            .when_some(champ_id, |d, id| {
                d.child(
                    div()
                        .size(px(14.))
                        .flex_none()
                        .rounded_full()
                        .overflow_hidden()
                        .child(self.portrait(id, 14., cx)),
                )
            })
            .child(
                div()
                    .text_size(rems(11. / 16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(fg))
                    .child(label),
            )
    }
    fn team_side_bans(&self, start: usize, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let is_blue = start == 0;
        let (team_lbl, color, soft, border_tint) = if is_blue {
            (Blue, p.blue, p.blue_soft, p.blue_border)
        } else {
            (Red, p.red, p.red_soft, p.red_border)
        };
        let tile_edge = if compact { 22. } else { 26. };
        let mut strip = row().gap(px(4.));
        for offset in 0..5 {
            let idx = start + offset;
            let banned = self.board.bans[idx];
            let empty_bg = if self.board.theme == ThemeMode::Light {
                p.bg
            } else {
                p.elevated
            };
            let mut tile = self
                .button(("ban", idx), Action::OpenBan(idx), cx)
                .aria_label(format!(
                    "{} {} {} {}",
                    self.t(team_lbl),
                    self.t(BanSlot),
                    offset + 1,
                    self.name(banned)
                ))
                .size(px(tile_edge))
                .p_0()
                .relative()
                .rounded_md()
                .overflow_hidden()
                .border_color(rgb(if banned.is_some() {
                    border_tint
                } else {
                    p.border
                }))
                .bg(rgb(if banned.is_some() { soft } else { empty_bg }));
            if let Some(id) = banned {
                tile = tile
                    .child(
                        div()
                            .size_full()
                            .opacity(0.55)
                            .child(self.portrait(id, tile_edge, cx)),
                    )
                    .child(ban_slash(color));
            } else {
                tile = tile.child(div().text_xs().text_color(rgb(p.muted)).child("+"));
            }
            strip = strip.child(tile);
        }
        row()
            .justify_between()
            .items_center()
            .px(px(8.))
            .py(px(5.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                div()
                    .text_size(rems(11. / 16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(self.t(BansTitle)),
            )
            .child(strip)
    }
    fn team(&self, first: usize, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let is_blue = first == 0;
        let is_my_team = is_blue == self.board.blue;
        let (side_label, badge_text, color, soft, border_tint) = if is_blue {
            (Blue, self.t(BlueBadge), p.blue, p.blue_soft, p.blue_border)
        } else {
            (Red, self.t(RedBadge), p.red, p.red_soft, p.red_border)
        };
        let header_title = if is_my_team {
            self.t(YourTeamTitle)
        } else {
            self.t(EnemyTeamTitle)
        };
        let picks = self.board.draft.picks();
        let count = picks[first..first + 5].iter().flatten().count();
        let pips = row().gap(px(3.)).children((first..first + 5).map(|idx| {
            let filled = picks[idx].is_some();
            div()
                .w(px(7.))
                .h(px(4.))
                .rounded_full()
                .bg(rgb(if filled { color } else { p.border }))
        }));
        let badge = row()
            .justify_between()
            .items_center()
            .mb(px(2.))
            .child(
                row()
                    .gap(px(6.))
                    .items_center()
                    .child(
                        div()
                            .size(px(18.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(is_blue, |d| d.rounded_full())
                            .when(!is_blue, |d| d.rounded_sm())
                            .bg(rgb(soft))
                            .border_1()
                            .border_color(rgb(border_tint))
                            .text_size(rems(11. / 16.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(color))
                            .child(badge_text),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .child(header_title),
                    )
                    .child(
                        div()
                            .text_size(rems(11. / 16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(color))
                            .child(self.t(if is_blue { SideBlueShort } else { SideRedShort })),
                    ),
            )
            .child(
                row().gap(px(5.)).items_center().child(pips).child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(format!("{count}/5")),
                ),
            );
        let mut slots = column().gap(px(5.)).when(compact, |d| d.flex_row().gap_1());
        for i in first..first + 5 {
            let pick = picks[i];
            let role = ROLES[i % 5];
            let is_my_slot = is_blue == self.board.blue && role == self.board.role;
            let hover_champ = (pick.is_none() && is_my_slot)
                .then_some(self.board.lcu_hover)
                .flatten();
            let display_champ = pick.or(hover_champ);
            let is_next = pick.is_none() && hover_champ.is_none() && is_my_slot;
            let is_my_filled = pick.is_some() && is_my_slot;
            let mut slot = self
                .button(("slot", i), Action::Open(i), cx)
                .when_some(display_champ, |d, id| {
                    d.tooltip(self.champ_tooltip_builder(is_blue, role, id, None))
                })
                .aria_label(format!(
                    "{} {} {}",
                    self.t(side_label),
                    self.role(role),
                    self.name(display_champ)
                ))
                .justify_start()
                .rounded_lg()
                .h(px(if compact { 50. } else { 58. }))
                .when(compact, |d| d.flex_1().px_0().justify_center())
                .when(display_champ.is_none(), |d| {
                    d.bg(rgb(soft)).border_color(rgb(border_tint))
                })
                .when(pick.is_some() && !compact, |d| {
                    d.border_l_2()
                        .border_color(rgb(p.border))
                        .bg(rgb(p.surface))
                        .shadow_xs()
                })
                .when(hover_champ.is_some() && !compact, |d| {
                    d.bg(rgb(soft)).border_color(rgb(p.accent_border))
                })
                .when(
                    (is_next || is_my_filled || hover_champ.is_some()) && !compact,
                    |d| {
                        d.border_l_2()
                            .border_color(rgb(p.accent_border))
                            .shadow_sm()
                    },
                );
            let edge = 38.;
            slot = slot.child(if let Some(id) = display_champ {
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .when(!compact, |d| {
                        d.child(div().w(px(2.)).h(px(30.)).mr(px(6.)).rounded_full().bg(rgb(
                            if hover_champ.is_some() {
                                p.accent
                            } else {
                                color
                            },
                        )))
                    })
                    .child(self.portrait(id, edge, cx))
            } else {
                div()
                    .size(px(edge))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(color))
                    .text_2xl()
                    .child("+")
            });
            if !compact {
                let dmg_chip = pick.map(|id| {
                    let dk = champion_profile(id).damage_kind();
                    let (txt, is_ap) = match dk {
                        DamageKind::Physical => ("AD", false),
                        DamageKind::Magic => ("AP", true),
                        DamageKind::Hybrid => ("HYB", false),
                    };
                    div()
                        .px(px(4.))
                        .py(px(1.))
                        .rounded_sm()
                        .text_size(rems(10.5 / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .bg(rgb(if is_ap { p.blue_soft } else { p.accent_soft }))
                        .text_color(rgb(if is_ap { p.blue } else { p.muted }))
                        .child(txt)
                });
                let slot_title = if let Some(id) = display_champ {
                    self.name(Some(id)).to_owned()
                } else if is_my_slot {
                    format!("{} {}", self.t(PickSlotPrompt), self.role(role))
                } else {
                    self.role(role).to_owned()
                };
                slot = slot.child(if display_champ.is_none() {
                    row()
                        .flex_1()
                        .min_w_0()
                        .justify_between()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            row()
                                .min_w_0()
                                .gap(px(6.))
                                .items_center()
                                .child(lane_icon(role, 13., color))
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_sm()
                                        .font_weight(if is_my_slot {
                                            FontWeight::MEDIUM
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(rgb(if is_my_slot { p.text } else { p.muted }))
                                        .text_ellipsis()
                                        .child(slot_title),
                                ),
                        )
                        .when(is_my_slot, |d| {
                            d.child(
                                div()
                                    .flex_none()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .rounded_sm()
                                    .bg(rgb(p.primary_fill))
                                    .text_size(rems(10.5 / 16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.primary_text))
                                    .child(self.t(YouSlotBadge)),
                            )
                        })
                        .into_any_element()
                } else {
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_0()
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    row()
                                        .gap(px(4.))
                                        .child(lane_icon(role, 11., p.muted))
                                        .child(
                                            div()
                                                .text_color(rgb(p.muted))
                                                .text_size(rems(11.5 / 16.))
                                                .child(self.role(role)),
                                        ),
                                )
                                .child(
                                    row()
                                        .gap(px(5.))
                                        .items_center()
                                        .when_some(dmg_chip, |d, chip| d.child(chip))
                                        .when(hover_champ.is_some(), |d| {
                                            d.child(
                                                div()
                                                    .px(px(4.))
                                                    .py(px(1.))
                                                    .rounded_sm()
                                                    .bg(rgb(p.accent_soft))
                                                    .text_size(rems(10.5 / 16.))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(p.accent))
                                                    .child(self.t(HoveringBadge)),
                                            )
                                        })
                                        .when(is_my_slot, |d| {
                                            d.child(
                                                div()
                                                    .px(px(5.))
                                                    .py(px(1.))
                                                    .rounded_sm()
                                                    .bg(rgb(p.primary_fill))
                                                    .text_size(rems(10.5 / 16.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(p.primary_text))
                                                    .child(self.t(YouSlotBadge)),
                                            )
                                        })
                                        .when(pick.is_some(), |d| {
                                            let tab_enabled = !self.board.settings;
                                            let slot_name = self.name(pick);
                                            d.child(
                                                row()
                                                    .id(("slot-clear", i))
                                                    .when(tab_enabled, |b| b.tab_index(0))
                                                    .when(!tab_enabled, |b| b.tab_stop(false))
                                                    .role(gpui::Role::Button)
                                                    .aria_label(format!(
                                                        "{} {slot_name}",
                                                        self.t(ClearSlot)
                                                    ))
                                                    .size(px(22.))
                                                    .justify_center()
                                                    .rounded_md()
                                                    .border_1()
                                                    .border_color(rgb(p.surface))
                                                    .text_xs()
                                                    .text_color(rgb(p.muted))
                                                    .cursor_pointer()
                                                    .hover(move |s| {
                                                        s.bg(rgb(p.red_soft))
                                                            .border_color(rgb(p.red_border))
                                                            .text_color(rgb(p.red))
                                                    })
                                                    .focus_visible(move |s| {
                                                        s.border_color(rgb(p.accent))
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.board.apply(Action::Open(i));
                                                        this.board.apply(Action::Pick(None));
                                                        cx.notify();
                                                    }))
                                                    .on_key_down(cx.listener(
                                                        move |this, e: &KeyDownEvent, _, cx| {
                                                            if matches!(
                                                                e.keystroke.key.as_str(),
                                                                "enter" | "space"
                                                            ) {
                                                                cx.stop_propagation();
                                                                this.board.apply(Action::Open(i));
                                                                this.board
                                                                    .apply(Action::Pick(None));
                                                                cx.notify();
                                                            }
                                                        },
                                                    ))
                                                    .child("×"),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .text_ellipsis()
                                .child(slot_title),
                        )
                        .into_any_element()
                });
            }
            slots = slots.child(slot);
        }

        let mut col = column()
            .min_w_0()
            .gap(px(6.))
            .when(!compact, |d| d.w_full())
            .child(badge)
            .child(slots);

        if !compact {
            let show_bans = self.show_bans || self.board.has_bans();
            if show_bans {
                col = col.child(self.team_side_bans(first, false, cx));
            }
            let prof = if is_blue {
                &self.board.blue_profile
            } else {
                &self.board.red_profile
            };
            let ad_w = if prof.picked == 0 {
                0.
            } else {
                (f32::from(prof.ad_pct) / 100.).clamp(0., 1.)
            };
            let ap_w = if prof.picked == 0 {
                0.
            } else {
                (f32::from(prof.ap_pct) / 100.).clamp(0., 1.)
            };
            let mut summary = column()
                .p(px(9.))
                .gap(px(6.))
                .rounded_lg()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    row()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .px(px(6.))
                                .py(px(1.))
                                .rounded_sm()
                                .bg(rgb(soft))
                                .border_1()
                                .border_color(rgb(border_tint))
                                .text_size(rems(11. / 16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(color))
                                .child(self.archetype_label(prof.archetype)),
                        )
                        .child(
                            div()
                                .text_size(rems(11. / 16.))
                                .text_color(rgb(p.muted))
                                .child(if prof.picked == 0 {
                                    "—".to_owned()
                                } else {
                                    format!("AD {}% · AP {}%", prof.ad_pct, prof.ap_pct)
                                }),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(5.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(rgb(p.border))
                        .flex()
                        .when(prof.picked > 0, |d| {
                            d.child(div().h_full().w(relative(ad_w)).bg(rgb(p.text)))
                                .child(div().h_full().w(relative(ap_w)).bg(rgb(p.blue)))
                        }),
                );
            if !prof.warnings.is_empty() {
                let mut wrow = row().flex_wrap().gap(px(4.));
                for &w in &prof.warnings {
                    wrow = wrow.child(
                        row()
                            .gap(px(4.))
                            .px(px(6.))
                            .py(px(2.))
                            .rounded_sm()
                            .bg(rgb(if is_my_team { p.red_soft } else { p.elevated }))
                            .border_1()
                            .border_color(rgb(if is_my_team { p.red_border } else { p.border }))
                            .text_size(rems(11. / 16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if is_my_team { p.red } else { p.muted }))
                            .child(dot(if is_my_team { p.red } else { p.muted }, 4.))
                            .child(self.warning_label(w)),
                    );
                }
                summary = summary.child(wrow);
            }
            col = col.child(summary);
        }
        col
    }
    fn bans_strip(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let tile_edge = if compact { 24. } else { 27. };
        let render_side_bans = |start: usize, is_blue: bool, cx: &mut Context<Self>| {
            let (team_lbl, color, soft, border_tint) = if is_blue {
                (Blue, p.blue, p.blue_soft, p.blue_border)
            } else {
                (Red, p.red, p.red_soft, p.red_border)
            };
            let mut strip = row().gap(px(3.));
            for offset in 0..5 {
                let idx = start + offset;
                let banned = self.board.bans[idx];
                let empty_bg = if self.board.theme == ThemeMode::Light {
                    p.bg
                } else {
                    p.elevated
                };
                let mut tile = self
                    .button(("ban", idx), Action::OpenBan(idx), cx)
                    .aria_label(format!(
                        "{} {} {} {}",
                        self.t(team_lbl),
                        self.t(BanSlot),
                        offset + 1,
                        self.name(banned)
                    ))
                    .size(px(tile_edge))
                    .p_0()
                    .relative()
                    .rounded_md()
                    .overflow_hidden()
                    .border_color(rgb(if banned.is_some() {
                        border_tint
                    } else {
                        empty_bg
                    }))
                    .bg(rgb(if banned.is_some() { soft } else { empty_bg }));
                if let Some(id) = banned {
                    tile = tile
                        .child(
                            div()
                                .size_full()
                                .opacity(0.55)
                                .child(self.portrait(id, tile_edge, cx)),
                        )
                        .child(ban_slash(color));
                } else {
                    tile = tile.child(div().text_xs().text_color(rgb(p.muted)).child("+"));
                }
                strip = strip.child(tile);
            }
            strip
        };
        if compact {
            return column()
                .gap_1()
                .px_2()
                .py_1()
                .rounded_lg()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    row()
                        .justify_between()
                        .child(
                            row()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(p.muted))
                                        .child(self.t(BansTitle)),
                                )
                                .child(render_side_bans(0, true, cx)),
                        )
                        .child(render_side_bans(5, false, cx)),
                );
        }
        row()
            .justify_between()
            .px_3()
            .py(px(6.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                row()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.blue))
                            .child(self.t(BlueBans)),
                    )
                    .child(render_side_bans(0, true, cx)),
            )
            .child(
                row()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(self.t(BansTitle)),
                    )
                    .when(self.board.has_bans(), |d| {
                        d.child(
                            self.button("clear-bans", Action::ClearBans, cx)
                                .h(px(22.))
                                .px(px(6.))
                                .bg(rgb(p.bg))
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .child(self.t(ClearBans)),
                        )
                    }),
            )
            .child(
                row().gap_2().child(render_side_bans(5, false, cx)).child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.red))
                        .child(self.t(RedBans)),
                ),
            )
    }
    fn matchup_strip(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let blue = &self.board.blue_profile;
        let red = &self.board.red_profile;
        let outlook = self.board.outlook.as_ref();

        let axis_row = |label: &'static str, b_val: u8, r_val: u8| {
            let b_frac = (f32::from(b_val) / 100.0).clamp(0.0, 1.0);
            let r_frac = (f32::from(r_val) / 100.0).clamp(0.0, 1.0);
            row()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(24.))
                        .flex_none()
                        .flex()
                        .justify_end()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(format!("{b_val}")),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(5.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(rgb(p.border))
                        .flex()
                        .justify_end()
                        .when(b_frac > 0., |d| {
                            d.child(
                                div()
                                    .h_full()
                                    .w(relative(b_frac))
                                    .rounded_full()
                                    .bg(rgb(p.blue)),
                            )
                        }),
                )
                .child(
                    div()
                        .w(px(if compact { 60. } else { 70. }))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text))
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(5.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(rgb(p.border))
                        .flex()
                        .when(r_frac > 0., |d| {
                            d.child(
                                div()
                                    .h_full()
                                    .w(relative(r_frac))
                                    .rounded_full()
                                    .bg(rgb(p.red)),
                            )
                        }),
                )
                .child(
                    div()
                        .w(px(24.))
                        .flex_none()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(format!("{r_val}")),
                )
        };

        let curve_chip = |lbl: &'static str, b_val: u8, r_val: u8| {
            row()
                .flex_1()
                .justify_between()
                .px_2()
                .py_1()
                .rounded_md()
                .bg(rgb(p.elevated))
                .border_1()
                .border_color(rgb(p.border))
                .text_xs()
                .child(div().text_color(rgb(p.muted)).child(lbl))
                .child(
                    row()
                        .gap_1()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.blue))
                                .child(format!("{b_val}")),
                        )
                        .child(div().text_color(rgb(p.muted)).child("/"))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.red))
                                .child(format!("{r_val}")),
                        ),
                )
        };

        let tab_enabled = !self.board.settings;
        let toggle_btn = row()
            .id("comp-toggle")
            .flex_none()
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_selected(self.comp_expanded)
            .px(px(7.))
            .py(px(2.))
            .rounded_md()
            .bg(rgb(if self.comp_expanded {
                p.accent_soft
            } else {
                p.bg
            }))
            .border_1()
            .border_color(rgb(if self.comp_expanded {
                p.accent_border
            } else {
                p.border
            }))
            .text_size(rems(11.5 / 16.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if self.comp_expanded {
                p.accent
            } else {
                p.muted
            }))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.comp_expanded = !this.comp_expanded;
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.comp_expanded = !this.comp_expanded;
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(if self.comp_expanded {
                format!("{} ▴", self.t(DetailsHide))
            } else {
                format!("{} ▾", self.t(DetailsShow))
            });

        let mut head = row()
            .flex_1()
            .min_w_0()
            .flex_wrap()
            .gap(px(6.))
            .items_center();
        if let Some(ol) = outlook {
            let (edge_lbl, edge_fg, edge_bg, edge_border) = match ol.comp_edge {
                CompMatchupEdge::Favorable => (CompEdgeAhead, p.blue, p.blue_soft, p.blue_border),
                CompMatchupEdge::Even => (CompEdgeEven, p.muted, p.bg, p.border),
                CompMatchupEdge::Unfavorable => (CompEdgeBehind, p.red, p.red_soft, p.red_border),
            };
            head = head.child(
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(2.))
                    .rounded_sm()
                    .bg(rgb(edge_bg))
                    .border_1()
                    .border_color(rgb(edge_border))
                    .text_size(rems(11.5 / 16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(edge_fg))
                    .child(self.t(edge_lbl)),
            );
            for (lbl, edge) in [
                ("Top", ol.top_prio),
                ("JG", ol.jg_tempo),
                ("Mid", ol.mid_prio),
                ("Bot", ol.bot_prio),
            ] {
                if edge == LaneEdge::Unmatched {
                    continue;
                }
                let (sym, fg) = match edge {
                    LaneEdge::Ahead => ("↑", p.blue),
                    LaneEdge::Even => ("=", p.muted),
                    LaneEdge::Behind => ("↓", p.red),
                    LaneEdge::Unmatched => continue,
                };
                head = head.child(
                    row()
                        .gap(px(3.))
                        .px(px(6.))
                        .py(px(2.))
                        .rounded_sm()
                        .bg(rgb(p.bg))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_size(rems(11.5 / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(div().text_color(rgb(p.muted)).child(lbl))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(fg))
                                .child(sym),
                        ),
                );
            }
            if !ol.open_threats.is_empty() {
                head = head.child(
                    div()
                        .ml(px(2.))
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child(self.t(WatchOpenPicks)),
                );
                for &tid in &ol.open_threats {
                    let tname = champ_name_for(tid).to_owned();
                    head = head.child(
                        div()
                            .id(("open-threat", tid))
                            .size(px(20.))
                            .rounded_full()
                            .overflow_hidden()
                            .border_1()
                            .border_color(rgb(p.red_border))
                            .tooltip(move |_, cx| {
                                cx.new(|_| TextTooltip {
                                    text: format!("Watch open pick: {tname}"),
                                    bg: p.elevated,
                                    border: p.border,
                                    fg: p.text,
                                })
                                .into()
                            })
                            .child(self.portrait(tid, 20., cx)),
                    );
                }
            }
        } else {
            head = head.child(
                div()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.t(CompAnalysisTitle)),
            );
        }

        column()
            .px(px(10.))
            .py(px(7.))
            .gap(px(8.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                row()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(head)
                    .child(toggle_btn),
            )
            .when(self.comp_expanded, |d| {
                d.child(
                    column()
                        .gap(px(5.))
                        .pt(px(2.))
                        .child(axis_row(
                            self.t(StatFrontline),
                            blue.frontline,
                            red.frontline,
                        ))
                        .child(axis_row(self.t(StatEngage), blue.engage, red.engage))
                        .child(axis_row(self.t(StatPeel), blue.peel, red.peel))
                        .child(axis_row(self.t(StatCc), blue.cc, red.cc))
                        .child(axis_row(
                            self.t(StatWaveclear),
                            blue.waveclear,
                            red.waveclear,
                        ))
                        .child(
                            row()
                                .gap_2()
                                .pt(px(2.))
                                .child(curve_chip(self.t(EarlyShort), blue.early, red.early))
                                .child(curve_chip(self.t(MidShort), blue.mid, red.mid))
                                .child(curve_chip(self.t(LateShort), blue.late, red.late)),
                        )
                        .when_some(self.gameplan_text(), |c, plan| {
                            c.child(
                                row()
                                    .gap(px(6.))
                                    .px(px(8.))
                                    .py(px(5.))
                                    .rounded_md()
                                    .bg(rgb(p.accent_soft))
                                    .child(dot(p.accent, 5.))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_xs()
                                            .text_color(rgb(p.text))
                                            .child(format!("{}: {plan}", self.t(GameplanTitle))),
                                    ),
                            )
                        }),
                )
            })
    }
    fn draft_command_bar(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let tab_enabled = !self.board.settings;
        let is_blue = self.board.blue;

        let side_btn = |id: &'static str, blue_side: bool, label: Label, cx: &mut Context<Self>| {
            let active = is_blue == blue_side;
            let (fg, bg, border) = if active {
                if blue_side {
                    (p.blue, p.blue_soft, p.blue_border)
                } else {
                    (p.red, p.red_soft, p.red_border)
                }
            } else {
                (p.muted, p.bg, p.bg)
            };
            let dot_col = if blue_side { p.blue } else { p.red };
            row()
                .id(id)
                .when(tab_enabled, |d| d.tab_index(0))
                .when(!tab_enabled, |d| d.tab_stop(false))
                .role(gpui::Role::Button)
                .aria_selected(active)
                .h(px(30.))
                .px(px(10.))
                .gap(px(5.))
                .rounded_md()
                .border_1()
                .border_color(rgb(border))
                .bg(rgb(bg))
                .text_xs()
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(rgb(fg))
                .cursor_pointer()
                .hover(move |s| {
                    if !active {
                        s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                    } else {
                        s
                    }
                })
                .focus_visible(move |s| s.border_color(rgb(p.accent)))
                .on_click(cx.listener(move |this, _, w, cx| {
                    if this.board.blue != blue_side {
                        this.dispatch(Action::Side, w, cx);
                    }
                }))
                .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        if this.board.blue != blue_side {
                            this.dispatch(Action::Side, w, cx);
                        }
                        cx.stop_propagation();
                    }
                }))
                .child(dot(dot_col, 6.))
                .child(self.t(label))
        };

        let side_group = row()
            .flex_none()
            .p(px(2.))
            .gap(px(2.))
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border))
            .child(side_btn("side-blue", true, SideBlueShort, cx))
            .child(side_btn("side-red", false, SideRedShort, cx));

        let mut role_group = row()
            .p(px(2.))
            .gap(px(2.))
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border));
        for role in ROLES {
            let active = role == self.board.role;
            let fg = if active { p.accent_text } else { p.muted };
            role_group = role_group.child(
                self.button(("role", role as usize), Action::Select(role), cx)
                    .aria_label(self.role(role))
                    .aria_selected(active)
                    .h(px(30.))
                    .px(px(if compact { 8. } else { 11. }))
                    .gap(px(5.))
                    .rounded_md()
                    .text_xs()
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .bg(rgb(if active { p.accent_fill } else { p.bg }))
                    .border_color(rgb(if active { p.accent_border } else { p.bg }))
                    .text_color(rgb(fg))
                    .child(lane_icon(role, 12., fg))
                    .when(!compact, |d| d.child(self.role(role))),
            );
        }

        let ban_count = self.board.bans.iter().flatten().count();
        let bans_active = self.show_bans || ban_count > 0;
        let bans_lbl = if ban_count > 0 {
            format!("{} ({ban_count})", self.t(BansTitle))
        } else {
            self.t(BansTitle).to_owned()
        };
        let bans_toggle = row()
            .id("bans-toggle")
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_selected(bans_active)
            .h(px(30.))
            .px(px(10.))
            .rounded_md()
            .bg(rgb(if bans_active { p.accent_soft } else { p.bg }))
            .border_1()
            .border_color(rgb(if bans_active {
                p.accent_border
            } else {
                p.border
            }))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if bans_active { p.accent } else { p.text }))
            .cursor_pointer()
            .hover(move |s| {
                s.bg(rgb(p.surface_hover))
                    .border_color(rgb(p.accent_border))
                    .text_color(rgb(p.text))
            })
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_bans = !this.show_bans;
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.show_bans = !this.show_bans;
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(bans_lbl);

        let copy_btn = row()
            .id("copy-draft")
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_label(self.t(CopyDraft))
            .h(px(30.))
            .px(px(10.))
            .rounded_md()
            .bg(rgb(if self.copied_draft {
                p.accent_soft
            } else {
                p.bg
            }))
            .border_1()
            .border_color(rgb(if self.copied_draft {
                p.accent_border
            } else {
                p.border
            }))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if self.copied_draft { p.accent } else { p.text }))
            .cursor_pointer()
            .hover(move |s| {
                s.bg(rgb(p.surface_hover))
                    .border_color(rgb(p.accent_border))
                    .text_color(rgb(p.text))
            })
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                let summary = this.board.copy_summary_text();
                cx.write_to_clipboard(ClipboardItem::new_string(summary));
                this.flash_copied(false, cx);
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    let summary = this.board.copy_summary_text();
                    cx.write_to_clipboard(ClipboardItem::new_string(summary));
                    this.flash_copied(false, cx);
                    cx.stop_propagation();
                }
            }))
            .child(self.t(if self.copied_draft {
                CopiedDraft
            } else {
                CopyDraft
            }));

        let guide_open = self.guide_visible();
        let guide_tip = self.t(GuideBtn).to_owned();
        let guide_toggle = row()
            .id("guide-toggle")
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_selected(guide_open)
            .aria_label(self.t(GuideBtn))
            .tooltip(move |_, cx| {
                cx.new(|_| TextTooltip {
                    text: guide_tip.clone(),
                    bg: p.elevated,
                    border: p.border,
                    fg: p.text,
                })
                .into()
            })
            .size(px(30.))
            .justify_center()
            .rounded_full()
            .bg(rgb(if guide_open { p.accent_soft } else { p.bg }))
            .border_1()
            .border_color(rgb(if guide_open {
                p.accent_border
            } else {
                p.border
            }))
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(if guide_open { p.accent } else { p.muted }))
            .cursor_pointer()
            .hover(move |s| {
                s.bg(rgb(p.surface_hover))
                    .border_color(rgb(p.accent_border))
                    .text_color(rgb(p.text))
            })
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.guide_visible() {
                    this.show_guide = false;
                    this.guide_dismissed = true;
                } else {
                    this.show_guide = true;
                }
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    if this.guide_visible() {
                        this.show_guide = false;
                        this.guide_dismissed = true;
                    } else {
                        this.show_guide = true;
                    }
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child("?");

        let my_locked = self.board.draft.picks()[self.board.target()];
        let can_import = self.lcu_status != LcuStatus::WaitingForClient
            && (my_locked.is_some() || self.board.lcu_hover.is_some());
        let import_btn = can_import.then(|| {
            let importing = self.importing_lcu;
            row()
                .id("cmd-bar-import")
                .when(tab_enabled && !importing, |d| d.tab_index(0))
                .when(!tab_enabled || importing, |d| d.tab_stop(false))
                .role(gpui::Role::Button)
                .gap(px(5.))
                .h(px(30.))
                .px(px(12.))
                .rounded_md()
                .bg(rgb(p.primary_fill))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(p.primary_text))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(p.primary_hover)))
                .focus_visible(move |s| s.border_1().border_color(rgb(p.text)))
                .on_click(cx.listener(|this, _, _, cx| this.trigger_lcu_import(cx)))
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        this.trigger_lcu_import(cx);
                        cx.stop_propagation();
                    }
                }))
                .child(import_icon(p.primary_text))
                .child(self.t(if importing {
                    ImportingToLolBtn
                } else {
                    ImportShortBtn
                }))
        });

        let mut actions = row()
            .flex_wrap()
            .items_center()
            .gap(px(5.))
            .when_some(import_btn, |d, btn| d.child(btn))
            .child(bans_toggle)
            .when(self.board.can_undo(), |d| {
                d.child(
                    self.button("undo", Action::Undo, cx)
                        .h(px(30.))
                        .px(px(10.))
                        .bg(rgb(p.bg))
                        .border_color(rgb(p.border))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.accent))
                        .child(self.t(Revert)),
                )
            })
            .when(!compact, |d| {
                d.child(div().w(px(1.)).h(px(18.)).mx(px(2.)).bg(rgb(p.divider)))
            })
            .child({
                let mk_danger = |id: &'static str,
                                 action: Action,
                                 lbl: Label,
                                 cx: &mut Context<Self>| {
                    row()
                        .id(id)
                        .when(tab_enabled, |d| d.tab_index(0))
                        .when(!tab_enabled, |d| d.tab_stop(false))
                        .role(gpui::Role::Button)
                        .justify_center()
                        .h(px(30.))
                        .px(px(10.))
                        .rounded_md()
                        .bg(rgb(p.bg))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(rgb(p.red_soft))
                                .border_color(rgb(p.red_border))
                                .text_color(rgb(p.red))
                        })
                        .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
                        .on_click(cx.listener(move |this, _, w, cx| this.dispatch(action, w, cx)))
                        .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                this.dispatch(action, w, cx);
                                cx.stop_propagation();
                            }
                        }))
                        .child(self.t(lbl))
                };
                row()
                    .gap(px(5.))
                    .child(mk_danger("clear", Action::Clear, ClearAll, cx))
                    .child(mk_danger("reset", Action::Reset, ResetBoard, cx))
            })
            .when(!compact, |d| {
                d.child(div().w(px(1.)).h(px(18.)).mx(px(2.)).bg(rgb(p.divider)))
            })
            .child(copy_btn);
        if !compact {
            actions = actions.child(guide_toggle);
        }

        row()
            .w_full()
            .flex_none()
            .justify_between()
            .flex_wrap()
            .gap_2()
            .px_3()
            .py(px(6.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                row()
                    .gap_2()
                    .child(side_group)
                    .when(!compact, |d| {
                        d.child(div().w(px(1.)).h(px(18.)).bg(rgb(p.divider)))
                    })
                    .child(role_group),
            )
            .child(actions)
    }
    fn draft_guide_strip(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let target_pick = self.board.draft.picks()[self.board.target()];
        let tab_enabled = !self.board.settings;

        let step_badge = |num: &'static str, text: &'static str| {
            row()
                .gap(px(5.))
                .child(
                    div()
                        .size(px(16.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(p.accent_soft))
                        .border_1()
                        .border_color(rgb(p.accent_border))
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(p.accent))
                        .child(num),
                )
                .child(div().text_xs().text_color(rgb(p.text)).child(text))
        };

        let dismiss = row()
            .id("guide-dismiss")
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_label(self.t(Close))
            .size(px(22.))
            .justify_center()
            .rounded_md()
            .text_xs()
            .text_color(rgb(p.muted))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_guide = false;
                this.guide_dismissed = true;
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.show_guide = false;
                    this.guide_dismissed = true;
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child("×");

        let content = if let Some(champ_id) = target_pick {
            row()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(dot(p.accent, 6.))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.text))
                        .child(format!(
                            "Drafting {} ({}) — update enemy picks to adapt counters, or open your full Match build.",
                            self.name(Some(champ_id)),
                            self.role(self.board.role)
                        )),
                )
                .when(self.board.right_tab == DraftRightTab::Picks, |d| {
                    d.child(
                        self.button("guide-open-build", Action::InspectBuild(champ_id), cx)
                            .h(px(22.))
                            .px(px(8.))
                            .bg(rgb(p.bg))
                            .border_color(rgb(p.border))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.accent))
                            .child("Open Match build →"),
                    )
                })
        } else {
            row()
                .flex_1()
                .min_w_0()
                .gap_3()
                .flex_wrap()
                .child(step_badge("1", "Click any slot to set picks"))
                .child(div().text_xs().text_color(rgb(p.muted)).child("·"))
                .child(step_badge("2", "Pick your side & lane above"))
                .child(div().text_xs().text_color(rgb(p.muted)).child("·"))
                .child(step_badge("3", "Accept a top pick or inspect Build"))
                .child(
                    row()
                        .gap(px(4.))
                        .child(kbd("1–5", p))
                        .child(kbd("B", p))
                        .child(
                            div()
                                .text_size(rems(11. / 16.))
                                .text_color(rgb(p.muted))
                                .child("shortcuts"),
                        ),
                )
        };

        row()
            .w_full()
            .flex_none()
            .justify_between()
            .gap_2()
            .px_3()
            .py(px(5.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(content)
            .child(dismiss)
    }
    fn ensure_item_icon(&mut self, item_id: u32, cx: &mut Context<Self>) {
        if item_id == 0
            || self.item_icons.borrow().contains_key(&item_id)
            || self.loading_item_icons.contains(&item_id)
        {
            return;
        }
        self.loading_item_icons.insert(item_id);
        let persist = self.persist;
        let base_url = player_client::resolve_proxy_url(self.settings.proxy_url.as_deref());
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let bytes = bg
                .spawn(async move {
                    if persist && let Some(hit) = cache::load_item_icon(item_id) {
                        return Some(hit);
                    }
                    let fetched = player_client::fetch_item_icon(base_url.as_deref(), item_id)?;
                    if persist {
                        cache::save_item_icon(item_id, &fetched);
                    }
                    Some(fetched)
                })
                .await;
            let _ = this.update(cx, |lab, cx| {
                lab.loading_item_icons.remove(&item_id);
                if let Some(png) = bytes
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, png).to_image_data(cx.svg_renderer())
                {
                    lab.item_icons.borrow_mut().insert(item_id, Some(rendered));
                    cx.notify();
                } else {
                    lab.item_icons.borrow_mut().insert(item_id, None);
                }
            });
        })
        .detach();
    }
    fn ensure_rune_icon(&mut self, rune_id: u32, cx: &mut Context<Self>) {
        if rune_id == 0
            || self.rune_icons.borrow().contains_key(&rune_id)
            || self.loading_rune_icons.contains(&rune_id)
        {
            return;
        }
        let Some(info) = rune_info(rune_id) else {
            return;
        };
        let icon_path = info.icon;
        self.loading_rune_icons.insert(rune_id);
        let persist = self.persist;
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let bytes = bg
                .spawn(async move {
                    if persist && let Some(hit) = cache::load_rune_icon(rune_id) {
                        return Some(hit);
                    }
                    let fetched = player_client::fetch_rune_icon(icon_path)?;
                    if persist {
                        cache::save_rune_icon(rune_id, &fetched);
                    }
                    Some(fetched)
                })
                .await;
            let _ = this.update(cx, |lab, cx| {
                lab.loading_rune_icons.remove(&rune_id);
                if let Some(png) = bytes
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, png).to_image_data(cx.svg_renderer())
                {
                    lab.rune_icons.borrow_mut().insert(rune_id, Some(rendered));
                    cx.notify();
                } else {
                    lab.rune_icons.borrow_mut().insert(rune_id, None);
                }
            });
        })
        .detach();
    }
    fn ensure_spell_icon(&mut self, spell: SummonerSpell, cx: &mut Context<Self>) {
        let spell_id = player_client::spell_id(spell);
        if self.spell_icons.borrow().contains_key(&spell_id)
            || self.loading_spell_icons.contains(&spell_id)
        {
            return;
        }
        self.loading_spell_icons.insert(spell_id);
        let persist = self.persist;
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let bytes = bg
                .spawn(async move {
                    if persist && let Some(hit) = cache::load_spell_icon(spell_id) {
                        return Some(hit);
                    }
                    let fetched = player_client::fetch_spell_icon(spell)?;
                    if persist {
                        cache::save_spell_icon(spell_id, &fetched);
                    }
                    Some(fetched)
                })
                .await;
            let _ = this.update(cx, |lab, cx| {
                lab.loading_spell_icons.remove(&spell_id);
                if let Some(png) = bytes
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, png).to_image_data(cx.svg_renderer())
                {
                    lab.spell_icons
                        .borrow_mut()
                        .insert(spell_id, Some(rendered));
                    cx.notify();
                } else {
                    lab.spell_icons.borrow_mut().insert(spell_id, None);
                }
            });
        })
        .detach();
    }
    fn spell_tile(
        &self,
        spell: SummonerSpell,
        key_badge: &'static str,
        edge: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let spell_id = player_client::spell_id(spell);
        let badge = div()
            .absolute()
            .bottom(px(-2.))
            .right(px(-2.))
            .size(px(13.))
            .rounded(px(3.))
            .bg(rgb(0x09090b))
            .border_1()
            .border_color(rgb(p.elevated))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(8.5))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(0xffffff))
            .child(key_badge);
        let cached = self.spell_icons.borrow().get(&spell_id).cloned();
        if let Some(Some(rendered)) = cached {
            return div()
                .relative()
                .size(px(edge))
                .flex_none()
                .child(
                    div()
                        .size_full()
                        .rounded_md()
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(p.border))
                        .child(img(rendered).size_full()),
                )
                .child(badge);
        }
        if cached.is_none() && !self.loading_spell_icons.contains(&spell_id) {
            cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
                let _ = this.update(cx, |lab, cx| {
                    lab.ensure_spell_icon(spell, cx);
                });
            })
            .detach();
        }
        let initial = spell.label().chars().next().unwrap_or('?').to_string();
        div()
            .relative()
            .size(px(edge))
            .flex_none()
            .child(
                div()
                    .size_full()
                    .rounded_md()
                    .bg(rgb(p.accent_soft))
                    .border_1()
                    .border_color(rgb(p.border))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.text))
                    .child(initial),
            )
            .child(badge)
    }
    fn rune_tile(&self, rune_id: u32, edge: f32, is_keystone: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let frame_bg = if self.board.theme == ThemeMode::Light {
            0x18181b
        } else {
            p.accent_soft
        };
        let cached = self.rune_icons.borrow().get(&rune_id).cloned();
        if let Some(Some(rendered)) = cached {
            return div()
                .size(px(edge))
                .flex_none()
                .rounded_full()
                .bg(rgb(frame_bg))
                .border_1()
                .border_color(rgb(if is_keystone {
                    p.accent_border
                } else {
                    p.border
                }))
                .p(px(if is_keystone { 2. } else { 1. }))
                .overflow_hidden()
                .child(img(rendered).size_full());
        }
        if cached.is_none() && !self.loading_rune_icons.contains(&rune_id) {
            let id = rune_id;
            cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
                let _ = this.update(cx, |lab, cx| {
                    lab.ensure_rune_icon(id, cx);
                });
            })
            .detach();
        }
        div()
            .size(px(edge))
            .flex_none()
            .rounded_full()
            .bg(rgb(p.accent_soft))
            .border_1()
            .border_color(rgb(p.border))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(9.))
            .text_color(rgb(p.muted))
            .child("•")
    }
    fn item_tile(&self, item_id: u32, edge: f32, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let cached = self.item_icons.borrow().get(&item_id).cloned();
        if let Some(Some(rendered)) = cached {
            return div()
                .size(px(edge))
                .flex_none()
                .rounded_md()
                .overflow_hidden()
                .border_1()
                .border_color(rgb(p.border))
                .child(img(rendered).size_full());
        }
        if cached.is_none() && !self.loading_item_icons.contains(&item_id) {
            let id = item_id;
            cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
                let _ = this.update(cx, |lab, cx| {
                    lab.ensure_item_icon(id, cx);
                });
            })
            .detach();
        }
        let initials: String = item_info(item_id)
            .map(|it| {
                it.name
                    .split_whitespace()
                    .filter_map(|w| w.chars().next())
                    .take(2)
                    .collect()
            })
            .unwrap_or_else(|| "?".to_owned());
        div()
            .size(px(edge))
            .flex_none()
            .rounded_md()
            .bg(rgb(p.accent_soft))
            .border_1()
            .border_color(rgb(p.border))
            .flex()
            .items_center()
            .justify_center()
            .text_size(rems(11. / 16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(p.muted))
            .child(initials)
    }
    fn build_reason_text(&self, reason: BuildReason) -> String {
        match reason {
            BuildReason::ChampionCorePath => "Core path for patch 16.24.1".to_owned(),
            BuildReason::CoreAdaptedVsTanks => "Adapted core into enemy frontline".to_owned(),
            BuildReason::CoreAdaptedVsAp => "Adapted MR tank core vs heavy AP".to_owned(),
            BuildReason::CoreAdaptedVsLaneAp(id) => {
                format!("MR tank core vs {} lane", self.name(Some(id)))
            }
            BuildReason::CoreAdaptedVsAd => "Armor tank core vs heavy AD".to_owned(),
            BuildReason::CoreAdaptedAllyNeedsAp => {
                "AP/Hybrid pivot to balance AD-heavy team".to_owned()
            }
            BuildReason::CoreAdaptedSoloFrontline => {
                "Durable core as team's solo frontline".to_owned()
            }
            BuildReason::CoreFromMatchSample(g) => format!("Top core in {g} ranked games"),
            BuildReason::SteelcapsVsAutoAd(id) => {
                format!("Cuts auto damage vs {}", self.name(Some(id)))
            }
            BuildReason::MercsVsHardCc(id) => {
                format!("Tenacity & MR vs {} CC", self.name(Some(id)))
            }
            BuildReason::KnockupsIgnoreTenacity(id) => {
                format!(
                    "Armor boots — {} knockups ignore tenacity",
                    self.name(Some(id))
                )
            }
            BuildReason::OffensiveBootsDefault => "Best default combat boots".to_owned(),
            BuildReason::AntiHealComponent(id) => {
                format!("Cuts {} healing threat", self.name(Some(id)))
            }
            BuildReason::QssVsSuppression(id) => {
                format!("Cleanse {} suppression", self.name(Some(id)))
            }
            BuildReason::HexdrinkerVsApBurst(id) => {
                format!("Magic shield vs {} burst", self.name(Some(id)))
            }
            BuildReason::WardensVsCritLaner(id) => {
                format!("Cuts {} crit & auto poke early", self.name(Some(id)))
            }
            BuildReason::NegatronVsHeavyAp(id) => {
                format!("Flat MR spike vs {} magic threat", self.name(Some(id)))
            }
            BuildReason::ArmorPenVsFrontline(id) => {
                format!("Dual/armor pen vs {} frontline", self.name(Some(id)))
            }
            BuildReason::MortalReminderVsTanksHeal(tank, heal) => {
                format!(
                    "Pen + anti-heal vs {} & {}",
                    self.name(Some(tank)),
                    self.name(Some(heal))
                )
            }
            BuildReason::MagicPenVsFrontline(id) => {
                format!("Melts {} MR frontline", self.name(Some(id)))
            }
            BuildReason::AntiShieldVsShielders(id) => {
                format!("Breaks {} shield value", self.name(Some(id)))
            }
            BuildReason::AntiDiveSurvival(id) => {
                format!("Stasis/survival vs {} dive", self.name(Some(id)))
            }
            BuildReason::AntiApDefense(id) => {
                format!("MR layer vs {} magic threat", self.name(Some(id)))
            }
            BuildReason::AntiCritDefense(id) => {
                format!("Reduces {} crit damage", self.name(Some(id)))
            }
            BuildReason::TripleEvolveSpike => "Completes Q/E/W triple evolve spike".to_owned(),
            BuildReason::CritPowerSpike => "Signature 3rd-item crit DPS spike".to_owned(),
            BuildReason::ItemSynergy(anchor_id) => {
                let aname = item_info(anchor_id).map_or("core", |i| i.name);
                format!("Strong stat synergy with {aname}")
            }
            BuildReason::TeamEngageCatch => {
                "Adds slow/catch utility for low-engage team".to_owned()
            }
            BuildReason::HpShredVsStackers(id) => {
                format!("%HP shred vs {} health pool", self.name(Some(id)))
            }
            BuildReason::SelfHealSynergy(id) => {
                format!("MR + amps self-heal vs {}", self.name(Some(id)))
            }
            BuildReason::SnowballSwap => "High-tempo swap when ahead".to_owned(),
            BuildReason::TechSwap => "Flex tech alternative".to_owned(),
            BuildReason::ScalingCapstone => "High-value late scaling slot".to_owned(),
            BuildReason::AllyEnchanterSynergy(id) => {
                format!("Amps {} shields & healing + MR", self.name(Some(id)))
            }
            BuildReason::TeamMrShred(id) => {
                format!("Shreds MR for {} + team", self.name(Some(id)))
            }
            BuildReason::SoloFrontlineDefense => "Frontline durability for team comp".to_owned(),
            BuildReason::TeamArmorShred => "Shreds armor for allied AD damage".to_owned(),
            BuildReason::SupportQuestCelestial(Some(id)) => {
                format!("Damage reduction vs {} burst/engage", self.name(Some(id)))
            }
            BuildReason::SupportQuestCelestial(None) => {
                "Damage reduction & slow on engage".to_owned()
            }
            BuildReason::SupportQuestDreamMaker(Some(id)) => {
                format!("Bubble shield & damage amp for {}", self.name(Some(id)))
            }
            BuildReason::SupportQuestDreamMaker(None) => {
                "Bubble shield & damage amp for allies".to_owned()
            }
            BuildReason::SupportQuestZazZak => "Bonus %HP poke proc on ability hits".to_owned(),
            BuildReason::SupportQuestSolstice(Some(id)) => {
                format!("Heal & move speed burst with {}", self.name(Some(id)))
            }
            BuildReason::SupportQuestSolstice(None) => "Heal & move speed on immobilize".to_owned(),
            BuildReason::SupportQuestBloodsong => "Spellblade damage amp on autos".to_owned(),
            BuildReason::SupportArdentSynergy(id) => {
                format!("Attack speed & on-hit buff for {}", self.name(Some(id)))
            }
            BuildReason::SupportStaffSynergy(id) => {
                format!("Bonus AP & haste for {}", self.name(Some(id)))
            }
            BuildReason::SupportMikaelsVsCc(id) => {
                format!("Cleanse {} CC off your carry", self.name(Some(id)))
            }
            BuildReason::SupportVowCarry(id) => {
                format!("Redirects burst damage off {}", self.name(Some(id)))
            }
            BuildReason::SupportLocketVsBurst(id) => {
                format!("Team shield vs {} burst/dive", self.name(Some(id)))
            }
            BuildReason::SupportRedemptionVsPoke(id) => {
                format!("AoE heal recovery vs {} poke", self.name(Some(id)))
            }
        }
    }
    fn build_kind_badge(&self, kind: BuildSlotKind) -> &'static str {
        match kind {
            BuildSlotKind::Core => "Core",
            BuildSlotKind::Boots => "Boots",
            BuildSlotKind::SupportQuest => self.t(TagQuest),
            BuildSlotKind::EarlyAlert => "Alert",
            BuildSlotKind::AntiHeal => "Anti-Heal",
            BuildSlotKind::ArmorPen | BuildSlotKind::MagicPen => "% Pen",
            BuildSlotKind::AntiDive => "Anti-Dive",
            BuildSlotKind::AntiAp => "Anti-AP",
            BuildSlotKind::AntiCrit => "Anti-Crit",
            BuildSlotKind::AntiShield => "Anti-Shield",
            BuildSlotKind::AntiSuppression => "QSS",
            BuildSlotKind::Evolve => "Evolve",
            BuildSlotKind::Scaling => "Scaling",
            BuildSlotKind::TeamSynergy => self.t(TagTeam),
            BuildSlotKind::Utility => self.t(TagUtility),
        }
    }
    fn build_filtered_champions(&self, cx: &App) -> Vec<usize> {
        let query = self.build_search_input.read(cx).text().trim();
        let mut ids = if query.is_empty() {
            (0..CHAMPIONS.len()).collect()
        } else {
            filter_champions(query)
        };
        if let Some(role) = self.build_role_filter {
            ids.retain(|&id| CHAMPIONS[id].rates[role as usize] > 0);
            ids.sort_by(|&a, &b| {
                CHAMPIONS[b].rates[role as usize]
                    .cmp(&CHAMPIONS[a].rates[role as usize])
                    .then_with(|| CHAMPIONS[a].en.cmp(CHAMPIONS[b].en))
            });
        } else if query.is_empty() {
            ids.sort_by(|&a, &b| CHAMPIONS[a].en.cmp(CHAMPIONS[b].en));
        }
        ids
    }
    fn inspect_build_champion(&mut self, id: usize, cx: &mut Context<Self>) {
        self.board.apply(Action::InspectBuild(id));
        if let Some(role) = self.build_role_filter {
            self.board.apply(Action::SetBuildRole(role));
        }
        cx.notify();
    }
    fn build_champions_sidebar(&self, compact: bool, w: &Window, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let placeholder = self.t(BuildSearchPlaceholder);
        let title = self.t(BuildChampionsTitle);
        self.build_search_input.update(cx, |ti, _| {
            ti.configure(placeholder, title, placeholder, p);
        });
        let query_empty = self.build_search_input.read(cx).text().trim().is_empty();
        let search_focused = self
            .build_search_input
            .read(cx)
            .focus_handle()
            .is_focused(w);
        let filtered = self.build_filtered_champions(cx);
        let total_count = filtered.len();
        let active_champ = self.board.active_build.as_ref().map(|b| b.champ_id);
        let tab_enabled = !self.board.settings;

        let search_box = row()
            .h(px(38.))
            .w_full()
            .px(px(10.))
            .gap(px(7.))
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(if search_focused { p.accent } else { p.border }))
            .child(search_icon(p.muted))
            .child(self.build_search_input.clone())
            .when(!query_empty, |d| {
                d.child(
                    row()
                        .id("build-search-clear")
                        .tab_stop(false)
                        .role(gpui::Role::Button)
                        .aria_label(self.t(ClearSearch))
                        .size(px(22.))
                        .justify_center()
                        .rounded_sm()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.build_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                            cx.notify();
                        }))
                        .child("×"),
                )
            });

        let mut role_strip = row()
            .w_full()
            .p(px(2.))
            .gap(px(2.))
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border));
        let all_active = self.build_role_filter.is_none();
        role_strip = role_strip.child(
            row()
                .id("build-filter-all")
                .flex_1()
                .when(tab_enabled, |d| d.tab_index(0))
                .when(!tab_enabled, |d| d.tab_stop(false))
                .role(gpui::Role::Button)
                .aria_selected(all_active)
                .aria_label(self.t(BuildRoleAll))
                .h(px(30.))
                .justify_center()
                .rounded_md()
                .text_xs()
                .font_weight(if all_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(rgb(if all_active { p.accent_fill } else { p.bg }))
                .text_color(rgb(if all_active { p.accent_text } else { p.muted }))
                .cursor_pointer()
                .hover(move |s| {
                    if all_active {
                        s.bg(rgb(p.accent_hover))
                    } else {
                        s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                    }
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.build_role_filter = None;
                    cx.notify();
                }))
                .child(self.t(BuildRoleAll)),
        );
        for role in ROLES {
            let active = self.build_role_filter == Some(role);
            let role_lbl = self.role(role);
            role_strip = role_strip.child(
                row()
                    .id(("build-filter-role", role as usize))
                    .flex_1()
                    .when(tab_enabled, |d| d.tab_index(0))
                    .when(!tab_enabled, |d| d.tab_stop(false))
                    .role(gpui::Role::Button)
                    .aria_selected(active)
                    .aria_label(role_lbl)
                    .h(px(30.))
                    .justify_center()
                    .rounded_md()
                    .bg(rgb(if active { p.accent_fill } else { p.bg }))
                    .cursor_pointer()
                    .hover(move |s| {
                        if active {
                            s.bg(rgb(p.accent_hover))
                        } else {
                            s.bg(rgb(p.surface_hover))
                        }
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.build_role_filter = if this.build_role_filter == Some(role) {
                            None
                        } else {
                            Some(role)
                        };
                        cx.notify();
                    }))
                    .child(lane_icon(
                        role,
                        13.,
                        if active { p.accent_text } else { p.muted },
                    )),
            );
        }

        // Draft picks quick row when browsing unfiltered.
        let mut draft_picks = Vec::new();
        for (slot, pick) in self.board.draft.picks().iter().enumerate() {
            if let Some(id) = pick
                && !draft_picks.iter().any(|&(cid, _)| cid == *id)
            {
                draft_picks.push((*id, slot < 5));
            }
        }

        if compact {
            let mut root = column()
                .w_full()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .rounded_lg()
                .p(px(10.))
                .gap(px(8.))
                .child(search_box)
                .child(role_strip);
            let preview_ids: Vec<usize> =
                if query_empty && self.build_role_filter.is_none() && !draft_picks.is_empty() {
                    draft_picks.iter().map(|&(id, _)| id).take(8).collect()
                } else {
                    filtered.iter().copied().take(8).collect()
                };
            if preview_ids.is_empty() {
                root = root.child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(self.t(BuildNoChampHits)),
                );
            } else {
                let mut chips = row().flex_wrap().gap(px(4.));
                for id in preview_ids {
                    let active = active_champ == Some(id);
                    chips = chips.child(
                        row()
                            .id(("bcompact", id))
                            .h(px(26.))
                            .px(px(7.))
                            .gap(px(4.))
                            .rounded_full()
                            .bg(rgb(if active { p.accent_fill } else { p.bg }))
                            .border_1()
                            .border_color(rgb(if active { p.accent_fill } else { p.border }))
                            .text_xs()
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(rgb(if active { p.accent_text } else { p.text }))
                            .cursor_pointer()
                            .hover(move |s| {
                                if active {
                                    s.bg(rgb(p.accent_hover))
                                } else {
                                    s.bg(rgb(p.surface_hover))
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.inspect_build_champion(id, cx);
                            }))
                            .child(self.portrait(id, 16., cx))
                            .child(self.name(Some(id))),
                    );
                }
                root = root.child(chips);
            }
            return root;
        }

        let mut sidebar = column()
            .w(px(306.))
            .flex_none()
            .h_full()
            .min_h_0()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .rounded_lg()
            .p_3()
            .gap(px(10.))
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .child(title),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(1.))
                            .rounded_full()
                            .bg(rgb(p.bg))
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(format!("{total_count}")),
                    ),
            )
            .child(search_box)
            .child(role_strip);

        if query_empty && self.build_role_filter.is_none() && !draft_picks.is_empty() {
            let mut chips = row().flex_wrap().gap(px(4.));
            for &(id, is_blue) in &draft_picks {
                let active = active_champ == Some(id);
                let dot_color = if active {
                    p.brand_spark
                } else if is_blue {
                    p.blue
                } else {
                    p.red
                };
                chips = chips.child(
                    row()
                        .id(("bdraft-quick", id))
                        .tab_stop(false)
                        .role(gpui::Role::Button)
                        .h(px(26.))
                        .px(px(7.))
                        .gap(px(5.))
                        .rounded_full()
                        .bg(rgb(if active { p.accent_fill } else { p.bg }))
                        .border_1()
                        .border_color(rgb(if active {
                            p.accent_fill
                        } else if is_blue {
                            p.blue_border
                        } else {
                            p.red_border
                        }))
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(rgb(if active { p.accent_text } else { p.text }))
                        .cursor_pointer()
                        .hover(move |s| {
                            if active {
                                s.bg(rgb(p.accent_hover))
                            } else {
                                s.bg(rgb(p.surface_hover))
                                    .border_color(rgb(p.accent_border))
                            }
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.inspect_build_champion(id, cx);
                        }))
                        .child(self.portrait(id, 15., cx))
                        .child(dot(dot_color, 5.))
                        .child(self.name(Some(id))),
                );
            }
            sidebar = sidebar
                .child(
                    column()
                        .gap(px(5.))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(self.t(BuildInDraftHeading)),
                        )
                        .child(chips),
                )
                .child(div().h(px(1.)).bg(rgb(p.divider)));
        }

        if filtered.is_empty() {
            sidebar.child(
                div()
                    .flex_1()
                    .py_6()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.t(BuildNoChampHits)),
            )
        } else {
            let list_ids = Arc::new(filtered);
            let picks = *self.board.draft.picks();
            let list = uniform_list(
                "build-champ-list",
                list_ids.len(),
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    let p = this.palette();
                    let active_id = this.board.active_build.as_ref().map(|b| b.champ_id);
                    let mut items = Vec::with_capacity(range.len());
                    for row_idx in range {
                        let id = list_ids[row_idx];
                        let active = active_id == Some(id);
                        let champ = &CHAMPIONS[id];
                        let primary_role = this.build_role_filter.unwrap_or_else(|| {
                            let idx = champ
                                .rates
                                .iter()
                                .enumerate()
                                .max_by_key(|(_, r)| *r)
                                .map_or(0, |(i, _)| i);
                            ROLES[idx]
                        });
                        let draft_side = picks
                            .iter()
                            .enumerate()
                            .find_map(|(s, pk)| (*pk == Some(id)).then_some(s < 5));
                        let role_pct = champ.rates[primary_role as usize];
                        let subtitle = if this.build_role_filter.is_some() {
                            format!(
                                "{} · {:.1}%",
                                this.tag_label(id),
                                f64::from(role_pct) / 100.0
                            )
                        } else {
                            format!("{} · {}", this.tag_label(id), this.role(primary_role))
                        };
                        let item_bg = if active { p.accent_fill } else { p.surface };
                        let title_color = if active { p.accent_text } else { p.text };
                        let sub_color = if active { p.accent_text } else { p.muted };
                        items.push(
                            div().h(px(54.)).w_full().pb(px(4.)).child(
                                row()
                                    .id(("bchamp-row", id))
                                    .tooltip(this.champ_tooltip_builder(
                                        this.board.blue,
                                        primary_role,
                                        id,
                                        None,
                                    ))
                                    .size_full()
                                    .px(px(8.))
                                    .gap(px(9.))
                                    .rounded_lg()
                                    .bg(rgb(item_bg))
                                    .border_1()
                                    .border_color(rgb(if active {
                                        p.accent_fill
                                    } else {
                                        p.surface
                                    }))
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        if active {
                                            s.bg(rgb(p.accent_hover))
                                        } else {
                                            s.bg(rgb(p.surface_hover))
                                        }
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.inspect_build_champion(id, cx);
                                    }))
                                    .child(
                                        div()
                                            .flex_none()
                                            .rounded_md()
                                            .overflow_hidden()
                                            .child(this.portrait(id, 32., cx)),
                                    )
                                    .child(
                                        column()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(0.))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(if active {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(rgb(title_color))
                                                    .text_ellipsis()
                                                    .child(champ.en),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(sub_color))
                                                    .when(active, |d| d.opacity(0.75))
                                                    .text_ellipsis()
                                                    .child(subtitle),
                                            ),
                                    )
                                    .when(active, |d| d.child(dot(p.brand_spark, 6.)))
                                    .when(!active && draft_side.is_some(), |d| {
                                        let is_blue = draft_side.unwrap_or(true);
                                        d.child(
                                            div()
                                                .flex_none()
                                                .px(px(6.))
                                                .py(px(1.))
                                                .rounded_sm()
                                                .bg(rgb(if is_blue {
                                                    p.blue_soft
                                                } else {
                                                    p.red_soft
                                                }))
                                                .text_size(rems(11. / 16.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(if is_blue {
                                                    p.blue
                                                } else {
                                                    p.red
                                                }))
                                                .child(this.t(if is_blue {
                                                    SideBlueShort
                                                } else {
                                                    SideRedShort
                                                })),
                                        )
                                    }),
                            ),
                        );
                    }
                    items
                }),
            )
            .flex_1()
            .w_full()
            .min_h_0();
            sidebar.child(list)
        }
    }
    fn build_view(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let mut root = column().min_w_0().when(!compact, |d| d.flex_1().gap_2());
        let Some(build) = self.board.active_build.clone() else {
            return root.child(div().text_color(rgb(p.muted)).child(self.t(Label::Empty)));
        };

        let enemy_ids: Vec<usize> = self
            .board
            .draft
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| {
                if (slot < 5) != self.board.blue {
                    *pick
                } else {
                    None
                }
            })
            .collect();

        // Role override bar + optional playstyle toggle + Adapted vs + Edit draft (single clean row)
        let mut role_bar = row()
            .p(px(2.))
            .gap(px(2.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border));
        for role in ROLES {
            let active = role == build.role;
            role_bar = role_bar.child(
                self.button(("brole", role as usize), Action::SetBuildRole(role), cx)
                    .h(px(28.))
                    .px(px(9.))
                    .gap(px(4.))
                    .rounded_md()
                    .text_xs()
                    .border_color(rgb(if active { p.accent_border } else { p.surface }))
                    .bg(rgb(if active {
                        if self.board.theme == ThemeMode::Light {
                            p.bg
                        } else {
                            p.elevated
                        }
                    } else {
                        p.surface
                    }))
                    .text_color(rgb(if active { p.accent } else { p.muted }))
                    .when(active, |d| d.font_weight(FontWeight::MEDIUM))
                    .child(lane_icon(
                        role,
                        12.,
                        if active { p.accent } else { p.muted },
                    ))
                    .when(!compact, |d| d.child(self.role(role))),
            );
        }
        let has_proxy =
            player_client::resolve_proxy_url(self.settings.proxy_url.as_deref()).is_some();
        let tab_enabled = !self.board.settings;
        let copy_build_btn = row()
            .id("copy-build")
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .cursor_pointer()
            .h(px(34.))
            .px(px(11.))
            .rounded_lg()
            .bg(rgb(if self.copied_build {
                p.accent_soft
            } else {
                p.bg
            }))
            .border_1()
            .border_color(rgb(if self.copied_build {
                p.accent_border
            } else {
                p.border
            }))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if self.copied_build { p.accent } else { p.text }))
            .hover(move |s| {
                s.bg(rgb(p.surface_hover))
                    .border_color(rgb(p.accent_border))
                    .text_color(rgb(p.text))
            })
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(txt) = this.board.copy_build_text() {
                    cx.write_to_clipboard(ClipboardItem::new_string(txt));
                    this.flash_copied(true, cx);
                }
            }))
            .child(self.t(if self.copied_build {
                CopiedBuildBtn
            } else {
                CopyBuildBtn
            }));
        let mut controls_left = row().flex_wrap().items_center().gap(px(6.)).child(role_bar);
        if let Some((prim_lbl, alt_lbl)) = build.variant_labels {
            let p_act = build.variant == BuildVariant::Primary;
            let a_act = build.variant == BuildVariant::Alternate;
            let v_seg = |id: &'static str,
                         lbl: &'static str,
                         active: bool,
                         target: BuildVariant,
                         cx: &mut Context<Self>| {
                self.button(id, Action::SetBuildVariant(target), cx)
                    .aria_selected(active)
                    .h(px(28.))
                    .px(px(10.))
                    .rounded_md()
                    .text_xs()
                    .border_color(rgb(if active { p.accent_border } else { p.surface }))
                    .bg(rgb(if active {
                        if self.board.theme == ThemeMode::Light {
                            p.bg
                        } else {
                            p.elevated
                        }
                    } else {
                        p.surface
                    }))
                    .text_color(rgb(if active { p.accent } else { p.muted }))
                    .when(active, |d| d.font_weight(FontWeight::MEDIUM))
                    .child(lbl)
            };
            controls_left = controls_left.child(
                row()
                    .p(px(2.))
                    .gap(px(2.))
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(v_seg(
                        "bvar-primary",
                        prim_lbl,
                        p_act,
                        BuildVariant::Primary,
                        cx,
                    ))
                    .child(v_seg(
                        "bvar-alt",
                        alt_lbl,
                        a_act,
                        BuildVariant::Alternate,
                        cx,
                    )),
            );
        }
        let controls_right = row()
            .gap(px(8.))
            .items_center()
            .when(!compact && !enemy_ids.is_empty(), |d| {
                let mut enemies = row().gap(px(3.));
                for eid in enemy_ids.iter().take(5) {
                    enemies = enemies.child(
                        div()
                            .rounded_sm()
                            .overflow_hidden()
                            .child(self.portrait(*eid, 18., cx)),
                    );
                }
                d.child(
                    row()
                        .gap(px(5.))
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(self.t(BuildAdaptedVs))
                        .child(enemies),
                )
            })
            .child(
                row()
                    .id("build-edit-draft")
                    .tab_stop(false)
                    .role(gpui::Role::Button)
                    .h(px(32.))
                    .px(px(11.))
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(rgb(p.surface_hover))
                            .border_color(rgb(p.accent_border))
                    })
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.select_top_tab(0, w, cx);
                    }))
                    .child(format!("{} →", self.t(BuildEditDraftBtn))),
            );
        let build_controls = row()
            .w_full()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap(px(8.))
            .child(controls_left)
            .child(controls_right);
        let importing = self.importing_lcu;
        let import_lol_btn = row()
            .id("import-to-lol")
            .when(tab_enabled && !importing, |d| d.tab_index(0))
            .when(!tab_enabled || importing, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_label(self.t(ImportToLolBtn))
            .flex_none()
            .cursor_pointer()
            .h(px(34.))
            .px(px(13.))
            .gap(px(6.))
            .rounded_lg()
            .bg(rgb(p.primary_fill))
            .shadow_xs()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(p.primary_text))
            .hover(move |s| s.bg(rgb(p.primary_hover)))
            .focus_visible(move |s| s.border_1().border_color(rgb(p.text)))
            .on_click(cx.listener(|this, _, _, cx| this.trigger_lcu_import(cx)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.trigger_lcu_import(cx);
                    cx.stop_propagation();
                }
            }))
            .child(import_icon(p.primary_text))
            .child(self.t(if importing {
                ImportingToLolBtn
            } else {
                ImportToLolBtn
            }));
        let (import_dot, import_status) = match self.lcu_status {
            LcuStatus::InChampSelect => (p.brand_spark, self.t(ImportClientReady)),
            LcuStatus::ConnectedIdle | LcuStatus::InGame => (p.accent, self.t(ImportClientReady)),
            LcuStatus::WaitingForClient => (p.muted, self.t(ImportNeedClientMsg)),
        };
        let lcu_status_pill = row()
            .gap(px(5.))
            .items_center()
            .text_xs()
            .text_color(rgb(if self.lcu_status == LcuStatus::WaitingForClient {
                p.muted
            } else {
                p.text
            }))
            .child(dot(import_dot, 6.))
            .child(div().font_weight(FontWeight::MEDIUM).child(import_status))
            .when(!compact, |d| {
                d.child(
                    div()
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child(format!("· {}", self.t(ImportScopeSummary))),
                )
            });
        let sync_meta_btn = if has_proxy {
            let syncing = self.syncing_meta;
            Some(
                row()
                    .id("sync-meta-builds")
                    .when(tab_enabled && !syncing, |d| d.tab_index(0))
                    .when(!tab_enabled || syncing, |d| d.tab_stop(false))
                    .role(gpui::Role::Button)
                    .cursor_pointer()
                    .h(px(34.))
                    .px(px(10.))
                    .rounded_lg()
                    .bg(rgb(p.bg))
                    .border_1()
                    .border_color(rgb(p.border))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .hover(move |s| {
                        s.bg(rgb(p.surface_hover))
                            .border_color(rgb(p.accent_border))
                            .text_color(rgb(p.text))
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sync_meta_builds(cx);
                        cx.notify();
                    }))
                    .child(self.t(if syncing { SyncingMetaBtn } else { SyncMetaBtn })),
            )
        } else {
            None
        };
        let hero_actions = row()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .when_some(sync_meta_btn, |r, btn| r.child(btn))
            .child(copy_build_btn)
            .child(import_lol_btn);
        let mut hero_actions_slot = Some(hero_actions);
        root = root.child(build_controls);

        let source_text = if build.observed_games > 0 {
            format!("Match-V5 · {} games", build.observed_games)
        } else {
            self.t(BuildCoreOffline).to_owned()
        };

        // Hero Champion + Keystone header card + deduplicated macro threat chips
        let has_tank_shred = build
            .priorities
            .iter()
            .any(|pr| matches!(pr, BuildPriority::TankShred(_)));
        let has_anti_dive = build
            .priorities
            .iter()
            .any(|pr| matches!(pr, BuildPriority::AntiDiveSurvival(_)));
        let has_anti_heal = build.priorities.iter().any(|pr| {
            matches!(
                pr,
                BuildPriority::AntiHealNeeded(_) | BuildPriority::AntiHealCoveredByAlly(_)
            )
        });
        let has_qss = build
            .priorities
            .iter()
            .any(|pr| matches!(pr, BuildPriority::QssSuppression(_)));
        let mut threat_chips = Vec::new();
        if !has_tank_shred
            && let Some(tank) = build.threats.top_tank
            && build.threats.armor_stack >= 40
        {
            threat_chips.push((format!("Frontline: {}", self.name(Some(tank))), false));
        }
        if !has_anti_dive
            && let Some(diver) = build.threats.top_diver
            && build.threats.burst_dive >= 34
        {
            threat_chips.push((format!("Dive: {}", self.name(Some(diver))), true));
        }
        if !has_anti_heal
            && let Some(healer) = build.threats.top_healer
            && build.threats.healing >= 44
        {
            threat_chips.push((format!("Healing: {}", self.name(Some(healer))), true));
        }
        if !has_qss && let Some(sup) = build.threats.suppression {
            threat_chips.push((format!("Suppression: {}", self.name(Some(sup))), true));
        }
        if build.threats.knockup_cc >= 60 {
            threat_chips.push(("Heavy knockups".to_owned(), false));
        }
        if build.threats.ap_share >= 50 {
            threat_chips.push((format!("AP {}%", build.threats.ap_share), false));
        } else if build.threats.ad_share >= 60 {
            threat_chips.push((format!("AD {}%", build.threats.ad_share), false));
        }

        let starter_info = item_info(build.starter);
        let starter_name = starter_info.map_or("Starter", |i| i.name);
        let starter_gold = starter_info.map_or(0, |i| i.gold);
        let (d_spell, f_spell) = if self.settings.swap_spells {
            (build.summoners[1], build.summoners[0])
        } else {
            (build.summoners[0], build.summoners[1])
        };
        let spells_aria = format!("D: {}, F: {}", d_spell.label(), f_spell.label());
        let using_alt_spells = self.board.use_alt_spells && build.spell_plan.alternate.is_some();
        let active_spell_reason =
            if using_alt_spells && let Some((_, alt_reason)) = build.spell_plan.alternate {
                format_spell_reason(alt_reason)
            } else {
                format_spell_reason(build.spell_plan.reason)
            };
        let alt_spell_chip = build.spell_plan.alternate.map(|(alt_pair, _)| {
            let other_label = if using_alt_spells {
                let p_pair = build.spell_plan.primary;
                if p_pair[0] == alt_pair[0] {
                    format!("Primary: {}", p_pair[1].label())
                } else {
                    format!("Primary: {} + {}", p_pair[0].label(), p_pair[1].label())
                }
            } else if alt_pair[0] == build.spell_plan.primary[0] {
                format!("Alt: {}", alt_pair[1].label())
            } else {
                format!("Alt: {} + {}", alt_pair[0].label(), alt_pair[1].label())
            };
            let bg = if using_alt_spells {
                p.primary_soft
            } else {
                p.bg
            };
            let border = if using_alt_spells {
                p.primary_border
            } else {
                p.border
            };
            let fg = if using_alt_spells {
                p.brand_spark
            } else {
                p.muted
            };
            let hover_border = p.accent;
            let aria = format!("{} ({other_label})", self.t(ToggleAltSpellsAria));
            row()
                .id("toggle-alt-spells")
                .when(tab_enabled, |d| d.tab_index(0))
                .when(!tab_enabled, |d| d.tab_stop(false))
                .role(gpui::Role::Button)
                .aria_label(aria)
                .px(px(8.))
                .py(px(3.))
                .gap(px(4.))
                .rounded_md()
                .bg(rgb(bg))
                .border_1()
                .border_color(rgb(border))
                .cursor_pointer()
                .hover(move |s| {
                    s.bg(rgb(p.surface_hover))
                        .border_color(rgb(hover_border))
                        .text_color(rgb(p.text))
                })
                .focus_visible(move |s| s.border_color(rgb(hover_border)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.board.apply(Action::ToggleAltSpells);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        this.board.apply(Action::ToggleAltSpells);
                        cx.notify();
                        cx.stop_propagation();
                    }
                }))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(fg))
                .child(format!("⇄ {other_label}"))
        });
        let starter_chip = |cx: &mut Context<Self>| {
            row()
                .gap(px(5.))
                .px(px(6.))
                .py(px(2.))
                .rounded_md()
                .bg(rgb(p.bg))
                .text_xs()
                .child(self.item_tile(build.starter, 20., cx))
                .child(div().text_color(rgb(p.muted)).child(self.t(StarterTitle)))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text))
                        .child(starter_name),
                )
                .child(
                    div()
                        .text_color(rgb(p.muted))
                        .child(format!("{starter_gold}g")),
                )
        };
        let sum_chip = |cx: &mut Context<Self>| {
            row()
                .id("spells-capsule")
                .aria_label(spells_aria.clone())
                .px(px(5.))
                .py(px(3.))
                .gap(px(4.))
                .rounded_md()
                .bg(rgb(p.bg))
                .border_1()
                .border_color(rgb(p.border))
                .child(self.spell_tile(d_spell, "D", 24., cx))
                .child(
                    row()
                        .id("swap-spells")
                        .when(tab_enabled, |d| d.tab_index(0))
                        .when(!tab_enabled, |d| d.tab_stop(false))
                        .role(gpui::Role::Button)
                        .aria_label(format!("{} ({})", self.t(SwapSpellsAria), spells_aria))
                        .size(px(22.))
                        .justify_center()
                        .rounded_md()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.border))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)).border_color(rgb(p.accent)))
                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.swap_spells = !this.settings.swap_spells;
                            if this.persist {
                                cache::save_settings(&this.settings);
                            }
                            cx.notify();
                        }))
                        .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                this.settings.swap_spells = !this.settings.swap_spells;
                                if this.persist {
                                    cache::save_settings(&this.settings);
                                }
                                cx.notify();
                                cx.stop_propagation();
                            }
                        }))
                        .child(swap_icon(p.muted)),
                )
                .child(self.spell_tile(f_spell, "F", 24., cx))
                .child(
                    div()
                        .pl(px(4.))
                        .pr(px(3.))
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .child(active_spell_reason.clone()),
                )
        };
        let hero = column()
            .gap(px(7.))
            .p(px(10.))
            .rounded_lg()
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.accent_border))
            .shadow_sm()
            .child(
                row()
                    .justify_between()
                    .gap_2()
                    .child(
                        row()
                            .gap_3()
                            .child(self.portrait(build.champ_id, 46., cx))
                            .child(
                                column()
                                    .gap(px(2.))
                                    .child(
                                        row()
                                            .gap_2()
                                            .child(heading(self.name(Some(build.champ_id))))
                                            .child(
                                                row()
                                                    .gap(px(3.))
                                                    .px(px(6.))
                                                    .py(px(1.))
                                                    .rounded_sm()
                                                    .bg(rgb(p.bg))
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(p.text))
                                                    .child(lane_icon(build.role, 10., p.accent))
                                                    .child(self.role(build.role)),
                                            )
                                            .child(
                                                div()
                                                    .px(px(6.))
                                                    .py(px(1.))
                                                    .rounded_sm()
                                                    .bg(rgb(p.accent_soft))
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(p.muted))
                                                    .child(build.archetype.label()),
                                            ),
                                    )
                                    .child(div().text_xs().text_color(rgb(p.muted)).child(
                                        format!(
                                            "{}: {}  ·  {source_text}",
                                            self.t(KeystoneTitle),
                                            build.keystone.label()
                                        ),
                                    )),
                            ),
                    )
                    .when(!compact, |d| {
                        d.child(
                            row()
                                .flex_none()
                                .when_some(hero_actions_slot.take(), |r, a| r.child(a)),
                        )
                    }),
            )
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.))
                            .child(starter_chip(cx))
                            .child(sum_chip(cx))
                            .when_some(alt_spell_chip, |r, chip| r.child(chip)),
                    )
                    .child(if compact {
                        row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.))
                            .when_some(hero_actions_slot.take(), |r, a| r.child(a))
                            .child(lcu_status_pill)
                    } else {
                        lcu_status_pill
                    }),
            )
            .when_some(self.lcu_import_feedback.as_ref(), |d, (msg, is_err)| {
                d.child(
                    row()
                        .id("lcu-import-feedback")
                        .role(gpui::Role::Alert)
                        .gap(px(6.))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded_md()
                        .bg(rgb(if *is_err { p.red_soft } else { p.accent_soft }))
                        .border_1()
                        .border_color(rgb(if *is_err {
                            p.red_border
                        } else {
                            p.accent_border
                        }))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(if *is_err { p.red } else { p.accent }))
                        .child(dot(if *is_err { p.red } else { p.brand_spark }, 5.))
                        .child(msg.clone()),
                )
            })
            .when(
                !build.priorities.is_empty() || !threat_chips.is_empty(),
                |d| {
                    let mut pr = row().flex_wrap().gap(px(5.)).items_center();
                    if !build.priorities.is_empty() {
                        pr = pr.child(
                            div()
                                .text_size(rems(11. / 16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(self.t(BuildPrioritiesTitle)),
                        );
                    }
                    for &prio in &build.priorities {
                        let (label, highlight) = match prio {
                            BuildPriority::QssSuppression(id) => {
                                (format!("QSS · {}", self.name(Some(id))), true)
                            }
                            BuildPriority::AntiHealNeeded(id) => {
                                (format!("Anti-heal · {}", self.name(Some(id))), true)
                            }
                            BuildPriority::AntiHealCoveredByAlly(id) => {
                                (format!("Ally anti-heal · {}", self.name(Some(id))), false)
                            }
                            BuildPriority::TankShred(id) => {
                                (format!("Tank shred · {}", self.name(Some(id))), false)
                            }
                            BuildPriority::AntiDiveSurvival(id) => {
                                (format!("Anti-dive · {}", self.name(Some(id))), true)
                            }
                            BuildPriority::LaneDefense(id) => {
                                (format!("Lane def · {}", self.name(Some(id))), false)
                            }
                            BuildPriority::TeamDamagePivot => ("AP pivot".to_owned(), true),
                            BuildPriority::SoloFrontlineDuty => ("Solo frontline".to_owned(), true),
                            BuildPriority::EngageCatch => ("Engage / catch".to_owned(), false),
                            BuildPriority::AllySynergy(id) => {
                                (format!("Synergy · {}", self.name(Some(id))), false)
                            }
                        };
                        pr = pr.child(
                            row()
                                .gap(px(4.))
                                .px(px(7.))
                                .py(px(2.))
                                .rounded_full()
                                .bg(rgb(if highlight { p.primary_soft } else { p.bg }))
                                .border_1()
                                .border_color(rgb(if highlight {
                                    p.primary_border
                                } else {
                                    p.border
                                }))
                                .text_size(rems(11. / 16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.text))
                                .when(highlight, |r| r.child(dot(p.brand_spark, 4.)))
                                .child(label),
                        );
                    }
                    if !threat_chips.is_empty() {
                        if !build.priorities.is_empty() {
                            pr = pr.child(div().w(px(1.)).h(px(14.)).mx(px(2.)).bg(rgb(p.divider)));
                        }
                        for (txt, spark) in threat_chips {
                            pr = pr.child(
                                row()
                                    .gap(px(4.))
                                    .px(px(6.))
                                    .py(px(2.))
                                    .rounded_sm()
                                    .bg(rgb(p.bg))
                                    .text_size(rems(11. / 16.))
                                    .text_color(rgb(p.text))
                                    .when(spark, |r| r.child(dot(p.brand_spark, 4.)))
                                    .child(txt),
                            );
                        }
                    }
                    d.child(pr)
                },
            );
        root = root.child(hero);

        // Direct Lane / Jungle Matchup Card (1v1 or Bot/Sup 2v2)
        if let Some(m) = build.matchup {
            let (threat_lbl, tip_txt, spark) = match m.threat {
                MatchupThreat::HeavyPoke => (
                    "Heavy poke",
                    "Protect HP before objectives; value sustain runes & starter.",
                    true,
                ),
                MatchupThreat::EarlyAllIn => (
                    "Early all-in",
                    "Respect level 2–3 spike and track flash/ignite timers.",
                    true,
                ),
                MatchupThreat::HeavySustain => (
                    "Heavy sustain",
                    "Play around anti-heal component before extended skirmishes.",
                    false,
                ),
                MatchupThreat::FrontlineTank => (
                    "Frontline tank",
                    "Look for armor/magic pen slot before mid-game dragon fights.",
                    false,
                ),
                MatchupThreat::HardEngageCc => (
                    "Hard engage",
                    "Hold spacing/cleanse for enemy primary engage cooldown.",
                    true,
                ),
                MatchupThreat::ScalingCarry => (
                    "Scaling carry",
                    "Punish weak early tempo and push plates/river priority.",
                    false,
                ),
                MatchupThreat::EvenSkill => (
                    "Skill matchup",
                    "Trade around key cooldowns and wave/camp timing.",
                    false,
                ),
            };
            let vs_text = if let (Some(ap), Some(ep)) = (m.ally_partner, m.enemy_partner) {
                format!(
                    "{} + {} vs {} + {}",
                    self.name(Some(build.champ_id)),
                    self.name(Some(ap)),
                    self.name(Some(m.opponent)),
                    self.name(Some(ep))
                )
            } else {
                format!(
                    "{} vs {}",
                    self.name(Some(build.champ_id)),
                    self.name(Some(m.opponent))
                )
            };
            let mut tags = row().flex_wrap().gap(px(4.)).child(
                row()
                    .gap(px(4.))
                    .px(px(6.))
                    .py(px(1.))
                    .rounded_sm()
                    .bg(rgb(p.accent_soft))
                    .text_size(rems(11. / 16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .when(spark, |d| d.child(dot(p.brand_spark, 4.)))
                    .child(threat_lbl),
            );
            if m.range_disadvantage {
                tags = tags.child(
                    div()
                        .px(px(5.))
                        .py(px(1.))
                        .rounded_sm()
                        .bg(rgb(p.elevated))
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child("Outranged"),
                );
            }
            if m.enemy_early_stronger {
                tags = tags.child(
                    div()
                        .px(px(5.))
                        .py(px(1.))
                        .rounded_sm()
                        .bg(rgb(p.elevated))
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child("Respect early"),
                );
            }
            root = root.child(
                row()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py(px(7.))
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(
                        row()
                            .flex_1()
                            .min_w_0()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(self.portrait(m.opponent, 26., cx))
                            .when_some(m.enemy_partner, |d, ep| d.child(self.portrait(ep, 22., cx)))
                            .child(
                                column()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(1.))
                                    .child(
                                        row().min_w_0().gap(px(6.)).child(
                                            div()
                                                .min_w_0()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(p.text))
                                                .text_ellipsis()
                                                .child(format!(
                                                    "{}: {vs_text}",
                                                    self.t(MatchupTitle)
                                                )),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(p.muted))
                                            .text_ellipsis()
                                            .child(tip_txt),
                                    ),
                            ),
                    )
                    .child(tags),
            );
        }

        // Visual 6-item build path strip + total gold
        let mut path_ids = Vec::with_capacity(6);
        if let Some(sup) = build.support_item {
            path_ids.push(sup.id);
        }
        path_ids.push(build.core[0].id);
        path_ids.push(build.core[1].id);
        path_ids.push(build.boots.id);
        for s in &build.situational {
            path_ids.push(s.id);
        }
        let mut path_strip = row().gap(px(4.)).items_center();
        for (idx, &iid) in path_ids.iter().enumerate() {
            if idx > 0 {
                path_strip = path_strip.child(
                    div()
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child("→"),
                );
            }
            path_strip = path_strip.child(self.item_tile(iid, if compact { 30. } else { 36. }, cx));
        }
        let path_card = row()
            .justify_between()
            .px_3()
            .py_2()
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                column()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(self.t(BuildPathTitle)),
                    )
                    .child(path_strip),
            )
            .when(!compact, |d| {
                d.child(
                    column()
                        .items_end()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_size(rems(11. / 16.))
                                .text_color(rgb(p.muted))
                                .child("Total cost"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .child(format!("{}g", build.total_gold)),
                        ),
                )
            });
        root = root.child(path_card);

        let item_card = |slot_tag: Option<&'static str>,
                         item_id: u32,
                         kind: BuildSlotKind,
                         reason: BuildReason,
                         fit_score: Option<u8>,
                         highlight: bool,
                         cx: &mut Context<Self>| {
            let info = item_info(item_id);
            let name = info.map_or("Unknown", |i| i.name);
            let gold = info.map_or(0, |i| i.gold);
            row()
                .flex_1()
                .min_w_0()
                .gap(px(10.))
                .p(px(9.))
                .rounded_lg()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(if highlight { p.brand_spark } else { p.border }))
                .child(self.item_tile(item_id, 34., cx))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            row()
                                .justify_between()
                                .gap_1()
                                .child(
                                    row()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(5.))
                                        .when_some(slot_tag, |d, tag| {
                                            d.child(
                                                div()
                                                    .flex_none()
                                                    .px(px(4.))
                                                    .py(px(1.))
                                                    .rounded_sm()
                                                    .bg(rgb(p.accent_soft))
                                                    .text_size(rems(11. / 16.))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(p.muted))
                                                    .child(tag),
                                            )
                                        })
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(p.text))
                                                .text_ellipsis()
                                                .child(name),
                                        ),
                                )
                                .child(
                                    row()
                                        .flex_none()
                                        .gap(px(5.))
                                        .when_some(fit_score, |d, sc| {
                                            d.child(
                                                div()
                                                    .px(px(5.))
                                                    .py(px(1.))
                                                    .rounded_full()
                                                    .bg(rgb(p.accent_soft))
                                                    .text_size(rems(11. / 16.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(p.text))
                                                    .child(format!("{sc}")),
                                            )
                                        })
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(p.muted))
                                                .child(format!("{gold}g")),
                                        ),
                                ),
                        )
                        .child(
                            row()
                                .gap(px(5.))
                                .items_center()
                                .when(highlight, |d| d.child(dot(p.brand_spark, 5.)))
                                .when(
                                    !matches!(
                                        kind,
                                        BuildSlotKind::Core
                                            | BuildSlotKind::Boots
                                            | BuildSlotKind::SupportQuest
                                    ),
                                    |d| {
                                        d.child(
                                            div()
                                                .px(px(5.))
                                                .py(px(1.))
                                                .rounded_sm()
                                                .bg(rgb(p.accent_soft))
                                                .text_size(rems(11. / 16.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(p.muted))
                                                .child(self.build_kind_badge(kind)),
                                        )
                                    },
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .text_ellipsis()
                                        .child(self.build_reason_text(reason)),
                                ),
                        ),
                )
        };

        // 0. Full Patch-Verified 9-Slot Rune Page Card (above core items for instant lobby setup!)
        let rp = &build.rune_page;
        let prim_tree_name = rune_tree_info(rp.primary_tree).map_or("Primary", |t| t.name);
        let sec_tree_name = rune_tree_info(rp.secondary_tree).map_or("Secondary", |t| t.name);
        let rune_reason_str = match rp.reason {
            RunePageReason::StandardKitOptimal => "Standard optimal page for this kit".to_owned(),
            RunePageReason::CutDownVsTanks(id) => {
                format!("Cut Down vs {} frontline", self.name(Some(id)))
            }
            RunePageReason::ResolveSecondWindVsPoke(id) => {
                format!("Second Wind pivoted vs {} poke", self.name(Some(id)))
            }
            RunePageReason::ResolveBonePlatingVsBurst(id) => {
                format!("Bone Plating pivoted vs {} burst", self.name(Some(id)))
            }
            RunePageReason::TenacityShardVsCc(id) => {
                format!("Tenacity shard vs {} CC", self.name(Some(id)))
            }
            RunePageReason::EarlyHpVsAllIn(id) => {
                format!("Flat HP shard vs {} all-in", self.name(Some(id)))
            }
            RunePageReason::GuardianVsEngage(id) => {
                format!("Guardian pivoted vs {} engage", self.name(Some(id)))
            }
            RunePageReason::FleetSustainVsDoublePoke(id) => {
                format!("Fleet Footwork vs {} double poke", self.name(Some(id)))
            }
            RunePageReason::AbsorbLifeVsPoke(id) => {
                format!("Absorb Life vs {} poke lane", self.name(Some(id)))
            }
            RunePageReason::ScalingStormVsTanks => "Gathering Storm vs tanky frontline".to_owned(),
            RunePageReason::RevitalizeWithEnchanter(id) => {
                format!("Revitalize amplified by {}", self.name(Some(id)))
            }
            RunePageReason::NoFreeBootsVsPoke(id) => {
                format!(
                    "Early boots vs {} poke (skip Free Boots)",
                    self.name(Some(id))
                )
            }
            RunePageReason::PtaVsSquishies => "Press the Attack burst into squishy comp".to_owned(),
        };
        let mut prim_col = column().flex_1().min_w_0().gap(px(3.)).child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(p.text))
                .child(format!("{} · {prim_tree_name}", self.t(RunePrimaryTitle))),
        );
        for (ri, &rid) in rp.primary.iter().enumerate() {
            let is_ks = ri == 0;
            let rname = rune_info(rid).map_or("Rune", |r| r.name);
            prim_col = prim_col.child(
                row()
                    .gap(px(6.))
                    .items_center()
                    .child(self.rune_tile(rid, if is_ks { 26. } else { 20. }, is_ks, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .font_weight(if is_ks {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(p.text))
                            .text_ellipsis()
                            .child(rname),
                    ),
            );
        }
        let mut sec_col = column().flex_1().min_w_0().gap(px(3.)).child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(p.text))
                .child(format!("{} · {sec_tree_name}", self.t(RuneSecondaryTitle))),
        );
        for &rid in &rp.secondary {
            let rname = rune_info(rid).map_or("Rune", |r| r.name);
            sec_col = sec_col.child(
                row()
                    .gap(px(6.))
                    .items_center()
                    .child(self.rune_tile(rid, 20., false, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgb(p.text))
                            .text_ellipsis()
                            .child(rname),
                    ),
            );
        }
        let shard_chip = |txt: &'static str| {
            div()
                .px(px(6.))
                .py(px(2.))
                .rounded_sm()
                .bg(rgb(p.accent_soft))
                .text_size(rems(11. / 16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(p.text))
                .child(txt)
        };
        sec_col = sec_col.child(
            column()
                .pt_1()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .child(self.t(RuneShardsTitle)),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(4.))
                        .child(shard_chip(rp.shards.0.label()))
                        .child(shard_chip(rp.shards.1.label()))
                        .child(shard_chip(rp.shards.2.label())),
                ),
        );
        root = root.child(
            column()
                .gap(px(5.))
                .px_3()
                .py(px(9.))
                .rounded_lg()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    row()
                        .justify_between()
                        .gap_2()
                        .child(
                            row()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text))
                                        .child(self.t(RunePageTitle)),
                                )
                                .when(rp.adapted, |d| {
                                    d.child(
                                        row()
                                            .gap(px(4.))
                                            .px(px(5.))
                                            .py(px(1.))
                                            .rounded_sm()
                                            .bg(rgb(p.accent_soft))
                                            .text_size(rems(11. / 16.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.text))
                                            .child(dot(p.brand_spark, 4.))
                                            .child(self.t(AdaptedBadge)),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .text_ellipsis()
                                .child(rune_reason_str),
                        ),
                )
                .child(
                    row()
                        .gap_4()
                        .items_start()
                        .when(compact, |d| d.flex_col().gap_2())
                        .child(prim_col)
                        .child(sec_col),
                ),
        );

        // Skill Max Order strip (e.g., Max W → Q → E  ·  Lv 1–3: W · Q · E)
        let sk = build.skill_order;
        let skill_chip = |ch: char, primary: bool| {
            div()
                .size(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_sm()
                .bg(rgb(if primary { p.accent_fill } else { p.elevated }))
                .border_1()
                .border_color(rgb(if primary { p.accent_fill } else { p.border }))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if primary { p.accent_text } else { p.text }))
                .child(ch.to_string())
        };
        root = root.child(
            row()
                .justify_between()
                .px_3()
                .py(px(6.))
                .rounded_lg()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    row()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(self.t(SkillOrderTitle)),
                        )
                        .child(skill_chip(sk.max_order[0], true))
                        .child(div().text_xs().text_color(rgb(p.muted)).child("→"))
                        .child(skill_chip(sk.max_order[1], false))
                        .child(div().text_xs().text_color(rgb(p.muted)).child("→"))
                        .child(skill_chip(sk.max_order[2], false)),
                )
                .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                    "Lv 1–3: {} · {} · {}",
                    sk.start[0], sk.start[1], sk.start[2]
                ))),
        );

        // 0b. Support Quest Upgrade (Season 16 Support slot 1)
        if let Some(sup) = build.support_item {
            root = root.child(
                column()
                    .gap_1()
                    .child(
                        row()
                            .gap_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(dot(p.brand_spark, 5.))
                            .child(self.t(BuildSupportQuestTitle)),
                    )
                    .child(item_card(
                        Some("Quest"),
                        sup.id,
                        sup.kind,
                        sup.reason,
                        Some(sup.fit_score),
                        true,
                        cx,
                    )),
            );
        }

        // 1. Core Items (1-2)
        root = root.child(
            column()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .child(self.t(BuildCoreTitle)),
                )
                .child(
                    row()
                        .gap_2()
                        .when(compact, |d| d.flex_col())
                        .child(item_card(
                            Some("1st"),
                            build.core[0].id,
                            build.core[0].kind,
                            build.core[0].reason,
                            None,
                            false,
                            cx,
                        ))
                        .child(item_card(
                            Some("2nd"),
                            build.core[1].id,
                            build.core[1].kind,
                            build.core[1].reason,
                            None,
                            false,
                            cx,
                        )),
                ),
        );

        // 2. Reactive Boots (+ Knockup note if applicable)
        let mut boots_col = column()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(self.t(BuildBootsTitle)),
            )
            .child(item_card(
                None,
                build.boots.id,
                build.boots.kind,
                build.boots.reason,
                None,
                false,
                cx,
            ));
        if let Some(ku_id) = build.knockup_note {
            boots_col = boots_col.child(
                row()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded_md()
                    .bg(rgb(p.accent_soft))
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(dot(p.accent, 4.))
                    .child(format!(
                        "Note: {} knockups are not reduced by Tenacity / Mercury's Treads.",
                        self.name(Some(ku_id))
                    )),
            );
        }
        root = root.child(boots_col);

        // 3. Early Component Alerts
        if !build.early_alerts.is_empty() {
            let mut alerts_col = column().gap_1().child(
                row()
                    .gap_1()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(dot(p.brand_spark, 5.))
                    .child(self.t(BuildEarlyTitle)),
            );
            for alert in &build.early_alerts {
                let timing_tag = alert.timing.map(|t| match t {
                    BuyTiming::BeforeSlot1 => self.t(BuyBeforeFirst),
                    BuyTiming::AfterSlot1 => self.t(BuyAfterFirst),
                    BuyTiming::AfterBoots => self.t(BuyAfterBoots),
                });
                alerts_col = alerts_col.child(item_card(
                    timing_tag,
                    alert.id,
                    alert.kind,
                    alert.reason,
                    None,
                    true,
                    cx,
                ));
            }
            root = root.child(alerts_col);
        }

        // 4. Situational Completed Items (3rd-5th, or 3rd-4th for Support)
        const SLOT_TAGS: [&str; 3] = ["3rd", "4th", "5th"];
        let sit_title = if build.support_item.is_some() {
            self.t(BuildSupportSitTitle)
        } else {
            self.t(BuildSituationalTitle)
        };
        let mut sit_col = column().gap_1().child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(p.muted))
                .child(sit_title),
        );
        for (idx, item) in build.situational.iter().enumerate() {
            sit_col = sit_col.child(item_card(
                SLOT_TAGS.get(idx).copied(),
                item.id,
                item.kind,
                item.reason,
                Some(item.fit_score),
                false,
                cx,
            ));
        }
        root = root.child(sit_col);

        // 5. Alternate Situational Swaps
        if !build.swaps.is_empty() {
            let mut swap_row = row().gap_2().when(compact, |d| d.flex_col());
            for sw in &build.swaps {
                swap_row =
                    swap_row.child(item_card(None, sw.id, sw.kind, sw.reason, None, false, cx));
            }
            root = root.child(
                column()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(self.t(BuildSwapsTitle)),
                    )
                    .child(swap_row),
            );
        }

        root
    }
    fn draft_mains_panel(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let tab_enabled = !self.board.settings;
        let role = self.board.role;
        let role_lbl = self.role(role);
        let available_cnt = self
            .board
            .main_evals
            .iter()
            .filter(|m| m.availability == MainAvailability::Available)
            .count();
        let edit_btn = row()
            .id("draft-edit-mains")
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_label(self.t(DraftMainsEditBtn))
            .px(px(10.))
            .py(px(4.))
            .rounded_md()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border))
            .text_size(rems(11. / 16.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(p.muted))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.open_mains_for_role(role, w, cx);
            }))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.open_mains_for_role(role, w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(format!("{} →", self.t(DraftMainsEditBtn)));

        let mut grid = column().gap(px(5.));
        let cols = if compact { 1 } else { 2 };
        for chunk in self.board.main_evals.chunks(cols) {
            let mut r = row().gap(px(6.)).items_stretch();
            for me in chunk {
                let id = me.id;
                let cname = self.name(Some(id));
                let is_available = me.availability == MainAvailability::Available;
                let (v_lbl, v_fg, v_bg, v_border) = match me.availability {
                    MainAvailability::Banned => (VerdictBanned, p.muted, p.bg, p.border),
                    MainAvailability::Taken => (VerdictTaken, p.muted, p.bg, p.border),
                    MainAvailability::LockedByYou => match me.verdict {
                        Some(MainVerdict::Great) => {
                            (VerdictGreat, p.creator_mark, p.accent_soft, p.accent_border)
                        }
                        Some(MainVerdict::Good) => {
                            (VerdictGood, p.blue, p.blue_soft, p.blue_border)
                        }
                        Some(MainVerdict::Risky) => {
                            (VerdictRisky, p.brand_spark, p.elevated, p.accent_border)
                        }
                        Some(MainVerdict::Avoid) => (VerdictAvoid, p.red, p.red_soft, p.red_border),
                        None => (VerdictLocked, p.muted, p.bg, p.border),
                    },
                    MainAvailability::Available => match me.verdict {
                        Some(MainVerdict::Great) => {
                            (VerdictGreat, p.creator_mark, p.accent_soft, p.accent_border)
                        }
                        Some(MainVerdict::Good) => {
                            (VerdictGood, p.blue, p.blue_soft, p.blue_border)
                        }
                        Some(MainVerdict::Risky) => {
                            (VerdictRisky, p.brand_spark, p.elevated, p.accent_border)
                        }
                        Some(MainVerdict::Avoid) => (VerdictAvoid, p.red, p.red_soft, p.red_border),
                        None => (VerdictGood, p.muted, p.bg, p.border),
                    },
                };
                let score = me.pick.as_ref().map(|pk| pk.fit_score);
                let top_reason = me
                    .pick
                    .as_ref()
                    .and_then(|pk| pk.reasons.first())
                    .map(|&rs| reason_visual_chip(rs));
                let top_risk = me
                    .pick
                    .as_ref()
                    .and_then(|pk| pk.risks.first())
                    .map(|&rk| risk_visual_chip(rk));

                let mut card = row()
                    .id(("draft-main", id))
                    .flex_1()
                    .min_w_0()
                    .px(px(8.))
                    .py(px(6.))
                    .gap(px(8.))
                    .items_center()
                    .rounded_lg()
                    .bg(rgb(if is_available { p.elevated } else { p.bg }))
                    .border_1()
                    .border_color(rgb(v_border))
                    .when(
                        matches!(
                            me.availability,
                            MainAvailability::Banned | MainAvailability::Taken
                        ),
                        |d| d.opacity(0.55),
                    )
                    .when(
                        is_available || me.availability == MainAvailability::LockedByYou,
                        |d| {
                            d.tooltip(self.champ_tooltip_builder(
                                self.board.blue,
                                self.board.role,
                                id,
                                None,
                            ))
                        },
                    )
                    .when(is_available, |d| {
                        d.when(tab_enabled, |b| b.tab_index(0))
                            .when(!tab_enabled, |b| b.tab_stop(false))
                            .role(gpui::Role::Button)
                            .aria_label(format!("{} {cname}", self.t(QuickPickBtn)))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.dispatch(Action::Accept(id), w, cx);
                            }))
                            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                    this.dispatch(Action::Accept(id), w, cx);
                                    cx.stop_propagation();
                                }
                            }))
                    })
                    .child(self.portrait(id, 32., cx))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(3.))
                            .child(
                                row()
                                    .justify_between()
                                    .gap(px(4.))
                                    .items_center()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.text))
                                            .text_ellipsis()
                                            .child(cname),
                                    )
                                    .child(
                                        row()
                                            .flex_none()
                                            .gap(px(4.))
                                            .items_center()
                                            .child(
                                                div()
                                                    .px(px(5.))
                                                    .py(px(1.))
                                                    .rounded_sm()
                                                    .bg(rgb(v_bg))
                                                    .border_1()
                                                    .border_color(rgb(v_border))
                                                    .text_size(rems(10.5 / 16.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(v_fg))
                                                    .child(self.t(v_lbl)),
                                            )
                                            .when_some(score, |srow, sc| {
                                                srow.child(
                                                    div()
                                                        .text_size(rems(11.5 / 16.))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(p.text))
                                                        .child(format!("{sc}")),
                                                )
                                            }),
                                    ),
                            )
                            .when(
                                top_reason.is_some()
                                    || top_risk.is_some()
                                    || me.availability == MainAvailability::LockedByYou,
                                |col_d| {
                                    let mut chips =
                                        row().gap(px(4.)).items_center().overflow_hidden();
                                    if me.availability == MainAvailability::LockedByYou {
                                        chips = chips.child(
                                            div()
                                                .px(px(4.))
                                                .py(px(1.))
                                                .rounded_sm()
                                                .bg(rgb(p.accent_fill))
                                                .text_size(rems(10.5 / 16.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(p.accent_text))
                                                .child(self.t(VerdictLocked)),
                                        );
                                    }
                                    if let Some((cid, lbl)) = top_reason {
                                        chips =
                                            chips.child(self.mini_signal_pill(cid, lbl, false, cx));
                                    }
                                    if let Some((cid, lbl)) = top_risk {
                                        chips =
                                            chips.child(self.mini_signal_pill(cid, lbl, true, cx));
                                    }
                                    col_d.child(chips)
                                },
                            ),
                    );
                if is_available || me.availability == MainAvailability::LockedByYou {
                    card = card.child(
                        row()
                            .id(("draft-main-build", id))
                            .tab_stop(false)
                            .flex_none()
                            .px(px(8.))
                            .py(px(4.))
                            .rounded_sm()
                            .bg(rgb(p.surface))
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_size(rems(10.5 / 16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                cx.stop_propagation();
                                this.dispatch(Action::InspectBuild(id), w, cx);
                            }))
                            .child(self.t(NavBuildShort)),
                    );
                }
                r = r.child(card);
            }
            if chunk.len() < cols {
                r = r.child(div().flex_1().min_w_0());
            }
            grid = grid.child(r);
        }

        column()
            .p(px(9.))
            .gap(px(6.))
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                row()
                    .justify_between()
                    .items_center()
                    .child(
                        row()
                            .gap(px(6.))
                            .items_center()
                            .child(lane_icon(role, 11., p.muted))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text))
                                    .child(format!("{} · {role_lbl}", self.t(DraftMainsTitle))),
                            )
                            .child(
                                div()
                                    .text_size(rems(11. / 16.))
                                    .text_color(rgb(p.muted))
                                    .child(format!("{available_cnt} open")),
                            ),
                    )
                    .child(edit_btn),
            )
            .child(grid)
    }
    fn mains_view(&self, compact: bool, w: &Window, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let tab_enabled = !self.board.settings;
        let active_role = self.mains_role;
        let role_lbl = self.role(active_role);
        let selected = self.board.role_mains(active_role);
        let selected_len = selected.len();
        let at_cap = selected_len >= MAX_MAINS_PER_ROLE;
        let total_mains: usize = self.board.mains_by_role.iter().map(Vec::len).sum();
        let placeholder = self.t(MainsSearchPlaceholder);
        let title = self.t(MainsPageTitle);
        self.mains_search_input.update(cx, |ti, _| {
            ti.configure(placeholder, title, placeholder, p);
        });
        let query_empty = self.mains_search_input.read(cx).text().trim().is_empty();
        let search_focused = self
            .mains_search_input
            .read(cx)
            .focus_handle()
            .is_focused(w);
        let filtered = self.mains_filtered_champions(cx);
        let filtered_len = filtered.len();
        let pool_title = format!("{role_lbl} {}", self.t(MainsSelectedTitle));

        // Pool coverage stats derived from tactical profiles.
        let mut ad_cnt = 0usize;
        let mut ap_cnt = 0usize;
        let mut hyb_cnt = 0usize;
        let mut blind_cnt = 0usize;
        for &id in selected {
            let prof = champion_profile(id);
            match prof.damage_kind() {
                DamageKind::Physical => ad_cnt += 1,
                DamageKind::Magic => ap_cnt += 1,
                DamageKind::Hybrid => hyb_cnt += 1,
            }
            if prof.tags.has(BLIND_SAFE) {
                blind_cnt += 1;
            }
        }
        let dmg_skewed = selected_len >= 3 && (ap_cnt + hyb_cnt == 0 || ad_cnt + hyb_cnt == 0);

        let build_coverage_pills = || {
            let mut pills = row().flex_wrap().gap(px(4.)).items_center();
            let dmg_border = if dmg_skewed {
                p.accent_border
            } else {
                p.border
            };
            if ad_cnt > 0 {
                pills = pills.child(
                    row()
                        .px(px(6.))
                        .py(px(2.))
                        .gap(px(4.))
                        .rounded_full()
                        .bg(rgb(p.bg))
                        .border_1()
                        .border_color(rgb(dmg_border))
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text))
                        .when(dmg_skewed, |d| d.child(dot(p.brand_spark, 5.)))
                        .child(format!("{} {ad_cnt}", self.t(AdShort))),
                );
            }
            if ap_cnt > 0 {
                pills = pills.child(
                    row()
                        .px(px(6.))
                        .py(px(2.))
                        .gap(px(4.))
                        .rounded_full()
                        .bg(rgb(p.bg))
                        .border_1()
                        .border_color(rgb(dmg_border))
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text))
                        .when(dmg_skewed, |d| d.child(dot(p.brand_spark, 5.)))
                        .child(format!("{} {ap_cnt}", self.t(ApShort))),
                );
            }
            if hyb_cnt > 0 {
                pills = pills.child(
                    div()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded_full()
                        .bg(rgb(p.bg))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.text))
                        .child(format!("{} {hyb_cnt}", self.t(HybridShort))),
                );
            }
            if blind_cnt > 0 {
                pills = pills.child(
                    div()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded_full()
                        .bg(rgb(p.accent_soft))
                        .border_1()
                        .border_color(rgb(p.accent_border))
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.creator_mark))
                        .child(format!("{blind_cnt} {}", self.t(MainsBlindSafe))),
                );
            }
            pills
        };

        // 5-lane segmented tabs with roving keyboard arrows.
        let mut role_tabs = row()
            .flex_none()
            .p(px(3.))
            .gap(px(2.))
            .rounded_xl()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .when(compact, |d| d.w_full());
        for (ri, &role) in ROLES.iter().enumerate() {
            let active = role == active_role;
            let count = self.board.role_mains(role).len();
            let fg = if active { p.accent_text } else { p.muted };
            let rlbl = self.role(role);
            let prev_role = ROLES[(ri + 4) % 5];
            let next_role = ROLES[(ri + 1) % 5];
            role_tabs = role_tabs.child(
                row()
                    .id(("mains-role", role as usize))
                    .when(compact, |d| d.flex_1().min_w_0())
                    .when(tab_enabled, |d| d.tab_index(0))
                    .when(!tab_enabled, |d| d.tab_stop(false))
                    .role(gpui::Role::Button)
                    .aria_selected(active)
                    .aria_label(format!(
                        "{rlbl} {} ({count} of {MAX_MAINS_PER_ROLE})",
                        self.t(MainsSelectedTitle)
                    ))
                    .h(px(34.))
                    .px(px(if compact { 7. } else { 12. }))
                    .gap(px(5.))
                    .justify_center()
                    .rounded_lg()
                    .bg(rgb(if active { p.accent_fill } else { p.surface }))
                    .border_1()
                    .border_color(rgb(if active { p.accent_border } else { p.surface }))
                    .text_xs()
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(rgb(fg))
                    .cursor_pointer()
                    .hover(move |s| {
                        if active {
                            s.bg(rgb(p.accent_hover))
                        } else {
                            s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                        }
                    })
                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_mains_role(role, cx);
                    }))
                    .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                        match e.keystroke.key.as_str() {
                            "enter" | "space" => {
                                this.set_mains_role(role, cx);
                                cx.stop_propagation();
                            }
                            "left" | "arrowleft" => {
                                this.set_mains_role(prev_role, cx);
                                cx.stop_propagation();
                            }
                            "right" | "arrowright" => {
                                this.set_mains_role(next_role, cx);
                                cx.stop_propagation();
                            }
                            _ => (),
                        }
                    }))
                    .child(lane_icon(role, 13., fg))
                    .when(!compact, |d| d.child(rlbl))
                    .when(count > 0, |d| {
                        d.child(
                            div()
                                .px(px(5.))
                                .py(px(1.))
                                .rounded_full()
                                .bg(rgb(if active { p.accent_text } else { p.accent_soft }))
                                .text_size(rems(10.5 / 16.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(if active { p.accent_fill } else { p.text }))
                                .child(format!("{count}")),
                        )
                    }),
            );
        }

        let title_block = column()
            .gap(px(1.))
            .min_w_0()
            .child(
                row()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .child(self.t(MainsPageTitle)),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(2.))
                            .rounded_full()
                            .bg(rgb(p.accent_soft))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.text))
                            .child(format!("{total_mains} {}", self.t(MainsPoolTotal))),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .text_ellipsis()
                    .child(self.t(MainsPageSubtitle)),
            );

        let cta_btn = row()
            .id("mains-back-draft")
            .flex_none()
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_label(format!("Open {} for {role_lbl}", self.t(NavDraft)))
            .h(px(36.))
            .px_4()
            .rounded_lg()
            .bg(rgb(p.primary_fill))
            .border_1()
            .border_color(rgb(p.primary_fill))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(p.primary_text))
            .cursor_pointer()
            .hover(move |s| {
                s.bg(rgb(p.primary_hover))
                    .border_color(rgb(p.primary_hover))
            })
            .focus_visible(move |s| s.border_color(rgb(p.text)))
            .on_click(cx.listener(|this, _, w, cx| {
                this.board.apply(Action::Select(this.mains_role));
                this.select_top_tab(0, w, cx);
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.board.apply(Action::Select(this.mains_role));
                    this.select_top_tab(0, w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(format!("{} →", self.t(NavDraft)));

        let header = if compact {
            column()
                .flex_none()
                .w_full()
                .gap(px(8.))
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(title_block)
                        .child(cta_btn),
                )
                .child(role_tabs)
        } else {
            column().flex_none().w_full().child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap_3()
                    .child(title_block)
                    .child(role_tabs)
                    .child(cta_btn),
            )
        };

        let clear_btn = |id: &'static str, cx: &mut Context<Self>| {
            row()
                .id(id)
                .when(tab_enabled, |b| b.tab_index(0))
                .when(!tab_enabled, |b| b.tab_stop(false))
                .role(gpui::Role::Button)
                .aria_label(format!("Clear all {role_lbl} champions"))
                .px(px(10.))
                .py(px(4.))
                .rounded_md()
                .bg(rgb(p.bg))
                .border_1()
                .border_color(rgb(p.border))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(p.muted))
                .cursor_pointer()
                .hover(move |s| {
                    s.bg(rgb(p.red_soft))
                        .border_color(rgb(p.red_border))
                        .text_color(rgb(p.red))
                })
                .focus_visible(move |s| s.border_color(rgb(p.accent)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.clear_mains_for_role(active_role, cx);
                }))
                .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        this.clear_mains_for_role(active_role, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(self.t(MainsClearLane))
        };

        let capacity_bar = div()
            .w_full()
            .h(px(3.))
            .rounded_full()
            .bg(rgb(p.bg))
            .overflow_hidden()
            .when(selected_len > 0, |d| {
                d.child(
                    div()
                        .h_full()
                        .w(relative(selected_len as f32 / MAX_MAINS_PER_ROLE as f32))
                        .rounded_full()
                        .bg(rgb(if at_cap {
                            p.brand_spark
                        } else {
                            p.primary_fill
                        })),
                )
            });

        // Shared search + scope toolbar.
        let search_box = row()
            .when(!compact, |d| d.flex_1().min_w_0())
            .when(compact, |d| d.flex_none().w_full())
            .h(px(40.))
            .px(px(10.))
            .gap(px(7.))
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(if search_focused { p.accent } else { p.border }))
            .child(search_icon(p.muted))
            .child(self.mains_search_input.clone())
            .when(!query_empty, |d| {
                d.child(
                    row()
                        .id("mains-search-clear")
                        .when(tab_enabled, |b| b.tab_index(0))
                        .when(!tab_enabled, |b| b.tab_stop(false))
                        .role(gpui::Role::Button)
                        .aria_label(self.t(ClearSearch))
                        .size(px(24.))
                        .justify_center()
                        .rounded_sm()
                        .border_1()
                        .border_color(rgb(p.bg))
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.mains_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                            this.reset_mains_scroll(false);
                            let fh = this.mains_search_input.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }))
                        .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                this.mains_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                                this.reset_mains_scroll(false);
                                let fh = this.mains_search_input.read(cx).focus_handle().clone();
                                w.focus(&fh, cx);
                                cx.notify();
                                cx.stop_propagation();
                            }
                        }))
                        .child("×"),
                )
            })
            .when(query_empty && !compact, |d| {
                d.child(
                    div()
                        .flex_none()
                        .px(px(5.))
                        .py(px(1.))
                        .rounded_sm()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child("/"),
                )
            });

        let scope_toggle = row()
            .flex_none()
            .when(compact, |d| d.w_full())
            .p(px(2.))
            .gap(px(2.))
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                row()
                    .id("mains-filter-role")
                    .when(compact, |d| d.flex_1().justify_center())
                    .when(tab_enabled, |b| b.tab_index(0))
                    .when(!tab_enabled, |b| b.tab_stop(false))
                    .role(gpui::Role::Button)
                    .aria_selected(self.mains_only_role)
                    .aria_label(format!("Show {role_lbl} champions only"))
                    .h(px(34.))
                    .px(px(12.))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if self.mains_only_role {
                        p.accent_border
                    } else {
                        p.bg
                    }))
                    .bg(rgb(if self.mains_only_role {
                        p.accent_fill
                    } else {
                        p.bg
                    }))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if self.mains_only_role {
                        p.accent_text
                    } else {
                        p.muted
                    }))
                    .cursor_pointer()
                    .hover(move |s| {
                        if self.mains_only_role {
                            s.bg(rgb(p.accent_hover))
                        } else {
                            s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                        }
                    })
                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mains_only_role = true;
                        this.reset_mains_scroll(false);
                        cx.notify();
                    }))
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            this.mains_only_role = true;
                            this.reset_mains_scroll(false);
                            cx.notify();
                            cx.stop_propagation();
                        }
                    }))
                    .child(self.t(MainsRoleFilterOnly)),
            )
            .child(
                row()
                    .id("mains-filter-all")
                    .when(compact, |d| d.flex_1().justify_center())
                    .when(tab_enabled, |b| b.tab_index(0))
                    .when(!tab_enabled, |b| b.tab_stop(false))
                    .role(gpui::Role::Button)
                    .aria_selected(!self.mains_only_role)
                    .aria_label("Show all 173 champions")
                    .h(px(34.))
                    .px(px(12.))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if !self.mains_only_role {
                        p.accent_border
                    } else {
                        p.bg
                    }))
                    .bg(rgb(if !self.mains_only_role {
                        p.accent_fill
                    } else {
                        p.bg
                    }))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if !self.mains_only_role {
                        p.accent_text
                    } else {
                        p.muted
                    }))
                    .cursor_pointer()
                    .hover(move |s| {
                        if !self.mains_only_role {
                            s.bg(rgb(p.accent_hover))
                        } else {
                            s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                        }
                    })
                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mains_only_role = false;
                        this.reset_mains_scroll(false);
                        cx.notify();
                    }))
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            this.mains_only_role = false;
                            this.reset_mains_scroll(false);
                            cx.notify();
                            cx.stop_propagation();
                        }
                    }))
                    .child(self.t(MainsRoleFilterAll)),
            );

        let search_toolbar = row()
            .flex_none()
            .gap(px(8.))
            .when(compact, |d| d.flex_col().items_stretch())
            .when(!compact, |d| d.items_center())
            .child(search_box)
            .when(!compact, |d| {
                d.child(
                    div()
                        .flex_none()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded_full()
                        .bg(rgb(p.bg))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .child(format!("{filtered_len}")),
                )
            })
            .child(scope_toggle);

        let cap_alert = row()
            .id("mains-cap-alert")
            .flex_none()
            .role(gpui::Role::Alert)
            .px(px(10.))
            .py(px(6.))
            .gap(px(7.))
            .items_center()
            .rounded_lg()
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.accent_border))
            .child(dot(p.brand_spark, 6.))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .child(self.t(MainsLimitReached)),
            );

        let empty_hits = column()
            .flex_1()
            .w_full()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .py_8()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .child(self.t(MainsNoHits)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.t(MainsNoHitsHint)),
            )
            .child(
                row()
                    .pt_1()
                    .gap(px(6.))
                    .when(!query_empty, |d| {
                        d.child(
                            row()
                                .id("mains-empty-clear-search")
                                .when(tab_enabled, |b| b.tab_index(0))
                                .when(!tab_enabled, |b| b.tab_stop(false))
                                .role(gpui::Role::Button)
                                .aria_label(self.t(ClearSearch))
                                .px(px(10.))
                                .py(px(5.))
                                .rounded_md()
                                .bg(rgb(p.bg))
                                .border_1()
                                .border_color(rgb(p.border))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.text))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(p.surface_hover)))
                                .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.mains_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                                    this.reset_mains_scroll(false);
                                    let fh =
                                        this.mains_search_input.read(cx).focus_handle().clone();
                                    w.focus(&fh, cx);
                                    cx.notify();
                                }))
                                .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                        this.mains_search_input
                                            .update(cx, |ti, cx| ti.clear(w, cx));
                                        this.reset_mains_scroll(false);
                                        let fh =
                                            this.mains_search_input.read(cx).focus_handle().clone();
                                        w.focus(&fh, cx);
                                        cx.notify();
                                        cx.stop_propagation();
                                    }
                                }))
                                .child(self.t(ClearSearch)),
                        )
                    })
                    .when(self.mains_only_role, |d| {
                        d.child(
                            row()
                                .id("mains-empty-show-all")
                                .when(tab_enabled, |b| b.tab_index(0))
                                .when(!tab_enabled, |b| b.tab_stop(false))
                                .role(gpui::Role::Button)
                                .aria_label(self.t(MainsShowAllBtn))
                                .px(px(10.))
                                .py(px(5.))
                                .rounded_md()
                                .bg(rgb(p.primary_fill))
                                .border_1()
                                .border_color(rgb(p.primary_fill))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.primary_text))
                                .cursor_pointer()
                                .hover(move |s| {
                                    s.bg(rgb(p.primary_hover))
                                        .border_color(rgb(p.primary_hover))
                                })
                                .focus_visible(move |s| s.border_color(rgb(p.text)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mains_only_role = false;
                                    this.reset_mains_scroll(false);
                                    cx.notify();
                                }))
                                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                        this.mains_only_role = false;
                                        this.reset_mains_scroll(false);
                                        cx.notify();
                                        cx.stop_propagation();
                                    }
                                }))
                                .child(self.t(MainsShowAllBtn)),
                        )
                    }),
            );

        if compact {
            let mut tray = column()
                .p(px(10.))
                .gap(px(8.))
                .rounded_xl()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    row()
                        .justify_between()
                        .items_center()
                        .child(
                            row()
                                .gap(px(6.))
                                .items_center()
                                .child(lane_icon(active_role, 12., p.muted))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text))
                                        .child(pool_title.clone()),
                                )
                                .child(
                                    row()
                                        .px(px(6.))
                                        .py(px(1.))
                                        .gap(px(4.))
                                        .rounded_full()
                                        .bg(rgb(p.bg))
                                        .border_1()
                                        .border_color(rgb(if at_cap {
                                            p.accent_border
                                        } else {
                                            p.border
                                        }))
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .when(at_cap, |d| d.child(dot(p.brand_spark, 5.)))
                                        .child(format!("{selected_len} / {MAX_MAINS_PER_ROLE}")),
                                ),
                        )
                        .when(!selected.is_empty(), |d| {
                            d.child(clear_btn("mains-clear-lane", cx))
                        }),
                )
                .child(capacity_bar);
            if selected.is_empty() {
                tray = tray.child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(self.t(MainsEmptyLane)),
                );
            } else {
                tray = tray.child(build_coverage_pills());
                let mut chips = row().flex_wrap().gap(px(6.));
                for &id in selected {
                    let cname = self.name(Some(id));
                    chips = chips.child(
                        row()
                            .id(("selected-main", id))
                            .when(tab_enabled, |d| d.tab_index(0))
                            .when(!tab_enabled, |d| d.tab_stop(false))
                            .role(gpui::Role::Button)
                            .aria_label(format!("Remove {cname} from {role_lbl} pool"))
                            .h(px(34.))
                            .pl(px(4.))
                            .pr(px(9.))
                            .gap(px(6.))
                            .items_center()
                            .rounded_lg()
                            .bg(rgb(p.accent_soft))
                            .border_1()
                            .border_color(rgb(p.accent_border))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_main(active_role, id, cx);
                            }))
                            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                                if matches!(
                                    e.keystroke.key.as_str(),
                                    "enter" | "space" | "backspace" | "delete"
                                ) {
                                    this.toggle_main(active_role, id, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .child(
                                div()
                                    .rounded_md()
                                    .overflow_hidden()
                                    .child(self.portrait(id, 24., cx)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text))
                                    .child(cname),
                            )
                            .child(div().text_xs().text_color(rgb(p.muted)).child("×")),
                    );
                }
                tray = tray.child(chips);
            }

            let mut catalog = column()
                .p(px(10.))
                .gap(px(8.))
                .rounded_xl()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(search_toolbar)
                .when(at_cap, |d| d.child(cap_alert));

            if filtered.is_empty() {
                catalog = catalog.child(empty_hits);
            } else {
                let mut grid = column().gap(px(8.));
                for (row_idx, chunk) in filtered.chunks(2).enumerate() {
                    let mut r = row().gap(px(8.)).items_stretch();
                    for (ci, &id) in chunk.iter().enumerate() {
                        let global_idx = row_idx * 2 + ci;
                        let is_sel = selected.contains(&id);
                        let cname = self.name(Some(id));
                        let disabled = !is_sel && at_cap;
                        let rate = CHAMPIONS[id].rates[active_role as usize];
                        let subtitle = if self.mains_only_role && rate > 0 {
                            format!("{} · {:.1}%", self.tag_label(id), f64::from(rate) / 1000.0)
                        } else {
                            format!(
                                "{} · {}",
                                self.tag_label(id),
                                self.t(damage_label_for(champion_profile(id).damage_kind()))
                            )
                        };
                        let is_top_match = !query_empty && global_idx == 0 && !disabled;
                        let aria_lbl = if disabled {
                            format!("{cname} — {role_lbl} pool is full")
                        } else if is_sel {
                            format!("Remove {cname} from {role_lbl} pool")
                        } else {
                            format!("Add {cname} to {role_lbl} pool")
                        };
                        r = r.child(
                            row()
                                .id(("mains-tile", id))
                                .flex_1()
                                .min_w_0()
                                .h(px(64.))
                                .px(px(8.))
                                .gap(px(8.))
                                .items_center()
                                .rounded_lg()
                                .bg(rgb(if is_sel { p.accent_soft } else { p.bg }))
                                .border_1()
                                .border_color(rgb(if is_sel { p.accent } else { p.border }))
                                .tooltip(self.champ_tooltip_builder(
                                    self.board.blue,
                                    active_role,
                                    id,
                                    None,
                                ))
                                .aria_label(aria_lbl)
                                .when(disabled, |d| d.opacity(0.45))
                                .when(!disabled, |d| {
                                    d.when(tab_enabled, |b| b.tab_index(0))
                                        .when(!tab_enabled, |b| b.tab_stop(false))
                                        .role(gpui::Role::Button)
                                        .aria_selected(is_sel)
                                        .cursor_pointer()
                                        .hover(move |s| {
                                            if is_sel {
                                                s.bg(rgb(p.surface_hover))
                                            } else {
                                                s.bg(rgb(p.surface_hover))
                                                    .border_color(rgb(p.accent_border))
                                            }
                                        })
                                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            this.select_main_from_catalog(id, w, cx);
                                        }))
                                        .on_key_down(cx.listener(
                                            move |this, e: &KeyDownEvent, w, cx| {
                                                if matches!(
                                                    e.keystroke.key.as_str(),
                                                    "enter" | "space"
                                                ) {
                                                    this.select_main_from_catalog(id, w, cx);
                                                    cx.stop_propagation();
                                                }
                                            },
                                        ))
                                })
                                .child(
                                    div()
                                        .flex_none()
                                        .rounded_md()
                                        .overflow_hidden()
                                        .child(self.portrait(id, 36., cx)),
                                )
                                .child(
                                    column()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(1.))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(if is_sel {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::MEDIUM
                                                })
                                                .text_color(rgb(p.text))
                                                .text_ellipsis()
                                                .child(cname),
                                        )
                                        .child(
                                            div()
                                                .text_size(rems(11.5 / 16.))
                                                .text_color(rgb(p.muted))
                                                .text_ellipsis()
                                                .child(subtitle),
                                        ),
                                )
                                .when(is_sel, |d| {
                                    d.child(
                                        div()
                                            .flex_none()
                                            .size(px(22.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .bg(rgb(p.primary_fill))
                                            .text_size(rems(11. / 16.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.primary_text))
                                            .child("✓"),
                                    )
                                })
                                .when(!is_sel && is_top_match, |d| {
                                    d.child(
                                        div()
                                            .flex_none()
                                            .px(px(5.))
                                            .py(px(1.))
                                            .rounded_sm()
                                            .bg(rgb(p.surface))
                                            .border_1()
                                            .border_color(rgb(p.accent_border))
                                            .text_size(rems(11. / 16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.text))
                                            .child("↵"),
                                    )
                                })
                                .when(!is_sel && !is_top_match && !disabled, |d| {
                                    d.child(
                                        div()
                                            .flex_none()
                                            .text_sm()
                                            .text_color(rgb(p.muted))
                                            .child("+"),
                                    )
                                }),
                        );
                    }
                    if chunk.len() < 2 {
                        r = r.child(div().flex_1().min_w_0());
                    }
                    grid = grid.child(r);
                }
                catalog = catalog.child(grid);
            }

            return column()
                .w_full()
                .gap(px(10.))
                .pb_3()
                .child(header)
                .child(tray)
                .child(catalog);
        }

        // Desktop 2-pane split workspace.
        let mut selected_list = column().gap(px(6.)).pb_1();
        for &id in selected {
            let cname = self.name(Some(id));
            let prof = champion_profile(id);
            let dmg_lbl = self.t(damage_label_for(prof.damage_kind()));
            let blind_suffix = if prof.tags.has(BLIND_SAFE) {
                format!(" · {}", self.t(MainsBlindSafe))
            } else {
                String::new()
            };
            selected_list = selected_list.child(
                row()
                    .id(("selected-main", id))
                    .w_full()
                    .min_h(px(56.))
                    .px(px(8.))
                    .py(px(6.))
                    .gap(px(9.))
                    .items_center()
                    .rounded_lg()
                    .bg(rgb(p.bg))
                    .border_1()
                    .border_color(rgb(p.border))
                    .hover(move |s| s.bg(rgb(p.surface_hover)))
                    .tooltip(self.champ_tooltip_builder(self.board.blue, active_role, id, None))
                    .child(
                        div()
                            .flex_none()
                            .rounded_md()
                            .overflow_hidden()
                            .child(self.portrait(id, 32., cx)),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text))
                                    .text_ellipsis()
                                    .child(cname),
                            )
                            .child(
                                div()
                                    .text_size(rems(11.5 / 16.))
                                    .text_color(rgb(p.muted))
                                    .text_ellipsis()
                                    .child(format!(
                                        "{} · {dmg_lbl}{blind_suffix}",
                                        self.tag_label(id)
                                    )),
                            ),
                    )
                    .child(
                        row()
                            .id(("selected-main-rm", id))
                            .flex_none()
                            .size(px(28.))
                            .justify_center()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(p.bg))
                            .when(tab_enabled, |b| b.tab_index(0))
                            .when(!tab_enabled, |b| b.tab_stop(false))
                            .role(gpui::Role::Button)
                            .aria_label(format!("Remove {cname} from {role_lbl} pool"))
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.red_soft)).text_color(rgb(p.red)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_main(active_role, id, cx);
                            }))
                            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                                if matches!(
                                    e.keystroke.key.as_str(),
                                    "enter" | "space" | "backspace" | "delete"
                                ) {
                                    this.toggle_main(active_role, id, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .child("×"),
                    ),
            );
        }

        let left_pane = column()
            .w(px(324.))
            .flex_none()
            .h_full()
            .min_h_0()
            .p_3()
            .gap(px(10.))
            .rounded_xl()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(
                        row()
                            .gap(px(6.))
                            .items_center()
                            .min_w_0()
                            .child(lane_icon(active_role, 13., p.muted))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text))
                                    .text_ellipsis()
                                    .child(pool_title),
                            )
                            .child(
                                row()
                                    .flex_none()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .gap(px(4.))
                                    .rounded_full()
                                    .bg(rgb(p.bg))
                                    .border_1()
                                    .border_color(rgb(if at_cap {
                                        p.accent_border
                                    } else {
                                        p.border
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if at_cap { p.text } else { p.muted }))
                                    .when(at_cap, |d| d.child(dot(p.brand_spark, 5.)))
                                    .child(format!("{selected_len} / {MAX_MAINS_PER_ROLE}")),
                            ),
                    )
                    .when(!selected.is_empty(), |d| {
                        d.child(clear_btn("mains-clear-lane", cx))
                    }),
            )
            .child(capacity_bar)
            .when(!selected.is_empty(), |d| d.child(build_coverage_pills()))
            .child(
                div()
                    .id("mains-selected-scroll")
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.mains_selected_scroll)
                    .pr_1()
                    .child(if selected.is_empty() {
                        column()
                            .w_full()
                            .py_10()
                            .px_3()
                            .gap(px(6.))
                            .items_center()
                            .justify_center()
                            .child(lane_icon(active_role, 22., p.muted))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.text))
                                    .text_center()
                                    .child(self.t(MainsEmptyLane)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .text_center()
                                    .child(self.t(MainsEmptyLaneHint)),
                            )
                            .into_any_element()
                    } else {
                        selected_list.into_any_element()
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .pt(px(8.))
                    .border_t_1()
                    .border_color(rgb(p.divider))
                    .text_size(rems(11. / 16.))
                    .text_color(rgb(p.muted))
                    .child(self.t(MainsKbdHint)),
            );

        let right_pane_content: AnyElement = if filtered.is_empty() {
            empty_hits.into_any_element()
        } else {
            let cols = 3usize;
            let row_count = filtered.len().div_ceil(cols);
            let list_ids = Arc::new(filtered);
            let has_query = !query_empty;
            let only_role = self.mains_only_role;
            uniform_list(
                "mains-catalog-grid",
                row_count,
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    let p = this.palette();
                    let tab_enabled = !this.board.settings;
                    let selected = this.board.role_mains(active_role);
                    let at_cap = selected.len() >= MAX_MAINS_PER_ROLE;
                    let role_lbl = this.role(active_role);
                    let mut rows_out = Vec::with_capacity(range.len());
                    for row_idx in range {
                        let start = row_idx * cols;
                        let end = (start + cols).min(list_ids.len());
                        let mut r = row().size_full().gap(px(8.)).items_stretch();
                        for (offset, &id) in list_ids[start..end].iter().enumerate() {
                            let global_idx = start + offset;
                            let is_sel = selected.contains(&id);
                            let cname = this.name(Some(id));
                            let disabled = !is_sel && at_cap;
                            let rate = CHAMPIONS[id].rates[active_role as usize];
                            let subtitle = if only_role && rate > 0 {
                                format!("{} · {:.1}%", this.tag_label(id), f64::from(rate) / 1000.0)
                            } else {
                                format!(
                                    "{} · {}",
                                    this.tag_label(id),
                                    this.t(damage_label_for(champion_profile(id).damage_kind()))
                                )
                            };
                            let is_top_match = has_query && global_idx == 0 && !disabled;
                            let aria_lbl = if disabled {
                                format!("{cname} — {role_lbl} pool is full")
                            } else if is_sel {
                                format!("Remove {cname} from {role_lbl} pool")
                            } else {
                                format!("Add {cname} to {role_lbl} pool")
                            };
                            r = r.child(
                                row()
                                    .id(("mains-tile", id))
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .px(px(9.))
                                    .gap(px(9.))
                                    .items_center()
                                    .rounded_lg()
                                    .bg(rgb(if is_sel { p.accent_soft } else { p.bg }))
                                    .border_1()
                                    .border_color(rgb(if is_sel {
                                        p.accent_border
                                    } else {
                                        p.border
                                    }))
                                    .tooltip(this.champ_tooltip_builder(
                                        this.board.blue,
                                        active_role,
                                        id,
                                        None,
                                    ))
                                    .aria_label(aria_lbl)
                                    .when(disabled, |d| d.opacity(0.45))
                                    .when(!disabled, |d| {
                                        d.when(tab_enabled, |b| b.tab_index(0))
                                            .when(!tab_enabled, |b| b.tab_stop(false))
                                            .role(gpui::Role::Button)
                                            .aria_selected(is_sel)
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_sel {
                                                    s.bg(rgb(p.surface_hover))
                                                } else {
                                                    s.bg(rgb(p.surface_hover))
                                                        .border_color(rgb(p.accent_border))
                                                }
                                            })
                                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                            .on_click(cx.listener(move |this, _, w, cx| {
                                                this.select_main_from_catalog(id, w, cx);
                                            }))
                                            .on_key_down(cx.listener(
                                                move |this, e: &KeyDownEvent, w, cx| {
                                                    if matches!(
                                                        e.keystroke.key.as_str(),
                                                        "enter" | "space"
                                                    ) {
                                                        this.select_main_from_catalog(id, w, cx);
                                                        cx.stop_propagation();
                                                    }
                                                },
                                            ))
                                    })
                                    .child(
                                        div()
                                            .flex_none()
                                            .rounded_md()
                                            .overflow_hidden()
                                            .child(this.portrait(id, 38., cx)),
                                    )
                                    .child(
                                        column()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(1.))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(if is_sel {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(rgb(p.text))
                                                    .text_ellipsis()
                                                    .child(cname),
                                            )
                                            .child(
                                                div()
                                                    .text_size(rems(11.5 / 16.))
                                                    .text_color(rgb(p.muted))
                                                    .text_ellipsis()
                                                    .child(subtitle),
                                            ),
                                    )
                                    .when(is_sel, |d| {
                                        d.child(
                                            div()
                                                .flex_none()
                                                .size(px(22.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .bg(rgb(p.primary_fill))
                                                .text_size(rems(11. / 16.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(p.primary_text))
                                                .child("✓"),
                                        )
                                    })
                                    .when(!is_sel && is_top_match, |d| {
                                        d.child(
                                            div()
                                                .flex_none()
                                                .px(px(5.))
                                                .py(px(1.))
                                                .rounded_sm()
                                                .bg(rgb(p.surface))
                                                .border_1()
                                                .border_color(rgb(p.accent_border))
                                                .text_size(rems(11. / 16.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(p.text))
                                                .child("↵"),
                                        )
                                    })
                                    .when(!is_sel && !is_top_match && !disabled, |d| {
                                        d.child(
                                            div()
                                                .flex_none()
                                                .size(px(22.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .bg(rgb(p.surface))
                                                .border_1()
                                                .border_color(rgb(p.border))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(p.muted))
                                                .child("+"),
                                        )
                                    }),
                            );
                        }
                        for _ in (end - start)..cols {
                            r = r.child(div().flex_1().min_w_0());
                        }
                        rows_out.push(div().h(px(74.)).w_full().pb(px(8.)).pr_1().child(r));
                    }
                    rows_out
                }),
            )
            .track_scroll(&self.mains_grid_scroll)
            .flex_1()
            .w_full()
            .min_h_0()
            .into_any_element()
        };

        let right_pane = column()
            .flex_1()
            .min_w_0()
            .h_full()
            .min_h_0()
            .p_3()
            .gap(px(10.))
            .rounded_xl()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(search_toolbar)
            .when(at_cap, |d| d.child(cap_alert))
            .child(right_pane_content);

        column()
            .flex_1()
            .size_full()
            .min_h_0()
            .gap(px(12.))
            .child(header)
            .child(
                row()
                    .items_stretch()
                    .flex_1()
                    .size_full()
                    .min_h_0()
                    .gap(px(14.))
                    .child(left_pane)
                    .child(right_pane),
            )
    }
    fn choices(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let mut list = column()
            .min_w_0()
            .gap(px(7.))
            .when(!compact, |d| d.flex_1());

        let mut filters = row().flex_wrap().items_center().gap(px(4.));
        for (fi, &filter) in DRAFT_FILTERS.iter().enumerate() {
            let active = filter == self.board.filter;
            let eff_pool_len = self.board.effective_pool_for_role(self.board.role).len();
            let text = if filter == DraftFilter::MyPool && eff_pool_len > 0 {
                format!("{} ({eff_pool_len})", self.filter_label(filter))
            } else {
                self.filter_label(filter).to_owned()
            };
            filters = filters.child(
                self.button(("filter", fi), Action::SetFilter(filter), cx)
                    .aria_selected(active)
                    .px(px(9.))
                    .py(px(5.))
                    .rounded_full()
                    .text_xs()
                    .border_color(rgb(if active { p.accent_border } else { p.surface }))
                    .bg(rgb(if active { p.accent_fill } else { p.surface }))
                    .text_color(rgb(if active { p.accent_text } else { p.muted }))
                    .when(active, |d| d.font_weight(FontWeight::MEDIUM))
                    .child(text),
            );
        }
        if self.board.main_evals.is_empty() {
            let cur_role = self.board.role;
            filters = filters.child(
                row()
                    .id("draft-set-mains")
                    .tab_stop(false)
                    .role(gpui::Role::Button)
                    .px(px(9.))
                    .py(px(5.))
                    .rounded_full()
                    .bg(rgb(p.bg))
                    .border_1()
                    .border_color(rgb(p.border))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(rgb(p.primary_soft))
                            .border_color(rgb(p.primary_border))
                            .text_color(rgb(p.text))
                    })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.open_mains_for_role(cur_role, w, cx);
                    }))
                    .child(self.t(DraftMainsAddPrompt)),
            );
        }
        list = list.child(filters);
        if !self.board.main_evals.is_empty() {
            list = list.child(self.draft_mains_panel(compact, cx));
        }

        // Live League Client hover analysis card (no reveal animation)
        if let Some((hid, hpick, hdelta)) = &self.board.hover_eval {
            let hid = *hid;
            let hprof = champion_profile(hid);
            let hname = self.name(Some(hid));
            let dmg_str = format!("AD {}% / AP {}%", hprof.ad, hprof.ap);
            let curve_str = format!(
                "{}: E{} · M{} · L{}",
                self.t(PowerCurve),
                hprof.early,
                hprof.mid,
                hprof.late
            );
            let mut hover_card = column()
                .p_3()
                .gap(px(7.))
                .rounded_lg()
                .bg(rgb(p.elevated))
                .border_1()
                .border_color(rgb(p.accent_border))
                .shadow_sm()
                .child(
                    row()
                        .justify_between()
                        .child(
                            row()
                                .flex_1()
                                .min_w_0()
                                .gap(px(10.))
                                .child(self.portrait(hid, 38., cx))
                                .child(
                                    column()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(2.))
                                        .child(
                                            row()
                                                .gap(px(6.))
                                                .items_center()
                                                .child(
                                                    div()
                                                        .px(px(5.))
                                                        .py(px(1.))
                                                        .rounded_sm()
                                                        .bg(rgb(p.accent_soft))
                                                        .text_size(rems(11. / 16.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(p.accent))
                                                        .child(self.t(HoverCardTitle)),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(p.text))
                                                        .text_ellipsis()
                                                        .child(hname),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(rems(11.5 / 16.))
                                                .text_color(rgb(p.muted))
                                                .text_ellipsis()
                                                .child(format!(
                                                    "{} · {dmg_str} · {curve_str}",
                                                    self.role(self.board.role)
                                                )),
                                        ),
                                ),
                        )
                        .child(fit_ring(
                            hpick.fit_score,
                            36.,
                            p.primary_fill,
                            p.border,
                            p.text,
                        )),
                )
                .child(
                    row()
                        .gap(px(10.))
                        .child(micro_axis_bar(self.t(AxisComp), hpick.breakdown.comp, &p))
                        .child(micro_axis_bar(
                            self.t(AxisCounter),
                            hpick.breakdown.counter,
                            &p,
                        ))
                        .child(micro_axis_bar(
                            self.t(AxisSynergy),
                            hpick.breakdown.synergy,
                            &p,
                        ))
                        .child(micro_axis_bar(
                            self.t(AxisMeta),
                            hpick.breakdown.viability,
                            &p,
                        )),
                );
            let mut h_chips = row().flex_wrap().gap(px(5.)).items_center();
            for (ri, &reason) in hpick.reasons.iter().take(4).enumerate() {
                let (cid, lbl) = reason_visual_chip(reason);
                h_chips = h_chips.child(self.signal_chip(
                    ("hreason", ri),
                    cid,
                    lbl,
                    self.reason_text(reason),
                    if matches!(reason, DraftReason::IconicDuo(_)) {
                        SignalTone::Accent
                    } else {
                        SignalTone::Neutral
                    },
                    cx,
                ));
            }
            for (ki, &risk) in hpick.risks.iter().take(2).enumerate() {
                let (cid, lbl) = risk_visual_chip(risk);
                h_chips = h_chips.child(self.signal_chip(
                    ("hrisk", ki),
                    cid,
                    lbl,
                    self.risk_text(risk),
                    SignalTone::Risk,
                    cx,
                ));
            }
            hover_card = hover_card.child(h_chips);
            hover_card = hover_card.child(
                row()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(rems(11.5 / 16.))
                            .text_color(rgb(p.muted))
                            .text_ellipsis()
                            .child(
                                hdelta
                                    .cleared_warnings
                                    .first()
                                    .map(|&w| format!("✓ Clears {}", self.warning_label(w)))
                                    .unwrap_or_else(|| {
                                        format!(
                                            "AD {}→{}% · Late {}→{}",
                                            hdelta.ad_before,
                                            hdelta.ad_after,
                                            hdelta.late_before,
                                            hdelta.late_after
                                        )
                                    }),
                            ),
                    )
                    .child(
                        self.primary_button("hover-open-build", Action::InspectBuild(hid), cx)
                            .h(px(26.))
                            .px(px(10.))
                            .bg(rgb(p.primary_fill))
                            .border_color(rgb(p.primary_fill))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.primary_text))
                            .child(self.t(BuildRunesBtn)),
                    ),
            );
            list = list.child(hover_card);
        }

        // Side-by-Side Pick Compare card when 2 candidates are selected
        if self.board.compare_ids.len() == 2 {
            let a_id = self.board.compare_ids[0];
            let b_id = self.board.compare_ids[1];
            if let (Some(pa), Some(pb)) = (
                self.board.choices.iter().find(|c| c.id == a_id),
                self.board.choices.iter().find(|c| c.id == b_id),
            ) {
                let da = self.board.preview_choice(a_id);
                let db = self.board.preview_choice(b_id);
                let mk_col = |pick: &draft_core::DraftPick,
                              delta: &draft_core::CompDelta,
                              other_score: u8,
                              cx: &mut Context<Self>| {
                    let lead = pick.fit_score >= other_score;
                    column()
                        .flex_1()
                        .min_w_0()
                        .p_2()
                        .gap(px(4.))
                        .rounded_md()
                        .bg(rgb(p.elevated))
                        .border_1()
                        .border_color(rgb(if lead { p.accent_border } else { p.border }))
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    row()
                                        .gap(px(6.))
                                        .child(self.portrait(pick.id, 26., cx))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(p.text))
                                                .child(self.name(Some(pick.id))),
                                        ),
                                )
                                .child(
                                    div()
                                        .px(px(6.))
                                        .py(px(1.))
                                        .rounded_full()
                                        .bg(rgb(if lead { p.accent_soft } else { p.surface }))
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(if lead { p.accent } else { p.text }))
                                        .child(format!("{}", pick.fit_score)),
                                ),
                        )
                        .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                            "Comp {} · Cnt {} · Syn {} · Meta {}",
                            pick.breakdown.comp,
                            pick.breakdown.counter,
                            pick.breakdown.synergy,
                            pick.breakdown.viability
                        )))
                        .child(div().text_xs().text_color(rgb(p.text)).child(format!(
                            "AD {}%→{}% · Front {:+} · Eng {:+}",
                            delta.ad_before,
                            delta.ad_after,
                            delta.frontline_delta,
                            delta.engage_delta
                        )))
                        .child(
                            self.primary_button(("cmp-pick", pick.id), Action::Accept(pick.id), cx)
                                .h_7()
                                .rounded_md()
                                .bg(rgb(p.primary_fill))
                                .border_color(rgb(p.primary_fill))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.primary_text))
                                .child(format!("Pick {}", self.name(Some(pick.id)))),
                        )
                };
                list = list.child(
                    column()
                        .p_2()
                        .gap_2()
                        .rounded_lg()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.accent_border))
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text))
                                        .child(self.t(CompareTitle)),
                                )
                                .child(
                                    self.button("cmp-clear", Action::ClearCompare, cx)
                                        .h_6()
                                        .px_2()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child("Clear"),
                                ),
                        )
                        .child(
                            row()
                                .gap_2()
                                .when(compact, |d| d.flex_col())
                                .child(mk_col(pa, &da, pb.fit_score, cx))
                                .child(mk_col(pb, &db, pa.fit_score, cx)),
                        ),
                );
            }
        }

        if self.board.choices.is_empty() {
            return list.child(div().text_color(rgb(p.muted)).child(self.t(Label::Empty)));
        }

        for (i, pick) in self.board.choices.iter().enumerate() {
            let open = self.board.expanded == Some(i);
            let name = self.name(Some(pick.id));
            let dmg_tag = self.damage_label(pick.damage);
            let is_ap = pick.damage == DamageKind::Magic;
            let is_hybrid = pick.damage == DamageKind::Hybrid;
            let dmg_badge = div()
                .flex_none()
                .px(px(4.))
                .py(px(1.))
                .rounded_sm()
                .text_size(rems(10.5 / 16.))
                .font_weight(FontWeight::MEDIUM)
                .bg(rgb(if is_ap {
                    p.blue_soft
                } else if is_hybrid {
                    p.accent_soft
                } else {
                    p.surface
                }))
                .border_1()
                .border_color(rgb(if is_ap {
                    p.blue_border
                } else if is_hybrid {
                    p.accent_border
                } else {
                    p.border
                }))
                .text_color(rgb(if is_ap { p.blue } else { p.text }))
                .child(dmg_tag);
            let score_pill = if open {
                fit_ring(pick.fit_score, 36., p.primary_fill, p.border, p.text)
            } else {
                div()
                    .px(px(7.))
                    .py(px(2.))
                    .rounded_full()
                    .bg(rgb(p.surface))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.text))
                    .child(format!("{}", pick.fit_score))
            };
            let top_chip = pick.reasons.first().map(|&r| reason_visual_chip(r));

            let head = self
                .button(("card", i), Action::Expand(i), cx)
                .when(!open, |d| {
                    d.tooltip(self.champ_tooltip_builder(
                        self.board.blue,
                        self.board.role,
                        pick.id,
                        None,
                    ))
                })
                .justify_between()
                .rounded_lg()
                .px_3()
                .bg(rgb(if open { p.elevated } else { p.bg }))
                .border_color(rgb(if open { p.elevated } else { p.bg }))
                .h(px(if compact {
                    44.
                } else if open {
                    58.
                } else {
                    46.
                }))
                .child(
                    row()
                        .flex_1()
                        .min_w_0()
                        .gap(px(9.))
                        .items_center()
                        .child(
                            div()
                                .flex_none()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(if open { p.accent } else { p.muted }))
                                .child(format!("{:02}", i + 1)),
                        )
                        .child(self.portrait(
                            pick.id,
                            if compact {
                                30.
                            } else if open {
                                42.
                            } else {
                                32.
                            },
                            cx,
                        ))
                        .child(
                            row()
                                .flex_1()
                                .min_w_0()
                                .gap(px(6.))
                                .items_center()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text))
                                        .when(open && !compact, |d| d.text_lg())
                                        .text_ellipsis()
                                        .child(name),
                                )
                                .child(dmg_badge)
                                .when(self.board.my_pool.contains(&pick.id), |d| {
                                    d.child(
                                        div()
                                            .flex_none()
                                            .px(px(4.))
                                            .py(px(1.))
                                            .rounded_sm()
                                            .bg(rgb(p.accent_soft))
                                            .text_size(rems(10.5 / 16.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.accent))
                                            .child(self.t(PoolBadge)),
                                    )
                                }),
                        )
                        .when(!open && !compact, |d| {
                            if let Some((cid, lbl)) = top_chip {
                                d.child(self.mini_signal_pill(cid, lbl, false, cx))
                            } else {
                                d
                            }
                        }),
                )
                .child(
                    row()
                        .gap_2()
                        .flex_none()
                        .items_center()
                        .child(score_pill)
                        .child(
                            div()
                                .size(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_md()
                                .bg(rgb(if open { p.accent_soft } else { p.surface }))
                                .border_1()
                                .border_color(rgb(if open { p.accent_border } else { p.border }))
                                .text_xs()
                                .text_color(rgb(if open { p.accent } else { p.muted }))
                                .child(if open { "▾" } else { "▸" }),
                        ),
                );
            let mut card = column()
                .gap_0()
                .rounded_lg()
                .when(!open, |d| d.border_1().border_color(rgb(p.border)))
                .when(open, |d| {
                    d.border_1()
                        .border_color(rgb(p.accent_border))
                        .bg(rgb(p.elevated))
                        .shadow_sm()
                })
                .child(head);
            if open {
                let breakdown_strip = row()
                    .gap(px(10.))
                    .child(micro_axis_bar(self.t(AxisComp), pick.breakdown.comp, &p))
                    .child(micro_axis_bar(
                        self.t(AxisCounter),
                        pick.breakdown.counter,
                        &p,
                    ))
                    .child(micro_axis_bar(
                        self.t(AxisSynergy),
                        pick.breakdown.synergy,
                        &p,
                    ))
                    .child(micro_axis_bar(
                        self.t(AxisMeta),
                        pick.breakdown.viability,
                        &p,
                    ));

                let mut signal_row = row().flex_wrap().gap(px(5.)).items_center();
                for (ri, &reason) in pick.reasons.iter().take(4).enumerate() {
                    let (cid, lbl) = reason_visual_chip(reason);
                    signal_row = signal_row.child(self.signal_chip(
                        ("reason-chip", i * 10 + ri),
                        cid,
                        lbl,
                        self.reason_text(reason),
                        if matches!(reason, DraftReason::IconicDuo(_)) {
                            SignalTone::Accent
                        } else {
                            SignalTone::Neutral
                        },
                        cx,
                    ));
                }
                for (ki, &risk) in pick.risks.iter().take(2).enumerate() {
                    let (cid, lbl) = risk_visual_chip(risk);
                    signal_row = signal_row.child(self.signal_chip(
                        ("risk-chip", i * 10 + ki),
                        cid,
                        lbl,
                        self.risk_text(risk),
                        SignalTone::Risk,
                        cx,
                    ));
                }
                let delta = self.board.preview_choice(pick.id);
                if let Some(&cleared) = delta.cleared_warnings.first() {
                    let clr_lbl = self.warning_label(cleared);
                    signal_row = signal_row.child(
                        row()
                            .id(("cleared-chip", i))
                            .h(px(22.))
                            .px(px(7.))
                            .gap(px(4.))
                            .items_center()
                            .rounded_full()
                            .bg(rgb(p.accent_soft))
                            .border_1()
                            .border_color(rgb(p.accent_border))
                            .tooltip(move |_, cx| {
                                cx.new(|_| TextTooltip {
                                    text: format!(
                                        "Clears team warning: {clr_lbl} · AD {}→{}% · Late {}→{}",
                                        delta.ad_before,
                                        delta.ad_after,
                                        delta.late_before,
                                        delta.late_after
                                    ),
                                    bg: p.elevated,
                                    border: p.border,
                                    fg: p.text,
                                })
                                .into()
                            })
                            .child(
                                div()
                                    .text_size(rems(11.5 / 16.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.accent))
                                    .child(format!("✓ {clr_lbl}")),
                            ),
                    );
                }

                let slot = self.board.target();
                let current = self.board.draft.picks()[slot];
                let action_label = if current.is_some() {
                    format!("{} → {name}", self.t(Replace))
                } else {
                    format!("{} {name}", self.t(QuickPickBtn))
                };
                let details = column()
                    .gap(px(8.))
                    .px_3()
                    .pb(px(10.))
                    .pt(px(2.))
                    .child(breakdown_strip)
                    .child(signal_row)
                    .child(
                        row()
                            .mt(px(2.))
                            .gap(px(6.))
                            .child(
                                self.primary_button(("add", i), Action::Accept(pick.id), cx)
                                    .flex_1()
                                    .h_9()
                                    .rounded_lg()
                                    .shadow_xs()
                                    .bg(rgb(p.primary_fill))
                                    .border_color(rgb(p.primary_fill))
                                    .text_sm()
                                    .text_color(rgb(p.primary_text))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(action_label),
                            )
                            .child({
                                let action = Action::InspectBuild(pick.id);
                                let tab_enabled = !self.board.settings;
                                row()
                                    .id(("view-build", i))
                                    .when(tab_enabled, |d| d.tab_index(0))
                                    .when(!tab_enabled, |d| d.tab_stop(false))
                                    .role(gpui::Role::Button)
                                    .justify_center()
                                    .h_9()
                                    .px_3()
                                    .rounded_lg()
                                    .bg(rgb(p.surface))
                                    .border_1()
                                    .border_color(rgb(p.border))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.text))
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        s.bg(rgb(p.surface_hover))
                                            .border_color(rgb(p.accent_border))
                                            .text_color(rgb(p.text))
                                    })
                                    .focus_visible(move |s| {
                                        s.border_color(rgb(p.accent)).shadow_sm()
                                    })
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.dispatch(action, w, cx)
                                    }))
                                    .on_key_down(cx.listener(
                                        move |this, e: &KeyDownEvent, w, cx| {
                                            if matches!(e.keystroke.key.as_str(), "enter" | "space")
                                            {
                                                this.dispatch(action, w, cx);
                                                cx.stop_propagation();
                                            }
                                        },
                                    ))
                                    .child(self.t(BuildRunesBtn))
                            })
                            .child({
                                let in_cmp = self.board.compare_ids.contains(&pick.id);
                                let action = Action::ToggleCompare(pick.id);
                                let tab_enabled = !self.board.settings;
                                row()
                                    .id(("cmp", pick.id))
                                    .when(tab_enabled, |d| d.tab_index(0))
                                    .when(!tab_enabled, |d| d.tab_stop(false))
                                    .role(gpui::Role::Button)
                                    .aria_selected(in_cmp)
                                    .justify_center()
                                    .h_9()
                                    .px_3()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(if in_cmp {
                                        p.primary_border
                                    } else {
                                        p.border
                                    }))
                                    .bg(rgb(if in_cmp { p.primary_soft } else { p.surface }))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if in_cmp { p.brand_spark } else { p.muted }))
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        if in_cmp {
                                            s.border_color(rgb(p.brand_spark))
                                        } else {
                                            s.bg(rgb(p.surface_hover))
                                                .border_color(rgb(p.accent_border))
                                                .text_color(rgb(p.text))
                                        }
                                    })
                                    .focus_visible(move |s| {
                                        s.border_color(rgb(p.accent)).shadow_sm()
                                    })
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.dispatch(action, w, cx)
                                    }))
                                    .on_key_down(cx.listener(
                                        move |this, e: &KeyDownEvent, w, cx| {
                                            if matches!(e.keystroke.key.as_str(), "enter" | "space")
                                            {
                                                this.dispatch(action, w, cx);
                                                cx.stop_propagation();
                                            }
                                        },
                                    ))
                                    .child(self.t(if in_cmp { ComparingBtn } else { CompareBtn }))
                            }),
                    );
                card = card.child(reveal(details, self.animate));
            }
            list = list.child(card)
        }
        list
    }
    fn page_button(&self, next: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let tab_enabled = !self.board.settings;
        let change = move |this: &mut Self, cx: &mut Context<Self>| {
            this.page = if next {
                this.page + 1
            } else {
                this.page.saturating_sub(1)
            };
            cx.notify()
        };
        row()
            .id(if next { "next" } else { "prev" })
            .when(tab_enabled, |d| d.tab_index(0))
            .when(!tab_enabled, |d| d.tab_stop(false))
            .role(gpui::Role::Button)
            .aria_label(self.t(if next { NextPage } else { PrevPage }))
            .aria_keyshortcuts(if next { "PageDown" } else { "PageUp" })
            .cursor_pointer()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .hover(move |d| d.bg(rgb(p.surface_hover)))
            .focus_visible(move |d| d.border_color(rgb(p.accent)))
            .child(self.t(if next { Next } else { Previous }))
            .on_click(cx.listener(move |this, _, _, cx| change(this, cx)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    change(this, cx);
                    cx.stop_propagation()
                }
            }))
    }
    fn picker(&self, target: EditTarget, compact: bool, w: &Window, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let (slot, is_ban) = match target {
            EditTarget::Pick(s) => (s, false),
            EditTarget::Ban(s) => (s, true),
        };
        let (team, team_color, soft, border_tint) = if slot < 5 {
            (Blue, p.blue, p.blue_soft, p.blue_border)
        } else {
            (Red, p.red, p.red_soft, p.red_border)
        };
        let current_entry = if is_ban {
            self.board.bans[slot]
        } else {
            self.board.draft.picks()[slot]
        };
        let hits = filter_champions(&self.query);
        let pages = hits.len().div_ceil(12).max(1);
        let page = self.page.min(pages - 1);
        let first_available = hits.iter().copied().find(|&id| {
            current_entry == Some(id)
                || (!self.board.draft.picks().contains(&Some(id)) && !self.board.is_banned(id))
        });
        let search_focused = self.search_focus.is_focused(w);
        let match_summary = if self.query.is_empty() {
            format!("{} {}", hits.len(), self.t(Champions))
        } else {
            format!(
                "{} {}",
                hits.len(),
                self.t(if hits.len() == 1 { Match } else { Matches })
            )
        };
        let caret = || {
            div()
                .w(px(1.5))
                .h(px(16.))
                .flex_none()
                .rounded_full()
                .bg(rgb(p.accent))
        };
        let mut middle = row().flex_1().min_w_0().overflow_hidden().gap_0();
        if self.query.is_empty() {
            if search_focused {
                middle = middle.child(caret()).child(div().w(px(2.)).flex_none());
            }
            middle = middle.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(rgb(p.muted))
                    .text_ellipsis()
                    .child(self.t(Search)),
            );
        } else {
            middle = middle.child(
                div()
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .text_ellipsis()
                    .child(self.query.clone()),
            );
            if search_focused {
                middle = middle.child(div().w(px(1.)).flex_none()).child(caret());
            }
        }
        let mut trailing = row().gap_1().flex_none();
        if !self.query.is_empty() {
            let clear_btn = row()
                .id("search-clear")
                .tab_index(0)
                .role(gpui::Role::Button)
                .aria_label(self.t(ClearSearch))
                .aria_keyshortcuts("Escape")
                .size_6()
                .p_0()
                .justify_center()
                .rounded_md()
                .cursor_pointer()
                .text_color(rgb(p.muted))
                .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                .focus_visible(move |s| s.border_1().border_color(rgb(p.accent)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(|this, _, w, cx| {
                    this.query.clear();
                    this.page = 0;
                    w.focus(&this.search_focus, cx);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        this.query.clear();
                        this.page = 0;
                        w.focus(&this.search_focus, cx);
                        cx.notify();
                        cx.stop_propagation();
                    }
                }))
                .child("×");
            trailing = trailing.child(clear_btn);
            if first_available.is_some() && !compact {
                trailing = trailing.child(kbd("↵", p));
            }
            trailing = trailing.child(kbd("Esc", p));
        } else {
            if !compact {
                trailing = trailing.child(kbd("/", p));
            }
            trailing = trailing.child(kbd("Esc", p));
        }
        let search_input = row()
            .id("search-input")
            .track_focus(&self.search_focus)
            .role(gpui::Role::SearchInput)
            .aria_label(self.t(SearchTitle))
            .aria_placeholder(self.t(Search))
            .aria_value(self.query.clone())
            .aria_description(format!("{} · {}", match_summary, self.t(SearchHint)))
            .aria_keyshortcuts("/ Control+K Meta+K")
            .h_11()
            .w_full()
            .px_3()
            .gap_2()
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(if search_focused { p.accent } else { p.border }))
            .cursor(CursorStyle::IBeam)
            .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    w.focus(&this.search_focus, cx);
                    cx.notify();
                }),
            )
            .child(search_icon(if search_focused || !self.query.is_empty() {
                p.accent
            } else {
                p.muted
            }))
            .child(middle)
            .child(trailing);
        let search_region = div()
            .id("picker-search-region")
            .role(gpui::Role::Search)
            .aria_label(self.t(SearchTitle))
            .w_full()
            .child(search_input);

        let target_label = if is_ban {
            format!("{} · {} {}", self.t(team), self.t(BanSlot), (slot % 5) + 1)
        } else {
            format!("{} · {}", self.t(team), self.role(ROLES[slot % 5]))
        };
        let target_pill = row()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_full()
            .bg(rgb(soft))
            .border_1()
            .border_color(rgb(border_tint))
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(team_color))
            .child(dot(team_color, 7.))
            .child(target_label);

        let status_badge = div()
            .id("search-status")
            .role(gpui::Role::Status)
            .aria_label(match_summary.clone())
            .text_xs()
            .text_color(rgb(p.muted))
            .child(match_summary);

        let mut controls = row().gap_2();
        if page > 0 {
            controls = controls.child(self.page_button(false, cx));
        }
        controls = controls.child(div().text_xs().text_color(rgb(p.muted)).child(format!(
            "{} / {}",
            page + 1,
            pages
        )));
        if page + 1 < pages {
            controls = controls.child(self.page_button(true, cx));
        }

        let toolbar_leading = row()
            .gap_2()
            .child(
                self.button("back", Action::Cancel, cx)
                    .aria_keyshortcuts("Escape")
                    .child(self.t(Back)),
            )
            .child(
                self.button("unset", Action::Pick(None), cx)
                    .child(self.t(if is_ban { RemoveBan } else { Unset })),
            );
        let mut list = column()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .child(heading(self.t(Choose)))
                    .child(target_pill),
            )
            .child(search_region);
        if compact {
            list = list
                .child(
                    row()
                        .justify_between()
                        .child(toolbar_leading)
                        .child(controls),
                )
                .child(row().justify_between().child(status_badge));
        } else {
            list = list.child(
                row()
                    .justify_between()
                    .child(toolbar_leading.child(status_badge))
                    .child(controls),
            );
            let kbd_item =
                |key_a: &'static str, key_b: Option<&'static str>, desc: &'static str| {
                    let mut g = row().gap_1().child(kbd(key_a, p));
                    if let Some(b) = key_b {
                        g = g.child(kbd(b, p));
                    }
                    g.child(desc)
                };
            let legend = row()
                .gap_4()
                .text_xs()
                .text_color(rgb(p.muted))
                .child(kbd_item("/", None, self.t(KbdFocus)))
                .child(kbd_item("↵", None, self.t(KbdPick)))
                .child(kbd_item("←", Some("→"), self.t(KbdPages)))
                .child(kbd_item(
                    "Esc",
                    None,
                    self.t(if self.query.is_empty() {
                        KbdClose
                    } else {
                        KbdClear
                    }),
                ));
            list = list.child(legend);
        }
        if self.board.rejected {
            let err_label = if is_ban { DuplicateBan } else { Duplicate };
            list = list.child(
                div()
                    .id("picker-error")
                    .role(gpui::Role::Alert)
                    .aria_label(self.t(err_label))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(p.red_soft))
                    .border_1()
                    .border_color(rgb(p.red_border))
                    .text_sm()
                    .text_color(rgb(p.red))
                    .child(self.t(err_label)),
            );
        }
        if is_ban && self.query.is_empty() && !self.board.ban_ideas.is_empty() {
            let mut idea_row = row().flex_wrap().gap_2();
            for idea in &self.board.ban_ideas {
                let reason_str = self.ban_reason_short(idea.reason);
                idea_row = idea_row.child(
                    self.button(("ban-idea", idea.id), Action::Pick(Some(idea.id)), cx)
                        .px_2()
                        .py_1()
                        .gap_2()
                        .rounded_lg()
                        .child(self.portrait(idea.id, 28., cx))
                        .child(
                            column()
                                .gap_0()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text))
                                        .child(self.name(Some(idea.id))),
                                )
                                .child(
                                    div()
                                        .text_size(rems(11. / 16.))
                                        .text_color(rgb(p.muted))
                                        .child(reason_str),
                                ),
                        ),
                );
            }
            list = list.child(
                column()
                    .gap_1()
                    .p_2()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(
                        row()
                            .gap_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(dot(p.brand_spark, 5.))
                            .child(self.t(SuggestedBansTitle)),
                    )
                    .child(idea_row),
            );
        }
        if hits.is_empty() {
            return list.child(
                column()
                    .p_6()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .child(self.t(NoHits)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .child(self.t(NoHitsHint)),
                    )
                    .child(
                        row()
                            .id("empty-clear")
                            .tab_index(0)
                            .role(gpui::Role::Button)
                            .mt_1()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(p.elevated))
                            .border_1()
                            .border_color(rgb(p.border))
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgb(p.text))
                            .hover(move |s| s.bg(rgb(p.surface_hover)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.query.clear();
                                this.page = 0;
                                w.focus(&this.search_focus, cx);
                                cx.notify();
                            }))
                            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                    this.query.clear();
                                    this.page = 0;
                                    w.focus(&this.search_focus, cx);
                                    cx.notify();
                                    cx.stop_propagation();
                                }
                            }))
                            .child(self.t(ClearSearch)),
                    ),
            );
        }
        let width = if compact { 2 } else { 4 };
        let page_start = page * 12;
        for (chunk_idx, chunk) in hits
            .chunks(12)
            .nth(page)
            .unwrap_or_default()
            .chunks(width)
            .enumerate()
        {
            let mut line = row();
            for (col_idx, &id) in chunk.iter().enumerate() {
                let hit_idx = page_start + chunk_idx * width + col_idx;
                let current = current_entry == Some(id);
                let is_banned = !current && self.board.is_banned(id);
                let is_picked = !current && self.board.draft.picks().contains(&Some(id));
                let taken = is_banned || is_picked;
                let is_first_hit =
                    !self.query.is_empty() && search_focused && Some(id) == first_available;
                let status = if current {
                    Current
                } else if is_banned {
                    Banned
                } else if is_picked {
                    Taken
                } else {
                    Avail
                };
                let tag = self.tag_label(id);
                let subtitle = if compact {
                    self.t(status).to_owned()
                } else {
                    format!("{} · {}", tag, self.t(status))
                };
                let mut child = row()
                    .flex_1()
                    .min_w_0()
                    .child(self.portrait(id, if compact { 34. } else { 48. }, cx))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap_0()
                            .child(div().text_ellipsis().child(self.name(Some(id))))
                            .child(
                                div()
                                    .text_xs()
                                    .text_ellipsis()
                                    .text_color(rgb(if current { p.accent } else { p.muted }))
                                    .child(subtitle),
                            ),
                    );
                if is_first_hit && !compact {
                    child = child.child(kbd("↵", p));
                }
                let (tt_blue, tt_role, tt_note) = if is_ban {
                    let primary_role = ROLES[CHAMPIONS[id]
                        .rates
                        .iter()
                        .enumerate()
                        .max_by_key(|&(_, r)| *r)
                        .map_or(0, |(ri, _)| ri)];
                    (!(slot < 5), primary_role, Some("Enemy threat if unbanned"))
                } else {
                    (slot < 5, ROLES[slot % 5], None)
                };
                if taken {
                    line = line.child(
                        row()
                            .id(("taken", id))
                            .tooltip(self.champ_tooltip_builder(tt_blue, tt_role, id, tt_note))
                            .aria_label(format!("{}, {}", self.name(Some(id)), self.t(Taken)))
                            .flex_1()
                            .min_w_0()
                            .px_2()
                            .py_2()
                            .opacity(0.45)
                            .child(child),
                    );
                } else {
                    line = line.child(
                        self.button(("pick", id), Action::Pick(Some(id)), cx)
                            .tooltip(self.champ_tooltip_builder(tt_blue, tt_role, id, tt_note))
                            .aria_label(format!(
                                "{}, {}, {}",
                                self.name(Some(id)),
                                tag,
                                self.t(status)
                            ))
                            .aria_selected(current)
                            .aria_position_in_set(hit_idx + 1)
                            .aria_size_of_set(hits.len())
                            .flex_1()
                            .min_w_0()
                            .py_2()
                            .when(current, |d| {
                                d.bg(rgb(p.accent_soft)).border_color(rgb(p.accent))
                            })
                            .when(!current && is_first_hit, |d| {
                                d.border_color(rgb(p.accent_border))
                            })
                            .child(child),
                    );
                }
            }
            list = list.child(line);
        }
        list
    }
    fn segment_button(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
        active: bool,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let hover_bg = if active {
            p.accent_hover
        } else {
            p.surface_hover
        };
        self.popover_button(id, action, hover_bg, cx)
            .flex_1()
            .h_8()
            .text_sm()
            .when(active, |d| {
                d.bg(rgb(p.accent_fill))
                    .border_color(rgb(p.accent_border))
                    .text_color(rgb(p.accent_text))
                    .font_weight(FontWeight::MEDIUM)
            })
            .when(!active, |d| {
                d.bg(rgb(p.surface))
                    .border_color(rgb(p.surface))
                    .text_color(rgb(p.muted))
            })
            .child(label)
    }
    fn settings_panel(&self, compact: bool, w: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let env_proxy = player_client::env_proxy_url();
        let proxy_focused = self.proxy_input.read(cx).focus_handle().is_focused(w);
        let has_proxy_text = !self.proxy_input.read(cx).text().is_empty();
        let proxy_placeholder = self.t(ProxyUrlPlaceholder);
        let proxy_label = self.t(ProxyStatus);
        self.proxy_input.update(cx, |ti, _| {
            ti.configure(proxy_placeholder, proxy_label, proxy_placeholder, p);
        });

        let proxy_section = if let Some(env_url) = env_proxy {
            column()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .child(self.t(ProxyStatus)),
                )
                .child(
                    row()
                        .px_3()
                        .py_2()
                        .justify_between()
                        .rounded_md()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_xs()
                        .child(
                            div()
                                .text_color(rgb(p.accent))
                                .font_weight(FontWeight::MEDIUM)
                                .child(self.t(ProxyEnvActive)),
                        )
                        .child(
                            div()
                                .text_color(rgb(p.muted))
                                .text_ellipsis()
                                .child(player_client::host_of(&env_url)),
                        ),
                )
        } else {
            column()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.muted))
                        .child(self.t(ProxyStatus)),
                )
                .child(
                    row()
                        .gap(px(6.))
                        .items_center()
                        .child(
                            row()
                                .flex_1()
                                .min_w_0()
                                .h_9()
                                .px_2()
                                .rounded_md()
                                .bg(rgb(p.surface))
                                .border_1()
                                .border_color(rgb(if proxy_focused { p.accent } else { p.border }))
                                .child(self.proxy_input.clone()),
                        )
                        .child(
                            row()
                                .id("proxy-save")
                                .flex_none()
                                .tab_index(0)
                                .role(gpui::Role::Button)
                                .h_9()
                                .px_3()
                                .rounded_md()
                                .bg(rgb(p.primary_fill))
                                .border_1()
                                .border_color(rgb(p.primary_fill))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.primary_text))
                                .cursor_pointer()
                                .hover(move |s| {
                                    s.bg(rgb(p.primary_hover))
                                        .border_color(rgb(p.primary_hover))
                                })
                                .focus_visible(move |s| s.border_color(rgb(p.text)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_proxy_url(cx);
                                }))
                                .child(self.t(SaveBtn)),
                        ),
                )
                .when(has_proxy_text || self.proxy_feedback.is_some(), |d| {
                    d.child(
                        row()
                            .justify_between()
                            .items_center()
                            .child(row().when(has_proxy_text, |d| {
                                d.child(
                                    row()
                                        .id("proxy-clear")
                                        .tab_index(0)
                                        .role(gpui::Role::Button)
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgb(p.surface))
                                        .border_1()
                                        .border_color(rgb(p.border))
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .cursor_pointer()
                                        .hover(move |s| {
                                            s.bg(rgb(p.red_soft))
                                                .border_color(rgb(p.red_border))
                                                .text_color(rgb(p.red))
                                        })
                                        .focus_visible(move |s| {
                                            s.border_color(rgb(p.accent)).shadow_sm()
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.proxy_input.update(cx, |ti, cx| {
                                                ti.clear(w, cx);
                                            });
                                            this.save_proxy_url(cx);
                                        }))
                                        .child(self.t(ClearBtn)),
                                )
                            }))
                            .when_some(self.proxy_feedback, |d, (ok, label)| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(if ok { p.accent } else { p.red }))
                                        .child(self.t(label)),
                                )
                            }),
                    )
                })
        };

        let (lcu_dot, lcu_text_color, lcu_label) = match self.lcu_status {
            LcuStatus::InChampSelect => (p.brand_spark, p.text, self.t(LcuLive)),
            LcuStatus::ConnectedIdle => (p.accent, p.text, self.t(LcuConnected)),
            LcuStatus::InGame => (p.accent, p.muted, self.t(LcuInGame)),
            LcuStatus::WaitingForClient => (p.muted, p.muted, self.t(LcuWaiting)),
        };
        let lcu_section = column()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(self.t(LcuSyncTitle)),
            )
            .child(
                row()
                    .px_3()
                    .py_2()
                    .gap_2()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(if self.lcu_status == LcuStatus::InChampSelect {
                        p.accent_border
                    } else {
                        p.border
                    }))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(lcu_text_color))
                    .child(dot(lcu_dot, 8.))
                    .child(lcu_label),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.t(LcuSyncDesc)),
            );

        let updates_section = {
            let (upd_dot, upd_color, upd_text) = match &self.update_status {
                UpdateStatus::Idle => (p.muted, p.muted, self.t(UpdateAutoHint).to_owned()),
                UpdateStatus::Checking => {
                    (p.brand_spark, p.text, self.t(UpdateCheckingBtn).to_owned())
                }
                UpdateStatus::UpToDate => (p.accent, p.text, self.t(UpdateUpToDate).to_owned()),
                UpdateStatus::Available(u) => {
                    (p.brand_spark, p.text, format!("v{} available", u.version))
                }
                UpdateStatus::Downloading(u) => (
                    p.brand_spark,
                    p.text,
                    format!("Downloading v{}…", u.version),
                ),
                UpdateStatus::Installing(u) => (
                    p.brand_spark,
                    p.text,
                    format!("Installing v{} & restarting…", u.version),
                ),
                UpdateStatus::Ready { update, .. } => (
                    p.accent,
                    p.text,
                    if self.update_opened_installer {
                        format!("v{} ready (opened)", update.version)
                    } else {
                        format!("v{} {}", update.version, self.t(UpdateVerifiedMsg))
                    },
                ),
                UpdateStatus::Error(err) => (p.red, p.red, err.clone()),
            };
            let show_inline_check = !matches!(
                self.update_status,
                UpdateStatus::Checking | UpdateStatus::Downloading(_) | UpdateStatus::Installing(_)
            );
            let is_error = matches!(self.update_status, UpdateStatus::Error(_));
            let available_action = match &self.update_status {
                UpdateStatus::Available(u) => Some((
                    false,
                    false,
                    false,
                    u.version.clone(),
                    u.release_url.clone(),
                )),
                UpdateStatus::Downloading(u) => {
                    Some((true, false, false, u.version.clone(), u.release_url.clone()))
                }
                UpdateStatus::Installing(u) => {
                    Some((false, true, false, u.version.clone(), u.release_url.clone()))
                }
                UpdateStatus::Ready { update, .. } => Some((
                    false,
                    false,
                    true,
                    update.version.clone(),
                    update.release_url.clone(),
                )),
                _ => None,
            };
            column()
                .gap_2()
                .child(
                    row()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(self.t(UpdatesTitle)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .child(format!("v{CURRENT_VERSION}")),
                        ),
                )
                .child(
                    row()
                        .px_3()
                        .py_2()
                        .gap_2()
                        .justify_between()
                        .rounded_lg()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(if self.update_status.available_update().is_some() {
                            p.accent_border
                        } else {
                            p.border
                        }))
                        .child(
                            row()
                                .flex_1()
                                .min_w_0()
                                .gap_2()
                                .child(dot(upd_dot, 7.))
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(upd_color))
                                        .text_ellipsis()
                                        .child(upd_text),
                                ),
                        )
                        .when(show_inline_check, |d| {
                            d.child(
                                row()
                                    .id("settings-update-check")
                                    .flex_none()
                                    .tab_index(0)
                                    .role(gpui::Role::Button)
                                    .h(px(28.))
                                    .px(px(10.))
                                    .rounded_md()
                                    .bg(rgb(p.bg))
                                    .border_1()
                                    .border_color(rgb(p.border))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.text))
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        s.bg(rgb(p.surface_hover))
                                            .border_color(rgb(p.accent_border))
                                    })
                                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.check_for_updates(true, cx);
                                    }))
                                    .child(self.t(if is_error {
                                        UpdateRetryBtn
                                    } else {
                                        UpdateCheckBtn
                                    })),
                            )
                        }),
                )
                .when_some(
                    available_action,
                    |d, (is_downloading, is_installing, is_ready, ver, rel_url)| {
                        let is_busy = is_downloading || is_installing;
                        d.child(
                            row()
                                .gap(px(6.))
                                .child(
                                    row()
                                        .id("settings-update-action")
                                        .when(!is_busy, |b| b.tab_index(0))
                                        .when(is_busy, |b| b.tab_stop(false))
                                        .role(gpui::Role::Button)
                                        .px_3()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgb(if is_busy { p.surface } else { p.primary_fill }))
                                        .border_1()
                                        .border_color(rgb(if is_busy {
                                            p.border
                                        } else {
                                            p.primary_fill
                                        }))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(if is_busy {
                                            p.muted
                                        } else {
                                            p.primary_text
                                        }))
                                        .when(!is_busy, |b| {
                                            b.cursor_pointer()
                                                .hover(move |s| s.bg(rgb(p.primary_hover)))
                                                .focus_visible(move |s| s.border_color(rgb(p.text)))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if is_ready {
                                                        this.open_ready_installer(cx);
                                                    } else {
                                                        this.start_update_download(cx);
                                                    }
                                                }))
                                        })
                                        .child(if is_installing {
                                            self.t(UpdateInstallingBtn).to_owned()
                                        } else if is_downloading {
                                            self.t(UpdateDownloadingBtn).to_owned()
                                        } else if is_ready {
                                            self.t(UpdateOpenInstallerBtn).to_owned()
                                        } else {
                                            format!("{} v{ver}", self.t(UpdateDownloadBtn))
                                        }),
                                )
                                .child(
                                    row()
                                        .id("settings-update-notes")
                                        .tab_index(0)
                                        .role(gpui::Role::Button)
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgb(p.surface))
                                        .border_1()
                                        .border_color(rgb(p.border))
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .cursor_pointer()
                                        .hover(move |s| {
                                            s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                                        })
                                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                        .on_click(cx.listener(move |_, _, _, cx| {
                                            cx.open_url(&rel_url);
                                        }))
                                        .child(format!("{} ↗", self.t(UpdateReleaseNotesBtn))),
                                ),
                        )
                    },
                )
                .when(is_error, |d| {
                    d.child(
                        row().child(
                            row()
                                .id("settings-update-releases")
                                .tab_index(0)
                                .role(gpui::Role::Button)
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(rgb(p.surface))
                                .border_1()
                                .border_color(rgb(p.border))
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                                .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.open_url(RELEASES_PAGE_URL);
                                }))
                                .child(format!("{} ↗", self.t(UpdateOpenReleasesBtn))),
                        ),
                    )
                })
        };

        let font_pct = cache::clamp_font_scale_pct(self.settings.font_scale_pct);
        let font_ratio = f32::from(font_pct - cache::FONT_SCALE_MIN)
            / f32::from(cache::FONT_SCALE_MAX - cache::FONT_SCALE_MIN);
        let default_ratio = f32::from(cache::FONT_SCALE_DEFAULT - cache::FONT_SCALE_MIN)
            / f32::from(cache::FONT_SCALE_MAX - cache::FONT_SCALE_MIN);
        let is_default_font = font_pct == cache::FONT_SCALE_DEFAULT;
        let at_min_font = font_pct <= cache::FONT_SCALE_MIN;
        let at_max_font = font_pct >= cache::FONT_SCALE_MAX;
        let zoom_hint = if cfg!(target_os = "macos") {
            "⌘+/−"
        } else {
            "Ctrl+/−"
        };
        let font_slider_section = column()
            .gap_2()
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(self.t(FontSizeTitle)),
                    )
                    .child(
                        row()
                            .gap(px(6.))
                            .when(!is_default_font, |d| {
                                d.child(
                                    row()
                                        .id("font-reset")
                                        .tab_index(0)
                                        .role(gpui::Role::Button)
                                        .aria_label(self.t(FontSizeReset))
                                        .px(px(6.))
                                        .py(px(1.))
                                        .rounded_sm()
                                        .bg(rgb(p.surface))
                                        .border_1()
                                        .border_color(rgb(p.border))
                                        .text_size(rems(11. / 16.))
                                        .text_color(rgb(p.muted))
                                        .cursor_pointer()
                                        .hover(move |s| {
                                            s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                                        })
                                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.set_font_scale_pct(
                                                cache::FONT_SCALE_DEFAULT,
                                                w,
                                                cx,
                                            );
                                        }))
                                        .on_key_down(cx.listener(
                                            |this, e: &KeyDownEvent, w, cx| {
                                                if matches!(
                                                    e.keystroke.key.as_str(),
                                                    "enter" | "space"
                                                ) {
                                                    this.set_font_scale_pct(
                                                        cache::FONT_SCALE_DEFAULT,
                                                        w,
                                                        cx,
                                                    );
                                                    cx.stop_propagation();
                                                }
                                            },
                                        ))
                                        .child(self.t(FontSizeReset)),
                                )
                            })
                            .child(
                                div()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .rounded_sm()
                                    .bg(rgb(if is_default_font {
                                        p.surface
                                    } else {
                                        p.accent_soft
                                    }))
                                    .border_1()
                                    .border_color(rgb(if is_default_font {
                                        p.border
                                    } else {
                                        p.accent_border
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if is_default_font {
                                        p.text
                                    } else {
                                        p.accent
                                    }))
                                    .child(format!("{font_pct}%")),
                            ),
                    ),
            )
            .child(
                row()
                    .gap_2()
                    .child(
                        row()
                            .id("font-dec")
                            .flex_none()
                            .when(!at_min_font, |d| d.tab_index(0).cursor_pointer())
                            .when(at_min_font, |d| d.tab_stop(false).opacity(0.4))
                            .role(gpui::Role::Button)
                            .aria_label(self.t(FontSizeDecAria))
                            .size_7()
                            .justify_center()
                            .rounded_md()
                            .bg(rgb(p.surface))
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_size(rems(11. / 16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .when(!at_min_font, |d| {
                                d.hover(move |s| s.bg(rgb(p.surface_hover)))
                                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        let next = this
                                            .settings
                                            .font_scale_pct
                                            .saturating_sub(cache::FONT_SCALE_STEP);
                                        this.set_font_scale_pct(next, w, cx);
                                    }))
                                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                            let next = this
                                                .settings
                                                .font_scale_pct
                                                .saturating_sub(cache::FONT_SCALE_STEP);
                                            this.set_font_scale_pct(next, w, cx);
                                            cx.stop_propagation();
                                        }
                                    }))
                            })
                            .child("A−"),
                    )
                    .child({
                        let bounds_ref = self.font_slider_bounds.clone();
                        div()
                            .id("font-slider")
                            .flex_1()
                            .min_w_0()
                            .h(px(26.))
                            .relative()
                            .flex()
                            .items_center()
                            .tab_index(0)
                            .role(gpui::Role::Slider)
                            .aria_label(self.t(FontSizeTitle))
                            .aria_value(format!("{font_pct}%"))
                            .rounded_md()
                            .cursor_pointer()
                            .focus_visible(move |s| s.border_1().border_color(rgb(p.accent)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, e: &MouseDownEvent, w, cx| {
                                    this.dragging_font_slider = true;
                                    this.set_font_scale_from_x(e.position.x, w, cx);
                                    cx.stop_propagation();
                                }),
                            )
                            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, w, cx| {
                                if !this.dragging_font_slider {
                                    return;
                                }
                                if e.pressed_button == Some(MouseButton::Left) {
                                    this.set_font_scale_from_x(e.position.x, w, cx);
                                } else {
                                    this.dragging_font_slider = false;
                                }
                            }))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _, _, _| {
                                    this.dragging_font_slider = false;
                                }),
                            )
                            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                                match e.keystroke.key.as_str() {
                                    "left" | "arrowleft" | "down" | "arrowdown" => {
                                        let next = this
                                            .settings
                                            .font_scale_pct
                                            .saturating_sub(cache::FONT_SCALE_STEP);
                                        this.set_font_scale_pct(next, w, cx);
                                        cx.stop_propagation();
                                    }
                                    "right" | "arrowright" | "up" | "arrowup" => {
                                        let next = this
                                            .settings
                                            .font_scale_pct
                                            .saturating_add(cache::FONT_SCALE_STEP);
                                        this.set_font_scale_pct(next, w, cx);
                                        cx.stop_propagation();
                                    }
                                    "home" => {
                                        this.set_font_scale_pct(cache::FONT_SCALE_MIN, w, cx);
                                        cx.stop_propagation();
                                    }
                                    "end" => {
                                        this.set_font_scale_pct(cache::FONT_SCALE_MAX, w, cx);
                                        cx.stop_propagation();
                                    }
                                    "0" => {
                                        this.set_font_scale_pct(cache::FONT_SCALE_DEFAULT, w, cx);
                                        cx.stop_propagation();
                                    }
                                    _ => (),
                                }
                            }))
                            .child(
                                // Lightweight zero-paint canvas solely to capture slider track bounds.
                                canvas(
                                    move |bounds, _, _| {
                                        *bounds_ref.borrow_mut() = Some(bounds);
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                            // Background rail
                            .child(
                                div()
                                    .w_full()
                                    .h(px(5.))
                                    .rounded_full()
                                    .bg(rgb(p.border))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(font_ratio))
                                            .rounded_full()
                                            .bg(rgb(p.primary_fill)),
                                    ),
                            )
                            // Default 100% tick notch
                            .child(
                                div()
                                    .absolute()
                                    .left(relative(default_ratio))
                                    .top(px(7.))
                                    .w(px(2.))
                                    .h(px(12.))
                                    .ml(px(-1.))
                                    .rounded_full()
                                    .bg(rgb(p.muted))
                                    .opacity(0.45),
                            )
                            // Thumb
                            .child(
                                div()
                                    .absolute()
                                    .left(relative(font_ratio))
                                    .top(px(5.))
                                    .size(px(16.))
                                    .ml(px(-8.))
                                    .rounded_full()
                                    .bg(rgb(p.elevated))
                                    .border_2()
                                    .border_color(rgb(p.primary_fill))
                                    .shadow_sm(),
                            )
                    })
                    .child(
                        row()
                            .id("font-inc")
                            .flex_none()
                            .when(!at_max_font, |d| d.tab_index(0).cursor_pointer())
                            .when(at_max_font, |d| d.tab_stop(false).opacity(0.4))
                            .role(gpui::Role::Button)
                            .aria_label(self.t(FontSizeIncAria))
                            .size_7()
                            .justify_center()
                            .rounded_md()
                            .bg(rgb(p.surface))
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_size(rems(14. / 16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .when(!at_max_font, |d| {
                                d.hover(move |s| s.bg(rgb(p.surface_hover)))
                                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        let next = this
                                            .settings
                                            .font_scale_pct
                                            .saturating_add(cache::FONT_SCALE_STEP);
                                        this.set_font_scale_pct(next, w, cx);
                                    }))
                                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                            let next = this
                                                .settings
                                                .font_scale_pct
                                                .saturating_add(cache::FONT_SCALE_STEP);
                                            this.set_font_scale_pct(next, w, cx);
                                            cx.stop_propagation();
                                        }
                                    }))
                            })
                            .child("A+"),
                    ),
            )
            .child(
                row()
                    .justify_between()
                    .text_size(rems(11. / 16.))
                    .text_color(rgb(p.muted))
                    .child(format!(
                        "{} · {} · {}",
                        self.t(FontSizeSmall),
                        self.t(FontSizeDefault),
                        self.t(FontSizeLarge)
                    ))
                    .child(zoom_hint),
            );

        let max_card_h =
            (w.viewport_size().height - px(if compact { 64. } else { 78. })).max(px(260.));
        let card = column()
            .tab_group()
            .tab_stop(false)
            .absolute()
            .top(px(if compact { 50. } else { 58. }))
            .right(px(if compact { 12. } else { 20. }))
            .w(px(if compact { 292. } else { 332. }))
            .max_h(max_card_h)
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.border))
            .rounded_lg()
            .shadow_lg()
            .when(compact, |d| d.p_3().gap_2())
            .when(!compact, |d| d.p_4().gap_3())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.dragging_font_slider = false;
                }),
            )
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .child(
                        row()
                            .gap_2()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text))
                                    .child(self.t(Settings)),
                            )
                            .child(kbd(
                                if cfg!(target_os = "macos") {
                                    "⌘,"
                                } else {
                                    "Ctrl,"
                                },
                                p,
                            )),
                    )
                    .child(
                        row()
                            .gap_1()
                            .child(
                                self.popover_button("size", Action::Resize, p.surface_hover, cx)
                                    .tab_stop(false)
                                    .aria_label(self.t(if compact { Full } else { Compact }))
                                    .size_7()
                                    .p_0()
                                    .child(layout_toggle_icon(compact, p.muted)),
                            )
                            .child(
                                self.popover_button(
                                    "settings-close",
                                    Action::Cancel,
                                    p.surface_hover,
                                    cx,
                                )
                                .aria_label(self.t(Close))
                                .size_7()
                                .p_0()
                                .text_color(rgb(p.muted))
                                .child("×"),
                            ),
                    ),
            )
            .child(div().flex_none().h(px(1.)).bg(rgb(p.divider)))
            .child(
                column()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_3()
                    .pr_1()
                    .child(
                        column()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.muted))
                                    .child(self.t(Theme)),
                            )
                            .child(
                                row()
                                    .p_1()
                                    .rounded_lg()
                                    .bg(rgb(p.surface))
                                    .border_1()
                                    .border_color(rgb(p.border))
                                    .gap_1()
                                    .child(self.segment_button(
                                        "theme-light",
                                        self.t(Light),
                                        self.board.theme == ThemeMode::Light,
                                        Action::SetTheme(ThemeMode::Light),
                                        cx,
                                    ))
                                    .child(self.segment_button(
                                        "theme-dark",
                                        self.t(Dark),
                                        self.board.theme == ThemeMode::Dark,
                                        Action::SetTheme(ThemeMode::Dark),
                                        cx,
                                    )),
                            ),
                    )
                    .child(div().h(px(1.)).bg(rgb(p.divider)))
                    .child(font_slider_section)
                    .child(div().h(px(1.)).bg(rgb(p.divider)))
                    .child(lcu_section)
                    .child(div().h(px(1.)).bg(rgb(p.divider)))
                    .child(proxy_section)
                    .child(div().h(px(1.)).bg(rgb(p.divider)))
                    .child(updates_section)
                    .child(div().h(px(1.)).bg(rgb(p.divider)))
                    .child(
                        column()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.muted))
                                    .child(self.t(AboutHeading)),
                            )
                            .child(
                                row()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        row()
                                            .gap_2()
                                            .child(nikzad_mark(18., p.creator_mark))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(p.text))
                                                    .child(self.t(BuiltBy)),
                                            ),
                                    )
                                    .child(
                                        row()
                                            .id("creator-link")
                                            .tab_index(0)
                                            .role(gpui::Role::Button)
                                            .aria_label(self.t(OpenWebsite))
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.accent))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(rgb(p.accent_soft)))
                                            .focus_visible(move |s| s.bg(rgb(p.accent_soft)))
                                            .on_click(cx.listener(|_, _, _, cx| {
                                                cx.open_url("https://nikzad.dev");
                                            }))
                                            .on_key_down(cx.listener(
                                                |_, e: &KeyDownEvent, _, cx| {
                                                    if matches!(
                                                        e.keystroke.key.as_str(),
                                                        "enter" | "space"
                                                    ) {
                                                        cx.open_url("https://nikzad.dev");
                                                        cx.stop_propagation();
                                                    }
                                                },
                                            ))
                                            .child(format!("{} ↗", self.t(CreatorSite))),
                                    ),
                            ),
                    ),
            );
        div()
            .id("settings-backdrop")
            .absolute()
            .inset_0()
            .bg(rgba(p.scrim))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.dragging_font_slider = false;
                    this.dispatch(Action::Cancel, w, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.dragging_font_slider = false;
                }),
            )
            .child(card)
    }
}
fn role_label_for(role: Role) -> Label {
    [Top, Jungle, Mid, Bottom, Support][role as usize]
}

fn warning_label_for(warning: CompWarning) -> Label {
    match warning {
        CompWarning::HeavyAd => WarnHeavyAd,
        CompWarning::HeavyAp => WarnHeavyAp,
        CompWarning::NoFrontline => WarnNoFrontline,
        CompWarning::NoEngage => WarnNoEngage,
        CompWarning::LowCc => WarnLowCc,
        CompWarning::LowWaveclear => WarnLowWaveclear,
        CompWarning::NoPeel => WarnNoPeel,
        CompWarning::WeakLate => WarnWeakLate,
        CompWarning::LowObjectiveDps => WarnLowObjectiveDps,
    }
}

fn damage_label_for(dmg: DamageKind) -> Label {
    match dmg {
        DamageKind::Physical => AdShort,
        DamageKind::Magic => ApShort,
        DamageKind::Hybrid => HybridShort,
    }
}

fn champ_name_for(id: usize) -> &'static str {
    CHAMPIONS.get(id).map_or("Empty slot", |c| c.en)
}

fn format_reason_text(reason: DraftReason) -> String {
    match reason {
        DraftReason::BalancesDamageAp => "Balances team with magic (AP) damage".to_owned(),
        DraftReason::BalancesDamageAd => "Balances team with physical (AD) damage".to_owned(),
        DraftReason::AddsFrontline => "Adds much-needed frontline durability".to_owned(),
        DraftReason::AddsHardEngage => "Adds reliable engage to start fights".to_owned(),
        DraftReason::AddsPeelDisengage => "Adds peel and disengage for your backline".to_owned(),
        DraftReason::AddsWaveclear => "Improves waveclear for holding lanes & siege".to_owned(),
        DraftReason::AddsHardCc => "Adds hard crowd control for picks & teamfights".to_owned(),
        DraftReason::CountersEnemyTank(id) => {
            format!("Shreds enemy {} frontline", champ_name_for(id))
        }
        DraftReason::CountersEnemyDive(id) => {
            format!("Punishes enemy {} dive threat", champ_name_for(id))
        }
        DraftReason::CountersEnemyPoke(id) => {
            format!("Answers enemy {} poke range", champ_name_for(id))
        }
        DraftReason::CountersEnemyMobility(id) => {
            format!("Locks down enemy {} mobility", champ_name_for(id))
        }
        DraftReason::HardCountersLane(id) => {
            format!("Hard-counters {} in lane", champ_name_for(id))
        }
        DraftReason::KitCountersEnemy(id) => {
            format!("Kit shuts down {}", champ_name_for(id))
        }
        DraftReason::StealsGameUlt(id) => {
            format!("Steals game-changing {} ultimate", champ_name_for(id))
        }
        DraftReason::StacksResistanceIntoComp => "Counters heavy enemy damage profile".to_owned(),
        DraftReason::CountersEnemyComp => "Strong macro counter to enemy comp".to_owned(),
        DraftReason::AddsSplitPushPressure => "Adds sidelane pressure vs enemy engage".to_owned(),
        DraftReason::MidJungleSynergy(id) => {
            format!("Strong Mid-Jungle 2v2 with {}", champ_name_for(id))
        }
        DraftReason::StrongMidJungleTempo(id) => {
            format!("Push-and-roam tempo with {}", champ_name_for(id))
        }
        DraftReason::BotLaneSynergy(id) => {
            format!("Strong 2v2 bot lane with {}", champ_name_for(id))
        }
        DraftReason::SupportTriangleAdvantage(id) => {
            format!("Wins support triangle vs {}", champ_name_for(id))
        }
        DraftReason::PunishesEnemyJungleTempo(id) => {
            format!("Invades & punishes {} early", champ_name_for(id))
        }
        DraftReason::AnswersEnemyHealing(id) => {
            format!("Controls enemy {} sustain", champ_name_for(id))
        }
        DraftReason::SynergizesWithEnchanter(id) => {
            format!("Hypercarry scaling with ally {}", champ_name_for(id))
        }
        DraftReason::EnablesAllyCarry(id) => {
            format!("Protects and enables ally {}", champ_name_for(id))
        }
        DraftReason::SynergizesWithKnockup(id) => {
            format!("Strong knockup combo with ally {}", champ_name_for(id))
        }
        DraftReason::SynergizesWithDive(id) => {
            format!("Follows up ally {} dive pressure", champ_name_for(id))
        }
        DraftReason::SynergizesWithWombo(id) => {
            format!("AoE wombo combo with ally {}", champ_name_for(id))
        }
        DraftReason::IconicDuo(id) => {
            format!("Proven duo synergy with ally {}", champ_name_for(id))
        }
        DraftReason::SafeBlindPick => "Safe blind pick before seeing lane counter".to_owned(),
        DraftReason::FlexPickValue => "Multi-role flex pick hides lane".to_owned(),
        DraftReason::ReliableWeakside => "Low-economy weakside anchor for your carry".to_owned(),
        DraftReason::MatchesTempoCurve => "Matches your team's power-spike timing".to_owned(),
        DraftReason::StrongScaling => "Adds late-game teamfight scaling".to_owned(),
        DraftReason::MatchesLaneMeta => "Solid, well-rounded pick for this role".to_owned(),
        DraftReason::CompletesTeamComp => "Reinforces your team's comp identity".to_owned(),
        DraftReason::InterruptsEnemyChannel(id) => {
            format!("Interrupts {} channeled ult", champ_name_for(id))
        }
        DraftReason::BlocksEnemyProjectiles(id) => {
            format!("Blocks key {} projectiles", champ_name_for(id))
        }
        DraftReason::RevealsEnemyStealth(id) => {
            format!("Reveals or locks down {} stealth", champ_name_for(id))
        }
        DraftReason::CountersBotLanePartner(id) => {
            format!("Strong 2v2 cross-lane vs {}", champ_name_for(id))
        }
        DraftReason::MeleeSynergySetup(id) => {
            format!("Kit delivery & CC setup with {}", champ_name_for(id))
        }
        DraftReason::AddsObjectiveDps => "Provides sustained Baron & tower DPS".to_owned(),
        DraftReason::FreeScalingLane => "Low-pressure lane & comp — safe to scale".to_owned(),
        DraftReason::EnablesResetCarry(id) => {
            format!("Unlocks reset snowballs with {}", champ_name_for(id))
        }
    }
}

fn format_spell_reason(reason: SpellReason) -> String {
    match reason {
        SpellReason::JungleStandardSmite => "Jungle standard".to_owned(),
        SpellReason::JungleGhostTempo => "Ghost tempo".to_owned(),
        SpellReason::JungleIgniteInvade => "Invade ignite".to_owned(),
        SpellReason::JungleExhaustInvade(id) => format!("vs {} invade", champ_name_for(id)),
        SpellReason::YuumiNoFlash => "No Flash needed".to_owned(),
        SpellReason::FlashlessMobileKit => "All-in sidelane".to_owned(),
        SpellReason::CleanseVsLaneCc(id) => format!("vs {} CC", champ_name_for(id)),
        SpellReason::CleanseVsCompCc(id) => format!("vs {} pick", champ_name_for(id)),
        SpellReason::ExhaustVsBurst(id) => format!("vs {} burst", champ_name_for(id)),
        SpellReason::ExhaustVsAllInLane(id) => format!("vs {} 2v2", champ_name_for(id)),
        SpellReason::IgniteVsSustain(id) => format!("vs {} heal", champ_name_for(id)),
        SpellReason::IgniteKillPressure => "Kill pressure".to_owned(),
        SpellReason::TeleportMacro => "TP macro".to_owned(),
        SpellReason::TeleportVsPoke(id) => format!("Reset vs {}", champ_name_for(id)),
        SpellReason::GhostRunDown => "Ghost run-down".to_owned(),
        SpellReason::GhostKiteFrontline(id) => format!("Kite {}", champ_name_for(id)),
        SpellReason::BarrierDuelSafety => "2v2 shield".to_owned(),
        SpellReason::BarrierVsBurst(id) => format!("vs {} burst", champ_name_for(id)),
        SpellReason::HealEnchanterSynergy => "Heal power".to_owned(),
        SpellReason::HealLaneSustain => "Lane sustain".to_owned(),
    }
}

fn format_risk_text(risk: DraftRisk) -> String {
    match risk {
        DraftRisk::StacksPhysicalDamage => {
            "Pushes team even heavier into physical (AD) damage".to_owned()
        }
        DraftRisk::StacksMagicDamage => {
            "Pushes team even heavier into magic (AP) damage".to_owned()
        }
        DraftRisk::NoTeamFrontline => "Team still lacks a durable frontline tank".to_owned(),
        DraftRisk::OutrangedInLane(id) => {
            format!("Outranged in lane by {}", champ_name_for(id))
        }
        DraftRisk::CounteredInLane(id) => {
            format!("Hard-countered by enemy {}", champ_name_for(id))
        }
        DraftRisk::VulnerableToDive(id) => {
            format!("Vulnerable to enemy {} dive", champ_name_for(id))
        }
        DraftRisk::PassiveMidJungle(id) => {
            format!("Double-passive Mid-JG with {}", champ_name_for(id))
        }
        DraftRisk::ResourceConflict => "Competes for resources with ally carry".to_owned(),
        DraftRisk::TempoMismatch => "Clashes with team's power-spike window".to_owned(),
        DraftRisk::LowTeamWaveclear => "Leaves team light on safe waveclear".to_owned(),
        DraftRisk::NicheRolePick => "Lower play-rate pick in this role".to_owned(),
        DraftRisk::HighBlindExposure(id) => {
            format!("Blind risk — {} counter is open", champ_name_for(id))
        }
        DraftRisk::BreaksTeamComp => "Clashes with your team's comp win condition".to_owned(),
        DraftRisk::CounteredByBotPartner(id) => {
            format!("Punished in 2v2 by {}", champ_name_for(id))
        }
        DraftRisk::GankVulnerable(id) => {
            format!("Vulnerable to {} gank setup", champ_name_for(id))
        }
        DraftRisk::StacksHealingWeakness => {
            "Stacks healing — vulnerable to Grievous Wounds".to_owned()
        }
    }
}

fn reason_tag_label(reason: DraftReason) -> Label {
    match reason {
        DraftReason::CountersEnemyTank(_)
        | DraftReason::CountersEnemyDive(_)
        | DraftReason::CountersEnemyPoke(_)
        | DraftReason::CountersEnemyMobility(_)
        | DraftReason::HardCountersLane(_)
        | DraftReason::KitCountersEnemy(_)
        | DraftReason::StealsGameUlt(_)
        | DraftReason::StacksResistanceIntoComp
        | DraftReason::SupportTriangleAdvantage(_)
        | DraftReason::PunishesEnemyJungleTempo(_)
        | DraftReason::AnswersEnemyHealing(_)
        | DraftReason::InterruptsEnemyChannel(_)
        | DraftReason::BlocksEnemyProjectiles(_)
        | DraftReason::RevealsEnemyStealth(_)
        | DraftReason::CountersBotLanePartner(_)
        | DraftReason::CountersEnemyComp => TagCounter,
        DraftReason::IconicDuo(_) => TagDuo,
        DraftReason::SynergizesWithEnchanter(_)
        | DraftReason::EnablesAllyCarry(_)
        | DraftReason::SynergizesWithKnockup(_)
        | DraftReason::SynergizesWithDive(_)
        | DraftReason::SynergizesWithWombo(_)
        | DraftReason::MidJungleSynergy(_)
        | DraftReason::StrongMidJungleTempo(_)
        | DraftReason::MeleeSynergySetup(_)
        | DraftReason::EnablesResetCarry(_)
        | DraftReason::BotLaneSynergy(_) => TagSynergy,
        DraftReason::BalancesDamageAp
        | DraftReason::BalancesDamageAd
        | DraftReason::AddsFrontline
        | DraftReason::AddsHardEngage
        | DraftReason::AddsPeelDisengage
        | DraftReason::AddsWaveclear
        | DraftReason::AddsHardCc
        | DraftReason::AddsSplitPushPressure
        | DraftReason::ReliableWeakside
        | DraftReason::MatchesTempoCurve
        | DraftReason::CompletesTeamComp
        | DraftReason::AddsObjectiveDps
        | DraftReason::FreeScalingLane
        | DraftReason::StrongScaling => TagComp,
        DraftReason::SafeBlindPick | DraftReason::FlexPickValue | DraftReason::MatchesLaneMeta => {
            TagMeta
        }
    }
}

fn reason_visual_chip(reason: DraftReason) -> (Option<usize>, &'static str) {
    match reason {
        DraftReason::BalancesDamageAp => (None, "+AP"),
        DraftReason::BalancesDamageAd => (None, "+AD"),
        DraftReason::AddsFrontline => (None, "+Tank"),
        DraftReason::AddsHardEngage => (None, "+Engage"),
        DraftReason::AddsPeelDisengage => (None, "+Peel"),
        DraftReason::AddsWaveclear => (None, "+Clear"),
        DraftReason::AddsHardCc => (None, "+CC"),
        DraftReason::AddsObjectiveDps => (None, "+Obj DPS"),
        DraftReason::CompletesTeamComp => (None, "Comp fit"),
        DraftReason::CountersEnemyTank(id) => (Some(id), "Shred"),
        DraftReason::CountersEnemyDive(id) => (Some(id), "Anti-dive"),
        DraftReason::CountersEnemyPoke(id) => (Some(id), "Anti-poke"),
        DraftReason::CountersEnemyMobility(id) => (Some(id), "Anti-dash"),
        DraftReason::HardCountersLane(id) => (Some(id), "Counter"),
        DraftReason::KitCountersEnemy(id) => (Some(id), "Shutdown"),
        DraftReason::StealsGameUlt(id) => (Some(id), "Ult steal"),
        DraftReason::InterruptsEnemyChannel(id) => (Some(id), "Interrupt"),
        DraftReason::BlocksEnemyProjectiles(id) => (Some(id), "Block"),
        DraftReason::RevealsEnemyStealth(id) => (Some(id), "Reveal"),
        DraftReason::CountersBotLanePartner(id) => (Some(id), "2v2 edge"),
        DraftReason::StacksResistanceIntoComp => (None, "Resist"),
        DraftReason::CountersEnemyComp => (None, "Comp win"),
        DraftReason::AddsSplitPushPressure => (None, "Split"),
        DraftReason::MidJungleSynergy(id) => (Some(id), "Mid-JG"),
        DraftReason::StrongMidJungleTempo(id) => (Some(id), "Tempo"),
        DraftReason::BotLaneSynergy(id) => (Some(id), "Bot 2v2"),
        DraftReason::SupportTriangleAdvantage(id) => (Some(id), "Triangle"),
        DraftReason::PunishesEnemyJungleTempo(id) => (Some(id), "Invade"),
        DraftReason::AnswersEnemyHealing(id) => (Some(id), "Anti-heal"),
        DraftReason::SynergizesWithEnchanter(id) => (Some(id), "Synergy"),
        DraftReason::EnablesAllyCarry(id) => (Some(id), "Enables"),
        DraftReason::SynergizesWithKnockup(id) => (Some(id), "Knockup"),
        DraftReason::SynergizesWithDive(id) => (Some(id), "Dive"),
        DraftReason::SynergizesWithWombo(id) => (Some(id), "Wombo"),
        DraftReason::MeleeSynergySetup(id) => (Some(id), "Setup"),
        DraftReason::EnablesResetCarry(id) => (Some(id), "Resets"),
        DraftReason::IconicDuo(id) => (Some(id), "Duo"),
        DraftReason::SafeBlindPick => (None, "Safe blind"),
        DraftReason::FlexPickValue => (None, "Flex"),
        DraftReason::ReliableWeakside => (None, "Weakside"),
        DraftReason::MatchesTempoCurve => (None, "Curve"),
        DraftReason::FreeScalingLane => (None, "Free scale"),
        DraftReason::StrongScaling => (None, "Scaling"),
        DraftReason::MatchesLaneMeta => (None, "Meta"),
    }
}

fn risk_visual_chip(risk: DraftRisk) -> (Option<usize>, &'static str) {
    match risk {
        DraftRisk::StacksPhysicalDamage => (None, "Heavy AD"),
        DraftRisk::StacksMagicDamage => (None, "Heavy AP"),
        DraftRisk::NoTeamFrontline => (None, "No tank"),
        DraftRisk::OutrangedInLane(id) => (Some(id), "Outranged"),
        DraftRisk::CounteredInLane(id) => (Some(id), "Countered"),
        DraftRisk::VulnerableToDive(id) => (Some(id), "Dive risk"),
        DraftRisk::PassiveMidJungle(id) => (Some(id), "Passive"),
        DraftRisk::ResourceConflict => (None, "Greedy"),
        DraftRisk::TempoMismatch => (None, "Tempo clash"),
        DraftRisk::LowTeamWaveclear => (None, "Low clear"),
        DraftRisk::NicheRolePick => (None, "Niche"),
        DraftRisk::HighBlindExposure(id) => (Some(id), "Blind risk"),
        DraftRisk::BreaksTeamComp => (None, "Anti-comp"),
        DraftRisk::CounteredByBotPartner(id) => (Some(id), "2v2 risk"),
        DraftRisk::GankVulnerable(id) => (Some(id), "Gank risk"),
        DraftRisk::StacksHealingWeakness => (None, "GW risk"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SignalTone {
    Neutral,
    Accent,
    Risk,
}

struct TextTooltip {
    text: String,
    bg: u32,
    border: u32,
    fg: u32,
}

impl Render for TextTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(260.))
            .px(px(8.))
            .py(px(5.))
            .rounded_md()
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.border))
            .shadow_md()
            .text_xs()
            .text_color(rgb(self.fg))
            .child(self.text.clone())
    }
}

fn micro_axis_bar(label: &'static str, score: u8, p: &Palette) -> Div {
    let frac = (f32::from(score) / 100.).clamp(0., 1.);
    let fill = if score >= 70 {
        p.accent
    } else if score >= 50 {
        p.text
    } else {
        p.muted
    };
    column()
        .flex_1()
        .min_w_0()
        .gap(px(3.))
        .child(
            row()
                .justify_between()
                .child(
                    div()
                        .text_size(rems(11. / 16.))
                        .text_color(rgb(p.muted))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(rems(11. / 16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.text))
                        .child(format!("{score}")),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(3.))
                .rounded_full()
                .overflow_hidden()
                .bg(rgb(p.border))
                .child(
                    div()
                        .h_full()
                        .w(relative(frac))
                        .rounded_full()
                        .bg(rgb(fill)),
                ),
        )
}

struct ChampTooltipView {
    palette: Palette,
    blue: bool,
    role: Role,
    champ_id: usize,
    pick: draft_core::DraftPick,
    delta: draft_core::CompDelta,
    note: Option<&'static str>,
}

impl Render for ChampTooltipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let prof = champion_profile(self.champ_id);
        let name = champ_name_for(self.champ_id);
        let side_color = if self.blue { p.blue } else { p.red };
        let side_soft = if self.blue { p.blue_soft } else { p.red_soft };
        let role_str = role_label_for(self.role).get();
        let play_rate = self.pick.share as f64 / 1000.;
        let dmg_split = format!("AD {}% / AP {}%", prof.ad, prof.ap);

        let axis_box = |label: &'static str, val: u8| {
            column()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_0()
                .py(px(3.))
                .rounded_sm()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    div()
                        .text_size(rems(10.5 / 16.))
                        .text_color(rgb(p.muted))
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.text))
                        .child(format!("{val}")),
                )
        };

        let mut impact_parts = vec![
            format!("AD {}→{}%", self.delta.ad_before, self.delta.ad_after),
            format!("Late {}→{}", self.delta.late_before, self.delta.late_after),
        ];
        if let Some(&cleared) = self.delta.cleared_warnings.first() {
            impact_parts.push(format!("Clears {}", warning_label_for(cleared).get()));
        }

        let mut card = column()
            .w(px(286.))
            .p(px(10.))
            .gap(px(6.))
            .rounded_lg()
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.accent_border))
            .shadow_lg()
            .child(
                row()
                    .justify_between()
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                row()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.text))
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .px(px(5.))
                                            .py(px(1.))
                                            .rounded_sm()
                                            .bg(rgb(side_soft))
                                            .text_size(rems(11. / 16.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(side_color))
                                            .child(role_str),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(rems(11.5 / 16.))
                                    .text_color(rgb(p.muted))
                                    .child(format!("{dmg_split} · {play_rate:.2}% rate")),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .px(px(7.))
                            .py(px(3.))
                            .rounded_full()
                            .bg(rgb(p.accent_soft))
                            .border_1()
                            .border_color(rgb(p.accent_border))
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.accent))
                            .child(format!("{}", self.pick.fit_score)),
                    ),
            )
            .when_some(self.note, |d, note| {
                d.child(
                    div()
                        .text_size(rems(11.5 / 16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(p.brand_spark))
                        .child(note),
                )
            })
            .child(
                row()
                    .gap(px(4.))
                    .child(axis_box(AxisComp.get(), self.pick.breakdown.comp))
                    .child(axis_box(AxisCounter.get(), self.pick.breakdown.counter))
                    .child(axis_box(AxisSynergy.get(), self.pick.breakdown.synergy))
                    .child(axis_box(AxisMeta.get(), self.pick.breakdown.viability)),
            )
            .child(
                row()
                    .justify_between()
                    .text_size(rems(11. / 16.))
                    .text_color(rgb(p.muted))
                    .child(format!(
                        "{}: E{} · M{} · L{}",
                        PowerCurve.get(),
                        prof.early,
                        prof.mid,
                        prof.late
                    ))
                    .child(format!(
                        "Fr {} · En {} · Pl {} · CC {} · Wv {}",
                        prof.frontline, prof.engage, prof.peel, prof.cc, prof.waveclear
                    )),
            );

        for &reason in self.pick.reasons.iter().take(2) {
            let tag = reason_tag_label(reason).get();
            card = card.child(
                row()
                    .gap(px(5.))
                    .items_center()
                    .child(
                        div()
                            .flex_none()
                            .px(px(4.))
                            .py(px(1.))
                            .rounded_sm()
                            .bg(rgb(p.accent_soft))
                            .text_size(rems(10.5 / 16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .child(tag),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(rems(11.5 / 16.))
                            .text_color(rgb(p.text))
                            .text_ellipsis()
                            .child(format_reason_text(reason)),
                    ),
            );
        }

        if let Some(&risk) = self.pick.risks.first() {
            card = card.child(
                row()
                    .gap(px(5.))
                    .items_center()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded_sm()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(dot(p.brand_spark, 5.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(rems(11.5 / 16.))
                            .text_color(rgb(p.text))
                            .text_ellipsis()
                            .child(format_risk_text(risk)),
                    ),
            );
        }

        card.child(
            div()
                .px(px(6.))
                .py(px(3.))
                .rounded_sm()
                .bg(rgb(p.accent_soft))
                .text_size(rems(11. / 16.))
                .text_color(rgb(p.text))
                .text_ellipsis()
                .child(impact_parts.join(" · ")),
        )
    }
}

fn reveal(content: Div, animate: bool) -> AnyElement {
    if animate {
        content
            .with_animation(
                "reveal",
                Animation::new(Duration::from_millis(145)).with_easing(ease_in_out),
                |d, t| d.opacity(0.55 + 0.45 * t),
            )
            .into_any_element()
    } else {
        content.into_any_element()
    }
}
impl Render for Lab {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.apply_rem_size(w);
        let p = self.palette();
        let compact = w.viewport_size().width < px(820.);
        let active_top_tab = match self.page_tab {
            AppPage::Player => 2,
            AppPage::Mains => 3,
            AppPage::Draft if self.board.right_tab == DraftRightTab::Build => 1,
            AppPage::Draft => 0,
        };
        let is_light = self.board.theme == ThemeMode::Light;
        let pill_bg = if is_light { p.surface } else { p.bg };
        let aria_mod = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        let nav_item = |id: &'static str,
                        idx: usize,
                        label: &'static str,
                        aria_label: String,
                        cx: &mut Context<Self>| {
            let active = active_top_tab == idx;
            let tab_enabled = !self.board.settings;
            let fg = if active { p.accent_text } else { p.muted };
            let prev_idx = (idx + 3) % 4;
            let next_idx = (idx + 1) % 4;
            row()
                .id(id)
                .when(tab_enabled, |d| d.tab_index(0))
                .when(!tab_enabled, |d| d.tab_stop(false))
                .role(gpui::Role::Button)
                .aria_selected(active)
                .aria_label(aria_label)
                .h(px(if compact { 28. } else { 34. }))
                .px(px(if compact { 10. } else { 16. }))
                .rounded_lg()
                .when(compact, |d| d.text_xs())
                .when(!compact, |d| d.text_sm())
                .font_weight(FontWeight::MEDIUM)
                .bg(rgb(if active { p.accent_fill } else { pill_bg }))
                .border_1()
                .border_color(rgb(if active { p.accent_border } else { pill_bg }))
                .text_color(rgb(fg))
                .when(active, |d| d.shadow_xs())
                .cursor_pointer()
                .hover(move |s| {
                    if active {
                        s.bg(rgb(p.accent_hover))
                    } else {
                        s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                    }
                })
                .focus_visible(move |s| {
                    s.bg(rgb(if active {
                        p.accent_hover
                    } else {
                        p.surface_hover
                    }))
                })
                .on_click(cx.listener(move |this, _, w, cx| this.select_top_tab(idx, w, cx)))
                .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                    match e.keystroke.key.as_str() {
                        "enter" | "space" => {
                            this.select_top_tab(idx, w, cx);
                            cx.stop_propagation();
                        }
                        "left" | "arrowleft" => {
                            this.select_top_tab(prev_idx, w, cx);
                            cx.stop_propagation();
                        }
                        "right" | "arrowright" => {
                            this.select_top_tab(next_idx, w, cx);
                            cx.stop_propagation();
                        }
                        _ => (),
                    }
                }))
                .child(label)
        };
        let nav_bar = row()
            .flex_none()
            .p(px(3.))
            .gap(px(2.))
            .rounded_xl()
            .bg(rgb(pill_bg))
            .border_1()
            .border_color(rgb(p.border))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(nav_item(
                "nav-draft",
                0,
                self.t(if compact { NavDraftShort } else { NavDraft }),
                format!("{} ({aria_mod}+1)", self.t(NavDraft)),
                cx,
            ))
            .child(nav_item(
                "nav-build",
                1,
                self.t(if compact { NavBuildShort } else { NavBuild }),
                format!("{} ({aria_mod}+2)", self.t(NavBuild)),
                cx,
            ))
            .child(nav_item(
                "nav-player",
                2,
                self.t(if compact { NavPlayerShort } else { NavPlayer }),
                format!("{} ({aria_mod}+3)", self.t(NavPlayer)),
                cx,
            ))
            .child(nav_item(
                "nav-mains",
                3,
                self.t(if compact { NavMainsShort } else { NavMains }),
                format!("{} ({aria_mod}+4)", self.t(NavMains)),
                cx,
            ));
        let next_theme = if self.board.theme == ThemeMode::Dark {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        let is_dark = self.board.theme == ThemeMode::Dark;
        let is_macos = cfg!(target_os = "macos");
        let header = row()
            .w_full()
            .flex_none()
            .h(px(if compact { 48. } else { 56. }))
            .when(is_macos, |d| {
                d.pl(px(if compact { 74. } else { 78. }))
                    .pr(px(if compact { 12. } else { 18. }))
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move())
            })
            .when(!is_macos, |d| d.px(px(if compact { 12. } else { 20. })))
            .bg(rgb(p.surface))
            .border_b_1()
            .border_color(rgb(p.border))
            .justify_between()
            .gap_2()
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .justify_start()
                    .gap(px(10.))
                    .when(is_macos, |d| {
                        d.child(div().w(px(1.)).h(px(18.)).bg(rgb(p.border)).flex_none())
                    })
                    .child(
                        row()
                            .id("brand-home")
                            .tab_stop(false)
                            .flex_none()
                            .gap(px(7.))
                            .px(px(4.))
                            .py(px(3.))
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.select_top_tab(0, w, cx);
                            }))
                            .child(brand_mark(
                                if compact { 20. } else { 22. },
                                p.text,
                                p.brand_spark,
                            ))
                            .when(!compact, |d| {
                                d.child(
                                    div()
                                        .text_base()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.text))
                                        .child(self.t(Title)),
                                )
                            }),
                    )
                    .when(!compact, |d| {
                        d.child(
                            div()
                                .flex_none()
                                .px(px(8.))
                                .py(px(3.))
                                .rounded_md()
                                .bg(rgb(p.bg))
                                .border_1()
                                .border_color(rgb(p.border))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(self.t(PatchBadge)),
                        )
                    }),
            )
            .child(nav_bar)
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .justify_end()
                    .gap(px(if compact { 5. } else { 8. }))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .when(self.lcu_status == LcuStatus::InChampSelect, |d| {
                        d.child(
                            row()
                                .id("lcu-status-pill")
                                .tab_stop(false)
                                .aria_label(self.t(LcuLive))
                                .h_8()
                                .when(compact, |b| b.w_8().justify_center())
                                .when(!compact, |b| b.px(px(9.)).gap(px(5.)))
                                .rounded_lg()
                                .bg(rgb(p.primary_soft))
                                .border_1()
                                .border_color(rgb(p.primary_border))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.text))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(p.surface_hover)))
                                .on_click(cx.listener(|this, _, w, cx| {
                                    if this.page_tab != AppPage::Draft {
                                        this.switch_page(AppPage::Draft, w, cx);
                                    }
                                }))
                                .child(dot(p.brand_spark, 6.))
                                .when(!compact, |b| b.child(self.t(LcuLiveShort))),
                        )
                    })
                    .child(
                        row()
                            .id("theme-toggle")
                            .when(!self.board.settings, |d| d.tab_index(0))
                            .when(self.board.settings, |d| d.tab_stop(false))
                            .role(gpui::Role::Button)
                            .aria_label(self.t(ToggleTheme))
                            .h_8()
                            .justify_center()
                            .when(compact, |d| d.w_8())
                            .when(!compact, |d| d.px(px(11.)).gap(px(6.)))
                            .rounded_lg()
                            .bg(rgb(pill_bg))
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.muted))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.dispatch(Action::SetTheme(next_theme), w, cx);
                            }))
                            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                    this.dispatch(Action::SetTheme(next_theme), w, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .child(theme_icon(is_dark, p.muted))
                            .when(!compact, |d| {
                                d.child(self.t(if is_dark { Dark } else { Light }))
                            }),
                    )
                    .child(
                        self.button("settings", Action::Settings, cx)
                            .aria_label(self.t(Settings))
                            .aria_selected(self.board.settings)
                            .relative()
                            .h_8()
                            .w_8()
                            .p_0()
                            .rounded_lg()
                            .when(self.board.settings, |d| {
                                d.bg(rgb(p.accent_fill))
                                    .border_color(rgb(p.accent_fill))
                                    .text_color(rgb(p.accent_text))
                            })
                            .when(!self.board.settings, |d| {
                                d.bg(rgb(pill_bg)).border_color(rgb(p.border))
                            })
                            .child(settings_icon(if self.board.settings {
                                p.accent_text
                            } else {
                                p.text
                            }))
                            .when(
                                !self.board.settings
                                    && self.update_status.available_update().is_some(),
                                |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .top(px(5.))
                                            .right(px(5.))
                                            .child(dot(p.brand_spark, 6.)),
                                    )
                                },
                            ),
                    ),
            );
        let body = if self.page_tab == AppPage::Player {
            self.player_view(compact, w, cx).into_any_element()
        } else if self.page_tab == AppPage::Mains {
            self.mains_view(compact, w, cx).into_any_element()
        } else if let Some(target) = self.board.editing {
            self.picker(target, compact, w, cx).into_any_element()
        } else if self.board.right_tab == DraftRightTab::Build {
            if compact {
                column()
                    .gap_3()
                    .child(self.build_champions_sidebar(true, w, cx))
                    .child(self.build_view(true, cx))
                    .into_any_element()
            } else {
                row()
                    .items_stretch()
                    .flex_1()
                    .size_full()
                    .min_h_0()
                    .gap_4()
                    .child(self.build_champions_sidebar(false, w, cx))
                    .child(
                        div()
                            .id("build-detail-scroll")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .min_h_0()
                            .overflow_y_scroll()
                            .pr_2()
                            .child(self.build_view(false, cx).pb_3()),
                    )
                    .into_any_element()
            }
        } else {
            let cmd_bar = self.draft_command_bar(compact, cx);
            let my_start = if self.board.blue { 0 } else { 5 };
            let enemy_start = if self.board.blue { 5 } else { 0 };
            let strip = self.matchup_strip(compact, cx);
            if compact {
                let show_bans_strip = self.show_bans || self.board.has_bans();
                let bans = show_bans_strip.then(|| self.bans_strip(true, cx));
                let teams = column()
                    .gap(px(6.))
                    .child(self.team(my_start, true, cx))
                    .child(self.team(enemy_start, true, cx));
                let right_pane = self.choices(true, cx);
                column()
                    .gap_2()
                    .child(cmd_bar)
                    .when_some(bans, |d, b| d.child(b))
                    .child(teams)
                    .child(strip)
                    .child(right_pane)
                    .into_any_element()
            } else {
                let left_col = div()
                    .id("draft-my-team-scroll")
                    .w(px(248.))
                    .flex_none()
                    .h_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .pr_1()
                    .child(self.team(my_start, false, cx).pb_2());
                let center_col = div()
                    .id("draft-center-scroll")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_1()
                    .child(
                        column()
                            .gap(px(8.))
                            .pb_2()
                            .child(strip)
                            .child(self.choices(false, cx)),
                    );
                let right_col = div()
                    .id("draft-enemy-team-scroll")
                    .w(px(248.))
                    .flex_none()
                    .h_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .pl_1()
                    .child(self.team(enemy_start, false, cx).pb_2());
                column()
                    .flex_1()
                    .size_full()
                    .min_h_0()
                    .gap(px(10.))
                    .child(cmd_bar)
                    .when(self.guide_visible(), |d| {
                        d.child(self.draft_guide_strip(cx))
                    })
                    .child(
                        row()
                            .flex_1()
                            .size_full()
                            .min_h_0()
                            .gap(px(12.))
                            .items_start()
                            .child(left_col)
                            .child(center_col)
                            .child(right_col),
                    )
                    .into_any_element()
            }
        };
        column()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .tab_group()
            .tab_stop(false)
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .text_size(rems(15. / 16.))
            .font_family("Arad")
            .gap_0()
            .when(compact, |d| d.text_size(rems(14. / 16.)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                if k.modifiers.control || k.modifiers.platform {
                    if matches!(k.key.as_str(), "," | "comma") {
                        this.dispatch(Action::Settings, w, cx);
                        return;
                    }
                    match k.key.as_str() {
                        "=" | "+" => {
                            let next = this
                                .settings
                                .font_scale_pct
                                .saturating_add(cache::FONT_SCALE_STEP);
                            this.set_font_scale_pct(next, w, cx);
                            return;
                        }
                        "-" => {
                            let next = this
                                .settings
                                .font_scale_pct
                                .saturating_sub(cache::FONT_SCALE_STEP);
                            this.set_font_scale_pct(next, w, cx);
                            return;
                        }
                        "0" => {
                            this.set_font_scale_pct(cache::FONT_SCALE_DEFAULT, w, cx);
                            return;
                        }
                        _ => (),
                    }
                    if !this.board.settings {
                        match k.key.as_str() {
                            "1" => {
                                this.select_top_tab(0, w, cx);
                                return;
                            }
                            "2" => {
                                this.select_top_tab(1, w, cx);
                                return;
                            }
                            "3" => {
                                this.select_top_tab(2, w, cx);
                                return;
                            }
                            "4" => {
                                this.select_top_tab(3, w, cx);
                                return;
                            }
                            _ => (),
                        }
                    }
                }
                if this.page_tab == AppPage::Mains && !this.board.settings {
                    let no_mods = !k.modifiers.control && !k.modifiers.platform && !k.modifiers.alt;
                    let search_focused = this
                        .mains_search_input
                        .read(cx)
                        .focus_handle()
                        .is_focused(w);
                    match k.key.as_str() {
                        "k" | "f" if k.modifiers.control || k.modifiers.platform => {
                            let fh = this.mains_search_input.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }
                        "/" if no_mods && !search_focused => {
                            let fh = this.mains_search_input.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }
                        "1" | "2" | "3" | "4" | "5" if no_mods && !search_focused => {
                            if let Ok(n) = k.key.parse::<usize>() {
                                this.set_mains_role(ROLES[n - 1], cx);
                            }
                        }
                        "escape" => {
                            let has_text = !this.mains_search_input.read(cx).text().is_empty();
                            if has_text {
                                this.mains_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                                this.reset_mains_scroll(false);
                            } else {
                                w.focus(&this.focus, cx);
                            }
                            cx.notify();
                        }
                        "tab" => {
                            if k.modifiers.shift {
                                w.focus_prev(cx);
                            } else {
                                w.focus_next(cx);
                            }
                        }
                        _ => (),
                    }
                    return;
                }
                if this.build_tab_active() && !this.board.settings {
                    let no_mods = !k.modifiers.control && !k.modifiers.platform && !k.modifiers.alt;
                    let search_focused = this
                        .build_search_input
                        .read(cx)
                        .focus_handle()
                        .is_focused(w);
                    match k.key.as_str() {
                        "k" | "f" if k.modifiers.control || k.modifiers.platform => {
                            let fh = this.build_search_input.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }
                        "/" if no_mods && !search_focused => {
                            let fh = this.build_search_input.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }
                        "c" if (k.modifiers.control || k.modifiers.platform) && !search_focused => {
                            if let Some(txt) = this.board.copy_build_text() {
                                cx.write_to_clipboard(ClipboardItem::new_string(txt));
                                this.flash_copied(true, cx);
                            }
                        }
                        "escape" => {
                            let has_text = !this.build_search_input.read(cx).text().is_empty();
                            if has_text {
                                this.build_search_input.update(cx, |ti, cx| ti.clear(w, cx));
                            } else {
                                w.focus(&this.focus, cx);
                            }
                            cx.notify();
                        }
                        "tab" => {
                            if k.modifiers.shift {
                                w.focus_prev(cx);
                            } else {
                                w.focus_next(cx);
                            }
                        }
                        _ => (),
                    }
                    return;
                }
                if this.page_tab == AppPage::Player && !this.board.settings {
                    let no_mods = !k.modifiers.control && !k.modifiers.platform && !k.modifiers.alt;
                    match k.key.as_str() {
                        "k" | "f" if k.modifiers.control || k.modifiers.platform => {
                            let (n_ent, _) = this.ensure_player_inputs(w, cx);
                            let fh = n_ent.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }
                        "/" if no_mods
                            && !this.player_name_focused(w, cx)
                            && !this.player_tag_focused(w, cx) =>
                        {
                            let (n_ent, _) = this.ensure_player_inputs(w, cx);
                            let fh = n_ent.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                            cx.notify();
                        }
                        "escape" => {
                            if let Some(s) = this.player.as_mut()
                                && s.server_menu
                            {
                                s.server_menu = false;
                                cx.notify();
                            }
                        }
                        "tab" => {
                            if k.modifiers.shift {
                                w.focus_prev(cx);
                            } else {
                                w.focus_next(cx);
                            }
                        }
                        _ => (),
                    }
                    return;
                }
                if let Some(target) = this.board.editing
                    && !this.board.settings
                {
                    let no_mods = !k.modifiers.control && !k.modifiers.platform && !k.modifiers.alt;
                    match k.key.as_str() {
                        "k" | "f" if k.modifiers.control || k.modifiers.platform => {
                            w.focus(&this.search_focus, cx);
                            cx.notify();
                            return;
                        }
                        "/" if no_mods => {
                            w.focus(&this.search_focus, cx);
                            cx.notify();
                            return;
                        }
                        "u" if k.modifiers.control => {
                            this.query.clear();
                            this.page = 0;
                            w.focus(&this.search_focus, cx);
                            cx.notify();
                            return;
                        }
                        "escape" => {
                            if !this.query.is_empty() {
                                this.query.clear();
                                this.page = 0;
                                w.focus(&this.search_focus, cx);
                                cx.notify();
                            } else {
                                this.dispatch(Action::Cancel, w, cx);
                            }
                            return;
                        }
                        "enter" if this.search_focus.is_focused(w) && !this.query.is_empty() => {
                            let current_entry = match target {
                                EditTarget::Pick(s) => this.board.draft.picks()[s],
                                EditTarget::Ban(s) => this.board.bans[s],
                            };
                            if let Some(id) =
                                filter_champions(&this.query).into_iter().find(|&id| {
                                    current_entry == Some(id)
                                        || (!this.board.draft.picks().contains(&Some(id))
                                            && !this.board.is_banned(id))
                                })
                            {
                                this.dispatch(Action::Pick(Some(id)), w, cx);
                                return;
                            }
                        }
                        "backspace" => {
                            if k.modifiers.control || k.modifiers.platform || k.modifiers.alt {
                                this.query.clear();
                            } else {
                                this.query.pop();
                            }
                            this.page = 0;
                            w.focus(&this.search_focus, cx);
                            cx.notify();
                            return;
                        }
                        "pageup" | "pagedown" | "left" | "right" if no_mods => {
                            let pages = filter_champions(&this.query).len().div_ceil(12).max(1);
                            let next = matches!(k.key.as_str(), "pagedown" | "right");
                            this.page = if next {
                                (this.page + 1).min(pages - 1)
                            } else {
                                this.page.saturating_sub(1)
                            };
                            cx.notify();
                            return;
                        }
                        "space" if no_mods && this.search_focus.is_focused(w) => {
                            if !this.query.is_empty()
                                && !this.query.ends_with(' ')
                                && this.query.chars().count() < 32
                            {
                                this.query.push(' ');
                                this.page = 0;
                                cx.notify();
                            }
                            return;
                        }
                        "tab" => {
                            if k.modifiers.shift {
                                w.focus_prev(cx);
                            } else {
                                w.focus_next(cx);
                            }
                            return;
                        }
                        _ if no_mods && k.key != "space" => {
                            if let Some(ch) = k.key_char.as_ref().filter(|s| {
                                !s.is_empty()
                                    && s.chars()
                                        .all(|c| c.is_alphanumeric() || matches!(c, '\'' | '-'))
                            }) {
                                w.focus(&this.search_focus, cx);
                                if this.query.chars().count() < 32 {
                                    this.query.push_str(ch);
                                }
                                this.page = 0;
                                cx.notify();
                                return;
                            }
                        }
                        _ => (),
                    }
                }
                match k.key.as_str() {
                    "1" | "2" | "3" | "4" | "5" | "!" | "@" | "#" | "$" | "%"
                        if k.modifiers.shift
                            && this.board.editing.is_none()
                            && !this.board.settings
                            && !k.modifiers.control
                            && !k.modifiers.platform
                            && !k.modifiers.alt =>
                    {
                        let ridx = match k.key.as_str() {
                            "1" | "!" => 0,
                            "2" | "@" => 1,
                            "3" | "#" => 2,
                            "4" | "$" => 3,
                            _ => 4,
                        };
                        this.dispatch(Action::Select(ROLES[ridx]), w, cx)
                    }
                    "1" | "2" | "3" | "4" | "5"
                        if this.board.editing.is_none()
                            && !this.board.settings
                            && !k.modifiers.control
                            && !k.modifiers.platform
                            && !k.modifiers.alt =>
                    {
                        let offset = if this.board.blue { 0 } else { 5 };
                        this.dispatch(
                            Action::Open(offset + usize::from(k.key.as_bytes()[0] - b'1')),
                            w,
                            cx,
                        )
                    }
                    "b" if this.board.editing.is_none()
                        && !this.board.settings
                        && !k.modifiers.control
                        && !k.modifiers.platform
                        && !k.modifiers.alt =>
                    {
                        let next_tab = if this.board.right_tab == DraftRightTab::Build {
                            DraftRightTab::Picks
                        } else {
                            DraftRightTab::Build
                        };
                        this.dispatch(Action::SetRightTab(next_tab), w, cx);
                    }
                    "s" if this.board.editing.is_none()
                        && !this.board.settings
                        && !k.modifiers.control
                        && !k.modifiers.platform
                        && !k.modifiers.alt =>
                    {
                        this.dispatch(Action::Side, w, cx);
                    }
                    "c" if (k.modifiers.control || k.modifiers.platform)
                        && this.board.editing.is_none()
                        && !this.board.settings =>
                    {
                        if this.board.right_tab == DraftRightTab::Build {
                            if let Some(txt) = this.board.copy_build_text() {
                                cx.write_to_clipboard(ClipboardItem::new_string(txt));
                                this.flash_copied(true, cx);
                            }
                        } else {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                this.board.copy_summary_text(),
                            ));
                            this.flash_copied(false, cx);
                        }
                    }
                    "escape" => this.dispatch(Action::Cancel, w, cx),
                    "z" if (k.modifiers.control || k.modifiers.platform)
                        && this.board.editing.is_none()
                        && !this.board.settings =>
                    {
                        this.dispatch(Action::Undo, w, cx)
                    }
                    "tab" if k.modifiers.shift => w.focus_prev(cx),
                    "tab" => w.focus_next(cx),
                    _ => (),
                }
            }))
            .child(header)
            .when_some(self.update_banner(compact, cx), |d, banner| d.child(banner))
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .when(!compact, |d| d.px_6().pt_4().pb_3().gap_3())
                    .when(compact, |d| d.px_3().pt_2().pb_2().gap_2())
                    .child(
                        if !compact
                            && (self.page_tab == AppPage::Mains
                                || (self.page_tab == AppPage::Draft
                                    && self.board.editing.is_none()))
                        {
                            div()
                                .id("board")
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_h_0()
                                .overflow_hidden()
                                .child(body)
                        } else {
                            div()
                                .id(if self.page_tab == AppPage::Player {
                                    "player-page"
                                } else if self.board.editing.is_some() {
                                    "editor"
                                } else {
                                    "board"
                                })
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(body)
                        },
                    )
                    .child(
                        row()
                            .justify_between()
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .child(if self.page_tab == AppPage::Player {
                                let proxy_url = player_client::resolve_proxy_url(
                                    self.settings.proxy_url.as_deref(),
                                );
                                if let Some(url) = proxy_url {
                                    row()
                                        .gap(px(6.))
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child(dot(p.accent, 6.))
                                        .child(player_client::host_of(&url))
                                        .into_any_element()
                                } else {
                                    row()
                                        .id("footer-proxy-btn")
                                        .tab_stop(false)
                                        .role(gpui::Role::Button)
                                        .aria_label(self.t(ConfigureProxyBtn))
                                        .gap(px(6.))
                                        .px(px(6.))
                                        .py(px(2.))
                                        .rounded_md()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .cursor_pointer()
                                        .hover(move |s| {
                                            s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.dispatch(Action::Settings, w, cx);
                                        }))
                                        .child(dot(p.brand_spark, 6.))
                                        .child(self.t(ProxyStatusUnconfigured))
                                        .into_any_element()
                                }
                            } else {
                                row()
                                    .gap(px(6.))
                                    .child(dot(p.brand_spark, 6.))
                                    .child(
                                        self.board
                                            .sample
                                            .as_ref()
                                            .map(|s| {
                                                format!(
                                                    "Match-V5 · {} · {} {}",
                                                    s.region,
                                                    s.matches,
                                                    self.t(Games)
                                                )
                                            })
                                            .unwrap_or_else(|| self.t(Offline).to_owned()),
                                    )
                                    .into_any_element()
                            })
                            .child(
                                row()
                                    .gap_2()
                                    .child(
                                        row()
                                            .id("footer-creator-link")
                                            .tab_stop(false)
                                            .role(gpui::Role::Button)
                                            .aria_label(self.t(OpenWebsite))
                                            .gap(px(6.))
                                            .px(px(6.))
                                            .py(px(2.))
                                            .rounded_md()
                                            .text_xs()
                                            .text_color(rgb(p.muted))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                s.bg(rgb(p.surface_hover)).text_color(rgb(p.text))
                                            })
                                            .on_click(cx.listener(|_, _, _, cx| {
                                                cx.open_url("https://nikzad.dev");
                                            }))
                                            .child(nikzad_mark(14., p.creator_mark))
                                            .child(if compact {
                                                self.t(CreatorSite)
                                            } else {
                                                self.t(BuiltBy)
                                            }),
                                    )
                                    .child(div().text_color(rgb(p.border)).child("·"))
                                    .child("16.24.1"),
                            ),
                    ),
            )
            .when(self.board.settings, |d| {
                d.child(self.settings_panel(compact, w, cx))
            })
    }
}
