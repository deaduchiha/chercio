pub mod cache;
pub mod client;
pub mod json;

use draft_core::{CHAMPIONS, index as champ_index};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

pub const MATCH_BATCH_SIZE: usize = 5;
const PROFILE_TTL: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Platform {
    Euw1,
    Me1,
    Eun1,
    Tr1,
    Na1,
    Kr,
    Jp1,
    Br1,
    La1,
    La2,
    Ru,
    Oc1,
    Sg2,
    Tw2,
    Vn2,
}

impl Platform {
    pub const EUROPE_ME: [Platform; 5] = [
        Platform::Euw1,
        Platform::Me1,
        Platform::Eun1,
        Platform::Tr1,
        Platform::Ru,
    ];
    pub const AMERICAS: [Platform; 4] =
        [Platform::Na1, Platform::Br1, Platform::La1, Platform::La2];
    pub const ASIA_SEA: [Platform; 6] = [
        Platform::Kr,
        Platform::Jp1,
        Platform::Oc1,
        Platform::Sg2,
        Platform::Tw2,
        Platform::Vn2,
    ];
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_uppercase().as_str() {
            "EUW1" => Some(Platform::Euw1),
            "ME1" => Some(Platform::Me1),
            "EUN1" => Some(Platform::Eun1),
            "TR1" => Some(Platform::Tr1),
            "NA1" => Some(Platform::Na1),
            "KR" => Some(Platform::Kr),
            "JP1" => Some(Platform::Jp1),
            "BR1" => Some(Platform::Br1),
            "LA1" => Some(Platform::La1),
            "LA2" => Some(Platform::La2),
            "RU" => Some(Platform::Ru),
            "OC1" => Some(Platform::Oc1),
            "SG2" => Some(Platform::Sg2),
            "TW2" => Some(Platform::Tw2),
            "VN2" => Some(Platform::Vn2),
            _ => None,
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Platform::Euw1 => "EUW1",
            Platform::Me1 => "ME1",
            Platform::Eun1 => "EUN1",
            Platform::Tr1 => "TR1",
            Platform::Na1 => "NA1",
            Platform::Kr => "KR",
            Platform::Jp1 => "JP1",
            Platform::Br1 => "BR1",
            Platform::La1 => "LA1",
            Platform::La2 => "LA2",
            Platform::Ru => "RU",
            Platform::Oc1 => "OC1",
            Platform::Sg2 => "SG2",
            Platform::Tw2 => "TW2",
            Platform::Vn2 => "VN2",
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Platform::Euw1 => "EUW",
            Platform::Me1 => "ME",
            Platform::Eun1 => "EUNE",
            Platform::Tr1 => "TR",
            Platform::Na1 => "NA",
            Platform::Kr => "KR",
            Platform::Jp1 => "JP",
            Platform::Br1 => "BR",
            Platform::La1 => "LAN",
            Platform::La2 => "LAS",
            Platform::Ru => "RU",
            Platform::Oc1 => "OCE",
            Platform::Sg2 => "SG",
            Platform::Tw2 => "TW",
            Platform::Vn2 => "VN",
        }
    }
    pub const fn default_tag(self) -> &'static str {
        match self {
            Platform::Euw1 => "EUW",
            Platform::Me1 => "ME1",
            Platform::Eun1 => "EUNE",
            Platform::Tr1 => "TR1",
            Platform::Na1 => "NA1",
            Platform::Kr => "KR1",
            Platform::Jp1 => "JP1",
            Platform::Br1 => "BR1",
            Platform::La1 => "LAN",
            Platform::La2 => "LAS",
            Platform::Ru => "RU1",
            Platform::Oc1 => "OCE",
            Platform::Sg2 => "SG2",
            Platform::Tw2 => "TW2",
            Platform::Vn2 => "VN2",
        }
    }
    pub const fn full_name(self) -> &'static str {
        match self {
            Platform::Euw1 => "Europe West",
            Platform::Me1 => "Middle East",
            Platform::Eun1 => "Europe Nordic & East",
            Platform::Tr1 => "Turkey",
            Platform::Ru => "Russia",
            Platform::Na1 => "North America",
            Platform::Br1 => "Brazil",
            Platform::La1 => "Latin America North",
            Platform::La2 => "Latin America South",
            Platform::Kr => "Korea",
            Platform::Jp1 => "Japan",
            Platform::Oc1 => "Oceania",
            Platform::Sg2 => "Singapore",
            Platform::Tw2 => "Taiwan",
            Platform::Vn2 => "Vietnam",
        }
    }
    pub const fn regional(self) -> &'static str {
        match self {
            Platform::Na1 | Platform::Br1 | Platform::La1 | Platform::La2 => "americas",
            Platform::Euw1 | Platform::Me1 | Platform::Eun1 | Platform::Tr1 | Platform::Ru => {
                "europe"
            }
            Platform::Kr | Platform::Jp1 => "asia",
            Platform::Oc1 | Platform::Sg2 | Platform::Tw2 | Platform::Vn2 => "sea",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FavoritePlayer {
    pub platform: Platform,
    pub game_name: String,
    pub tag_line: String,
    pub tier: Option<String>,
    pub rank: Option<String>,
    pub lp: Option<u32>,
    pub profile_icon_id: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankEntry {
    pub tier: String,
    pub rank: String,
    pub lp: u32,
    pub wins: u32,
    pub losses: u32,
}

impl RankEntry {
    pub fn win_rate_pct(&self) -> u32 {
        let total = self.wins + self.losses;
        (self.wins * 100).checked_div(total).unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerProfile {
    pub platform: Platform,
    pub regional: String,
    pub puuid: String,
    pub game_name: String,
    pub tag_line: String,
    pub summoner_level: u32,
    pub profile_icon_id: u32,
    pub solo: Option<RankEntry>,
    pub flex: Option<RankEntry>,
    pub match_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamObjectives {
    pub kills: u16,
    pub gold: u32,
    pub towers: u8,
    pub dragons: u8,
    pub barons: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchParticipant {
    pub team_id: u16,
    pub win: bool,
    pub game_name: String,
    pub tag_line: String,
    pub champion_id: u16,
    pub champion_name: String,
    pub champ_level: u8,
    pub position: String,
    pub kills: u16,
    pub deaths: u16,
    pub assists: u16,
    pub cs: u16,
    pub vision: u16,
    pub damage: u32,
    pub damage_taken: u32,
    pub gold: u32,
    pub items: [u32; 6],
    pub is_me: bool,
}

impl MatchParticipant {
    pub fn champ_idx(&self) -> Option<usize> {
        champ_index(self.champion_id)
    }
    pub fn role_slot(&self) -> Option<usize> {
        match self.position.as_str() {
            "TOP" => Some(0),
            "JUNGLE" => Some(1),
            "MIDDLE" | "MID" => Some(2),
            "BOTTOM" | "BOT" => Some(3),
            "UTILITY" | "SUPPORT" => Some(4),
            _ => None,
        }
    }
    pub fn kda_ratio(&self) -> f32 {
        let ka = f32::from(self.kills + self.assists);
        if self.deaths == 0 {
            ka
        } else {
            ka / f32::from(self.deaths)
        }
    }
    pub fn display_name(&self) -> String {
        if self.game_name.is_empty() {
            self.champion_name.clone()
        } else {
            self.game_name.clone()
        }
    }
    pub fn impact_score(&self) -> i32 {
        i32::from(self.kills) * 3 + i32::from(self.assists) * 2 - i32::from(self.deaths) * 2
            + (self.damage / 1500) as i32
            + i32::from(self.vision) / 10
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchSummary {
    pub id: String,
    pub queue_id: u32,
    pub game_end_ms: u64,
    pub duration_secs: u32,
    pub win: bool,
    pub remake: bool,
    pub champion_id: u16,
    pub champion_name: String,
    pub position: String,
    pub kills: u16,
    pub deaths: u16,
    pub assists: u16,
    pub cs: u16,
    pub vision: u16,
    pub damage_dealt: u32,
    pub max_damage: u32,
    pub damage_share: u8,
    pub kill_participation: u8,
    pub gold_earned: u32,
    pub items: [u32; 6],
    pub blue_objectives: TeamObjectives,
    pub red_objectives: TeamObjectives,
    pub participants: Vec<MatchParticipant>,
}

impl MatchSummary {
    pub fn effective_max_damage(&self) -> u32 {
        let pmax = self
            .participants
            .iter()
            .map(|p| p.damage)
            .max()
            .unwrap_or(0);
        self.max_damage.max(pmax).max(self.damage_dealt).max(1)
    }
    pub fn top_damage_participant(&self) -> Option<&MatchParticipant> {
        self.participants.iter().max_by_key(|p| p.damage)
    }
    pub fn top_gold_participant(&self) -> Option<&MatchParticipant> {
        self.participants.iter().max_by_key(|p| p.gold)
    }
    pub fn top_vision_participant(&self) -> Option<&MatchParticipant> {
        self.participants.iter().max_by_key(|p| p.vision)
    }
    pub fn is_me_most_damage(&self) -> bool {
        let top = self.effective_max_damage();
        top > 0
            && (self.damage_dealt == top
                || self
                    .top_damage_participant()
                    .is_some_and(|p| p.is_me && p.damage == top))
    }
    pub fn mvp_and_ace_indices(&self) -> (Option<usize>, Option<usize>) {
        if self.remake || self.participants.is_empty() {
            return (None, None);
        }
        let mvp = self
            .participants
            .iter()
            .enumerate()
            .filter(|(_, p)| p.win)
            .max_by_key(|(_, p)| p.impact_score())
            .map(|(i, _)| i);
        let ace = self
            .participants
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.win)
            .max_by_key(|(_, p)| p.impact_score())
            .map(|(i, _)| i);
        (mvp, ace)
    }
    pub fn champ_idx(&self) -> Option<usize> {
        champ_index(self.champion_id)
    }
    pub fn role_slot(&self) -> Option<usize> {
        match self.position.as_str() {
            "TOP" => Some(0),
            "JUNGLE" => Some(1),
            "MIDDLE" | "MID" => Some(2),
            "BOTTOM" | "BOT" => Some(3),
            "UTILITY" | "SUPPORT" => Some(4),
            _ => None,
        }
    }
    pub fn kda_ratio(&self) -> f32 {
        let ka = f32::from(self.kills + self.assists);
        if self.deaths == 0 {
            ka
        } else {
            ka / f32::from(self.deaths)
        }
    }
    pub fn cs_per_min(&self) -> f32 {
        if self.duration_secs == 0 {
            0.0
        } else {
            f32::from(self.cs) / (self.duration_secs as f32 / 60.0)
        }
    }
    pub fn queue_label(&self) -> &'static str {
        match self.queue_id {
            420 => "Ranked Solo",
            440 => "Ranked Flex",
            450 => "ARAM",
            400 => "Normal Draft",
            430 | 490 => "Quickplay",
            _ => "Match",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentForm {
    pub wins: usize,
    pub losses: usize,
    pub remakes: usize,
    pub avg_k: f32,
    pub avg_d: f32,
    pub avg_a: f32,
    pub avg_csm: f32,
    pub avg_dmg_share: f32,
    pub top_dmg_count: usize,
    pub outcomes: Vec<Option<bool>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChampSummary {
    pub champ_idx: Option<usize>,
    pub name: String,
    pub games: usize,
    pub wins: usize,
    pub losses: usize,
    pub avg_k: f32,
    pub avg_d: f32,
    pub avg_a: f32,
    pub avg_csm: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    InvalidRiotId,
    NotConfigured,
    NotFound,
    RateLimited,
    InvalidKey,
    Network(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadPhase {
    Idle,
    LoadingProfile,
    Ready,
    Error(LoadError),
}

pub fn parse_riot_id(input: &str) -> Option<(String, String)> {
    let (raw_name, raw_tag) = input.trim().split_once('#')?;
    let name = raw_name.trim();
    let tag = raw_tag.trim();
    let name_len = name.chars().count();
    let tag_len = tag.chars().count();
    if name_len == 0 || name_len > 16 || tag_len == 0 || tag_len > 5 || tag.contains('#') {
        return None;
    }
    Some((name.to_owned(), tag.to_owned()))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueueFilter {
    #[default]
    All,
    Solo,
    Flex,
    Aram,
}

impl QueueFilter {
    pub fn matches(self, queue_id: u32) -> bool {
        match self {
            Self::All => true,
            Self::Solo => queue_id == 420,
            Self::Flex => queue_id == 440,
            Self::Aram => queue_id == 450,
        }
    }
}

pub struct PlayerState {
    pub platform: Platform,
    pub server_menu: bool,
    pub input: String,
    pub phase: LoadPhase,
    pub profile: Option<PlayerProfile>,
    pub matches: Vec<MatchSummary>,
    pub expanded_match: Option<String>,
    pub queue_filter: QueueFilter,
    pub loading_matches: bool,
    pub refreshing: bool,
    pub cached_hits: usize,
    pub recent: Vec<(Platform, String, String)>,
    pub favorites: Vec<FavoritePlayer>,
    pub persist: bool,
    pub request_gen: u64,
    profile_cache: HashMap<(Platform, String, String), (Instant, PlayerProfile)>,
}

impl PlayerState {
    pub fn new(platform: Platform, persist: bool) -> Self {
        let favorites = if persist {
            cache::load_favorites()
        } else {
            Vec::new()
        };
        Self {
            platform,
            server_menu: false,
            input: String::new(),
            phase: LoadPhase::Idle,
            profile: None,
            matches: Vec::new(),
            expanded_match: None,
            queue_filter: QueueFilter::All,
            loading_matches: false,
            refreshing: false,
            cached_hits: 0,
            recent: Vec::new(),
            favorites,
            persist,
            request_gen: 0,
            profile_cache: HashMap::new(),
        }
    }
    pub fn push_recent(&mut self, platform: Platform, name: &str, tag: &str) {
        self.recent.retain(|(p, n, t)| {
            !(*p == platform && n.eq_ignore_ascii_case(name) && t.eq_ignore_ascii_case(tag))
        });
        self.recent
            .insert(0, (platform, name.to_owned(), tag.to_owned()));
        self.recent.truncate(5);
    }
    pub fn is_favorite(&self, platform: Platform, name: &str, tag: &str) -> bool {
        self.favorites.iter().any(|f| {
            f.platform == platform
                && f.game_name.eq_ignore_ascii_case(name)
                && f.tag_line.eq_ignore_ascii_case(tag)
        })
    }
    pub fn toggle_favorite(
        &mut self,
        platform: Platform,
        name: &str,
        tag: &str,
        solo: Option<&RankEntry>,
        profile_icon_id: Option<u32>,
    ) -> bool {
        if let Some(pos) = self.favorites.iter().position(|f| {
            f.platform == platform
                && f.game_name.eq_ignore_ascii_case(name)
                && f.tag_line.eq_ignore_ascii_case(tag)
        }) {
            self.favorites.remove(pos);
            if self.persist {
                cache::save_favorites(&self.favorites);
            }
            return false;
        }
        self.favorites.insert(
            0,
            FavoritePlayer {
                platform,
                game_name: name.to_owned(),
                tag_line: tag.to_owned(),
                tier: solo.map(|r| r.tier.clone()),
                rank: solo.map(|r| r.rank.clone()),
                lp: solo.map(|r| r.lp),
                profile_icon_id: profile_icon_id.filter(|&id| id > 0),
            },
        );
        self.favorites.truncate(cache::MAX_FAVORITES);
        if self.persist {
            cache::save_favorites(&self.favorites);
        }
        true
    }
    pub fn remove_favorite(&mut self, platform: Platform, name: &str, tag: &str) {
        let before = self.favorites.len();
        self.favorites.retain(|f| {
            !(f.platform == platform
                && f.game_name.eq_ignore_ascii_case(name)
                && f.tag_line.eq_ignore_ascii_case(tag))
        });
        if self.persist && self.favorites.len() != before {
            cache::save_favorites(&self.favorites);
        }
    }
    pub fn sync_favorite_rank(&mut self, profile: &PlayerProfile) {
        let Some(fav) = self.favorites.iter_mut().find(|f| {
            f.platform == profile.platform
                && f.game_name.eq_ignore_ascii_case(&profile.game_name)
                && f.tag_line.eq_ignore_ascii_case(&profile.tag_line)
        }) else {
            return;
        };
        fav.game_name = profile.game_name.clone();
        fav.tag_line = profile.tag_line.clone();
        fav.tier = profile.solo.as_ref().map(|r| r.tier.clone());
        fav.rank = profile.solo.as_ref().map(|r| r.rank.clone());
        fav.lp = profile.solo.as_ref().map(|r| r.lp);
        fav.profile_icon_id = (profile.profile_icon_id > 0).then_some(profile.profile_icon_id);
        if self.persist {
            cache::save_favorites(&self.favorites);
        }
    }
    pub fn get_cached_profile(
        &self,
        platform: Platform,
        name: &str,
        tag: &str,
    ) -> Option<PlayerProfile> {
        let key = (platform, name.to_lowercase(), tag.to_lowercase());
        let (ts, profile) = self.profile_cache.get(&key)?;
        (ts.elapsed() < PROFILE_TTL).then(|| profile.clone())
    }
    pub fn put_cached_profile(&mut self, profile: &PlayerProfile) {
        let key = (
            profile.platform,
            profile.game_name.to_lowercase(),
            profile.tag_line.to_lowercase(),
        );
        self.profile_cache
            .insert(key, (Instant::now(), profile.clone()));
    }
    pub fn filtered_matches(&self) -> Vec<&MatchSummary> {
        self.matches
            .iter()
            .filter(|m| self.queue_filter.matches(m.queue_id))
            .collect()
    }
    pub fn remaining_match_ids(&self) -> &[String] {
        let Some(profile) = &self.profile else {
            return &[];
        };
        let loaded = self.matches.len().min(profile.match_ids.len());
        &profile.match_ids[loaded..]
    }
    pub fn next_batch_ids(&self) -> Vec<String> {
        self.remaining_match_ids()
            .iter()
            .take(MATCH_BATCH_SIZE)
            .cloned()
            .collect()
    }
    pub fn role_counts(&self) -> [usize; 5] {
        let mut counts = [0usize; 5];
        for m in &self.matches {
            if m.remake {
                continue;
            }
            if let Some(slot) = m.role_slot() {
                counts[slot] += 1;
            }
        }
        counts
    }
    pub fn champ_summaries(&self) -> Vec<ChampSummary> {
        struct Acc {
            idx: Option<usize>,
            name: String,
            games: usize,
            wins: usize,
            losses: usize,
            kills: u32,
            deaths: u32,
            assists: u32,
            csm: f32,
        }
        let mut map: HashMap<u16, Acc> = HashMap::new();
        for m in &self.matches {
            if m.remake {
                continue;
            }
            let entry = map.entry(m.champion_id).or_insert_with(|| {
                let idx = m.champ_idx();
                let name = idx
                    .map(|i| CHAMPIONS[i].en)
                    .unwrap_or(&m.champion_name)
                    .to_owned();
                Acc {
                    idx,
                    name,
                    games: 0,
                    wins: 0,
                    losses: 0,
                    kills: 0,
                    deaths: 0,
                    assists: 0,
                    csm: 0.0,
                }
            });
            entry.games += 1;
            if m.win {
                entry.wins += 1;
            } else {
                entry.losses += 1;
            }
            entry.kills += u32::from(m.kills);
            entry.deaths += u32::from(m.deaths);
            entry.assists += u32::from(m.assists);
            entry.csm += m.cs_per_min();
        }
        let mut out: Vec<ChampSummary> = map
            .into_values()
            .map(|a| {
                let g = a.games as f32;
                ChampSummary {
                    champ_idx: a.idx,
                    name: a.name,
                    games: a.games,
                    wins: a.wins,
                    losses: a.losses,
                    avg_k: a.kills as f32 / g,
                    avg_d: a.deaths as f32 / g,
                    avg_a: a.assists as f32 / g,
                    avg_csm: a.csm / g,
                }
            })
            .collect();
        out.sort_by(|a, b| b.games.cmp(&a.games).then_with(|| a.name.cmp(&b.name)));
        out.truncate(5);
        out
    }
    pub fn recent_form(&self) -> Option<RecentForm> {
        if self.matches.is_empty() {
            return None;
        }
        let mut wins = 0;
        let mut losses = 0;
        let mut remakes = 0;
        let mut kills = 0u32;
        let mut deaths = 0u32;
        let mut assists = 0u32;
        let mut csm = 0.0f32;
        let mut dmg_share = 0u32;
        let mut top_dmg_count = 0;
        let mut outcomes = Vec::with_capacity(self.matches.len().min(10));
        for (i, m) in self.matches.iter().enumerate() {
            if i < 10 {
                outcomes.push(if m.remake { None } else { Some(m.win) });
            }
            if m.remake {
                remakes += 1;
                continue;
            }
            if m.win {
                wins += 1;
            } else {
                losses += 1;
            }
            if m.is_me_most_damage() && !m.participants.is_empty() {
                top_dmg_count += 1;
            }
            kills += u32::from(m.kills);
            deaths += u32::from(m.deaths);
            assists += u32::from(m.assists);
            csm += m.cs_per_min();
            dmg_share += u32::from(m.damage_share);
        }
        let counted = (wins + losses).max(1) as f32;
        Some(RecentForm {
            wins,
            losses,
            remakes,
            avg_k: kills as f32 / counted,
            avg_d: deaths as f32 / counted,
            avg_a: assists as f32 / counted,
            avg_csm: csm / counted,
            avg_dmg_share: dmg_share as f32 / counted,
            top_dmg_count,
            outcomes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_riot_ids_and_routes_platforms() {
        assert_eq!(
            parse_riot_id("Faker#KR1"),
            Some(("Faker".to_owned(), "KR1".to_owned()))
        );
        assert_eq!(
            parse_riot_id("  Player Name # EUW  "),
            Some(("Player Name".to_owned(), "EUW".to_owned()))
        );
        assert!(parse_riot_id("NoTag").is_none());
        assert!(parse_riot_id("#TAG").is_none());
        assert!(parse_riot_id("Name#").is_none());
        assert!(parse_riot_id("Name#TOOLONG").is_none());
        assert_eq!(Platform::from_code("ME1"), Some(Platform::Me1));
        assert_eq!(Platform::Me1.regional(), "europe");
        assert_eq!(Platform::Euw1.regional(), "europe");
        assert_eq!(Platform::Na1.regional(), "americas");
        assert_eq!(Platform::Kr.regional(), "asia");
        assert_eq!(Platform::Sg2.regional(), "sea");
    }

    #[test]
    fn favorites_and_recent_manage_state_and_rank_sync() {
        let mut state = PlayerState::new(Platform::Me1, false);
        assert_eq!(Platform::Me1.default_tag(), "ME1");
        assert_eq!(Platform::Euw1.default_tag(), "EUW");
        assert_eq!(Platform::Me1.full_name(), "Middle East");

        assert!(state.toggle_favorite(Platform::Kr, "Faker", "KR1", None, None));
        assert!(state.is_favorite(Platform::Kr, "faker", "kr1"));
        assert_eq!(state.favorites.len(), 1);
        assert_eq!(state.favorites[0].profile_icon_id, None);

        let profile = PlayerProfile {
            platform: Platform::Kr,
            regional: "asia".to_owned(),
            puuid: "test-puuid".to_owned(),
            game_name: "Faker".to_owned(),
            tag_line: "KR1".to_owned(),
            summoner_level: 800,
            profile_icon_id: 29,
            solo: Some(RankEntry {
                tier: "CHALLENGER".to_owned(),
                rank: "I".to_owned(),
                lp: 1120,
                wins: 120,
                losses: 85,
            }),
            flex: None,
            match_ids: vec![],
        };
        state.sync_favorite_rank(&profile);
        assert_eq!(state.favorites[0].tier.as_deref(), Some("CHALLENGER"));
        assert_eq!(state.favorites[0].lp, Some(1120));
        assert_eq!(state.favorites[0].profile_icon_id, Some(29));

        assert!(!state.toggle_favorite(Platform::Kr, "Faker", "KR1", None, None));
        assert!(state.favorites.is_empty());

        for i in 0..7 {
            state.push_recent(Platform::Euw1, &format!("P{i}"), "EUW");
        }
        assert_eq!(state.recent.len(), 5);
        assert_eq!(state.recent[0].1, "P6");
        state.push_recent(Platform::Euw1, "p4", "euw");
        assert_eq!(state.recent[0].1, "p4");
    }

    #[test]
    fn aggregates_pool_and_roles_excluding_remakes() {
        let mut state = PlayerState::new(Platform::Euw1, false);
        let mk = |id: &str, champ_id: u16, pos: &str, win: bool, remake: bool| MatchSummary {
            id: id.to_owned(),
            queue_id: 420,
            game_end_ms: 0,
            duration_secs: 1800,
            win,
            remake,
            champion_id: champ_id,
            champion_name: String::new(),
            position: pos.to_owned(),
            kills: 6,
            deaths: 2,
            assists: 4,
            cs: 210,
            vision: 20,
            damage_dealt: 22000,
            max_damage: 22000,
            damage_share: 25,
            kill_participation: 60,
            gold_earned: 13000,
            items: [0; 6],
            blue_objectives: TeamObjectives::default(),
            red_objectives: TeamObjectives::default(),
            participants: Vec::new(),
        };
        let mut flex = mk("EUW1_4", 202, "BOTTOM", true, false);
        flex.queue_id = 440;
        let mut aram = mk("EUW1_5", 103, "MIDDLE", false, false);
        aram.queue_id = 450;
        state.matches = vec![
            mk("EUW1_1", 145, "BOTTOM", true, false),
            mk("EUW1_2", 145, "BOTTOM", false, false),
            mk("EUW1_3", 103, "MIDDLE", true, true),
        ];
        let champs = state.champ_summaries();
        assert_eq!(champs.len(), 1);
        assert_eq!(champs[0].name, "Kai'Sa");
        assert_eq!(champs[0].games, 2);
        assert_eq!(state.role_counts(), [0, 0, 0, 2, 0]);

        state.matches.push(flex);
        state.matches.push(aram);
        assert_eq!(state.filtered_matches().len(), 5);
        state.queue_filter = QueueFilter::Solo;
        assert_eq!(state.filtered_matches().len(), 3);
        state.queue_filter = QueueFilter::Flex;
        assert_eq!(state.filtered_matches().len(), 1);
        assert_eq!(state.filtered_matches()[0].id, "EUW1_4");
        state.queue_filter = QueueFilter::Aram;
        assert_eq!(state.filtered_matches().len(), 1);
        assert_eq!(state.filtered_matches()[0].id, "EUW1_5");
    }
}
