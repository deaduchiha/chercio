use draft_core::{CHAMPIONS, CoreBuildSample, ObservedCore, index, item_info, rune_tree_info};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};

fn checksum(data: &str) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(data.as_bytes()) {
        write!(&mut hex, "{byte:02x}").unwrap();
    }
    hex
}

pub fn parse(text: &str) -> Option<CoreBuildSample> {
    let (digest, body) = text.split_once('\n')?;
    if checksum(body) != digest {
        return None;
    }
    let mut lines = body.lines();
    let mut head = lines.next()?.split_ascii_whitespace();
    let version = head.next()?;
    if !matches!(version, "CHERCIO_BUILDS1" | "CHERCIO_BUILDS2") || head.next()? != "16.24" {
        return None;
    }
    let region = head.next()?;
    if !matches!(region, "EUROPE" | "AMERICAS" | "ASIA" | "SEA") {
        return None;
    }
    let matches = head.next()?.parse::<u32>().ok()?;
    if head.next().is_some() || !(1..=1_000_000).contains(&matches) {
        return None;
    }
    let mut by_champ_role = vec![[None; 5]; CHAMPIONS.len()];
    if version == "CHERCIO_BUILDS2" {
        for line in lines {
            let mut fields = line.split_ascii_whitespace();
            let champ_key: u16 = fields.next()?.parse().ok()?;
            let id = index(champ_key)?;
            let role_idx: usize = fields.next()?.parse().ok()?;
            if role_idx >= 5 || by_champ_role[id][role_idx].is_some() {
                return None;
            }
            let games: u32 = fields.next()?.parse().ok()?;
            let item1: u32 = fields.next()?.parse().ok()?;
            let item2: u32 = fields.next()?.parse().ok()?;
            let item3: u32 = fields.next()?.parse().ok()?;
            let boots: u32 = fields.next()?.parse().ok()?;
            let keystone: u32 = fields.next()?.parse().ok()?;
            let sec_tree: u32 = fields.next()?.parse().ok()?;
            if fields.next().is_some()
                || games == 0
                || item1 == item2
                || item_info(item1).is_none()
                || item_info(item2).is_none()
                || (item3 != 0 && item_info(item3).is_none())
                || (boots != 0 && item_info(boots).is_none())
                || (sec_tree != 0 && rune_tree_info(sec_tree).is_none())
            {
                return None;
            }
            by_champ_role[id][role_idx] = Some(ObservedCore {
                games,
                item1,
                item2,
                item3,
                boots,
                keystone,
                sec_tree,
            });
        }
    } else {
        for line in lines {
            let mut fields = line.split_ascii_whitespace();
            let champ_key: u16 = fields.next()?.parse().ok()?;
            let id = index(champ_key)?;
            let role_idx = CHAMPIONS[id]
                .rates
                .iter()
                .enumerate()
                .max_by_key(|(_, r)| *r)
                .map_or(0, |(idx, _)| idx);
            if by_champ_role[id][role_idx].is_some() {
                return None;
            }
            let games: u32 = fields.next()?.parse().ok()?;
            let item1: u32 = fields.next()?.parse().ok()?;
            let item2: u32 = fields.next()?.parse().ok()?;
            let keystone: u32 = fields.next()?.parse().ok()?;
            if fields.next().is_some()
                || games == 0
                || item1 == item2
                || item_info(item1).is_none()
                || item_info(item2).is_none()
            {
                return None;
            }
            by_champ_role[id][role_idx] = Some(ObservedCore {
                games,
                item1,
                item2,
                item3: 0,
                boots: 0,
                keystone,
                sec_tree: 0,
            });
        }
    }
    Some(CoreBuildSample {
        matches,
        region: region.to_owned(),
        by_champ_role,
    })
}

fn read(path: &Path) -> Option<CoreBuildSample> {
    let mut text = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(262_145)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() > 262_144 {
        return None;
    }
    parse(&text)
}

pub fn is_stale(max_age_secs: u64) -> bool {
    let Some(path) = std::env::home_dir().map(|h| h.join(".chercio/builds.pack")) else {
        return false;
    };
    let Ok(meta) = std::fs::metadata(path) else {
        return true;
    };
    let Ok(modified) = meta.modified() else {
        return true;
    };
    modified
        .elapsed()
        .is_ok_and(|age| age.as_secs() >= max_age_secs)
}

pub fn save_verified(text: &str) -> Option<CoreBuildSample> {
    let parsed = parse(text)?;
    let dir = std::env::home_dir()?.join(".chercio");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("builds.pack");
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text.as_bytes()).ok()?;
    if path.exists() {
        let _ = std::fs::copy(&path, path.with_extension("previous"));
    }
    std::fs::rename(&tmp, &path).ok()?;
    Some(parsed)
}

pub fn load() -> Option<CoreBuildSample> {
    let path = std::env::home_dir()?.join(".chercio/builds.pack");
    if !path.exists() {
        return read(&path.with_extension("previous"));
    }
    read(&path).or_else(|| {
        eprintln!("Rejected builds pack. Checking previous cache.");
        read(&path.with_extension("previous"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use draft_core::Role;

    #[test]
    fn valid_and_tampered_build_packs() {
        // v2 per-(champion, role) pack separates Talon Jungle vs Talon Mid cleanly
        let body_v2 = "\
CHERCIO_BUILDS2 16.24 EUROPE 84
91 1 20 3179 6699 2520 3009 8021 8300
91 2 18 6698 3142 6694 3158 8112 8200
";
        let pack_v2 = format!("{}\n{body_v2}", checksum(body_v2));
        let parsed_v2 = parse(&pack_v2).expect("valid v2 pack should parse");
        let talon = index(91).unwrap();
        let jg = parsed_v2.get(talon, Role::Jungle).unwrap();
        assert_eq!(jg.games, 20);
        assert_eq!(jg.item1, 3179);
        assert_eq!(jg.item2, 6699);
        assert_eq!(jg.item3, 2520);
        assert_eq!(jg.boots, 3009);
        assert_eq!(jg.keystone, 8021);
        assert_eq!(jg.sec_tree, 8300);

        let mid = parsed_v2.get(talon, Role::Mid).unwrap();
        assert_eq!(mid.item1, 6698);
        assert_eq!(mid.item2, 3142);
        assert_eq!(mid.keystone, 8112);
        assert!(parsed_v2.get(talon, Role::Top).is_none());

        // Backward-compatible v1 pack still parses into primary role
        let body_v1 = "CHERCIO_BUILDS1 16.24 EUROPE 42\n145 12 6672 3124 8008\n";
        let pack_v1 = format!("{}\n{body_v1}", checksum(body_v1));
        let parsed_v1 = parse(&pack_v1).expect("valid v1 pack should parse");
        let kaisa = index(145).unwrap();
        let obs = parsed_v1.get(kaisa, Role::Bottom).unwrap();
        assert_eq!(obs.games, 12);
        assert_eq!(obs.item1, 6672);
        assert_eq!(obs.item2, 3124);
        assert_eq!(obs.keystone, 8008);

        // Tamper / invalid checks
        assert!(parse(&pack_v2.replace("EUROPE", "ASIA")).is_none());
        let bad_patch = body_v2.replace("16.24", "16.23");
        assert!(parse(&format!("{}\n{bad_patch}", checksum(&bad_patch))).is_none());
        let bad_item = body_v2.replace("3179", "99999");
        assert!(parse(&format!("{}\n{bad_item}", checksum(&bad_item))).is_none());
        let bad_role = body_v2.replace("91 1 20", "91 5 20");
        assert!(parse(&format!("{}\n{bad_role}", checksum(&bad_role))).is_none());
        let bad_tree = body_v2.replace("8300", "9999");
        assert!(parse(&format!("{}\n{bad_tree}", checksum(&bad_tree))).is_none());
    }
}
