use crate::matchups::has_sustained_objective_dps;
use crate::tactics::{ChampProfile, champion_profile};
use crate::{CHAMPIONS, Role};

/// Role staple reference share thresholds (in units of 1/100000) for concave viability scaling.
const fn role_ref_share(role: Role) -> u32 {
    match role {
        Role::Top => 2800,
        Role::Jungle => 3200,
        Role::Mid => 3000,
        Role::Bottom => 4200,
        Role::Support => 3400,
    }
}

/// Piecewise concave viability curve so proven staples (~2.5-3.5% rate) compete fairly
/// with mega-popular champions (Ezreal/Kai'Sa/Lee Sin) without flattening niche picks.
pub fn concave_role_viability(share: u32, role: Role) -> i32 {
    if share == 0 {
        return 28;
    }
    let ref_share = role_ref_share(role);
    if share >= ref_share {
        let extra = (share - ref_share).min(ref_share * 2);
        84 + ((extra * 12) / (ref_share * 2)) as i32
    } else if share * 2 >= ref_share {
        70 + (((share * 2 - ref_share) * 14) / ref_share) as i32
    } else if share * 5 >= ref_share {
        let denom = ((ref_share * 3) / 2).max(1);
        54 + (((share * 5 - ref_share) * 16) / denom) as i32
    } else {
        let denom = (ref_share / 5).max(1);
        36 + ((share * 18) / denom) as i32
    }
}

/// Patch 16.24.1 role-tier reliability adjustment (-10..=+8).
/// Penalizes low-consistency secondary/off-meta roles present in `roster.in` and gently rewards
/// consistent solo-queue staples.
pub fn role_meta_adjustment(key: u16, role: Role) -> i32 {
    match (key, role) {
        // Skewed or fragile off-meta roles in Patch 16.24.1
        (81, Role::Mid) => -10,     // Ezreal Mid
        (133, Role::Jungle) => -10, // Quinn Jungle
        (17, Role::Support) => -10, // Teemo Support
        (31, Role::Jungle) => -8,   // Cho'Gath Jungle
        (35, Role::Support) => -8,  // Shaco Support
        (22, Role::Support) => -6,  // Ashe Support
        (74, Role::Support) => -6,  // Heimerdinger Support
        (54, Role::Support) => -6,  // Malphite Support
        (875, Role::Support) => -6, // Sett Support
        (901, Role::Top) => -6,     // Smolder Top
        (133, Role::Top) => -4,     // Quinn Top (high-variance coinflip)
        (887, Role::Jungle) => -4,  // Gwen Jungle
        (63, Role::Mid) => -4,      // Brand Mid
        (25, Role::Mid) => -4,      // Morgana Mid
        (79, Role::Support) => -4,  // Gragas Support
        (3, Role::Support) => -3,   // Galio Support
        (98, Role::Support) => -3,  // Shen Support
        (154, Role::Support) => -3, // Zac Support
        (54, Role::Mid) => -3,      // Malphite Mid (situational)
        (67, Role::Top) => -3,      // Vayne Top (situational counterpick)
        (2, Role::Jungle) => -4,    // Olaf Jungle

        // Consistent Patch 16.24.1 solo-queue staples across all 5 roles
        // Top
        (
            516 | 14 | 54 | 897 | 58 | 266 | 122 | 82 | 887 | 24 | 799 | 150 | 86 | 875,
            Role::Top,
        ) => 6,
        (98 | 79 | 78 | 114 | 164 | 39 | 92 | 31 | 36 | 106 | 6 | 68, Role::Top) => 4,
        // Jungle
        (
            64 | 254 | 59 | 234 | 121 | 104 | 91 | 62 | 113 | 32 | 154 | 876 | 56 | 233,
            Role::Jungle,
        ) => 6,
        (
            60 | 76 | 107 | 28 | 131 | 245 | 141 | 120 | 5 | 48 | 20 | 19 | 57 | 203 | 78,
            Role::Jungle,
        ) => 4,
        // Mid
        (
            103 | 61 | 112 | 134 | 910 | 893 | 3 | 127 | 711 | 517 | 34 | 90 | 157 | 777,
            Role::Mid,
        ) => 6,
        (
            163 | 4 | 268 | 136 | 69 | 13 | 8 | 238 | 91 | 245 | 84 | 7 | 105 | 99 | 101 | 800,
            Role::Mid,
        ) => 4,
        // Bottom
        (
            145 | 51 | 222 | 202 | 22 | 15 | 498 | 236 | 21 | 110 | 81 | 804 | 18 | 901,
            Role::Bottom,
        ) => 6,
        (523 | 221 | 29 | 96 | 67 | 119 | 360 | 895 | 429 | 42 | 115 | 147, Role::Bottom) => 4,
        // Support
        (
            111 | 89 | 412 | 526 | 12 | 497 | 117 | 267 | 902 | 40 | 201 | 43 | 888 | 147,
            Role::Support,
        ) => 6,
        (
            53 | 555 | 25 | 44 | 223 | 16 | 37 | 432 | 143 | 63 | 99 | 101 | 161 | 350 | 26,
            Role::Support,
        ) => 4,
        _ => 0,
    }
}

/// Role-aware champion tactical profile. Keeps base curated profiles intact while adjusting
/// lane-specific attributes like waveclear on Support flex picks.
pub fn champion_role_profile(id: usize, role: Role) -> ChampProfile {
    let mut prof = champion_profile(id);
    let key = CHAMPIONS[id].key;
    if role == Role::Support {
        match key {
            22 | 80 | 78 | 98 | 3 | 57 | 32 | 154 | 79 | 875 | 223 | 235 => {
                prof.waveclear = prof.waveclear.min(1);
            }
            25 | 43 | 147 | 99 | 518 | 50 | 800 | 910 => {
                prof.waveclear = prof.waveclear.min(2);
            }
            _ => {}
        }
    }
    prof
}

/// Role-aware relative damage contribution weight so Support income doesn't skew team AD/AP
/// split while solo-lane Karma/Seraphine/Lulu count at carry weight.
pub fn role_damage_weight(id: usize, role: Role) -> u32 {
    let key = CHAMPIONS[id].key;
    if role == Role::Support {
        return match key {
            // AP / AD damage poke supports contribute meaningful but secondary damage
            63 | 143 | 99 | 101 | 161 | 235 | 555 | 50 | 518 | 800 | 910 | 22 | 74 | 17 | 35 => 2,
            // Enchanters, Wardens, and Tank Supports contribute minimal damage share
            _ => 1,
        };
    }
    if matches!(role, Role::Top | Role::Mid | Role::Bottom) && matches!(key, 43 | 147 | 117) {
        return if key == 117 { 3 } else { 4 };
    }
    if role == Role::Jungle && matches!(key, 91 | 63 | 143 | 25 | 30 | 887 | 82) {
        return 4;
    }
    champion_profile(id).damage_weight()
}

/// Sustained Baron/tower objective DPS check accounting for role economy.
/// Support Ashe/Senna don't falsely satisfy carry objective DPS requirements.
pub fn has_sustained_objective_dps_in_role(id: usize, role: Role) -> bool {
    if role == Role::Support {
        return matches!(CHAMPIONS[id].key, 63 | 143);
    }
    has_sustained_objective_dps(id)
}
