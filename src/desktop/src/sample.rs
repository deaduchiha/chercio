use draft_core::{CHAMPIONS, Sample, index};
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
fn parse(text: &str) -> Option<Sample> {
    let (digest, body) = text.split_once('\n')?;
    if checksum(body) != digest {
        return None;
    }
    let mut lines = body.lines();
    let mut head = lines.next()?.split_ascii_whitespace();
    if head.next()? != "CHERCIO1" || head.next()? != "16.24" {
        return None;
    }
    let region = head.next()?;
    if !matches!(region, "EUROPE" | "AMERICAS" | "ASIA" | "SEA") {
        return None;
    }
    let matches = head.next()?.parse::<u32>().ok()?;
    if head.next().is_some() || !(100..=1_000_000).contains(&matches) {
        return None;
    }
    let mut data = vec![None; CHAMPIONS.len()];
    let mut totals = [0u32; 5];
    for line in lines {
        let mut fields = line.split_ascii_whitespace();
        let id = index(fields.next()?.parse().ok()?)?;
        if data[id].is_some() {
            return None;
        }
        let mut rates = [0; 5];
        for (role, n) in rates.iter_mut().enumerate() {
            *n = fields.next()?.parse().ok()?;
            if *n > matches {
                return None;
            }
            totals[role] += *n;
        }
        if fields.next().is_some() || rates.iter().sum::<u32>() > matches {
            return None;
        }
        data[id] = Some(rates);
    }
    if totals != [matches * 2; 5] {
        return None;
    }
    Some(Sample {
        matches,
        region: region.to_string(),
        counts: data.into_iter().collect::<Option<_>>()?,
    })
}
fn read(path: &Path) -> Option<Sample> {
    let mut text = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(65537)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() > 65536 {
        return None;
    }
    parse(&text)
}
pub fn load() -> Option<Sample> {
    let path = std::env::home_dir()?.join(".chercio/matches.pack");
    if !path.exists() {
        return read(&path.with_extension("previous"));
    }
    read(&path).or_else(|| {
        eprintln!("Rejected match pack. Checking previous cache.");
        read(&path.with_extension("previous"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_and_damaged_aggregates() {
        // Synthetic pipeline fixture, never bundled as recommendation data.
        let mut body = String::from("CHERCIO1 16.24 EUROPE 100\n");
        for (i, c) in CHAMPIONS.iter().enumerate() {
            body += &c.key.to_string();
            for r in 0..5 {
                body += if i < 10 && i % 5 == r { " 100" } else { " 0" };
            }
            body += "\n";
        }
        let pack = |b: &str| format!("{}\n{b}", checksum(b));
        assert_eq!(parse(&pack(&body)).unwrap().counts[0][0], 100);
        assert!(parse(&pack(&body.replace("16.24", "16.23"))).is_none());
        assert!(parse(&pack(&body.replace(" 100 ", " 99 "))).is_none());
        assert!(parse(&pack(&body).replace("EUROPE", "SEA")).is_none());
    }
}
