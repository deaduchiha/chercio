#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    Physical,
    Magic,
    Hybrid,
}

pub const HYPERCARRY: u16 = 1 << 0;
pub const ENCHANTER: u16 = 1 << 1;
pub const KNOCKUP: u16 = 1 << 2;
pub const TANK_SHRED: u16 = 1 << 3;
pub const ANTI_DIVE: u16 = 1 << 4;
pub const BLIND_SAFE: u16 = 1 << 5;
pub const POKE: u16 = 1 << 6;
pub const AOE_WOMBO: u16 = 1 << 7;
pub const SUSTAIN_HEAL: u16 = 1 << 8;
pub const SPLIT_PUSH: u16 = 1 << 9;
pub const GLOBAL_PRESSURE: u16 = 1 << 10;
pub const ANTI_MOBILITY: u16 = 1 << 11;
pub const HEAVY_SHIELDS: u16 = 1 << 12;
pub const CRIT_AUTO: u16 = 1 << 13;
pub const SUPPRESSION: u16 = 1 << 14;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChampTags(pub u16);

impl ChampTags {
    pub const fn new(bits: u16) -> Self {
        Self(bits)
    }

    pub const fn has(self, flag: u16) -> bool {
        (self.0 & flag) != 0
    }

    pub const fn with(self, flag: u16) -> Self {
        Self(self.0 | flag)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChampProfile {
    pub ad: u8,
    pub ap: u8,
    pub frontline: u8,
    pub engage: u8,
    pub peel: u8,
    pub cc: u8,
    pub waveclear: u8,
    pub range: u8,
    pub dive: u8,
    pub early: u8,
    pub mid: u8,
    pub late: u8,
    pub tags: ChampTags,
}

impl ChampProfile {
    pub const fn damage_kind(self) -> DamageKind {
        if self.ad >= 65 {
            DamageKind::Physical
        } else if self.ap >= 65 {
            DamageKind::Magic
        } else {
            DamageKind::Hybrid
        }
    }

    /// Relative damage contribution weight so supports/tanks don't skew team AD/AP split.
    pub const fn damage_weight(self) -> u32 {
        if self.tags.has(ENCHANTER) {
            1
        } else if self.frontline >= 3 && !self.tags.has(TANK_SHRED) {
            2
        } else {
            4
        }
    }
}

#[allow(clippy::too_many_arguments)]
const fn p(
    ad: u8,
    ap: u8,
    frontline: u8,
    engage: u8,
    peel: u8,
    cc: u8,
    waveclear: u8,
    range: u8,
    dive: u8,
    early: u8,
    mid: u8,
    late: u8,
    tags: u16,
) -> ChampProfile {
    ChampProfile {
        ad,
        ap,
        frontline,
        engage,
        peel,
        cc,
        waveclear,
        range,
        dive,
        early,
        mid,
        late,
        tags: ChampTags::new(tags),
    }
}

pub fn lookup_profile_by_key(key: u16) -> Option<ChampProfile> {
    let prof = match key {
        // --- A ---
        // Aatrox
        266 => p(
            95,
            5,
            2,
            2,
            1,
            2,
            2,
            1,
            2,
            2,
            3,
            2,
            KNOCKUP | BLIND_SAFE | SUSTAIN_HEAL,
        ),
        // Ahri
        103 => p(5, 95, 0, 2, 1, 2, 3, 2, 2, 2, 3, 2, BLIND_SAFE),
        // Akali
        84 => p(15, 85, 0, 1, 0, 0, 1, 0, 3, 2, 3, 2, 0),
        // Akshan
        166 => p(90, 10, 0, 0, 0, 0, 2, 2, 2, 3, 2, 2, SPLIT_PUSH),
        // Alistar
        12 => p(
            10,
            90,
            3,
            3,
            3,
            3,
            0,
            0,
            2,
            2,
            2,
            2,
            KNOCKUP | ANTI_DIVE | AOE_WOMBO,
        ),
        // Ambessa
        799 => p(95, 5, 2, 2, 0, 1, 2, 0, 3, 2, 3, 2, BLIND_SAFE | SPLIT_PUSH),
        // Amumu
        32 => p(5, 95, 3, 3, 1, 3, 2, 0, 2, 2, 3, 2, AOE_WOMBO | TANK_SHRED),
        // Anivia
        34 => p(
            0,
            100,
            0,
            1,
            2,
            2,
            3,
            2,
            0,
            1,
            3,
            3,
            ANTI_DIVE | AOE_WOMBO | ANTI_MOBILITY,
        ),
        // Annie
        1 => p(0, 100, 0, 2, 2, 3, 2, 2, 1, 2, 3, 2, AOE_WOMBO),
        // Aphelios
        523 => p(90, 10, 0, 0, 0, 1, 2, 3, 0, 1, 2, 3, HYPERCARRY | AOE_WOMBO),
        // Ashe
        22 => p(
            90,
            10,
            0,
            2,
            2,
            2,
            2,
            3,
            0,
            2,
            2,
            2,
            BLIND_SAFE | POKE | GLOBAL_PRESSURE,
        ),
        // Aurelion Sol
        136 => p(0, 100, 0, 1, 1, 2, 3, 3, 0, 1, 2, 3, TANK_SHRED | AOE_WOMBO),
        // Aurora
        893 => p(5, 95, 0, 2, 0, 1, 2, 2, 2, 2, 3, 3, AOE_WOMBO | BLIND_SAFE),
        // Azir
        268 => p(
            5,
            95,
            0,
            2,
            2,
            2,
            3,
            3,
            1,
            1,
            2,
            3,
            KNOCKUP | AOE_WOMBO | BLIND_SAFE | TANK_SHRED,
        ),

        // --- B ---
        // Bard
        432 => p(15, 85, 1, 2, 2, 2, 0, 2, 1, 2, 3, 2, SUSTAIN_HEAL),
        // Bel'Veth
        200 => p(
            90,
            10,
            1,
            1,
            0,
            1,
            2,
            0,
            2,
            2,
            3,
            3,
            KNOCKUP | TANK_SHRED | SPLIT_PUSH,
        ),
        // Blitzcrank
        53 => p(15, 85, 2, 3, 1, 3, 0, 1, 1, 3, 2, 1, KNOCKUP),
        // Brand
        63 => p(0, 100, 0, 0, 1, 1, 3, 2, 0, 2, 3, 2, TANK_SHRED | AOE_WOMBO),
        // Braum
        201 => p(
            15,
            85,
            3,
            1,
            3,
            2,
            0,
            0,
            0,
            2,
            2,
            2,
            KNOCKUP | ANTI_DIVE | BLIND_SAFE,
        ),
        // Briar
        233 => p(
            95,
            5,
            2,
            2,
            0,
            2,
            1,
            0,
            3,
            2,
            3,
            2,
            KNOCKUP | SUSTAIN_HEAL | GLOBAL_PRESSURE,
        ),

        // --- C ---
        // Caitlyn
        51 => p(95, 5, 0, 0, 1, 1, 3, 3, 0, 3, 2, 3, POKE | BLIND_SAFE),
        // Camille
        164 => p(
            85,
            15,
            2,
            3,
            0,
            2,
            1,
            0,
            3,
            2,
            3,
            3,
            KNOCKUP | TANK_SHRED | SPLIT_PUSH,
        ),
        // Cassiopeia
        69 => p(
            0,
            100,
            1,
            1,
            2,
            2,
            2,
            2,
            0,
            2,
            3,
            3,
            TANK_SHRED | ANTI_DIVE | ANTI_MOBILITY,
        ),
        // Cho'Gath
        31 => p(10, 90, 3, 1, 1, 2, 2, 1, 0, 1, 2, 3, KNOCKUP | TANK_SHRED),
        // Corki
        42 => p(
            70,
            30,
            0,
            1,
            0,
            0,
            3,
            3,
            1,
            2,
            3,
            3,
            POKE | BLIND_SAFE | TANK_SHRED,
        ),

        // --- D ---
        // Darius
        122 => p(95, 5, 2, 1, 0, 1, 2, 0, 1, 3, 2, 2, SUSTAIN_HEAL),
        // Diana
        131 => p(10, 90, 1, 3, 0, 2, 2, 0, 3, 2, 3, 2, KNOCKUP | AOE_WOMBO),
        // Dr. Mundo
        36 => p(70, 30, 3, 0, 0, 0, 2, 1, 1, 1, 3, 3, SUSTAIN_HEAL | POKE),
        // Draven
        119 => p(95, 5, 0, 0, 1, 1, 2, 2, 1, 3, 3, 2, 0),

        // --- E ---
        // Ekko
        245 => p(10, 90, 0, 1, 0, 1, 2, 0, 3, 2, 3, 2, SPLIT_PUSH),
        // Elise
        60 => p(10, 90, 1, 2, 0, 1, 1, 1, 3, 3, 2, 1, 0),
        // Evelynn
        28 => p(0, 100, 0, 1, 0, 1, 1, 0, 3, 1, 3, 2, 0),
        // Ezreal
        81 => p(
            70,
            30,
            0,
            0,
            1,
            0,
            1,
            3,
            0,
            2,
            3,
            2,
            POKE | ANTI_DIVE | BLIND_SAFE,
        ),

        // --- F ---
        // Fiddlesticks
        9 => p(
            0,
            100,
            0,
            3,
            2,
            3,
            2,
            1,
            2,
            1,
            3,
            3,
            AOE_WOMBO | SUSTAIN_HEAL,
        ),
        // Fiora
        114 => p(
            90,
            10,
            1,
            0,
            0,
            0,
            1,
            0,
            2,
            2,
            3,
            3,
            TANK_SHRED | SPLIT_PUSH,
        ),
        // Fizz
        105 => p(10, 90, 0, 2, 0, 1, 1, 0, 3, 2, 3, 2, KNOCKUP),

        // --- G ---
        // Galio
        3 => p(
            10,
            90,
            3,
            3,
            2,
            3,
            2,
            0,
            2,
            2,
            3,
            2,
            KNOCKUP | ANTI_DIVE | GLOBAL_PRESSURE | AOE_WOMBO,
        ),
        // Gangplank
        41 => p(
            85,
            15,
            0,
            0,
            0,
            0,
            3,
            2,
            0,
            2,
            2,
            3,
            AOE_WOMBO | GLOBAL_PRESSURE | POKE,
        ),
        // Garen
        86 => p(95, 5, 2, 1, 0, 1, 2, 0, 2, 2, 3, 2, SPLIT_PUSH),
        // Gnar
        150 => p(
            85,
            15,
            2,
            3,
            1,
            3,
            2,
            2,
            2,
            2,
            3,
            3,
            KNOCKUP | AOE_WOMBO | BLIND_SAFE | SPLIT_PUSH,
        ),
        // Gragas
        79 => p(
            5,
            95,
            2,
            2,
            3,
            2,
            2,
            1,
            2,
            2,
            3,
            2,
            KNOCKUP | ANTI_DIVE | BLIND_SAFE | SUSTAIN_HEAL,
        ),
        // Graves
        104 => p(95, 5, 1, 0, 0, 0, 2, 1, 1, 2, 3, 2, BLIND_SAFE),
        // Gwen
        887 => p(5, 95, 1, 0, 0, 0, 2, 0, 2, 1, 3, 3, TANK_SHRED | SPLIT_PUSH),

        // --- H ---
        // Hecarim
        120 => p(90, 10, 2, 3, 0, 2, 2, 0, 3, 2, 3, 2, AOE_WOMBO),
        // Heimerdinger
        74 => p(0, 100, 0, 0, 2, 1, 3, 2, 0, 3, 2, 2, POKE | ANTI_DIVE),
        // Hwei
        910 => p(
            0,
            100,
            0,
            1,
            2,
            2,
            3,
            3,
            0,
            2,
            3,
            3,
            POKE | AOE_WOMBO | BLIND_SAFE,
        ),

        // --- I ---
        // Illaoi
        420 => p(
            95,
            5,
            2,
            0,
            0,
            0,
            2,
            0,
            1,
            2,
            3,
            2,
            SPLIT_PUSH | SUSTAIN_HEAL,
        ),
        // Irelia
        39 => p(80, 20, 1, 2, 0, 1, 2, 0, 3, 2, 3, 2, SPLIT_PUSH),
        // Ivern
        427 => p(
            0,
            100,
            1,
            1,
            3,
            2,
            1,
            2,
            0,
            2,
            3,
            2,
            ENCHANTER | SUSTAIN_HEAL | ANTI_DIVE | KNOCKUP,
        ),

        // --- J ---
        // Janna
        40 => p(
            0,
            100,
            0,
            0,
            3,
            2,
            1,
            2,
            0,
            2,
            3,
            3,
            ENCHANTER | ANTI_DIVE | KNOCKUP | SUSTAIN_HEAL,
        ),
        // Jarvan IV
        59 => p(
            90,
            10,
            2,
            3,
            0,
            2,
            2,
            0,
            3,
            3,
            3,
            2,
            KNOCKUP | AOE_WOMBO | BLIND_SAFE,
        ),
        // Jax
        24 => p(75, 25, 2, 1, 0, 1, 1, 0, 2, 1, 3, 3, SPLIT_PUSH),
        // Jayce
        126 => p(90, 10, 0, 0, 1, 1, 2, 3, 1, 3, 3, 2, POKE | SPLIT_PUSH),
        // Jhin
        202 => p(95, 5, 0, 2, 1, 2, 2, 3, 0, 2, 3, 2, BLIND_SAFE | POKE),
        // Jinx
        222 => p(95, 5, 0, 0, 0, 1, 3, 3, 0, 1, 2, 3, HYPERCARRY | AOE_WOMBO),

        // --- K ---
        // K'Sante
        897 => p(
            85,
            15,
            3,
            2,
            2,
            3,
            2,
            0,
            2,
            2,
            3,
            3,
            KNOCKUP | ANTI_DIVE | BLIND_SAFE,
        ),
        // Kai'Sa
        145 => p(
            60,
            40,
            0,
            1,
            0,
            0,
            2,
            2,
            2,
            1,
            3,
            3,
            HYPERCARRY | TANK_SHRED | BLIND_SAFE,
        ),
        // Kalista
        429 => p(95, 5, 0, 2, 2, 1, 1, 1, 1, 3, 3, 1, KNOCKUP),
        // Karma
        43 => p(
            0,
            100,
            0,
            1,
            3,
            1,
            2,
            2,
            0,
            3,
            2,
            2,
            ENCHANTER | POKE | BLIND_SAFE | SUSTAIN_HEAL,
        ),
        // Karthus
        30 => p(
            0,
            100,
            0,
            0,
            0,
            0,
            3,
            2,
            1,
            1,
            3,
            3,
            GLOBAL_PRESSURE | AOE_WOMBO,
        ),
        // Kassadin
        38 => p(0, 100, 0, 1, 0, 0, 2, 0, 3, 1, 2, 3, 0),
        // Katarina
        55 => p(15, 85, 0, 1, 0, 0, 2, 0, 3, 1, 3, 2, AOE_WOMBO),
        // Kayle
        10 => p(
            20,
            80,
            0,
            0,
            2,
            0,
            2,
            2,
            0,
            1,
            2,
            3,
            HYPERCARRY | SUSTAIN_HEAL,
        ),
        // Kayn
        141 => p(
            95,
            5,
            2,
            2,
            0,
            1,
            2,
            0,
            3,
            2,
            3,
            2,
            KNOCKUP | TANK_SHRED | SUSTAIN_HEAL,
        ),
        // Kennen
        85 => p(5, 95, 0, 3, 1, 3, 2, 2, 2, 2, 3, 2, AOE_WOMBO),
        // Kha'Zix
        121 => p(100, 0, 0, 1, 0, 0, 1, 0, 3, 2, 3, 2, 0),
        // Kindred
        203 => p(95, 5, 0, 0, 2, 0, 1, 2, 1, 2, 3, 3, TANK_SHRED | ANTI_DIVE),
        // Kled
        240 => p(95, 5, 2, 3, 0, 1, 1, 0, 3, 3, 2, 1, 0),
        // Kog'Maw
        96 => p(
            55,
            45,
            0,
            0,
            0,
            0,
            2,
            3,
            0,
            1,
            2,
            3,
            HYPERCARRY | TANK_SHRED,
        ),

        // --- L ---
        // LeBlanc
        7 => p(5, 95, 0, 2, 0, 1, 2, 2, 3, 3, 3, 1, POKE),
        // Lee Sin
        64 => p(95, 5, 1, 2, 1, 2, 1, 0, 3, 3, 2, 1, KNOCKUP | BLIND_SAFE),
        // Leona
        89 => p(10, 90, 3, 3, 2, 3, 0, 0, 2, 2, 2, 2, AOE_WOMBO),
        // Lillia
        876 => p(0, 100, 1, 2, 0, 2, 2, 1, 1, 2, 3, 3, TANK_SHRED | AOE_WOMBO),
        // Lissandra
        127 => p(
            0,
            100,
            1,
            3,
            2,
            3,
            2,
            1,
            2,
            2,
            3,
            2,
            ANTI_DIVE | ANTI_MOBILITY | AOE_WOMBO,
        ),
        // Locke
        805 => p(5, 95, 0, 1, 0, 1, 2, 1, 3, 2, 3, 2, 0),
        // Lucian
        236 => p(95, 5, 0, 0, 0, 0, 2, 1, 2, 3, 3, 1, 0),
        // Lulu
        117 => p(
            0,
            100,
            0,
            0,
            3,
            2,
            1,
            2,
            0,
            2,
            3,
            3,
            ENCHANTER | ANTI_DIVE | ANTI_MOBILITY | BLIND_SAFE | KNOCKUP,
        ),
        // Lux
        99 => p(0, 100, 0, 1, 2, 2, 3, 3, 0, 2, 3, 2, POKE | AOE_WOMBO),

        // --- M ---
        // Malphite
        54 => p(5, 95, 3, 3, 0, 3, 1, 0, 2, 1, 3, 2, KNOCKUP | AOE_WOMBO),
        // Malzahar
        90 => p(
            0,
            100,
            0,
            1,
            2,
            3,
            3,
            2,
            0,
            1,
            3,
            2,
            ANTI_MOBILITY | ANTI_DIVE,
        ),
        // Maokai
        57 => p(0, 100, 3, 3, 2, 3, 1, 1, 1, 2, 3, 2, AOE_WOMBO | ANTI_DIVE),
        // Master Yi
        11 => p(
            90,
            10,
            0,
            0,
            0,
            0,
            1,
            0,
            2,
            1,
            3,
            3,
            HYPERCARRY | TANK_SHRED,
        ),
        // Mel
        800 => p(
            0,
            100,
            0,
            0,
            2,
            1,
            3,
            3,
            0,
            2,
            3,
            2,
            POKE | ANTI_DIVE | BLIND_SAFE,
        ),
        // Milio
        902 => p(
            0,
            100,
            0,
            0,
            3,
            1,
            0,
            2,
            0,
            2,
            3,
            3,
            ENCHANTER | ANTI_DIVE | SUSTAIN_HEAL | BLIND_SAFE,
        ),
        // Miss Fortune
        21 => p(90, 10, 0, 0, 0, 0, 2, 3, 0, 3, 3, 2, AOE_WOMBO | POKE),
        // Mordekaiser
        82 => p(5, 95, 2, 1, 0, 1, 2, 0, 1, 2, 3, 2, TANK_SHRED),
        // Morgana
        25 => p(0, 100, 0, 1, 3, 2, 2, 2, 0, 2, 2, 2, ANTI_DIVE | AOE_WOMBO),

        // --- N ---
        // Naafiri
        950 => p(100, 0, 0, 2, 0, 0, 2, 0, 3, 2, 3, 2, 0),
        // Nami
        267 => p(
            0,
            100,
            0,
            2,
            3,
            2,
            0,
            2,
            0,
            3,
            2,
            2,
            ENCHANTER | KNOCKUP | SUSTAIN_HEAL | BLIND_SAFE,
        ),
        // Nasus
        75 => p(90, 10, 2, 0, 1, 1, 2, 0, 1, 1, 3, 3, SPLIT_PUSH),
        // Nautilus
        111 => p(
            10,
            90,
            3,
            3,
            2,
            3,
            0,
            1,
            2,
            3,
            2,
            2,
            KNOCKUP | BLIND_SAFE | ANTI_MOBILITY,
        ),
        // Neeko
        518 => p(0, 100, 0, 3, 1, 3, 2, 2, 2, 2, 3, 2, KNOCKUP | AOE_WOMBO),
        // Nidalee
        76 => p(10, 90, 0, 0, 1, 0, 1, 3, 2, 3, 2, 1, POKE | SUSTAIN_HEAL),
        // Nilah
        895 => p(
            95,
            5,
            1,
            2,
            1,
            1,
            2,
            0,
            2,
            1,
            3,
            3,
            HYPERCARRY | AOE_WOMBO | SUSTAIN_HEAL,
        ),
        // Nocturne
        56 => p(95, 5, 1, 3, 0, 1, 2, 0, 3, 2, 3, 2, GLOBAL_PRESSURE),
        // Nunu & Willump
        20 => p(10, 90, 3, 2, 1, 2, 2, 0, 1, 3, 2, 1, KNOCKUP | SUSTAIN_HEAL),

        // --- O ---
        // Olaf
        2 => p(90, 10, 2, 2, 0, 0, 2, 0, 2, 3, 3, 1, SUSTAIN_HEAL),
        // Orianna
        61 => p(
            0,
            100,
            0,
            2,
            2,
            2,
            3,
            3,
            0,
            2,
            3,
            3,
            KNOCKUP | AOE_WOMBO | BLIND_SAFE,
        ),
        // Ornn
        516 => p(
            35,
            65,
            3,
            3,
            2,
            3,
            2,
            0,
            1,
            2,
            3,
            3,
            KNOCKUP | AOE_WOMBO | BLIND_SAFE,
        ),

        // --- P ---
        // Pantheon
        80 => p(95, 5, 1, 3, 1, 2, 1, 1, 3, 3, 2, 1, GLOBAL_PRESSURE),
        // Poppy
        78 => p(
            90,
            10,
            3,
            2,
            3,
            2,
            1,
            0,
            1,
            2,
            3,
            2,
            ANTI_DIVE | ANTI_MOBILITY | KNOCKUP,
        ),
        // Pyke
        555 => p(95, 5, 0, 2, 0, 2, 0, 1, 2, 3, 2, 1, 0),

        // --- Q ---
        // Qiyana
        246 => p(95, 5, 0, 2, 0, 2, 2, 0, 3, 2, 3, 2, AOE_WOMBO),
        // Quinn
        133 => p(
            95,
            5,
            0,
            0,
            0,
            1,
            2,
            2,
            1,
            3,
            2,
            2,
            SPLIT_PUSH | GLOBAL_PRESSURE,
        ),

        // --- R ---
        // Rakan
        497 => p(
            10,
            90,
            2,
            3,
            2,
            3,
            0,
            0,
            3,
            2,
            3,
            2,
            KNOCKUP | AOE_WOMBO | BLIND_SAFE,
        ),
        // Rammus
        33 => p(15, 85, 3, 3, 1, 3, 1, 0, 2, 2, 3, 2, ANTI_MOBILITY),
        // Rek'Sai
        421 => p(95, 5, 2, 2, 0, 2, 1, 0, 2, 3, 2, 1, KNOCKUP),
        // Rell
        526 => p(10, 90, 3, 3, 1, 3, 0, 0, 2, 2, 3, 2, KNOCKUP | AOE_WOMBO),
        // Renata Glasc
        888 => p(
            5,
            95,
            0,
            1,
            3,
            2,
            0,
            2,
            0,
            2,
            3,
            3,
            ENCHANTER | ANTI_DIVE | AOE_WOMBO,
        ),
        // Renekton
        58 => p(
            95,
            5,
            2,
            2,
            0,
            1,
            2,
            0,
            2,
            3,
            2,
            1,
            BLIND_SAFE | SUSTAIN_HEAL,
        ),
        // Rengar
        107 => p(95, 5, 0, 1, 0, 1, 1, 0, 3, 2, 3, 2, 0),
        // Riven
        92 => p(95, 5, 1, 2, 0, 2, 2, 0, 3, 2, 3, 2, KNOCKUP | SPLIT_PUSH),
        // Rumble
        68 => p(5, 95, 1, 2, 0, 0, 3, 2, 1, 3, 3, 2, AOE_WOMBO | TANK_SHRED),
        // Ryze
        13 => p(
            0,
            100,
            1,
            1,
            1,
            1,
            3,
            1,
            0,
            1,
            3,
            3,
            GLOBAL_PRESSURE | SPLIT_PUSH,
        ),

        // --- S ---
        // Samira
        360 => p(95, 5, 0, 2, 0, 0, 2, 1, 3, 2, 3, 2, AOE_WOMBO),
        // Sejuani
        113 => p(15, 85, 3, 3, 2, 3, 2, 0, 2, 2, 3, 2, KNOCKUP | BLIND_SAFE),
        // Senna
        235 => p(
            95,
            5,
            0,
            0,
            2,
            1,
            1,
            3,
            0,
            2,
            2,
            3,
            POKE | SUSTAIN_HEAL | GLOBAL_PRESSURE,
        ),
        // Seraphine
        147 => p(
            0,
            100,
            0,
            2,
            3,
            2,
            3,
            3,
            0,
            2,
            3,
            3,
            ENCHANTER | AOE_WOMBO | SUSTAIN_HEAL | POKE,
        ),
        // Sett
        875 => p(90, 10, 2, 2, 1, 2, 2, 0, 2, 3, 2, 2, KNOCKUP | AOE_WOMBO),
        // Shaco
        35 => p(70, 30, 0, 1, 1, 1, 1, 0, 3, 3, 2, 1, 0),
        // Shen
        98 => p(
            50,
            50,
            3,
            2,
            2,
            2,
            1,
            0,
            1,
            2,
            3,
            2,
            GLOBAL_PRESSURE | ANTI_DIVE | SPLIT_PUSH,
        ),
        // Shyvana
        102 => p(40, 60, 2, 1, 0, 0, 2, 1, 1, 1, 3, 2, POKE),
        // Singed
        27 => p(
            0,
            100,
            2,
            2,
            1,
            2,
            3,
            0,
            1,
            1,
            3,
            2,
            ANTI_MOBILITY | AOE_WOMBO,
        ),
        // Sion
        14 => p(80, 20, 3, 2, 1, 3, 3, 0, 1, 2, 3, 3, KNOCKUP | SPLIT_PUSH),
        // Sivir
        15 => p(95, 5, 0, 1, 0, 0, 3, 2, 0, 1, 2, 3, HYPERCARRY | BLIND_SAFE),
        // Skarner
        72 => p(55, 45, 3, 3, 2, 3, 2, 0, 2, 2, 3, 2, KNOCKUP | ANTI_DIVE),
        // Smolder
        901 => p(
            70,
            30,
            0,
            0,
            0,
            0,
            3,
            3,
            0,
            1,
            2,
            3,
            HYPERCARRY | TANK_SHRED | POKE,
        ),
        // Sona
        37 => p(
            0,
            100,
            0,
            1,
            3,
            1,
            0,
            2,
            0,
            1,
            2,
            3,
            ENCHANTER | SUSTAIN_HEAL | AOE_WOMBO,
        ),
        // Soraka
        16 => p(
            0,
            100,
            0,
            0,
            3,
            1,
            0,
            2,
            0,
            2,
            3,
            3,
            ENCHANTER | SUSTAIN_HEAL | GLOBAL_PRESSURE,
        ),
        // Swain
        50 => p(
            0,
            100,
            2,
            1,
            1,
            2,
            2,
            2,
            1,
            2,
            3,
            2,
            SUSTAIN_HEAL | AOE_WOMBO | KNOCKUP,
        ),
        // Sylas
        517 => p(0, 100, 1, 2, 0, 1, 2, 0, 3, 2, 3, 2, SUSTAIN_HEAL),
        // Syndra
        134 => p(
            0,
            100,
            0,
            1,
            2,
            2,
            3,
            3,
            0,
            2,
            3,
            3,
            BLIND_SAFE | POKE | ANTI_DIVE,
        ),

        // --- T ---
        // Tahm Kench
        223 => p(15, 85, 3, 1, 3, 2, 0, 0, 0, 2, 3, 2, ANTI_DIVE | KNOCKUP),
        // Taliyah
        163 => p(
            0,
            100,
            0,
            2,
            2,
            2,
            3,
            2,
            1,
            2,
            3,
            2,
            ANTI_DIVE | ANTI_MOBILITY | KNOCKUP | GLOBAL_PRESSURE,
        ),
        // Talon
        91 => p(100, 0, 0, 1, 0, 0, 2, 0, 3, 3, 3, 1, 0),
        // Taric
        44 => p(
            10,
            90,
            2,
            1,
            3,
            2,
            0,
            0,
            0,
            2,
            3,
            3,
            ANTI_DIVE | SUSTAIN_HEAL | AOE_WOMBO,
        ),
        // Teemo
        17 => p(15, 85, 0, 0, 0, 1, 2, 2, 0, 3, 2, 2, POKE),
        // Thresh
        412 => p(
            10,
            90,
            2,
            2,
            3,
            3,
            0,
            1,
            1,
            2,
            3,
            2,
            ANTI_DIVE | BLIND_SAFE | KNOCKUP,
        ),
        // Tristana
        18 => p(95, 5, 0, 1, 1, 1, 2, 2, 2, 2, 3, 3, HYPERCARRY | SPLIT_PUSH),
        // Trundle
        48 => p(
            95,
            5,
            2,
            1,
            2,
            1,
            1,
            0,
            1,
            2,
            3,
            2,
            TANK_SHRED | SPLIT_PUSH | ANTI_DIVE,
        ),
        // Tryndamere
        23 => p(95, 5, 1, 0, 0, 0, 2, 0, 2, 2, 3, 3, SPLIT_PUSH),
        // Twisted Fate
        4 => p(10, 90, 0, 2, 1, 2, 3, 2, 1, 2, 3, 2, GLOBAL_PRESSURE),
        // Twitch
        29 => p(85, 15, 0, 1, 0, 0, 2, 3, 2, 1, 2, 3, HYPERCARRY | AOE_WOMBO),

        // --- U ---
        // Udyr
        77 => p(
            40,
            60,
            3,
            1,
            1,
            1,
            2,
            0,
            1,
            2,
            3,
            2,
            TANK_SHRED | SUSTAIN_HEAL,
        ),
        // Urgot
        6 => p(95, 5, 2, 1, 1, 2, 2, 1, 1, 2, 3, 2, 0),

        // --- V ---
        // Varus
        110 => p(
            75,
            25,
            0,
            2,
            0,
            2,
            2,
            3,
            0,
            3,
            2,
            2,
            POKE | TANK_SHRED | BLIND_SAFE,
        ),
        // Vayne
        67 => p(
            95,
            5,
            0,
            0,
            1,
            1,
            0,
            1,
            1,
            1,
            2,
            3,
            HYPERCARRY | TANK_SHRED | ANTI_DIVE,
        ),
        // Veigar
        45 => p(
            0,
            100,
            0,
            1,
            2,
            2,
            3,
            2,
            0,
            1,
            2,
            3,
            ANTI_MOBILITY | AOE_WOMBO,
        ),
        // Vel'Koz
        161 => p(
            0,
            100,
            0,
            0,
            1,
            1,
            3,
            3,
            0,
            2,
            3,
            2,
            POKE | TANK_SHRED | KNOCKUP,
        ),
        // Vex
        711 => p(
            0,
            100,
            0,
            2,
            2,
            2,
            3,
            2,
            2,
            2,
            3,
            2,
            ANTI_DIVE | ANTI_MOBILITY | AOE_WOMBO,
        ),
        // Vi
        254 => p(
            95,
            5,
            2,
            3,
            1,
            3,
            2,
            0,
            3,
            2,
            3,
            2,
            KNOCKUP | BLIND_SAFE | ANTI_MOBILITY,
        ),
        // Viego
        234 => p(90, 10, 1, 1, 0, 1, 2, 0, 2, 2, 3, 2, BLIND_SAFE),
        // Viktor
        112 => p(
            0,
            100,
            0,
            0,
            1,
            2,
            3,
            3,
            0,
            1,
            3,
            3,
            AOE_WOMBO | BLIND_SAFE | POKE,
        ),
        // Vladimir
        8 => p(
            0,
            100,
            1,
            1,
            0,
            0,
            2,
            1,
            2,
            1,
            2,
            3,
            SUSTAIN_HEAL | AOE_WOMBO,
        ),
        // Volibear
        106 => p(60, 40, 2, 2, 0, 1, 2, 0, 2, 3, 2, 1, SUSTAIN_HEAL),

        // --- W ---
        // Warwick
        19 => p(65, 35, 2, 2, 0, 2, 1, 0, 2, 3, 2, 1, SUSTAIN_HEAL),
        // Wukong
        62 => p(95, 5, 2, 3, 0, 2, 1, 0, 3, 2, 3, 2, KNOCKUP | AOE_WOMBO),

        // --- X ---
        // Xayah
        498 => p(95, 5, 0, 0, 2, 1, 3, 2, 0, 2, 3, 3, ANTI_DIVE | BLIND_SAFE),
        // Xerath
        101 => p(0, 100, 0, 0, 0, 1, 3, 3, 0, 2, 3, 2, POKE),
        // Xin Zhao
        5 => p(
            95,
            5,
            2,
            2,
            1,
            2,
            1,
            0,
            2,
            3,
            2,
            1,
            KNOCKUP | BLIND_SAFE | SUSTAIN_HEAL,
        ),

        // --- Y ---
        // Yasuo
        157 => p(90, 10, 0, 1, 1, 1, 2, 0, 2, 2, 3, 3, KNOCKUP | SPLIT_PUSH),
        // Yone
        777 => p(
            75,
            25,
            1,
            2,
            0,
            2,
            2,
            0,
            3,
            1,
            3,
            3,
            KNOCKUP | AOE_WOMBO | SPLIT_PUSH,
        ),
        // Yorick
        83 => p(90, 10, 2, 0, 0, 1, 2, 0, 0, 2, 3, 2, SPLIT_PUSH),
        // Yunara
        804 => p(
            90,
            10,
            0,
            0,
            0,
            0,
            2,
            2,
            0,
            1,
            3,
            3,
            HYPERCARRY | TANK_SHRED | BLIND_SAFE,
        ),
        // Yuumi
        350 => p(
            0,
            100,
            0,
            0,
            3,
            0,
            0,
            2,
            0,
            1,
            2,
            3,
            ENCHANTER | SUSTAIN_HEAL,
        ),

        // --- Z ---
        // Zaahen
        904 => p(
            95,
            5,
            2,
            2,
            0,
            1,
            2,
            0,
            2,
            2,
            3,
            2,
            SUSTAIN_HEAL | SPLIT_PUSH,
        ),
        // Zac
        154 => p(
            5,
            95,
            3,
            3,
            1,
            3,
            2,
            0,
            2,
            1,
            3,
            3,
            KNOCKUP | AOE_WOMBO | SUSTAIN_HEAL,
        ),
        // Zed
        238 => p(100, 0, 0, 1, 0, 0, 2, 1, 3, 2, 3, 2, SPLIT_PUSH),
        // Zeri
        221 => p(90, 10, 0, 0, 0, 0, 2, 2, 1, 1, 2, 3, HYPERCARRY),
        // Ziggs
        115 => p(
            0,
            100,
            0,
            0,
            1,
            1,
            3,
            3,
            0,
            2,
            3,
            2,
            POKE | AOE_WOMBO | KNOCKUP,
        ),
        // Zilean
        26 => p(0, 100, 0, 1, 3, 2, 2, 2, 0, 1, 3, 3, ENCHANTER | ANTI_DIVE),
        // Zoe
        142 => p(0, 100, 0, 1, 0, 1, 2, 3, 1, 2, 3, 2, POKE),
        // Zyra
        143 => p(
            0,
            100,
            0,
            1,
            2,
            2,
            2,
            2,
            0,
            3,
            2,
            2,
            KNOCKUP | AOE_WOMBO | ANTI_DIVE | POKE,
        ),

        _ => return None,
    };
    let mut prof = prof;
    if matches!(
        key,
        117 | 43
            | 902
            | 40
            | 427
            | 223
            | 98
            | 875
            | 61
            | 82
            | 147
            | 99
            | 111
            | 92
            | 14
            | 164
            | 799
            | 112
            | 64
            | 72
    ) {
        prof.tags = prof.tags.with(HEAVY_SHIELDS);
    }
    if matches!(
        key,
        51 | 222
            | 523
            | 157
            | 777
            | 23
            | 119
            | 18
            | 15
            | 804
            | 498
            | 29
            | 203
            | 11
            | 104
            | 895
            | 133
            | 41
            | 202
            | 236
            | 22
            | 200
            | 96
    ) {
        prof.tags = prof.tags.with(CRIT_AUTO);
    }
    if matches!(key, 90 | 72 | 19 | 82) {
        prof.tags = prof.tags.with(SUPPRESSION);
    }
    Some(prof)
}

pub fn champion_profile(id: usize) -> ChampProfile {
    let champ = &crate::CHAMPIONS[id];
    lookup_profile_by_key(champ.key)
        .unwrap_or_else(|| panic!("Missing tactical profile for {} ({})", champ.en, champ.key))
}
