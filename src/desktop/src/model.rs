use draft_core::{
    ANTI_DIVE, AOE_WOMBO, BLIND_SAFE, BanSuggestion, Bans, BuildVariant, CHAMPIONS, Champion,
    CompArchetype, CompDelta, CoreBuildSample, DamageKind, Draft, DraftFilter, DraftOutlook,
    DraftPick, DraftRisk, ENCHANTER, HYPERCARRY, KNOCKUP, MatchBuild, NO_BANS, POKE, Role,
    SPLIT_PUSH, Sample, TANK_SHRED, TeamProfile, WinPlan, champion_profile, item_info, rune_info,
    rune_tree_info,
};

fn normalize_query(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn champion_keywords(id: usize, c: &Champion) -> Vec<&'static str> {
    let mut kws = Vec::new();
    for tag in c.tags {
        match *tag {
            "Fighter" => kws.extend(["fighter", "bruiser"]),
            "Mage" => kws.extend(["mage", "ap"]),
            "Marksman" => kws.extend(["marksman", "adc"]),
            "Tank" => kws.push("tank"),
            "Support" => kws.extend(["support", "sup"]),
            "Assassin" => kws.push("assassin"),
            _ => (),
        }
    }
    const ROLE_KWS: [&[&str]; 5] = [
        &["top"],
        &["jungle", "jg"],
        &["mid", "middle"],
        &["bot", "bottom", "adc"],
        &["support", "sup"],
    ];
    for (idx, role_kws) in ROLE_KWS.iter().enumerate() {
        if c.rates[idx] > 0 {
            kws.extend(role_kws.iter().copied());
        }
    }
    let prof = champion_profile(id);
    if prof.engage >= 2 {
        kws.push("engage");
    }
    if prof.peel >= 2 {
        kws.push("peel");
    }
    if prof.frontline >= 2 {
        kws.push("frontline");
    }
    if prof.waveclear >= 3 {
        kws.push("waveclear");
    }
    if prof.damage_kind() == DamageKind::Hybrid {
        kws.push("hybrid");
    }
    if prof.tags.has(ANTI_DIVE) {
        kws.extend(["antidive", "disengage"]);
    }
    if prof.tags.has(TANK_SHRED) {
        kws.extend(["antitank", "shred"]);
    }
    if prof.tags.has(KNOCKUP) {
        kws.push("knockup");
    }
    if prof.tags.has(POKE) {
        kws.push("poke");
    }
    if prof.tags.has(BLIND_SAFE) {
        kws.push("blind");
    }
    if prof.tags.has(ENCHANTER) {
        kws.push("enchanter");
    }
    if prof.tags.has(HYPERCARRY) {
        kws.push("hypercarry");
    }
    if prof.tags.has(AOE_WOMBO) {
        kws.push("wombo");
    }
    if prof.tags.has(SPLIT_PUSH) {
        kws.push("split");
    }
    kws
}

pub fn filter_champions(query: &str) -> Vec<usize> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(normalize_query)
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.is_empty() {
        return (0..CHAMPIONS.len()).collect();
    }
    let full = normalize_query(query);
    let mut matched = Vec::new();
    for (id, c) in CHAMPIONS.iter().enumerate() {
        let en = normalize_query(c.en);
        let mut worst_tier = 0u8;
        let mut all_match = true;
        let mut kws: Option<Vec<&'static str>> = None;
        for tok in &tokens {
            let tier = if en.starts_with(tok) {
                0
            } else if en.contains(tok) {
                1
            } else if tok.chars().count() >= 2 {
                let list = kws.get_or_insert_with(|| champion_keywords(id, c));
                if list.iter().any(|kw| kw.starts_with(tok)) {
                    2
                } else {
                    all_match = false;
                    break;
                }
            } else {
                all_match = false;
                break;
            };
            worst_tier = worst_tier.max(tier);
        }
        if !all_match {
            continue;
        }
        let rank = if en.starts_with(&full) { 0 } else { worst_tier };
        matched.push((rank, id));
    }
    matched.sort_unstable();
    matched.into_iter().map(|(_, id)| id).collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditTarget {
    Pick(usize),
    Ban(usize),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DraftRightTab {
    #[default]
    Picks,
    Build,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open(usize),
    OpenBan(usize),
    Pick(Option<usize>),
    Cancel,
    Clear,
    ClearBans,
    Reset,
    Side,
    SetTheme(ThemeMode),
    SetFilter(DraftFilter),
    SetRightTab(DraftRightTab),
    InspectBuild(usize),
    SetBuildRole(Role),
    SetBuildVariant(BuildVariant),
    ToggleAltSpells,
    ToggleCompare(usize),
    ClearCompare,
    Settings,
    Expand(usize),
    Resize,
    Select(Role),
    Undo,
    Accept(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainVerdict {
    Great,
    Good,
    Risky,
    Avoid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainAvailability {
    Available,
    LockedByYou,
    Taken,
    Banned,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainEval {
    pub id: usize,
    pub availability: MainAvailability,
    pub verdict: Option<MainVerdict>,
    pub pick: Option<DraftPick>,
    pub delta: Option<CompDelta>,
}

pub fn classify_main_verdict(pick: &DraftPick) -> MainVerdict {
    let has_severe_risk = pick.risks.iter().any(|r| {
        matches!(
            r,
            DraftRisk::CounteredInLane(_)
                | DraftRisk::CounteredByBotPartner(_)
                | DraftRisk::BreaksTeamComp
        )
    });
    if pick.fit_score >= 70 && !has_severe_risk {
        MainVerdict::Great
    } else if (pick.fit_score >= 60 && !has_severe_risk)
        || (pick.fit_score >= 72 && has_severe_risk)
    {
        MainVerdict::Good
    } else if pick.fit_score < 50 || (has_severe_risk && pick.fit_score < 60) {
        MainVerdict::Avoid
    } else {
        MainVerdict::Risky
    }
}

pub struct Board {
    pub role: Role,
    pub sample: Option<Sample>,
    pub core_sample: Option<CoreBuildSample>,
    pub draft: Draft,
    pub bans: [Option<usize>; 10],
    pub filter: DraftFilter,
    pub right_tab: DraftRightTab,
    pub build_champ: Option<usize>,
    pub build_role_override: Option<Role>,
    pub build_variant: BuildVariant,
    pub use_alt_spells: bool,
    pub active_build: Option<MatchBuild>,
    pub my_pool: Vec<usize>,
    pub mains_by_role: [Vec<usize>; 5],
    pub main_evals: Vec<MainEval>,
    pub compare_ids: Vec<usize>,
    pub blue: bool,
    pub theme: ThemeMode,
    pub settings: bool,
    pub choices: Vec<DraftPick>,
    pub ban_ideas: Vec<BanSuggestion>,
    pub win_plan: Option<WinPlan>,
    pub outlook: Option<DraftOutlook>,
    pub blue_profile: TeamProfile,
    pub red_profile: TeamProfile,
    pub editing: Option<EditTarget>,
    pub expanded: Option<usize>,
    pub rejected: bool,
    pub lcu_hover: Option<usize>,
    pub hover_eval: Option<(usize, DraftPick, CompDelta)>,
    pub lcu_turn: Option<bool>,
    history: std::collections::VecDeque<(Draft, [Option<usize>; 10])>,
}

impl Board {
    #[cfg(test)]
    pub fn new(theme: ThemeMode, sample: Option<Sample>) -> Self {
        Self::with_core_sample(theme, sample, None)
    }
    pub fn with_core_sample(
        theme: ThemeMode,
        sample: Option<Sample>,
        core_sample: Option<CoreBuildSample>,
    ) -> Self {
        let draft = Draft::example();
        let bans = [None; 10];
        let filter = DraftFilter::BestFit;
        let role = Role::Bottom;
        let choices = draft.suggest(true, role, &NO_BANS, sample.as_ref(), filter, 5);
        let ban_ideas = draft.suggest_bans(true, &NO_BANS, 5);
        let win_plan = draft.win_condition(true);
        let outlook = draft.draft_outlook(true, &NO_BANS);
        let blue_profile = draft.analyze_team(true);
        let red_profile = draft.analyze_team(false);
        let default_build_id =
            draft.picks()[role.slot(true)].or_else(|| choices.first().map(|c| c.id));
        let active_build =
            default_build_id.map(|id| draft.recommend_build(true, role, id, core_sample.as_ref()));
        Self {
            draft,
            bans,
            filter,
            right_tab: DraftRightTab::Picks,
            build_champ: None,
            build_role_override: None,
            build_variant: BuildVariant::Primary,
            use_alt_spells: false,
            active_build,
            my_pool: Vec::new(),
            mains_by_role: Default::default(),
            main_evals: Vec::new(),
            compare_ids: Vec::new(),
            role,
            sample,
            core_sample,
            blue: true,
            theme,
            settings: false,
            choices,
            ban_ideas,
            win_plan,
            outlook,
            blue_profile,
            red_profile,
            editing: None,
            expanded: Some(0),
            rejected: false,
            lcu_hover: None,
            hover_eval: None,
            lcu_turn: None,
            history: Default::default(),
        }
    }
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }
    pub fn has_bans(&self) -> bool {
        self.bans.iter().any(Option::is_some)
    }
    pub fn is_banned(&self, id: usize) -> bool {
        self.bans.contains(&Some(id))
    }
    pub fn ban_mask(&self) -> Bans {
        let mut mask = NO_BANS;
        for id in self.bans.iter().copied().flatten() {
            if id < mask.len() {
                mask[id] = true;
            }
        }
        mask
    }
    pub fn target(&self) -> usize {
        self.role.slot(self.blue)
    }
    pub fn preview_choice(&self, champ_id: usize) -> CompDelta {
        self.draft.preview_pick(self.blue, self.role, champ_id)
    }
    pub fn copy_summary_text(&self) -> String {
        let fmt_team = |start: usize| {
            const ROLE_NAMES: [&str; 5] = ["Top", "JG", "Mid", "Bot", "Sup"];
            (0..5)
                .map(|i| {
                    let name = self.draft.picks()[start + i]
                        .map(|id| CHAMPIONS[id].en)
                        .unwrap_or("—");
                    format!("{}: {}", ROLE_NAMES[i], name)
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let fmt_bans = |start: usize| {
            let list: Vec<&str> = self.bans[start..start + 5]
                .iter()
                .copied()
                .flatten()
                .map(|id| CHAMPIONS[id].en)
                .collect();
            if list.is_empty() {
                "None".to_owned()
            } else {
                list.join(", ")
            }
        };
        let arch = |a: CompArchetype| match a {
            CompArchetype::HardEngage => "Hard engage",
            CompArchetype::FrontToBack => "Front-to-back",
            CompArchetype::Pick => "Pick comp",
            CompArchetype::PokeSiege => "Poke & siege",
            CompArchetype::SplitPush => "Split push",
            CompArchetype::ProtectCarry => "Protect carry",
            CompArchetype::Balanced => "Balanced",
        };
        let top_picks: Vec<String> = self
            .choices
            .iter()
            .take(3)
            .map(|c| format!("{} ({})", CHAMPIONS[c.id].en, c.fit_score))
            .collect();
        format!(
            "Chercio Draft Summary (16.24.1)\nBlue ({} · AD {}% / AP {}%): {}\nBlue Bans: {}\nRed ({} · AD {}% / AP {}%): {}\nRed Bans: {}\nTop Suggested: {}",
            arch(self.blue_profile.archetype),
            self.blue_profile.ad_pct,
            self.blue_profile.ap_pct,
            fmt_team(0),
            fmt_bans(0),
            arch(self.red_profile.archetype),
            self.red_profile.ad_pct,
            self.red_profile.ap_pct,
            fmt_team(5),
            fmt_bans(5),
            top_picks.join(" · ")
        )
    }
    pub fn set_core_sample(&mut self, sample: CoreBuildSample) {
        self.core_sample = Some(sample);
        self.recompute_build();
    }
    pub fn set_my_pool_keys(&mut self, keys: &[u16]) {
        let mut pool = Vec::new();
        for &key in keys {
            if let Some(id) = draft_core::index(key)
                && !pool.contains(&id)
            {
                pool.push(id);
            }
        }
        self.my_pool = pool;
        if self.effective_pool_for_role(self.role).is_empty() && self.filter == DraftFilter::MyPool
        {
            self.filter = DraftFilter::BestFit;
        }
        self.recompute();
    }
    pub fn set_mains_by_role_keys(&mut self, keys: &[Vec<u16>; 5]) {
        let mut parsed: [Vec<usize>; 5] = Default::default();
        for (ri, list) in keys.iter().enumerate() {
            for &key in list {
                if parsed[ri].len() >= crate::player::cache::MAX_MAINS_PER_ROLE {
                    break;
                }
                if let Some(id) = draft_core::index(key)
                    && !parsed[ri].contains(&id)
                {
                    parsed[ri].push(id);
                }
            }
        }
        self.mains_by_role = parsed;
        if self.effective_pool_for_role(self.role).is_empty() && self.filter == DraftFilter::MyPool
        {
            self.filter = DraftFilter::BestFit;
        }
        self.recompute();
    }
    pub fn role_mains(&self, role: Role) -> &[usize] {
        &self.mains_by_role[role as usize]
    }
    pub fn effective_pool_for_role(&self, role: Role) -> Vec<usize> {
        let mut out = self.mains_by_role[role as usize].clone();
        for &id in &self.my_pool {
            if !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }
    pub fn clear_lcu_live_state(&mut self) {
        self.lcu_hover = None;
        self.hover_eval = None;
        self.lcu_turn = None;
    }
    pub fn apply_lcu_snapshot(&mut self, snap: &crate::lcu::LcuSnapshot) {
        let prev_locked = self.draft.picks()[self.target()];
        self.blue = snap.blue;
        if let Some(role) = snap.my_role {
            self.role = role;
        }
        let mut draft = Draft::default();
        for (slot, pick) in snap.picks.iter().copied().enumerate() {
            if let Some(id) = pick {
                let _ = draft.set_pick(slot, Some(id));
            }
        }
        self.draft = draft;
        self.bans = [None; 10];
        for (slot, ban) in snap.bans.iter().copied().enumerate() {
            if let Some(id) = ban {
                let _ = self.set_ban(slot, Some(id));
            }
        }
        self.lcu_hover = (!snap.my_locked).then_some(snap.my_champ).flatten();
        self.lcu_turn = snap.is_my_turn.then_some(snap.my_turn_ban);
        let newly_locked =
            snap.my_locked && snap.my_champ.is_some() && prev_locked != snap.my_champ;
        if self.build_champ != snap.my_champ || newly_locked {
            self.build_role_override = None;
            self.build_variant = BuildVariant::Primary;
            self.use_alt_spells = false;
        }
        self.build_champ = snap.my_champ;
        if newly_locked {
            self.right_tab = DraftRightTab::Build;
        }
        self.recompute();
    }
    pub fn copy_build_text(&self) -> Option<String> {
        let b = self.active_build.as_ref()?;
        let role_name = match b.role {
            Role::Top => "Top",
            Role::Jungle => "Jungle",
            Role::Mid => "Mid",
            Role::Bottom => "Bottom",
            Role::Support => "Support",
        };
        let variant_tag = b
            .variant_labels
            .map(|(p, a)| {
                format!(
                    " ({})",
                    if b.variant == BuildVariant::Alternate {
                        a
                    } else {
                        p
                    }
                )
            })
            .unwrap_or_default();
        let starter = item_info(b.starter).map_or("Starter", |i| i.name);
        let item_name = |id: u32| item_info(id).map_or("Item", |i| i.name);
        let mut path = Vec::with_capacity(6);
        if let Some(sup) = b.support_item {
            path.push(item_name(sup.id));
        }
        path.push(item_name(b.core[0].id));
        path.push(item_name(b.core[1].id));
        path.push(item_name(b.boots.id));
        for s in &b.situational {
            path.push(item_name(s.id));
        }
        let rp = &b.rune_page;
        let prim_tree = rune_tree_info(rp.primary_tree).map_or("Primary", |t| t.name);
        let sec_tree = rune_tree_info(rp.secondary_tree).map_or("Secondary", |t| t.name);
        let rname = |id: u32| rune_info(id).map_or("Rune", |r| r.name);
        let prim_runes = rp
            .primary
            .iter()
            .map(|&id| rname(id))
            .collect::<Vec<_>>()
            .join(" · ");
        let sec_runes = rp
            .secondary
            .iter()
            .map(|&id| rname(id))
            .collect::<Vec<_>>()
            .join(" · ");
        let sk = b.skill_order;
        Some(format!(
            "Chercio Build (16.24.1) — {} {role_name}{variant_tag}\nStart: {starter} | Summoners: {} + {}\nSkills: {} > {} > {} (Lv1-3: {} · {} · {})\nRunes: {prim_tree} ({prim_runes}) / {sec_tree} ({sec_runes}) | Shards: {} / {} / {}\nItems: {} ({}g)",
            CHAMPIONS[b.champ_id].en,
            b.summoners[0].label(),
            b.summoners[1].label(),
            sk.max_order[0],
            sk.max_order[1],
            sk.max_order[2],
            sk.start[0],
            sk.start[1],
            sk.start[2],
            rp.shards.0.label(),
            rp.shards.1.label(),
            rp.shards.2.label(),
            path.join(" → "),
            b.total_gold,
        ))
    }
    fn recompute(&mut self) {
        let mask = self.ban_mask();
        self.blue_profile = self.draft.analyze_team(true);
        self.red_profile = self.draft.analyze_team(false);
        let planned = self.lcu_hover.or_else(|| self.draft.picks()[self.target()]);
        self.ban_ideas = self
            .draft
            .suggest_bans_for(self.blue, &mask, Some(self.role), planned, 5);
        self.win_plan = self.draft.win_condition(self.blue);
        self.outlook = self.draft.draft_outlook(self.blue, &mask);
        let effective_pool = self.effective_pool_for_role(self.role);
        self.choices = self.draft.suggest_with_pool(
            self.blue,
            self.role,
            &mask,
            self.sample.as_ref(),
            self.filter,
            &effective_pool,
            5,
        );
        self.compare_ids
            .retain(|id| self.choices.iter().any(|c| c.id == *id));
        let my_slot_pick = self.draft.picks()[self.target()];
        let mut main_evals = Vec::with_capacity(self.mains_by_role[self.role as usize].len());
        for &id in &self.mains_by_role[self.role as usize] {
            if mask[id] {
                main_evals.push(MainEval {
                    id,
                    availability: MainAvailability::Banned,
                    verdict: None,
                    pick: None,
                    delta: None,
                });
            } else if my_slot_pick == Some(id) {
                let eval =
                    self.draft
                        .evaluate_pick(self.blue, self.role, id, &mask, self.sample.as_ref());
                let delta = self.draft.preview_pick(self.blue, self.role, id);
                let verdict = eval.as_ref().map(classify_main_verdict);
                main_evals.push(MainEval {
                    id,
                    availability: MainAvailability::LockedByYou,
                    verdict,
                    pick: eval,
                    delta: Some(delta),
                });
            } else if self.draft.picks().contains(&Some(id)) {
                main_evals.push(MainEval {
                    id,
                    availability: MainAvailability::Taken,
                    verdict: None,
                    pick: None,
                    delta: None,
                });
            } else {
                let eval =
                    self.draft
                        .evaluate_pick(self.blue, self.role, id, &mask, self.sample.as_ref());
                let delta = self.draft.preview_pick(self.blue, self.role, id);
                let verdict = eval.as_ref().map(classify_main_verdict);
                main_evals.push(MainEval {
                    id,
                    availability: MainAvailability::Available,
                    verdict,
                    pick: eval,
                    delta: Some(delta),
                });
            }
        }
        main_evals.sort_by_key(|m| {
            let bucket = match m.availability {
                MainAvailability::Available => 0u8,
                MainAvailability::LockedByYou => 1u8,
                MainAvailability::Taken => 2u8,
                MainAvailability::Banned => 3u8,
            };
            let score = m.pick.as_ref().map_or(0, |p| p.fit_score);
            (bucket, std::cmp::Reverse(score), CHAMPIONS[m.id].key)
        });
        self.main_evals = main_evals;
        self.hover_eval = self.lcu_hover.and_then(|hid| {
            let eval =
                self.draft
                    .evaluate_pick(self.blue, self.role, hid, &mask, self.sample.as_ref())?;
            let delta = self.draft.preview_pick(self.blue, self.role, hid);
            Some((hid, eval, delta))
        });
        self.recompute_build();
    }
    fn recompute_build(&mut self) {
        let champ = self
            .build_champ
            .filter(|&id| id < CHAMPIONS.len())
            .or_else(|| self.draft.picks()[self.target()])
            .or_else(|| self.choices.first().map(|c| c.id));
        self.active_build = champ.map(|id| {
            let build_role = self
                .build_role_override
                .or_else(|| self.draft.role_of(self.blue, id))
                .unwrap_or(self.role);
            let mut build = self.draft.recommend_build_variant(
                self.blue,
                build_role,
                id,
                self.build_variant,
                self.core_sample.as_ref(),
            );
            if self.use_alt_spells
                && let Some((alt_spells, _)) = build.spell_plan.alternate
            {
                build.summoners = alt_spells;
            }
            build
        });
    }
    fn set_ban(&mut self, slot: usize, id: Option<usize>) -> bool {
        if slot >= 10 {
            return false;
        }
        if let Some(champ_id) = id
            && (champ_id >= CHAMPIONS.len()
                || (self.bans[slot] != Some(champ_id) && self.bans.contains(&Some(champ_id)))
                || self.draft.picks().contains(&Some(champ_id)))
        {
            return false;
        }
        self.bans[slot] = id;
        true
    }
    pub fn apply(&mut self, action: Action) {
        use Action::*;
        self.rejected = false;
        let before = (self.draft.clone(), self.bans);
        match action {
            Undo => {
                let Some((prev_draft, prev_bans)) = self.history.pop_back() else {
                    return;
                };
                self.draft = prev_draft;
                self.bans = prev_bans;
            }
            Accept(id) => {
                let slot = self.target();
                if self.is_banned(id)
                    || !self.choices.iter().any(|r| r.id == id)
                    || !self.draft.set_pick(slot, Some(id))
                {
                    return;
                }
                self.build_champ = None;
                self.build_role_override = None;
                self.build_variant = BuildVariant::Primary;
                self.use_alt_spells = false;
            }
            Open(i) => {
                self.settings = false;
                self.editing = Some(EditTarget::Pick(i));
                return;
            }
            OpenBan(i) => {
                self.settings = false;
                self.editing = Some(EditTarget::Ban(i));
                return;
            }
            Cancel => {
                if self.settings {
                    self.settings = false;
                } else {
                    self.editing = None;
                }
                return;
            }
            Settings => {
                self.settings = !self.settings;
                if self.settings {
                    self.editing = None;
                }
                return;
            }
            SetTheme(mode) => {
                self.theme = mode;
                return;
            }
            SetFilter(filter) => {
                if self.filter != filter {
                    self.filter = filter;
                    self.recompute();
                    self.expanded = Some(0);
                }
                return;
            }
            SetRightTab(tab) => {
                self.right_tab = tab;
                if tab == DraftRightTab::Build {
                    self.recompute_build();
                }
                return;
            }
            InspectBuild(champ_id) => {
                if champ_id < CHAMPIONS.len() {
                    if self.build_champ != Some(champ_id) {
                        self.build_role_override = None;
                        self.build_variant = BuildVariant::Primary;
                        self.use_alt_spells = false;
                    }
                    self.build_champ = Some(champ_id);
                    self.right_tab = DraftRightTab::Build;
                    self.recompute_build();
                }
                return;
            }
            SetBuildRole(role) => {
                self.build_role_override = Some(role);
                self.build_variant = BuildVariant::Primary;
                self.use_alt_spells = false;
                self.recompute_build();
                return;
            }
            SetBuildVariant(variant) => {
                self.build_variant = variant;
                self.use_alt_spells = false;
                self.recompute_build();
                return;
            }
            ToggleAltSpells => {
                self.use_alt_spells = !self.use_alt_spells;
                self.recompute_build();
                return;
            }
            ToggleCompare(id) => {
                if let Some(pos) = self.compare_ids.iter().position(|&c| c == id) {
                    self.compare_ids.remove(pos);
                } else {
                    if self.compare_ids.len() >= 2 {
                        self.compare_ids.remove(0);
                    }
                    self.compare_ids.push(id);
                }
                return;
            }
            ClearCompare => {
                self.compare_ids.clear();
                return;
            }
            Expand(i) => {
                self.expanded = (self.expanded != Some(i)).then_some(i);
                return;
            }
            Resize => return,
            Side => {
                self.blue = !self.blue;
                self.build_champ = None;
                self.build_role_override = None;
                self.build_variant = BuildVariant::Primary;
                self.use_alt_spells = false;
            }
            Clear => {
                self.draft = Draft::default();
                self.bans = [None; 10];
                self.build_champ = None;
                self.build_role_override = None;
                self.build_variant = BuildVariant::Primary;
                self.use_alt_spells = false;
            }
            ClearBans => self.bans = [None; 10],
            Reset => {
                self.draft = Draft::example();
                self.bans = [None; 10];
                self.build_champ = None;
                self.build_role_override = None;
                self.build_variant = BuildVariant::Primary;
                self.use_alt_spells = false;
            }
            Select(role) => {
                self.role = role;
                self.build_champ = None;
                self.build_role_override = None;
                self.build_variant = BuildVariant::Primary;
                self.use_alt_spells = false;
            }
            Pick(id) => {
                let Some(target) = self.editing else { return };
                match target {
                    EditTarget::Pick(slot) => {
                        if id.is_some_and(|i| self.is_banned(i)) || !self.draft.set_pick(slot, id) {
                            self.rejected = true;
                            return;
                        }
                        if (slot < 5) == self.blue {
                            if let Some(champ_id) = id {
                                self.build_champ = Some(champ_id);
                                self.build_role_override = None;
                                self.build_variant = BuildVariant::Primary;
                                self.use_alt_spells = false;
                            } else if let Some(cur) = self.build_champ
                                && self.draft.role_of(self.blue, cur).is_none()
                            {
                                self.build_champ = None;
                                self.build_role_override = None;
                                self.build_variant = BuildVariant::Primary;
                                self.use_alt_spells = false;
                            }
                        }
                    }
                    EditTarget::Ban(slot) => {
                        if !self.set_ban(slot, id) {
                            self.rejected = true;
                            return;
                        }
                    }
                }
            }
        }
        self.editing = None;
        self.settings = false;
        let changed = before.0 != self.draft || before.1 != self.bans;
        if changed && action != Undo {
            if self.history.len() == 32 {
                self.history.pop_front();
            }
            self.history.push_back(before);
        }
        self.recompute();
        self.expanded = Some(0);
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};
    use draft_core::{ROLES, SummonerSpell, index};

    #[test]
    fn exact_slot_on_each_side_and_undo() {
        let mut b = Board::new(ThemeMode::Dark, None);
        for _ in 0..2 {
            for role in ROLES {
                b.apply(Select(role));
                let id = b.choices[0].id;
                b.apply(Accept(id));
                assert_eq!(b.draft.picks()[role.slot(b.blue)], Some(id));
                b.apply(Undo);
                assert_eq!(b.draft, Draft::example());
                assert!(!b.can_undo());
            }
            b.apply(Side);
        }
    }

    #[test]
    fn duplicate_edit_and_stale_shortlist_are_rejected() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let id = b.draft.picks()[0].unwrap();
        b.apply(Open(3));
        b.apply(Pick(Some(id)));
        assert!(b.rejected);
        assert_eq!(b.editing, Some(EditTarget::Pick(3)));
        b.apply(Cancel);
        b.apply(Accept(id));
        assert_eq!(b.draft, Draft::example());
        b.apply(Clear);
        assert_eq!(b.draft, Draft::default());
        b.apply(Reset);
        b.apply(Resize);
        assert_eq!(b.draft, Draft::example());
    }

    #[test]
    fn settings_and_theme_do_not_change_draft() {
        let mut b = Board::new(ThemeMode::Dark, None);
        assert!(!b.settings);
        assert_eq!(b.theme, ThemeMode::Dark);

        b.apply(Settings);
        assert!(b.settings);
        assert_eq!(b.editing, None);

        b.apply(SetTheme(ThemeMode::Light));
        assert_eq!(b.theme, ThemeMode::Light);
        b.apply(SetTheme(ThemeMode::Dark));
        assert_eq!(b.theme, ThemeMode::Dark);

        assert_eq!(b.draft, Draft::example());
        assert!(!b.can_undo());

        b.apply(Cancel);
        assert!(!b.settings);

        b.apply(Settings);
        assert!(b.settings);
        b.apply(Open(2));
        assert!(!b.settings);
        assert_eq!(b.editing, Some(EditTarget::Pick(2)));
        assert_eq!(b.draft, Draft::example());
        assert!(!b.can_undo());
    }

    #[test]
    fn bans_exclude_candidates_and_undo_restores() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let top_pick = b.choices[0].id;
        b.apply(OpenBan(0));
        b.apply(Pick(Some(top_pick)));
        assert!(b.has_bans());
        assert!(b.is_banned(top_pick));
        assert!(b.choices.iter().all(|c| c.id != top_pick));

        // Cannot pick a banned champion
        b.apply(Open(3));
        b.apply(Pick(Some(top_pick)));
        assert!(b.rejected);
        b.apply(Cancel);

        // Undo restores bans
        b.apply(Undo);
        assert!(!b.has_bans());
        assert!(b.choices.iter().any(|c| c.id == top_pick));

        // ClearBans clears only bans
        b.apply(OpenBan(5));
        b.apply(Pick(Some(top_pick)));
        assert!(b.has_bans());
        b.apply(ClearBans);
        assert!(!b.has_bans());
        assert_eq!(b.draft, Draft::example());
    }

    #[test]
    fn filter_updates_suggestions_without_mutating_draft() {
        let mut b = Board::new(ThemeMode::Dark, None);
        assert_eq!(b.blue_profile.picked, 4);
        assert_eq!(b.red_profile.picked, 5);
        assert_eq!(b.ban_ideas.len(), 5);
        assert!(b.win_plan.is_some());
        let summary = b.copy_summary_text();
        assert!(summary.contains("Chercio Draft Summary"));
        assert!(summary.contains("Blue ("));
        assert!(summary.contains("Red ("));
        b.apply(SetFilter(DraftFilter::NeedAp));
        assert_eq!(b.filter, DraftFilter::NeedAp);
        assert_eq!(b.draft, Draft::example());
        assert!(!b.can_undo());
        assert_eq!(b.choices.len(), 5);
    }

    #[test]
    fn filter_champions_supports_tactical_traits() {
        let engage = filter_champions("engage");
        assert!(!engage.is_empty());
        assert!(engage.iter().all(|&id| champion_profile(id).engage >= 2));

        let anti_dive = filter_champions("anti-dive");
        assert!(!anti_dive.is_empty());
        assert!(anti_dive.iter().any(|&id| CHAMPIONS[id].en == "Poppy"));

        let knockup = filter_champions("knockup");
        assert!(!knockup.is_empty());
        assert!(knockup.iter().any(|&id| CHAMPIONS[id].en == "Malphite"));
    }

    #[test]
    fn build_tab_and_inspect_track_enemy_changes() {
        let mut b = Board::new(ThemeMode::Dark, None);
        assert_eq!(b.right_tab, DraftRightTab::Picks);
        let top_pick = b.choices[0].id;
        b.apply(InspectBuild(top_pick));
        assert_eq!(b.right_tab, DraftRightTab::Build);
        assert_eq!(b.active_build.as_ref().unwrap().champ_id, top_pick);

        b.apply(SetRightTab(DraftRightTab::Picks));
        assert_eq!(b.right_tab, DraftRightTab::Picks);
        assert_eq!(b.draft, Draft::example());
        assert!(!b.can_undo());
    }

    #[test]
    fn jungle_pick_and_inspect_always_use_jungle_role_and_pet() {
        let mut b = Board::new(ThemeMode::Dark, None);
        assert_eq!(b.role, Role::Bottom);

        let vi = index(254).unwrap(); // Blue Jungle slot 1
        b.apply(InspectBuild(vi));
        let vi_build = b.active_build.as_ref().unwrap();
        assert_eq!(vi_build.role, Role::Jungle);
        assert!(matches!(vi_build.starter, 1101..=1103));
        assert_ne!(vi_build.starter, 1054);
        assert_eq!(vi_build.summoners[1], SummonerSpell::Smite);

        let lulu = index(117).unwrap(); // Blue Support slot 4
        b.apply(InspectBuild(lulu));
        let lulu_build = b.active_build.as_ref().unwrap();
        assert_eq!(lulu_build.role, Role::Support);
        assert_eq!(lulu_build.starter, 3865); // World Atlas

        let amumu = index(32).unwrap();
        b.apply(Open(1));
        b.apply(Pick(Some(amumu)));
        assert_eq!(b.role, Role::Bottom);
        let amumu_build = b.active_build.as_ref().unwrap();
        assert_eq!(amumu_build.champ_id, amumu);
        assert_eq!(amumu_build.role, Role::Jungle);
        assert_eq!(amumu_build.starter, 1103); // Mosstomper Seedling
        assert_eq!(
            amumu_build.summoners,
            [SummonerSpell::Flash, SummonerSpell::Smite]
        );

        b.apply(Select(Role::Top));
        assert_eq!(b.build_champ, None);
        let top_build = b.active_build.as_ref().unwrap();
        assert_eq!(top_build.champ_id, index(86).unwrap()); // Garen
        assert_eq!(top_build.role, Role::Top);
    }

    #[test]
    fn my_pool_filter_prioritizes_player_champions() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let jinx = index(222).unwrap();
        let kaisa = index(145).unwrap();
        b.set_my_pool_keys(&[222, 145]);
        b.apply(SetFilter(DraftFilter::MyPool));
        assert_eq!(b.choices.len(), 2);
        assert!(b.choices.iter().all(|c| c.id == jinx || c.id == kaisa));

        b.set_my_pool_keys(&[]);
        assert_eq!(b.filter, DraftFilter::BestFit);
    }

    #[test]
    fn mains_by_role_evaluates_verdicts_and_tracks_bans_and_picks() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let kaisa = index(145).unwrap();
        let jinx = index(222).unwrap();
        let cait = index(51).unwrap(); // Already picked on Red Bot in Draft::example()
        let ezreal = index(81).unwrap();
        b.set_mains_by_role_keys(&[
            vec![86], // Garen (already picked on Blue Top!)
            vec![],
            vec![],
            vec![145, 222, 51, 81], // Bot mains
            vec![],
        ]);
        // Ban Ezreal to test Banned availability
        b.apply(OpenBan(0));
        b.apply(Pick(Some(ezreal)));

        assert_eq!(b.main_evals.len(), 4);
        let find_eval = |id: usize| b.main_evals.iter().find(|m| m.id == id).unwrap();
        assert_eq!(find_eval(kaisa).availability, MainAvailability::Available);
        assert!(find_eval(kaisa).verdict.is_some());
        assert_eq!(find_eval(jinx).availability, MainAvailability::Available);
        assert_eq!(find_eval(cait).availability, MainAvailability::Taken);
        assert!(find_eval(cait).verdict.is_none());
        assert_eq!(find_eval(ezreal).availability, MainAvailability::Banned);
        assert!(find_eval(ezreal).verdict.is_none());

        // Switching to Top evaluates Top mains (Garen is LockedByYou)
        b.apply(Select(Role::Top));
        assert_eq!(b.main_evals.len(), 1);
        let garen_eval = &b.main_evals[0];
        assert_eq!(garen_eval.id, index(86).unwrap());
        assert_eq!(garen_eval.availability, MainAvailability::LockedByYou);
        assert!(garen_eval.verdict.is_some());

        // Pure verdict classification rules
        let make_pick = |fit_score: u8, risks: Vec<DraftRisk>| DraftPick {
            id: kaisa,
            fit_score,
            breakdown: draft_core::ScoreBreakdown {
                comp: 50,
                counter: 50,
                synergy: 50,
                viability: 50,
            },
            share: 1000,
            observed: 0,
            damage: DamageKind::Hybrid,
            reasons: vec![],
            risks,
        };
        assert_eq!(
            classify_main_verdict(&make_pick(74, vec![])),
            MainVerdict::Great
        );
        assert_eq!(
            classify_main_verdict(&make_pick(64, vec![])),
            MainVerdict::Good
        );
        assert_eq!(
            classify_main_verdict(&make_pick(74, vec![DraftRisk::CounteredInLane(cait)])),
            MainVerdict::Good
        );
        assert_eq!(
            classify_main_verdict(&make_pick(64, vec![DraftRisk::CounteredInLane(cait)])),
            MainVerdict::Risky
        );
        assert_eq!(
            classify_main_verdict(&make_pick(55, vec![DraftRisk::CounteredInLane(cait)])),
            MainVerdict::Avoid
        );
        assert_eq!(
            classify_main_verdict(&make_pick(45, vec![])),
            MainVerdict::Avoid
        );
    }

    #[test]
    fn build_role_override_variant_and_compare_work() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let talon = index(91).unwrap();
        b.apply(InspectBuild(talon));
        assert_eq!(b.active_build.as_ref().unwrap().role, Role::Bottom);
        b.apply(SetBuildRole(Role::Jungle));
        assert_eq!(b.active_build.as_ref().unwrap().role, Role::Jungle);
        assert!(matches!(
            b.active_build.as_ref().unwrap().starter,
            1101..=1103
        ));

        let kaisa = index(145).unwrap();
        b.apply(InspectBuild(kaisa));
        assert_eq!(b.build_variant, BuildVariant::Primary);
        b.apply(SetBuildVariant(BuildVariant::Alternate));
        assert_eq!(
            b.active_build.as_ref().unwrap().variant,
            BuildVariant::Alternate
        );
        let summary = b.copy_build_text().unwrap();
        assert!(summary.contains("Chercio Build (16.24.1)"));
        assert!(summary.contains("Skills:"));

        let c0 = b.choices[0].id;
        let c1 = b.choices[1].id;
        b.apply(ToggleCompare(c0));
        b.apply(ToggleCompare(c1));
        assert_eq!(b.compare_ids, vec![c0, c1]);
        b.apply(ToggleCompare(c0));
        assert_eq!(b.compare_ids, vec![c1]);
        b.apply(ClearCompare);
        assert!(b.compare_ids.is_empty());
    }

    #[test]
    fn filter_champions_english_names_and_keywords() {
        assert_eq!(filter_champions("").len(), CHAMPIONS.len());
        assert_eq!(filter_champions("   \t  ").len(), CHAMPIONS.len());

        let ah = filter_champions("ah");
        assert!(!ah.is_empty());
        assert_eq!(CHAMPIONS[ah[0]].en, "Ahri");

        let lee = filter_champions("lee sin");
        assert_eq!(lee.len(), 1);
        assert_eq!(CHAMPIONS[lee[0]].en, "Lee Sin");

        let kaisa_punct = filter_champions("kai'sa");
        let kaisa_plain = filter_champions("kaisa");
        assert_eq!(kaisa_punct, kaisa_plain);
        assert_eq!(CHAMPIONS[kaisa_punct[0]].en, "Kai'Sa");

        let tanks = filter_champions("tank");
        assert!(!tanks.is_empty());
        assert!(tanks.iter().all(|&id| {
            CHAMPIONS[id].tags.contains(&"Tank")
                || normalize_query(CHAMPIONS[id].en).contains("tank")
        }));

        let top_tanks = filter_champions("top tank");
        assert!(!top_tanks.is_empty());
        assert!(top_tanks.len() <= tanks.len());
        assert!(top_tanks.iter().all(|&id| CHAMPIONS[id].rates[0] > 0));

        let adcs = filter_champions("adc");
        assert!(!adcs.is_empty());
        assert!(
            adcs.iter()
                .all(|&id| CHAMPIONS[id].tags.contains(&"Marksman") || CHAMPIONS[id].rates[3] > 0)
        );

        assert!(filter_champions("zzznomatch999").is_empty());
    }

    #[test]
    fn lcu_snapshot_syncs_side_role_picks_bans_and_build() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let morde = index(82).unwrap();
        let talon = index(91).unwrap();
        let garen = index(86).unwrap();
        let zed = index(238).unwrap();
        let mut picks = [None; 10];
        picks[5] = Some(morde); // Red Top
        picks[6] = Some(talon); // Red Jungle
        picks[0] = Some(garen); // Blue Top
        let mut bans = [None; 10];
        bans[5] = Some(zed);
        let mut hover_picks = [None; 10];
        hover_picks[6] = Some(talon);
        hover_picks[0] = Some(garen);
        let hover_snap = crate::lcu::LcuSnapshot {
            blue: false,
            my_role: Some(Role::Top),
            my_role_assigned: true,
            my_champ: Some(morde),
            my_locked: false,
            is_my_turn: true,
            my_turn_ban: false,
            picks: hover_picks,
            bans,
        };
        b.apply_lcu_snapshot(&hover_snap);
        assert_eq!(b.lcu_hover, Some(morde));
        assert!(matches!(b.hover_eval, Some((id, _, _)) if id == morde));
        assert_eq!(b.lcu_turn, Some(false));
        assert_eq!(b.right_tab, DraftRightTab::Picks); // Hover stays on Suggested

        let snap = crate::lcu::LcuSnapshot {
            blue: false,
            my_role: Some(Role::Top),
            my_role_assigned: true,
            my_champ: Some(morde),
            my_locked: true,
            is_my_turn: false,
            my_turn_ban: false,
            picks,
            bans,
        };
        b.apply(SetBuildRole(Role::Mid));
        b.apply(SetBuildVariant(BuildVariant::Alternate));
        b.apply_lcu_snapshot(&snap);

        assert!(!b.blue);
        assert_eq!(b.role, Role::Top);
        assert_eq!(b.lcu_hover, None);
        assert!(b.hover_eval.is_none());
        assert_eq!(b.lcu_turn, None);
        assert_eq!(b.right_tab, DraftRightTab::Build); // Auto-opens Build on lock-in
        assert_eq!(b.draft.picks()[5], Some(morde));
        assert_eq!(b.draft.picks()[6], Some(talon));
        assert_eq!(b.draft.picks()[0], Some(garen));
        assert_eq!(b.bans[5], Some(zed));
        assert_eq!(b.build_champ, Some(morde));
        assert_eq!(b.build_role_override, None);
        assert_eq!(b.build_variant, BuildVariant::Primary);
        assert_eq!(b.active_build.as_ref().unwrap().champ_id, morde);
        assert_eq!(b.active_build.as_ref().unwrap().role, Role::Top);
    }

    #[test]
    fn toggle_alt_spells_switches_summoners_and_resets_on_change() {
        let mut b = Board::new(ThemeMode::Dark, None);
        let initial = b.active_build.as_ref().expect("active build").clone();
        let alt = initial
            .spell_plan
            .alternate
            .expect("Draft::example bot build should have alternate spells")
            .0;
        assert_eq!(initial.summoners, initial.spell_plan.primary);
        assert!(!b.use_alt_spells);

        b.apply(ToggleAltSpells);
        assert!(b.use_alt_spells);
        assert_eq!(b.active_build.as_ref().unwrap().summoners, alt);

        b.apply(ToggleAltSpells);
        assert!(!b.use_alt_spells);
        assert_eq!(
            b.active_build.as_ref().unwrap().summoners,
            initial.spell_plan.primary
        );

        b.apply(ToggleAltSpells);
        assert!(b.use_alt_spells);
        b.apply(Select(Role::Mid));
        assert!(!b.use_alt_spells);
    }
}
