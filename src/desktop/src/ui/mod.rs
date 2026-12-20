mod portraits;
use std::{sync::Arc, time::Duration};
mod strings;
use crate::model::{Action, Board};
use draft_core::{CHAMPIONS, ROLES, Role};
use gpui::{prelude::*, *};
use strings::Label::{self, *};

const TEAL: u32 = 0x64edcf;
const BLUE: u32 = 0x80bbff;
const RED: u32 = 0xff8795;
const MUTED: u32 = 0xa7b7c8;

pub struct Lab {
    board: Board,
    icons: Vec<Arc<RenderImage>>,
    animate: bool,
    query: String,
    page: usize,
    focus: FocusHandle,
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
pub fn dimensions(compact: bool) -> Size<Pixels> {
    if compact {
        size(px(460.), px(730.))
    } else {
        size(px(1040.), px(680.))
    }
}
impl Lab {
    pub fn new(fa: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            board: Board::new(fa, crate::sample::load()),
            query: String::new(),
            page: 0,
            icons: portraits::load(cx),
            animate: false,
            focus,
        }
    }
    pub fn editing(&self) -> Option<usize> {
        self.board.editing
    }
    pub fn persian(&self) -> bool {
        self.board.persian
    }
    fn t(&self, label: Label) -> &'static str {
        label.get(self.board.persian)
    }
    fn role(&self, role: Role) -> &'static str {
        self.t([Top, Jungle, Mid, Bottom, Support][role as usize])
    }
    fn name(&self, id: Option<usize>) -> &'static str {
        match id {
            None => self.t(Unknown),
            Some(i) if self.board.persian => CHAMPIONS[i].fa,
            Some(i) => CHAMPIONS[i].en,
        }
    }
    fn dispatch(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if action == Action::Resize {
            window.resize(dimensions(window.viewport_size().width >= px(820.)));
        }
        self.animate = matches!(action, Action::Expand(_) | Action::Open(_))
            && std::env::var_os("CHERCIO_REDUCED_MOTION").is_none();
        let before = self.board.editing;
        self.board.apply(action);
        if before != self.board.editing {
            self.query.clear();
            self.page = 0;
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
        row()
            .id(id)
            .tab_index(0)
            .role(gpui::Role::Button)
            .justify_center()
            .rounded_md()
            .px_2()
            .py_1()
            .bg(rgb(0x1b2533))
            .border_1()
            .border_color(rgb(0x2a3749))
            .cursor_pointer()
            .hover(move |s| {
                s.bg(rgb(if matches!(action, Action::Accept(_)) {
                    0x96ffe4
                } else {
                    0x293d53
                }))
            })
            .focus_visible(|s| s.border_color(rgb(0xffffff)))
            .on_click(cx.listener(move |this, _, w, cx| this.dispatch(action, w, cx)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.dispatch(action, w, cx);
                    cx.stop_propagation()
                }
            }))
    }
    fn portrait(&self, id: usize, edge: f32) -> Div {
        div()
            .size(px(edge))
            .flex_none()
            .rounded_lg()
            .overflow_hidden()
            .child(img(self.icons[id].clone()).size_full())
    }
    fn flow(&self) -> Div {
        row().when(self.board.persian, |d| d.flex_row_reverse())
    }
    fn team(&self, first: usize, compact: bool, cx: &mut Context<Self>) -> Div {
        let (label, color, tint) = if first == 0 {
            (Blue, BLUE, 0x14243a)
        } else {
            (Red, RED, 0x2a1c29)
        };
        let count = self.board.draft.picks()[first..first + 5]
            .iter()
            .flatten()
            .count();
        let badge = self
            .flow()
            .justify_between()
            .text_color(rgb(color))
            .child(self.t(label))
            .child(div().text_sm().child(format!("{count}/5")));
        let mut slots = column().when(compact, |d| d.flex_row().gap_1());
        for i in first..first + 5 {
            let pick = self.board.draft.picks()[i];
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
                .when(self.board.persian, |d| d.flex_row_reverse().justify_end())
                .when(compact, |d| d.flex_1().px_0().justify_center())
                .when(pick.is_none(), |d| d.bg(rgb(tint)).border_color(rgb(color)));
            let edge = if compact { 40. } else { 50. };
            slot = slot.child(if let Some(id) = pick {
                self.portrait(id, edge)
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
                        .gap_0()
                        .when(self.board.persian, |d| d.text_right())
                        .child(
                            div()
                                .text_color(rgb(MUTED))
                                .text_xs()
                                .child(self.role(ROLES[i % 5])),
                        )
                        .child(div().text_base().child(self.name(pick))),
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
        let mut list = column()
            .min_w_0()
            .when(!compact, |d| d.flex_1().gap_3())
            .child(
                self.flow()
                    .h_9()
                    .justify_between()
                    .child(heading(self.t(Picks)))
                    .child(
                        div()
                            .text_color(rgb(TEAL))
                            .child(self.role(self.board.role)),
                    ),
            );
        let mut roles = self.flow().gap_1();
        for role in ROLES {
            roles = roles.child(
                self.button(("role", role as usize), Action::Select(role), cx)
                    .px_1()
                    .flex_1()
                    .text_sm()
                    .when(role == self.board.role, |d| {
                        d.border_color(rgb(TEAL)).text_color(rgb(TEAL))
                    })
                    .child(self.role(role)),
            );
        }
        list = list.child(roles);
        if self.board.choices.is_empty() {
            return list.child(self.t(Label::Empty));
        }
        for (i, pick) in self.board.choices.iter().enumerate() {
            let open = self.board.expanded == Some(i);
            let name = self.name(Some(pick.id));
            let head =
                self.button(("card", i), Action::Expand(i), cx)
                    .justify_between()
                    .rounded_lg()
                    .px_3()
                    .when(self.board.persian, |d| d.flex_row_reverse())
                    .when(open, |d| d.bg(rgb(0x152c32)).border_color(rgb(0x152c32)))
                    .h(px(if compact {
                        48.
                    } else if open {
                        80.
                    } else {
                        62.
                    }))
                    .child(
                        self.flow()
                            .gap_3()
                            .child(
                                div()
                                    .text_color(rgb(if open { TEAL } else { MUTED }))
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
                            ))
                            .child(heading(name).when(open && !compact, |d| d.text_2xl())),
                    )
                    .child(div().text_lg().text_color(rgb(TEAL)).child(if open {
                        "−"
                    } else {
                        "+"
                    }));
            let mut card = column()
                .gap_0()
                .rounded_lg()
                .when(open, |d| {
                    d.border_1().border_color(rgb(0x38766e)).bg(rgb(0x152c32))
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
                let tag = match CHAMPIONS[pick.id].tags[0] {
                    "Fighter" => self.t(Fighter),
                    "Mage" => self.t(Mage),
                    "Tank" => self.t(Tank),
                    "Marksman" => self.t(Marksman),
                    "Support" => self.t(Support),
                    "Assassin" => self.t(Assassin),
                    other => other,
                };
                let risk = format!(
                    "{}  ·  {}",
                    tag,
                    self.t(if pick.new_class { Missing } else { Overlap })
                );
                let mut details = column()
                    .gap_1()
                    .px_3()
                    .pb_3()
                    .when(!compact, |d| d.p_3().gap_1())
                    .when(self.board.persian, |d| d.text_right());
                for (title, detail, color) in [
                    (
                        if self.board.sample.is_some() {
                            MatchSample
                        } else {
                            Reason
                        },
                        reason,
                        TEAL,
                    ),
                    (Risk, risk, 0xffc48d),
                ] {
                    details = details.child(
                        div()
                            .child(div().text_sm().text_color(rgb(color)).child(self.t(title)))
                            .child(detail),
                    );
                }
                {
                    let slot = self.board.target();
                    let current = self.board.draft.picks()[slot];
                    details = details.child(
                        self.button(("add", i), Action::Accept(pick.id), cx)
                            .mt_1()
                            .bg(rgb(TEAL))
                            .text_color(rgb(0x0b2826))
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
            .tab_index(0)
            .role(gpui::Role::Button)
            .cursor_pointer()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(0x1b2533))
            .hover(|d| d.bg(rgb(0x293d53)))
            .focus_visible(|d| d.bg(rgb(0x38766e)))
            .child(self.t(if next { Next } else { Previous }))
            .on_click(cx.listener(move |this, _, _, cx| change(this, cx)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                if e.keystroke.key == "enter" {
                    change(this, cx);
                    cx.stop_propagation()
                }
            }))
    }
    fn picker(&self, slot: usize, compact: bool, cx: &mut Context<Self>) -> Div {
        let team = if slot < 5 { Blue } else { Red };
        let mut list = column()
            .gap_3()
            .child(
                self.flow()
                    .justify_between()
                    .child(heading(self.t(Choose)))
                    .child(format!("{}  {}", self.t(team), self.role(ROLES[slot % 5]))),
            )
            .child(
                self.flow()
                    .child(self.button("back", Action::Cancel, cx).child(self.t(Back)))
                    .child(
                        self.button("unset", Action::Pick(None), cx)
                            .child(self.t(Unset)),
                    ),
            );
        if self.board.rejected {
            list = list.child(div().text_color(rgb(RED)).child(self.t(Duplicate)))
        }
        let width = if compact { 2 } else { 4 };
        let hits: Vec<_> = CHAMPIONS
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                self.query.is_empty()
                    || [c.en, c.fa].iter().any(|name| {
                        name.chars()
                            .filter(|ch| ch.is_alphanumeric())
                            .flat_map(char::to_lowercase)
                            .collect::<String>()
                            .contains(&self.query)
                    })
            })
            .map(|(i, _)| i)
            .collect();
        let pages = hits.len().div_ceil(12).max(1);
        let mut bar = self
            .flow()
            .justify_between()
            .child(div().text_color(rgb(TEAL)).child(if self.query.is_empty() {
                self.t(Search).to_owned()
            } else {
                self.query.clone()
            }));
        let mut controls = row();
        if self.page > 0 {
            controls = controls.child(self.page_button(false, cx))
        }
        controls = controls.child(format!("{} / {}", self.page + 1, pages));
        if self.page + 1 < pages {
            controls = controls.child(self.page_button(true, cx))
        }
        bar = bar.child(controls);
        list = list.child(bar);
        if hits.is_empty() {
            return list.child(self.t(NoHits));
        }
        for chunk in hits
            .chunks(12)
            .nth(self.page)
            .unwrap_or_default()
            .chunks(width)
        {
            let mut line = self.flow();
            for &id in chunk {
                let current = self.board.draft.picks()[slot] == Some(id);
                let taken = !current && self.board.draft.picks().contains(&Some(id));
                let status = if current {
                    Current
                } else if taken {
                    Taken
                } else {
                    Avail
                };
                let child = self
                    .flow()
                    .flex_1()
                    .child(self.portrait(id, if compact { 34. } else { 50. }))
                    .child(
                        column()
                            .gap_0()
                            .when(self.board.persian, |d| d.text_right())
                            .child(self.name(Some(id)))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(if current { TEAL } else { MUTED }))
                                    .child(self.t(status)),
                            ),
                    );
                if taken {
                    line = line.child(row().flex_1().px_2().opacity(0.55).child(child))
                } else {
                    line = line.child(
                        self.button(("pick", id), Action::Pick(Some(id)), cx)
                            .flex_1()
                            .py_2()
                            .when(current, |d| d.border_color(rgb(TEAL)))
                            .child(child),
                    );
                }
            }
            list = list.child(line)
        }
        list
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
        let compact = w.viewport_size().width < px(820.);
        let header = self
            .flow()
            .justify_between()
            .child(
                self.flow()
                    .child(
                        div()
                            .size_7()
                            .rounded_lg()
                            .bg(rgb(TEAL))
                            .text_color(rgb(0x0b2826))
                            .text_center()
                            .text_lg()
                            .child("C"),
                    )
                    .child(heading(self.t(Title)).text_xl()),
            )
            .child(
                self.flow()
                    .child(
                        self.button("locale", Action::Language, cx)
                            .child(self.t(Toggle)),
                    )
                    .child(
                        self.button("size", Action::Resize, cx)
                            .child(self.t(if compact { Full } else { Compact })),
                    ),
            );
        let body = if let Some(slot) = self.board.editing {
            reveal(self.picker(slot, compact, cx), self.animate)
        } else {
            let teams = column()
                .when(!compact, |d| d.flex_row().gap_3())
                .child(self.team(0, compact, cx))
                .child(self.team(5, compact, cx));
            let mut tools = self
                .flow()
                .child(
                    self.button("reset", Action::Reset, cx)
                        .child(self.t(ResetDemo)),
                )
                .child(
                    self.button("clear", Action::Clear, cx)
                        .child(self.t(ClearAll)),
                );
            if self.board.can_undo() {
                tools = tools.child(
                    self.button("undo", Action::Undo, cx)
                        .text_color(rgb(TEAL))
                        .child(self.t(Revert)),
                )
            }
            let side = self
                .button("side", Action::Side, cx)
                .text_color(rgb(if self.board.blue { BLUE } else { RED }))
                .child(self.t(if self.board.blue { PlayBlue } else { PlayRed }))
                .child("⇄");
            let title = self.flow().h_9().justify_between();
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
            .size_full()
            .track_focus(&self.focus)
            .tab_group()
            .tab_stop(false)
            .bg(rgb(0x0c131e))
            .text_color(rgb(0xf0f6fc))
            .text_size(px(15.))
            .font_family("Arad")
            .p_6()
            .gap_4()
            .when(compact, |d| d.p_3().gap_2().text_size(px(14.)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                if this.board.editing.is_some() && !k.modifiers.control && !k.modifiers.platform {
                    if k.key == "backspace" {
                        this.query.pop();
                    } else if let Some(ch) = k
                        .key_char
                        .as_ref()
                        .filter(|s| s.chars().all(char::is_alphanumeric))
                    {
                        if this.query.chars().count() < 22 {
                            this.query.push_str(&ch.to_lowercase());
                        }
                    } else if k.key != "escape" && k.key != "tab" {
                        return;
                    }
                    if k.key != "escape" && k.key != "tab" {
                        this.page = 0;
                        cx.notify();
                        return;
                    }
                }
                match k.key.as_str() {
                    "1" | "2" | "3" | "4" | "5"
                        if this.board.editing.is_none()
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
                    "l" if k.modifiers.control && k.modifiers.shift => {
                        this.dispatch(Action::Language, w, cx)
                    }
                    "z" if (k.modifiers.control || k.modifiers.platform)
                        && this.board.editing.is_none() =>
                    {
                        this.dispatch(Action::Undo, w, cx)
                    }
                    "tab" if k.modifiers.shift => w.focus_prev(cx),
                    "tab" => w.focus_next(cx),
                    _ => (),
                }
            }))
            .child(header)
            .child(div().h(px(1.)).bg(rgb(0x223041)))
            .child(
                div()
                    .id(if self.board.editing.is_some() {
                        "editor"
                    } else {
                        "board"
                    })
                    .flex_1()
                    .overflow_y_scroll()
                    .child(body),
            )
            .child(
                self.flow()
                    .justify_between()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .child(
                        self.flow()
                            .child(div().size_2().rounded_full().bg(rgb(TEAL)))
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
                            ),
                    )
                    .child("16.24.1"),
            )
    }
}
