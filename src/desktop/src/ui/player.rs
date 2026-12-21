use super::{
    AppPage, Lab, column, dot, heading, kbd, row, search_icon,
    strings::Label::*,
    text_input::{InputEvent, TextInput},
};
use crate::player::{
    FavoritePlayer, LoadError, LoadPhase, MATCH_BATCH_SIZE, MatchParticipant, MatchSummary,
    Platform, PlayerProfile, PlayerState, RankEntry, TeamObjectives, cache, client, parse_riot_id,
};
use draft_core::{CHAMPIONS, ROLES};
use gpui::{prelude::*, *};

fn format_duration(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn format_compact_num(value: u32) -> String {
    if value >= 1000 {
        format!("{:.1}k", value as f32 / 1000.0)
    } else {
        value.to_string()
    }
}

fn player_initials(game_name: &str) -> String {
    let chars: String = game_name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if chars.is_empty() {
        "?".to_owned()
    } else {
        chars
    }
}

fn format_tier(tier: &str) -> String {
    let mut chars = tier.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
    }
}

fn format_fav_rank(fav: &FavoritePlayer) -> Option<String> {
    let tier = fav.tier.as_deref()?;
    let mut text = format_tier(tier);
    if let Some(rank) = fav.rank.as_deref()
        && !rank.is_empty()
    {
        text.push(' ');
        text.push_str(rank);
    }
    if let Some(lp) = fav.lp {
        text.push_str(&format!(" · {lp} LP"));
    }
    Some(text)
}

impl Lab {
    pub(super) fn ensure_player_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Entity<TextInput>) {
        if let Some(pair) = &self.player_inputs {
            return pair.clone();
        }
        let p = self.palette();
        let name_input = cx.new(|cx| {
            TextInput::new(
                "player-name-input",
                16,
                true,
                true,
                false,
                gpui::Role::SearchInput,
                p,
                cx,
            )
        });
        let tag_input = cx.new(|cx| {
            TextInput::new(
                "player-tag-input",
                5,
                true,
                false,
                true,
                gpui::Role::TextInput,
                p,
                cx,
            )
        });
        let name_weak = name_input.downgrade();
        let tag_weak = tag_input.downgrade();
        let sub_name = cx.subscribe_in(
            &name_input,
            window,
            move |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Submit => this.trigger_player_search(false, w, cx),
                InputEvent::HashTyped => {
                    if let Some(tag) = tag_weak.upgrade() {
                        tag.update(cx, |t, cx| t.select_all(w, cx));
                        let fh = tag.read(cx).focus_handle().clone();
                        w.focus(&fh, cx);
                        cx.notify();
                    }
                }
                InputEvent::SplitRiotId(name, tag) => {
                    if let Some(n) = name_weak.upgrade() {
                        n.update(cx, |t, cx| t.set_text(name.clone(), w, cx));
                    }
                    if let Some(t) = tag_weak.upgrade() {
                        t.update(cx, |ti, cx| {
                            ti.set_text(tag.clone(), w, cx);
                            ti.move_to_end(w, cx);
                        });
                        let fh = t.read(cx).focus_handle().clone();
                        w.focus(&fh, cx);
                    }
                    cx.notify();
                }
                InputEvent::Escape => {
                    if let Some(s) = this.player.as_mut()
                        && s.server_menu
                    {
                        s.server_menu = false;
                        cx.notify();
                        return;
                    }
                    if let Some(n) = name_weak.upgrade() {
                        n.update(cx, |t, cx| t.clear(w, cx));
                    }
                    if let Some(t) = tag_weak.upgrade() {
                        t.update(cx, |ti, cx| ti.clear(w, cx));
                    }
                    cx.notify();
                }
                InputEvent::Changed => {
                    if let Some(s) = this.player.as_mut()
                        && s.phase == LoadPhase::Error(LoadError::InvalidRiotId)
                    {
                        s.phase = LoadPhase::Idle;
                        cx.notify();
                    }
                }
                InputEvent::BackspaceAtEmpty => (),
            },
        );
        let name_weak2 = name_input.downgrade();
        let tag_weak2 = tag_input.downgrade();
        let sub_tag = cx.subscribe_in(
            &tag_input,
            window,
            move |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Submit => this.trigger_player_search(false, w, cx),
                InputEvent::SplitRiotId(name, tag) => {
                    if let Some(n) = name_weak2.upgrade() {
                        n.update(cx, |t, cx| t.set_text(name.clone(), w, cx));
                    }
                    if let Some(t) = tag_weak2.upgrade() {
                        t.update(cx, |ti, cx| {
                            ti.set_text(tag.clone(), w, cx);
                            ti.move_to_end(w, cx);
                        });
                    }
                    cx.notify();
                }
                InputEvent::BackspaceAtEmpty => {
                    if let Some(n) = name_weak2.upgrade() {
                        n.update(cx, |t, cx| t.move_to_end(w, cx));
                        let fh = n.read(cx).focus_handle().clone();
                        w.focus(&fh, cx);
                        cx.notify();
                    }
                }
                InputEvent::Escape => {
                    if let Some(s) = this.player.as_mut()
                        && s.server_menu
                    {
                        s.server_menu = false;
                        cx.notify();
                        return;
                    }
                    let tag_empty = tag_weak2
                        .upgrade()
                        .is_none_or(|t| t.read(cx).text().is_empty());
                    if tag_empty {
                        if let Some(n) = name_weak2.upgrade() {
                            n.update(cx, |t, cx| t.clear(w, cx));
                            let fh = n.read(cx).focus_handle().clone();
                            w.focus(&fh, cx);
                        }
                    } else if let Some(t) = tag_weak2.upgrade() {
                        t.update(cx, |ti, cx| ti.clear(w, cx));
                    }
                    cx.notify();
                }
                InputEvent::Changed => {
                    if let Some(s) = this.player.as_mut()
                        && s.phase == LoadPhase::Error(LoadError::InvalidRiotId)
                    {
                        s.phase = LoadPhase::Idle;
                        cx.notify();
                    }
                }
                InputEvent::HashTyped => (),
            },
        );
        self.player_subscriptions.push(sub_name);
        self.player_subscriptions.push(sub_tag);
        let pair = (name_input, tag_input);
        self.player_inputs = Some(pair.clone());
        pair
    }

    pub(super) fn switch_page(
        &mut self,
        page: AppPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page_tab = page;
        if page == AppPage::Player {
            // Lazy allocation: PlayerState and TextInputs are created only on first visit.
            let default_platform = self.settings.default_platform;
            let persist = self.persist;
            self.player
                .get_or_insert_with(|| PlayerState::new(default_platform, persist));
            let (name_input, _) = self.ensure_player_inputs(window, cx);
            let fh = name_input.read(cx).focus_handle().clone();
            window.focus(&fh, cx);
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    pub(super) fn toggle_input_favorite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (name_input, tag_input) = self.ensure_player_inputs(window, cx);
        let raw_name = name_input.read(cx).text().trim().to_owned();
        let raw_tag = tag_input.read(cx).text().trim().to_owned();
        let default_platform = self.settings.default_platform;
        let persist = self.persist;
        let state = self
            .player
            .get_or_insert_with(|| PlayerState::new(default_platform, persist));
        if raw_name.is_empty() {
            return;
        }
        let tag = if raw_tag.is_empty() {
            state.platform.default_tag().to_owned()
        } else {
            raw_tag
        };
        let Some((name, tag)) = parse_riot_id(&format!("{raw_name}#{tag}")) else {
            return;
        };
        let solo = state
            .profile
            .as_ref()
            .filter(|p| {
                p.platform == state.platform
                    && p.game_name.eq_ignore_ascii_case(&name)
                    && p.tag_line.eq_ignore_ascii_case(&tag)
            })
            .and_then(|p| p.solo.as_ref())
            .cloned();
        state.toggle_favorite(state.platform, &name, &tag, solo.as_ref());
        cx.notify();
    }

    pub(super) fn trigger_player_search(
        &mut self,
        refresh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (name_input, tag_input) = self.ensure_player_inputs(window, cx);
        let raw_name = name_input.read(cx).text().trim().to_owned();
        let raw_tag = tag_input.read(cx).text().trim().to_owned();
        let default_platform = self.settings.default_platform;
        let persist = self.persist;
        let base_url = client::resolve_proxy_url(self.settings.proxy_url.as_deref());
        let state = self
            .player
            .get_or_insert_with(|| PlayerState::new(default_platform, persist));

        if raw_name.is_empty() {
            state.phase = LoadPhase::Error(LoadError::InvalidRiotId);
            let fh = name_input.read(cx).focus_handle().clone();
            window.focus(&fh, cx);
            cx.notify();
            return;
        }

        let resolved_tag = if raw_tag.is_empty() {
            let def = state.platform.default_tag().to_owned();
            tag_input.update(cx, |ti, cx| ti.set_text(def.clone(), window, cx));
            def
        } else {
            raw_tag
        };
        let Some((name, tag)) = parse_riot_id(&format!("{raw_name}#{resolved_tag}")) else {
            state.phase = LoadPhase::Error(LoadError::InvalidRiotId);
            cx.notify();
            return;
        };

        state.input = format!("{name}#{tag}");
        state.push_recent(state.platform, &name, &tag);

        let Some(base_url) = base_url else {
            state.phase = LoadPhase::Error(LoadError::NotConfigured);
            cx.notify();
            return;
        };
        let platform = state.platform;
        state.server_menu = false;
        state.cached_hits = 0;
        state.request_gen = state.request_gen.wrapping_add(1);
        let req_gen = state.request_gen;

        if !refresh && let Some(cached) = state.get_cached_profile(platform, &name, &tag) {
            let icon_id = cached.profile_icon_id;
            state.sync_favorite_rank(&cached);
            state.profile = Some(cached);
            state.matches.clear();
            state.expanded_match = None;
            state.refreshing = false;
            state.phase = LoadPhase::Ready;
            self.ensure_profile_icon(icon_id, cx);
            self.spawn_next_match_batch(req_gen, cx);
            cx.notify();
            return;
        }

        let stale_refresh = refresh
            && state.profile.as_ref().is_some_and(|p| {
                p.platform == platform
                    && p.game_name.eq_ignore_ascii_case(&name)
                    && p.tag_line.eq_ignore_ascii_case(&tag)
            });

        if stale_refresh {
            state.refreshing = true;
            state.phase = LoadPhase::Ready;
        } else {
            state.refreshing = false;
            state.phase = LoadPhase::LoadingProfile;
            state.profile = None;
            state.matches.clear();
            state.expanded_match = None;
            state.loading_matches = false;
        }
        cx.notify();

        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let result = bg
                .spawn(
                    async move { client::fetch_player(&base_url, platform, &name, &tag, refresh) },
                )
                .await;
            let _ = this.update(cx, |lab, cx| {
                let Some(state) = lab.player.as_mut() else {
                    return;
                };
                if state.request_gen != req_gen {
                    return;
                }
                state.refreshing = false;
                match result {
                    Ok(profile) => {
                        let icon_id = profile.profile_icon_id;
                        state.put_cached_profile(&profile);
                        state.sync_favorite_rank(&profile);
                        state.profile = Some(profile);
                        state.matches.clear();
                        state.phase = LoadPhase::Ready;
                        lab.ensure_profile_icon(icon_id, cx);
                        lab.spawn_next_match_batch(req_gen, cx);
                    }
                    Err(err) => {
                        state.phase = LoadPhase::Error(match err {
                            client::ClientError::NotConfigured => LoadError::NotConfigured,
                            client::ClientError::NotFound => LoadError::NotFound,
                            client::ClientError::RateLimited(_) => LoadError::RateLimited,
                            client::ClientError::InvalidKey => LoadError::InvalidKey,
                            client::ClientError::Network(m) => LoadError::Network(m),
                            client::ClientError::InvalidResponse => {
                                LoadError::Network("Invalid response".to_owned())
                            }
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn ensure_profile_icon(&mut self, icon_id: u32, cx: &mut Context<Self>) {
        if icon_id == 0
            || self.profile_icons.contains_key(&icon_id)
            || self.loading_profile_icons.contains(&icon_id)
        {
            return;
        }
        self.loading_profile_icons.insert(icon_id);
        let persist = self.persist;
        let base_url = client::resolve_proxy_url(self.settings.proxy_url.as_deref());
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let bytes = bg
                .spawn(async move {
                    if persist && let Some(hit) = cache::load_profile_icon(icon_id) {
                        return Some(hit);
                    }
                    let fetched = client::fetch_profile_icon(base_url.as_deref(), icon_id)?;
                    if persist {
                        cache::save_profile_icon(icon_id, &fetched);
                    }
                    Some(fetched)
                })
                .await;
            let _ = this.update(cx, |lab, cx| {
                lab.loading_profile_icons.remove(&icon_id);
                if let Some(png) = bytes
                    && let Ok(rendered) =
                        Image::from_bytes(ImageFormat::Png, png).to_image_data(cx.svg_renderer())
                {
                    lab.profile_icons.insert(icon_id, rendered);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn trigger_load_more_matches(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.player.as_ref() else {
            return;
        };
        if state.loading_matches {
            return;
        }
        let req_gen = state.request_gen;
        self.spawn_next_match_batch(req_gen, cx);
    }

    fn spawn_next_match_batch(&mut self, req_gen: u64, cx: &mut Context<Self>) {
        let Some(base_url) = client::resolve_proxy_url(self.settings.proxy_url.as_deref()) else {
            return;
        };
        let Some(state) = self.player.as_mut() else {
            return;
        };
        let Some(profile) = state.profile.clone() else {
            return;
        };
        let ids = state.next_batch_ids();
        if ids.is_empty() {
            return;
        }
        state.loading_matches = true;
        cx.notify();

        let regional = profile.regional;
        let puuid = profile.puuid;
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Lab>, cx: &mut AsyncApp| {
            let outcome = bg
                .spawn(async move {
                    let mut cached = Vec::new();
                    let mut missing = Vec::new();
                    for id in &ids {
                        if let Some(hit) = cache::load_match(&regional, id, &puuid) {
                            cached.push(hit);
                        } else {
                            missing.push(id.clone());
                        }
                    }
                    let hits = cached.len();
                    let fetched = if missing.is_empty() {
                        Ok(Vec::new())
                    } else {
                        client::fetch_matches(&base_url, &regional, &puuid, &missing).inspect(
                            |list| {
                                for m in list {
                                    cache::save_match(&regional, &puuid, m);
                                }
                            },
                        )
                    };
                    (ids, hits, cached, fetched)
                })
                .await;

            let _ = this.update(cx, |lab, cx| {
                let Some(state) = lab.player.as_mut() else {
                    return;
                };
                if state.request_gen != req_gen {
                    return;
                }
                state.loading_matches = false;
                let (ids, hits, cached, fetched) = outcome;
                state.cached_hits += hits;
                match fetched {
                    Ok(remote) => {
                        let mut pool = cached;
                        pool.extend(remote);
                        for id in ids {
                            if let Some(pos) = pool.iter().position(|m| m.id == id) {
                                state.matches.push(pool.swap_remove(pos));
                            }
                        }
                    }
                    Err(err) => {
                        if !cached.is_empty() {
                            state.matches.extend(cached);
                        }
                        state.phase = LoadPhase::Error(match err {
                            client::ClientError::NotConfigured => LoadError::NotConfigured,
                            client::ClientError::NotFound => LoadError::NotFound,
                            client::ClientError::RateLimited(_) => LoadError::RateLimited,
                            client::ClientError::InvalidKey => LoadError::InvalidKey,
                            client::ClientError::Network(m) => LoadError::Network(m),
                            client::ClientError::InvalidResponse => {
                                LoadError::Network("Invalid response".to_owned())
                            }
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn rank_card(
        &self,
        title: &'static str,
        entry: Option<&RankEntry>,
        accent_color: u32,
        compact: bool,
    ) -> Div {
        let p = self.palette();
        let mut card = column()
            .when(compact, |d| d.w_full())
            .when(!compact, |d| d.flex_1())
            .min_w_0()
            .p_3()
            .gap_1()
            .rounded_lg()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(title),
            );
        if let Some(r) = entry {
            let wr = r.win_rate_pct();
            let tier_text = if r.rank.is_empty() {
                format_tier(&r.tier)
            } else {
                format!("{} {}", format_tier(&r.tier), r.rank)
            };
            card = card
                .child(
                    row()
                        .justify_between()
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .child(tier_text),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(accent_color))
                                .child(format!("{} LP", r.lp)),
                        ),
                )
                .child(
                    row()
                        .justify_between()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(format!("{}W  {}L", r.wins, r.losses))
                        .child(format!("{wr}%")),
                )
                .child(
                    div()
                        .h(px(4.))
                        .w_full()
                        .rounded_full()
                        .bg(rgb(p.border))
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative((wr as f32 / 100.0).clamp(0.0, 1.0)))
                                .bg(rgb(accent_color)),
                        ),
                );
        } else {
            card = card.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.t(Unranked)),
            );
        }
        card
    }

    fn match_card(
        &self,
        idx: usize,
        m: &MatchSummary,
        platform: Platform,
        expanded: bool,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let (bar_color, result_label, result_tint) = if m.remake {
            (p.muted, self.t(RemakeText), p.surface)
        } else if m.win {
            (p.blue, self.t(WinText), p.blue_soft)
        } else {
            (p.red, self.t(LossText), p.red_soft)
        };
        let champ_name = m
            .champ_idx()
            .map(|i| CHAMPIONS[i].en)
            .unwrap_or(&m.champion_name)
            .to_owned();
        let role_text = m.role_slot().map(|r| self.role(ROLES[r])).unwrap_or("—");
        let kda_str = format!("{}/{}/{}", m.kills, m.deaths, m.assists);
        let ratio_str = if m.deaths == 0 {
            "Perfect".to_owned()
        } else {
            format!("{:.2} KDA", m.kda_ratio())
        };
        let csm = format!("{} CS ({:.1}/m)", m.cs, m.cs_per_min());
        let is_top_dmg = !m.participants.is_empty() && m.is_me_most_damage();
        let (mvp_idx, ace_idx) = m.mvp_and_ace_indices();
        let my_badge = m.participants.iter().position(|x| x.is_me).and_then(|pos| {
            if Some(pos) == mvp_idx {
                Some(self.t(MvpBadge))
            } else if Some(pos) == ace_idx {
                Some(self.t(AceBadge))
            } else {
                None
            }
        });
        let match_id_toggle = m.id.clone();
        let match_id_key = m.id.clone();

        let portrait_edge = if compact { 38. } else { 44. };
        let avatar = if let Some(cidx) = m.champ_idx() {
            self.portrait(cidx, portrait_edge, cx)
        } else {
            div()
                .size(px(portrait_edge))
                .flex_none()
                .rounded_lg()
                .bg(rgb(p.border))
        };

        let summary_row = row()
            .id(("match-row", idx))
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_selected(expanded)
            .aria_label(format!(
                "{champ_name} {result_label} {kda_str} {}",
                m.queue_label()
            ))
            .w_full()
            .gap_0()
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)))
            .focus_visible(move |s| s.bg(rgb(p.surface_hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(s) = this.player.as_mut() {
                    s.expanded_match = if s.expanded_match.as_deref() == Some(&match_id_toggle) {
                        None
                    } else {
                        Some(match_id_toggle.clone())
                    };
                }
                cx.notify();
            }))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    if let Some(s) = this.player.as_mut() {
                        s.expanded_match = if s.expanded_match.as_deref() == Some(&match_id_key) {
                            None
                        } else {
                            Some(match_id_key.clone())
                        };
                    }
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .w(px(4.))
                    .h(px(if compact { 66. } else { 70. }))
                    .flex_none()
                    .bg(rgb(bar_color)),
            )
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .px_3()
                    .py_2()
                    .gap_3()
                    .child(avatar)
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap_0()
                            .child(
                                row()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(p.text))
                                            .text_ellipsis()
                                            .child(champ_name),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.))
                                            .py(px(1.))
                                            .rounded(px(4.))
                                            .bg(rgb(result_tint))
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(bar_color))
                                            .child(result_label),
                                    )
                                    .when_some(my_badge, |d, badge| {
                                        d.child(
                                            div()
                                                .px(px(5.))
                                                .py(px(1.))
                                                .rounded(px(4.))
                                                .bg(rgb(p.accent_fill))
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(p.accent_text))
                                                .child(badge),
                                        )
                                    })
                                    .when(is_top_dmg && !compact, |d| {
                                        d.child(
                                            div()
                                                .px(px(5.))
                                                .py(px(1.))
                                                .rounded(px(4.))
                                                .bg(rgb(p.elevated))
                                                .border_1()
                                                .border_color(rgb(p.brand_spark))
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(p.brand_spark))
                                                .child(self.t(TopDmgBadge)),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .text_ellipsis()
                                    .child(format!(
                                        "{} · {} · {}",
                                        m.queue_label(),
                                        role_text,
                                        format_duration(m.duration_secs)
                                    )),
                            ),
                    )
                    .child(
                        column()
                            .flex_none()
                            .gap_0()
                            .items_end()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.text))
                                    .child(kda_str),
                            )
                            .child(div().text_xs().text_color(rgb(p.muted)).child(ratio_str)),
                    )
                    .when(!compact, |d| {
                        d.child(
                            column()
                                .flex_none()
                                .w(px(156.))
                                .gap_0()
                                .items_end()
                                .child(div().text_xs().text_color(rgb(p.text)).child(csm))
                                .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                                    "{} {} · {} {}% · {} {}%",
                                    self.t(VisionShort),
                                    m.vision,
                                    self.t(KpShort),
                                    m.kill_participation,
                                    self.t(DmgShort),
                                    m.damage_share
                                ))),
                        )
                    })
                    .child(
                        div()
                            .w(px(16.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(rgb(if expanded { p.text } else { p.muted }))
                            .child(if expanded { "▴" } else { "▾" }),
                    ),
            );

        let mut card = column()
            .w_full()
            .gap_0()
            .rounded_lg()
            .overflow_hidden()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(if expanded { p.accent_border } else { p.border }))
            .child(summary_row);

        if expanded {
            card = card
                .child(div().h(px(1.)).bg(rgb(p.divider)))
                .child(self.match_details_panel(idx, m, platform, compact, cx));
        }
        card
    }

    fn leader_card(
        &self,
        title: &'static str,
        participant: &MatchParticipant,
        value_text: String,
        accent_color: u32,
        cx: &App,
    ) -> Div {
        let p = self.palette();
        let avatar = if let Some(cidx) = participant.champ_idx() {
            self.portrait(cidx, 28., cx)
        } else {
            div()
                .size(px(28.))
                .flex_none()
                .rounded_md()
                .bg(rgb(p.border))
        };
        row()
            .flex_1()
            .min_w_0()
            .p_2()
            .gap_2()
            .rounded_md()
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.border))
            .child(avatar)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap_0()
                    .child(div().text_xs().text_color(rgb(p.muted)).child(title))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .text_ellipsis()
                            .child(participant.display_name()),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(accent_color))
                    .child(value_text),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn scoreboard_team(
        &self,
        match_idx: usize,
        team_id: u16,
        won: bool,
        objectives: &TeamObjectives,
        rows: &[(usize, &MatchParticipant)],
        max_damage: u32,
        mvp_idx: Option<usize>,
        ace_idx: Option<usize>,
        platform: Platform,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let is_blue = team_id == 100;
        let (team_label, badge_text, color, soft, border_tint) = if is_blue {
            (Blue, self.t(BlueBadge), p.blue, p.blue_soft, p.blue_border)
        } else {
            (Red, self.t(RedBadge), p.red, p.red_soft, p.red_border)
        };
        let outcome = if won {
            self.t(VictoryText)
        } else {
            self.t(DefeatText)
        };

        let header = row()
            .justify_between()
            .px_2()
            .py(px(6.))
            .rounded_md()
            .bg(rgb(soft))
            .border_1()
            .border_color(rgb(border_tint))
            .child(
                row()
                    .gap_2()
                    .child(
                        div()
                            .size(px(18.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(is_blue, |d| d.rounded_full())
                            .when(!is_blue, |d| d.rounded_sm())
                            .bg(rgb(p.elevated))
                            .border_1()
                            .border_color(rgb(border_tint))
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(color))
                            .child(badge_text),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(color))
                            .child(format!("{} · {outcome}", self.t(team_label))),
                    ),
            )
            .child(div().text_xs().text_color(rgb(p.muted)).child(if compact {
                format!(
                    "{} K · {}",
                    objectives.kills,
                    format_compact_num(objectives.gold)
                )
            } else {
                format!(
                    "{} K · {} {} · {} {} · {} {} · {} {}",
                    objectives.kills,
                    format_compact_num(objectives.gold),
                    self.t(GoldShort),
                    objectives.towers,
                    self.t(ObjectivesTowers),
                    objectives.dragons,
                    self.t(ObjectivesDragons),
                    objectives.barons,
                    self.t(ObjectivesBarons)
                )
            }));

        let cols = row()
            .px_2()
            .py(px(2.))
            .gap_2()
            .text_xs()
            .text_color(rgb(p.muted))
            .child(div().flex_1().min_w_0().child(self.t(NavPlayer)))
            .child(
                row()
                    .w(px(64.))
                    .flex_none()
                    .justify_end()
                    .child(self.t(KdaCol)),
            )
            .child(
                row()
                    .w(px(if compact { 76. } else { 112. }))
                    .flex_none()
                    .justify_end()
                    .child(self.t(DmgDealtCol)),
            )
            .when(!compact, |d| {
                d.child(
                    row()
                        .w(px(40.))
                        .flex_none()
                        .justify_end()
                        .child(self.t(CsCol)),
                )
                .child(
                    row()
                        .w(px(48.))
                        .flex_none()
                        .justify_end()
                        .child(self.t(GoldShort)),
                )
                .child(
                    row()
                        .w(px(34.))
                        .flex_none()
                        .justify_end()
                        .child(self.t(VisionShort)),
                )
            });

        let mut table = column().gap_1().child(header).child(cols);
        for &(orig_idx, part) in rows {
            let is_top_dmg = max_damage > 0 && part.damage == max_damage;
            let badge = if Some(orig_idx) == mvp_idx {
                Some(self.t(MvpBadge))
            } else if Some(orig_idx) == ace_idx {
                Some(self.t(AceBadge))
            } else {
                None
            };
            let avatar = if let Some(cidx) = part.champ_idx() {
                self.portrait(cidx, 24., cx)
            } else {
                div()
                    .size(px(24.))
                    .flex_none()
                    .rounded_md()
                    .bg(rgb(p.border))
            };
            let dmg_frac = (part.damage as f32 / max_damage.max(1) as f32).clamp(0.03, 1.0);
            let scout_name = part.game_name.clone();
            let scout_tag = part.tag_line.clone();
            let can_scout = !part.game_name.is_empty() && !part.tag_line.is_empty();

            let name_cell = row().flex_1().min_w_0().gap_2().child(avatar).child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap_0()
                    .child(
                        row()
                            .gap_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(if part.is_me {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(rgb(p.text))
                                    .text_ellipsis()
                                    .child(part.display_name()),
                            )
                            .when(!compact && !part.tag_line.is_empty(), |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child(format!("#{}", part.tag_line)),
                                )
                            })
                            .when(can_scout && !part.is_me, |d| {
                                d.child(div().text_xs().text_color(rgb(p.muted)).child("↗"))
                            })
                            .when_some(badge, |d, b| {
                                d.child(
                                    div()
                                        .px(px(4.))
                                        .rounded(px(3.))
                                        .bg(rgb(p.accent_fill))
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.accent_text))
                                        .child(b),
                                )
                            })
                            .when(is_top_dmg, |d| {
                                d.child(
                                    div()
                                        .px(px(4.))
                                        .rounded(px(3.))
                                        .border_1()
                                        .border_color(rgb(p.brand_spark))
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(p.brand_spark))
                                        .child(self.t(TopDmgBadge)),
                                )
                            }),
                    )
                    .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                        "Lv {} · {}",
                        part.champ_level,
                        part.role_slot().map(|r| self.role(ROLES[r])).unwrap_or("—")
                    ))),
            );
            if can_scout && !part.is_me {
                let sn = scout_name.clone();
                let st = scout_tag.clone();
                let row_el =
                    row()
                        .id(("match-player", match_idx * 16 + orig_idx))
                        .tab_index(0)
                        .role(gpui::Role::Button)
                        .aria_label(format!("{} {sn}#{st}", self.t(ClickToScout)))
                        .px_2()
                        .py(px(5.))
                        .gap_2()
                        .rounded_md()
                        .bg(rgb(p.elevated))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)))
                        .focus_visible(move |s| s.bg(rgb(p.surface_hover)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if let Some(s) = this.player.as_mut() {
                                s.platform = platform;
                                s.server_menu = false;
                                s.expanded_match = None;
                            }
                            if let Some((n_ent, t_ent)) = this.player_inputs.clone() {
                                n_ent.update(cx, |ti, cx| ti.set_text(sn.clone(), w, cx));
                                t_ent.update(cx, |ti, cx| ti.set_text(st.clone(), w, cx));
                            }
                            this.trigger_player_search(false, w, cx);
                        }))
                        .child(name_cell)
                        .child(
                            column()
                                .w(px(64.))
                                .flex_none()
                                .gap_0()
                                .items_end()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(p.text))
                                        .child(format!(
                                            "{}/{}/{}",
                                            part.kills, part.deaths, part.assists
                                        )),
                                )
                                .child(div().text_xs().text_color(rgb(p.muted)).child(
                                    if part.deaths == 0 {
                                        "Perfect".to_owned()
                                    } else {
                                        format!("{:.1}", part.kda_ratio())
                                    },
                                )),
                        )
                        .child(
                            column()
                                .w(px(if compact { 76. } else { 112. }))
                                .flex_none()
                                .gap(px(3.))
                                .items_end()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(if is_top_dmg {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(rgb(if is_top_dmg {
                                            p.brand_spark
                                        } else {
                                            p.text
                                        }))
                                        .child(format_compact_num(part.damage)),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(5.))
                                        .rounded_full()
                                        .bg(rgb(p.border))
                                        .overflow_hidden()
                                        .child(div().h_full().w(relative(dmg_frac)).bg(rgb(
                                            if is_top_dmg { p.brand_spark } else { color },
                                        ))),
                                ),
                        )
                        .when(!compact, |d| {
                            d.child(
                                div()
                                    .w(px(40.))
                                    .flex_none()
                                    .text_right()
                                    .text_xs()
                                    .text_color(rgb(p.text))
                                    .child(part.cs.to_string()),
                            )
                            .child(
                                div()
                                    .w(px(48.))
                                    .flex_none()
                                    .text_right()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(format_compact_num(part.gold)),
                            )
                            .child(
                                div()
                                    .w(px(34.))
                                    .flex_none()
                                    .text_right()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(part.vision.to_string()),
                            )
                        });
                table = table.child(row_el);
            } else {
                let row_el =
                    row()
                        .px_2()
                        .py(px(5.))
                        .gap_2()
                        .rounded_md()
                        .bg(rgb(if part.is_me {
                            p.accent_soft
                        } else {
                            p.elevated
                        }))
                        .when(part.is_me, |d| {
                            d.border_1().border_color(rgb(p.accent_border))
                        })
                        .child(name_cell)
                        .child(
                            column()
                                .w(px(64.))
                                .flex_none()
                                .gap_0()
                                .items_end()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(p.text))
                                        .child(format!(
                                            "{}/{}/{}",
                                            part.kills, part.deaths, part.assists
                                        )),
                                )
                                .child(div().text_xs().text_color(rgb(p.muted)).child(
                                    if part.deaths == 0 {
                                        "Perfect".to_owned()
                                    } else {
                                        format!("{:.1}", part.kda_ratio())
                                    },
                                )),
                        )
                        .child(
                            column()
                                .w(px(if compact { 76. } else { 112. }))
                                .flex_none()
                                .gap(px(3.))
                                .items_end()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(if is_top_dmg {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(rgb(if is_top_dmg {
                                            p.brand_spark
                                        } else {
                                            p.text
                                        }))
                                        .child(format_compact_num(part.damage)),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(5.))
                                        .rounded_full()
                                        .bg(rgb(p.border))
                                        .overflow_hidden()
                                        .child(div().h_full().w(relative(dmg_frac)).bg(rgb(
                                            if is_top_dmg { p.brand_spark } else { color },
                                        ))),
                                ),
                        )
                        .when(!compact, |d| {
                            d.child(
                                div()
                                    .w(px(40.))
                                    .flex_none()
                                    .text_right()
                                    .text_xs()
                                    .text_color(rgb(p.text))
                                    .child(part.cs.to_string()),
                            )
                            .child(
                                div()
                                    .w(px(48.))
                                    .flex_none()
                                    .text_right()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(format_compact_num(part.gold)),
                            )
                            .child(
                                div()
                                    .w(px(34.))
                                    .flex_none()
                                    .text_right()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(part.vision.to_string()),
                            )
                        });
                table = table.child(row_el);
            }
        }
        table
    }

    fn match_details_panel(
        &self,
        match_idx: usize,
        m: &MatchSummary,
        platform: Platform,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        if m.participants.is_empty() {
            return div()
                .p_3()
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.t(MatchNoParticipants));
        }

        let max_damage = m.effective_max_damage();
        let (mvp_idx, ace_idx) = m.mvp_and_ace_indices();

        let mut leaders = column().gap_2().when(!compact, |d| d.flex_row());
        if let Some(top_d) = m.top_damage_participant() {
            leaders = leaders.child(self.leader_card(
                self.t(MostDamage),
                top_d,
                format_compact_num(top_d.damage),
                p.brand_spark,
                cx,
            ));
        }
        if let Some(top_g) = m.top_gold_participant() {
            leaders = leaders.child(self.leader_card(
                self.t(MostGold),
                top_g,
                format_compact_num(top_g.gold),
                p.text,
                cx,
            ));
        }
        if let Some(top_v) = m.top_vision_participant() {
            leaders = leaders.child(self.leader_card(
                self.t(MostVision),
                top_v,
                format!("{} {}", top_v.vision, self.t(VisionShort)),
                p.text,
                cx,
            ));
        }

        let blue_rows: Vec<(usize, &MatchParticipant)> = m
            .participants
            .iter()
            .enumerate()
            .filter(|(_, x)| x.team_id == 100)
            .collect();
        let red_rows: Vec<(usize, &MatchParticipant)> = m
            .participants
            .iter()
            .enumerate()
            .filter(|(_, x)| x.team_id == 200)
            .collect();
        let blue_won = blue_rows.first().is_some_and(|(_, x)| x.win);
        let red_won = red_rows.first().is_some_and(|(_, x)| x.win);

        column()
            .p_3()
            .gap_3()
            .bg(rgb(p.bg))
            .child(leaders)
            .child(self.scoreboard_team(
                match_idx,
                100,
                blue_won,
                &m.blue_objectives,
                &blue_rows,
                max_damage,
                mvp_idx,
                ace_idx,
                platform,
                compact,
                cx,
            ))
            .child(self.scoreboard_team(
                match_idx,
                200,
                red_won,
                &m.red_objectives,
                &red_rows,
                max_damage,
                mvp_idx,
                ace_idx,
                platform,
                compact,
                cx,
            ))
    }

    fn favorite_chip(
        &self,
        idx: usize,
        fav: &FavoritePlayer,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette();
        let plat = fav.platform;
        let name_open = fav.game_name.clone();
        let tag_open = fav.tag_line.clone();
        let name_rm = fav.game_name.clone();
        let tag_rm = fav.tag_line.clone();
        let rank_text = format_fav_rank(fav);
        row()
            .id(("fav-chip", idx))
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_label(format!(
                "{} {}#{}",
                plat.label(),
                fav.game_name,
                fav.tag_line
            ))
            .gap_1()
            .pl_2()
            .pr_1()
            .py_1()
            .rounded_md()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .text_xs()
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(move |this, _, w, cx| {
                if let Some(s) = this.player.as_mut() {
                    s.platform = plat;
                    s.server_menu = false;
                }
                if let Some((n_ent, t_ent)) = this.player_inputs.clone() {
                    n_ent.update(cx, |ti, cx| ti.set_text(name_open.clone(), w, cx));
                    t_ent.update(cx, |ti, cx| ti.set_text(tag_open.clone(), w, cx));
                }
                this.trigger_player_search(false, w, cx);
            }))
            .child(div().text_color(rgb(p.accent)).child("★"))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(plat.label()),
            )
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .child(format!("{}#{}", fav.game_name, fav.tag_line)),
            )
            .when_some(rank_text, |d, r| {
                d.child(div().text_color(rgb(p.muted)).child(format!("· {r}")))
            })
            .child(
                row()
                    .id(("fav-chip-rm", idx))
                    .tab_index(0)
                    .role(gpui::Role::Button)
                    .aria_label(self.t(RemoveFavorite))
                    .size_5()
                    .p_0()
                    .justify_center()
                    .rounded_sm()
                    .text_color(rgb(p.muted))
                    .hover(move |s| s.bg(rgb(p.elevated)).text_color(rgb(p.red)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(s) = this.player.as_mut() {
                            s.remove_favorite(plat, &name_rm, &tag_rm);
                        }
                        cx.notify();
                        cx.stop_propagation();
                    }))
                    .child("×"),
            )
    }

    fn favorites_grid(
        &self,
        favorites: &[FavoritePlayer],
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let cols = if compact { 1 } else { 2 };
        let mut grid = column().gap_2().child(
            row()
                .justify_between()
                .child(
                    row()
                        .gap_2()
                        .child(div().text_color(rgb(p.accent)).child("★"))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .child(self.t(FavoritesHeading)),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(format!("{}", favorites.len())),
                ),
        );
        for (chunk_idx, chunk) in favorites.chunks(cols).enumerate() {
            let mut line = row().gap_2();
            for (col_idx, fav) in chunk.iter().enumerate() {
                let idx = chunk_idx * cols + col_idx;
                let plat = fav.platform;
                let name_open = fav.game_name.clone();
                let tag_open = fav.tag_line.clone();
                let name_rm = fav.game_name.clone();
                let tag_rm = fav.tag_line.clone();
                let rank_text = format_fav_rank(fav).unwrap_or_else(|| self.t(Unranked).to_owned());
                line = line.child(
                    row()
                        .id(("fav-card", idx))
                        .tab_index(0)
                        .role(gpui::Role::Button)
                        .flex_1()
                        .min_w_0()
                        .p_3()
                        .justify_between()
                        .rounded_lg()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.border))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)))
                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if let Some(s) = this.player.as_mut() {
                                s.platform = plat;
                                s.server_menu = false;
                            }
                            if let Some((n_ent, t_ent)) = this.player_inputs.clone() {
                                n_ent.update(cx, |ti, cx| ti.set_text(name_open.clone(), w, cx));
                                t_ent.update(cx, |ti, cx| ti.set_text(tag_open.clone(), w, cx));
                            }
                            this.trigger_player_search(false, w, cx);
                        }))
                        .child(
                            row()
                                .min_w_0()
                                .gap_3()
                                .child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .flex_none()
                                        .rounded_md()
                                        .bg(rgb(p.accent_soft))
                                        .border_1()
                                        .border_color(rgb(p.accent_border))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(p.accent))
                                        .child(plat.label()),
                                )
                                .child(
                                    column()
                                        .min_w_0()
                                        .gap_0()
                                        .child(
                                            row()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(p.text))
                                                        .text_ellipsis()
                                                        .child(fav.game_name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(rgb(p.muted))
                                                        .child(format!("#{}", fav.tag_line)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(p.muted))
                                                .child(rank_text),
                                        ),
                                ),
                        )
                        .child(
                            row()
                                .id(("fav-card-rm", idx))
                                .tab_index(0)
                                .role(gpui::Role::Button)
                                .aria_label(self.t(RemoveFavorite))
                                .size_7()
                                .p_0()
                                .flex_none()
                                .justify_center()
                                .rounded_md()
                                .text_color(rgb(p.muted))
                                .hover(move |s| s.bg(rgb(p.elevated)).text_color(rgb(p.red)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(s) = this.player.as_mut() {
                                        s.remove_favorite(plat, &name_rm, &tag_rm);
                                    }
                                    cx.notify();
                                    cx.stop_propagation();
                                }))
                                .child("×"),
                        ),
                );
            }
            if cols == 2 && chunk.len() == 1 {
                line = line.child(div().flex_1());
            }
            grid = grid.child(line);
        }
        grid
    }

    pub(super) fn player_view(
        &mut self,
        compact: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let active_proxy = client::resolve_proxy_url(self.settings.proxy_url.as_deref());
        let Some(state) = self.player.as_ref() else {
            return column().child(self.t(PlayerEmptyHint));
        };
        let platform = state.platform;
        let server_menu = state.server_menu;
        let recent = state.recent.clone();
        let favorites = state.favorites.clone();

        let (name_entity, tag_entity) = self.ensure_player_inputs(w, cx);
        let name_focused = name_entity.read(cx).focus_handle().is_focused(w);
        let tag_focused = tag_entity.read(cx).focus_handle().is_focused(w);
        let any_input_focused = name_focused || tag_focused;
        let current_name = name_entity.read(cx).text().trim().to_owned();
        let current_tag = tag_entity.read(cx).text().trim().to_owned();
        let has_text = !current_name.is_empty() || !current_tag.is_empty();
        let effective_tag = if current_tag.is_empty() {
            platform.default_tag().to_owned()
        } else {
            current_tag
        };
        let input_is_fav = !current_name.is_empty()
            && self
                .player
                .as_ref()
                .is_some_and(|s| s.is_favorite(platform, &current_name, &effective_tag));

        let name_placeholder = self.t(GameNameHint);
        let name_label = self.t(GameNameTitle);
        let tag_label = self.t(TagTitle);
        let a11y_hint = self.t(SearchA11yHint);
        let default_tag = platform.default_tag();
        name_entity.update(cx, |ti, _| {
            ti.configure(name_placeholder, name_label, a11y_hint, p);
        });
        tag_entity.update(cx, |ti, _| {
            ti.configure(default_tag, tag_label, a11y_hint, p);
        });

        let server_btn = row()
            .id("player-server")
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_expanded(server_menu)
            .aria_label(format!("{}: {}", self.t(ServerTitle), platform.full_name()))
            .h_9()
            .px_3()
            .flex_none()
            .rounded_md()
            .bg(rgb(if server_menu {
                p.accent_soft
            } else {
                p.surface
            }))
            .border_1()
            .border_color(rgb(if server_menu { p.accent } else { p.border }))
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if server_menu { p.accent } else { p.text }))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(s) = this.player.as_mut() {
                    s.server_menu = !s.server_menu;
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    if let Some(s) = this.player.as_mut() {
                        s.server_menu = !s.server_menu;
                        cx.notify();
                    }
                    cx.stop_propagation();
                }
            }))
            .child(platform.label())
            .child(div().text_xs().text_color(rgb(p.muted)).child("▾"));

        let name_for_clear = name_entity.clone();
        let tag_for_clear = tag_entity.clone();
        let clear_btn = row()
            .id("player-clear")
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_label(self.t(ClearSearch))
            .aria_keyshortcuts("Escape")
            .size_6()
            .p_0()
            .flex_none()
            .justify_center()
            .rounded_md()
            .cursor_pointer()
            .text_color(rgb(p.muted))
            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.text)))
            .focus_visible(move |s| s.border_1().border_color(rgb(p.accent)))
            .on_click(cx.listener(move |_, _, w, cx| {
                name_for_clear.update(cx, |t, cx| t.clear(w, cx));
                tag_for_clear.update(cx, |t, cx| t.clear(w, cx));
                let fh = name_for_clear.read(cx).focus_handle().clone();
                w.focus(&fh, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    if let Some((n, t)) = this.player_inputs.clone() {
                        n.update(cx, |ti, cx| ti.clear(w, cx));
                        t.update(cx, |ti, cx| ti.clear(w, cx));
                        let fh = n.read(cx).focus_handle().clone();
                        w.focus(&fh, cx);
                    }
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child("×");

        let pin_btn = row()
            .id("player-pin")
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_label(self.t(if input_is_fav {
                UnpinFavorite
            } else {
                PinFavorite
            }))
            .size_9()
            .p_0()
            .flex_none()
            .justify_center()
            .rounded_md()
            .bg(rgb(if input_is_fav {
                p.accent_soft
            } else {
                p.surface
            }))
            .border_1()
            .border_color(rgb(if input_is_fav {
                p.accent_border
            } else {
                p.border
            }))
            .text_base()
            .text_color(rgb(if input_is_fav { p.accent } else { p.muted }))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.surface_hover)).text_color(rgb(p.accent)))
            .focus_visible(move |s| s.border_color(rgb(p.accent)))
            .on_click(cx.listener(|this, _, w, cx| this.toggle_input_favorite(w, cx)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.toggle_input_favorite(w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(if input_is_fav { "★" } else { "☆" });

        let search_btn = row()
            .id("player-search")
            .tab_index(0)
            .role(gpui::Role::Button)
            .aria_label(self.t(SearchBtn))
            .aria_keyshortcuts("Enter")
            .h_9()
            .px_4()
            .flex_none()
            .rounded_md()
            .bg(rgb(p.accent_fill))
            .border_1()
            .border_color(rgb(p.accent_fill))
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(p.accent_text))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.accent_hover)))
            .focus_visible(move |s| s.border_color(rgb(p.text)))
            .on_click(cx.listener(|this, _, w, cx| this.trigger_player_search(false, w, cx)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                    this.trigger_player_search(false, w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(self.t(SearchBtn));

        let v_divider = || div().w(px(1.)).h(px(22.)).flex_none().bg(rgb(p.divider));

        let search_capsule = if compact {
            column()
                .id("player-search-region")
                .role(gpui::Role::Search)
                .aria_label(self.t(PlayerHeading))
                .p_2()
                .gap_2()
                .rounded_lg()
                .bg(rgb(p.elevated))
                .border_1()
                .border_color(rgb(if any_input_focused {
                    p.accent
                } else {
                    p.border
                }))
                .shadow_sm()
                .child(
                    row()
                        .h_9()
                        .gap_2()
                        .child(server_btn)
                        .child(v_divider())
                        .child(search_icon(if name_focused { p.accent } else { p.muted }))
                        .child(name_entity.clone())
                        .when(has_text, |d| d.child(clear_btn)),
                )
                .child(div().h(px(1.)).bg(rgb(p.divider)))
                .child(
                    row()
                        .h_9()
                        .gap_2()
                        .child(
                            div()
                                .flex_none()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(if tag_focused { p.accent } else { p.muted }))
                                .child("#"),
                        )
                        .child(div().flex_1().min_w_0().h_full().child(tag_entity.clone()))
                        .when(!current_name.is_empty(), |d| d.child(pin_btn))
                        .child(search_btn),
                )
                .into_any_element()
        } else {
            row()
                .id("player-search-region")
                .role(gpui::Role::Search)
                .aria_label(self.t(PlayerHeading))
                .h_12()
                .w_full()
                .px_2()
                .gap_2()
                .rounded_lg()
                .bg(rgb(p.elevated))
                .border_1()
                .border_color(rgb(if any_input_focused {
                    p.accent
                } else {
                    p.border
                }))
                .shadow_sm()
                .child(server_btn)
                .child(v_divider())
                .child(search_icon(if name_focused { p.accent } else { p.muted }))
                .child(name_entity.clone())
                .when(has_text, |d| d.child(clear_btn))
                .child(v_divider())
                .child(
                    row()
                        .w(px(92.))
                        .h_full()
                        .flex_none()
                        .gap_1()
                        .child(
                            div()
                                .flex_none()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(if tag_focused { p.accent } else { p.muted }))
                                .child("#"),
                        )
                        .child(tag_entity.clone()),
                )
                .when(!current_name.is_empty(), |d| d.child(pin_btn))
                .child(search_btn)
                .into_any_element()
        };

        let mut root = column()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .child(heading(self.t(PlayerHeading)))
                    .child(
                        row()
                            .gap_2()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(dot(
                                if active_proxy.is_some() {
                                    p.accent
                                } else {
                                    p.muted
                                },
                                6.,
                            ))
                            .child(if let Some(url) = active_proxy.as_deref() {
                                format!("{} · {}", self.t(ProxyConnected), client::host_of(url))
                            } else {
                                self.t(ProxyNotSet).to_owned()
                            }),
                    ),
            )
            .child(search_capsule);

        let has_profile = self.player.as_ref().is_some_and(|s| s.profile.is_some());
        if has_profile && !favorites.is_empty() {
            let mut bar = row().flex_wrap().gap_1().child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .mr_1()
                    .child(self.t(FavoritesHeading)),
            );
            for (idx, fav) in favorites.iter().enumerate() {
                bar = bar.child(self.favorite_chip(idx, fav, cx));
            }
            root = root.child(bar);
        } else if !recent.is_empty() {
            let mut chips = row().flex_wrap().gap_1().child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.muted))
                    .child(self.t(RecentSearches)),
            );
            for (idx, (r_plat, r_name, r_tag)) in recent.into_iter().enumerate() {
                let name_for_chip = r_name.clone();
                let tag_for_chip = r_tag.clone();
                chips = chips.child(
                    row()
                        .id(("recent", idx))
                        .tab_index(0)
                        .role(gpui::Role::Button)
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(p.surface))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_xs()
                        .text_color(rgb(p.text))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)))
                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if let Some(s) = this.player.as_mut() {
                                s.platform = r_plat;
                                s.server_menu = false;
                            }
                            if let Some((n_ent, t_ent)) = this.player_inputs.clone() {
                                n_ent
                                    .update(cx, |ti, cx| ti.set_text(name_for_chip.clone(), w, cx));
                                t_ent.update(cx, |ti, cx| ti.set_text(tag_for_chip.clone(), w, cx));
                            }
                            this.trigger_player_search(false, w, cx);
                        }))
                        .child(format!("{} · {r_name}#{r_tag}", r_plat.label())),
                );
            }
            root = root.child(chips);
        } else if !compact {
            let item = |key: &'static str, desc: &'static str| {
                row().gap_1().child(kbd(key, p)).child(desc)
            };
            root = root.child(
                row()
                    .gap_4()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(item("/", self.t(KbdFocus)))
                    .child(item("#", self.t(KbdTag)))
                    .child(item("↵", self.t(KbdSearch)))
                    .child(item("Esc", self.t(KbdClear))),
            );
        }

        let Some(state) = self.player.as_ref() else {
            return root;
        };

        if state.server_menu {
            let groups: [(&'static str, &[Platform]); 3] = [
                (self.t(RegionEuropeMe), &Platform::EUROPE_ME),
                (self.t(RegionAmericas), &Platform::AMERICAS),
                (self.t(RegionAsiaSea), &Platform::ASIA_SEA),
            ];
            let mut menu = column()
                .p_3()
                .gap_3()
                .rounded_lg()
                .bg(rgb(p.elevated))
                .border_1()
                .border_color(rgb(p.border))
                .shadow_md();
            for (group_title, items) in groups {
                let mut grid = div().flex().flex_wrap().gap_1();
                for &plat in items {
                    let active = plat == platform;
                    grid = grid.child(
                        row()
                            .id(("srv", plat as usize))
                            .tab_index(0)
                            .role(gpui::Role::Button)
                            .aria_selected(active)
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .gap_2()
                            .bg(rgb(if active { p.accent_soft } else { p.surface }))
                            .border_1()
                            .border_color(rgb(if active { p.accent } else { p.border }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                if let Some(s) = this.player.as_mut() {
                                    s.platform = plat;
                                    s.server_menu = false;
                                }
                                this.settings.default_platform = plat;
                                if this.persist {
                                    cache::save_settings(&this.settings);
                                }
                                if let Some((n_ent, _)) = &this.player_inputs {
                                    let fh = n_ent.read(cx).focus_handle().clone();
                                    w.focus(&fh, cx);
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if active { p.accent } else { p.text }))
                                    .child(plat.label()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(plat.full_name()),
                            ),
                    );
                }
                menu = menu.child(
                    column()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(group_title),
                        )
                        .child(grid),
                );
            }
            root = root.child(menu);
        }

        if let LoadPhase::Error(err) = &state.phase {
            let msg = match err {
                LoadError::InvalidRiotId => self.t(InvalidRiotId).to_owned(),
                LoadError::NotConfigured => self.t(ErrNotConfigured).to_owned(),
                LoadError::NotFound => self.t(ErrNotFound).to_owned(),
                LoadError::RateLimited => self.t(ErrRateLimited).to_owned(),
                LoadError::InvalidKey => self.t(ErrInvalidKey).to_owned(),
                LoadError::Network(detail) => format!("{} ({detail})", self.t(ErrNetwork)),
            };
            root = root.child(
                div()
                    .id("player-error")
                    .role(gpui::Role::Alert)
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(p.red_soft))
                    .border_1()
                    .border_color(rgb(p.red_border))
                    .text_sm()
                    .text_color(rgb(p.red))
                    .child(msg),
            );
        }

        if state.phase == LoadPhase::LoadingProfile {
            return root.child(
                div()
                    .p_6()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .text_color(rgb(p.muted))
                    .child(self.t(LoadingProfile)),
            );
        }

        let Some(profile) = state.profile.as_ref() else {
            if !favorites.is_empty() {
                root = root.child(self.favorites_grid(&favorites, compact, cx));
                if active_proxy.is_none() {
                    root = root.child(
                        row()
                            .p_3()
                            .justify_between()
                            .rounded_lg()
                            .bg(rgb(p.surface))
                            .border_1()
                            .border_color(rgb(p.border))
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(self.t(ProxyMissingHint)),
                            )
                            .child(
                                self.button(
                                    "open-proxy-settings",
                                    crate::model::Action::Settings,
                                    cx,
                                )
                                .flex_none()
                                .text_xs()
                                .child(self.t(ConfigureProxyBtn)),
                            ),
                    );
                }
                return root;
            }
            return root.child(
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
                            .child(self.t(PlayerEmptyHint)),
                    )
                    .child(div().text_sm().text_color(rgb(p.muted)).child(
                        if active_proxy.is_some() {
                            self.t(PlayerEmptySub)
                        } else {
                            self.t(ProxyMissingHint)
                        },
                    ))
                    .when(active_proxy.is_none(), |d| {
                        d.child(
                            self.button("open-proxy-settings", crate::model::Action::Settings, cx)
                                .mt_1()
                                .px_4()
                                .py_2()
                                .text_sm()
                                .child(self.t(ConfigureProxyBtn)),
                        )
                    }),
            );
        };

        root = root.child(self.player_profile_card(profile, state, compact, cx));
        let champs = state.champ_summaries();
        let roles = state.role_counts();
        let max_role = roles.iter().copied().max().unwrap_or(1).max(1);

        let mut pool_panel = column()
            .when(!compact, |d| d.w(px(290.)).flex_none())
            .gap_3()
            .child(
                column()
                    .p_3()
                    .gap_2()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .child(self.t(ChampionPool)),
                    )
                    .children(champs.into_iter().map(|c| {
                        let wr = (c.wins * 100).checked_div(c.games).unwrap_or(0);
                        let icon = if let Some(idx) = c.champ_idx {
                            self.portrait(idx, 32., cx)
                        } else {
                            div()
                                .size(px(32.))
                                .flex_none()
                                .rounded_lg()
                                .bg(rgb(p.border))
                        };
                        row()
                            .justify_between()
                            .gap_2()
                            .child(
                                row().min_w_0().gap_2().child(icon).child(
                                    column()
                                        .gap_0()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_ellipsis()
                                                .child(c.name),
                                        )
                                        .child(div().text_xs().text_color(rgb(p.muted)).child(
                                            format!(
                                                "{:.1}/{:.1}/{:.1} · {:.1} CS/m",
                                                c.avg_k, c.avg_d, c.avg_a, c.avg_csm
                                            ),
                                        )),
                                ),
                            )
                            .child(
                                column()
                                    .gap_0()
                                    .flex_none()
                                    .items_end()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(if wr >= 50 { p.blue } else { p.red }))
                                            .child(format!("{wr}%")),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(p.muted))
                                            .child(format!("{}W {}L", c.wins, c.losses)),
                                    ),
                            )
                    })),
            )
            .child(
                column()
                    .p_3()
                    .gap_2()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(p.text))
                            .child(self.t(RoleSplit)),
                    )
                    .child(row().gap_2().items_end().h(px(64.)).children(
                        ROLES.iter().enumerate().map(|(i, &role)| {
                            let count = roles[i];
                            let frac = (count as f32 / max_role as f32).max(0.08);
                            column()
                                .flex_1()
                                .items_center()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child(format!("{count}")),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(28. * frac))
                                        .rounded_sm()
                                        .bg(rgb(if count > 0 { p.accent } else { p.border })),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .text_ellipsis()
                                        .child(self.role(role)),
                                )
                        }),
                    )),
            );

        let remaining = state.remaining_match_ids().len();
        let mut matches_col = column().flex_1().min_w_0().gap_2().child(
            row()
                .justify_between()
                .child(
                    row()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .child(self.t(RecentMatches)),
                        )
                        .when(!compact && !state.matches.is_empty(), |d| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(self.t(MatchDetailsHint)),
                            )
                        }),
                )
                .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                    "{} / {} {}",
                    state.matches.len(),
                    profile.match_ids.len(),
                    self.t(GamesShort)
                ))),
        );
        for (idx, m) in state.matches.iter().enumerate() {
            let expanded = state.expanded_match.as_deref() == Some(m.id.as_str());
            matches_col =
                matches_col.child(self.match_card(idx, m, profile.platform, expanded, compact, cx));
        }
        if state.loading_matches {
            matches_col = matches_col.child(
                div()
                    .py_2()
                    .text_center()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.t(LoadingMatches)),
            );
        } else if remaining > 0 {
            let batch = remaining.min(MATCH_BATCH_SIZE);
            matches_col = matches_col.child(
                row()
                    .id("player-load-more")
                    .tab_index(0)
                    .role(gpui::Role::Button)
                    .w_full()
                    .h_10()
                    .justify_center()
                    .rounded_lg()
                    .bg(rgb(p.surface))
                    .border_1()
                    .border_color(rgb(p.border))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.surface_hover)))
                    .focus_visible(move |s| s.border_color(rgb(p.accent)))
                    .on_click(cx.listener(|this, _, _, cx| this.trigger_load_more_matches(cx)))
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                        if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            this.trigger_load_more_matches(cx);
                            cx.stop_propagation();
                        }
                    }))
                    .child(format!(
                        "{} ({batch} · {remaining} {})",
                        self.t(LoadMore),
                        self.t(Remaining)
                    )),
            );
        }

        if compact {
            pool_panel = pool_panel.w_full();
            root.child(matches_col).child(pool_panel)
        } else {
            root.child(
                row()
                    .items_start()
                    .gap_4()
                    .child(pool_panel)
                    .child(matches_col),
            )
        }
    }

    fn player_profile_card(
        &self,
        profile: &PlayerProfile,
        state: &PlayerState,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette();
        let is_fav = state.is_favorite(profile.platform, &profile.game_name, &profile.tag_line);
        let fav_platform = profile.platform;
        let fav_name = profile.game_name.clone();
        let fav_tag = profile.tag_line.clone();
        let fav_solo = profile.solo.clone();
        let profile_key = format!("{}#{}", profile.game_name, profile.tag_line);
        let is_my_pool = self.settings.my_profile.as_deref() == Some(profile_key.as_str())
            && !self.settings.my_pool.is_empty();
        let pool_keys: Vec<u16> = state
            .champ_summaries()
            .into_iter()
            .filter_map(|c| c.champ_idx.map(|i| CHAMPIONS[i].key))
            .take(cache::MAX_MY_POOL)
            .collect();
        let can_set_pool = !pool_keys.is_empty() || is_my_pool;
        let make_meta = || {
            let fav_name_c = fav_name.clone();
            let fav_tag_c = fav_tag.clone();
            let fav_solo_c = fav_solo.clone();
            let profile_key_c = profile_key.clone();
            let pool_keys_c = pool_keys.clone();
            row()
                .gap_2()
                .flex_none()
                .when(state.cached_hits > 0, |d| {
                    d.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(p.elevated))
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(format!("{} {}", state.cached_hits, self.t(CachedTag))),
                    )
                })
                .when(can_set_pool, |d| {
                    d.child(
                        row()
                            .id("player-set-pool")
                            .tab_index(0)
                            .role(gpui::Role::Button)
                            .aria_selected(is_my_pool)
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(if is_my_pool {
                                p.accent_soft
                            } else {
                                p.elevated
                            }))
                            .border_1()
                            .border_color(rgb(if is_my_pool { p.accent } else { p.border }))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if is_my_pool { p.accent } else { p.text }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.surface_hover)))
                            .focus_visible(move |s| s.border_color(rgb(p.accent)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if is_my_pool {
                                    this.settings.my_pool.clear();
                                    this.settings.my_profile = None;
                                    this.board.set_my_pool_keys(&[]);
                                } else {
                                    this.settings.my_pool = pool_keys_c.clone();
                                    this.settings.my_profile = Some(profile_key_c.clone());
                                    this.board.set_my_pool_keys(&pool_keys_c);
                                }
                                if this.persist {
                                    cache::save_settings(&this.settings);
                                }
                                cx.notify();
                            }))
                            .child(self.t(if is_my_pool {
                                MyPoolActive
                            } else {
                                UseAsMyPool
                            })),
                    )
                })
                .child(
                    row()
                        .id("player-favorite")
                        .tab_index(0)
                        .role(gpui::Role::Button)
                        .aria_selected(is_fav)
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(if is_fav { p.accent_soft } else { p.elevated }))
                        .border_1()
                        .border_color(rgb(if is_fav { p.accent } else { p.border }))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(if is_fav { p.accent } else { p.text }))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)))
                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(s) = this.player.as_mut() {
                                s.toggle_favorite(
                                    fav_platform,
                                    &fav_name_c,
                                    &fav_tag_c,
                                    fav_solo_c.as_ref(),
                                );
                            }
                            cx.notify();
                        }))
                        .child(if is_fav { "★" } else { "☆" })
                        .child(self.t(if is_fav { FavoritedBtn } else { FavoriteBtn })),
                )
                .when(state.refreshing, |d| {
                    d.child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(p.accent_soft))
                            .border_1()
                            .border_color(rgb(p.accent_border))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.accent))
                            .child(self.t(UpdatingTag)),
                    )
                })
                .child(
                    row()
                        .id("player-refresh")
                        .tab_index(0)
                        .role(gpui::Role::Button)
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(p.elevated))
                        .border_1()
                        .border_color(rgb(p.border))
                        .text_xs()
                        .text_color(rgb(p.text))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.surface_hover)))
                        .focus_visible(move |s| s.border_color(rgb(p.accent)))
                        .on_click(
                            cx.listener(|this, _, w, cx| this.trigger_player_search(true, w, cx)),
                        )
                        .child(self.t(RefreshBtn)),
                )
        };

        let form = state.recent_form();
        let initials = player_initials(&profile.game_name);
        let avatar_box = div()
            .relative()
            .size(px(56.))
            .flex_none()
            .child(
                if let Some(icon) = self.profile_icons.get(&profile.profile_icon_id) {
                    div()
                        .size(px(56.))
                        .flex_none()
                        .rounded_lg()
                        .overflow_hidden()
                        .border_1()
                        .border_color(rgb(p.border))
                        .child(img(icon.clone()).size_full())
                } else {
                    div()
                        .size(px(56.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_lg()
                        .bg(rgb(p.accent_soft))
                        .border_1()
                        .border_color(rgb(p.accent_border))
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(p.accent))
                        .child(initials)
                },
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-4.))
                    .right(px(-4.))
                    .px(px(5.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .bg(rgb(p.accent_fill))
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.accent_text))
                    .child(format!("{} {}", self.t(LevelShort), profile.summoner_level)),
            );

        let header = row()
            .justify_between()
            .child(
                row().gap_4().child(avatar_box).child(
                    column()
                        .gap_1()
                        .child(
                            row()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xl()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(p.text))
                                        .child(profile.game_name.clone()),
                                )
                                .child(
                                    div()
                                        .text_base()
                                        .text_color(rgb(p.muted))
                                        .child(format!("#{}", profile.tag_line)),
                                )
                                .child(
                                    div()
                                        .px(px(6.))
                                        .py(px(1.))
                                        .rounded(px(4.))
                                        .bg(rgb(p.surface))
                                        .border_1()
                                        .border_color(rgb(p.border))
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(p.muted))
                                        .child(profile.platform.label()),
                                ),
                        )
                        .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                            "{} · {}",
                            profile.platform.full_name(),
                            profile.regional.to_uppercase()
                        ))),
                ),
            )
            .when(!compact, |d| d.child(make_meta()));

        let form_strip = form.map(|f| {
            let total = f.wins + f.losses;
            let wr = (f.wins * 100).checked_div(total).unwrap_or(0);
            let kda_val = if f.avg_d < 0.01 {
                f.avg_k + f.avg_a
            } else {
                (f.avg_k + f.avg_a) / f.avg_d
            };
            let dots = row().gap(px(4.)).children(f.outcomes.iter().map(|out| {
                let c = match out {
                    Some(true) => p.blue,
                    Some(false) => p.red,
                    None => p.muted,
                };
                div().w(px(10.)).h(px(6.)).rounded_full().bg(rgb(c))
            }));
            row()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .child(
                    row()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(p.muted))
                                .child(self.t(RecentFormHeading)),
                        )
                        .child(dots)
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(p.text))
                                .child(format!("{}W {}L ({wr}%)", f.wins, f.losses)),
                        ),
                )
                .child(
                    row()
                        .gap_3()
                        .child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                            "{:.1}/{:.1}/{:.1} ({:.2} KDA)",
                            f.avg_k, f.avg_d, f.avg_a, kda_val
                        )))
                        .when(!compact, |d| {
                            d.child(div().text_xs().text_color(rgb(p.muted)).child(format!(
                                "{:.1} CS/m · {:.0}% DMG",
                                f.avg_csm, f.avg_dmg_share
                            )))
                        })
                        .when(f.top_dmg_count > 0, |d| {
                            d.child(
                                div()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(rgb(p.brand_spark))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.brand_spark))
                                    .child(format!("{} ×{}", self.t(TopDmgBadge), f.top_dmg_count)),
                            )
                        }),
                )
        });

        let ranks = if compact {
            column()
                .w_full()
                .gap_2()
                .child(self.rank_card(self.t(RankedSolo), profile.solo.as_ref(), p.accent, true))
                .child(self.rank_card(self.t(RankedFlex), profile.flex.as_ref(), p.blue, true))
        } else {
            row()
                .gap_3()
                .child(self.rank_card(self.t(RankedSolo), profile.solo.as_ref(), p.accent, false))
                .child(self.rank_card(self.t(RankedFlex), profile.flex.as_ref(), p.blue, false))
        };

        let mut card = column()
            .p_4()
            .gap_3()
            .rounded_lg()
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.border))
            .child(header);
        if compact {
            card = card.child(make_meta());
        }
        if let Some(strip) = form_strip {
            card = card.child(strip);
        }
        card.child(ranks)
    }

    #[cfg(feature = "preview")]
    pub fn load_synthetic_player_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::player::RankEntry;
        let state = self
            .player
            .get_or_insert_with(|| PlayerState::new(Platform::Euw1, false));
        let participants = vec![
            MatchParticipant {
                team_id: 100,
                win: true,
                game_name: "Northwind".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 86, // Garen
                champion_name: "Garen".to_owned(),
                champ_level: 17,
                position: "TOP".to_owned(),
                kills: 4,
                deaths: 2,
                assists: 7,
                cs: 228,
                vision: 19,
                damage: 21400,
                damage_taken: 34200,
                gold: 13800,
                is_me: false,
            },
            MatchParticipant {
                team_id: 100,
                win: true,
                game_name: "Kestrel".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 254, // Vi
                champion_name: "Vi".to_owned(),
                champ_level: 15,
                position: "JUNGLE".to_owned(),
                kills: 6,
                deaths: 3,
                assists: 12,
                cs: 184,
                vision: 38,
                damage: 18900,
                damage_taken: 27400,
                gold: 13100,
                is_me: false,
            },
            MatchParticipant {
                team_id: 100,
                win: true,
                game_name: "Solstice".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 103, // Ahri
                champion_name: "Ahri".to_owned(),
                champ_level: 16,
                position: "MIDDLE".to_owned(),
                kills: 7,
                deaths: 2,
                assists: 9,
                cs: 242,
                vision: 28,
                damage: 27600,
                damage_taken: 14800,
                gold: 14900,
                is_me: false,
            },
            MatchParticipant {
                team_id: 100,
                win: true,
                game_name: "Nikzad".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 145, // Kai'Sa
                champion_name: "Kai'Sa".to_owned(),
                champ_level: 17,
                position: "BOTTOM".to_owned(),
                kills: 11,
                deaths: 2,
                assists: 8,
                cs: 276,
                vision: 26,
                damage: 36800,
                damage_taken: 15100,
                gold: 17400,
                is_me: true,
            },
            MatchParticipant {
                team_id: 100,
                win: true,
                game_name: "Linden".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 117, // Lulu
                champion_name: "Lulu".to_owned(),
                champ_level: 14,
                position: "UTILITY".to_owned(),
                kills: 1,
                deaths: 3,
                assists: 21,
                cs: 34,
                vision: 64,
                damage: 8200,
                damage_taken: 11900,
                gold: 9600,
                is_me: false,
            },
            MatchParticipant {
                team_id: 200,
                win: false,
                game_name: "Ironbark".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 516, // Ornn
                champion_name: "Ornn".to_owned(),
                champ_level: 16,
                position: "TOP".to_owned(),
                kills: 2,
                deaths: 5,
                assists: 6,
                cs: 205,
                vision: 22,
                damage: 16400,
                damage_taken: 39800,
                gold: 11800,
                is_me: false,
            },
            MatchParticipant {
                team_id: 200,
                win: false,
                game_name: "Driftwood".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 64, // Lee Sin
                champion_name: "Lee Sin".to_owned(),
                champ_level: 14,
                position: "JUNGLE".to_owned(),
                kills: 4,
                deaths: 6,
                assists: 5,
                cs: 168,
                vision: 31,
                damage: 14200,
                damage_taken: 26300,
                gold: 10900,
                is_me: false,
            },
            MatchParticipant {
                team_id: 200,
                win: false,
                game_name: "Clockwork".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 61, // Orianna
                champion_name: "Orianna".to_owned(),
                champ_level: 16,
                position: "MIDDLE".to_owned(),
                kills: 3,
                deaths: 5,
                assists: 7,
                cs: 239,
                vision: 25,
                damage: 28900,
                damage_taken: 16200,
                gold: 12700,
                is_me: false,
            },
            MatchParticipant {
                team_id: 200,
                win: false,
                game_name: "Sniper".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 51, // Caitlyn
                champion_name: "Caitlyn".to_owned(),
                champ_level: 15,
                position: "BOTTOM".to_owned(),
                kills: 3,
                deaths: 7,
                assists: 4,
                cs: 248,
                vision: 18,
                damage: 23100,
                damage_taken: 15400,
                gold: 12200,
                is_me: false,
            },
            MatchParticipant {
                team_id: 200,
                win: false,
                game_name: "Charmer".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 497, // Rakan
                champion_name: "Rakan".to_owned(),
                champ_level: 13,
                position: "UTILITY".to_owned(),
                kills: 0,
                deaths: 6,
                assists: 9,
                cs: 29,
                vision: 52,
                damage: 6400,
                damage_taken: 19300,
                gold: 8100,
                is_me: false,
            },
        ];
        state.profile = Some(PlayerProfile {
            platform: Platform::Euw1,
            regional: "europe".to_owned(),
            puuid: "synthetic-preview-only".to_owned(),
            game_name: "Nikzad".to_owned(),
            tag_line: "EUW".to_owned(),
            summoner_level: 284,
            profile_icon_id: 29,
            solo: Some(RankEntry {
                tier: "DIAMOND".to_owned(),
                rank: "III".to_owned(),
                lp: 68,
                wins: 74,
                losses: 59,
            }),
            flex: Some(RankEntry {
                tier: "EMERALD".to_owned(),
                rank: "I".to_owned(),
                lp: 42,
                wins: 22,
                losses: 15,
            }),
            match_ids: vec![
                "EUW1_90001".to_owned(),
                "EUW1_90002".to_owned(),
                "EUW1_90003".to_owned(),
                "EUW1_90004".to_owned(),
                "EUW1_90005".to_owned(),
            ],
        });
        state.matches = vec![
            MatchSummary {
                id: "EUW1_90001".to_owned(),
                queue_id: 420,
                game_end_ms: 0,
                duration_secs: 1924,
                win: true,
                remake: false,
                champion_id: 145,
                champion_name: "Kai'Sa".to_owned(),
                position: "BOTTOM".to_owned(),
                kills: 11,
                deaths: 2,
                assists: 8,
                cs: 276,
                vision: 26,
                damage_dealt: 36800,
                max_damage: 36800,
                damage_share: 33,
                kill_participation: 66,
                gold_earned: 17400,
                blue_objectives: TeamObjectives {
                    kills: 29,
                    gold: 68800,
                    towers: 9,
                    dragons: 3,
                    barons: 1,
                },
                red_objectives: TeamObjectives {
                    kills: 12,
                    gold: 55700,
                    towers: 3,
                    dragons: 1,
                    barons: 0,
                },
                participants,
            },
            MatchSummary {
                id: "EUW1_90002".to_owned(),
                queue_id: 420,
                game_end_ms: 0,
                duration_secs: 1710,
                win: false,
                remake: false,
                champion_id: 202,
                champion_name: "Jhin".to_owned(),
                position: "BOTTOM".to_owned(),
                kills: 6,
                deaths: 5,
                assists: 7,
                cs: 221,
                vision: 21,
                damage_dealt: 24100,
                max_damage: 29400,
                damage_share: 27,
                kill_participation: 59,
                gold_earned: 13200,
                blue_objectives: TeamObjectives::default(),
                red_objectives: TeamObjectives::default(),
                participants: Vec::new(),
            },
            MatchSummary {
                id: "EUW1_90003".to_owned(),
                queue_id: 420,
                game_end_ms: 0,
                duration_secs: 1625,
                win: true,
                remake: false,
                champion_id: 145,
                champion_name: "Kai'Sa".to_owned(),
                position: "BOTTOM".to_owned(),
                kills: 8,
                deaths: 1,
                assists: 6,
                cs: 238,
                vision: 24,
                damage_dealt: 29800,
                max_damage: 29800,
                damage_share: 31,
                kill_participation: 64,
                gold_earned: 15600,
                blue_objectives: TeamObjectives::default(),
                red_objectives: TeamObjectives::default(),
                participants: Vec::new(),
            },
        ];
        state.expanded_match = Some("EUW1_90001".to_owned());
        state.phase = LoadPhase::Ready;
        let (n_ent, t_ent) = self.ensure_player_inputs(window, cx);
        n_ent.update(cx, |ti, cx| ti.set_text("Nikzad".to_owned(), window, cx));
        t_ent.update(cx, |ti, cx| ti.set_text("EUW".to_owned(), window, cx));
        cx.notify();
    }
}
