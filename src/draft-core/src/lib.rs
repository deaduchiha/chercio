#![forbid(unsafe_code)]
mod builds;
mod engine;
mod item_meta;
mod matchups;
mod meta;
mod runes;
mod spells;
mod tactics;
pub use builds::*;
pub use engine::*;
pub use item_meta::*;
pub use matchups::*;
pub use meta::*;
pub use runes::*;
pub use spells::*;
pub use tactics::*;

pub struct Champion {
    pub key: u16,
    pub en: &'static str,
    pub fa: &'static str,
    pub tags: &'static [&'static str],
    // Role pick shares in units of 1/100000. Zero denotes missing coverage.
    pub rates: [u32; 5],
}
macro_rules! roster {
    ($(($key:literal,$slug:literal,$en:literal,$fa:literal,$tags:expr,$rates:expr)),+ ,) => {
        pub const CHAMPIONS:&[Champion]=&[$(Champion{key:$key,en:$en,fa:$fa,tags:&$tags,rates:$rates}),+];
    }
}
include!("../../../assets/champions/16.24.1/roster.in");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Top,
    Jungle,
    Mid,
    Bottom,
    Support,
}
pub const ROLES: [Role; 5] = [
    Role::Top,
    Role::Jungle,
    Role::Mid,
    Role::Bottom,
    Role::Support,
];
impl Role {
    pub fn slot(self, blue: bool) -> usize {
        self as usize + if blue { 0 } else { 5 }
    }
}
pub type Bans = [bool; CHAMPIONS.len()];
pub const NO_BANS: Bans = [false; CHAMPIONS.len()];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft([Option<usize>; 10]);

pub fn index(key: u16) -> Option<usize> {
    CHAMPIONS.iter().position(|c| c.key == key)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recommendation {
    pub id: usize,
    pub share: u32,
    pub new_class: bool,
    pub observed: u32,
}
pub struct Sample {
    pub matches: u32,
    pub region: String,
    pub counts: Vec<[u32; 5]>,
}
impl Draft {
    pub fn example() -> Self {
        Self([86, 254, 103, 0, 117, 516, 64, 61, 51, 497].map(index))
    }
    pub fn picks(&self) -> &[Option<usize>; 10] {
        &self.0
    }
    pub fn role_of(&self, blue: bool, champ_id: usize) -> Option<Role> {
        let start = if blue { 0 } else { 5 };
        (0..5)
            .find(|&i| self.0[start + i] == Some(champ_id))
            .map(|i| ROLES[i])
    }
    pub fn set_pick(&mut self, slot: usize, id: Option<usize>) -> bool {
        if slot >= 10
            || id.is_some_and(|i| {
                i >= CHAMPIONS.len() || (self.0[slot] != id && self.0.contains(&id))
            })
        {
            return false;
        }
        self.0[slot] = id;
        true
    }
    pub fn recommend(
        &self,
        blue: bool,
        role: Role,
        bans: &Bans,
        sample: Option<&Sample>,
    ) -> Vec<Recommendation> {
        let target = role.slot(blue);
        let mut choices = Vec::new();
        for (id, c) in CHAMPIONS.iter().enumerate() {
            if bans[id] || self.0.contains(&Some(id)) {
                continue;
            }
            let share = c.rates[role as usize];
            let observed = sample
                .and_then(|s| s.counts.get(id))
                .map_or(0, |r| r[role as usize]);
            if share == 0 && observed < 10 {
                continue;
            }
            // Smooth small samples with 200 lane observations from the offline table.
            let weight = u64::from(share) * 200 + u64::from(observed) * 100_000;
            let new_class = !self.0.iter().enumerate().any(|(slot, ally)| {
                slot != target
                    && (slot < 5) == blue
                    && ally.is_some_and(|i| CHAMPIONS[i].tags.contains(&c.tags[0]))
            });
            let score = weight * if new_class { 115 } else { 100 };
            choices.push((
                std::cmp::Reverse(score),
                c.key,
                Recommendation {
                    id,
                    share,
                    new_class,
                    observed,
                },
            ));
        }
        choices.sort_by_key(|r| (r.0, r.1));
        choices.into_iter().take(3).map(|r| r.2).collect()
    }
}
