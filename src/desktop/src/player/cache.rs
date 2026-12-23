use super::{
    FavoritePlayer, MatchParticipant, MatchSummary, Platform, TeamObjectives, client,
    json::{Json, escape_json_str},
};
use crate::model::ThemeMode;
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    path::{Path, PathBuf},
};

const MAX_CACHE_BYTES: u64 = 64 * 1024;
const MAX_ICON_BYTES: u64 = 256 * 1024;
const MAX_SETTINGS_BYTES: u64 = 8 * 1024;
const MAX_FAVORITES_BYTES: u64 = 16 * 1024;
pub const MAX_FAVORITES: usize = 12;
pub const MAX_MY_POOL: usize = 16;
pub const MAX_MAINS_PER_ROLE: usize = 10;
pub const FONT_SCALE_MIN: u8 = 85;
pub const FONT_SCALE_DEFAULT: u8 = 100;
pub const FONT_SCALE_MAX: u8 = 130;
pub const FONT_SCALE_STEP: u8 = 5;

pub fn clamp_font_scale_pct(v: u8) -> u8 {
    let clamped = v.clamp(FONT_SCALE_MIN, FONT_SCALE_MAX);
    ((clamped + (FONT_SCALE_STEP / 2)) / FONT_SCALE_STEP) * FONT_SCALE_STEP
}

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

pub fn is_valid_png(bytes: &[u8]) -> bool {
    bytes.len() >= PNG_SIGNATURE.len()
        && bytes.len() as u64 <= MAX_ICON_BYTES
        && bytes[..8] == PNG_SIGNATURE
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub proxy_url: Option<String>,
    pub default_platform: Platform,
    pub my_pool: Vec<u16>,
    pub mains_by_role: [Vec<u16>; 5],
    pub my_profile: Option<String>,
    pub swap_spells: bool,
    pub font_scale_pct: u8,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            proxy_url: None,
            default_platform: Platform::Euw1,
            my_pool: Vec::new(),
            mains_by_role: Default::default(),
            my_profile: None,
            swap_spells: false,
            font_scale_pct: FONT_SCALE_DEFAULT,
        }
    }
}

fn app_dir() -> Option<PathBuf> {
    Some(std::env::home_dir()?.join(".chercio"))
}

fn cache_dir() -> Option<PathBuf> {
    Some(app_dir()?.join("cache/matches"))
}

fn profile_icons_dir() -> Option<PathBuf> {
    Some(app_dir()?.join("cache/profileicons"))
}

fn item_icons_dir() -> Option<PathBuf> {
    Some(app_dir()?.join("cache/itemicons"))
}

fn rune_icons_dir() -> Option<PathBuf> {
    Some(app_dir()?.join("cache/runeicons"))
}

fn spell_icons_dir() -> Option<PathBuf> {
    Some(app_dir()?.join("cache/spellicons"))
}

pub fn load_spell_icon(spell_id: u32) -> Option<Vec<u8>> {
    load_profile_icon_in(&spell_icons_dir()?, spell_id)
}

pub fn save_spell_icon(spell_id: u32, bytes: &[u8]) {
    if let Some(dir) = spell_icons_dir() {
        save_profile_icon_in(&dir, spell_id, bytes);
    }
}

pub fn load_item_icon(item_id: u32) -> Option<Vec<u8>> {
    load_profile_icon_in(&item_icons_dir()?, item_id)
}

pub fn save_item_icon(item_id: u32, bytes: &[u8]) {
    if let Some(dir) = item_icons_dir() {
        save_profile_icon_in(&dir, item_id, bytes);
    }
}

pub fn load_rune_icon(rune_id: u32) -> Option<Vec<u8>> {
    load_profile_icon_in(&rune_icons_dir()?, rune_id)
}

pub fn save_rune_icon(rune_id: u32, bytes: &[u8]) {
    if let Some(dir) = rune_icons_dir() {
        save_profile_icon_in(&dir, rune_id, bytes);
    }
}

pub fn load_profile_icon_in(dir: &Path, icon_id: u32) -> Option<Vec<u8>> {
    if icon_id == 0 {
        return None;
    }
    let path = dir.join(format!("{icon_id}.png"));
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(MAX_ICON_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    is_valid_png(&bytes).then_some(bytes)
}

pub fn save_profile_icon_in(dir: &Path, icon_id: u32, bytes: &[u8]) {
    if icon_id == 0 || !is_valid_png(bytes) {
        return;
    }
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let path = dir.join(format!("{icon_id}.png"));
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

pub fn load_profile_icon(icon_id: u32) -> Option<Vec<u8>> {
    load_profile_icon_in(&profile_icons_dir()?, icon_id)
}

pub fn save_profile_icon(icon_id: u32, bytes: &[u8]) {
    if let Some(dir) = profile_icons_dir() {
        save_profile_icon_in(&dir, icon_id, bytes);
    }
}

fn puuid_tag(puuid: &str) -> String {
    use std::fmt::Write;
    let digest = Sha256::digest(puuid.as_bytes());
    let mut hex = String::with_capacity(12);
    for byte in &digest[..6] {
        write!(&mut hex, "{byte:02x}").unwrap();
    }
    hex
}

fn safe_segment(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn atomic_write(dir: &Path, path: &Path, body: &str) {
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, body.as_bytes()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn read_capped(path: &Path, cap: u64) -> Option<String> {
    let mut text = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(cap + 1)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() as u64 <= cap).then_some(text)
}

fn match_path(dir: &Path, regional: &str, match_id: &str, puuid: &str) -> Option<PathBuf> {
    if !safe_segment(regional) || !safe_segment(match_id) || puuid.is_empty() {
        return None;
    }
    Some(dir.join(format!(
        "v2_{regional}_{match_id}_{}.json",
        puuid_tag(puuid)
    )))
}

fn serialize_objectives(o: &TeamObjectives) -> String {
    format!(
        "{{\"kills\":{},\"gold\":{},\"towers\":{},\"dragons\":{},\"barons\":{}}}",
        o.kills, o.gold, o.towers, o.dragons, o.barons
    )
}

fn parse_objectives(node: Option<&Json>) -> TeamObjectives {
    let Some(n) = node else {
        return TeamObjectives::default();
    };
    TeamObjectives {
        kills: n.get("kills").and_then(Json::as_u64).unwrap_or(0) as u16,
        gold: n.get("gold").and_then(Json::as_u64).unwrap_or(0) as u32,
        towers: n.get("towers").and_then(Json::as_u64).unwrap_or(0) as u8,
        dragons: n.get("dragons").and_then(Json::as_u64).unwrap_or(0) as u8,
        barons: n.get("barons").and_then(Json::as_u64).unwrap_or(0) as u8,
    }
}

fn serialize_items(items: &[u32; 6]) -> String {
    let parts: Vec<String> = items.iter().map(u32::to_string).collect();
    format!("[{}]", parts.join(","))
}

fn parse_items(doc: Option<&Json>) -> [u32; 6] {
    let mut out = [0u32; 6];
    if let Some(arr) = doc.and_then(Json::as_arr) {
        for (slot, val) in out.iter_mut().zip(arr.iter()) {
            *slot = val.as_u64().unwrap_or(0) as u32;
        }
    }
    out
}

fn serialize_participant(p: &MatchParticipant) -> String {
    format!(
        "{{\"teamId\":{},\"win\":{},\"gameName\":{},\"tagLine\":{},\"championId\":{},\"championName\":{},\"champLevel\":{},\"position\":{},\"kills\":{},\"deaths\":{},\"assists\":{},\"cs\":{},\"vision\":{},\"damage\":{},\"damageTaken\":{},\"gold\":{},\"items\":{},\"isMe\":{}}}",
        p.team_id,
        p.win,
        escape_json_str(&p.game_name),
        escape_json_str(&p.tag_line),
        p.champion_id,
        escape_json_str(&p.champion_name),
        p.champ_level,
        escape_json_str(&p.position),
        p.kills,
        p.deaths,
        p.assists,
        p.cs,
        p.vision,
        p.damage,
        p.damage_taken,
        p.gold,
        serialize_items(&p.items),
        p.is_me
    )
}

fn parse_participant(doc: &Json) -> MatchParticipant {
    MatchParticipant {
        team_id: doc.get("teamId").and_then(Json::as_u64).unwrap_or(0) as u16,
        win: doc.get("win").and_then(Json::as_bool).unwrap_or(false),
        game_name: doc
            .get("gameName")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        tag_line: doc
            .get("tagLine")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        champion_id: doc.get("championId").and_then(Json::as_u64).unwrap_or(0) as u16,
        champion_name: doc
            .get("championName")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        champ_level: doc.get("champLevel").and_then(Json::as_u64).unwrap_or(0) as u8,
        position: doc
            .get("position")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        kills: doc.get("kills").and_then(Json::as_u64).unwrap_or(0) as u16,
        deaths: doc.get("deaths").and_then(Json::as_u64).unwrap_or(0) as u16,
        assists: doc.get("assists").and_then(Json::as_u64).unwrap_or(0) as u16,
        cs: doc.get("cs").and_then(Json::as_u64).unwrap_or(0) as u16,
        vision: doc.get("vision").and_then(Json::as_u64).unwrap_or(0) as u16,
        damage: doc.get("damage").and_then(Json::as_u64).unwrap_or(0) as u32,
        damage_taken: doc.get("damageTaken").and_then(Json::as_u64).unwrap_or(0) as u32,
        gold: doc.get("gold").and_then(Json::as_u64).unwrap_or(0) as u32,
        items: parse_items(doc.get("items")),
        is_me: doc.get("isMe").and_then(Json::as_bool).unwrap_or(false),
    }
}

pub fn serialize_match(m: &MatchSummary) -> String {
    let parts = m
        .participants
        .iter()
        .map(serialize_participant)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"id\":{},\"queueId\":{},\"gameEndMs\":{},\"durationSecs\":{},\"win\":{},\"remake\":{},\"championId\":{},\"championName\":{},\"position\":{},\"kills\":{},\"deaths\":{},\"assists\":{},\"cs\":{},\"vision\":{},\"damageDealt\":{},\"maxDamage\":{},\"damageShare\":{},\"killParticipation\":{},\"goldEarned\":{},\"items\":{},\"blueObjectives\":{},\"redObjectives\":{},\"participants\":[{}]}}",
        escape_json_str(&m.id),
        m.queue_id,
        m.game_end_ms,
        m.duration_secs,
        m.win,
        m.remake,
        m.champion_id,
        escape_json_str(&m.champion_name),
        escape_json_str(&m.position),
        m.kills,
        m.deaths,
        m.assists,
        m.cs,
        m.vision,
        m.damage_dealt,
        m.max_damage,
        m.damage_share,
        m.kill_participation,
        m.gold_earned,
        serialize_items(&m.items),
        serialize_objectives(&m.blue_objectives),
        serialize_objectives(&m.red_objectives),
        parts
    )
}

pub fn parse_match_json(doc: &Json) -> Option<MatchSummary> {
    let id = doc.get("id")?.as_str()?.to_owned();
    if id.is_empty() {
        return None;
    }
    let participants = doc
        .get("participants")
        .and_then(Json::as_arr)
        .map(|arr| arr.iter().take(12).map(parse_participant).collect())
        .unwrap_or_default();
    Some(MatchSummary {
        id,
        queue_id: doc.get("queueId").and_then(Json::as_u64).unwrap_or(0) as u32,
        game_end_ms: doc.get("gameEndMs").and_then(Json::as_u64).unwrap_or(0),
        duration_secs: doc.get("durationSecs").and_then(Json::as_u64).unwrap_or(0) as u32,
        win: doc.get("win").and_then(Json::as_bool).unwrap_or(false),
        remake: doc.get("remake").and_then(Json::as_bool).unwrap_or(false),
        champion_id: doc.get("championId").and_then(Json::as_u64).unwrap_or(0) as u16,
        champion_name: doc
            .get("championName")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        position: doc
            .get("position")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        kills: doc.get("kills").and_then(Json::as_u64).unwrap_or(0) as u16,
        deaths: doc.get("deaths").and_then(Json::as_u64).unwrap_or(0) as u16,
        assists: doc.get("assists").and_then(Json::as_u64).unwrap_or(0) as u16,
        cs: doc.get("cs").and_then(Json::as_u64).unwrap_or(0) as u16,
        vision: doc.get("vision").and_then(Json::as_u64).unwrap_or(0) as u16,
        damage_dealt: doc.get("damageDealt").and_then(Json::as_u64).unwrap_or(0) as u32,
        max_damage: doc.get("maxDamage").and_then(Json::as_u64).unwrap_or(0) as u32,
        damage_share: doc
            .get("damageShare")
            .and_then(Json::as_u64)
            .unwrap_or(0)
            .min(100) as u8,
        kill_participation: doc
            .get("killParticipation")
            .and_then(Json::as_u64)
            .unwrap_or(0)
            .min(100) as u8,
        gold_earned: doc.get("goldEarned").and_then(Json::as_u64).unwrap_or(0) as u32,
        items: parse_items(doc.get("items")),
        blue_objectives: parse_objectives(doc.get("blueObjectives")),
        red_objectives: parse_objectives(doc.get("redObjectives")),
        participants,
    })
}

pub fn load_match_in(
    dir: &Path,
    regional: &str,
    match_id: &str,
    puuid: &str,
) -> Option<MatchSummary> {
    let path = match_path(dir, regional, match_id, puuid)?;
    let text = read_capped(&path, MAX_CACHE_BYTES)?;
    let doc = Json::parse(&text)?;
    let parsed = parse_match_json(&doc)?;
    (parsed.id == match_id).then_some(parsed)
}

pub fn save_match_in(dir: &Path, regional: &str, puuid: &str, summary: &MatchSummary) {
    let Some(path) = match_path(dir, regional, &summary.id, puuid) else {
        return;
    };
    atomic_write(dir, &path, &serialize_match(summary));
}

pub fn load_match(regional: &str, match_id: &str, puuid: &str) -> Option<MatchSummary> {
    load_match_in(&cache_dir()?, regional, match_id, puuid)
}

pub fn save_match(regional: &str, puuid: &str, summary: &MatchSummary) {
    if let Some(dir) = cache_dir() {
        save_match_in(&dir, regional, puuid, summary);
    }
}

pub fn load_settings_in(dir: &Path) -> AppSettings {
    let path = dir.join("settings.json");
    let Some(text) = read_capped(&path, MAX_SETTINGS_BYTES) else {
        return AppSettings::default();
    };
    let Some(doc) = Json::parse(&text) else {
        return AppSettings::default();
    };
    let theme = match doc.get("theme").and_then(Json::as_str) {
        Some("light") => ThemeMode::Light,
        _ => ThemeMode::Dark,
    };
    let proxy_url = doc
        .get("proxyUrl")
        .and_then(Json::as_str)
        .and_then(client::validate_proxy_url);
    let default_platform = doc
        .get("defaultPlatform")
        .and_then(Json::as_str)
        .and_then(Platform::from_code)
        .unwrap_or(Platform::Euw1);
    let parse_key_list = |node: Option<&Json>, cap: usize| -> Vec<u16> {
        node.and_then(Json::as_arr)
            .map(|arr| {
                let mut keys = Vec::new();
                for item in arr.iter() {
                    if keys.len() >= cap {
                        break;
                    }
                    if let Some(k) = item.as_u64()
                        && let Ok(key) = u16::try_from(k)
                        && !keys.contains(&key)
                    {
                        keys.push(key);
                    }
                }
                keys
            })
            .unwrap_or_default()
    };
    let my_pool = parse_key_list(doc.get("myPool"), MAX_MY_POOL);
    let mains_node = doc.get("mainsByRole");
    let mains_by_role: [Vec<u16>; 5] = [
        parse_key_list(mains_node.and_then(|n| n.get("top")), MAX_MAINS_PER_ROLE),
        parse_key_list(mains_node.and_then(|n| n.get("jungle")), MAX_MAINS_PER_ROLE),
        parse_key_list(mains_node.and_then(|n| n.get("mid")), MAX_MAINS_PER_ROLE),
        parse_key_list(mains_node.and_then(|n| n.get("bottom")), MAX_MAINS_PER_ROLE),
        parse_key_list(
            mains_node.and_then(|n| n.get("support")),
            MAX_MAINS_PER_ROLE,
        ),
    ];
    let my_profile = doc
        .get("myProfile")
        .and_then(Json::as_str)
        .filter(|s| !s.is_empty() && s.len() <= 64)
        .map(str::to_owned);
    let swap_spells = doc
        .get("swapSpells")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let font_scale_pct = doc
        .get("fontScalePct")
        .and_then(Json::as_u64)
        .and_then(|v| u8::try_from(v).ok())
        .map(clamp_font_scale_pct)
        .unwrap_or(FONT_SCALE_DEFAULT);
    AppSettings {
        theme,
        proxy_url,
        default_platform,
        my_pool,
        mains_by_role,
        my_profile,
        swap_spells,
        font_scale_pct,
    }
}

pub fn save_settings_in(dir: &Path, settings: &AppSettings) {
    let theme_str = match settings.theme {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
    };
    let proxy_json = match settings.proxy_url.as_deref() {
        Some(url) => escape_json_str(url),
        None => "null".to_owned(),
    };
    let fmt_keys = |list: &[u16], cap: usize| {
        let mut seen = Vec::new();
        for &k in list {
            if seen.len() >= cap {
                break;
            }
            if !seen.contains(&k) {
                seen.push(k);
            }
        }
        seen.iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    let pool_json = fmt_keys(&settings.my_pool, MAX_MY_POOL);
    let mains_json = format!(
        "{{\"top\":[{}],\"jungle\":[{}],\"mid\":[{}],\"bottom\":[{}],\"support\":[{}]}}",
        fmt_keys(&settings.mains_by_role[0], MAX_MAINS_PER_ROLE),
        fmt_keys(&settings.mains_by_role[1], MAX_MAINS_PER_ROLE),
        fmt_keys(&settings.mains_by_role[2], MAX_MAINS_PER_ROLE),
        fmt_keys(&settings.mains_by_role[3], MAX_MAINS_PER_ROLE),
        fmt_keys(&settings.mains_by_role[4], MAX_MAINS_PER_ROLE),
    );
    let profile_json = match settings.my_profile.as_deref() {
        Some(p) => escape_json_str(p),
        None => "null".to_owned(),
    };
    let swap_json = if settings.swap_spells {
        "true"
    } else {
        "false"
    };
    let font_scale = clamp_font_scale_pct(settings.font_scale_pct);
    let body = format!(
        "{{\"version\":3,\"theme\":{},\"proxyUrl\":{},\"defaultPlatform\":{},\"myPool\":[{pool_json}],\"mainsByRole\":{mains_json},\"myProfile\":{profile_json},\"swapSpells\":{swap_json},\"fontScalePct\":{font_scale}}}",
        escape_json_str(theme_str),
        proxy_json,
        escape_json_str(settings.default_platform.code()),
    );
    atomic_write(dir, &dir.join("settings.json"), &body);
}

pub fn load_settings() -> AppSettings {
    app_dir().map(|d| load_settings_in(&d)).unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) {
    if let Some(dir) = app_dir() {
        save_settings_in(&dir, settings);
    }
}

pub fn load_favorites_in(dir: &Path) -> Vec<FavoritePlayer> {
    let path = dir.join("favorites.json");
    let Some(text) = read_capped(&path, MAX_FAVORITES_BYTES) else {
        return Vec::new();
    };
    let Some(doc) = Json::parse(&text) else {
        return Vec::new();
    };
    let Some(arr) = doc.as_arr() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr.iter().take(MAX_FAVORITES) {
        let Some(platform) = item
            .get("platform")
            .and_then(Json::as_str)
            .and_then(Platform::from_code)
        else {
            continue;
        };
        let Some(game_name) = item.get("gameName").and_then(Json::as_str) else {
            continue;
        };
        let Some(tag_line) = item.get("tagLine").and_then(Json::as_str) else {
            continue;
        };
        if game_name.is_empty() || tag_line.is_empty() {
            continue;
        }
        out.push(FavoritePlayer {
            platform,
            game_name: game_name.to_owned(),
            tag_line: tag_line.to_owned(),
            tier: item
                .get("tier")
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            rank: item
                .get("rank")
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            lp: item.get("lp").and_then(Json::as_u64).map(|n| n as u32),
            profile_icon_id: item
                .get("profileIconId")
                .and_then(Json::as_u64)
                .map(|n| n as u32)
                .filter(|&id| id > 0),
        });
    }
    out
}

pub fn save_favorites_in(dir: &Path, favorites: &[FavoritePlayer]) {
    let items: Vec<String> = favorites
        .iter()
        .take(MAX_FAVORITES)
        .map(|f| {
            let tier = f
                .tier
                .as_deref()
                .map(escape_json_str)
                .unwrap_or_else(|| "null".to_owned());
            let rank = f
                .rank
                .as_deref()
                .map(escape_json_str)
                .unwrap_or_else(|| "null".to_owned());
            let lp = f
                .lp
                .map(|v| v.to_string())
                .unwrap_or_else(|| "null".to_owned());
            let icon = f
                .profile_icon_id
                .filter(|&id| id > 0)
                .map(|v| v.to_string())
                .unwrap_or_else(|| "null".to_owned());
            format!(
                "{{\"platform\":{},\"gameName\":{},\"tagLine\":{},\"tier\":{},\"rank\":{},\"lp\":{},\"profileIconId\":{}}}",
                escape_json_str(f.platform.code()),
                escape_json_str(&f.game_name),
                escape_json_str(&f.tag_line),
                tier,
                rank,
                lp,
                icon,
            )
        })
        .collect();
    let body = format!("[{}]", items.join(","));
    atomic_write(dir, &dir.join("favorites.json"), &body);
}

pub fn load_favorites() -> Vec<FavoritePlayer> {
    app_dir().map(|d| load_favorites_in(&d)).unwrap_or_default()
}

pub fn save_favorites(favorites: &[FavoritePlayer]) {
    if let Some(dir) = app_dir() {
        save_favorites_in(&dir, favorites);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_match_cache_atomically() {
        let dir = std::env::temp_dir().join(format!("chercio-cache-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let sample = MatchSummary {
            id: "EUW1_123456".to_owned(),
            queue_id: 420,
            game_end_ms: 1_766_200_000_000,
            duration_secs: 1845,
            win: true,
            remake: false,
            champion_id: 145,
            champion_name: "Kai'Sa".to_owned(),
            position: "BOTTOM".to_owned(),
            kills: 10,
            deaths: 3,
            assists: 7,
            cs: 238,
            vision: 26,
            damage_dealt: 31400,
            max_damage: 31400,
            damage_share: 31,
            kill_participation: 68,
            gold_earned: 15800,
            items: [6672, 3124, 3006, 3115, 3302, 3157],
            blue_objectives: TeamObjectives {
                kills: 25,
                gold: 61200,
                towers: 9,
                dragons: 3,
                barons: 1,
            },
            red_objectives: TeamObjectives {
                kills: 14,
                gold: 50400,
                towers: 3,
                dragons: 1,
                barons: 0,
            },
            participants: vec![MatchParticipant {
                team_id: 100,
                win: true,
                game_name: "Sky".to_owned(),
                tag_line: "EUW".to_owned(),
                champion_id: 145,
                champion_name: "Kai'Sa".to_owned(),
                champ_level: 16,
                position: "BOTTOM".to_owned(),
                kills: 10,
                deaths: 3,
                assists: 7,
                cs: 238,
                vision: 26,
                damage: 31400,
                damage_taken: 14200,
                gold: 15800,
                items: [6672, 3124, 3006, 3115, 3302, 3157],
                is_me: true,
            }],
        };
        save_match_in(&dir, "europe", "test-puuid-abc", &sample);
        let loaded = load_match_in(&dir, "europe", "EUW1_123456", "test-puuid-abc").unwrap();
        assert_eq!(loaded, sample);
        assert!(load_match_in(&dir, "europe", "EUW1_123456", "different-puuid").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn round_trips_settings_and_favorites_safely() {
        let dir =
            std::env::temp_dir().join(format!("chercio-settings-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_settings_in(&dir), AppSettings::default());
        assert!(load_favorites_in(&dir).is_empty());

        let settings = AppSettings {
            theme: ThemeMode::Light,
            proxy_url: Some("https://proxy.example.workers.dev".to_owned()),
            default_platform: Platform::Me1,
            my_pool: vec![145, 91, 103],
            mains_by_role: [
                vec![86, 516],
                vec![254],
                vec![103],
                vec![145, 222],
                vec![117],
            ],
            my_profile: Some("Sky#EUW".to_owned()),
            swap_spells: true,
            font_scale_pct: 115,
        };
        save_settings_in(&dir, &settings);
        assert_eq!(load_settings_in(&dir), settings);

        // Out-of-range font scale values clamp safely to 85..=130 in 5% steps.
        assert_eq!(clamp_font_scale_pct(50), FONT_SCALE_MIN);
        assert_eq!(clamp_font_scale_pct(102), 100);
        assert_eq!(clamp_font_scale_pct(103), 105);
        assert_eq!(clamp_font_scale_pct(200), FONT_SCALE_MAX);
        std::fs::write(dir.join("settings.json"), r#"{"fontScalePct":250}"#).unwrap();
        assert_eq!(load_settings_in(&dir).font_scale_pct, FONT_SCALE_MAX);
        std::fs::write(dir.join("settings.json"), r#"{"fontScalePct":40}"#).unwrap();
        assert_eq!(load_settings_in(&dir).font_scale_pct, FONT_SCALE_MIN);

        let favs = vec![FavoritePlayer {
            platform: Platform::Kr,
            game_name: "Faker".to_owned(),
            tag_line: "KR1".to_owned(),
            tier: Some("CHALLENGER".to_owned()),
            rank: Some("I".to_owned()),
            lp: Some(1240),
            profile_icon_id: Some(29),
        }];
        save_favorites_in(&dir, &favs);
        assert_eq!(load_favorites_in(&dir), favs);

        // Corrupt files fall back cleanly instead of panicking.
        std::fs::write(dir.join("settings.json"), "{broken").unwrap();
        std::fs::write(dir.join("favorites.json"), "not-an-array").unwrap();
        assert_eq!(load_settings_in(&dir), AppSettings::default());
        assert!(load_favorites_in(&dir).is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn round_trips_profile_icon_png_and_rejects_invalid_bytes() {
        let dir = std::env::temp_dir().join(format!("chercio-icon-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let valid_png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
        save_profile_icon_in(&dir, 29, &valid_png);
        assert_eq!(
            load_profile_icon_in(&dir, 29).as_deref(),
            Some(&valid_png[..])
        );
        assert!(load_profile_icon_in(&dir, 0).is_none());

        save_profile_icon_in(&dir, 30, b"not-a-png");
        assert!(load_profile_icon_in(&dir, 30).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn item_icon_cache_round_trips_and_validates_png() {
        let dir =
            std::env::temp_dir().join(format!("chercio-item-icon-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let valid_png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 9, 8, 7, 6];
        save_profile_icon_in(&dir, 6672, &valid_png);
        assert_eq!(
            load_profile_icon_in(&dir, 6672).as_deref(),
            Some(&valid_png[..])
        );
        save_profile_icon_in(&dir, 3031, b"bad");
        assert!(load_profile_icon_in(&dir, 3031).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rune_icon_cache_round_trips_and_validates_png() {
        let dir =
            std::env::temp_dir().join(format!("chercio-rune-icon-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let valid_png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 4, 3, 2, 1];
        save_profile_icon_in(&dir, 8008, &valid_png);
        assert_eq!(
            load_profile_icon_in(&dir, 8008).as_deref(),
            Some(&valid_png[..])
        );
        save_profile_icon_in(&dir, 8112, b"bad");
        assert!(load_profile_icon_in(&dir, 8112).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spell_icon_cache_round_trips_and_validates_png() {
        let dir =
            std::env::temp_dir().join(format!("chercio-spell-icon-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let valid_png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 7, 6, 5, 4];
        save_profile_icon_in(&dir, 4, &valid_png);
        assert_eq!(
            load_profile_icon_in(&dir, 4).as_deref(),
            Some(&valid_png[..])
        );
        save_profile_icon_in(&dir, 21, b"bad");
        assert!(load_profile_icon_in(&dir, 21).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn round_trips_mains_by_role_with_cap_and_dedupe() {
        let dir = std::env::temp_dir().join(format!("chercio-mains-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);

        // Deduplicates and caps each role at MAX_MAINS_PER_ROLE; ignores invalid entries.
        std::fs::write(
            dir.join("settings.json"),
            r#"{"mainsByRole":{"top":[86,86,516,1,2,3,4,5,6,7,8,9,10],"mid":["bad",-5,103]}}"#,
        )
        .unwrap();
        let loaded = load_settings_in(&dir);
        assert_eq!(loaded.mains_by_role[0].len(), MAX_MAINS_PER_ROLE);
        assert_eq!(loaded.mains_by_role[0][0], 86);
        assert_eq!(loaded.mains_by_role[0][1], 516);
        assert!(loaded.mains_by_role[1].is_empty());
        assert_eq!(loaded.mains_by_role[2], vec![103]);
        assert!(loaded.mains_by_role[3].is_empty());
        assert!(loaded.mains_by_role[4].is_empty());

        // Legacy settings without mainsByRole load cleanly with empty mains.
        std::fs::write(dir.join("settings.json"), r#"{"version":2,"theme":"dark"}"#).unwrap();
        assert_eq!(
            load_settings_in(&dir).mains_by_role,
            <[Vec<u16>; 5]>::default()
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
