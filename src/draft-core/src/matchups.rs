use crate::tactics::{HYPERCARRY, TANK_SHRED, champion_profile};
use crate::{CHAMPIONS, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CounterKind {
    LaneCounter,
    KitShutdown,
    StealsGameUlt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchupTier {
    Hard,
    Strong,
    Favorable,
}

impl MatchupTier {
    const fn same_lane_bonus(self) -> i32 {
        match self {
            Self::Hard => 26,
            Self::Strong => 20,
            Self::Favorable => 12,
        }
    }

    const fn cross_lane_kit_bonus(self) -> i32 {
        match self {
            Self::Hard => 18,
            Self::Strong => 15,
            Self::Favorable => 0,
        }
    }

    const fn same_lane_penalty(self) -> i32 {
        match self {
            Self::Hard => 22,
            Self::Strong => 17,
            Self::Favorable => 10,
        }
    }

    const fn cross_lane_kit_penalty(self) -> i32 {
        match self {
            Self::Hard => 14,
            Self::Strong => 11,
            Self::Favorable => 0,
        }
    }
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

/// High-impact reset carries that snowballs fights off hard engage & pick CC.
pub fn is_reset_carry(key: u16) -> bool {
    matches!(key, 234 | 55 | 222 | 360 | 11 | 200 | 121 | 555 | 18 | 122)
}

/// High-pressure early ganking junglers that punish immobile squishy laners.
pub fn is_heavy_ganker_jg(key: u16) -> bool {
    matches!(
        key,
        60 | 64
            | 59
            | 254
            | 421
            | 35
            | 154
            | 5
            | 20
            | 57
            | 113
            | 32
            | 80
            | 78
            | 233
            | 56
            | 33
            | 107
    )
}

/// Extreme sustain/healing champions that create anti-heal vulnerability when stacked.
pub fn is_mega_healer_champ(key: u16) -> bool {
    matches!(
        key,
        266 | 36 | 233 | 16 | 350 | 50 | 8 | 19 | 154 | 517 | 420 | 2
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

fn is_kit_shutdown_tier(candidate_key: u16, enemy_key: u16) -> Option<MatchupTier> {
    let hard = match candidate_key {
        // Poppy W shuts down core dash-reliant kits.
        78 => matches!(
            enemy_key,
            64 | 254 | 497 | 154 | 39 | 799 | 164 | 526 | 89 | 157 | 777 | 141 | 92 | 240
        ),
        // Morgana Black Shield denies hook/lockdown initiators.
        25 => matches!(enemy_key, 53 | 412 | 111 | 89 | 555 | 254 | 32 | 72),
        // Braum Unbreakable deletes high-impact projectile ults/carries.
        201 => matches!(enemy_key, 21 | 516 | 267 | 147 | 22 | 800),
        // Trundle Subjugate melts stat-checking frontline tanks.
        48 => matches!(enemy_key, 113 | 516 | 33 | 54 | 14 | 897 | 57),
        // Milio Breath of Life cleanses hard-CC pick comps.
        902 => matches!(enemy_key, 22 | 110 | 32 | 89 | 111 | 127 | 72),
        // Janna disengage stops melee dive & engage.
        40 => matches!(enemy_key, 89 | 12 | 526 | 497 | 154 | 120 | 799),
        // Renata Glasc Hostile Takeover punishes high-DPS auto-attackers.
        888 => matches!(enemy_key, 429 | 119 | 360 | 222 | 11 | 29 | 200),
        // Mel reflection punishes high-impact skillshot ults & CC.
        800 => matches!(enemy_key, 99 | 25 | 147 | 22 | 45 | 134 | 101),
        _ => false,
    };
    if hard {
        return Some(MatchupTier::Hard);
    }

    let strong = match candidate_key {
        78 => matches!(enemy_key, 24 | 18 | 429 | 84 | 59 | 113 | 120),
        201 => matches!(enemy_key, 81 | 236),
        48 => matches!(enemy_key, 89 | 12),
        902 => matches!(enemy_key, 25),
        40 => matches!(enemy_key, 24 | 85),
        800 => matches!(enemy_key, 81),
        // Taric Cosmic Radiance & stun counter melee engage supports.
        44 => matches!(enemy_key, 89 | 111 | 12 | 526 | 555),
        // Anti-dash control mages & point-click CC into mobile assassins.
        711 | 127 | 90 | 80 => matches!(
            enemy_key,
            157 | 777 | 84 | 39 | 55 | 7 | 238 | 105 | 246 | 950
        ),
        // Cassiopeia Miasma grounded effect locks down dashers.
        69 => matches!(enemy_key, 157 | 777 | 39 | 517 | 13 | 246),
        // Gwen W/true damage shreds immobile HP tanks.
        887 => matches!(enemy_key, 31 | 36 | 14 | 516 | 897),
        // Vayne %max HP true damage shreds frontline tanks.
        67 => matches!(enemy_key, 31 | 36 | 14 | 516 | 897),
        // Fizz / Ekko dodge telegraphed artillery ults.
        105 | 245 => matches!(enemy_key, 101 | 99 | 161 | 134),
        // Yasuo Wind Wall denies projectile-reliant mids/ADCs.
        157 => matches!(enemy_key, 134 | 99 | 101 | 161 | 21 | 81),
        _ => false,
    };
    if strong {
        Some(MatchupTier::Strong)
    } else {
        None
    }
}

fn is_lane_counter_tier(candidate_key: u16, enemy_key: u16) -> Option<MatchupTier> {
    let hard = match candidate_key {
        // --- Top (Hard) ---
        54 => matches!(enemy_key, 24 | 23 | 133 | 10 | 126 | 39 | 157 | 777 | 164),
        887 => matches!(enemy_key, 516 | 14 | 31 | 897 | 36 | 57 | 223),
        67 => matches!(enemy_key, 86 | 122 | 875 | 82 | 14 | 420 | 36 | 31 | 75),
        133 => matches!(enemy_key, 86 | 122 | 875 | 14 | 420 | 75 | 36 | 31),
        58 => matches!(enemy_key, 157 | 777 | 92 | 39 | 164 | 10 | 84),
        122 => matches!(enemy_key, 14 | 75 | 516 | 57 | 31 | 36),
        114 => matches!(enemy_key, 82 | 897 | 14 | 31 | 516 | 420 | 57 | 36),
        82 => matches!(enemy_key, 54 | 516 | 420 | 57 | 14 | 31),
        24 => matches!(enemy_key, 164 | 39 | 23 | 10 | 157 | 777 | 75),
        17 => matches!(enemy_key, 67 | 23 | 75 | 86 | 24),
        2 => matches!(enemy_key, 82 | 516 | 14 | 57 | 31 | 75),
        79 => matches!(enemy_key, 24 | 164 | 92 | 157 | 777 | 39),
        78 => matches!(enemy_key, 164 | 92 | 39 | 24 | 240 | 799),
        420 => matches!(enemy_key, 14 | 516 | 57 | 897 | 31 | 223),
        74 => matches!(enemy_key, 122 | 875 | 86 | 420 | 106 | 75),
        98 => matches!(enemy_key, 24 | 23 | 157 | 777 | 67),
        83 => matches!(enemy_key, 122 | 86 | 14 | 31 | 17 | 74),
        875 => matches!(enemy_key, 14 | 31 | 516 | 897 | 36),
        10 => matches!(enemy_key, 14 | 516 | 31 | 36 | 57),
        266 => matches!(enemy_key, 14 | 31 | 516 | 75 | 57),
        41 => matches!(enemy_key, 57 | 14 | 516 | 31 | 86),
        27 => matches!(enemy_key, 24 | 164 | 39 | 92 | 58),
        85 => matches!(enemy_key, 122 | 86 | 875 | 14 | 75),
        240 => matches!(enemy_key, 10 | 126 | 150 | 41 | 83),
        516 => matches!(enemy_key, 150 | 126 | 41 | 86 | 875),
        // --- Mid (Hard) ---
        3 => matches!(enemy_key, 105 | 55 | 84 | 7 | 245 | 517),
        38 => matches!(enemy_key, 55 | 136 | 45 | 101 | 161 | 99 | 800),
        105 => matches!(enemy_key, 134 | 101 | 99 | 136 | 45 | 161),
        238 | 91 => matches!(enemy_key, 38 | 136 | 45 | 101 | 161 | 99),
        34 => matches!(enemy_key, 8 | 13 | 517 | 3 | 136 | 45),
        166 => matches!(enemy_key, 38 | 8 | 136 | 45 | 10 | 517),
        157 => matches!(enemy_key, 134 | 99 | 101 | 161 | 45 | 136 | 800),
        777 => matches!(enemy_key, 136 | 45 | 101 | 161 | 8),
        55 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99),
        517 => matches!(enemy_key, 45 | 136 | 3 | 127 | 90 | 800),
        7 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99),
        268 => matches!(enemy_key, 13 | 8 | 136 | 90 | 50),
        112 | 61 | 134 => matches!(enemy_key, 13 | 136 | 8 | 45 | 90),
        // --- Jungle (Hard) ---
        33 => matches!(enemy_key, 11 | 200 | 233 | 234 | 104 | 203),
        104 | 203 => matches!(enemy_key, 32 | 113 | 57 | 154 | 20 | 30 | 28),
        876 | 48 => matches!(enemy_key, 113 | 32 | 154 | 57 | 72 | 20 | 33),
        63 => matches!(enemy_key, 113 | 32 | 154 | 57 | 72 | 77 | 20 | 33 | 31),
        64 | 60 | 76 | 421 | 121 | 107 => matches!(enemy_key, 30 | 28 | 11 | 102 | 9 | 20 | 427),
        19 | 77 => matches!(enemy_key, 64 | 121 | 107 | 234 | 141 | 11 | 233),
        56 => matches!(enemy_key, 30 | 28 | 9 | 203),
        // --- Bot (Hard) ---
        51 => matches!(enemy_key, 67 | 145 | 901 | 360 | 895),
        15 => matches!(enemy_key, 51 | 53 | 25 | 111 | 202),
        119 => matches!(enemy_key, 67 | 901 | 81 | 96 | 222 | 29),
        895 => matches!(enemy_key, 360 | 119 | 18 | 96 | 901),
        498 => matches!(enemy_key, 145 | 360 | 18 | 236),
        115 => matches!(enemy_key, 67 | 360 | 895 | 901),
        // --- Support (Hard) ---
        53 => matches!(enemy_key, 16 | 37 | 350 | 99 | 101 | 161 | 143 | 63),
        412 => matches!(enemy_key, 12 | 89 | 526 | 497 | 555),
        89 | 111 | 526 => matches!(enemy_key, 16 | 37 | 350 | 99 | 101 | 161 | 63 | 143),
        40 => matches!(enemy_key, 89 | 12 | 526 | 497 | 111 | 555),
        25 => matches!(enemy_key, 53 | 412 | 111 | 89 | 555 | 526),
        201 => matches!(enemy_key, 111 | 89 | 12 | 526 | 53 | 412),
        44 => matches!(enemy_key, 89 | 111 | 12 | 526 | 555),
        223 => matches!(enemy_key, 53 | 412 | 111 | 89 | 555),
        888 => matches!(enemy_key, 12 | 89 | 526 | 111 | 497 | 555),
        _ => false,
    };
    if hard {
        return Some(MatchupTier::Hard);
    }

    let strong = match candidate_key {
        // --- Top (Strong) ---
        54 => matches!(enemy_key, 799 | 122 | 86 | 92),
        887 => matches!(enemy_key, 82 | 106 | 75 | 98),
        67 => matches!(enemy_key, 106 | 897 | 15 | 202),
        133 => matches!(enemy_key, 82 | 106 | 897),
        58 => matches!(enemy_key, 887 | 24 | 799 | 904),
        122 => matches!(enemy_key, 86 | 897 | 240 | 904 | 82),
        114 => matches!(enemy_key, 266 | 75 | 240 | 875 | 904),
        82 => matches!(enemy_key, 75 | 86 | 875 | 122 | 98),
        24 => matches!(enemy_key, 114 | 875 | 83 | 904),
        17 => matches!(enemy_key, 82 | 122 | 875 | 106 | 75),
        2 => matches!(enemy_key, 897 | 122 | 86 | 420),
        68 => matches!(enemy_key, 54 | 24 | 897 | 57 | 14 | 31 | 516 | 79 | 98),
        79 => matches!(enemy_key, 58 | 122 | 875 | 799 | 904),
        78 => matches!(enemy_key, 157 | 777 | 58 | 122),
        420 => matches!(enemy_key, 75 | 86 | 106 | 875 | 122),
        74 => matches!(enemy_key, 266 | 114 | 58 | 82),
        98 => matches!(enemy_key, 114 | 39 | 164 | 122),
        83 => matches!(enemy_key, 420 | 115 | 516 | 57 | 31),
        799 => matches!(enemy_key, 133 | 17 | 10 | 41 | 126 | 150 | 893 | 67),
        875 => matches!(enemy_key, 58 | 122 | 106 | 82 | 904),
        106 => matches!(enemy_key, 157 | 777 | 39 | 164 | 92 | 24 | 75 | 10 | 516),
        897 => matches!(enemy_key, 24 | 157 | 777 | 23 | 126 | 150 | 266 | 58),
        6 => matches!(enemy_key, 14 | 31 | 516 | 122 | 86 | 897 | 57 | 92 | 82),
        126 => matches!(enemy_key, 86 | 122 | 875 | 420 | 75 | 10 | 82 | 14),
        10 => matches!(enemy_key, 86 | 122 | 75 | 82 | 420),
        266 => matches!(enemy_key, 82 | 86 | 420 | 875 | 897),
        31 => matches!(enemy_key, 54 | 57 | 516 | 14 | 98 | 266 | 875),
        164 => matches!(enemy_key, 14 | 31 | 516 | 57 | 82 | 122 | 86 | 126 | 10),
        150 => matches!(enemy_key, 14 | 31 | 516 | 57 | 82 | 86 | 122 | 875 | 420),
        39 => matches!(enemy_key, 126 | 10 | 150 | 17 | 41 | 74 | 133 | 67 | 893),
        92 => matches!(enemy_key, 14 | 31 | 10 | 157 | 777 | 126 | 150 | 82 | 86),
        41 => matches!(enemy_key, 122 | 875 | 79 | 82 | 420),
        14 => matches!(enemy_key, 516 | 98 | 57 | 150 | 54),
        86 => matches!(enemy_key, 24 | 164 | 92 | 39 | 157 | 777 | 10),
        36 => matches!(enemy_key, 54 | 516 | 57 | 98 | 14 | 150 | 126),
        75 => matches!(enemy_key, 54 | 516 | 57 | 98 | 14 | 133 | 17),
        23 => matches!(enemy_key, 82 | 887 | 10 | 41 | 126 | 75 | 14),
        904 => matches!(enemy_key, 14 | 516 | 31 | 86 | 122 | 875),
        // --- Mid (Strong) ---
        3 => matches!(enemy_key, 893 | 103 | 131 | 711 | 50 | 800 | 805),
        38 => matches!(enemy_key, 7 | 103 | 134 | 112 | 910 | 893 | 805),
        112 | 61 | 134 => matches!(enemy_key, 127 | 69 | 4 | 517 | 50 | 1),
        105 => matches!(enemy_key, 112 | 910 | 800 | 4 | 115),
        238 | 91 => matches!(enemy_key, 134 | 112 | 910 | 800 | 115 | 163),
        34 => matches!(enemy_key, 517 | 268 | 127 | 50 | 69 | 1),
        166 => matches!(enemy_key, 268 | 13 | 55 | 7 | 103 | 238),
        893 => matches!(enemy_key, 112 | 134 | 45 | 136 | 8 | 13 | 268 | 101 | 161),
        910 => matches!(enemy_key, 13 | 8 | 136 | 45 | 34 | 90 | 50 | 69),
        157 => matches!(enemy_key, 112 | 910 | 103 | 142 | 115),
        777 => matches!(enemy_key, 134 | 112 | 910 | 103 | 142),
        50 => matches!(
            enemy_key,
            8 | 517 | 55 | 105 | 3 | 127 | 13 | 201 | 44 | 223 | 98 | 12 | 111
        ),
        103 => matches!(enemy_key, 45 | 136 | 112 | 134 | 910 | 99 | 101 | 90),
        55 => matches!(enemy_key, 112 | 134 | 910 | 800),
        517 => matches!(enemy_key, 13 | 1 | 99 | 101 | 161),
        268 => matches!(enemy_key, 127 | 69 | 910 | 112 | 4),
        7 => matches!(enemy_key, 112 | 134 | 910 | 800 | 142),
        84 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99 | 157 | 777 | 238 | 91),
        245 => matches!(enemy_key, 45 | 136 | 101 | 161 | 99 | 112 | 134 | 103),
        163 => matches!(enemy_key, 517 | 13 | 84 | 105 | 39 | 157 | 777 | 238),
        4 => matches!(enemy_key, 84 | 245 | 105 | 55 | 13 | 90),
        8 => matches!(enemy_key, 45 | 136 | 13 | 105 | 7 | 238),
        800 => matches!(enemy_key, 99 | 101 | 161 | 134 | 112 | 910),
        // --- Jungle (Strong) ---
        33 => matches!(enemy_key, 107 | 91 | 121 | 56),
        104 | 203 => matches!(enemy_key, 141 | 120 | 9 | 76 | 254),
        876 | 48 => matches!(enemy_key, 77 | 31 | 36 | 106 | 59),
        63 => matches!(enemy_key, 201 | 44 | 223 | 98 | 3 | 12 | 89 | 526),
        56 => matches!(enemy_key, 203 | 121 | 104 | 76 | 28),
        64 | 60 | 76 | 421 | 121 | 107 => {
            matches!(enemy_key, 141 | 32 | 113 | 876 | 120 | 154 | 57)
        }
        254 | 59 => matches!(enemy_key, 30 | 28 | 76 | 104 | 203 | 9 | 121),
        19 | 77 => matches!(enemy_key, 91 | 950 | 35 | 60 | 120),
        234 => matches!(enemy_key, 30 | 28 | 9 | 141 | 11 | 427 | 20 | 32),
        120 => matches!(enemy_key, 30 | 28 | 104 | 203 | 141 | 9 | 76),
        5 => matches!(enemy_key, 30 | 28 | 104 | 203 | 121 | 60 | 76 | 9),
        131 => matches!(enemy_key, 30 | 28 | 141 | 104 | 203 | 11 | 9),
        113 => matches!(enemy_key, 234 | 233 | 120 | 141 | 107 | 121),
        32 => matches!(enemy_key, 11 | 234 | 141 | 107 | 200 | 233),
        154 => matches!(enemy_key, 30 | 28 | 113 | 57 | 32 | 20),
        20 => matches!(enemy_key, 28 | 30 | 141 | 120 | 9 | 102),
        200 => matches!(enemy_key, 141 | 30 | 28 | 32 | 113 | 9),
        11 => matches!(enemy_key, 30 | 28 | 141 | 120 | 102 | 876),
        233 => matches!(enemy_key, 30 | 28 | 9 | 104 | 203 | 141),
        28 => matches!(enemy_key, 11 | 102 | 141 | 30 | 120),
        30 => matches!(enemy_key, 113 | 32 | 57 | 154 | 20 | 72),
        // --- Bot (Strong) ---
        51 => matches!(enemy_key, 119 | 222 | 96 | 29),
        15 => matches!(enemy_key, 22 | 110 | 81 | 99 | 143),
        119 => matches!(enemy_key, 145 | 221 | 523 | 236 | 202),
        895 => matches!(enemy_key, 236 | 901 | 222 | 29 | 523),
        236 | 429 => matches!(enemy_key, 96 | 901 | 222 | 29 | 221 | 523),
        498 => matches!(enemy_key, 254 | 64 | 119 | 895 | 429),
        22 => matches!(enemy_key, 145 | 67 | 429 | 119 | 901 | 360),
        110 => matches!(enemy_key, 67 | 145 | 901 | 360 | 895 | 222),
        360 => matches!(enemy_key, 21 | 22 | 81 | 202 | 115 | 96),
        81 => matches!(enemy_key, 119 | 429 | 360 | 895 | 145),
        21 => matches!(enemy_key, 202 | 22 | 110 | 96 | 523 | 222),
        145 => matches!(enemy_key, 81 | 202 | 96 | 901 | 222 | 523),
        222 => matches!(enemy_key, 202 | 81 | 901 | 523), // removed Ez/Kog overclaims
        18 => matches!(enemy_key, 96 | 901 | 222 | 29 | 523 | 202 | 115),
        202 => matches!(enemy_key, 67 | 145 | 523 | 22 | 96),
        221 => matches!(enemy_key, 96 | 901 | 202 | 81 | 22),
        523 => matches!(enemy_key, 901 | 96 | 29 | 222),
        96 => matches!(enemy_key, 81 | 202 | 901 | 22 | 15),
        29 => matches!(enemy_key, 96 | 901 | 523 | 222 | 81),
        901 => matches!(enemy_key, 96 | 22 | 202 | 15),
        804 => matches!(enemy_key, 67 | 901 | 222 | 523 | 202),
        // --- Support (Strong) ---
        53 => matches!(enemy_key, 902 | 117 | 267 | 43),
        412 => matches!(enemy_key, 25 | 111 | 53),
        89 | 111 | 526 => matches!(enemy_key, 267 | 117 | 902 | 43 | 147 | 350),
        40 => matches!(enemy_key, 80 | 57 | 78 | 154 | 32),
        25 => matches!(enemy_key, 80 | 57 | 32 | 154),
        44 => matches!(enemy_key, 497 | 80 | 57 | 154),
        143 | 101 | 161 | 99 => matches!(enemy_key, 201 | 44 | 223 | 98 | 3 | 12 | 89),
        16 | 37 | 902 | 147 | 43 => matches!(enemy_key, 63 | 143 | 99 | 101 | 161),
        117 => matches!(enemy_key, 63 | 143 | 99 | 101 | 161 | 12 | 497 | 555 | 245),
        267 => matches!(enemy_key, 63 | 143 | 99 | 101 | 161 | 201 | 44 | 223),
        432 => matches!(enemy_key, 201 | 44 | 223 | 98 | 3 | 16 | 37 | 350),
        555 => matches!(enemy_key, 16 | 37 | 350 | 99 | 101 | 161 | 143 | 63),
        497 => matches!(enemy_key, 16 | 37 | 350 | 99 | 101 | 161),
        12 => matches!(enemy_key, 16 | 37 | 350 | 147 | 143 | 63 | 99),
        350 => matches!(enemy_key, 201 | 44 | 223 | 16 | 37),
        _ => false,
    };
    if strong {
        Some(MatchupTier::Strong)
    } else {
        None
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
        let lift = if same_lane { 26 } else { 18 };
        return Some((lift, CounterKind::StealsGameUlt));
    }
    if let Some(tier) = is_kit_shutdown_tier(candidate_key, enemy_key) {
        let lift = if same_lane {
            tier.same_lane_bonus()
        } else {
            tier.cross_lane_kit_bonus()
        };
        return Some((lift, CounterKind::KitShutdown));
    }
    if same_lane && let Some(tier) = is_lane_counter_tier(candidate_key, enemy_key) {
        return Some((tier.same_lane_bonus(), CounterKind::LaneCounter));
    }
    None
}

/// Returns the penalty magnitude when `enemy_key` directly counters `candidate_key`.
pub fn countered_by_enemy(candidate_key: u16, enemy_key: u16, same_lane: bool) -> Option<i32> {
    if enemy_key == 517 && is_sylas_top_ult(candidate_key) {
        return Some(if same_lane { 22 } else { 12 });
    }
    if let Some(tier) = is_kit_shutdown_tier(enemy_key, candidate_key) {
        return Some(if same_lane {
            tier.same_lane_penalty()
        } else {
            tier.cross_lane_kit_penalty()
        });
    }
    if same_lane && let Some(tier) = is_lane_counter_tier(enemy_key, candidate_key) {
        return Some(tier.same_lane_penalty());
    }
    None
}

/// Symmetric iconic Bot+Supp, Mid+JG, and Top+JG duo synergy lookup (130+ pairings).
pub fn is_iconic_duo(a: u16, b: u16) -> bool {
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    matches!(
        (x, y),
        // Lucian + Nami / Milio / Braum / Renata / Yuumi
        (236, 267) | (236, 902) | (201, 236) | (236, 888) | (236, 350)
        // Xayah + Rakan / Nautilus / Braum
        | (497, 498) | (111, 498) | (201, 498)
        // Caitlyn + Lux / Morgana / Karma / Mel / Neeko / Bard / Zyra
        | (51, 99) | (25, 51) | (43, 51) | (51, 800) | (51, 518) | (51, 432) | (51, 143)
        // Kog'Maw + Lulu / Milio / Braum / Renata / Yuumi
        | (96, 117) | (96, 902) | (96, 201) | (96, 888) | (96, 350)
        // Jinx + Lulu / Milio / Thresh / Tahm Kench / Braum / Janna
        | (117, 222) | (222, 902) | (222, 412) | (222, 223) | (201, 222) | (40, 222)
        // Kai'Sa + Nautilus / Rell / Leona / Vi / Rakan / Alistar / Maokai
        | (111, 145) | (145, 526) | (89, 145) | (145, 254) | (145, 497) | (12, 145) | (57, 145)
        // Samira + Rell / Nautilus / Alistar / Leona / Renata
        | (360, 526) | (111, 360) | (12, 360) | (89, 360) | (360, 888)
        // Kalista + Renata / Thresh / Rell / Alistar / Nautilus / Leona
        | (429, 888) | (412, 429) | (429, 526) | (12, 429) | (111, 429) | (89, 429)
        // Draven + Nautilus / Thresh / Leona / Pyke / Renata / Janna
        | (111, 119) | (119, 412) | (89, 119) | (119, 555) | (119, 888) | (40, 119)
        // Zeri + Yuumi / Lulu / Milio / Renata / Janna
        | (221, 350) | (117, 221) | (221, 902) | (221, 888) | (40, 221)
        // Twitch + Lulu / Yuumi / Milio / Rakan / Braum / Taric
        | (29, 117) | (29, 350) | (29, 902) | (29, 497) | (29, 201) | (29, 44)
        // Miss Fortune + Amumu / Leona / Rell / Seraphine / Nautilus / Neeko
        | (21, 32) | (21, 89) | (21, 526) | (21, 147) | (21, 111) | (21, 518)
        // Aphelios + Thresh / Lulu / Milio / Braum / Renata
        | (412, 523) | (117, 523) | (523, 902) | (201, 523) | (523, 888)
        // Jhin + Morgana / Zyra / Karma / Hwei / Xerath / Lux / Vel'Koz / Bard
        | (25, 202) | (143, 202) | (43, 202) | (202, 910) | (101, 202) | (99, 202) | (161, 202) | (202, 432)
        // Ezreal + Karma / Lux / Leona / Braum / Bard / Yuumi
        | (43, 81) | (81, 99) | (81, 89) | (81, 201) | (81, 432) | (81, 350)
        // Varus + Tahm Kench / Karma / Braum / Renata / Lulu / Milio
        | (110, 223) | (43, 110) | (110, 201) | (110, 888) | (110, 117) | (110, 902)
        // Ashe + Braum / Seraphine / Milio / Zyra / Lulu / Miss Fortune
        | (22, 201) | (22, 147) | (22, 902) | (22, 143) | (22, 117)
        // Smolder + Milio / Lulu / Nautilus / Braum
        | (901, 902) | (117, 901) | (111, 901) | (201, 901)
        // Nilah + Taric / Sona / Soraka / Rakan / Yuumi / Renata
        | (44, 895) | (37, 895) | (16, 895) | (497, 895) | (350, 895) | (888, 895)
        // Yunara + Lulu / Milio / Braum / Nautilus / Rell
        | (117, 804) | (804, 902) | (201, 804) | (111, 804) | (526, 804)
        // Sivir + Yuumi / Lulu / Milio / Karma
        | (15, 350) | (15, 117) | (15, 902) | (15, 43)
        // Tristana + Rell / Nautilus / Leona / Alistar
        | (18, 526) | (18, 111) | (18, 89) | (12, 18)
        // Vayne + Lulu / Milio / Braum / Poppy (wall stun) / Anivia (wall)
        | (67, 117) | (67, 902) | (67, 201) | (67, 78) | (34, 67)
        // Senna + Tahm Kench / Cho'Gath / Sion / Seraphine
        | (223, 235) | (31, 235) | (14, 235) | (147, 235)
        // Yasuo + Diana / Malphite / Yone / Gragas / Alistar / Zac / Lee Sin / Vi / Wukong / Ornn
        | (131, 157) | (54, 157) | (157, 777) | (79, 157) | (12, 157) | (154, 157)
        | (64, 157) | (157, 254) | (62, 157) | (157, 516)
        // Orianna + Jarvan IV / Rakan / Malphite / Vi / Lee Sin / Nocturne / Ambessa / Wukong / Zac
        | (59, 61) | (61, 497) | (54, 61) | (61, 254) | (61, 64) | (56, 61) | (61, 799) | (61, 62) | (61, 154)
        // Aurora + Jarvan IV / Amumu / Kennen / Ornn / Rell
        | (59, 893) | (32, 893) | (85, 893) | (516, 893) | (526, 893)
        // Hwei + Jarvan IV / Leona / Ornn
        | (59, 910) | (89, 910) | (516, 910)
        // Mel + Lux / Nautilus / Amumu / Maokai
        | (99, 800) | (111, 800) | (32, 800) | (57, 800)
        // Naafiri + Jarvan IV / Sejuani / Shen
        | (59, 950) | (113, 950) | (98, 950)
        // Nidalee + Renekton / Pantheon / Twisted Fate / Lissandra
        | (58, 76) | (76, 80) | (4, 76) | (76, 127)
        // Elise + Renekton / Twisted Fate / Pantheon / Lissandra
        | (58, 60) | (4, 60) | (60, 80) | (60, 127)
        // Sejuani + Jax / Irelia / Yone / Renekton / Briar / Yasuo / Ambessa
        | (24, 113) | (39, 113) | (113, 777) | (58, 113) | (113, 233) | (113, 157) | (113, 799)
        // Ivern + Rengar / Bel'Veth / Caitlyn / Master Yi / Diana
        | (107, 427) | (200, 427) | (51, 427) | (11, 427) | (131, 427)
        // Nocturne + Shen / Twisted Fate / Galio / Orianna / Karthus
        | (56, 98) | (4, 56) | (3, 56) | (30, 56)
        // Submarine & global combos: Shen + Rengar / Zac / Ambessa / Kai'Sa
        | (98, 107) | (98, 154) | (98, 799) | (98, 145)
        // Reset enabler combos: Viego + Lissandra / Malzahar / Nautilus
        | (127, 234) | (90, 234) | (111, 234)
        // Katarina + Amumu / Leona / Jarvan IV
        | (32, 55) | (55, 89) | (55, 59)
        // Locke + Jarvan IV / Vi
        | (59, 805) | (254, 805)
        // Zaahen + Jarvan IV / Lulu
        | (59, 904) | (117, 904)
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
        26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 43, 44, 45, 48, 50, 51, 53,
        54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 67, 68, 69, 72, 74, 75, 76, 77, 78, 79, 80, 81,
        82, 83, 84, 85, 86, 89, 90, 91, 92, 96, 98, 99, 101, 102, 103, 104, 105, 106, 107, 110,
        111, 112, 113, 114, 115, 117, 119, 120, 121, 122, 126, 127, 131, 133, 134, 136, 141, 142,
        143, 145, 147, 150, 154, 157, 161, 163, 164, 166, 200, 201, 202, 203, 221, 222, 223, 233,
        234, 235, 236, 238, 240, 245, 246, 254, 266, 267, 268, 350, 360, 412, 420, 421, 427, 429,
        432, 497, 498, 516, 517, 518, 523, 526, 555, 711, 777, 799, 800, 804, 805, 875, 876, 887,
        888, 893, 895, 897, 901, 902, 904, 910, 950,
    ]
}
