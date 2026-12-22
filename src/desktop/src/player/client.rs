use super::{
    MatchSummary, Platform, PlayerProfile, RankEntry,
    cache::{is_valid_png, parse_match_json},
    json::Json,
};
use std::{process::Command, sync::OnceLock};

const FALLBACK_DDRAGON_VERSION: &str = "16.24.1";
const MAX_ICON_FETCH_BYTES: usize = 262_144;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientError {
    NotConfigured,
    NotFound,
    RateLimited(Option<u64>),
    InvalidKey,
    Network(String),
    InvalidResponse,
}

pub fn validate_proxy_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.len() > 256 || trimmed.chars().any(char::is_whitespace) {
        return None;
    }
    if trimmed.starts_with("https://")
        || trimmed.starts_with("http://127.0.0.1")
        || trimmed.starts_with("http://localhost")
    {
        let host = host_of(trimmed);
        if !host.is_empty() {
            return Some(trimmed.to_owned());
        }
    }
    None
}

pub fn env_proxy_url() -> Option<String> {
    let raw = std::env::var("CHERCIO_API_URL").ok()?;
    validate_proxy_url(&raw)
}

pub fn resolve_proxy_url(saved: Option<&str>) -> Option<String> {
    env_proxy_url().or_else(|| saved.and_then(validate_proxy_url))
}

pub fn host_of(url: &str) -> String {
    let after_scheme = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    after_scheme
        .split('/')
        .next()
        .unwrap_or(after_scheme)
        .to_owned()
}

pub fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn curl_command() -> Command {
    let bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    #[allow(unused_mut)]
    let mut cmd = Command::new(bin);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

fn http_get(url: &str) -> Result<(u16, String), ClientError> {
    let output = curl_command()
        .args([
            "--silent",
            "--show-error",
            "--connect-timeout",
            "5",
            "--max-time",
            "12",
            "--max-filesize",
            "524288",
            "--write-out",
            "\n%{http_code}",
            url,
        ])
        .output()
        .map_err(|err| ClientError::Network(err.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ClientError::Network(stderr.trim().to_owned()));
    }
    let text = String::from_utf8(output.stdout).map_err(|_| ClientError::InvalidResponse)?;
    let (body, code_str) = text.rsplit_once('\n').ok_or(ClientError::InvalidResponse)?;
    let status = code_str
        .trim()
        .parse::<u16>()
        .map_err(|_| ClientError::InvalidResponse)?;
    Ok((status, body.to_owned()))
}

fn http_get_bytes(url: &str, max_bytes: usize) -> Option<Vec<u8>> {
    let cap = max_bytes.to_string();
    let output = curl_command()
        .args([
            "--silent",
            "--fail",
            "--connect-timeout",
            "5",
            "--max-time",
            "10",
            "--max-filesize",
            &cap,
            url,
        ])
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.is_empty() || output.stdout.len() > max_bytes {
        return None;
    }
    Some(output.stdout)
}

fn resolve_ddragon_version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            if let Ok((200, body)) =
                http_get("https://ddragon.leagueoflegends.com/api/versions.json")
                && let Some(doc) = Json::parse(&body)
                && let Some(first) = doc
                    .as_arr()
                    .and_then(|arr| arr.first())
                    .and_then(Json::as_str)
                && !first.is_empty()
                && first.len() <= 20
                && first.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            {
                return first.to_owned();
            }
            FALLBACK_DDRAGON_VERSION.to_owned()
        })
        .as_str()
}

pub fn fetch_profile_icon(base_url: Option<&str>, icon_id: u32) -> Option<Vec<u8>> {
    if icon_id == 0 {
        return None;
    }
    if let Some(base) = base_url {
        let proxy_url = format!("{base}/api/v1/profile-icon?id={icon_id}");
        if let Some(bytes) = http_get_bytes(&proxy_url, MAX_ICON_FETCH_BYTES)
            && is_valid_png(&bytes)
        {
            return Some(bytes);
        }
    }
    let version = resolve_ddragon_version();
    let ddragon_url =
        format!("https://ddragon.leagueoflegends.com/cdn/{version}/img/profileicon/{icon_id}.png");
    let bytes = http_get_bytes(&ddragon_url, MAX_ICON_FETCH_BYTES)?;
    is_valid_png(&bytes).then_some(bytes)
}

pub fn fetch_item_icon(base_url: Option<&str>, item_id: u32) -> Option<Vec<u8>> {
    if item_id == 0 {
        return None;
    }
    if let Some(base) = base_url {
        let proxy_url = format!("{base}/api/v1/item-icon?id={item_id}");
        if let Some(bytes) = http_get_bytes(&proxy_url, MAX_ICON_FETCH_BYTES)
            && is_valid_png(&bytes)
        {
            return Some(bytes);
        }
    }
    let version = resolve_ddragon_version();
    let ddragon_url =
        format!("https://ddragon.leagueoflegends.com/cdn/{version}/img/item/{item_id}.png");
    let bytes = http_get_bytes(&ddragon_url, MAX_ICON_FETCH_BYTES)?;
    is_valid_png(&bytes).then_some(bytes)
}

pub fn spell_id(spell: draft_core::SummonerSpell) -> u32 {
    match spell {
        draft_core::SummonerSpell::Flash => 4,
        draft_core::SummonerSpell::Teleport => 12,
        draft_core::SummonerSpell::Ignite => 14,
        draft_core::SummonerSpell::Smite => 11,
        draft_core::SummonerSpell::Barrier => 21,
        draft_core::SummonerSpell::Heal => 7,
        draft_core::SummonerSpell::Exhaust => 3,
        draft_core::SummonerSpell::Cleanse => 1,
        draft_core::SummonerSpell::Ghost => 6,
    }
}

pub fn spell_ddragon_key(spell: draft_core::SummonerSpell) -> &'static str {
    match spell {
        draft_core::SummonerSpell::Flash => "SummonerFlash",
        draft_core::SummonerSpell::Teleport => "SummonerTeleport",
        draft_core::SummonerSpell::Ignite => "SummonerDot",
        draft_core::SummonerSpell::Smite => "SummonerSmite",
        draft_core::SummonerSpell::Barrier => "SummonerBarrier",
        draft_core::SummonerSpell::Heal => "SummonerHeal",
        draft_core::SummonerSpell::Exhaust => "SummonerExhaust",
        draft_core::SummonerSpell::Cleanse => "SummonerBoost",
        draft_core::SummonerSpell::Ghost => "SummonerHaste",
    }
}

pub fn fetch_spell_icon(spell: draft_core::SummonerSpell) -> Option<Vec<u8>> {
    let version = resolve_ddragon_version();
    let key = spell_ddragon_key(spell);
    let url = format!("https://ddragon.leagueoflegends.com/cdn/{version}/img/spell/{key}.png");
    let bytes = http_get_bytes(&url, MAX_ICON_FETCH_BYTES)?;
    is_valid_png(&bytes).then_some(bytes)
}

pub fn fetch_rune_icon(icon_path: &str) -> Option<Vec<u8>> {
    if icon_path.is_empty() || icon_path.contains("..") {
        return None;
    }
    let url = format!("https://ddragon.leagueoflegends.com/cdn/img/{icon_path}");
    let bytes = http_get_bytes(&url, MAX_ICON_FETCH_BYTES)?;
    is_valid_png(&bytes).then_some(bytes)
}

fn map_status(status: u16, body: &str) -> ClientError {
    let err_code =
        Json::parse(body).and_then(|j| j.get("error").and_then(Json::as_str).map(str::to_owned));
    match (status, err_code.as_deref()) {
        (503, Some("server_unconfigured")) => ClientError::NotConfigured,
        (404, _) => ClientError::NotFound,
        (429, _) => ClientError::RateLimited(None),
        (401 | 403, _) | (502, Some("api_key_invalid")) => ClientError::InvalidKey,
        _ => ClientError::Network(format!("HTTP {status}")),
    }
}

fn parse_rank(node: &Json) -> Option<RankEntry> {
    let tier = node.get("tier")?.as_str()?.to_owned();
    if tier.is_empty() {
        return None;
    }
    Some(RankEntry {
        tier,
        rank: node
            .get("rank")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_owned(),
        lp: node.get("lp").and_then(Json::as_u64).unwrap_or(0) as u32,
        wins: node.get("wins").and_then(Json::as_u64).unwrap_or(0) as u32,
        losses: node.get("losses").and_then(Json::as_u64).unwrap_or(0) as u32,
    })
}

pub fn fetch_meta_builds(base_url: &str, platform: Platform) -> Option<String> {
    let url = format!("{base_url}/api/v1/meta-builds?platform={}", platform.code());
    let (status, body) = http_get(&url).ok()?;
    (status == 200 && body.contains("CHERCIO_BUILDS2")).then_some(body)
}

pub fn fetch_player(
    base_url: &str,
    platform: Platform,
    name: &str,
    tag: &str,
    refresh: bool,
) -> Result<PlayerProfile, ClientError> {
    let mut url = format!(
        "{base_url}/api/v1/player?platform={}&name={}&tag={}",
        platform.code(),
        encode_component(name),
        encode_component(tag),
    );
    if refresh {
        url.push_str("&refresh=1");
    }
    let (status, body) = http_get(&url)?;
    if status != 200 {
        return Err(map_status(status, &body));
    }
    let doc = Json::parse(&body).ok_or(ClientError::InvalidResponse)?;
    let puuid = doc
        .get("puuid")
        .and_then(Json::as_str)
        .ok_or(ClientError::InvalidResponse)?;
    let match_ids = doc
        .get("matchIds")
        .and_then(Json::as_arr)
        .map(|arr| {
            arr.iter()
                .filter_map(Json::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    Ok(PlayerProfile {
        platform,
        regional: doc
            .get("regional")
            .and_then(Json::as_str)
            .unwrap_or_else(|| platform.regional())
            .to_owned(),
        puuid: puuid.to_owned(),
        game_name: doc
            .get("gameName")
            .and_then(Json::as_str)
            .unwrap_or(name)
            .to_owned(),
        tag_line: doc
            .get("tagLine")
            .and_then(Json::as_str)
            .unwrap_or(tag)
            .to_owned(),
        summoner_level: doc.get("summonerLevel").and_then(Json::as_u64).unwrap_or(0) as u32,
        profile_icon_id: doc.get("profileIconId").and_then(Json::as_u64).unwrap_or(0) as u32,
        solo: doc.get("solo").and_then(parse_rank),
        flex: doc.get("flex").and_then(parse_rank),
        match_ids,
    })
}

pub fn fetch_matches(
    base_url: &str,
    regional: &str,
    puuid: &str,
    ids: &[String],
) -> Result<Vec<MatchSummary>, ClientError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let url = format!(
        "{base_url}/api/v1/matches?regional={}&puuid={}&ids={}",
        encode_component(regional),
        encode_component(puuid),
        ids.iter()
            .map(|id| encode_component(id))
            .collect::<Vec<_>>()
            .join(","),
    );
    let (status, body) = http_get(&url)?;
    if status != 200 {
        return Err(map_status(status, &body));
    }
    let doc = Json::parse(&body).ok_or(ClientError::InvalidResponse)?;
    let arr = doc
        .get("matches")
        .and_then(Json::as_arr)
        .ok_or(ClientError::InvalidResponse)?;
    Ok(arr.iter().filter_map(parse_match_json).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_proxy_urls() {
        assert_eq!(
            validate_proxy_url("https://proxy.example.workers.dev/"),
            Some("https://proxy.example.workers.dev".to_owned())
        );
        assert_eq!(
            validate_proxy_url("http://127.0.0.1:8787"),
            Some("http://127.0.0.1:8787".to_owned())
        );
        assert_eq!(
            validate_proxy_url("http://localhost:8787/"),
            Some("http://localhost:8787".to_owned())
        );
        assert!(validate_proxy_url("http://evil.example.com").is_none());
        assert!(validate_proxy_url("ftp://example.com").is_none());
        assert!(validate_proxy_url("   ").is_none());
        assert_eq!(
            host_of("https://chercio.example.workers.dev/api"),
            "chercio.example.workers.dev"
        );
    }
}
