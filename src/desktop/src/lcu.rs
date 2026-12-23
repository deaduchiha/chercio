use crate::player::json::{Json, escape_json_str};
use draft_core::{
    CHAMPIONS, DefenseShard, FlexShard, MatchBuild, OffenseShard, ROLES, Role, SummonerSpell, index,
};
use std::{
    collections::HashMap,
    fmt,
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_LOCKFILE_BYTES: u64 = 512;
const MAX_SESSION_BYTES: usize = 262_144;
const MAX_API_BYTES: usize = 2 * 1024 * 1024;
const CHERCIO_RUNE_PREFIX: &str = "Chercio: ";
const CHERCIO_ITEM_SET_UID: &str = "chercio-match-build";
const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
static TEMP_BODY_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellsImportState {
    Imported,
    NotInChampSelect,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LcuImportReport {
    pub runes_ok: bool,
    pub items_ok: bool,
    pub spells: SpellsImportState,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LcuImportError {
    ClientNotRunning,
    RequestFailed(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LcuStatus {
    #[default]
    WaitingForClient,
    ConnectedIdle,
    InChampSelect,
    InGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameflowPhase {
    ChampSelect,
    MatchmakingOrReady,
    InGame,
    Idle,
}

pub fn parse_gameflow_phase(body: &str) -> GameflowPhase {
    match Json::parse(body).as_ref().and_then(Json::as_str) {
        Some("ChampSelect") => GameflowPhase::ChampSelect,
        Some("Matchmaking" | "ReadyCheck") => GameflowPhase::MatchmakingOrReady,
        Some("GameStart" | "InProgress" | "Reconnect") => GameflowPhase::InGame,
        _ => GameflowPhase::Idle,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LcuSnapshot {
    pub blue: bool,
    pub my_role: Option<Role>,
    pub my_role_assigned: bool,
    pub my_champ: Option<usize>,
    pub my_locked: bool,
    pub is_my_turn: bool,
    pub my_turn_ban: bool,
    pub picks: [Option<usize>; 10],
    pub bans: [Option<usize>; 10],
}

#[derive(Clone, PartialEq, Eq)]
pub struct Lockfile {
    pub port: u16,
    password: String,
}

impl fmt::Debug for Lockfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lockfile")
            .field("port", &self.port)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

pub fn parse_lockfile(contents: &str) -> Option<Lockfile> {
    let line = contents.trim();
    let mut parts = line.split(':');
    let name = parts.next()?;
    let pid_str = parts.next()?;
    let port_str = parts.next()?;
    let password = parts.next()?;
    let protocol = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if name.is_empty() || pid_str.parse::<u32>().ok()? == 0 {
        return None;
    }
    let port = port_str.parse::<u16>().ok()?;
    if port < 1024 {
        return None;
    }
    if password.is_empty() || password.chars().any(char::is_whitespace) {
        return None;
    }
    if protocol != "https" {
        return None;
    }
    Some(Lockfile {
        port,
        password: password.to_owned(),
    })
}

pub fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let (chunks, rem) = input.as_chunks::<3>();
    for chunk in chunks {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(chunk[1]) << 8) | u32::from(chunk[2]);
        out.push(B64_TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(B64_TABLE[((n >> 6) & 0x3f) as usize] as char);
        out.push(B64_TABLE[(n & 0x3f) as usize] as char);
    }
    if rem.len() == 1 {
        let n = u32::from(rem[0]) << 16;
        out.push(B64_TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem.len() == 2 {
        let n = (u32::from(rem[0]) << 16) | (u32::from(rem[1]) << 8);
        out.push(B64_TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(B64_TABLE[((n >> 6) & 0x3f) as usize] as char);
        out.push('=');
    }
    out
}

pub fn lockfile_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(custom) = std::env::var_os("CHERCIO_LCU_LOCKFILE")
        && !custom.is_empty()
    {
        paths.push(PathBuf::from(custom));
    }
    #[cfg(target_os = "macos")]
    {
        paths.push(PathBuf::from(
            "/Applications/League of Legends.app/Contents/LoL/lockfile",
        ));
        if let Some(home) = std::env::home_dir() {
            paths.push(home.join("Applications/League of Legends.app/Contents/LoL/lockfile"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        for drive in ['C', 'D', 'E'] {
            paths.push(PathBuf::from(format!(
                "{drive}:\\Riot Games\\League of Legends\\lockfile"
            )));
        }
    }
    paths
}

fn read_lockfile() -> Option<Lockfile> {
    for path in lockfile_paths() {
        let Ok(file) = std::fs::File::open(&path) else {
            continue;
        };
        let mut buf = String::new();
        if file
            .take(MAX_LOCKFILE_BYTES + 1)
            .read_to_string(&mut buf)
            .is_err()
        {
            continue;
        }
        if buf.len() as u64 > MAX_LOCKFILE_BYTES {
            continue;
        }
        if let Some(lf) = parse_lockfile(&buf) {
            return Some(lf);
        }
    }
    None
}

fn parse_role(raw: &str) -> Option<Role> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "top" => Some(Role::Top),
        "jungle" | "jg" => Some(Role::Jungle),
        "middle" | "mid" => Some(Role::Mid),
        "bottom" | "bot" | "adc" => Some(Role::Bottom),
        "utility" | "support" | "sup" => Some(Role::Support),
        _ => None,
    }
}

fn champ_from_json(node: &Json, field: &str) -> Option<usize> {
    let raw = node.get(field).and_then(Json::as_u64)?;
    if raw == 0 {
        return None;
    }
    let key = u16::try_from(raw).ok()?;
    index(key).filter(|&id| id < CHAMPIONS.len())
}

fn best_open_role_for_champ(
    champ_id: usize,
    picks: &[Option<usize>; 10],
    base: usize,
) -> Option<Role> {
    let rates = &CHAMPIONS[champ_id].rates;
    let best_rated = (0..5)
        .filter(|&r| picks[base + r].is_none() && rates[r] > 0)
        .max_by_key(|&r| rates[r]);
    let chosen = best_rated.or_else(|| (0..5).find(|&r| picks[base + r].is_none()))?;
    Some(ROLES[chosen])
}

#[derive(Clone, Copy, Debug)]
struct PickActionState {
    champ_id: usize,
    completed: bool,
    in_progress: bool,
}

#[allow(clippy::too_many_arguments)]
fn place_side_picks(
    team: &[Json],
    blue_side: bool,
    local_cell: Option<i64>,
    local_locked: Option<usize>,
    local_role_hint: &mut Option<Role>,
    pick_actions: &HashMap<i64, PickActionState>,
    picks: &mut [Option<usize>; 10],
) {
    let base = if blue_side { 0 } else { 5 };
    let mut deferred: Vec<(usize, bool)> = Vec::new();
    for entry in team {
        let cell = entry.get("cellId").and_then(Json::as_i64);
        let is_local = local_cell.is_some() && cell == local_cell;
        let champ_opt = if is_local {
            local_locked
        } else {
            champ_from_json(entry, "championId").or_else(|| {
                cell.and_then(|c| pick_actions.get(&c))
                    .filter(|pa| pa.completed)
                    .map(|pa| pa.champ_id)
            })
        };
        let Some(champ_id) = champ_opt else {
            continue;
        };
        if picks.contains(&Some(champ_id)) {
            continue;
        }
        let role = entry
            .get("assignedPosition")
            .and_then(Json::as_str)
            .and_then(parse_role);
        if let Some(r) = role {
            let slot = base + r as usize;
            if picks[slot].is_none() {
                picks[slot] = Some(champ_id);
                if is_local {
                    *local_role_hint = Some(r);
                }
                continue;
            }
        }
        deferred.push((champ_id, is_local));
    }

    // Pass 2: place local player's locked pick using Smite hint or champion primary lane.
    let mut remaining = Vec::new();
    for (champ_id, is_local) in deferred {
        if picks.contains(&Some(champ_id)) {
            continue;
        }
        if is_local {
            let target_role = (*local_role_hint)
                .filter(|r| picks[base + *r as usize].is_none())
                .or_else(|| best_open_role_for_champ(champ_id, picks, base));
            if let Some(r) = target_role {
                picks[base + r as usize] = Some(champ_id);
                *local_role_hint = Some(r);
            }
        } else {
            remaining.push(champ_id);
        }
    }

    // Pass 3: infer lanes for unassigned picks (notably enemy team where assignedPosition is hidden).
    remaining.sort_by_key(|&id| {
        std::cmp::Reverse(CHAMPIONS[id].rates.iter().copied().max().unwrap_or(0))
    });
    for champ_id in remaining {
        if picks.contains(&Some(champ_id)) {
            continue;
        }
        if let Some(r) = best_open_role_for_champ(champ_id, picks, base) {
            picks[base + r as usize] = Some(champ_id);
        }
    }
}

fn push_ban(
    bans: &mut [Option<usize>; 10],
    picks: &[Option<usize>; 10],
    blue_side: bool,
    champ_id: usize,
) {
    if champ_id >= CHAMPIONS.len()
        || picks.contains(&Some(champ_id))
        || bans.contains(&Some(champ_id))
    {
        return;
    }
    let base = if blue_side { 0 } else { 5 };
    if let Some(slot) = (base..base + 5).find(|&s| bans[s].is_none()) {
        bans[slot] = Some(champ_id);
    }
}

pub fn parse_champ_select_json(body: &str) -> Option<LcuSnapshot> {
    let doc = Json::parse(body)?;
    let my_team = doc.get("myTeam").and_then(Json::as_arr).unwrap_or(&[]);
    let their_team = doc.get("theirTeam").and_then(Json::as_arr).unwrap_or(&[]);
    let local_cell = doc.get("localPlayerCellId").and_then(Json::as_i64);

    let blue = match my_team
        .first()
        .and_then(|e| e.get("team"))
        .and_then(Json::as_u64)
    {
        Some(1) => true,
        Some(2) => false,
        _ => local_cell.map(|c| c < 5).unwrap_or(true),
    };
    let my_base = if blue { 0 } else { 5 };

    let mut pick_actions: HashMap<i64, PickActionState> = HashMap::new();
    let mut is_my_turn = false;
    let mut my_turn_ban = false;
    let mut has_incomplete_local_pick = false;

    if let Some(turns) = doc.get("actions").and_then(Json::as_arr) {
        for turn in turns {
            let Some(actions) = turn.as_arr() else {
                continue;
            };
            for action in actions {
                let kind = action.get("type").and_then(Json::as_str).unwrap_or("");
                let actor = action.get("actorCellId").and_then(Json::as_i64);
                let completed = action.get("completed").and_then(Json::as_bool) == Some(true);
                let in_progress = action.get("isInProgress").and_then(Json::as_bool) == Some(true);

                if let Some(cell) = actor
                    && local_cell == Some(cell)
                {
                    if in_progress {
                        is_my_turn = true;
                        my_turn_ban = kind == "ban";
                    }
                    if kind == "pick" && !completed {
                        has_incomplete_local_pick = true;
                    }
                }

                if kind == "pick"
                    && let Some(cell) = actor
                    && let Some(champ_id) = champ_from_json(action, "championId")
                {
                    let next = PickActionState {
                        champ_id,
                        completed,
                        in_progress,
                    };
                    match pick_actions.get(&cell).copied() {
                        Some(prev) if prev.completed && !next.completed => (),
                        Some(prev) if prev.in_progress && !next.in_progress && !next.completed => {}
                        _ => {
                            pick_actions.insert(cell, next);
                        }
                    }
                }
            }
        }
    }

    let local_entry = local_cell.and_then(|cell| {
        my_team
            .iter()
            .find(|e| e.get("cellId").and_then(Json::as_i64) == Some(cell))
    });
    let local_action = local_cell.and_then(|cell| pick_actions.get(&cell).copied());

    let locked_champ = if has_incomplete_local_pick {
        None
    } else {
        local_entry
            .and_then(|e| champ_from_json(e, "championId"))
            .or_else(|| local_action.filter(|a| a.completed).map(|a| a.champ_id))
    };
    let hover_champ = local_action
        .filter(|a| !a.completed)
        .map(|a| a.champ_id)
        .or_else(|| local_entry.and_then(|e| champ_from_json(e, "championPickIntent")))
        .or_else(|| {
            if has_incomplete_local_pick {
                local_entry.and_then(|e| champ_from_json(e, "championId"))
            } else {
                None
            }
        });
    let my_locked = locked_champ.is_some();
    let my_champ = locked_champ.or(hover_champ);

    let assigned_role = local_entry
        .and_then(|e| e.get("assignedPosition"))
        .and_then(Json::as_str)
        .and_then(parse_role);
    let my_role_assigned = assigned_role.is_some();
    let has_smite = local_entry.is_some_and(|e| {
        e.get("spell1Id").and_then(Json::as_u64) == Some(11)
            || e.get("spell2Id").and_then(Json::as_u64) == Some(11)
    });
    let mut my_role = assigned_role.or_else(|| has_smite.then_some(Role::Jungle));

    let mut picks = [None; 10];
    place_side_picks(
        my_team,
        blue,
        local_cell,
        locked_champ,
        &mut my_role,
        &pick_actions,
        &mut picks,
    );
    place_side_picks(
        their_team,
        !blue,
        None,
        None,
        &mut None,
        &pick_actions,
        &mut picks,
    );

    if my_role.is_none()
        && let Some(cid) = my_champ
    {
        my_role = best_open_role_for_champ(cid, &picks, my_base);
    }

    let mut bans = [None; 10];
    if let Some(bans_obj) = doc.get("bans") {
        if let Some(my_bans) = bans_obj.get("myTeamBans").and_then(Json::as_arr) {
            for item in my_bans {
                if let Some(raw) = item.as_u64()
                    && raw > 0
                    && let Ok(key) = u16::try_from(raw)
                    && let Some(champ_id) = index(key)
                {
                    push_ban(&mut bans, &picks, blue, champ_id);
                }
            }
        }
        if let Some(their_bans) = bans_obj.get("theirTeamBans").and_then(Json::as_arr) {
            for item in their_bans {
                if let Some(raw) = item.as_u64()
                    && raw > 0
                    && let Ok(key) = u16::try_from(raw)
                    && let Some(champ_id) = index(key)
                {
                    push_ban(&mut bans, &picks, !blue, champ_id);
                }
            }
        }
    }

    if let Some(turns) = doc.get("actions").and_then(Json::as_arr) {
        let my_cells: Vec<i64> = my_team
            .iter()
            .filter_map(|e| e.get("cellId").and_then(Json::as_i64))
            .collect();
        let their_cells: Vec<i64> = their_team
            .iter()
            .filter_map(|e| e.get("cellId").and_then(Json::as_i64))
            .collect();
        for turn in turns {
            let Some(actions) = turn.as_arr() else {
                continue;
            };
            for action in actions {
                if action.get("type").and_then(Json::as_str) != Some("ban") {
                    continue;
                }
                if action.get("completed").and_then(Json::as_bool) != Some(true) {
                    continue;
                }
                let Some(champ_id) = champ_from_json(action, "championId") else {
                    continue;
                };
                let actor_blue = match action.get("actorCellId").and_then(Json::as_i64) {
                    Some(cell) if my_cells.contains(&cell) => blue,
                    Some(cell) if their_cells.contains(&cell) => !blue,
                    Some(cell) => cell < 5,
                    None => blue,
                };
                push_ban(&mut bans, &picks, actor_blue, champ_id);
            }
        }
    }

    Some(LcuSnapshot {
        blue,
        my_role,
        my_role_assigned,
        my_champ,
        my_locked,
        is_my_turn,
        my_turn_ban,
        picks,
        bans,
    })
}

struct TempBodyGuard(PathBuf);

impl Drop for TempBodyGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn offense_shard_id(shard: OffenseShard) -> u32 {
    match shard {
        OffenseShard::AttackSpeed => 5005,
        OffenseShard::AdaptiveForce => 5008,
        OffenseShard::AbilityHaste => 5007,
    }
}

fn flex_shard_id(shard: FlexShard) -> u32 {
    match shard {
        FlexShard::AdaptiveForce => 5008,
        FlexShard::MoveSpeed => 5010,
        FlexShard::ScalingHealth => 5001,
    }
}

fn defense_shard_id(shard: DefenseShard) -> u32 {
    match shard {
        DefenseShard::FlatHealth => 5011,
        DefenseShard::TenacitySlowResist => 5013,
        DefenseShard::ScalingHealth => 5001,
    }
}

fn role_short(role: Role) -> &'static str {
    match role {
        Role::Top => "Top",
        Role::Jungle => "JG",
        Role::Mid => "Mid",
        Role::Bottom => "Bot",
        Role::Support => "Sup",
    }
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn lcu_request(
    lf: &Lockfile,
    method: &str,
    path: &str,
    json_body: Option<&str>,
    max_bytes: usize,
    timeout_secs: u8,
) -> Option<(u16, String)> {
    let bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let url = format!("https://127.0.0.1:{}{path}", lf.port);
    let max_size = max_bytes.to_string();
    let max_time = timeout_secs.max(1).to_string();
    let creds = format!("riot:{}", lf.password);
    let auth_b64 = base64_encode(creds.as_bytes());
    let mut config_stdin = format!(
        "header = \"Authorization: Basic {auth_b64}\"\nheader = \"Accept: application/json\"\n"
    );

    let mut args = vec![
        "--silent".to_owned(),
        "--insecure".to_owned(),
        "--noproxy".to_owned(),
        "127.0.0.1".to_owned(),
        "--connect-timeout".to_owned(),
        "1".to_owned(),
        "--max-time".to_owned(),
        max_time,
        "--max-filesize".to_owned(),
        max_size,
        "-X".to_owned(),
        method.to_owned(),
        "--config".to_owned(),
        "-".to_owned(),
        "--write-out".to_owned(),
        "\n%{http_code}".to_owned(),
    ];

    let _guard = if let Some(body) = json_body {
        config_stdin.push_str("header = \"Content-Type: application/json\"\n");
        let seq = TEMP_BODY_SEQ.fetch_add(1, Ordering::Relaxed);
        let temp_path = std::env::temp_dir().join(format!(
            "chercio-lcu-{}-{}-{seq}.json",
            std::process::id(),
            now_unix_ms()
        ));
        std::fs::write(&temp_path, body.as_bytes()).ok()?;
        let guard = TempBodyGuard(temp_path);
        args.push("--data-binary".to_owned());
        args.push(format!("@{}", guard.0.display()));
        Some(guard)
    } else {
        None
    };

    args.push(url);

    #[allow(unused_mut)]
    let mut cmd = Command::new(bin);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config_stdin.as_bytes());
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let (body, code_str) = text.rsplit_once('\n')?;
    let status = code_str.trim().parse::<u16>().ok()?;
    Some((status, body.to_owned()))
}

pub fn build_rune_page_json(build: &MatchBuild) -> String {
    let champ = CHAMPIONS[build.champ_id].en;
    let rp = &build.rune_page;
    let perks = [
        rp.primary[0],
        rp.primary[1],
        rp.primary[2],
        rp.primary[3],
        rp.secondary[0],
        rp.secondary[1],
        offense_shard_id(rp.shards.0),
        flex_shard_id(rp.shards.1),
        defense_shard_id(rp.shards.2),
    ];
    let perk_str = perks
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"name\":{},\"primaryStyleId\":{},\"subStyleId\":{},\"selectedPerkIds\":[{perk_str}],\"current\":true}}",
        escape_json_str(&format!("{CHERCIO_RUNE_PREFIX}{champ}")),
        rp.primary_tree,
        rp.secondary_tree
    )
}

pub fn find_existing_chercio_page(pages_json: &str) -> Option<u64> {
    let doc = Json::parse(pages_json)?;
    let pages = doc.as_arr()?;
    pages.iter().find_map(|page| {
        let editable = page
            .get("isEditable")
            .and_then(Json::as_bool)
            .unwrap_or(true);
        let deletable = page
            .get("isDeletable")
            .and_then(Json::as_bool)
            .unwrap_or(true);
        let name = page.get("name").and_then(Json::as_str)?;
        if editable && deletable && name.starts_with("Chercio:") {
            page.get("id").and_then(Json::as_u64)
        } else {
            None
        }
    })
}

pub fn find_replaceable_rune_page(pages_json: &str) -> Option<u64> {
    let doc = Json::parse(pages_json)?;
    let pages = doc.as_arr()?;
    let is_user_page = |page: &Json| {
        page.get("isEditable")
            .and_then(Json::as_bool)
            .unwrap_or(false)
            && page
                .get("isDeletable")
                .and_then(Json::as_bool)
                .unwrap_or(false)
    };
    pages
        .iter()
        .find(|p| is_user_page(p) && p.get("current").and_then(Json::as_bool) == Some(true))
        .or_else(|| pages.iter().rev().find(|p| is_user_page(p)))
        .and_then(|p| p.get("id").and_then(Json::as_u64))
}

fn make_item_block(title: &str, ids: &[u32]) -> Option<Json> {
    let mut seen = Vec::new();
    let mut items = Vec::new();
    for &id in ids {
        if id == 0 || seen.contains(&id) {
            continue;
        }
        seen.push(id);
        items.push(Json::Obj(vec![
            ("id".to_owned(), Json::Str(id.to_string())),
            ("count".to_owned(), Json::Num(1.0)),
        ]));
    }
    if items.is_empty() {
        return None;
    }
    Some(Json::Obj(vec![
        ("type".to_owned(), Json::Str(title.to_owned())),
        ("items".to_owned(), Json::Arr(items)),
    ]))
}

pub fn build_chercio_item_set_json(build: &MatchBuild) -> Json {
    let champ = &CHAMPIONS[build.champ_id];
    let title = format!("Chercio · {} ({})", champ.en, role_short(build.role));
    let mut blocks = Vec::new();
    let ward = if build.role == Role::Support {
        3364 // Oracle Lens
    } else {
        3340 // Stealth Ward
    };
    if let Some(b) = make_item_block("Starter", &[build.starter, 2003, 2055, ward]) {
        blocks.push(b);
    }
    if let Some(sup) = build.support_item {
        if let Some(b) = make_item_block(
            "Support Quest & Core",
            &[sup.id, build.core[0].id, build.core[1].id, build.boots.id],
        ) {
            blocks.push(b);
        }
    } else if let Some(b) = make_item_block(
        "Core & Boots",
        &[build.core[0].id, build.core[1].id, build.boots.id],
    ) {
        blocks.push(b);
    }
    let sit_ids: Vec<u32> = build.situational.iter().map(|i| i.id).collect();
    if let Some(b) = make_item_block("Full Build", &sit_ids) {
        blocks.push(b);
    }
    let mut counter_ids: Vec<u32> = build.early_alerts.iter().map(|i| i.id).collect();
    counter_ids.extend(build.swaps.iter().map(|i| i.id));
    if let Some(b) = make_item_block("Counter & Swaps", &counter_ids) {
        blocks.push(b);
    }
    Json::Obj(vec![
        ("uid".to_owned(), Json::Str(CHERCIO_ITEM_SET_UID.to_owned())),
        ("title".to_owned(), Json::Str(title)),
        ("type".to_owned(), Json::Str("custom".to_owned())),
        ("map".to_owned(), Json::Str("any".to_owned())),
        ("mode".to_owned(), Json::Str("any".to_owned())),
        ("sortrank".to_owned(), Json::Num(0.0)),
        (
            "associatedChampions".to_owned(),
            Json::Arr(vec![Json::Num(f64::from(champ.key))]),
        ),
        ("associatedMaps".to_owned(), Json::Arr(Vec::new())),
        ("blocks".to_owned(), Json::Arr(blocks)),
    ])
}

pub fn merge_item_sets_payload(
    existing_json: Option<&str>,
    account_id: u64,
    now_ms: u64,
    build: &MatchBuild,
) -> String {
    let parsed = existing_json.and_then(Json::parse);
    let resolved_account = parsed
        .as_ref()
        .and_then(|d| d.get("accountId"))
        .and_then(Json::as_u64)
        .unwrap_or(account_id);
    let mut sets = vec![build_chercio_item_set_json(build)];
    if let Some(arr) = parsed
        .as_ref()
        .and_then(|d| d.get("itemSets"))
        .and_then(Json::as_arr)
    {
        for entry in arr {
            let uid = entry.get("uid").and_then(Json::as_str);
            if uid != Some(CHERCIO_ITEM_SET_UID) {
                sets.push(entry.clone());
            }
        }
    }
    Json::Obj(vec![
        ("accountId".to_owned(), Json::Num(resolved_account as f64)),
        ("timestamp".to_owned(), Json::Num(now_ms as f64)),
        ("itemSets".to_owned(), Json::Arr(sets)),
    ])
    .to_json_string()
}

fn import_runes(lf: &Lockfile, build: &MatchBuild) -> bool {
    let pages_body = lcu_request(lf, "GET", "/lol-perks/v1/pages", None, MAX_API_BYTES, 4)
        .filter(|(s, _)| (200..300).contains(s))
        .map(|(_, b)| b);
    if let Some(body) = &pages_body
        && let Some(old_id) = find_existing_chercio_page(body)
    {
        let _ = lcu_request(
            lf,
            "DELETE",
            &format!("/lol-perks/v1/pages/{old_id}"),
            None,
            MAX_SESSION_BYTES,
            4,
        );
    }
    let payload = build_rune_page_json(build);
    if let Some((status, _)) = lcu_request(
        lf,
        "POST",
        "/lol-perks/v1/pages",
        Some(&payload),
        MAX_SESSION_BYTES,
        4,
    ) && (200..300).contains(&status)
    {
        return true;
    }
    // Rune slots may be full — retry once after replacing an editable user page.
    let retry_body = lcu_request(lf, "GET", "/lol-perks/v1/pages", None, MAX_API_BYTES, 4)
        .filter(|(s, _)| (200..300).contains(s))
        .map(|(_, b)| b)
        .or(pages_body);
    if let Some(body) = retry_body
        && let Some(rep_id) = find_replaceable_rune_page(&body)
    {
        let _ = lcu_request(
            lf,
            "DELETE",
            &format!("/lol-perks/v1/pages/{rep_id}"),
            None,
            MAX_SESSION_BYTES,
            4,
        );
        if let Some((status, _)) = lcu_request(
            lf,
            "POST",
            "/lol-perks/v1/pages",
            Some(&payload),
            MAX_SESSION_BYTES,
            4,
        ) {
            return (200..300).contains(&status);
        }
    }
    false
}

fn import_item_set(lf: &Lockfile, build: &MatchBuild) -> bool {
    let Some((200..=299, summ_body)) = lcu_request(
        lf,
        "GET",
        "/lol-summoner/v1/current-summoner",
        None,
        MAX_SESSION_BYTES,
        4,
    ) else {
        return false;
    };
    let Some(summ_doc) = Json::parse(&summ_body) else {
        return false;
    };
    let Some(summoner_id) = summ_doc.get("summonerId").and_then(Json::as_u64) else {
        return false;
    };
    let account_id = summ_doc
        .get("accountId")
        .and_then(Json::as_u64)
        .unwrap_or(0);
    let sets_path = format!("/lol-item-sets/v1/item-sets/{summoner_id}/sets");
    let existing = match lcu_request(lf, "GET", &sets_path, None, MAX_API_BYTES, 4) {
        Some((200..=299, body)) => Some(body),
        Some((404, _)) => None,
        _ => return false,
    };
    let merged = merge_item_sets_payload(existing.as_deref(), account_id, now_unix_ms(), build);
    lcu_request(lf, "PUT", &sets_path, Some(&merged), MAX_API_BYTES, 4)
        .is_some_and(|(s, _)| (200..300).contains(&s))
}

fn summoner_spell_id(spell: SummonerSpell) -> u64 {
    match spell {
        SummonerSpell::Flash => 4,
        SummonerSpell::Teleport => 12,
        SummonerSpell::Ignite => 14,
        SummonerSpell::Smite => 11,
        SummonerSpell::Barrier => 21,
        SummonerSpell::Heal => 7,
        SummonerSpell::Exhaust => 3,
        SummonerSpell::Cleanse => 1,
        SummonerSpell::Ghost => 6,
    }
}

pub fn build_spells_payload(summoners: [SummonerSpell; 2], swap_spells: bool) -> String {
    let (d_spell, f_spell) = if swap_spells {
        (summoners[1], summoners[0])
    } else {
        (summoners[0], summoners[1])
    };
    format!(
        "{{\"spell1Id\":{},\"spell2Id\":{}}}",
        summoner_spell_id(d_spell),
        summoner_spell_id(f_spell)
    )
}

fn import_summoner_spells(
    lf: &Lockfile,
    build: &MatchBuild,
    swap_spells: bool,
) -> SpellsImportState {
    let Some((status, _)) = lcu_request(
        lf,
        "GET",
        "/lol-champ-select/v1/session",
        None,
        MAX_SESSION_BYTES,
        4,
    ) else {
        return SpellsImportState::Failed;
    };
    if status == 404 {
        return SpellsImportState::NotInChampSelect;
    }
    if !(200..300).contains(&status) {
        return SpellsImportState::Failed;
    }
    let payload = build_spells_payload(build.summoners, swap_spells);
    match lcu_request(
        lf,
        "PATCH",
        "/lol-champ-select/v1/session/my-selection",
        Some(&payload),
        MAX_SESSION_BYTES,
        4,
    ) {
        Some((200..=299, _)) => SpellsImportState::Imported,
        _ => SpellsImportState::Failed,
    }
}

pub fn import_build(
    build: &MatchBuild,
    swap_spells: bool,
) -> Result<LcuImportReport, LcuImportError> {
    let Some(lf) = read_lockfile() else {
        return Err(LcuImportError::ClientNotRunning);
    };
    let runes_ok = import_runes(&lf, build);
    let items_ok = import_item_set(&lf, build);
    let spells = import_summoner_spells(&lf, build, swap_spells);
    if !runes_ok && !items_ok && spells != SpellsImportState::Imported {
        return Err(LcuImportError::RequestFailed(
            "LCU rejected rune, item-set, and spell requests".to_owned(),
        ));
    }
    let detail = match (runes_ok, items_ok, spells) {
        (true, true, SpellsImportState::Imported) => None,
        (true, true, SpellsImportState::NotInChampSelect) => Some("not in champ select".to_owned()),
        (true, true, SpellsImportState::Failed) => Some("spells failed".to_owned()),
        (true, false, _) => Some("item set failed".to_owned()),
        (false, true, _) => Some("runes failed".to_owned()),
        (false, false, SpellsImportState::Imported) => Some("only spells imported".to_owned()),
        _ => None,
    };
    Ok(LcuImportReport {
        runes_ok,
        items_ok,
        spells,
        detail,
    })
}

fn fetch_champ_select_status(lf: &Lockfile) -> (LcuStatus, Option<LcuSnapshot>, u64) {
    let Some((status, body)) = lcu_request(
        lf,
        "GET",
        "/lol-champ-select/v1/session",
        None,
        MAX_SESSION_BYTES,
        2,
    ) else {
        return (LcuStatus::WaitingForClient, None, 4_000);
    };
    match status {
        200 => match parse_champ_select_json(&body) {
            Some(snap) => (LcuStatus::InChampSelect, Some(snap), 1_000),
            None => (LcuStatus::WaitingForClient, None, 4_000),
        },
        404 => match query_gameflow_phase(lf) {
            Some(GameflowPhase::InGame) => (LcuStatus::InGame, None, 15_000),
            _ => (LcuStatus::ConnectedIdle, None, 3_500),
        },
        _ => (LcuStatus::WaitingForClient, None, 4_000),
    }
}

fn query_gameflow_phase(lf: &Lockfile) -> Option<GameflowPhase> {
    let (status, body) = lcu_request(lf, "GET", "/lol-gameflow/v1/gameflow-phase", None, 4_096, 2)?;
    if !(200..300).contains(&status) {
        return None;
    }
    Some(parse_gameflow_phase(&body))
}

pub fn poll_once(prev_status: LcuStatus) -> (LcuStatus, Option<LcuSnapshot>, u64) {
    let Some(lf) = read_lockfile() else {
        return (LcuStatus::WaitingForClient, None, 5_000);
    };
    if prev_status == LcuStatus::InChampSelect {
        return fetch_champ_select_status(&lf);
    }
    match query_gameflow_phase(&lf) {
        Some(GameflowPhase::ChampSelect) => fetch_champ_select_status(&lf),
        Some(GameflowPhase::InGame) => (LcuStatus::InGame, None, 15_000),
        Some(GameflowPhase::MatchmakingOrReady) => (LcuStatus::ConnectedIdle, None, 2_000),
        Some(GameflowPhase::Idle) => (LcuStatus::ConnectedIdle, None, 4_000),
        None => (LcuStatus::WaitingForClient, None, 4_000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_and_rejects_bad_lockfiles() {
        let lf = parse_lockfile("LeagueClient:12345:54321:abc_DEF-123:https\n").unwrap();
        assert_eq!(lf.port, 54321);
        let dbg = format!("{lf:?}");
        assert!(!dbg.contains("abc_DEF-123"));
        assert!(dbg.contains("[REDACTED]"));

        assert!(parse_lockfile("").is_none());
        assert!(parse_lockfile("LeagueClient:12345:54321:secret").is_none());
        assert!(parse_lockfile("LeagueClient:12345:54321:secret:https:extra").is_none());
        assert!(parse_lockfile("LeagueClient:0:54321:secret:https").is_none());
        assert!(parse_lockfile("LeagueClient:12345:80:secret:https").is_none());
        assert!(parse_lockfile("LeagueClient:12345:70000:secret:https").is_none());
        assert!(parse_lockfile("LeagueClient:12345:54321::https").is_none());
        assert!(parse_lockfile("LeagueClient:12345:54321:has space:https").is_none());
        assert!(parse_lockfile("LeagueClient:12345:54321:secret:http").is_none());
    }

    #[test]
    fn base64_encodes_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(b"riot:secret"), "cmlvdDpzZWNyZXQ=");
    }

    #[test]
    fn parses_blue_and_red_champ_select_sessions_with_bans_and_hover() {
        // Blue side session with hover fallback for local player, duplicate pick/ban guard, and action bans
        let blue_json = r#"{
            "localPlayerCellId": 2,
            "myTeam": [
                {"cellId": 0, "team": 1, "assignedPosition": "top", "championId": 82, "championPickIntent": 0, "summonerId": 99999, "puuid": "ignore-me"},
                {"cellId": 1, "team": 1, "assignedPosition": "jungle", "championId": 91, "championPickIntent": 0},
                {"cellId": 2, "team": 1, "assignedPosition": "middle", "championId": 0, "championPickIntent": 103},
                {"cellId": 3, "team": 1, "assignedPosition": "bottom", "championId": 145, "championPickIntent": 0},
                {"cellId": 4, "team": 1, "assignedPosition": "utility", "championId": 117, "championPickIntent": 0}
            ],
            "theirTeam": [
                {"cellId": 5, "team": 2, "assignedPosition": "top", "championId": 86, "championPickIntent": 0},
                {"cellId": 6, "team": 2, "assignedPosition": "", "championId": 254, "championPickIntent": 0}
            ],
            "bans": {
                "myTeamBans": [238, 82, 238],
                "theirTeamBans": [157]
            },
            "actions": [
                [
                    {"type": "ban", "actorCellId": 0, "championId": 122, "completed": true},
                    {"type": "ban", "actorCellId": 5, "championId": 64, "completed": true},
                    {"type": "ban", "actorCellId": 6, "championId": 11, "completed": false},
                    {"type": "pick", "actorCellId": 2, "championId": 103, "completed": false}
                ]
            ]
        }"#;
        let blue = parse_champ_select_json(blue_json).unwrap();
        assert!(blue.blue);
        assert_eq!(blue.my_role, Some(Role::Mid));
        assert!(blue.my_role_assigned);
        assert_eq!(blue.my_champ, index(103)); // Ahri hover fallback
        assert!(!blue.my_locked);
        assert_eq!(blue.picks[0], index(82)); // Blue Top Mordekaiser
        assert_eq!(blue.picks[1], index(91)); // Blue JG Talon
        assert_eq!(blue.picks[2], None); // Local player only hovering
        assert_eq!(blue.picks[3], index(145)); // Blue Bot Kai'Sa
        assert_eq!(blue.picks[4], index(117)); // Blue Sup Lulu
        assert_eq!(blue.picks[5], index(86)); // Red Top Garen
        assert_eq!(blue.picks[6], index(254)); // Red inferred Jungle Vi
        // Blue bans: 238 (Zed), 122 (Darius) — 82 skipped (picked), duplicate 238 skipped
        assert_eq!(blue.bans[0], index(238));
        assert_eq!(blue.bans[1], index(122));
        assert_eq!(blue.bans[2], None);
        // Red bans: 157 (Yasuo), 64 (Lee Sin) — 11 skipped (incomplete)
        assert_eq!(blue.bans[5], index(157));
        assert_eq!(blue.bans[6], index(64));
        assert_eq!(blue.bans[7], None);

        // Red side session where local player has locked championId overriding hover
        let red_json = r#"{
            "localPlayerCellId": 8,
            "myTeam": [
                {"cellId": 8, "team": 2, "assignedPosition": "bot", "championId": 222, "championPickIntent": 145}
            ],
            "theirTeam": [
                {"cellId": 0, "team": 1, "assignedPosition": "support", "championId": 412, "championPickIntent": 0},
                {"cellId": 1, "team": 1, "assignedPosition": "", "championId": 51, "championPickIntent": 0},
                {"cellId": 2, "team": 1, "assignedPosition": "", "championId": 64, "championPickIntent": 0}
            ],
            "bans": {
                "myTeamBans": [238],
                "theirTeamBans": [157]
            },
            "actions": [
                [{"type": "pick", "actorCellId": 8, "championId": 222, "completed": true, "isInProgress": false}]
            ]
        }"#;
        let red = parse_champ_select_json(red_json).unwrap();
        assert!(!red.blue);
        assert_eq!(red.my_role, Some(Role::Bottom));
        assert!(red.my_role_assigned);
        assert_eq!(red.my_champ, index(222)); // Locked Jinx overrides Kai'Sa hover
        assert!(red.my_locked);
        assert_eq!(red.picks[8], index(222)); // Red Bot
        assert_eq!(red.picks[4], index(412)); // Blue Support Thresh
        assert_eq!(red.picks[3], index(51)); // Blue inferred Bot Caitlyn
        assert_eq!(red.picks[1], index(64)); // Blue inferred Jungle Lee Sin
        assert_eq!(red.bans[5], index(238)); // Red ban (myTeam on Red)
        assert_eq!(red.bans[0], index(157)); // Blue ban (theirTeam vs Red)
    }

    #[test]
    fn infers_role_from_smite_and_champ_when_position_empty() {
        let smite_json = r#"{
            "localPlayerCellId": 0,
            "myTeam": [
                {"cellId": 0, "team": 1, "assignedPosition": "", "championId": 0, "championPickIntent": 0, "spell1Id": 4, "spell2Id": 11}
            ],
            "theirTeam": [],
            "bans": {"myTeamBans": [], "theirTeamBans": []},
            "actions": [
                [{"type": "pick", "actorCellId": 0, "championId": 91, "completed": false, "isInProgress": true}]
            ]
        }"#;
        let snap = parse_champ_select_json(smite_json).unwrap();
        assert_eq!(snap.my_role, Some(Role::Jungle));
        assert!(!snap.my_role_assigned);
        assert_eq!(snap.my_champ, index(91)); // Hovering Talon in active pick action
        assert!(!snap.my_locked);
        assert!(snap.is_my_turn);
        assert!(!snap.my_turn_ban);
        assert_eq!(snap.picks[1], None); // Not locked yet

        let champ_infer_json = r#"{
            "localPlayerCellId": 0,
            "myTeam": [
                {"cellId": 0, "team": 1, "assignedPosition": "", "championId": 145, "spell1Id": 4, "spell2Id": 21}
            ],
            "theirTeam": [],
            "bans": {"myTeamBans": [], "theirTeamBans": []},
            "actions": []
        }"#;
        let inferred = parse_champ_select_json(champ_infer_json).unwrap();
        assert_eq!(inferred.my_role, Some(Role::Bottom));
        assert!(!inferred.my_role_assigned);
        assert!(inferred.my_locked);
        assert_eq!(inferred.picks[3], index(145)); // Blue Bot slot
    }

    #[test]
    fn builds_summoner_spells_payload_with_explicit_swap() {
        let on_d = build_spells_payload([SummonerSpell::Flash, SummonerSpell::Ignite], false);
        assert_eq!(on_d, r#"{"spell1Id":4,"spell2Id":14}"#);

        let on_f = build_spells_payload([SummonerSpell::Flash, SummonerSpell::Barrier], true);
        assert_eq!(on_f, r#"{"spell1Id":21,"spell2Id":4}"#);

        let ghost_smite = build_spells_payload([SummonerSpell::Ghost, SummonerSpell::Smite], false);
        assert_eq!(ghost_smite, r#"{"spell1Id":6,"spell2Id":11}"#);

        let smite_ghost = build_spells_payload([SummonerSpell::Ghost, SummonerSpell::Smite], true);
        assert_eq!(smite_ghost, r#"{"spell1Id":11,"spell2Id":6}"#);
    }

    #[test]
    fn builds_valid_rune_page_payload() {
        let draft = draft_core::Draft::example();
        let kaisa = index(145).unwrap();
        let build = draft.recommend_build(true, Role::Bottom, kaisa, None);
        let raw = build_rune_page_json(&build);
        let doc = Json::parse(&raw).unwrap();
        assert_eq!(
            doc.get("name").and_then(Json::as_str),
            Some("Chercio: Kai'Sa")
        );
        assert_eq!(doc.get("current").and_then(Json::as_bool), Some(true));
        assert_eq!(
            doc.get("primaryStyleId").and_then(Json::as_u64),
            Some(u64::from(build.rune_page.primary_tree))
        );
        assert_eq!(
            doc.get("subStyleId").and_then(Json::as_u64),
            Some(u64::from(build.rune_page.secondary_tree))
        );
        let perks = doc.get("selectedPerkIds").and_then(Json::as_arr).unwrap();
        assert_eq!(perks.len(), 9);
        assert_eq!(
            perks[6].as_u64(),
            Some(u64::from(offense_shard_id(build.rune_page.shards.0)))
        );
        assert_eq!(
            perks[7].as_u64(),
            Some(u64::from(flex_shard_id(build.rune_page.shards.1)))
        );
        assert_eq!(
            perks[8].as_u64(),
            Some(u64::from(defense_shard_id(build.rune_page.shards.2)))
        );
    }

    #[test]
    fn selects_chercio_or_editable_rune_page_for_replacement() {
        let pages = r#"[
            {"id": 1, "name": "Preset: Precision", "isEditable": false, "isDeletable": false, "current": true},
            {"id": 2, "name": "My Main Page", "isEditable": true, "isDeletable": true, "current": false},
            {"id": 3, "name": "Chercio: Ahri", "isEditable": true, "isDeletable": true, "current": false},
            {"id": 4, "name": "Active Custom", "isEditable": true, "isDeletable": true, "current": true}
        ]"#;
        assert_eq!(find_existing_chercio_page(pages), Some(3));
        assert_eq!(find_replaceable_rune_page(pages), Some(4));

        let preset_only = r#"[
            {"id": 10, "name": "Preset: Resolve", "isEditable": false, "isDeletable": false, "current": true}
        ]"#;
        assert_eq!(find_existing_chercio_page(preset_only), None);
        assert_eq!(find_replaceable_rune_page(preset_only), None);
    }

    #[test]
    fn upserts_chercio_item_set_preserving_user_sets() {
        let draft = draft_core::Draft::example();
        let kaisa = index(145).unwrap();
        let build = draft.recommend_build(true, Role::Bottom, kaisa, None);
        let existing = r#"{
            "accountId": 999888,
            "timestamp": 1000,
            "itemSets": [
                {"uid": "chercio-match-build", "title": "Chercio · Old", "blocks": []},
                {"uid": "user-custom-1", "title": "My Jungle Page", "type": "custom", "blocks": []}
            ]
        }"#;
        let merged = merge_item_sets_payload(Some(existing), 123, 5000, &build);
        let doc = Json::parse(&merged).unwrap();
        assert_eq!(doc.get("accountId").and_then(Json::as_u64), Some(999888));
        assert_eq!(doc.get("timestamp").and_then(Json::as_u64), Some(5000));
        let sets = doc.get("itemSets").and_then(Json::as_arr).unwrap();
        assert_eq!(sets.len(), 2);
        assert_eq!(
            sets[0].get("uid").and_then(Json::as_str),
            Some(CHERCIO_ITEM_SET_UID)
        );
        assert_eq!(
            sets[0].get("title").and_then(Json::as_str),
            Some("Chercio · Kai'Sa (Bot)")
        );
        let assoc = sets[0]
            .get("associatedChampions")
            .and_then(Json::as_arr)
            .unwrap();
        assert_eq!(assoc[0].as_u64(), Some(145)); // Riot numeric key for Kai'Sa
        let blocks = sets[0].get("blocks").and_then(Json::as_arr).unwrap();
        assert!(blocks.len() >= 3);
        let starter_items = blocks[0].get("items").and_then(Json::as_arr).unwrap();
        assert_eq!(
            starter_items[0].get("id").and_then(Json::as_str),
            Some(build.starter.to_string().as_str())
        );
        assert_eq!(
            sets[1].get("uid").and_then(Json::as_str),
            Some("user-custom-1")
        );
        assert_eq!(
            sets[1].get("title").and_then(Json::as_str),
            Some("My Jungle Page")
        );
    }

    #[test]
    fn parses_gameflow_phases() {
        assert_eq!(
            parse_gameflow_phase("\"ChampSelect\""),
            GameflowPhase::ChampSelect
        );
        assert_eq!(
            parse_gameflow_phase("\"InProgress\""),
            GameflowPhase::InGame
        );
        assert_eq!(parse_gameflow_phase("\"GameStart\""), GameflowPhase::InGame);
        assert_eq!(parse_gameflow_phase("\"Reconnect\""), GameflowPhase::InGame);
        assert_eq!(
            parse_gameflow_phase("\"ReadyCheck\""),
            GameflowPhase::MatchmakingOrReady
        );
        assert_eq!(
            parse_gameflow_phase("\"Matchmaking\""),
            GameflowPhase::MatchmakingOrReady
        );
        assert_eq!(parse_gameflow_phase("\"Lobby\""), GameflowPhase::Idle);
        assert_eq!(parse_gameflow_phase("not json"), GameflowPhase::Idle);
    }

    #[test]
    fn support_item_set_includes_oracle_lens_and_quest_upgrade() {
        let draft = draft_core::Draft::example();
        let lulu = index(117).unwrap();
        let build = draft.recommend_build(true, Role::Support, lulu, None);
        assert_eq!(build.starter, 3865);
        assert_eq!(build.support_item.map(|s| s.id), Some(3870));

        let set = build_chercio_item_set_json(&build);
        let blocks = set.get("blocks").and_then(Json::as_arr).unwrap();
        let starter_items = blocks[0].get("items").and_then(Json::as_arr).unwrap();
        let starter_ids: Vec<&str> = starter_items
            .iter()
            .filter_map(|it| it.get("id").and_then(Json::as_str))
            .collect();
        assert!(starter_ids.contains(&"3865"));
        assert!(starter_ids.contains(&"3364")); // Oracle Lens for Support
        assert!(!starter_ids.contains(&"3340"));

        assert_eq!(
            blocks[1].get("type").and_then(Json::as_str),
            Some("Support Quest & Core")
        );
        let core_items = blocks[1].get("items").and_then(Json::as_arr).unwrap();
        assert_eq!(
            core_items[0].get("id").and_then(Json::as_str),
            Some("3870") // Dream Maker
        );
    }
}
