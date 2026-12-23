use crate::tactics::{HYPERCARRY, TANK_SHRED, champion_profile};
use crate::{CHAMPIONS, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CounterKind {
    LaneCounter,
    KitShutdown,
    StealsGameUlt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportStyle {
    Engage,
    Enchanter,
    PokeMage,
    Warden,
}

pub fn support_style(key: u16) -> Option<SupportStyle> {
    match key {
        // Engage: Leona, Nautilus, Alistar, Rell, Blitzcrank, Thresh, Rakan, Pyke, Amumu, Pantheon, Maokai, Sett, Poppy, Zac
        89 | 111 | 12 | 526 | 53 | 412 | 497 | 555 | 32 | 80 | 57 | 875 | 78 | 154 => {
            Some(SupportStyle::Engage)
        }
        // Enchanter: Lulu, Nami, Janna, Milio, Soraka, Sona, Yuumi, Seraphine, Renata Glasc, Zilean, Karma
        117 | 267 | 40 | 902 | 16 | 37 | 350 | 147 | 888 | 26 | 43 => Some(SupportStyle::Enchanter),
        // PokeMage: Lux, Xerath, Vel'Koz, Brand, Zyra, Morgana, Neeko, Swain, Hwei, Mel, Senna, Bard, Heimerdinger, Shaco, Teemo
        99 | 101 | 161 | 63 | 143 | 25 | 518 | 50 | 910 | 800 | 235 | 432 | 74 | 35 | 17 => {
            Some(SupportStyle::PokeMage)
        }
        // Warden: Braum, Taric, Tahm Kench, Shen, Galio
        201 | 44 | 223 | 98 | 3 => Some(SupportStyle::Warden),
        _ => None,
    }
}

/// Classic support counter triangle:
/// Engage > Enchanter > PokeMage > Warden > Engage.
pub fn support_triangle_beats(ours: SupportStyle, theirs: SupportStyle) -> bool {
    matches!(
        (ours, theirs),
        (SupportStyle::Engage, SupportStyle::Enchanter)
            | (SupportStyle::Enchanter, SupportStyle::PokeMage)
            | (SupportStyle::PokeMage, SupportStyle::Warden)
            | (SupportStyle::Warden, SupportStyle::Engage)
    )
}

/// Low-economy frontline/utility tops that absorb pressure reliably when jungler plays botside.
pub fn is_weakside_anchor(key: u16) -> bool {
    matches!(
        key,
        516 | 14 | 54 | 897 | 98 | 79 | 78 | 57 | 31 | 150 | 223 | 36 | 240
    )
}

/// High-tempo early invading junglers that punish passive full-clear scalers.
pub fn is_early_invader(key: u16) -> bool {
    matches!(
        key,
        64 | 60 | 76 | 59 | 5 | 421 | 104 | 203 | 121 | 107 | 35 | 91 | 254 | 233 | 19 | 77
    )
}

/// Passive/scaling full-clear junglers vulnerable to early level 2-3 invades.
pub fn is_passive_farmer_jg(key: u16) -> bool {
    matches!(
        key,
        30 | 28 | 32 | 113 | 11 | 102 | 876 | 141 | 120 | 9 | 20 | 154 | 427 | 57 | 63 | 143
    )
}

/// All Riot champion keys referenced by `matchups.rs`, checked in integration tests.
pub const SYLAS_TOP_ULTS: &[u16] = &[
    54,  // Malphite
    32,  // Amumu
    12,  // Alistar
    150, // Gnar
    516, // Ornn
    50,  // Swain
    518, // Neeko
    85,  // Kennen
    89,  // Leona
    9,   // Fiddlesticks
    57,  // Maokai
    127, // Lissandra
    120, // Hecarim
    497, // Rakan
    68,  // Rumble
    113, // Sejuani
    22,  // Ashe
    147, // Seraphine
    555, // Pyke
    31,  // Cho'Gath
    53,  // Blitzcrank
    4,   // Twisted Fate
    98,  // Shen
    131, // Diana
    82,  // Mordekaiser
    72,  // Skarner
    893, // Aurora
    800, // Mel
];

pub fn is_sylas_top_ult(enemy_key: u16) -> bool {
    SYLAS_TOP_ULTS.contains(&enemy_key)
}

pub fn is_armor_counter_into_ad(key: u16) -> bool {
    matches!(key, 54 | 33 | 44 | 897 | 516)
}

pub fn is_mr_counter_into_ap(key: u16) -> bool {
    matches!(key, 3 | 38 | 36)
}

pub fn is_shield_breaker(key: u16) -> bool {
    matches!(key, 53 | 58 | 526)
}

pub fn is_anti_cc_or_suppression(key: u16) -> bool {
    matches!(key, 41 | 2 | 902 | 25 | 12 | 36)
}

fn is_kit_shutdown(candidate_key: u16, enemy_key: u16) -> bool {
    match candidate_key {
        // Poppy W shuts down dash-heavy kits.
        78 => matches!(
            enemy_key,
            64 | 254
                | 497
                | 154
                | 39
                | 799
                | 24
                | 164
                | 18
                | 429
                | 526
                | 89
                | 157
                | 777
                | 84
                | 141
                | 59
                | 113
                | 120
                | 92
                | 240
        ),
        // Morgana Black Shield denies hook/lockdown champions.
        25 => matches!(enemy_key, 53 | 412 | 111 | 89 | 555 | 254 | 32 | 72),
        // Braum Unbreakable blocks high-impact projectile ults/carries.
        201 => matches!(enemy_key, 21 | 516 | 267 | 81 | 236 | 800 | 147 | 22),
        // Trundle Subjugate melts stat-checking frontline tanks.
        48 => matches!(enemy_key, 113 | 516 | 89 | 33 | 54 | 12 | 14 | 897 | 57),
        // Milio Breath of Life cleanses hard-CC/pick threats.
        902 => matches!(enemy_key, 22 | 25 | 110 | 32 | 89 | 111 | 127 | 72),
        // Janna disengage stops melee dive & engage.
        40 => matches!(enemy_key, 89 | 12 | 526 | 497 | 154 | 24 | 85 | 120 | 799),
        // Renata Glasc Hostile Takeover punishes high-DPS auto-attackers.
        888 => matches!(enemy_key, 429 | 119 | 360 | 222 | 11 | 29 | 200),
        // Mel reflection punishes high-impact skillshot ults & CC.
        800 => matches!(enemy_key, 99 | 25 | 147 | 22 | 81 | 45 | 134 | 101),
        // Taric Cosmic Radiance & stun counter melee engage supports.
        44 => matches!(enemy_key, 89 | 111 | 12 | 526 | 555),
        // Anti-dash control mages & point-click CC into mobile assassins.
        711 | 127 | 90 | 80 => matches!(
            enemy_key,
            157 | 777 | 84 | 39 | 55 | 7 | 238 | 105 | 246 | 950
        ),
        // Cassiopeia Miasma grounded effect locks down dashers.
        69 => matches!(enemy_key, 157 | 777 | 39 | 517 | 13 | 246),
        _ => false,
    }
}

fn is_lane_counter(candidate_key: u16, enemy_key: u16) -> bool {
    match candidate_key {
        // --- Top ---
        54 => matches!(
            enemy_key,
            24 | 23 | 114 | 67 | 133 | 39 | 157 | 777 | 799 | 10 | 126 | 92 | 86 | 164
        ),
        887 => matches!(
            enemy_key,
            516 | 14 | 31 | 897 | 36 | 82 | 57 | 223 | 106 | 75
        ),
        67 => matches!(
            enemy_key,
            86 | 122 | 875 | 82 | 14 | 420 | 75 | 36 | 31 | 106 | 897 | 15 | 202
        ),
        133 => matches!(
            enemy_key,
            86 | 122 | 875 | 82 | 14 | 420 | 75 | 36 | 31 | 106 | 897
        ),
        58 => matches!(
            enemy_key,
            157 | 777 | 92 | 39 | 164 | 887 | 24 | 10 | 84 | 799
        ),
        122 => matches!(enemy_key, 14 | 75 | 86 | 897 | 516 | 57 | 31 | 36 | 240),
        114 => matches!(
            enemy_key,
            82 | 897 | 14 | 266 | 31 | 516 | 75 | 420 | 240 | 57 | 36 | 875
        ),
        82 => matches!(enemy_key, 54 | 516 | 420 | 57 | 14 | 31 | 75 | 86),
        24 => matches!(enemy_key, 164 | 39 | 114 | 23 | 10 | 157 | 777 | 75 | 875),
        17 => matches!(enemy_key, 67 | 23 | 75 | 86 | 24 | 82 | 122 | 875 | 106),
        2 => matches!(enemy_key, 82 | 897 | 516 | 14 | 57 | 31 | 75 | 122 | 86),
        68 => matches!(enemy_key, 54 | 24 | 897 | 57 | 14 | 31 | 516 | 79),
        79 => matches!(
            enemy_key,
            24 | 164 | 92 | 58 | 157 | 777 | 122 | 875 | 39 | 799
        ),
        78 => matches!(enemy_key, 164 | 92 | 39 | 24 | 799 | 240 | 157 | 777),
        420 => matches!(enemy_key, 14 | 516 | 57 | 897 | 31 | 75 | 86 | 223 | 106),
        74 => matches!(enemy_key, 122 | 875 | 86 | 420 | 266 | 106 | 75 | 114 | 58),
        98 => matches!(enemy_key, 24 | 23 | 114 | 39 | 164 | 67 | 157 | 777),
        83 => matches!(enemy_key, 122 | 86 | 14 | 31 | 420 | 17 | 74 | 115),
        799 => matches!(enemy_key, 133 | 17 | 10 | 41 | 126 | 150 | 893 | 67),
        875 => matches!(enemy_key, 14 | 31 | 516 | 897 | 57 | 36 | 58 | 122 | 106),
        106 => matches!(enemy_key, 157 | 777 | 39 | 164 | 92 | 24 | 75 | 10 | 516),
        897 => matches!(enemy_key, 24 | 157 | 777 | 23 | 126 | 150 | 266 | 58),
        6 => matches!(enemy_key, 14 | 31 | 516 | 122 | 86 | 897 | 57 | 92),
        126 => matches!(enemy_key, 86 | 122 | 875 | 420 | 75 | 10 | 82 | 14),
        10 => matches!(enemy_key, 14 | 516 | 31 | 36 | 57 | 86 | 122 | 75),
        266 => matches!(enemy_key, 14 | 31 | 516 | 82 | 86 | 75 | 57 | 420),
        31 => matches!(enemy_key, 54 | 57 | 516 | 14 | 98 | 266 | 875),
        164 => matches!(enemy_key, 14 | 31 | 516 | 57 | 82 | 122 | 86 | 126 | 10),
        150 => matches!(enemy_key, 14 | 31 | 516 | 57 | 82 | 86 | 122 | 875 | 420),
        39 => matches!(enemy_key, 126 | 10 | 150 | 17 | 41 | 74 | 133 | 67 | 893),
        92 => matches!(enemy_key, 14 | 31 | 10 | 157 | 777 | 126 | 150 | 82 | 86),
        41 => matches!(enemy_key, 57 | 14 | 516 | 31 | 86 | 122 | 875 | 79),
        // --- Mid ---
        3 => matches!(
            enemy_key,
            105 | 55 | 84 | 7 | 245 | 517 | 893 | 103 | 131 | 711 | 50 | 800
        ),
        38 => matches!(
            enemy_key,
            55 | 7 | 103 | 134 | 112 | 910 | 136 | 45 | 101 | 161 | 99 | 893 | 800
        ),
        112 | 61 | 134 => matches!(enemy_key, 13 | 136 | 8 | 45 | 90 | 127 | 69 | 4 | 517),
        105 => matches!(
            enemy_key,
            134 | 112 | 101 | 99 | 910 | 136 | 45 | 161 | 800 | 4
        ),
        238 | 91 => matches!(
            enemy_key,
            38 | 136 | 101 | 45 | 161 | 99 | 134 | 112 | 910 | 800
        ),
        34 => matches!(enemy_key, 8 | 13 | 517 | 268 | 3 | 127 | 50 | 136 | 45),
        166 => matches!(enemy_key, 38 | 8 | 136 | 45 | 10 | 268 | 13 | 517 | 55 | 7),
        893 => matches!(enemy_key, 112 | 134 | 45 | 136 | 8 | 13 | 268 | 101 | 161),
        910 => matches!(enemy_key, 13 | 8 | 136 | 45 | 34 | 90 | 50),
        157 => matches!(
            enemy_key,
            134 | 112 | 99 | 101 | 161 | 45 | 136 | 910 | 800 | 103
        ),
        777 => matches!(enemy_key, 136 | 45 | 134 | 112 | 8 | 101 | 161 | 910),
        50 => matches!(enemy_key, 8 | 517 | 55 | 105 | 3 | 127 | 13),
        103 => matches!(enemy_key, 45 | 136 | 112 | 134 | 910 | 99 | 101),
        55 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99 | 112 | 134),
        517 => matches!(enemy_key, 45 | 136 | 13 | 3 | 127 | 90 | 800),
        268 => matches!(enemy_key, 13 | 8 | 136 | 45 | 90 | 50 | 127 | 69),
        7 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99 | 112 | 134 | 910 | 800),
        84 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99 | 157 | 777 | 238 | 91),
        245 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99 | 112 | 134 | 103),
        // --- Jungle ---
        33 => matches!(enemy_key, 11 | 200 | 233 | 234 | 104 | 203 | 107),
        104 | 203 => matches!(enemy_key, 32 | 113 | 57 | 154 | 20 | 30 | 28 | 141 | 120),
        876 | 48 => matches!(enemy_key, 113 | 32 | 154 | 57 | 72 | 77 | 20 | 33 | 31),
        63 => matches!(
            enemy_key,
            113 | 32 | 154 | 57 | 72 | 77 | 20 | 33 | 31 | 201 | 44 | 223 | 98 | 3 | 12 | 89
        ),
        56 => matches!(enemy_key, 30 | 28 | 203 | 121 | 9),
        64 | 60 | 76 | 421 | 121 | 107 => matches!(
            enemy_key,
            30 | 28 | 141 | 32 | 113 | 11 | 102 | 876 | 120 | 9 | 20 | 154 | 427 | 57
        ),
        254 | 59 => matches!(enemy_key, 30 | 28 | 76 | 104 | 203 | 9),
        19 | 77 => matches!(enemy_key, 64 | 121 | 107 | 234 | 141 | 11 | 233 | 91 | 950),
        234 => matches!(enemy_key, 30 | 28 | 9 | 141 | 11 | 427 | 20),
        120 => matches!(enemy_key, 30 | 28 | 104 | 203 | 141 | 9 | 76),
        5 => matches!(enemy_key, 30 | 28 | 104 | 203 | 121 | 60 | 76 | 9),
        131 => matches!(enemy_key, 30 | 28 | 141 | 104 | 203 | 11 | 9),
        // --- Bot ---
        51 => matches!(enemy_key, 67 | 145 | 901 | 360 | 895 | 119),
        15 => matches!(enemy_key, 51 | 53 | 25 | 111 | 22 | 110 | 202 | 81),
        119 => matches!(enemy_key, 67 | 901 | 81 | 145 | 96 | 222 | 29 | 221 | 523),
        895 => matches!(enemy_key, 360 | 119 | 18 | 236 | 96 | 901 | 222 | 29),
        236 | 429 => matches!(enemy_key, 96 | 901 | 222 | 29 | 221 | 523),
        498 => matches!(enemy_key, 145 | 360 | 18 | 254 | 64 | 236 | 119),
        22 => matches!(enemy_key, 145 | 67 | 429 | 119 | 901 | 360),
        110 => matches!(enemy_key, 67 | 145 | 901 | 360 | 895),
        115 => matches!(enemy_key, 67 | 360 | 895 | 145 | 901),
        360 => matches!(enemy_key, 21 | 22 | 81 | 202 | 115 | 96),
        81 => matches!(enemy_key, 119 | 429 | 360 | 895 | 145),
        21 => matches!(enemy_key, 202 | 22 | 110 | 96 | 523 | 222),
        145 => matches!(enemy_key, 81 | 202 | 96 | 901 | 222 | 523),
        222 => matches!(enemy_key, 96 | 523 | 221 | 901 | 202 | 81),
        18 => matches!(enemy_key, 96 | 901 | 222 | 29 | 523 | 202 | 115),
        // --- Support ---
        53 => matches!(enemy_key, 16 | 37 | 350 | 99 | 101 | 161 | 143 | 63 | 902),
        412 => matches!(enemy_key, 12 | 89 | 526 | 497 | 555 | 25),
        89 | 111 | 526 => matches!(enemy_key, 16 | 37 | 350 | 99 | 101 | 161 | 63 | 143 | 267),
        40 => matches!(enemy_key, 89 | 12 | 526 | 497 | 111 | 555 | 80 | 57 | 78),
        25 => matches!(enemy_key, 53 | 412 | 111 | 89 | 555 | 526 | 80 | 57),
        201 => matches!(enemy_key, 111 | 89 | 12 | 526 | 53 | 412),
        44 => matches!(enemy_key, 89 | 111 | 12 | 526 | 555 | 497 | 80),
        223 => matches!(enemy_key, 53 | 412 | 111 | 89 | 555),
        143 | 101 | 161 | 99 => matches!(enemy_key, 201 | 44 | 223 | 98 | 3 | 12 | 89),
        16 | 37 | 902 | 147 | 43 => matches!(enemy_key, 63 | 143 | 99 | 101 | 161),
        117 => matches!(enemy_key, 63 | 143 | 99 | 101 | 161 | 12 | 497 | 555 | 245),
        267 => matches!(enemy_key, 63 | 143 | 99 | 101 | 161 | 201 | 44 | 223),
        432 => matches!(enemy_key, 201 | 44 | 223 | 98 | 3 | 16 | 37),
        888 => matches!(enemy_key, 12 | 89 | 526 | 111 | 497 | 555),
        _ => false,
    }
}

/// Evaluates whether `candidate_key` directly counters `enemy_key`.
/// Lane-only counters require `same_lane == true`; kit shutdowns and Sylas ult theft apply cross-lane too.
pub fn direct_counter(
    candidate_key: u16,
    enemy_key: u16,
    same_lane: bool,
) -> Option<(i32, CounterKind)> {
    if candidate_key == 517 && is_sylas_top_ult(enemy_key) {
        let lift = if same_lane { 24 } else { 18 };
        return Some((lift, CounterKind::StealsGameUlt));
    }
    if is_kit_shutdown(candidate_key, enemy_key) {
        let lift = if same_lane { 22 } else { 16 };
        return Some((lift, CounterKind::KitShutdown));
    }
    if same_lane && is_lane_counter(candidate_key, enemy_key) {
        return Some((22, CounterKind::LaneCounter));
    }
    None
}

/// Returns the penalty magnitude when `enemy_key` directly counters `candidate_key`.
pub fn countered_by_enemy(candidate_key: u16, enemy_key: u16, same_lane: bool) -> Option<i32> {
    match direct_counter(enemy_key, candidate_key, same_lane) {
        Some((_, CounterKind::LaneCounter | CounterKind::StealsGameUlt)) if same_lane => Some(18),
        Some((_, CounterKind::KitShutdown)) if same_lane => Some(18),
        Some((_, CounterKind::KitShutdown)) => Some(12),
        Some((_, CounterKind::StealsGameUlt)) => Some(10),
        _ => None,
    }
}

/// Symmetric iconic Bot+Supp, Mid+JG, and Top+JG duo synergy lookup (75+ pairings).
pub fn is_iconic_duo(a: u16, b: u16) -> bool {
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    matches!(
        (x, y),
        // Lucian + Nami / Milio / Braum
        (236, 267) | (236, 902) | (201, 236)
        // Xayah + Rakan
        | (497, 498)
        // Caitlyn + Lux / Morgana / Karma / Mel
        | (51, 99) | (25, 51) | (43, 51) | (51, 800)
        // Kog'Maw + Lulu / Milio / Braum
        | (96, 117) | (96, 902) | (96, 201)
        // Jinx + Lulu / Milio / Thresh / Tahm Kench
        | (117, 222) | (222, 902) | (222, 412) | (222, 223)
        // Kai'Sa + Nautilus / Rell / Leona / Vi / Rakan
        | (111, 145) | (145, 526) | (89, 145) | (145, 254) | (145, 497)
        // Samira + Rell / Nautilus / Alistar / Leona
        | (360, 526) | (111, 360) | (12, 360) | (89, 360)
        // Kalista + Renata / Thresh / Rell / Alistar
        | (429, 888) | (412, 429) | (429, 526) | (12, 429)
        // Draven + Nautilus / Thresh / Leona / Pyke
        | (111, 119) | (119, 412) | (89, 119) | (119, 555)
        // Zeri + Yuumi / Lulu / Milio
        | (221, 350) | (117, 221) | (221, 902)
        // Twitch + Lulu / Yuumi / Milio / Rakan
        | (29, 117) | (29, 350) | (29, 902) | (29, 497)
        // Miss Fortune + Amumu / Leona / Rell / Seraphine
        | (21, 32) | (21, 89) | (21, 526) | (21, 147)
        // Aphelios + Thresh / Lulu / Milio
        | (412, 523) | (117, 523) | (523, 902)
        // Jhin + Morgana / Zyra / Karma / Hwei / Xerath
        | (25, 202) | (143, 202) | (43, 202) | (202, 910) | (101, 202)
        // Ezreal + Karma / Lux / Leona
        | (43, 81) | (81, 99) | (81, 89)
        // Varus + Tahm Kench / Karma / Braum / Renata
        | (110, 223) | (43, 110) | (110, 201) | (110, 888)
        // Ashe + Braum / Seraphine / Milio / Zyra
        | (22, 201) | (22, 147) | (22, 902) | (22, 143)
        // Smolder + Milio / Lulu / Nautilus
        | (901, 902) | (117, 901) | (111, 901)
        // Nilah + Taric / Sona / Soraka / Rakan
        | (44, 895) | (37, 895) | (16, 895) | (497, 895)
        // Yunara + Lulu / Milio / Braum / Nautilus
        | (117, 804) | (804, 902) | (201, 804) | (111, 804)
        // Yasuo + Diana / Malphite / Yone / Gragas / Alistar / Zac
        | (131, 157) | (54, 157) | (157, 777) | (79, 157) | (12, 157) | (154, 157)
        // Orianna + Jarvan IV / Rakan / Malphite / Vi / Lee Sin / Nocturne / Ambessa
        | (59, 61) | (61, 497) | (54, 61) | (61, 254) | (61, 64) | (56, 61) | (61, 799)
        // Aurora + Jarvan IV / Amumu / Kennen
        | (59, 893) | (32, 893) | (85, 893)
        // Hwei + Jarvan IV / Leona
        | (59, 910) | (89, 910)
        // Mel + Lux / Nautilus / Amumu
        | (99, 800) | (111, 800) | (32, 800)
        // Naafiri + Jarvan IV / Sejuani
        | (59, 950) | (113, 950)
        // Nidalee + Renekton / Pantheon / Twisted Fate
        | (58, 76) | (76, 80) | (4, 76)
        // Sejuani + Jax / Irelia / Yone / Renekton / Briar
        | (24, 113) | (39, 113) | (113, 777) | (58, 113) | (113, 233)
        // Ivern + Rengar / Bel'Veth / Caitlyn
        | (107, 427) | (200, 427) | (51, 427)
        // Nocturne + Shen / Twisted Fate / Galio
        | (56, 98) | (4, 56) | (3, 56)
    )
}

/// Counts roles where `champ_id` has a meaningful play share (>= 0.4% pick rate).
pub fn flex_role_count(champ_id: usize) -> u8 {
    CHAMPIONS[champ_id]
        .rates
        .iter()
        .filter(|&&r| r >= 400)
        .count() as u8
}

/// Systematic kit-vs-kit classifiers covering all 173 champions without relying solely on hand pairs.
pub fn has_channeled_ult(key: u16) -> bool {
    matches!(key, 55 | 360 | 9 | 21 | 90 | 161 | 20 | 101 | 19)
}

pub fn has_reliable_interrupt(key: u16) -> bool {
    matches!(
        key,
        12 | 89
            | 111
            | 53
            | 412
            | 526
            | 40
            | 117
            | 201
            | 78
            | 127
            | 3
            | 254
            | 57
            | 113
            | 32
            | 79
            | 154
            | 80
            | 34
            | 134
            | 711
            | 516
            | 72
            | 518
            | 14
            | 16
            | 38
    )
}

pub fn blocks_key_projectiles(key: u16) -> bool {
    matches!(key, 157 | 360 | 201 | 800)
}

pub fn is_projectile_reliant(key: u16) -> bool {
    matches!(
        key,
        21 | 22
            | 51
            | 81
            | 222
            | 119
            | 110
            | 236
            | 202
            | 145
            | 267
            | 147
            | 516
            | 99
            | 134
            | 103
            | 45
            | 115
            | 901
            | 29
            | 96
    )
}

pub fn is_stealth_or_flank_threat(key: u16) -> bool {
    matches!(key, 28 | 121 | 107 | 35 | 84 | 29 | 67 | 555 | 91 | 141)
}

pub fn reveals_or_locks_stealth(key: u16) -> bool {
    matches!(
        key,
        4 | 64 | 107 | 117 | 127 | 90 | 254 | 57 | 111 | 80 | 78
    )
}

pub fn has_point_click_setup(key: u16) -> bool {
    matches!(
        key,
        58 | 80 | 4 | 127 | 57 | 111 | 89 | 1 | 13 | 254 | 113 | 32 | 106 | 24
    )
}

pub fn has_sustained_objective_dps(id: usize) -> bool {
    let champ = &CHAMPIONS[id];
    let prof = champion_profile(id);
    (champ.tags.contains(&"Marksman") && champ.key != 202)
        || prof.tags.has(TANK_SHRED)
        || prof.tags.has(HYPERCARRY)
        || matches!(
            champ.key,
            11 | 200
                | 234
                | 104
                | 203
                | 69
                | 268
                | 13
                | 136
                | 30
                | 887
                | 10
                | 24
                | 114
                | 23
                | 157
                | 777
                | 74
                | 143
                | 63
        )
}

/// Bot 2v2 cross-lane interaction: Bot vs enemy Support, or Support vs enemy Bot.
pub fn bot_cross_lane_delta(candidate_key: u16, role: Role, enemy_partner_key: u16) -> i32 {
    match role {
        Role::Bottom => {
            let favors = matches!(
                (candidate_key, enemy_partner_key),
                (15, 53 | 111 | 412 | 25 | 89)
                    | (81, 53 | 111 | 412 | 89)
                    | (498, 89 | 111 | 12 | 526 | 497 | 555)
            );
            if favors {
                return 14;
            }
            let punished = matches!(
                (candidate_key, enemy_partner_key),
                (21 | 236 | 360 | 145 | 119 | 22, 201)
                    | (429 | 236 | 18 | 145 | 360 | 895 | 221, 78)
                    | (360 | 895 | 119 | 429, 44 | 12 | 40)
                    | (96 | 222 | 523 | 110 | 22, 53 | 111 | 412)
            );
            if punished { -14 } else { 0 }
        }
        Role::Support => {
            let favors = matches!(
                (candidate_key, enemy_partner_key),
                (201, 21 | 236 | 360 | 119 | 81 | 22)
                    | (78, 429 | 18 | 236 | 360 | 895 | 145)
                    | (888, 429 | 119 | 360 | 222 | 29 | 96)
                    | (40 | 44 | 12, 360 | 895 | 145 | 429 | 18)
                    | (53 | 111 | 89, 96 | 222 | 523 | 110 | 22 | 901)
            );
            if favors {
                return 14;
            }
            let punished = matches!(
                (candidate_key, enemy_partner_key),
                (53 | 111 | 412 | 89, 15 | 81 | 498)
            );
            if punished { -14 } else { 0 }
        }
        _ => 0,
    }
}

/// All champion keys referenced in matchup tables, used by integration tests.
pub fn all_referenced_matchup_keys() -> &'static [u16] {
    &[
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
        26, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 43, 44, 45, 48, 50, 51, 53, 54,
        55, 56, 57, 58, 59, 60, 61, 63, 64, 67, 68, 69, 72, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83,
        84, 85, 86, 89, 90, 91, 92, 96, 98, 99, 101, 102, 103, 104, 105, 106, 107, 110, 111, 112,
        113, 114, 115, 117, 119, 120, 121, 122, 126, 127, 131, 133, 134, 136, 141, 143, 145, 147,
        150, 154, 157, 161, 164, 166, 200, 201, 202, 203, 221, 222, 223, 233, 234, 235, 236, 238,
        240, 245, 246, 254, 266, 267, 268, 350, 360, 412, 420, 421, 427, 429, 432, 497, 498, 516,
        517, 518, 523, 526, 555, 711, 777, 799, 800, 804, 875, 876, 887, 888, 893, 895, 897, 901,
        902, 910, 950,
    ]
}
