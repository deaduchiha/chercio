mod strings;
use crate::model::{Action, Board};
use draft_core::CHAMPIONS;
use gpui::{prelude::*, *};
use strings::Label::{self, *};

const TEAL: u32 = 0x65e1ce;
const BLUE: u32 = 0x80bbff;
const RED: u32 = 0xff949b;
const MUTED: u32 = 0xa7b7c8;

pub struct Lab {
    board: Board,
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
            board: Board::new(fa),
            focus,
        }
    }
    pub fn persian(&self) -> bool {
        self.board.persian
    }
    fn t(&self, label: Label) -> &'static str {
        label.get(self.board.persian)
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
            window.resize(dimensions(window.viewport_size().width >= px(760.)));
        }
        let before = self.board.editing;
        self.board.apply(action);
        if before != self.board.editing {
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
            .role(Role::Button)
            .justify_center()
            .rounded_md()
            .px_2()
            .py_1()
            .bg(rgb(0x202c38))
            .border_1()
            .border_color(rgb(0x344452))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0x314453)))
            .focus_visible(|s| s.border_color(rgb(TEAL)))
            .on_click(cx.listener(move |this, _, w, cx| this.dispatch(action, w, cx)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.dispatch(action, w, cx);
                    cx.stop_propagation()
                }
            }))
    }
    fn team(&self, first: usize, compact: bool, cx: &mut Context<Self>) -> Div {
        let (label, color) = if first == 0 { (Blue, BLUE) } else { (Red, RED) };
        let mut team = column().flex_1().min_w_0().child(
            div()
                .text_color(rgb(color))
                .when(self.board.persian, |d| d.text_right())
                .child(self.t(label)),
        );
        for i in first..first + 5 {
            let pick = self.board.draft.picks()[i];
            team = team.child(
                self.button(("slot", i), Action::Open(i), cx)
                    .aria_label(format!(
                        "{} {} {}",
                        self.t(label),
                        i % 5 + 1,
                        self.name(pick)
                    ))
                    .h(px(if compact { 31. } else { 70. }))
                    .justify_between()
                    .child(
                        div()
                            .text_color(rgb(color))
                            .text_xs()
                            .child(format!("{:02}", i % 5 + 1)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_center()
                            .when(pick.is_none(), |d| d.text_color(rgb(MUTED)))
                            .child(self.name(pick)),
                    )
                    .child(div().text_color(rgb(MUTED)).child("+")),
            );
        }
        team
    }
    fn choices(&self, cx: &mut Context<Self>) -> Div {
        let mut list = column()
            .min_w_0()
            .when(self.board.persian, |d| d.text_right())
            .child(heading(self.t(Picks)));
        if self.board.choices.is_empty() {
            return list.child(self.t(Label::Empty));
        }
        for (i, pick) in self.board.choices.iter().enumerate() {
            let open = self.board.expanded == Some(i);
            let mut card = column()
                .rounded_lg()
                .border_1()
                .bg(rgb(0x19232d))
                .border_color(rgb(if open { TEAL } else { 0x344452 }))
                .child(
                    self.button(("card", i), Action::Expand(i), cx)
                        .justify_between()
                        .py_2()
                        .child(div().text_color(rgb(TEAL)).child(format!("{:02}", i + 1)))
                        .child(heading(self.name(Some(pick.id))))
                        .child(if open { "−" } else { "+" }),
                );
            if open {
                let reason = if pick.protected { Protected } else { Neutral };
                let risk = if pick.pressured { Threat } else { Uncertain };
                for (title, detail, color) in [(Reason, reason, TEAL), (Risk, risk, 0xffc595)] {
                    card = card.child(
                        div()
                            .px_3()
                            .pb_2()
                            .child(div().text_sm().text_color(rgb(color)).child(self.t(title)))
                            .child(self.t(detail)),
                    );
                }
            }
            list = list.child(card)
        }
        list
    }
    fn picker(&self, slot: usize, cx: &mut Context<Self>) -> Div {
        let team = if slot < 5 { Blue } else { Red };
        let mut list = column()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .child(heading(self.t(Choose)))
                    .child(format!("{}  {:02}", self.t(team), slot % 5 + 1)),
            )
            .child(
                row()
                    .child(self.button("back", Action::Cancel, cx).child(self.t(Back)))
                    .child(
                        self.button("unset", Action::Pick(None), cx)
                            .child(self.t(Unknown)),
                    ),
            );
        if self.board.rejected {
            list = list.child(div().text_color(rgb(RED)).child(self.t(Duplicate)))
        }
        for pair in (0..CHAMPIONS.len()).step_by(2) {
            let mut line = row();
            for id in pair..(pair + 2).min(CHAMPIONS.len()) {
                let taken = self.board.draft.picks().contains(&Some(id));
                line = line.child(
                    self.button(("pick", id), Action::Pick(Some(id)), cx)
                        .flex_1()
                        .py_2()
                        .when(taken, |d| d.text_color(rgb(MUTED)))
                        .child(self.name(Some(id))),
                );
            }
            list = list.child(line)
        }
        list
    }
}
impl Render for Lab {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = w.viewport_size().width < px(760.);
        let header = row()
            .when(self.board.persian, |d| d.flex_row_reverse())
            .justify_between()
            .child(heading(self.t(Title)).text_color(rgb(TEAL)).text_xl())
            .child(
                row()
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
            self.picker(slot, cx)
        } else {
            let teams = row()
                .items_start()
                .child(self.team(0, compact, cx))
                .child(self.team(5, compact, cx));
            let tools = row()
                .when(self.board.persian, |d| d.flex_row_reverse())
                .child(
                    self.button("side", Action::Side, cx)
                        .text_color(rgb(if self.board.blue { BLUE } else { RED }))
                        .child(self.t(if self.board.blue { PlayBlue } else { PlayRed })),
                )
                .child(
                    self.button("reset", Action::Reset, cx)
                        .child(self.t(ResetDemo)),
                )
                .child(
                    self.button("clear", Action::Clear, cx)
                        .child(self.t(ClearAll)),
                );
            column()
                .gap_4()
                .when(compact, |d| d.gap_2())
                .when(!compact, |d| d.flex_row().items_start())
                .child(
                    column()
                        .gap_3()
                        .when(!compact, |d| d.flex_1())
                        .child(teams)
                        .child(tools),
                )
                .child(self.choices(cx).when(!compact, |d| d.flex_1()))
        };
        column()
            .size_full()
            .track_focus(&self.focus)
            .tab_group()
            .tab_stop(false)
            .bg(rgb(0x101820))
            .text_color(rgb(0xf0f6fc))
            .text_size(px(15.))
            .font_family("Arad")
            .p_4()
            .gap_3()
            .when(compact, |d| d.p_3().gap_2())
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                match k.key.as_str() {
                    "escape" => this.dispatch(Action::Cancel, w, cx),
                    "l" if k.modifiers.control && k.modifiers.shift => {
                        this.dispatch(Action::Language, w, cx)
                    }
                    "tab" if k.modifiers.shift => w.focus_prev(cx),
                    "tab" => w.focus_next(cx),
                    _ => (),
                }
            }))
            .child(header)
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
                div()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .when(self.board.persian, |d| d.text_right())
                    .child(self.t(Offline)),
            )
    }
}
