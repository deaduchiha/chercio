use crate::player::json::Json;
use draft_core::{CHAMPIONS, Role, index};
use std::{
    fmt,
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
};

const MAX_LOCKFILE_BYTES: u64 = 512;
const MAX_SESSION_BYTES: usize = 262_144;
const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LcuStatus {
    #[default]
    Disabled,
    WaitingForClient,
    ConnectedIdle,
    InChampSelect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LcuSnapshot {
    pub blue: bool,
    pub my_role: Option<Role>,
    pub my_champ: Option<usize>,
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
        "jungle" => Some(Role::Jungle),
        "middle" | "mid" => Some(Role::Mid),
        "bottom" | "bot" => Some(Role::Bottom),
        "utility" | "support" => Some(Role::Support),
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

fn place_side_picks(team: &[Json], blue_side: bool, picks: &mut [Option<usize>; 10]) {
    let base = if blue_side { 0 } else { 5 };
    let mut deferred = Vec::new();
    for entry in team {
        let Some(champ_id) = champ_from_json(entry, "championId") else {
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
                continue;
            }
        }
        deferred.push(champ_id);
    }
    for champ_id in deferred {
        if picks.contains(&Some(champ_id)) {
            continue;
        }
        if let Some(slot) = (base..base + 5).find(|&s| picks[s].is_none()) {
            picks[slot] = Some(champ_id);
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

    let mut picks = [None; 10];
    place_side_picks(my_team, blue, &mut picks);
    place_side_picks(their_team, !blue, &mut picks);

    let mut my_role = None;
    let mut my_champ = None;
    if let Some(cell) = local_cell {
        for entry in my_team {
            if entry.get("cellId").and_then(Json::as_i64) == Some(cell) {
                my_role = entry
                    .get("assignedPosition")
                    .and_then(Json::as_str)
                    .and_then(parse_role);
                my_champ = champ_from_json(entry, "championId")
                    .or_else(|| champ_from_json(entry, "championPickIntent"));
                break;
            }
        }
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
        my_champ,
        picks,
        bans,
    })
}

pub fn poll_once() -> (LcuStatus, Option<LcuSnapshot>) {
    let Some(lf) = read_lockfile() else {
        return (LcuStatus::WaitingForClient, None);
    };
    let bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let url = format!("https://127.0.0.1:{}/lol-champ-select/v1/session", lf.port);
    let max_size = MAX_SESSION_BYTES.to_string();
    let creds = format!("riot:{}", lf.password);
    let auth_b64 = base64_encode(creds.as_bytes());
    let config_stdin = format!(
        "header = \"Authorization: Basic {auth_b64}\"\nheader = \"Accept: application/json\"\n"
    );

    let Ok(mut child) = Command::new(bin)
        .args([
            "--silent",
            "--insecure",
            "--noproxy",
            "127.0.0.1",
            "--connect-timeout",
            "2",
            "--max-time",
            "3",
            "--max-filesize",
            &max_size,
            "--config",
            "-",
            "--write-out",
            "\n%{http_code}",
            &url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return (LcuStatus::WaitingForClient, None);
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config_stdin.as_bytes());
    }
    let Ok(output) = child.wait_with_output() else {
        return (LcuStatus::WaitingForClient, None);
    };
    if !output.status.success() {
        return (LcuStatus::WaitingForClient, None);
    }
    let Ok(text) = String::from_utf8(output.stdout) else {
        return (LcuStatus::WaitingForClient, None);
    };
    let Some((body, code_str)) = text.rsplit_once('\n') else {
        return (LcuStatus::WaitingForClient, None);
    };
    let Ok(status) = code_str.trim().parse::<u16>() else {
        return (LcuStatus::WaitingForClient, None);
    };
    match status {
        200 => match parse_champ_select_json(body) {
            Some(snap) => (LcuStatus::InChampSelect, Some(snap)),
            None => (LcuStatus::WaitingForClient, None),
        },
        404 => (LcuStatus::ConnectedIdle, None),
        _ => (LcuStatus::WaitingForClient, None),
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
        assert_eq!(blue.my_champ, index(103)); // Ahri hover fallback
        assert_eq!(blue.picks[0], index(82)); // Blue Top Mordekaiser
        assert_eq!(blue.picks[1], index(91)); // Blue JG Talon
        assert_eq!(blue.picks[2], None); // Local player only hovering
        assert_eq!(blue.picks[3], index(145)); // Blue Bot Kai'Sa
        assert_eq!(blue.picks[4], index(117)); // Blue Sup Lulu
        assert_eq!(blue.picks[5], index(86)); // Red Top Garen
        assert_eq!(blue.picks[6], index(254)); // Red fallback slot Vi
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
                {"cellId": 0, "team": 1, "assignedPosition": "support", "championId": 412, "championPickIntent": 0}
            ],
            "bans": {
                "myTeamBans": [238],
                "theirTeamBans": [157]
            },
            "actions": []
        }"#;
        let red = parse_champ_select_json(red_json).unwrap();
        assert!(!red.blue);
        assert_eq!(red.my_role, Some(Role::Bottom));
        assert_eq!(red.my_champ, index(222)); // Locked Jinx overrides Kai'Sa hover
        assert_eq!(red.picks[8], index(222)); // Red Bot
        assert_eq!(red.picks[4], index(412)); // Blue Support Thresh
        assert_eq!(red.bans[5], index(238)); // Red ban (myTeam on Red)
        assert_eq!(red.bans[0], index(157)); // Blue ban (theirTeam vs Red)
    }
}
