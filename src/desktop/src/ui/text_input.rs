use super::theme::Palette;
use gpui::{prelude::*, *};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputEvent {
    Changed,
    Submit,
    Escape,
    HashTyped,
    SplitRiotId(String, String),
    BackspaceAtEmpty,
}

pub struct TextInput {
    id: &'static str,
    focus: FocusHandle,
    value: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    max_chars: usize,
    split_on_hash: bool,
    emit_hash_jump: bool,
    emit_backspace_empty: bool,
    is_selecting: bool,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    scroll_x: Pixels,
    placeholder: SharedString,
    aria_label: SharedString,
    aria_description: SharedString,
    role: gpui::Role,
    palette: Palette,
}

impl EventEmitter<InputEvent> for TextInput {}

pub(crate) fn prev_char_boundary(s: &str, offset: usize) -> usize {
    let clamped = offset.min(s.len());
    s[..clamped]
        .char_indices()
        .next_back()
        .map_or(0, |(idx, _)| idx)
}

pub(crate) fn next_char_boundary(s: &str, offset: usize) -> usize {
    let clamped = offset.min(s.len());
    s[clamped..]
        .chars()
        .next()
        .map_or(s.len(), |ch| clamped + ch.len_utf8())
}

pub(crate) fn prev_word_boundary(s: &str, offset: usize) -> usize {
    let mut i = offset.min(s.len());
    while i > 0 {
        let p = prev_char_boundary(s, i);
        if s[p..i].chars().all(|c| !c.is_alphanumeric()) {
            i = p;
        } else {
            break;
        }
    }
    while i > 0 {
        let p = prev_char_boundary(s, i);
        if s[p..i].chars().all(char::is_alphanumeric) {
            i = p;
        } else {
            break;
        }
    }
    i
}

pub(crate) fn next_word_boundary(s: &str, offset: usize) -> usize {
    let mut i = offset.min(s.len());
    while i < s.len() {
        let n = next_char_boundary(s, i);
        if s[i..n].chars().all(|c| !c.is_alphanumeric()) {
            i = n;
        } else {
            break;
        }
    }
    while i < s.len() {
        let n = next_char_boundary(s, i);
        if s[i..n].chars().all(char::is_alphanumeric) {
            i = n;
        } else {
            break;
        }
    }
    i
}

pub(crate) fn offset_from_utf16(s: &str, utf16_offset: usize) -> usize {
    let mut utf16 = 0usize;
    let mut utf8 = 0usize;
    for ch in s.chars() {
        if utf16 >= utf16_offset {
            break;
        }
        utf16 += ch.len_utf16();
        utf8 += ch.len_utf8();
    }
    utf8
}

pub(crate) fn offset_to_utf16(s: &str, utf8_offset: usize) -> usize {
    let clamped = utf8_offset.min(s.len());
    let mut utf16 = 0usize;
    let mut utf8 = 0usize;
    for ch in s.chars() {
        if utf8 >= clamped {
            break;
        }
        utf16 += ch.len_utf16();
        utf8 += ch.len_utf8();
    }
    utf16
}

pub(crate) fn range_from_utf16(s: &str, range: &Range<usize>) -> Range<usize> {
    offset_from_utf16(s, range.start)..offset_from_utf16(s, range.end)
}

pub(crate) fn range_to_utf16(s: &str, range: &Range<usize>) -> Range<usize> {
    offset_to_utf16(s, range.start)..offset_to_utf16(s, range.end)
}

fn clamp_range_to_boundaries(s: &str, range: Range<usize>) -> Range<usize> {
    let mut start = range.start.min(s.len());
    let mut end = range.end.min(s.len());
    while start > 0 && !s.is_char_boundary(start) {
        start -= 1;
    }
    while end < s.len() && !s.is_char_boundary(end) {
        end += 1;
    }
    if end < start {
        end = start;
    }
    start..end
}

fn truncate_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

fn clean_single_line(text: &str) -> String {
    text.chars()
        .filter(|&c| c != '\n' && c != '\r' && c != '\t')
        .collect()
}

impl TextInput {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &'static str,
        max_chars: usize,
        split_on_hash: bool,
        emit_hash_jump: bool,
        emit_backspace_empty: bool,
        role: gpui::Role,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle().tab_index(0).tab_stop(true);
        Self {
            id,
            focus,
            value: String::new(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            max_chars,
            split_on_hash,
            emit_hash_jump,
            emit_backspace_empty,
            is_selecting: false,
            last_layout: None,
            last_bounds: None,
            scroll_x: px(0.),
            placeholder: SharedString::default(),
            aria_label: SharedString::default(),
            aria_description: SharedString::default(),
            role,
            palette,
        }
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    pub fn text(&self) -> &str {
        &self.value
    }

    pub fn configure(
        &mut self,
        placeholder: impl Into<SharedString>,
        aria_label: impl Into<SharedString>,
        aria_description: impl Into<SharedString>,
        palette: Palette,
    ) {
        self.placeholder = placeholder.into();
        self.aria_label = aria_label.into();
        self.aria_description = aria_description.into();
        self.palette = palette;
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn notify_ime(&self, window: &mut Window, content_changed: bool) {
        if content_changed {
            window.notify_text_input_changed(&self.focus);
        }
        window.notify_text_selection_changed(&self.focus);
    }

    pub fn set_text(
        &mut self,
        text: impl Into<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cleaned = truncate_chars(&clean_single_line(&text.into()), self.max_chars);
        let len = cleaned.len();
        self.value = cleaned;
        self.selected_range = len..len;
        self.selection_reversed = false;
        self.marked_range = None;
        self.scroll_x = px(0.);
        self.notify_ime(window, true);
        cx.notify();
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.value.is_empty() && self.marked_range.is_none() {
            return;
        }
        self.value.clear();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.scroll_x = px(0.);
        self.notify_ime(window, true);
        cx.emit(InputEvent::Changed);
        cx.notify();
    }

    pub fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.value.len();
        self.selection_reversed = false;
        self.notify_ime(window, false);
        cx.notify();
    }

    pub fn move_to_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let end = self.value.len();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.notify_ime(window, false);
        cx.notify();
    }

    fn move_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = offset.min(self.value.len());
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
        self.notify_ime(window, false);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        let clamped = offset.min(self.value.len());
        if self.selection_reversed {
            self.selected_range.start = clamped;
        } else {
            self.selected_range.end = clamped;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.notify_ime(window, false);
        cx.notify();
    }

    fn replace_range_internal(&mut self, range: Range<usize>, inserted: &str) -> bool {
        let range = clamp_range_to_boundaries(&self.value, range);
        let removed_chars = self.value[range.clone()].chars().count();
        let current_chars = self.value.chars().count();
        let allowed = self
            .max_chars
            .saturating_sub(current_chars.saturating_sub(removed_chars));
        let clipped = truncate_chars(inserted, allowed);
        if range.is_empty() && clipped.is_empty() {
            return false;
        }
        self.value.replace_range(range.clone(), &clipped);
        let cursor = range.start + clipped.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        true
    }

    fn delete_range(&mut self, range: Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.replace_range_internal(range, "") {
            self.notify_ime(window, true);
            cx.emit(InputEvent::Changed);
            cx.notify();
        }
    }

    fn index_for_x(&self, x: Pixels) -> usize {
        let Some(layout) = &self.last_layout else {
            return self.value.len();
        };
        let Some(bounds) = &self.last_bounds else {
            return self.value.len();
        };
        let local_x = x - bounds.origin.x + self.scroll_x;
        layout.closest_index_for_x(local_x).min(self.value.len())
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = range_from_utf16(&self.value, &range_utf16);
        let range = clamp_range_to_boundaries(&self.value, range);
        adjusted_range.replace(range_to_utf16(&self.value, &range));
        Some(self.value[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: range_to_utf16(&self.value, &self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| range_to_utf16(&self.value, r))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cleaned = clean_single_line(text);
        if self.emit_hash_jump && cleaned == "#" {
            self.marked_range = None;
            cx.emit(InputEvent::HashTyped);
            return;
        }
        if self.split_on_hash
            && let Some((left, right)) = cleaned.split_once('#')
        {
            self.marked_range = None;
            cx.emit(InputEvent::SplitRiotId(
                left.trim().to_owned(),
                right.replace('#', "").trim().to_owned(),
            ));
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| range_from_utf16(&self.value, r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let had_change = self.replace_range_internal(range, &cleaned);
        if had_change {
            self.notify_ime(window, true);
            cx.emit(InputEvent::Changed);
            cx.notify();
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cleaned = clean_single_line(new_text);
        let range = range_utf16
            .as_ref()
            .map(|r| range_from_utf16(&self.value, r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let range = clamp_range_to_boundaries(&self.value, range);
        let removed_chars = self.value[range.clone()].chars().count();
        let current_chars = self.value.chars().count();
        let allowed = self
            .max_chars
            .saturating_sub(current_chars.saturating_sub(removed_chars));
        let clipped = truncate_chars(&cleaned, allowed);
        self.value.replace_range(range.clone(), &clipped);
        if !clipped.is_empty() {
            self.marked_range = Some(range.start..range.start + clipped.len());
        } else {
            self.marked_range = None;
        }
        self.selected_range = match new_selected_range_utf16 {
            Some(sel_u16) => {
                let start = offset_from_utf16(&clipped, sel_u16.start) + range.start;
                let end = offset_from_utf16(&clipped, sel_u16.end) + range.start;
                clamp_range_to_boundaries(&self.value, start..end)
            }
            None => {
                let end = range.start + clipped.len();
                end..end
            }
        };
        self.selection_reversed = false;
        self.notify_ime(window, true);
        cx.emit(InputEvent::Changed);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let range =
            clamp_range_to_boundaries(&self.value, range_from_utf16(&self.value, &range_utf16));
        let start_x = layout.x_for_index(range.start) - self.scroll_x;
        let end_x = layout.x_for_index(range.end) - self.scroll_x;
        Some(Bounds::from_corners(
            point(bounds.left() + start_x, bounds.top()),
            point(bounds.left() + end_x, bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        pt: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let idx = self.index_for_x(pt.x);
        Some(offset_to_utf16(&self.value, idx))
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range =
            clamp_range_to_boundaries(&self.value, range_from_utf16(&self.value, &range_utf16));
        self.selection_reversed = false;
        self.notify_ime(window, false);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(offset_to_utf16(&self.value, self.value.len()))
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let focus = self.focus.clone();
        let focused = self.focus.is_focused(window);
        let p = self.palette;
        let is_empty = self.value.is_empty();
        let display_text: SharedString = if is_empty {
            self.placeholder.clone()
        } else {
            self.value.clone().into()
        };
        let text_color: Hsla = if is_empty {
            rgb(p.muted).into()
        } else {
            rgb(p.text).into()
        };
        let accent_color: Hsla = rgb(p.accent).into();
        let selection_color: Hsla = rgba(if p.bg == 0xffffff {
            0xd4460b2e
        } else {
            0xf9731640
        })
        .into();
        let selected = self.selected_range.clone();
        let marked = self.marked_range.clone();
        let cursor = self.cursor_offset();
        let prev_scroll = self.scroll_x;

        let font_size = window.rem_size() * (14. / 16.);
        let text_run = TextRun {
            len: display_text.len(),
            font: Font {
                family: "Arad".into(),
                weight: if is_empty {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                },
                ..Default::default()
            },
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = if !is_empty
            && let Some(m) = marked
                .as_ref()
                .filter(|r| !r.is_empty() && r.end <= display_text.len())
        {
            let mut out = Vec::new();
            if m.start > 0 {
                let mut r = text_run.clone();
                r.len = m.start;
                out.push(r);
            }
            let mut mid = text_run.clone();
            mid.len = m.end - m.start;
            mid.underline = Some(UnderlineStyle {
                thickness: px(1.),
                color: Some(accent_color),
                wavy: false,
            });
            out.push(mid);
            if m.end < display_text.len() {
                let mut tail = text_run.clone();
                tail.len = display_text.len() - m.end;
                out.push(tail);
            }
            out
        } else {
            vec![text_run]
        };

        let paint_layer = canvas(
            move |bounds, window, _cx| {
                let line =
                    window
                        .text_system()
                        .shape_line(display_text.clone(), font_size, &runs, None);
                let cursor_x = if is_empty {
                    px(0.)
                } else {
                    line.x_for_index(cursor.min(line.len()))
                };
                let mut scroll_x = prev_scroll;
                let max_scroll = (line.width() - bounds.size.width + px(4.)).max(px(0.));
                if cursor_x - scroll_x > bounds.size.width - px(2.) {
                    scroll_x = cursor_x - bounds.size.width + px(4.);
                } else if cursor_x < scroll_x {
                    scroll_x = cursor_x;
                }
                scroll_x = scroll_x.clamp(px(0.), max_scroll);
                (line, scroll_x, cursor_x, bounds)
            },
            move |bounds, (line, scroll_x, cursor_x, _), window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                let line_height = font_size * 1.4;
                let text_y =
                    bounds.origin.y + ((bounds.size.height - line_height) * 0.5).max(px(0.));
                let origin = point(bounds.origin.x - scroll_x, text_y);

                if focused && !is_empty && !selected.is_empty() {
                    let s_x = line.x_for_index(selected.start.min(line.len()));
                    let e_x = line.x_for_index(selected.end.min(line.len()));
                    let sel_bounds = Bounds::from_corners(
                        point(origin.x + s_x, text_y),
                        point(origin.x + e_x, text_y + line_height),
                    );
                    window.paint_quad(fill(sel_bounds, selection_color));
                }

                let _ = line.paint(origin, line_height, TextAlign::Left, None, window, cx);

                if focused && selected.is_empty() {
                    let caret_x = if is_empty {
                        bounds.origin.x
                    } else {
                        origin.x + cursor_x
                    };
                    let caret_bounds = Bounds::new(
                        point(caret_x, text_y + px(1.)),
                        size(px(1.5), line_height - px(2.)),
                    );
                    window.paint_quad(fill(caret_bounds, accent_color));
                }

                entity.update(cx, |this, _| {
                    this.last_layout = Some(line);
                    this.last_bounds = Some(bounds);
                    this.scroll_x = scroll_x;
                });
            },
        )
        .size_full();

        div()
            .id(self.id)
            .track_focus(&self.focus)
            .role(self.role)
            .aria_label(self.aria_label.clone())
            .aria_placeholder(self.placeholder.clone())
            .aria_value(self.value.clone())
            .aria_description(self.aria_description.clone())
            .cursor(CursorStyle::IBeam)
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, w, cx| {
                    w.focus(&this.focus, cx);
                    if e.click_count >= 2 {
                        this.select_all(w, cx);
                        cx.stop_propagation();
                        return;
                    }
                    let idx = this.index_for_x(e.position.x);
                    if e.modifiers.shift {
                        this.select_to(idx, w, cx);
                    } else {
                        this.move_to(idx, w, cx);
                    }
                    this.is_selecting = true;
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, w, cx| {
                if this.is_selecting {
                    let idx = this.index_for_x(e.position.x);
                    this.select_to(idx, w, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.is_selecting = false;
                }),
            )
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                let cmd = k.modifiers.platform || k.modifiers.control;
                let word_mod = if cfg!(target_os = "macos") {
                    k.modifiers.alt
                } else {
                    k.modifiers.control
                };
                match k.key.as_str() {
                    "enter" => {
                        cx.emit(InputEvent::Submit);
                        cx.stop_propagation();
                    }
                    "escape" => {
                        cx.emit(InputEvent::Escape);
                        cx.stop_propagation();
                    }
                    "backspace" => {
                        if this.value.is_empty() && this.emit_backspace_empty {
                            cx.emit(InputEvent::BackspaceAtEmpty);
                        } else if !this.selected_range.is_empty() {
                            this.delete_range(this.selected_range.clone(), w, cx);
                        } else if cmd {
                            let end = this.cursor_offset();
                            this.delete_range(0..end, w, cx);
                        } else if word_mod {
                            let end = this.cursor_offset();
                            let start = prev_word_boundary(&this.value, end);
                            this.delete_range(start..end, w, cx);
                        } else {
                            let end = this.cursor_offset();
                            let start = prev_char_boundary(&this.value, end);
                            this.delete_range(start..end, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "delete" => {
                        if !this.selected_range.is_empty() {
                            this.delete_range(this.selected_range.clone(), w, cx);
                        } else if word_mod {
                            let start = this.cursor_offset();
                            let end = next_word_boundary(&this.value, start);
                            this.delete_range(start..end, w, cx);
                        } else {
                            let start = this.cursor_offset();
                            let end = next_char_boundary(&this.value, start);
                            this.delete_range(start..end, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "left" => {
                        let target = if k.modifiers.platform {
                            0
                        } else if word_mod {
                            prev_word_boundary(&this.value, this.cursor_offset())
                        } else if !k.modifiers.shift && !this.selected_range.is_empty() {
                            this.selected_range.start
                        } else {
                            prev_char_boundary(&this.value, this.cursor_offset())
                        };
                        if k.modifiers.shift {
                            this.select_to(target, w, cx);
                        } else {
                            this.move_to(target, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "right" => {
                        let target = if k.modifiers.platform {
                            this.value.len()
                        } else if word_mod {
                            next_word_boundary(&this.value, this.cursor_offset())
                        } else if !k.modifiers.shift && !this.selected_range.is_empty() {
                            this.selected_range.end
                        } else {
                            next_char_boundary(&this.value, this.cursor_offset())
                        };
                        if k.modifiers.shift {
                            this.select_to(target, w, cx);
                        } else {
                            this.move_to(target, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "home" => {
                        if k.modifiers.shift {
                            this.select_to(0, w, cx);
                        } else {
                            this.move_to(0, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "end" => {
                        let end = this.value.len();
                        if k.modifiers.shift {
                            this.select_to(end, w, cx);
                        } else {
                            this.move_to(end, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "a" if cmd => {
                        this.select_all(w, cx);
                        cx.stop_propagation();
                    }
                    "c" if cmd => {
                        if !this.selected_range.is_empty() {
                            let text = this.value[this.selected_range.clone()].to_owned();
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                        }
                        cx.stop_propagation();
                    }
                    "x" if cmd => {
                        if !this.selected_range.is_empty() {
                            let text = this.value[this.selected_range.clone()].to_owned();
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                            this.delete_range(this.selected_range.clone(), w, cx);
                        }
                        cx.stop_propagation();
                    }
                    "v" if cmd => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                            this.replace_text_in_range(None, &text, w, cx);
                        }
                        cx.stop_propagation();
                    }
                    _ => (),
                }
            }))
            .child(paint_layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn utf16_boundaries_round_trip() {
        let s = "Faker Mid";
        let u16_len = offset_to_utf16(s, s.len());
        assert_eq!(offset_from_utf16(s, u16_len), s.len());
        assert_eq!(offset_from_utf16(s, 5), 5);
        assert_eq!(offset_to_utf16(s, 5), 5);

        let r = range_from_utf16(s, &(0..5));
        assert_eq!(&s[r.clone()], "Faker");
        assert_eq!(range_to_utf16(s, &r), 0..5);
    }

    #[::core::prelude::v1::test]
    fn char_and_word_cursor_motion_handle_spaces() {
        let s = "Lee  Sin";
        let end = s.len();
        assert_eq!(prev_word_boundary(s, end), 5);
        assert_eq!(prev_word_boundary(s, 5), 0);
        assert_eq!(next_word_boundary(s, 0), 3);
        assert_eq!(next_word_boundary(s, 3), end);

        let c1 = prev_char_boundary(s, 3);
        assert_eq!(&s[c1..3], "e");
        assert_eq!(next_char_boundary(s, c1), 3);
    }
}
