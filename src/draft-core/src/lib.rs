#![forbid(unsafe_code)]
// Synthetic practice data. IDs are indices into this fixed roster.
pub struct Champion {
    pub en: &'static str,
    pub fa: &'static str,
    protect: i32,
    dive: i32,
    range: i32,
    comfort: i32,
}
pub const CHAMPIONS: [Champion; 16] = [
    Champion {
        en: "Jinx",
        fa: "جینکس",
        protect: 0,
        dive: 0,
        range: 3,
        comfort: 3,
    },
    Champion {
        en: "Kai’Sa",
        fa: "کایسا",
        protect: 0,
        dive: 2,
        range: 1,
        comfort: 2,
    },
    Champion {
        en: "Samira",
        fa: "سمیرا",
        protect: 0,
        dive: 3,
        range: 0,
        comfort: 2,
    },
    Champion {
        en: "Braum",
        fa: "براوم",
        protect: 3,
        dive: 0,
        range: 0,
        comfort: 0,
    },
    Champion {
        en: "Lulu",
        fa: "لولو",
        protect: 3,
        dive: 0,
        range: 1,
        comfort: 0,
    },
    Champion {
        en: "Vi",
        fa: "وای",
        protect: 0,
        dive: 3,
        range: 0,
        comfort: 0,
    },
    Champion {
        en: "Leona",
        fa: "لئونا",
        protect: 1,
        dive: 3,
        range: 0,
        comfort: 0,
    },
    Champion {
        en: "Ashe",
        fa: "اش",
        protect: 1,
        dive: 0,
        range: 3,
        comfort: 1,
    },
    Champion {
        en: "Garen",
        fa: "گارن",
        protect: 0,
        dive: 1,
        range: 0,
        comfort: 0,
    },
    Champion {
        en: "Ahri",
        fa: "آری",
        protect: 0,
        dive: 1,
        range: 2,
        comfort: 0,
    },
    Champion {
        en: "Caitlyn",
        fa: "کیتلین",
        protect: 0,
        dive: 0,
        range: 3,
        comfort: 1,
    },
    Champion {
        en: "Rakan",
        fa: "راکان",
        protect: 2,
        dive: 3,
        range: 0,
        comfort: 0,
    },
    Champion {
        en: "Jhin",
        fa: "جین",
        protect: 0,
        dive: 0,
        range: 2,
        comfort: 1,
    },
    Champion {
        en: "Ezreal",
        fa: "ازریل",
        protect: 0,
        dive: 1,
        range: 3,
        comfort: 1,
    },
    Champion {
        en: "Nautilus",
        fa: "ناتیلوس",
        protect: 1,
        dive: 3,
        range: 0,
        comfort: 0,
    },
    Champion {
        en: "Ornn",
        fa: "اورن",
        protect: 2,
        dive: 1,
        range: 0,
        comfort: 0,
    },
];
pub const POOL: [usize; 7] = [0, 1, 2, 7, 10, 12, 13];
pub type Bans = [bool; CHAMPIONS.len()];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft([Option<usize>; 10]);
pub const FIXTURE: Draft = Draft([
    Some(3),
    Some(4),
    Some(8),
    Some(9),
    None,
    Some(5),
    Some(6),
    Some(10),
    Some(11),
    None,
]);
#[derive(Debug, PartialEq, Eq)]
pub struct Recommendation {
    pub id: usize,
    pub score: i32,
    pub protected: bool,
    pub pressured: bool,
}
impl Draft {
    pub fn picks(&self) -> &[Option<usize>; 10] {
        &self.0
    }
    pub fn set_pick(&mut self, slot: usize, id: Option<usize>) -> bool {
        if slot >= self.0.len()
            || id.is_some_and(|i| {
                i >= CHAMPIONS.len() || (self.0[slot] != id && self.0.contains(&id))
            })
        {
            return false;
        }
        self.0[slot] = id;
        true
    }
    pub fn recommend(&self, blue: bool, bans: &Bans) -> Vec<Recommendation> {
        let (mut protection, mut threat) = (0, 0);
        for (slot, id) in self.0.iter().enumerate() {
            let Some(i) = id else { continue };
            if (slot < 5) == blue {
                protection += CHAMPIONS[*i].protect
            } else {
                threat += CHAMPIONS[*i].dive
            }
        }
        let mut choices = Vec::new();
        for id in POOL {
            if bans[id] || self.0.contains(&Some(id)) {
                continue;
            }
            let c = &CHAMPIONS[id];
            let score =
                c.comfort * 3 + c.range * 2 + protection * c.range / 2 - threat * (3 - c.range) / 3;
            choices.push(Recommendation {
                id,
                score,
                protected: protection >= 4 && c.range >= 2,
                pressured: threat >= 4,
            });
        }
        choices.sort_by_key(|r| (std::cmp::Reverse(r.score), r.id));
        choices.truncate(3);
        choices
    }
}
