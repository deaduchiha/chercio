mod player;
mod portraits;
use std::{cell::RefCell, sync::Arc, time::Duration};
mod strings;
mod text_input;
mod theme;
use crate::{
    model::{Action, Board, ThemeMode, filter_champions},
    player::{
        PlayerState,
        cache::{self, AppSettings},
        client as player_client,
    },
};
use draft_core::{CHAMPIONS, ROLES, Role};
use gpui::{prelude::*, *};
use strings::Label::{self, *};
use text_input::{InputEvent, TextInput};
use theme::Palette;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppPage {
    Draft,
    Player,
}

pub struct Lab {
    board: Board,
    settings: AppSettings,
    persist: bool,
    icons: RefCell<Vec<Option<Arc<RenderImage>>>>,
    animate: bool,
    query: String,
    page: usize,
    page_tab: AppPage,
    player: Option<PlayerState>,
    player_inputs: Option<(Entity<TextInput>, Entity<TextInput>)>,
    player_subscriptions: Vec<Subscription>,
    proxy_input: Entity<TextInput>,
    proxy_feedback: Option<(bool, Label)>,
    _proxy_subscription: Subscription,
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
pub fn dimensions(compact: bool) -> Size<Pixels> {
    if compact {
        size(px(460.), px(730.))
    } else {
        size(px(1040.), px(680.))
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
        let mut board = Board::new(settings.theme, crate::sample::load());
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
            icons: RefCell::new(portraits::empty()),
            animate: false,
            focus,
            search_focus,
        };
        if initial_page == AppPage::Player {
            let (name_ent, _) = this.ensure_player_inputs(window, cx);
            let fh = name_ent.read(cx).focus_handle().clone();
            window.focus(&fh, cx);
        }
        this
    }
    pub fn editing(&self) -> Option<usize> {
        self.board.editing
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
    fn t(&self, label: Label) -> &'static str {
        label.get()
    }
    fn role(&self, role: Role) -> &'static str {
        self.t([Top, Jungle, Mid, Bottom, Support][role as usize])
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
    fn dispatch(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if action == Action::Resize {
            window.resize(dimensions(window.viewport_size().width >= px(820.)));
        }
        self.animate = matches!(action, Action::Expand(_) | Action::Open(_))
            && std::env::var_os("CHERCIO_REDUCED_MOTION").is_none();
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
    fn button(
        &self,
        id: impl Into<ElementId>,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let is_accept = matches!(action, Action::Accept(_));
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
                s.bg(rgb(if is_accept {
                    p.accent_hover
                } else {
                    p.surface_hover
                }))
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
    fn team(&self, first: usize, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let is_blue = first == 0;
        let (label, badge_text, color, soft, border_tint) = if is_blue {
            (Blue, self.t(BlueBadge), p.blue, p.blue_soft, p.blue_border)
        } else {
            (Red, self.t(RedBadge), p.red, p.red_soft, p.red_border)
        };
        let picks = self.board.draft.picks();
        let count = picks[first..first + 5].iter().flatten().count();
        let pips = row().gap(px(3.)).children((first..first + 5).map(|idx| {
            let filled = picks[idx].is_some();
            div()
                .w(px(8.))
                .h(px(4.))
                .rounded_full()
                .bg(rgb(if filled { color } else { p.border }))
        }));
        let badge = row()
            .justify_between()
            .child(
                row()
                    .gap_2()
                    .text_color(rgb(color))
                    .font_weight(FontWeight::MEDIUM)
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
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(color))
                            .child(badge_text),
                    )
                    .child(self.t(label)),
            )
            .child(
                row().gap_2().child(pips).child(
                    div()
                        .text_sm()
                        .text_color(rgb(p.muted))
                        .child(format!("{count}/5")),
                ),
            );
        let mut slots = column().when(compact, |d| d.flex_row().gap_1());
        for i in first..first + 5 {
            let pick = picks[i];
            let is_next =
                pick.is_none() && is_blue == self.board.blue && ROLES[i % 5] == self.board.role;
            let mut slot = self
                .button(("slot", i), Action::Open(i), cx)
                .aria_label(format!(
                    "{} {} {}",
                    self.t(label),
                    self.role(ROLES[i % 5]),
                    self.name(pick)
                ))
                .justify_start()
                .rounded_lg()
                .h(px(if compact { 52. } else { 72. }))
                .when(compact, |d| d.flex_1().px_0().justify_center())
                .when(pick.is_none(), |d| {
                    d.bg(rgb(soft)).border_color(rgb(border_tint))
                })
                .when(is_next && !compact, |d| {
                    d.border_l_2().border_color(rgb(p.accent)).shadow_sm()
                });
            let edge = if compact { 40. } else { 50. };
            slot = slot.child(if let Some(id) = pick {
                self.portrait(id, edge, cx)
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
                slot = slot.child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_0()
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    div()
                                        .text_color(rgb(p.muted))
                                        .text_xs()
                                        .child(self.role(ROLES[i % 5])),
                                )
                                .when(is_next, |d| {
                                    d.child(
                                        div()
                                            .px(px(6.))
                                            .py(px(1.))
                                            .rounded_sm()
                                            .bg(rgb(p.accent_soft))
                                            .border_1()
                                            .border_color(rgb(p.accent_border))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(p.accent))
                                            .child(self.t(NextPick)),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_base()
                                .text_color(rgb(p.text))
                                .child(self.name(pick)),
                        ),
                );
            }
            slots = slots.child(slot);
        }
        column()
            .min_w_0()
            .when(!compact, |d| d.flex_1())
            .child(badge)
            .child(slots)
    }
    fn choices(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let mut list = column()
            .min_w_0()
            .when(!compact, |d| d.flex_1().gap_3())
            .child(
                row()
                    .h_9()
                    .justify_between()
                    .child(heading(self.t(Picks)))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.accent))
                            .child(self.role(self.board.role)),
                    ),
            );
        let mut roles = row().gap_1();
        for role in ROLES {
            let active = role == self.board.role;
            roles = roles.child(
                self.button(("role", role as usize), Action::Select(role), cx)
                    .px_1()
                    .flex_1()
                    .text_sm()
                    .text_color(rgb(if active { p.accent } else { p.muted }))
                    .when(active, |d| {
                        d.bg(rgb(p.accent_soft))
                            .border_color(rgb(p.accent))
                            .font_weight(FontWeight::MEDIUM)
                    })
                    .child(self.role(role)),
            );
        }
        list = list.child(roles);
        if self.board.choices.is_empty() {
            return list.child(div().text_color(rgb(p.muted)).child(self.t(Label::Empty)));
        }
        for (i, pick) in self.board.choices.iter().enumerate() {
            let open = self.board.expanded == Some(i);
            let name = self.name(Some(pick.id));
            let head = self
                .button(("card", i), Action::Expand(i), cx)
                .justify_between()
                .rounded_lg()
                .px_3()
                .when(open, |d| {
                    d.bg(rgb(p.elevated)).border_color(rgb(p.elevated))
                })
                .h(px(if compact {
                    48.
                } else if open {
                    80.
                } else {
                    62.
                }))
                .child(
                    row()
                        .gap_3()
                        .child(
                            div()
                                .text_color(rgb(if open { p.accent } else { p.muted }))
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{:02}", i + 1)),
                        )
                        .child(self.portrait(
                            pick.id,
                            if compact {
                                36.
                            } else if open {
                                72.
                            } else {
                                52.
                            },
                            cx,
                        ))
                        .child(heading(name).when(open && !compact, |d| d.text_2xl())),
                )
                .child(
                    div()
                        .text_lg()
                        .text_color(rgb(if open { p.accent } else { p.muted }))
                        .child(if open { "−" } else { "+" }),
                );
            let mut card = column()
                .gap_0()
                .rounded_lg()
                .when(open, |d| {
                    d.border_1()
                        .border_color(rgb(p.accent_border))
                        .bg(rgb(p.elevated))
                        .shadow_sm()
                })
                .child(head);
            if open {
                let reason = if let Some(sample) = &self.board.sample {
                    format!(
                        "{} {} / {} {}",
                        pick.observed,
                        self.t(Observed),
                        sample.matches,
                        self.t(Games)
                    )
                } else {
                    format!(
                        "{}  ·  {:.2}%",
                        self.role(self.board.role),
                        pick.share as f64 / 1000.
                    )
                };
                let tag = self.tag_label(pick.id);
                let risk = format!(
                    "{}  ·  {}",
                    tag,
                    self.t(if pick.new_class { Missing } else { Overlap })
                );
                let mut details = column().gap_2().px_3().pb_3().when(!compact, |d| d.p_3());
                for (title, detail) in [
                    (
                        if self.board.sample.is_some() {
                            MatchSample
                        } else {
                            Reason
                        },
                        reason,
                    ),
                    (Risk, risk),
                ] {
                    details = details.child(
                        div()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.muted))
                                    .child(self.t(title)),
                            )
                            .child(div().text_color(rgb(p.text)).child(detail)),
                    );
                }
                {
                    let slot = self.board.target();
                    let current = self.board.draft.picks()[slot];
                    details = details.child(
                        self.button(("add", i), Action::Accept(pick.id), cx)
                            .mt_1()
                            .h_9()
                            .bg(rgb(p.accent_fill))
                            .border_color(rgb(p.accent_fill))
                            .text_color(rgb(p.accent_text))
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!(
                                "{}  ·  {}  {}",
                                if current.is_some() {
                                    format!("{} {}", self.t(Replace), self.name(current))
                                } else {
                                    self.t(Add).to_owned()
                                },
                                self.t(if slot < 5 { Blue } else { Red }),
                                self.role(ROLES[slot % 5])
                            )),
                    );
                }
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
    fn picker(&self, slot: usize, compact: bool, w: &Window, cx: &mut Context<Self>) -> Div {
        let p = self.palette();
        let (team, team_color, soft, border_tint) = if slot < 5 {
            (Blue, p.blue, p.blue_soft, p.blue_border)
        } else {
            (Red, p.red, p.red_soft, p.red_border)
        };
        let hits = filter_champions(&self.query);
        let pages = hits.len().div_ceil(12).max(1);
        let page = self.page.min(pages - 1);
        let first_available = hits.iter().copied().find(|&id| {
            self.board.draft.picks()[slot] == Some(id)
                || !self.board.draft.picks().contains(&Some(id))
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
            .child(format!("{} · {}", self.t(team), self.role(ROLES[slot % 5])));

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
                    .child(self.t(Unset)),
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
            list = list.child(
                div()
                    .id("picker-error")
                    .role(gpui::Role::Alert)
                    .aria_label(self.t(Duplicate))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(p.red_soft))
                    .border_1()
                    .border_color(rgb(p.red_border))
                    .text_sm()
                    .text_color(rgb(p.red))
                    .child(self.t(Duplicate)),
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
                let current = self.board.draft.picks()[slot] == Some(id);
                let taken = !current && self.board.draft.picks().contains(&Some(id));
                let is_first_hit =
                    !self.query.is_empty() && search_focused && Some(id) == first_available;
                let status = if current {
                    Current
                } else if taken {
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
                if taken {
                    line = line.child(
                        row()
                            .id(("taken", id))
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
                    .border_color(rgb(p.accent_fill))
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
                        .justify_between()
                        .child(
                            row()
                                .gap_1()
                                .child(
                                    row()
                                        .id("proxy-save")
                                        .tab_index(0)
                                        .role(gpui::Role::Button)
                                        .px_3()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgb(p.accent_fill))
                                        .border_1()
                                        .border_color(rgb(p.accent_fill))
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(p.accent_text))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(p.accent_hover)))
                                        .focus_visible(move |s| s.border_color(rgb(p.text)))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.save_proxy_url(cx);
                                        }))
                                        .child(self.t(SaveBtn)),
                                )
                                .when(has_proxy_text, |d| {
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
                                            .hover(move |s| s.bg(rgb(p.surface_hover)))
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
                                }),
                        )
                        .when_some(self.proxy_feedback, |d, (ok, label)| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(if ok { p.accent } else { p.red }))
                                    .child(self.t(label)),
                            )
                        }),
                )
        };

        let card = column()
            .tab_group()
            .tab_stop(false)
            .absolute()
            .top(px(if compact { 52. } else { 68. }))
            .right(px(if compact { 12. } else { 24. }))
            .w(px(if compact { 286. } else { 324. }))
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.border))
            .rounded_lg()
            .shadow_lg()
            .p_4()
            .gap_4()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                row()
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
                        self.popover_button("settings-close", Action::Cancel, p.surface_hover, cx)
                            .aria_label(self.t(Close))
                            .size_7()
                            .p_0()
                            .text_color(rgb(p.muted))
                            .child("×"),
                    ),
            )
            .child(div().h(px(1.)).bg(rgb(p.divider)))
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
            .child(proxy_section)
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
                                row().gap_2().child(nikzad_mark(18., p.creator_mark)).child(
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
                                    .on_key_down(cx.listener(|_, e: &KeyDownEvent, _, cx| {
                                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                            cx.open_url("https://nikzad.dev");
                                            cx.stop_propagation();
                                        }
                                    }))
                                    .child(format!("{} ↗", self.t(CreatorSite))),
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
                cx.listener(|this, _, w, cx| this.dispatch(Action::Cancel, w, cx)),
            )
            .child(card)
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
        let p = self.palette();
        let compact = w.viewport_size().width < px(820.);
        let side_color = if self.board.blue { p.blue } else { p.red };
        let nav_item =
            |id: &'static str, target: AppPage, label: &'static str, cx: &mut Context<Self>| {
                let active = self.page_tab == target;
                let tab_enabled = !self.board.settings;
                row()
                    .id(id)
                    .when(tab_enabled, |d| d.tab_index(0))
                    .when(!tab_enabled, |d| d.tab_stop(false))
                    .role(gpui::Role::Button)
                    .aria_selected(active)
                    .h_7()
                    .px_3()
                    .rounded_md()
                    .text_sm()
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .bg(rgb(if active { p.accent_soft } else { p.surface }))
                    .border_1()
                    .border_color(rgb(if active { p.accent_border } else { p.surface }))
                    .text_color(rgb(if active { p.accent } else { p.muted }))
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(rgb(if active {
                            p.accent_soft
                        } else {
                            p.surface_hover
                        }))
                    })
                    .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
                    .on_click(cx.listener(move |this, _, w, cx| this.switch_page(target, w, cx)))
                    .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            this.switch_page(target, w, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .child(label)
            };
        let nav_bar = row()
            .p_1()
            .gap_1()
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(nav_item("nav-draft", AppPage::Draft, self.t(NavDraft), cx))
            .child(nav_item(
                "nav-player",
                AppPage::Player,
                self.t(NavPlayer),
                cx,
            ));
        let header = row()
            .justify_between()
            .child(
                row()
                    .gap_3()
                    .child(
                        row()
                            .gap_2()
                            .child(brand_mark(24., p.text, p.brand_spark))
                            .child(heading(self.t(Title)).text_xl()),
                    )
                    .when(!compact, |d| d.child(nav_bar)),
            )
            .child(
                row()
                    .child(
                        self.button("size", Action::Resize, cx)
                            .h_8()
                            .px_3()
                            .text_sm()
                            .child(self.t(if compact { Full } else { Compact })),
                    )
                    .child(
                        self.button("settings", Action::Settings, cx)
                            .aria_label(self.t(Settings))
                            .aria_selected(self.board.settings)
                            .h_8()
                            .when(compact, |d| d.w_8().p_0())
                            .when(!compact, |d| d.px_3().gap_2().text_sm())
                            .when(self.board.settings, |d| {
                                d.bg(rgb(p.accent_soft))
                                    .border_color(rgb(p.accent))
                                    .text_color(rgb(p.accent))
                            })
                            .child(settings_icon(if self.board.settings {
                                p.accent
                            } else {
                                p.text
                            }))
                            .when(!compact, |d| d.child(self.t(Settings))),
                    ),
            );
        let body = if self.page_tab == AppPage::Player {
            self.player_view(compact, w, cx).into_any_element()
        } else if let Some(slot) = self.board.editing {
            self.picker(slot, compact, w, cx).into_any_element()
        } else {
            let teams = column()
                .when(!compact, |d| d.flex_row().gap_3())
                .child(self.team(0, compact, cx))
                .child(self.team(5, compact, cx));
            let mut tools = row()
                .child(
                    self.button("reset", Action::Reset, cx)
                        .child(self.t(ResetBoard)),
                )
                .child(
                    self.button("clear", Action::Clear, cx)
                        .child(self.t(ClearAll)),
                );
            if self.board.can_undo() {
                tools = tools.child(
                    self.button("undo", Action::Undo, cx)
                        .text_color(rgb(p.accent))
                        .child(self.t(Revert)),
                )
            }
            let side = self
                .button("side", Action::Side, cx)
                .text_color(rgb(p.text))
                .child(dot(side_color, 8.))
                .child(self.t(if self.board.blue { PlayBlue } else { PlayRed }))
                .child(div().text_color(rgb(p.muted)).child("⇄"));
            let title = row().h_9().justify_between();
            let board = if compact {
                column().child(title.child(side).child(tools)).child(teams)
            } else {
                column()
                    .flex_1()
                    .gap_3()
                    .child(title.child(heading(self.t(BoardTitle))).child(side))
                    .child(teams)
                    .child(tools)
            };
            column()
                .gap_2()
                .when(!compact, |d| d.flex_row().gap_6().items_start())
                .child(board)
                .child(self.choices(compact, cx))
                .into_any_element()
        };
        column()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .tab_group()
            .tab_stop(false)
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .text_size(px(15.))
            .font_family("Arad")
            .p_6()
            .gap_4()
            .when(compact, |d| d.p_3().gap_2().text_size(px(14.)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                if k.modifiers.control || k.modifiers.platform {
                    if matches!(k.key.as_str(), "," | "comma") {
                        this.dispatch(Action::Settings, w, cx);
                        return;
                    }
                    if !this.board.settings {
                        match k.key.as_str() {
                            "1" => {
                                this.switch_page(AppPage::Draft, w, cx);
                                return;
                            }
                            "2" => {
                                this.switch_page(AppPage::Player, w, cx);
                                return;
                            }
                            _ => (),
                        }
                    }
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
                if let Some(slot) = this.board.editing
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
                            if let Some(id) =
                                filter_champions(&this.query).into_iter().find(|&id| {
                                    this.board.draft.picks()[slot] == Some(id)
                                        || !this.board.draft.picks().contains(&Some(id))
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
            .when(compact, |d| {
                let tab_enabled = !self.board.settings;
                let mk_compact_nav = |id: &'static str,
                                      target: AppPage,
                                      label: &'static str,
                                      cx: &mut Context<Self>| {
                    let active = self.page_tab == target;
                    row()
                        .id(id)
                        .when(tab_enabled, |el| el.tab_index(0))
                        .when(!tab_enabled, |el| el.tab_stop(false))
                        .role(gpui::Role::Button)
                        .aria_selected(active)
                        .flex_1()
                        .h_8()
                        .justify_center()
                        .rounded_md()
                        .text_sm()
                        .font_weight(if active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .bg(rgb(if active { p.accent_soft } else { p.surface }))
                        .border_1()
                        .border_color(rgb(if active { p.accent_border } else { p.surface }))
                        .text_color(rgb(if active { p.accent } else { p.muted }))
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(rgb(if active {
                                p.accent_soft
                            } else {
                                p.surface_hover
                            }))
                        })
                        .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow_sm())
                        .on_click(
                            cx.listener(move |this, _, w, cx| this.switch_page(target, w, cx)),
                        )
                        .child(label)
                };
                d.child(
                    row()
                        .p_1()
                        .gap_1()
                        .rounded_lg()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.border))
                        .child(mk_compact_nav(
                            "nav-draft-compact",
                            AppPage::Draft,
                            self.t(NavDraft),
                            cx,
                        ))
                        .child(mk_compact_nav(
                            "nav-player-compact",
                            AppPage::Player,
                            self.t(NavPlayer),
                            cx,
                        )),
                )
            })
            .child(div().h(px(1.)).bg(rgb(p.divider)))
            .child(
                div()
                    .id(if self.page_tab == AppPage::Player {
                        "player-page"
                    } else if self.board.editing.is_some() {
                        "editor"
                    } else {
                        "board"
                    })
                    .flex_1()
                    .overflow_y_scroll()
                    .child(body),
            )
            .child(
                row()
                    .justify_between()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(
                        row().child(dot(p.brand_spark, 6.)).child(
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
                        ),
                    )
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
            )
            .when(self.board.settings, |d| {
                d.child(self.settings_panel(compact, w, cx))
            })
    }
}
