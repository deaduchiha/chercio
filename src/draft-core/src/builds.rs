use crate::item_meta::{
    ARCH_AD_ASSASSIN, ARCH_AD_BRUISER, ARCH_AD_JUGG, ARCH_AP_ASSASSIN, ARCH_AP_BRUISER,
    ARCH_AP_BURN, ARCH_AP_BURST, ARCH_AP_SUP, ARCH_CASTER_ADC, ARCH_CRIT, ARCH_ENCHANTER,
    ARCH_ONHIT, ARCH_TANK, ARCH_TANK_SUP, IT_ANTI_AP, IT_ANTI_AS, IT_ANTI_CRIT, IT_ANTI_DIVE,
    IT_ANTI_HEAL, IT_ANTI_SHIELD, IT_ARMOR, IT_ARMOR_PEN, IT_CAPSTONE, IT_CRIT, IT_DEFENSIVE,
    IT_HP_SHRED, IT_HYBRID_AP, IT_MAGIC_PEN, IT_MANA, IT_MELEE_ONLY, IT_MR, IT_QSS, IT_RANGED_ONLY,
    IT_RUSH_CORE, IT_SELF_HEAL_AMP, IT_STACKING_EARLY, ITEM_META, archetype_stat_affinity,
    item_meta, item_stats, item_synergy_bonus,
};
use crate::runes::{RuneContext, RunePage, recommend_rune_page};
use crate::spells::{SpellContext, SpellPlan, recommend_spell_plan};
use crate::tactics::{
    CRIT_AUTO, ENCHANTER, HEAVY_SHIELDS, HYPERCARRY, KNOCKUP, POKE, SUPPRESSION, SUSTAIN_HEAL,
    champion_profile,
};
use crate::{CHAMPIONS, Draft, Role};
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemInfo {
    pub id: u32,
    pub name: &'static str,
    pub gold: u16,
}

macro_rules! items {
    ($(($id:literal, $name:literal, $gold:literal)),+ ,) => {
        pub const ITEMS: &[ItemInfo] = &[
            $(ItemInfo { id: $id, name: $name, gold: $gold }),+
        ];
    }
}
include!("../../../assets/items/16.24.1/items.in");

pub fn item_info(id: u32) -> Option<&'static ItemInfo> {
    ITEMS
        .binary_search_by_key(&id, |it| it.id)
        .ok()
        .map(|i| &ITEMS[i])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservedCore {
    pub games: u32,
    pub item1: u32,
    pub item2: u32,
    pub item3: u32,
    pub boots: u32,
    pub keystone: u32,
    pub sec_tree: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreBuildSample {
    pub matches: u32,
    pub region: String,
    pub by_champ_role: Vec<[Option<ObservedCore>; 5]>,
}

impl CoreBuildSample {
    pub fn get(&self, champ_id: usize, role: Role) -> Option<&ObservedCore> {
        self.by_champ_role
            .get(champ_id)
            .and_then(|roles| roles[role as usize].as_ref())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keystone {
    LethalTempo,
    PressTheAttack,
    FleetFootwork,
    Conqueror,
    Electrocute,
    DarkHarvest,
    ArcaneComet,
    FirstStrike,
    PhaseRush,
    GraspOfTheUndying,
    Aftershock,
    Guardian,
    SummonAery,
    GlacialAugment,
    HailOfBlades,
}

impl Keystone {
    pub fn from_perk_id(perk: u32) -> Option<Self> {
        match perk {
            8008 => Some(Self::LethalTempo),
            8005 => Some(Self::PressTheAttack),
            8021 => Some(Self::FleetFootwork),
            8010 => Some(Self::Conqueror),
            8112 => Some(Self::Electrocute),
            8128 => Some(Self::DarkHarvest),
            8229 => Some(Self::ArcaneComet),
            8369 => Some(Self::FirstStrike),
            8230 => Some(Self::PhaseRush),
            8437 => Some(Self::GraspOfTheUndying),
            8439 => Some(Self::Aftershock),
            8465 => Some(Self::Guardian),
            8214 => Some(Self::SummonAery),
            8351 => Some(Self::GlacialAugment),
            9923 => Some(Self::HailOfBlades),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::LethalTempo => "Lethal Tempo",
            Self::PressTheAttack => "Press the Attack",
            Self::FleetFootwork => "Fleet Footwork",
            Self::Conqueror => "Conqueror",
            Self::Electrocute => "Electrocute",
            Self::DarkHarvest => "Dark Harvest",
            Self::ArcaneComet => "Arcane Comet",
            Self::FirstStrike => "First Strike",
            Self::PhaseRush => "Phase Rush",
            Self::GraspOfTheUndying => "Grasp",
            Self::Aftershock => "Aftershock",
            Self::Guardian => "Guardian",
            Self::SummonAery => "Summon Aery",
            Self::GlacialAugment => "Glacial Augment",
            Self::HailOfBlades => "Hail of Blades",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildArchetype {
    CritAdc,
    OnHitAdc,
    CasterAdc,
    ApBurst,
    ApBurn,
    ApBruiser,
    ApAssassin,
    AdBruiser,
    AdJuggernaut,
    AdAssassin,
    TankArmor,
    TankMr,
    TankSupport,
    Enchanter,
    ApSupport,
}

impl BuildArchetype {
    pub const fn label(self) -> &'static str {
        match self {
            Self::CritAdc => "Crit ADC",
            Self::OnHitAdc => "On-Hit",
            Self::CasterAdc => "Caster ADC",
            Self::ApBurst => "AP Burst",
            Self::ApBurn => "AP Burn",
            Self::ApBruiser => "AP Bruiser",
            Self::ApAssassin => "AP Assassin",
            Self::AdBruiser => "AD Bruiser",
            Self::AdJuggernaut => "Juggernaut",
            Self::AdAssassin => "Lethality",
            Self::TankArmor => "Armor Tank",
            Self::TankMr => "MR Tank",
            Self::TankSupport => "Tank Support",
            Self::Enchanter => "Enchanter",
            Self::ApSupport => "AP Support",
        }
    }

    pub const fn arch_bit(self) -> u16 {
        match self {
            Self::CritAdc => ARCH_CRIT,
            Self::OnHitAdc => ARCH_ONHIT,
            Self::CasterAdc => ARCH_CASTER_ADC,
            Self::ApBurst => ARCH_AP_BURST,
            Self::ApBurn => ARCH_AP_BURN,
            Self::ApBruiser => ARCH_AP_BRUISER,
            Self::ApAssassin => ARCH_AP_ASSASSIN,
            Self::AdBruiser => ARCH_AD_BRUISER,
            Self::AdJuggernaut => ARCH_AD_JUGG,
            Self::AdAssassin => ARCH_AD_ASSASSIN,
            Self::TankArmor | Self::TankMr => ARCH_TANK,
            Self::TankSupport => ARCH_TANK_SUP,
            Self::Enchanter => ARCH_ENCHANTER,
            Self::ApSupport => ARCH_AP_SUP,
        }
    }

    pub const fn is_ad(self) -> bool {
        matches!(
            self,
            Self::CritAdc
                | Self::OnHitAdc
                | Self::CasterAdc
                | Self::AdBruiser
                | Self::AdJuggernaut
                | Self::AdAssassin
        )
    }

    pub const fn is_ap(self) -> bool {
        matches!(
            self,
            Self::ApBurst | Self::ApBurn | Self::ApBruiser | Self::ApAssassin | Self::ApSupport
        )
    }

    pub const fn is_tank(self) -> bool {
        matches!(self, Self::TankArmor | Self::TankMr | Self::TankSupport)
    }
}

// Champion kit flags enforced during build legality & synergy scoring.
pub const KIT_MANALESS: u16 = 1 << 0;
pub const KIT_MELEE: u16 = 1 << 1;
pub const KIT_HYBRID_AP: u16 = 1 << 2;
pub const KIT_SELF_HEALER: u16 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChampionCoreSpec {
    pub archetype: BuildArchetype,
    pub core: [u32; 2],
    pub flex_core: Option<[u32; 2]>,
    pub preferred_third: Option<u32>,
    pub preferred_boots: Option<u32>,
    pub preferred_starter: Option<u32>,
    pub preferred_pool: &'static [u32],
    pub kit_flags: u16,
    pub keystone: Keystone,
}

const fn spec(
    archetype: BuildArchetype,
    c1: u32,
    c2: u32,
    flex: Option<[u32; 2]>,
    keystone: Keystone,
) -> ChampionCoreSpec {
    ChampionCoreSpec {
        archetype,
        core: [c1, c2],
        flex_core: flex,
        preferred_third: None,
        preferred_boots: None,
        preferred_starter: None,
        preferred_pool: &[],
        kit_flags: 0,
        keystone,
    }
}

fn is_manaless(key: u16) -> bool {
    matches!(
        key,
        86 | 84
            | 55
            | 8
            | 68
            | 82
            | 85
            | 238
            | 157
            | 777
            | 92
            | 266
            | 64
            | 234
            | 233
            | 799
            | 875
            | 36
            | 102
            | 98
            | 150
            | 240
            | 421
            | 58
            | 23
            | 154
            | 200
            | 904
            | 107
            | 141 // Kayn uses mana actually -> wait keep accurate!
            | 11
    ) && !matches!(key, 141 | 11)
}

fn is_melee(key: u16) -> bool {
    matches!(
        key,
        266 | 84
            | 12
            | 799
            | 32
            | 200
            | 53
            | 201
            | 233
            | 164
            | 31
            | 122
            | 131
            | 36
            | 245
            | 114
            | 105
            | 3
            | 41
            | 86
            | 79
            | 887
            | 120
            | 420
            | 39
            | 59
            | 24
            | 897
            | 38
            | 55
            | 141
            | 121
            | 240
            | 64
            | 89
            | 876
            | 54
            | 57
            | 11
            | 82
            | 950
            | 75
            | 111
            | 895
            | 56
            | 20
            | 2
            | 516
            | 80
            | 78
            | 555
            | 246
            | 497
            | 33
            | 421
            | 526
            | 58
            | 107
            | 92
            | 68
            | 113
            | 875
            | 35
            | 98
            | 102
            | 27
            | 14
            | 72
            | 517
            | 223
            | 91
            | 44
            | 48
            | 23
            | 77
            | 254
            | 234
            | 106
            | 19
            | 62
            | 5
            | 157
            | 777
            | 83
            | 904
            | 154
            | 238
    )
}

fn is_hybrid_ap(key: u16) -> bool {
    matches!(key, 145 | 10 | 96 | 110 | 24 | 102 | 106 | 55)
}

fn is_self_healer(key: u16) -> bool {
    matches!(
        key,
        266 | 36 | 233 | 50 | 8 | 154 | 19 | 58 | 122 | 48 | 2 | 141 | 82 | 420 | 517 | 904 | 150
    )
}

fn preferred_third_item(key: u16, arch: BuildArchetype) -> Option<u32> {
    match key {
        // Kai'Sa triple-evolve signature 3rd item: Nashor's Tooth!
        145 => Some(3115),
        // On-hit hypercarries: Terminus dual pen & resistances
        67 | 96 | 429 | 110 => Some(3302),
        // Kayle: Lich Bane / Rabadon's scaling spike
        10 => Some(3100),
        // Crit ADCs that don't start IE: Infinity Edge 3rd spike
        222 | 15 | 18 | 221 | 29 | 22 | 202 | 119 | 236 | 21 | 498 | 157 | 777 | 23 | 166 => {
            Some(3031)
        }
        // Ezreal / Corki / Smolder
        81 | 42 => Some(6694),
        901 => Some(3031),
        // Signature AP Deathcap carriers
        103 | 134 | 61 | 99 | 112 | 45 | 8 | 38 | 7 | 893 => Some(3089),
        // Bruisers
        266 | 254 | 59 | 58 | 122 | 875 => Some(3053),
        64 | 92 | 799 | 141 => Some(6333),
        // Enchanters
        117 | 902 | 267 | 40 | 16 | 37 | 43 | 147 | 350 => Some(6621),
        _ => match arch {
            BuildArchetype::TankArmor | BuildArchetype::TankMr => Some(6665),
            _ => None,
        },
    }
}

/// Verified patch 16.24.1 core specs + kit flags for all 173 champions.
pub fn champion_core_spec(id: usize) -> ChampionCoreSpec {
    use BuildArchetype::*;
    use Keystone::*;
    let key = CHAMPIONS[id].key;
    let mut s = match key {
        // --- Marksmen / ADCs ---
        145 => spec(OnHitAdc, 6672, 3124, Some([3032, 3031]), LethalTempo), // Kai'Sa
        67 => spec(OnHitAdc, 3153, 3124, Some([6672, 3124]), LethalTempo),  // Vayne
        96 => spec(OnHitAdc, 3153, 3124, Some([3085, 3124]), LethalTempo),  // Kog'Maw
        429 => spec(OnHitAdc, 3153, 3124, Some([3085, 3302]), LethalTempo), // Kalista
        804 => spec(CritAdc, 3032, 3031, Some([6672, 3085]), LethalTempo),  // Yunara
        110 => spec(OnHitAdc, 3153, 3124, Some([3142, 3814]), LethalTempo), // Varus
        222 => spec(CritAdc, 3032, 3085, Some([3032, 3031]), LethalTempo),  // Jinx
        523 => spec(CritAdc, 3032, 3031, Some([6676, 3031]), FleetFootwork), // Aphelios
        15 => spec(CritAdc, 3032, 6675, Some([3508, 3031]), LethalTempo),   // Sivir
        18 => spec(CritAdc, 3032, 6675, Some([3032, 3031]), HailOfBlades),  // Tristana
        221 => spec(CritAdc, 3032, 3085, Some([3032, 3031]), LethalTempo),  // Zeri
        29 => spec(CritAdc, 3032, 2512, Some([3032, 3085]), LethalTempo),   // Twitch
        22 => spec(CritAdc, 6672, 3085, Some([3032, 3031]), LethalTempo),   // Ashe
        51 => spec(CritAdc, 6676, 3031, Some([3032, 3031]), FleetFootwork), // Caitlyn
        202 => spec(CritAdc, 6676, 3094, Some([3142, 6676]), FleetFootwork), // Jhin
        119 => spec(CritAdc, 3072, 6676, Some([3031, 6676]), HailOfBlades), // Draven
        360 => spec(CritAdc, 6676, 3031, Some([6673, 3031]), Conqueror),    // Samira
        895 => spec(CritAdc, 6676, 3031, Some([3032, 3031]), Conqueror),    // Nilah
        236 => spec(CritAdc, 3508, 6675, Some([6676, 3031]), PressTheAttack), // Lucian
        21 => spec(CritAdc, 3072, 3508, Some([3142, 6676]), PressTheAttack), // Miss Fortune
        498 => spec(CritAdc, 3508, 6675, Some([3032, 3031]), LethalTempo),  // Xayah
        166 => spec(CritAdc, 3087, 6676, Some([6672, 6676]), PressTheAttack), // Akshan
        203 => spec(CritAdc, 6672, 6676, Some([3078, 3071]), PressTheAttack), // Kindred
        104 => spec(AdAssassin, 6676, 3142, Some([6699, 6694]), FleetFootwork), // Graves
        133 => spec(AdAssassin, 3142, 6676, Some([6692, 6676]), FleetFootwork), // Quinn
        81 => spec(CasterAdc, 3078, 3004, None, PressTheAttack),            // Ezreal
        42 => spec(CasterAdc, 3078, 3004, Some([3508, 3031]), FleetFootwork), // Corki
        901 => spec(CasterAdc, 3508, 3161, Some([3031, 3094]), FleetFootwork), // Smolder
        235 => spec(CritAdc, 3071, 3094, Some([3508, 3094]), FleetFootwork), // Senna

        // --- Melee Crit / On-Hit ---
        157 => spec(CritAdc, 3153, 6673, Some([3032, 3031]), LethalTempo), // Yasuo
        777 => spec(CritAdc, 3153, 6673, Some([3032, 3031]), LethalTempo), // Yone
        23 => spec(CritAdc, 3032, 3046, Some([3087, 3031]), LethalTempo),  // Tryndamere
        11 => spec(OnHitAdc, 3153, 3124, Some([6672, 3124]), HailOfBlades), // Master Yi
        200 => spec(OnHitAdc, 6672, 6631, Some([3153, 6631]), Conqueror),  // Bel'Veth

        // --- AD Assassins ---
        238 => spec(AdAssassin, 6698, 6699, Some([6697, 6694]), Electrocute), // Zed
        91 => spec(AdAssassin, 6698, 3142, Some([6697, 6699]), Electrocute),  // Talon
        246 => spec(AdAssassin, 6698, 6697, Some([3142, 6694]), Electrocute), // Qiyana
        121 => spec(AdAssassin, 6698, 6697, Some([6699, 6694]), FirstStrike), // Kha'Zix
        107 => spec(AdAssassin, 6697, 6698, Some([3142, 6694]), FleetFootwork), // Rengar
        950 => spec(AdAssassin, 6698, 6699, Some([6697, 6694]), FirstStrike), // Naafiri
        141 => spec(AdBruiser, 6610, 3071, Some([6697, 6698]), Conqueror),    // Kayn
        555 => spec(AdAssassin, 3179, 3142, Some([3814, 6696]), HailOfBlades), // Pyke
        35 => spec(AdAssassin, 6698, 6699, Some([6676, 3142]), HailOfBlades), // Shaco

        // --- AD Bruisers / Fighters / Juggernauts ---
        254 => spec(AdBruiser, 3078, 3071, Some([6610, 3071]), Conqueror), // Vi
        234 => spec(AdBruiser, 6672, 3078, Some([3153, 3078]), Conqueror), // Viego
        59 => spec(AdBruiser, 6610, 3071, Some([6692, 6610]), Conqueror),  // Jarvan IV
        64 => spec(AdBruiser, 6692, 3071, Some([6610, 3071]), Conqueror),  // Lee Sin
        5 => spec(AdBruiser, 6610, 3071, Some([3078, 6610]), Conqueror),   // Xin Zhao
        62 => spec(AdBruiser, 3078, 6610, Some([6610, 3071]), Conqueror),  // Wukong
        56 => spec(AdBruiser, 6631, 3073, Some([6631, 3071]), LethalTempo), // Nocturne
        421 => spec(AdBruiser, 6631, 3071, Some([6610, 3071]), Conqueror), // Rek'Sai
        120 => spec(AdBruiser, 3161, 2517, Some([3161, 3071]), PhaseRush), // Hecarim
        233 => spec(AdBruiser, 3153, 3071, Some([6610, 3071]), PressTheAttack), // Briar
        80 => spec(AdBruiser, 6692, 3071, Some([6610, 3071]), PressTheAttack), // Pantheon
        86 => spec(AdJuggernaut, 6631, 3046, Some([6631, 3742]), PhaseRush), // Garen
        122 => spec(AdJuggernaut, 6631, 3053, Some([3078, 3053]), Conqueror), // Darius
        875 => spec(AdJuggernaut, 6631, 2501, Some([6631, 3053]), Conqueror), // Sett
        420 => spec(
            AdJuggernaut,
            6662,
            3071,
            Some([6610, 3053]),
            GraspOfTheUndying,
        ), // Illaoi
        75 => spec(AdJuggernaut, 3078, 3110, Some([3078, 3065]), FleetFootwork), // Nasus
        6 => spec(AdJuggernaut, 3071, 3181, Some([3071, 3161]), PressTheAttack), // Urgot
        48 => spec(AdJuggernaut, 3074, 3078, Some([3153, 3078]), LethalTempo), // Trundle
        2 => spec(AdJuggernaut, 6631, 6610, Some([3074, 3053]), Conqueror), // Olaf
        19 => spec(AdJuggernaut, 6631, 3153, Some([3078, 3748]), LethalTempo), // Warwick
        106 => spec(AdBruiser, 6662, 6610, Some([6610, 3065]), LethalTempo), // Volibear
        83 => spec(
            AdJuggernaut,
            3078,
            3181,
            Some([3161, 3071]),
            GraspOfTheUndying,
        ), // Yorick
        266 => spec(AdBruiser, 6610, 2517, Some([6692, 6610]), Conqueror), // Aatrox
        799 => spec(AdBruiser, 6692, 3071, Some([6610, 6694]), Conqueror), // Ambessa
        904 => spec(AdBruiser, 6610, 3071, Some([3078, 6610]), Conqueror), // Zaahen
        58 => spec(AdBruiser, 6692, 3071, Some([6610, 3053]), Conqueror),  // Renekton
        92 => spec(AdBruiser, 6692, 6610, Some([6698, 6610]), Conqueror),  // Riven
        114 => spec(AdBruiser, 3074, 3078, Some([3074, 3161]), Conqueror), // Fiora
        164 => spec(AdBruiser, 3078, 3074, Some([3078, 6610]), GraspOfTheUndying), // Camille
        24 => spec(AdBruiser, 3078, 6610, Some([3078, 3153]), LethalTempo), // Jax
        39 => spec(AdBruiser, 3153, 6610, Some([3153, 3091]), LethalTempo), // Irelia
        150 => spec(AdBruiser, 3078, 3071, Some([3078, 3053]), FleetFootwork), // Gnar
        240 => spec(AdBruiser, 6698, 6692, Some([6692, 3071]), Conqueror), // Kled
        126 => spec(AdAssassin, 6692, 3004, Some([6692, 6694]), FirstStrike), // Jayce
        41 => spec(CritAdc, 3078, 6676, Some([3078, 3031]), FleetFootwork), // Gangplank

        // --- AP Assassins & AP Bruisers ---
        84 => spec(ApAssassin, 3146, 4645, Some([3152, 4645]), Electrocute), // Akali
        131 => spec(ApAssassin, 3115, 3157, Some([4646, 4645]), Conqueror),  // Diana
        245 => spec(ApAssassin, 3152, 3100, Some([3115, 3100]), Electrocute), // Ekko
        60 => spec(ApAssassin, 4645, 4646, Some([3152, 4645]), Electrocute), // Elise
        28 => spec(ApAssassin, 3100, 4645, Some([4646, 4645]), Electrocute), // Evelynn
        105 => spec(ApAssassin, 3100, 3157, Some([4646, 4645]), Electrocute), // Fizz
        55 => spec(ApAssassin, 3146, 4645, Some([3115, 4645]), Electrocute), // Katarina
        7 => spec(ApAssassin, 6655, 4645, Some([4646, 4645]), Electrocute),  // LeBlanc
        76 => spec(ApAssassin, 4645, 3089, Some([3100, 4645]), DarkHarvest), // Nidalee
        517 => spec(ApAssassin, 3152, 4645, Some([3100, 3157]), Electrocute), // Sylas
        805 => spec(ApAssassin, 6655, 4645, Some([4646, 3157]), Electrocute), // Locke
        887 => spec(ApBruiser, 3115, 2510, Some([3115, 4633]), Conqueror),   // Gwen
        82 => spec(ApBruiser, 3116, 4633, Some([6653, 4633]), Conqueror),    // Mordekaiser
        68 => spec(ApBruiser, 6653, 3157, Some([4633, 6653]), ArcaneComet),  // Rumble
        50 => spec(ApBruiser, 3118, 3116, Some([6653, 3116]), Conqueror),    // Swain
        8 => spec(ApBruiser, 4629, 3089, Some([4633, 3089]), PhaseRush),     // Vladimir
        876 => spec(ApBruiser, 6653, 4633, Some([6653, 3157]), Conqueror),   // Lillia
        79 => spec(ApBruiser, 6657, 4629, Some([4646, 4645]), PhaseRush),    // Gragas
        10 => spec(OnHitAdc, 3115, 3089, Some([3124, 3115]), LethalTempo),   // Kayle
        27 => spec(ApBruiser, 6653, 3116, Some([3742, 6653]), PhaseRush),    // Singed
        102 => spec(ApBruiser, 3115, 6653, Some([3078, 3748]), PressTheAttack), // Shyvana
        77 => spec(ApBruiser, 6653, 2502, Some([3078, 3742]), Conqueror),    // Udyr

        // --- AP Burst & Control Mages ---
        103 => spec(ApBurst, 3118, 4645, Some([6655, 4645]), Electrocute), // Ahri
        893 => spec(ApBurst, 3118, 4629, Some([6655, 4645]), Electrocute), // Aurora
        134 => spec(ApBurst, 6655, 4645, Some([6655, 4629]), FirstStrike), // Syndra
        61 => spec(ApBurst, 6655, 4629, Some([3003, 4629]), PhaseRush),    // Orianna
        112 => spec(ApBurn, 2503, 6653, Some([6655, 4645]), FirstStrike),  // Viktor
        910 => spec(ApBurn, 2503, 4628, Some([6655, 4628]), ArcaneComet),  // Hwei
        800 => spec(ApBurn, 2503, 6653, Some([6655, 4628]), ArcaneComet),  // Mel
        99 => spec(ApBurst, 6655, 4645, Some([3118, 4628]), ArcaneComet),  // Lux
        101 => spec(ApBurst, 6655, 4628, Some([2503, 6653]), ArcaneComet), // Xerath
        142 => spec(ApBurst, 6655, 4628, Some([6655, 4645]), Electrocute), // Zoe
        711 => spec(ApBurst, 6655, 4645, Some([3118, 4645]), Electrocute), // Vex
        1 => spec(ApBurst, 3118, 4645, Some([6655, 4645]), Electrocute),   // Annie
        127 => spec(ApBurst, 3118, 3157, Some([6655, 3157]), Electrocute), // Lissandra
        45 => spec(ApBurst, 6657, 3089, Some([6655, 3089]), FirstStrike),  // Veigar
        518 => spec(ApBurst, 3152, 3157, Some([3118, 3157]), ArcaneComet), // Neeko
        85 => spec(ApBurst, 3152, 4645, Some([3152, 3157]), Electrocute),  // Kennen
        9 => spec(ApBurst, 3118, 4645, Some([3118, 3157]), FirstStrike),   // Fiddlesticks
        4 => spec(ApBurst, 6657, 3100, Some([6655, 3100]), Electrocute),   // Twisted Fate
        38 => spec(ApBurst, 6657, 3003, Some([3118, 3003]), FleetFootwork), // Kassadin
        34 => spec(ApBurn, 6657, 3003, Some([2503, 6653]), Electrocute),   // Anivia
        136 => spec(ApBurn, 3116, 6653, Some([2503, 6653]), ArcaneComet),  // Aurelion Sol
        268 => spec(ApBurn, 3115, 6653, Some([3115, 4645]), LethalTempo),  // Azir
        69 => spec(ApBurn, 3003, 3116, Some([6657, 3003]), PhaseRush),     // Cassiopeia
        13 => spec(ApBurn, 6657, 3003, Some([3003, 4629]), PhaseRush),     // Ryze
        90 => spec(ApBurn, 3118, 6653, Some([2503, 3116]), ArcaneComet),   // Malzahar
        163 => spec(ApBurn, 6655, 4629, Some([2503, 6653]), PhaseRush),    // Taliyah
        30 => spec(ApBurn, 2503, 6653, Some([3118, 4645]), DarkHarvest),   // Karthus
        74 => spec(ApBurn, 2503, 6653, Some([6653, 3116]), ArcaneComet),   // Heimerdinger
        115 => spec(ApBurn, 6655, 4628, Some([2503, 6653]), ArcaneComet),  // Ziggs
        17 => spec(ApBurn, 3115, 6653, Some([3118, 6653]), PressTheAttack), // Teemo
        63 => spec(ApSupport, 6653, 3116, Some([2503, 6653]), ArcaneComet), // Brand
        143 => spec(ApSupport, 6653, 3116, Some([4005, 3116]), ArcaneComet), // Zyra
        161 => spec(ApSupport, 6655, 4628, Some([2503, 6653]), ArcaneComet), // Vel'Koz
        25 => spec(ApSupport, 6653, 3157, Some([3190, 3157]), ArcaneComet), // Morgana

        // --- Tanks ---
        516 => spec(TankArmor, 3068, 2502, Some([6664, 2504]), GraspOfTheUndying), // Ornn
        113 => spec(TankArmor, 3068, 2502, Some([6664, 2504]), Aftershock),        // Sejuani
        54 => spec(TankArmor, 3068, 3110, Some([6664, 2504]), ArcaneComet),        // Malphite
        14 => spec(TankArmor, 3068, 2502, Some([6664, 2504]), GraspOfTheUndying),  // Sion
        897 => spec(TankArmor, 6662, 2504, Some([3068, 2502]), GraspOfTheUndying), // K'Sante
        32 => spec(TankArmor, 3068, 6653, Some([6664, 8020]), Conqueror),          // Amumu
        154 => spec(TankArmor, 3068, 3065, Some([6664, 3065]), Aftershock),        // Zac
        31 => spec(TankArmor, 3084, 3068, Some([6664, 2504]), GraspOfTheUndying),  // Cho'Gath
        36 => spec(TankArmor, 3084, 3083, Some([3084, 3065]), GraspOfTheUndying),  // Dr. Mundo
        3 => spec(TankMr, 6664, 3157, Some([3152, 6664]), Aftershock),             // Galio
        57 => spec(TankArmor, 3068, 2502, Some([6664, 2504]), Aftershock),         // Maokai
        20 => spec(TankArmor, 3068, 3065, Some([6664, 3065]), PhaseRush),          // Nunu
        33 => spec(TankArmor, 3075, 3068, Some([3075, 2504]), Aftershock),         // Rammus
        98 => spec(TankArmor, 6664, 2502, Some([3068, 2504]), GraspOfTheUndying),  // Shen
        72 => spec(TankArmor, 3084, 2502, Some([3068, 2504]), GraspOfTheUndying),  // Skarner
        78 => spec(TankArmor, 3068, 6610, Some([6664, 2504]), GraspOfTheUndying),  // Poppy
        223 => spec(TankArmor, 3084, 3065, Some([3190, 3109]), GraspOfTheUndying), // Tahm Kench

        // --- Tank / Engage Supports ---
        12 => spec(TankSupport, 3190, 3050, Some([3190, 3109]), Aftershock), // Alistar
        53 => spec(TankSupport, 3190, 3050, Some([3050, 3109]), GlacialAugment), // Blitzcrank
        201 => spec(TankSupport, 3190, 3109, Some([3109, 3107]), Guardian),  // Braum
        89 => spec(TankSupport, 3190, 3050, Some([3190, 3109]), Aftershock), // Leona
        111 => spec(TankSupport, 3190, 3050, Some([3190, 3109]), Aftershock), // Nautilus
        497 => spec(TankSupport, 3190, 3050, Some([2065, 3050]), Guardian),  // Rakan
        526 => spec(TankSupport, 3190, 3050, Some([3190, 3109]), Aftershock), // Rell
        44 => spec(TankSupport, 3190, 3109, Some([3190, 3107]), Guardian),   // Taric
        412 => spec(TankSupport, 3190, 3109, Some([3109, 3107]), Aftershock), // Thresh
        432 => spec(TankSupport, 3742, 3190, Some([3190, 2524]), Guardian),  // Bard

        // --- Enchanters ---
        117 => spec(Enchanter, 6617, 3504, Some([6617, 3107]), SummonAery), // Lulu
        902 => spec(Enchanter, 6620, 6617, Some([6617, 3107]), SummonAery), // Milio
        267 => spec(Enchanter, 4005, 6617, Some([6620, 6617]), SummonAery), // Nami
        40 => spec(Enchanter, 6617, 3107, Some([6620, 6617]), SummonAery),  // Janna
        16 => spec(Enchanter, 6617, 3107, Some([6620, 6617]), SummonAery),  // Soraka
        37 => spec(Enchanter, 6620, 6617, Some([6617, 6616]), SummonAery),  // Sona
        43 => spec(Enchanter, 6617, 3107, Some([2065, 6617]), SummonAery),  // Karma
        147 => spec(Enchanter, 6620, 6617, Some([6617, 6616]), SummonAery), // Seraphine
        350 => spec(Enchanter, 6617, 3504, Some([6617, 3107]), SummonAery), // Yuumi
        888 => spec(Enchanter, 3190, 3107, Some([4005, 3107]), Guardian),   // Renata
        26 => spec(Enchanter, 2065, 3107, Some([4005, 3107]), SummonAery),  // Zilean
        427 => spec(Enchanter, 6617, 3107, Some([6620, 6617]), SummonAery), // Ivern

        _ => panic!("Missing core build spec for {} ({})", CHAMPIONS[id].en, key),
    };
    let mut flags = 0u16;
    if is_manaless(key) {
        flags |= KIT_MANALESS;
    }
    if is_melee(key) {
        flags |= KIT_MELEE;
    }
    if is_hybrid_ap(key) {
        flags |= KIT_HYBRID_AP;
    }
    if is_self_healer(key) {
        flags |= KIT_SELF_HEALER;
    }
    s.kit_flags = flags;
    s.preferred_third = preferred_third_item(key, s.archetype);
    s
}

/// Role-aware patch 16.24.1 build spec aligned with Season 16 OP.GG / Lolalytics meta.
pub fn champion_role_spec(id: usize, role: Role) -> ChampionCoreSpec {
    use BuildArchetype::*;
    use Keystone::*;
    let key = CHAMPIONS[id].key;
    let mut s = champion_core_spec(id);

    // Role-agnostic Season 16 meta enrichments (preferred boots / 3rd spike / pool).
    match key {
        121 => {
            // Kha'Zix
            s.preferred_third = Some(6694);
            s.preferred_boots = Some(3158);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[6694, 6699, 2520, 3814, 6696];
        }
        107 => {
            // Rengar
            s.preferred_third = Some(6694);
            s.preferred_boots = Some(3158);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[6694, 6699, 3814, 2520, 6676];
        }
        950 => {
            // Naafiri
            s.preferred_third = Some(6694);
            s.preferred_boots = Some(3158);
            s.preferred_pool = &[6694, 2520, 3814, 6697, 6696];
        }
        64 => {
            // Lee Sin
            s.preferred_third = Some(6333);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[6333, 6610, 3053, 3156, 3026];
        }
        234 => {
            // Viego
            s.preferred_third = Some(3053);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[3053, 6610, 3071, 6333, 3091];
        }
        141 => {
            // Kayn
            s.preferred_third = Some(6333);
            s.preferred_starter = Some(1102);
            s.preferred_pool = &[6333, 3053, 2517, 6694, 3814];
        }
        104 => {
            // Graves
            s.preferred_third = Some(6694);
            s.preferred_starter = Some(1102);
            s.preferred_pool = &[6694, 6699, 3814, 3156, 3026];
        }
        30 => {
            // Karthus
            s.preferred_third = Some(4645);
            s.preferred_boots = Some(3020);
            s.preferred_starter = Some(1102);
            s.preferred_pool = &[4645, 3089, 3135, 3157];
        }
        76 => {
            // Nidalee
            s.preferred_third = Some(3135);
            s.preferred_boots = Some(3020);
            s.preferred_starter = Some(1102);
            s.preferred_pool = &[3135, 3100, 3157, 4646];
        }
        60 => {
            // Elise
            s.preferred_third = Some(3157);
            s.preferred_boots = Some(3020);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[3157, 3135, 3089, 3152];
        }
        28 => {
            // Evelynn
            s.preferred_third = Some(3089);
            s.preferred_boots = Some(3020);
            s.preferred_starter = Some(1102);
            s.preferred_pool = &[3089, 3135, 4646, 3102];
        }
        266 => {
            // Aatrox
            s.preferred_third = Some(3053);
            s.preferred_pool = &[3053, 6333, 3071, 6692, 3161];
        }
        120 => {
            // Hecarim
            s.preferred_third = Some(3071);
            s.preferred_boots = Some(3158);
            s.preferred_starter = Some(1102);
            s.preferred_pool = &[3071, 6333, 3053, 6692, 6694];
        }
        887 => {
            // Gwen
            s.preferred_third = Some(3089);
            s.preferred_boots = Some(3047);
            s.preferred_pool = &[3089, 4645, 4633, 3157, 3135];
        }
        82 => {
            // Mordekaiser — true AP Juggernaut frontline pool
            s.preferred_third = Some(6653);
            s.preferred_boots = Some(3047);
            s.preferred_starter = Some(1054);
            s.preferred_pool = &[6653, 8010, 6665, 3065, 3157, 3075, 3143];
        }
        8 => {
            // Vladimir
            s.preferred_boots = Some(3158);
            s.preferred_pool = &[3089, 4645, 3135, 4633, 3157];
        }
        68 => {
            // Rumble
            s.preferred_boots = Some(3020);
            s.preferred_pool = &[8010, 4645, 3089, 3135, 4633];
        }
        50 => {
            // Swain
            s.preferred_boots = Some(3047);
            s.preferred_third = Some(6653);
            s.preferred_pool = &[6653, 8010, 3157, 3065, 6665];
        }
        27 => {
            // Singed
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3742);
            s.preferred_pool = &[3742, 6665, 8010, 3157, 4401];
        }
        876 => {
            // Lillia
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3157);
            s.preferred_pool = &[3157, 4629, 3089, 2504, 3742];
        }
        77 => {
            // Udyr
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3742);
            s.preferred_pool = &[3742, 3065, 6665, 2504, 3143];
        }
        102 => {
            // Shyvana
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(4645);
            s.preferred_pool = &[4645, 3089, 4633, 3157, 6665];
        }
        79 => {
            // Gragas
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3157);
            s.preferred_pool = &[3157, 4645, 3089, 4633, 3135];
        }
        24 => {
            // Jax
            s.preferred_pool = &[3053, 3153, 6333, 3161, 6665];
        }
        39 => {
            // Irelia
            s.preferred_pool = &[3153, 3091, 6610, 6333, 3053];
        }
        19 => {
            // Warwick
            s.preferred_pool = &[3153, 3748, 3065, 3053, 3742];
        }
        48 => {
            // Trundle
            s.preferred_pool = &[3153, 3078, 3053, 3065, 3181];
        }
        233 => {
            // Briar
            s.preferred_pool = &[3153, 3071, 6610, 6333, 3053];
        }
        58 => {
            // Renekton
            s.preferred_pool = &[3053, 6333, 3153, 6610, 3161];
        }
        875 => {
            // Sett
            s.preferred_pool = &[3053, 2501, 3153, 3742, 6665];
        }
        32 => {
            // Amumu
            s.preferred_pool = &[6653, 8020, 3075, 2502, 6665];
        }
        154 => {
            // Zac
            s.preferred_pool = &[6653, 3065, 3075, 2502, 6665];
        }
        51 => {
            // Caitlyn — Hexoptics C44 3rd spike
            s.preferred_third = Some(2523);
            s.preferred_pool = &[2523, 3094, 3036, 3072, 3026];
        }
        29 => {
            // Twitch — Fiendhunter Bolts core + IE 3rd
            s.preferred_pool = &[3031, 3085, 3036, 3153, 3072];
        }
        145 => {
            // Kai'Sa — Nashor's 3rd + Terminus / Zhonya's
            s.preferred_pool = &[3115, 3302, 3157, 2512, 3089];
        }
        222 => {
            // Jinx — IE 3rd + LDR / Hexoptics
            s.preferred_pool = &[3031, 3036, 3033, 2523, 3094, 3072];
        }
        // --- Worlds / Season 16 On-Hit Carries ---
        67 => {
            // Vayne — BoRK -> Guinsoo's -> Terminus -> Jak'Sho / Wit's End / Randuin's / GA
            s.preferred_third = Some(3302);
            s.preferred_pool = &[3302, 6665, 3091, 3143, 3026, 2504];
        }
        96 => {
            // Kog'Maw
            s.preferred_third = Some(3302);
            s.preferred_pool = &[3302, 3085, 6665, 3091, 3143, 3026];
        }
        429 => {
            // Kalista
            s.preferred_third = Some(3302);
            s.preferred_pool = &[3302, 6665, 3091, 3026, 3072, 3085];
        }
        110 => {
            // Varus
            s.preferred_third = Some(3302);
            s.preferred_pool = &[3302, 6665, 3091, 3157, 3026];
        }
        11 => {
            // Master Yi
            s.preferred_third = Some(3302);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[3302, 3091, 6333, 6665, 3026, 3053];
        }
        200 => {
            // Bel'Veth
            s.preferred_third = Some(3302);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[3302, 3091, 6333, 6665, 3026, 3153];
        }
        // --- Worlds / Season 16 Crit & Caster ADCs ---
        202 => {
            // Jhin
            s.preferred_third = Some(3031);
            s.preferred_boots = Some(3009);
            s.preferred_pool = &[3031, 2523, 3036, 3033, 3072, 3026];
        }
        81 => {
            // Ezreal
            s.preferred_third = Some(3161);
            s.preferred_boots = Some(3158);
            s.preferred_pool = &[3161, 6694, 3072, 3156, 3026, 3110];
        }
        901 => {
            // Smolder
            s.preferred_third = Some(3094);
            s.preferred_boots = Some(3158);
            s.preferred_pool = &[3094, 3031, 3036, 3033, 3072, 6673];
        }
        236 => {
            // Lucian
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3094, 3072, 6673];
        }
        498 => {
            // Xayah
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 2512, 3072, 6673];
        }
        22 => {
            // Ashe
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3046, 3072, 3026];
        }
        119 => {
            // Draven
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3094, 6673, 3026];
        }
        360 => {
            // Samira
            s.preferred_third = Some(6673);
            s.preferred_pool = &[6673, 3036, 3033, 3072, 3026];
        }
        895 => {
            // Nilah
            s.preferred_third = Some(6673);
            s.preferred_pool = &[6673, 3036, 3033, 3072, 3026];
        }
        15 => {
            // Sivir
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3046, 3072, 6673];
        }
        18 => {
            // Tristana
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 2512, 3072, 6673];
        }
        523 => {
            // Aphelios
            s.preferred_third = Some(3036);
            s.preferred_pool = &[3036, 3033, 3085, 3094, 3072, 6673];
        }
        221 => {
            // Zeri
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3072, 6673, 3026];
        }
        804 => {
            // Yunara
            s.preferred_third = Some(3085);
            s.preferred_pool = &[3085, 3036, 3033, 3072, 2512, 3026];
        }
        21 => {
            // Miss Fortune
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3094, 6673, 3026];
        }
        42 => {
            // Corki
            s.preferred_third = Some(6694);
            s.preferred_pool = &[6694, 3161, 3036, 3072, 3156, 3026];
        }
        166 => {
            // Akshan
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3094, 6673, 3026];
        }
        203 => {
            // Kindred
            s.preferred_third = Some(3036);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[3036, 3033, 3091, 3026, 3072, 3031];
        }
        157 | 777 => {
            // Yasuo & Yone — 2 crit items cap, then defensive fighter capstones
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 6333, 3091, 6665, 3072, 3026];
        }
        23 => {
            // Tryndamere
            s.preferred_third = Some(3031);
            s.preferred_pool = &[3031, 3036, 3033, 3074, 3072, 3026];
        }
        // --- Worlds / Season 16 Mages & AP Assassins ---
        103 => {
            s.preferred_pool = &[3089, 3137, 3157, 4645, 3102];
        }
        61 => {
            s.preferred_pool = &[3089, 3137, 3157, 4645, 3102];
        }
        134 => {
            s.preferred_pool = &[3089, 3135, 3157, 4628, 3102];
        }
        112 => {
            s.preferred_pool = &[3089, 3135, 3157, 4645, 3102];
        }
        910 => {
            s.preferred_pool = &[6653, 3137, 3157, 3089, 3102];
        }
        893 => {
            s.preferred_pool = &[3089, 3137, 3157, 4645, 3102];
        }
        268 => {
            s.preferred_pool = &[3089, 3137, 3157, 4645, 3102];
        }
        800 => {
            s.preferred_pool = &[3137, 3089, 3157, 4628, 3102];
        }
        99 | 101 => {
            s.preferred_pool = &[3089, 3135, 3137, 3157, 4628];
        }
        142 | 45 => {
            s.preferred_pool = &[3089, 3135, 3157, 4645, 3102];
        }
        711 | 1 | 127 | 518 | 85 | 9 | 4 => {
            s.preferred_pool = &[3157, 3089, 3137, 3135, 4645, 3102];
        }
        136 | 69 | 90 => {
            s.preferred_pool = &[3116, 8010, 3157, 3089, 3137];
        }
        163 | 115 => {
            s.preferred_pool = &[3137, 3089, 3157, 6653, 4628];
        }
        84 | 55 | 105 | 7 | 517 => {
            s.preferred_pool = &[3157, 3089, 3135, 4645, 3102];
        }
        13 | 38 | 34 => {
            // Mana-scaling mages love Actualizer (2522) after Seraph's / RoA
            s.preferred_third = Some(2522);
            s.preferred_pool = &[2522, 3089, 3157, 3135, 3137];
        }
        // --- Worlds / Season 16 Fighters, Juggernauts & Tanks ---
        799 => {
            s.preferred_pool = &[2517, 3071, 6333, 3053, 3156, 3026];
        }
        254 | 59 | 5 | 62 | 56 | 421 => {
            s.preferred_pool = &[3053, 6333, 6610, 3071, 3156, 3026];
        }
        106 => {
            // Volibear — matchup-driven Iceborn/Sundered Sky into Thornmail/FH/Randuin's/Visage/Jak'Sho
            s.preferred_third = None;
            s.preferred_pool = &[3075, 3110, 3143, 3065, 6665, 3053, 6609];
        }
        86 | 122 | 420 | 75 | 6 | 2 | 83 | 904 => {
            s.preferred_pool = &[3053, 2501, 6333, 2517, 3742, 3065, 6665];
        }
        92 | 114 | 164 | 150 | 240 => {
            s.preferred_pool = &[6333, 3053, 2517, 6610, 3071, 3156, 3026];
        }
        126 => {
            s.preferred_pool = &[6694, 3814, 2520, 3156, 3026];
        }
        41 => {
            s.preferred_pool = &[3031, 3036, 3033, 3053, 3026];
        }
        516 | 113 | 54 | 14 | 897 | 31 | 36 | 3 | 57 | 20 | 33 | 98 | 72 | 78 | 223 => {
            s.preferred_pool = &[6665, 2525, 2502, 2504, 3075, 3143, 3110];
        }
        // --- Dedicated Supports (Season 16 boots, 3rd spikes & pools) ---
        432 => {
            // Bard — Swifties roam into DMP + Locket
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(2524);
            s.preferred_pool = &[2524, 3107, 3109, 3110, 2504];
        }
        555 => {
            // Pyke — Swifties roam + Edge of Night
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3814);
            s.preferred_pool = &[3814, 6696, 6695, 3026];
        }
        497 => {
            // Rakan
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3109);
            s.preferred_pool = &[3109, 3107, 2065, 2524, 3222];
        }
        53 => {
            // Blitzcrank
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3109);
            s.preferred_pool = &[3109, 2524, 3110, 3742, 3107];
        }
        12 => {
            // Alistar
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3109);
            s.preferred_pool = &[3109, 2524, 3110, 3075, 3107];
        }
        89 => {
            // Leona
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3109);
            s.preferred_pool = &[3109, 2524, 3075, 3110, 2504];
        }
        111 => {
            // Nautilus
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3109);
            s.preferred_pool = &[3109, 2524, 3075, 3110, 3107];
        }
        526 => {
            // Rell
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3109);
            s.preferred_pool = &[3109, 2524, 3075, 3110, 3107];
        }
        412 => {
            // Thresh
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3050);
            s.preferred_pool = &[3050, 2524, 3107, 3222, 3110];
        }
        201 => {
            // Braum
            s.preferred_boots = Some(3047);
            s.preferred_third = Some(3107);
            s.preferred_pool = &[3107, 3050, 2524, 3110, 3222];
        }
        44 => {
            // Taric
            s.preferred_boots = Some(3047);
            s.preferred_third = Some(3107);
            s.preferred_pool = &[3107, 3110, 2524, 3222, 3050];
        }
        117 => {
            // Lulu
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3107);
            s.preferred_pool = &[3107, 6621, 3222, 6616, 2065, 2526];
        }
        902 => {
            // Milio
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 3107, 3504, 3222, 6616, 2526];
        }
        267 => {
            // Nami
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 3107, 3504, 6616, 2065, 3222];
        }
        40 => {
            // Janna
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 3504, 6616, 3222, 2065, 4005];
        }
        16 => {
            // Soraka
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 3222, 2526, 3504, 6616, 3190];
        }
        37 => {
            // Sona
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 6616, 3504, 3107, 2526, 3222];
        }
        43 => {
            // Karma
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 2065, 3504, 6616, 3222, 4005];
        }
        147 => {
            // Seraphine
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 3107, 6616, 3504, 3116, 3222];
        }
        350 => {
            // Yuumi
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6621);
            s.preferred_pool = &[6621, 3107, 6616, 3222, 2526];
        }
        888 => {
            // Renata
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(4005);
            s.preferred_pool = &[4005, 3222, 2065, 3504, 6617];
        }
        26 => {
            // Zilean
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(4005);
            s.preferred_pool = &[4005, 3222, 3190, 6617];
        }
        _ => {}
    }

    // Verified Season 16 role-specific overrides (flex picks & meta-divergent roles).
    match (key, role) {
        (91, Role::Jungle) => {
            // Talon Jungle: Gustwalker -> Umbral Glaive -> Voltaic Cyclosword -> Swiftness -> Bastionbreaker
            s.archetype = AdAssassin;
            s.core = [3179, 6699];
            s.flex_core = Some([6698, 6697]);
            s.preferred_third = Some(2520);
            s.preferred_boots = Some(3009);
            s.preferred_starter = Some(1102);
            s.keystone = FleetFootwork;
            s.preferred_pool = &[2520, 6694, 3814, 6697, 6696];
        }
        (91, Role::Mid) => {
            s.preferred_third = Some(6694);
            s.preferred_boots = Some(3158);
            s.preferred_pool = &[6694, 3814, 2520, 3026];
        }
        (238, Role::Jungle) => {
            // Zed Jungle: Profane Hydra -> Hubris -> Bastionbreaker
            s.core = [6698, 6697];
            s.preferred_third = Some(2520);
            s.preferred_boots = Some(3158);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[2520, 6699, 6694, 3814];
        }
        (238, Role::Mid) => {
            s.preferred_third = Some(6694);
            s.preferred_boots = Some(3158);
            s.preferred_pool = &[6694, 2520, 3814, 6697];
        }
        (246, Role::Jungle) => {
            // Qiyana Jungle
            s.core = [6698, 6699];
            s.preferred_third = Some(6697);
            s.preferred_boots = Some(3158);
            s.preferred_starter = Some(1101);
            s.keystone = FirstStrike;
            s.preferred_pool = &[6697, 2520, 6694, 3814];
        }
        (35, Role::Jungle) => {
            s.preferred_third = Some(6694);
            s.preferred_boots = Some(3006);
            s.preferred_starter = Some(1101);
            s.preferred_pool = &[6694, 6676, 6699, 3814];
        }
        (35, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [2503, 6653];
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3116);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[3116, 4645, 3157, 4628];
        }
        (245, Role::Jungle) => {
            // Ekko Jungle: Nashor's -> Shadowflame -> Deathcap
            s.core = [3115, 4645];
            s.preferred_third = Some(3089);
            s.preferred_boots = Some(3020);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[3089, 2510, 3100, 3157, 3135];
        }
        (131, Role::Jungle) => {
            // Diana Jungle: Nashor's -> Shadowflame -> Zhonya's
            s.core = [3115, 4645];
            s.preferred_third = Some(3157);
            s.preferred_boots = Some(3020);
            s.preferred_starter = Some(1102);
            s.keystone = Conqueror;
            s.preferred_pool = &[3157, 2510, 3089, 3135];
        }
        (131, Role::Mid) => {
            s.core = [4646, 4645];
            s.preferred_third = Some(3157);
            s.preferred_boots = Some(3020);
            s.keystone = Electrocute;
            s.preferred_pool = &[3157, 3089, 3135, 3152];
        }
        (517, Role::Jungle) => {
            // Sylas Jungle
            s.core = [3152, 4645];
            s.preferred_third = Some(3157);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[3157, 3089, 3100, 3135];
        }
        (80, Role::Jungle) => {
            // Pantheon Jungle
            s.core = [6610, 3071];
            s.preferred_third = Some(6333);
            s.preferred_starter = Some(1101);
            s.keystone = PressTheAttack;
            s.preferred_pool = &[6333, 3053, 6692, 3156];
        }
        (80, Role::Support) => {
            s.archetype = AdAssassin;
            s.core = [3179, 6692];
            s.preferred_third = Some(3814);
            s.keystone = PressTheAttack;
            s.preferred_pool = &[3814, 6694, 6695, 3026];
        }
        (78, Role::Jungle) => {
            // Poppy Jungle
            s.archetype = TankArmor;
            s.core = [3068, 3742];
            s.preferred_third = Some(2504);
            s.preferred_starter = Some(1103);
            s.keystone = Aftershock;
            s.preferred_pool = &[3742, 3075, 6665, 2504];
        }
        (78, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [2524, 3190];
            s.preferred_third = Some(3109);
            s.keystone = HailOfBlades;
            s.preferred_pool = &[3109, 3050, 3075, 3107];
        }
        (57, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [2524, 3190];
            s.preferred_third = Some(3109);
            s.keystone = Aftershock;
            s.preferred_pool = &[3109, 3050, 3075, 3107];
        }
        (57, Role::Jungle) => {
            s.archetype = TankArmor;
            s.core = [6653, 2502];
            s.preferred_starter = Some(1102);
            s.keystone = PhaseRush;
            s.preferred_pool = &[2504, 3075, 3742, 6665];
        }
        (63, Role::Jungle) => {
            s.archetype = ApBurn;
            s.core = [2503, 6653];
            s.preferred_third = Some(3116);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[3116, 4645, 3157, 3135];
        }
        (143, Role::Jungle) => {
            s.archetype = ApBurn;
            s.core = [6653, 2503];
            s.preferred_third = Some(3116);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[3116, 4645, 3157, 3135];
        }
        (25, Role::Jungle) => {
            s.archetype = ApBurn;
            s.core = [2503, 6653];
            s.preferred_third = Some(3157);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[3157, 3116, 4645, 3135];
        }
        (163, Role::Jungle) => {
            s.core = [2503, 4629];
            s.preferred_third = Some(3089);
            s.preferred_starter = Some(1102);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[3089, 3157, 3135, 6653];
        }
        (3, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 2524];
            s.preferred_third = Some(3109);
            s.keystone = Aftershock;
            s.preferred_pool = &[3109, 3050, 3107];
        }
        (32, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 2524];
            s.preferred_third = Some(3109);
            s.keystone = Aftershock;
            s.preferred_pool = &[3109, 3050, 3075, 3107];
        }
        (223, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 3109];
            s.preferred_third = Some(3050);
            s.keystone = Guardian;
            s.preferred_pool = &[3050, 2524, 3107, 3075];
        }
        (22, Role::Support) => {
            s.archetype = AdAssassin;
            s.core = [3179, 6696];
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6694);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[6694, 6695, 3814];
        }
        (99, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [3118, 4628];
            s.preferred_boots = Some(3020);
            s.preferred_third = Some(4645);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[4645, 3157, 3137, 3165, 4005];
        }
        (101, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [6655, 4628];
            s.preferred_boots = Some(3020);
            s.preferred_third = Some(4645);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[4645, 3137, 3157, 3165, 6653];
        }
        (518, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [3152, 3157];
            s.preferred_boots = Some(3020);
            s.preferred_third = Some(4645);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[4645, 3118, 3137, 3165, 3190];
        }
        (50, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [3116, 3118];
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3157);
            s.keystone = Electrocute;
            s.preferred_pool = &[3157, 6653, 3165, 3190, 8020];
        }
        (910, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [2503, 4628];
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(6653);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[6653, 3157, 3137, 3165, 4005];
        }
        (800, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [2503, 4628];
            s.preferred_boots = Some(3020);
            s.preferred_third = Some(6653);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[6653, 4645, 3157, 3137, 3165];
        }
        (74, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [3116, 6653];
            s.preferred_boots = Some(3020);
            s.preferred_third = Some(3157);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[3157, 2503, 3165, 3137, 4645];
        }
        (17, Role::Support) => {
            s.archetype = ApSupport;
            s.core = [3118, 6653];
            s.preferred_boots = Some(3020);
            s.preferred_third = Some(4645);
            s.keystone = DarkHarvest;
            s.preferred_pool = &[4645, 3157, 3137, 3165, 2503];
        }
        (875, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3742, 3190];
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3109);
            s.keystone = Aftershock;
            s.preferred_pool = &[3109, 2524, 3050, 3075, 3083];
        }
        (98, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 3109];
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(2524);
            s.keystone = Aftershock;
            s.preferred_pool = &[2524, 3050, 3075, 3107, 3742];
        }
        (154, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 2524];
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3109);
            s.keystone = Aftershock;
            s.preferred_pool = &[3109, 3050, 3075, 2504, 3107];
        }
        (54, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 3050];
            s.preferred_boots = Some(3047);
            s.preferred_third = Some(3110);
            s.keystone = ArcaneComet;
            s.preferred_pool = &[3110, 3075, 2524, 3109];
        }
        (79, Role::Support) => {
            s.archetype = TankSupport;
            s.core = [3190, 3050];
            s.preferred_boots = Some(3158);
            s.preferred_third = Some(3109);
            s.keystone = Aftershock;
            s.preferred_pool = &[3109, 2524, 3107, 3157, 8020];
        }
        (235, Role::Support) => {
            s.archetype = CritAdc;
            s.core = [3071, 3094];
            s.preferred_boots = Some(3009);
            s.preferred_third = Some(3031);
            s.keystone = FleetFootwork;
            s.preferred_pool = &[3031, 3033, 3036, 3814, 3179];
        }
        _ => {}
    }
    s
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuyTiming {
    BeforeSlot1,
    AfterSlot1,
    AfterBoots,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildPriority {
    TankShred(usize),
    AntiHealNeeded(usize),
    AntiHealCoveredByAlly(usize),
    AntiDiveSurvival(usize),
    LaneDefense(usize),
    TeamDamagePivot,
    SoloFrontlineDuty,
    AllySynergy(usize),
    QssSuppression(usize),
    EngageCatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildSlotKind {
    Core,
    Boots,
    SupportQuest,
    EarlyAlert,
    AntiHeal,
    ArmorPen,
    MagicPen,
    AntiDive,
    AntiAp,
    AntiCrit,
    AntiShield,
    AntiSuppression,
    Evolve,
    Scaling,
    TeamSynergy,
    Utility,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildReason {
    ChampionCorePath,
    CoreAdaptedVsTanks,
    CoreAdaptedVsAp,
    CoreAdaptedVsLaneAp(usize),
    CoreAdaptedVsAd,
    CoreAdaptedAllyNeedsAp,
    CoreAdaptedSoloFrontline,
    CoreFromMatchSample(u32),
    SteelcapsVsAutoAd(usize),
    MercsVsHardCc(usize),
    KnockupsIgnoreTenacity(usize),
    OffensiveBootsDefault,
    AntiHealComponent(usize),
    QssVsSuppression(usize),
    HexdrinkerVsApBurst(usize),
    WardensVsCritLaner(usize),
    NegatronVsHeavyAp(usize),
    ArmorPenVsFrontline(usize),
    MortalReminderVsTanksHeal(usize, usize),
    MagicPenVsFrontline(usize),
    AntiShieldVsShielders(usize),
    AntiDiveSurvival(usize),
    AntiApDefense(usize),
    AntiCritDefense(usize),
    TripleEvolveSpike,
    CritPowerSpike,
    ItemSynergy(u32),
    TeamEngageCatch,
    HpShredVsStackers(usize),
    SelfHealSynergy(usize),
    SnowballSwap,
    TechSwap,
    ScalingCapstone,
    AllyEnchanterSynergy(usize),
    TeamMrShred(usize),
    SoloFrontlineDefense,
    TeamArmorShred,
    SupportQuestCelestial(Option<usize>),
    SupportQuestDreamMaker(Option<usize>),
    SupportQuestZazZak,
    SupportQuestSolstice(Option<usize>),
    SupportQuestBloodsong,
    SupportArdentSynergy(usize),
    SupportStaffSynergy(usize),
    SupportMikaelsVsCc(usize),
    SupportVowCarry(usize),
    SupportLocketVsBurst(usize),
    SupportRedemptionVsPoke(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecommendedItem {
    pub id: u32,
    pub kind: BuildSlotKind,
    pub reason: BuildReason,
    pub fit_score: u8,
    pub timing: Option<BuyTiming>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnemyThreatSummary {
    pub armor_stack: u8,
    pub hp_stack: u8,
    pub healing: u8,
    pub shields: u8,
    pub burst_dive: u8,
    pub ap_share: u8,
    pub ad_share: u8,
    pub crit_auto: u8,
    pub reducible_cc: u8,
    pub knockup_cc: u8,
    pub suppression: Option<usize>,
    pub top_tank: Option<usize>,
    pub top_healer: Option<usize>,
    pub top_diver: Option<usize>,
    pub top_ap: Option<usize>,
    pub top_crit: Option<usize>,
    pub top_shielder: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummonerSpell {
    Flash,
    Teleport,
    Ignite,
    Smite,
    Barrier,
    Heal,
    Exhaust,
    Cleanse,
    Ghost,
}

impl SummonerSpell {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flash => "Flash",
            Self::Teleport => "Teleport",
            Self::Ignite => "Ignite",
            Self::Smite => "Smite",
            Self::Barrier => "Barrier",
            Self::Heal => "Heal",
            Self::Exhaust => "Exhaust",
            Self::Cleanse => "Cleanse",
            Self::Ghost => "Ghost",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillOrder {
    pub max_order: [char; 3],
    pub start: [char; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildVariant {
    #[default]
    Primary,
    Alternate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchupThreat {
    HeavyPoke,
    EarlyAllIn,
    HeavySustain,
    ScalingCarry,
    HardEngageCc,
    FrontlineTank,
    EvenSkill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchupBrief {
    pub opponent: usize,
    pub ally_partner: Option<usize>,
    pub enemy_partner: Option<usize>,
    pub threat: MatchupThreat,
    pub range_disadvantage: bool,
    pub enemy_early_stronger: bool,
}

/// Curated skill max order & levels 1–3 start for patch 16.24.1 (always a permutation of Q/W/E).
pub fn champion_skill_order(id: usize, role: Role) -> SkillOrder {
    let key = CHAMPIONS[id].key;
    let so = |max_order: [char; 3], start: [char; 3]| SkillOrder { max_order, start };
    if key == 91 && role == Role::Jungle {
        return so(['W', 'Q', 'E'], ['W', 'Q', 'E']); // Talon JG
    }
    if key == 63 && role == Role::Jungle {
        return so(['W', 'E', 'Q'], ['W', 'E', 'Q']); // Brand JG
    }
    if key == 143 && role == Role::Jungle {
        return so(['Q', 'W', 'E'], ['Q', 'W', 'E']); // Zyra JG
    }
    match key {
        145 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Kai'Sa
        222 => so(['Q', 'W', 'E'], ['Q', 'E', 'W']), // Jinx
        64 => so(['Q', 'W', 'E'], ['Q', 'W', 'E']),  // Lee Sin
        234 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Viego
        141 => so(['Q', 'W', 'E'], ['Q', 'E', 'W']), // Kayn
        254 => so(['Q', 'E', 'W'], ['W', 'E', 'Q']), // Vi
        103 => so(['Q', 'W', 'E'], ['W', 'Q', 'E']), // Ahri
        86 => so(['E', 'Q', 'W'], ['Q', 'E', 'W']),  // Garen
        117 => so(['E', 'W', 'Q'], ['E', 'Q', 'W']), // Lulu
        238 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Zed
        91 => so(['W', 'Q', 'E'], ['W', 'Q', 'E']),  // Talon
        245 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Ekko
        131 => so(['Q', 'W', 'E'], ['W', 'Q', 'E']), // Diana
        121 => so(['Q', 'W', 'E'], ['Q', 'W', 'E']), // Kha'Zix
        104 => so(['Q', 'E', 'W'], ['E', 'Q', 'W']), // Graves
        107 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Rengar
        120 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Hecarim
        266 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Aatrox
        887 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Gwen
        82 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']),  // Mordekaiser
        50 => so(['Q', 'W', 'E'], ['E', 'Q', 'W']),  // Swain
        68 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']),  // Rumble
        8 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']),   // Vladimir
        27 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']),  // Singed
        876 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Lillia
        51 => so(['Q', 'W', 'E'], ['Q', 'W', 'E']),  // Caitlyn
        29 => so(['E', 'Q', 'W'], ['E', 'W', 'Q']),  // Twitch
        61 => so(['Q', 'W', 'E'], ['Q', 'W', 'E']),  // Orianna
        516 => so(['W', 'Q', 'E'], ['Q', 'W', 'E']), // Ornn
        497 => so(['W', 'E', 'Q'], ['W', 'E', 'Q']), // Rakan
        412 => so(['Q', 'E', 'W'], ['E', 'Q', 'W']), // Thresh
        111 => so(['Q', 'W', 'E'], ['Q', 'W', 'E']), // Nautilus
        89 => so(['W', 'E', 'Q'], ['Q', 'E', 'W']),  // Leona
        201 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Braum
        526 => so(['W', 'E', 'Q'], ['W', 'Q', 'E']), // Rell
        32 => so(['E', 'Q', 'W'], ['W', 'E', 'Q']),  // Amumu
        113 => so(['W', 'Q', 'E'], ['E', 'W', 'Q']), // Sejuani
        154 => so(['E', 'W', 'Q'], ['W', 'Q', 'E']), // Zac
        30 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']),  // Karthus
        63 => so(['W', 'Q', 'E'], ['W', 'Q', 'E']),  // Brand
        143 => so(['E', 'W', 'Q'], ['Q', 'W', 'E']), // Zyra
        76 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']),  // Nidalee
        60 => so(['Q', 'W', 'E'], ['W', 'Q', 'E']),  // Elise
        28 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']),  // Evelynn
        11 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']),  // Master Yi
        157 | 777 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Yasuo / Yone
        122 => so(['Q', 'E', 'W'], ['W', 'E', 'Q']), // Darius
        875 => so(['W', 'Q', 'E'], ['E', 'W', 'Q']), // Sett
        24 => so(['W', 'E', 'Q'], ['E', 'Q', 'W']),  // Jax
        114 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Fiora
        164 => so(['Q', 'E', 'W'], ['Q', 'W', 'E']), // Camille
        39 => so(['Q', 'W', 'E'], ['Q', 'E', 'W']),  // Irelia
        134 => so(['Q', 'E', 'W'], ['Q', 'E', 'W']), // Syndra
        99 => so(['E', 'Q', 'W'], ['E', 'Q', 'W']),  // Lux
        _ => match champion_role_spec(id, role).archetype {
            BuildArchetype::Enchanter => so(['E', 'W', 'Q'], ['Q', 'E', 'W']),
            BuildArchetype::TankSupport => so(['Q', 'W', 'E'], ['Q', 'W', 'E']),
            BuildArchetype::ApSupport => so(['E', 'Q', 'W'], ['E', 'Q', 'W']),
            _ => so(['Q', 'W', 'E'], ['Q', 'W', 'E']),
        },
    }
}

/// Optional alternate playstyle build for dual-path champions (e.g., Red/Blue Kayn, AD/AP Shaco).
pub fn champion_alternate_variant(
    id: usize,
    role: Role,
) -> Option<(&'static str, &'static str, ChampionCoreSpec)> {
    use BuildArchetype::*;
    use Keystone::*;
    let key = CHAMPIONS[id].key;
    let mut alt = champion_role_spec(id, role);
    let (prim_lbl, alt_lbl) = match (key, role) {
        (141, _) => {
            alt.archetype = AdAssassin;
            alt.core = [6697, 6698];
            alt.flex_core = Some([6699, 6694]);
            alt.preferred_third = Some(6694);
            alt.preferred_boots = Some(3158);
            alt.preferred_pool = &[6694, 6699, 2520, 3814];
            alt.keystone = DarkHarvest;
            ("Rhaast", "Shadow Assassin")
        }
        (35, r) if r != Role::Support => {
            alt.archetype = ApBurn;
            alt.core = [2503, 6653];
            alt.flex_core = Some([3118, 6653]);
            alt.preferred_third = Some(4645);
            alt.preferred_boots = Some(3158);
            alt.preferred_pool = &[4645, 3157, 3135, 4628];
            alt.keystone = ArcaneComet;
            ("AD Assassin", "AP Control")
        }
        (110, _) => {
            alt.archetype = AdAssassin;
            alt.core = [3142, 3814];
            alt.flex_core = Some([6697, 3814]);
            alt.preferred_third = Some(6694);
            alt.preferred_boots = Some(3158);
            alt.preferred_pool = &[6694, 6699, 6696, 2520];
            alt.keystone = ArcaneComet;
            ("On-Hit", "Lethality Poke")
        }
        (145, _) => {
            alt.archetype = CritAdc;
            alt.core = [3032, 3031];
            alt.flex_core = Some([6676, 3031]);
            alt.preferred_third = Some(2512);
            alt.preferred_boots = Some(3006);
            alt.preferred_pool = &[2512, 3085, 3036, 3072];
            alt.keystone = LethalTempo;
            ("Hybrid On-Hit", "Crit Burst")
        }
        (106, _) => {
            alt.archetype = ApBruiser;
            alt.core = [4633, 3115];
            alt.flex_core = Some([4633, 3065]);
            alt.preferred_third = Some(3065);
            alt.preferred_pool = &[3065, 3157, 4629, 3116];
            alt.keystone = LethalTempo;
            ("AD Bruiser", "AP Riftmaker")
        }
        (102, _) => {
            alt.archetype = AdBruiser;
            alt.core = [3078, 3748];
            alt.flex_core = Some([3078, 3053]);
            alt.preferred_third = Some(3053);
            alt.preferred_pool = &[3053, 3742, 6333, 3065];
            alt.keystone = PressTheAttack;
            ("AP Bruiser", "AD Fighter")
        }
        (77, _) => {
            alt.archetype = AdBruiser;
            alt.core = [3078, 3053];
            alt.flex_core = Some([3078, 3742]);
            alt.preferred_third = Some(3742);
            alt.preferred_pool = &[3742, 3065, 6333, 6610];
            alt.keystone = PressTheAttack;
            ("AP Phoenix", "AD Tiger")
        }
        (96, _) => {
            alt.archetype = ApBurn;
            alt.core = [3118, 6653];
            alt.flex_core = Some([2503, 6653]);
            alt.preferred_third = Some(3116);
            alt.preferred_boots = Some(3020);
            alt.preferred_pool = &[3116, 4645, 3089, 3135];
            alt.keystone = ArcaneComet;
            ("On-Hit ADC", "AP Artillery")
        }
        (29, _) => {
            alt.archetype = ApAssassin;
            alt.core = [3115, 3089];
            alt.flex_core = Some([3115, 4645]);
            alt.preferred_third = Some(4645);
            alt.preferred_boots = Some(3158);
            alt.preferred_pool = &[4645, 3157, 3135, 4646];
            alt.keystone = HailOfBlades;
            ("Crit ADC", "AP Poison")
        }
        (54, _) => {
            alt.archetype = ApBurst;
            alt.core = [3118, 4645];
            alt.flex_core = Some([4646, 4645]);
            alt.preferred_third = Some(3089);
            alt.preferred_boots = Some(3020);
            alt.preferred_pool = &[3089, 3157, 3135, 4646];
            alt.keystone = ArcaneComet;
            ("Armor Tank", "AP Burst")
        }
        (79, _) => {
            alt.archetype = ApBurst;
            alt.core = [4646, 4645];
            alt.flex_core = Some([3152, 4645]);
            alt.preferred_third = Some(3089);
            alt.preferred_boots = Some(3020);
            alt.preferred_pool = &[3089, 3157, 3135, 3100];
            alt.keystone = Electrocute;
            ("AP Bruiser", "Full AP Burst")
        }
        (78, _) => {
            alt.archetype = AdBruiser;
            alt.core = [6610, 3742];
            alt.flex_core = Some([6692, 3742]);
            alt.preferred_third = Some(3053);
            alt.preferred_pool = &[3053, 6333, 3071, 3075];
            alt.keystone = DarkHarvest;
            ("Tank", "AD Bruiser")
        }
        (55, _) => {
            alt.archetype = OnHitAdc;
            alt.core = [3153, 3115];
            alt.flex_core = Some([3153, 3124]);
            alt.preferred_third = Some(3157);
            alt.preferred_pool = &[3157, 3302, 3091, 4633];
            alt.keystone = Conqueror;
            ("AP Gunblade", "On-Hit Bruiser")
        }
        (20, _) => {
            alt.archetype = ApBurst;
            alt.core = [4646, 4645];
            alt.flex_core = Some([3152, 4645]);
            alt.preferred_third = Some(3089);
            alt.preferred_boots = Some(3020);
            alt.preferred_pool = &[3089, 3157, 3135, 3116];
            alt.keystone = DarkHarvest;
            ("Tank", "AP Snowball")
        }
        (82, _) => {
            alt.archetype = ApBruiser;
            alt.core = [6653, 4633];
            alt.flex_core = Some([3116, 4633]);
            alt.preferred_third = Some(8010);
            alt.preferred_boots = Some(3047);
            alt.preferred_starter = Some(1054);
            alt.preferred_pool = &[8010, 6665, 3065, 3157, 3075];
            alt.keystone = Conqueror;
            ("Juggernaut", "Tank Shredder")
        }
        (235, Role::Support) => {
            alt.archetype = Enchanter;
            alt.core = [6620, 6617];
            alt.flex_core = Some([6617, 3107]);
            alt.preferred_boots = Some(3009);
            alt.preferred_third = Some(6621);
            alt.preferred_pool = &[6621, 3107, 3504, 3222, 6616];
            alt.keystone = SummonAery;
            ("AD Marksman", "Enchanter Heal")
        }
        (43, Role::Support) => {
            alt.archetype = ApSupport;
            alt.core = [3118, 4628];
            alt.flex_core = Some([2503, 4628]);
            alt.preferred_boots = Some(3158);
            alt.preferred_third = Some(3137);
            alt.preferred_pool = &[3137, 3157, 4645, 3165];
            alt.keystone = ArcaneComet;
            ("Enchanter", "AP Malignance")
        }
        (99, Role::Support) => {
            alt.archetype = Enchanter;
            alt.core = [6617, 4005];
            alt.flex_core = Some([6617, 3107]);
            alt.preferred_boots = Some(3158);
            alt.preferred_third = Some(3107);
            alt.preferred_pool = &[3107, 6621, 6616, 3222];
            alt.keystone = SummonAery;
            ("AP Burst", "Enchanter Shield")
        }
        _ => return None,
    };
    Some((prim_lbl, alt_lbl, alt))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchBuild {
    pub champ_id: usize,
    pub role: Role,
    pub archetype: BuildArchetype,
    pub keystone: Keystone,
    pub observed_games: u32,
    pub total_gold: u32,
    pub starter: u32,
    pub support_item: Option<RecommendedItem>,
    pub core: [RecommendedItem; 2],
    pub boots: RecommendedItem,
    pub early_alerts: Vec<RecommendedItem>,
    pub situational: Vec<RecommendedItem>,
    pub swaps: Vec<RecommendedItem>,
    pub priorities: Vec<BuildPriority>,
    pub threats: EnemyThreatSummary,
    pub summoners: [SummonerSpell; 2],
    pub spell_plan: SpellPlan,
    pub rune_page: RunePage,
    pub knockup_note: Option<usize>,
    pub skill_order: SkillOrder,
    pub variant: BuildVariant,
    pub variant_labels: Option<(&'static str, &'static str)>,
    pub matchup: Option<MatchupBrief>,
}

fn clamp_u8(v: i32) -> u8 {
    v.clamp(0, 100) as u8
}

fn push_unique_alert(list: &mut Vec<RecommendedItem>, used: &[u32], item: RecommendedItem) {
    if item_info(item.id).is_none() {
        return;
    }
    if used.contains(&item.id) || list.iter().any(|x| x.id == item.id) {
        return;
    }
    list.push(item);
}

fn is_legal_candidate(
    meta_id: u32,
    arch: BuildArchetype,
    kit_flags: u16,
    preferred_third: Option<u32>,
    preferred_pool: &[u32],
    used_ids: &[u32],
    used_groups: u16,
) -> bool {
    let Some(m) = item_meta(meta_id) else {
        return false;
    };
    if used_ids.contains(&m.id) || (m.groups & used_groups) != 0 {
        return false;
    }
    if (kit_flags & KIT_MANALESS) != 0 && (m.traits & IT_MANA) != 0 {
        return false;
    }
    if (kit_flags & KIT_MELEE) != 0 && (m.traits & IT_RANGED_ONLY) != 0 {
        return false;
    }
    if (kit_flags & KIT_MELEE) == 0 && (m.traits & IT_MELEE_ONLY) != 0 {
        return false;
    }
    (m.arch_mask & arch.arch_bit()) != 0
        || preferred_third == Some(m.id)
        || preferred_pool.contains(&m.id)
        || ((kit_flags & KIT_HYBRID_AP) != 0 && (m.traits & IT_HYBRID_AP) != 0)
}

fn is_aoe_gw_carrier(key: u16) -> bool {
    matches!(
        key,
        63 | 143 | 147 | 43 | 25 | 876 | 27 | 50 | 68 | 90 | 33 | 516 | 54 | 113 | 32 | 57
    )
}

fn is_mega_spell_healer(key: u16) -> bool {
    matches!(key, 266 | 36 | 8 | 50 | 16 | 350 | 517 | 154 | 420)
}

fn is_mega_auto_healer(key: u16) -> bool {
    matches!(key, 19 | 233 | 114 | 39 | 2 | 48 | 106)
}

fn is_lifesteal_or_sustain_healer(key: u16) -> bool {
    matches!(
        key,
        777 | 157
            | 23
            | 75
            | 122
            | 58
            | 887
            | 82
            | 164
            | 92
            | 234
            | 200
            | 11
            | 141
            | 119
            | 360
            | 429
            | 523
            | 57
            | 223
            | 267
            | 37
            | 902
            | 147
            | 235
            | 69
            | 895
            | 904
    )
}

fn is_auto_attack_healer(key: u16) -> bool {
    is_mega_auto_healer(key)
        || matches!(
            key,
            777 | 157
                | 23
                | 75
                | 122
                | 58
                | 164
                | 92
                | 234
                | 200
                | 11
                | 141
                | 119
                | 360
                | 429
                | 523
                | 895
                | 904
        )
}

fn is_as_auto_duelist(key: u16) -> bool {
    matches!(
        key,
        39 | 24 | 114 | 48 | 19 | 11 | 200 | 429 | 145 | 10 | 777 | 157 | 23 | 67
    )
}

fn is_pure_mr_item(id: u32) -> bool {
    let s = item_stats(id);
    s.mr > 0 && s.armor == 0 && id != 3139 && id != 3222
}

fn is_pure_armor_item(id: u32) -> bool {
    let s = item_stats(id);
    s.armor > 0 && s.mr == 0 && id != 3157 && id != 3026
}

fn find_legal_replacement(
    candidates: &[u32],
    other_id: u32,
    arch: BuildArchetype,
    kit_flags: u16,
) -> Option<u32> {
    let other_groups = item_meta(other_id).map_or(0, |m| m.groups);
    for &cid in candidates {
        if cid == other_id || item_info(cid).is_none() {
            continue;
        }
        let Some(m) = item_meta(cid) else { continue };
        if (m.groups & other_groups) != 0 {
            continue;
        }
        if (kit_flags & KIT_MANALESS) != 0 && (m.traits & IT_MANA) != 0 {
            continue;
        }
        if (kit_flags & KIT_MELEE) != 0 && (m.traits & IT_RANGED_ONLY) != 0 {
            continue;
        }
        if (kit_flags & KIT_MELEE) == 0 && (m.traits & IT_MELEE_ONLY) != 0 {
            continue;
        }
        if (m.arch_mask & arch.arch_bit()) != 0 {
            return Some(cid);
        }
    }
    None
}

fn adapt_core_resists(
    mut core: [u32; 2],
    arch: BuildArchetype,
    kit_flags: u16,
    drop_mr: bool,
    drop_armor: bool,
) -> [u32; 2] {
    if drop_mr {
        for idx in 0..2 {
            let id = core[idx];
            if !is_pure_mr_item(id) {
                continue;
            }
            let alts: &[u32] = match id {
                6664 => &[3068, 2502, 3075],
                2504 | 4401 | 3065 => &[2502, 3075, 3110, 3143, 6610, 3053],
                3091 | 3156 => &[6610, 6333, 3071, 3053],
                3102 => &[3157, 4629, 6653],
                _ => &[2502, 3075, 3110, 3143, 6610, 3053, 3157],
            };
            if let Some(rep) = find_legal_replacement(alts, core[1 - idx], arch, kit_flags) {
                core[idx] = rep;
            }
        }
    }
    if drop_armor {
        for idx in 0..2 {
            let id = core[idx];
            if !is_pure_armor_item(id) {
                continue;
            }
            let alts: &[u32] = match id {
                3068 => &[6664, 2504, 3065],
                6662 | 2502 | 3075 | 3110 | 3143 | 3742 => &[2504, 3065, 4401, 8020, 6665],
                _ => &[],
            };
            if !alts.is_empty()
                && let Some(rep) = find_legal_replacement(alts, core[1 - idx], arch, kit_flags)
            {
                core[idx] = rep;
            }
        }
    }
    core
}

fn recommend_support_quest(
    champ_key: u16,
    arch: BuildArchetype,
    threats: &EnemyThreatSummary,
    ally_carry: Option<usize>,
) -> RecommendedItem {
    // Ashe Support (22) uses poke proc Zaz'Zak's; AD engage/marksman supports take Bloodsong.
    if champ_key == 22 || arch.is_ap() {
        return RecommendedItem {
            id: 3871, // Zaz'Zak's Realmspike
            kind: BuildSlotKind::SupportQuest,
            reason: BuildReason::SupportQuestZazZak,
            fit_score: 96,
            timing: None,
        };
    }
    if arch.is_ad() || (champ_key == 78 && threats.burst_dive < 42) {
        return RecommendedItem {
            id: 3877, // Bloodsong
            kind: BuildSlotKind::SupportQuest,
            reason: BuildReason::SupportQuestBloodsong,
            fit_score: 96,
            timing: None,
        };
    }
    if arch == BuildArchetype::Enchanter {
        // Yuumi (350) is untargetable so she never pivots to Celestial Opposition.
        // Only pivot enchanters defensively against extreme multi-diver burst comps (82+).
        if threats.burst_dive >= 82 && champ_key != 350 {
            return RecommendedItem {
                id: 3869, // Celestial Opposition
                kind: BuildSlotKind::SupportQuest,
                reason: BuildReason::SupportQuestCelestial(threats.top_diver),
                fit_score: 94,
                timing: None,
            };
        }
        return RecommendedItem {
            id: 3870, // Dream Maker
            kind: BuildSlotKind::SupportQuest,
            reason: BuildReason::SupportQuestDreamMaker(ally_carry),
            fit_score: 96,
            timing: None,
        };
    }
    // TankSupport: roam/peel kits favor Solstice Sleigh into lower dive, otherwise Celestial.
    let prefers_sleigh = matches!(champ_key, 497 | 53 | 432 | 201 | 44 | 223 | 57);
    if (prefers_sleigh && threats.burst_dive < 50)
        || (threats.burst_dive < 30 && ally_carry.is_some())
    {
        return RecommendedItem {
            id: 3876, // Solstice Sleigh
            kind: BuildSlotKind::SupportQuest,
            reason: BuildReason::SupportQuestSolstice(ally_carry),
            fit_score: 95,
            timing: None,
        };
    }
    RecommendedItem {
        id: 3869, // Celestial Opposition
        kind: BuildSlotKind::SupportQuest,
        reason: BuildReason::SupportQuestCelestial(threats.top_diver),
        fit_score: 96,
        timing: None,
    }
}

impl Draft {
    pub fn recommend_build(
        &self,
        blue: bool,
        role: Role,
        champ_id: usize,
        core_sample: Option<&CoreBuildSample>,
    ) -> MatchBuild {
        self.recommend_build_variant(blue, role, champ_id, BuildVariant::Primary, core_sample)
    }

    pub fn recommend_build_variant(
        &self,
        blue: bool,
        role: Role,
        champ_id: usize,
        variant: BuildVariant,
        core_sample: Option<&CoreBuildSample>,
    ) -> MatchBuild {
        let alt_info = champion_alternate_variant(champ_id, role);
        let variant_labels = alt_info.as_ref().map(|(p, a, _)| (*p, *a));
        let (effective_variant, mut base_spec) = match (variant, alt_info) {
            (BuildVariant::Alternate, Some((_, _, alt_spec))) => {
                (BuildVariant::Alternate, alt_spec)
            }
            _ => (BuildVariant::Primary, champion_role_spec(champ_id, role)),
        };
        let skill_order = champion_skill_order(champ_id, role);
        let champ_key = CHAMPIONS[champ_id].key;
        let enemy_profile = self.analyze_team(!blue);
        let ally_profile = self.analyze_team(blue);
        let my_slot = role.slot(blue);
        let mut ally_enchanter: Option<usize> = None;
        let mut ally_ap_carry: Option<usize> = None;
        let mut ally_as_carry: Option<usize> = None;
        let mut ally_anti_heal_carrier: Option<usize> = None;
        let mut ally_other_frontline = 0u8;
        let bot_slot = Role::Bottom.slot(blue);
        for (slot, pick) in self.picks().iter().enumerate() {
            if slot == my_slot || (slot < 5) != blue {
                continue;
            }
            if let Some(aid) = *pick {
                let ap = champion_profile(aid);
                if ap.tags.has(ENCHANTER) && ally_enchanter.is_none() {
                    ally_enchanter = Some(aid);
                }
                if ap.ap >= 65 && ap.damage_weight() >= 3 && ally_ap_carry.is_none() {
                    ally_ap_carry = Some(aid);
                }
                if (ap.tags.has(CRIT_AUTO) || ap.tags.has(HYPERCARRY))
                    && (slot == bot_slot || ally_as_carry.is_none())
                {
                    ally_as_carry = Some(aid);
                }
                if is_aoe_gw_carrier(CHAMPIONS[aid].key) && ally_anti_heal_carrier.is_none() {
                    ally_anti_heal_carrier = Some(aid);
                }
                if ap.frontline >= 2 {
                    ally_other_frontline += 1;
                }
            }
        }
        let ally_carry = ally_as_carry
            .or(ally_ap_carry)
            .or_else(|| self.picks()[bot_slot].filter(|&id| id != champ_id));
        let ally_frontline_thin = ally_other_frontline <= 1;
        let solo_frontline = ally_profile.picked >= 3 && ally_other_frontline == 0;
        let ally_engage_low = ally_profile.picked >= 3 && ally_profile.engage < 35;
        let ally_needs_ap = ally_profile.picked >= 3 && ally_profile.ad_pct >= 72;
        let enemies: Vec<usize> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| if (slot < 5) != blue { *pick } else { None })
            .collect();
        let enemy_laner = self.picks()[role.slot(!blue)];
        let my_prof = champion_profile(champ_id);
        let matchup = enemy_laner.map(|opponent| {
            let op = champion_profile(opponent);
            let (ally_partner, enemy_partner) = match role {
                Role::Bottom => (
                    self.picks()[Role::Support.slot(blue)],
                    self.picks()[Role::Support.slot(!blue)],
                ),
                Role::Support => (
                    self.picks()[Role::Bottom.slot(blue)],
                    self.picks()[Role::Bottom.slot(!blue)],
                ),
                _ => (None, None),
            };
            let threat = if op.tags.has(POKE) {
                MatchupThreat::HeavyPoke
            } else if op.tags.has(SUSTAIN_HEAL) {
                MatchupThreat::HeavySustain
            } else if op.dive >= 3 || (op.early == 3 && op.ad >= 60) {
                MatchupThreat::EarlyAllIn
            } else if op.frontline >= 3 {
                MatchupThreat::FrontlineTank
            } else if op.engage >= 3 && op.cc >= 2 {
                MatchupThreat::HardEngageCc
            } else if op.late == 3 {
                MatchupThreat::ScalingCarry
            } else {
                MatchupThreat::EvenSkill
            };
            MatchupBrief {
                opponent,
                ally_partner,
                enemy_partner,
                threat,
                range_disadvantage: op.range > my_prof.range + 1,
                enemy_early_stronger: op.early > my_prof.early,
            }
        });

        // --- 1. Quantitative 5-Enemy Threat Vector ---
        let mut armor_raw = 0i32;
        let mut hp_raw = 0i32;
        let mut heal_raw = 0i32;
        let mut shield_raw = 0i32;
        let mut dive_raw = 0i32;
        let mut crit_raw = 0i32;
        let mut red_cc_raw = 0i32;
        let mut ku_cc_raw = 0i32;

        let mut top_tank = None;
        let mut top_healer = None;
        let mut top_diver = None;
        let mut top_ap = None;
        let mut top_crit = None;
        let mut top_shielder = None;
        let mut suppression = None;
        let mut enemy_poke = Vec::new();
        let mut enemy_reducible_cc = Vec::new();
        let mut enemy_knockups = Vec::new();
        let lane_is_ap = enemy_laner.is_some_and(|e| champion_profile(e).ap >= 65);
        let lane_is_ad = enemy_laner.is_some_and(|e| champion_profile(e).ad >= 65);
        let lane_is_crit = enemy_laner.is_some_and(|e| champion_profile(e).tags.has(CRIT_AUTO));
        let lane_is_as_duelist = enemy_laner.is_some_and(|e| is_as_auto_duelist(CHAMPIONS[e].key));
        let mut lane_healer: Option<usize> = None;
        let mut lane_healer_is_direct_opp = false;
        let mut lane_healer_is_auto = false;
        let enemy_jg = self.picks()[Role::Jungle.slot(!blue)];
        let enemy_partner = match role {
            Role::Bottom => self.picks()[Role::Support.slot(!blue)],
            Role::Support => self.picks()[Role::Bottom.slot(!blue)],
            _ => None,
        };

        for &eid in &enemies {
            let ep = champion_profile(eid);
            let ekey = CHAMPIONS[eid].key;
            let in_my_lane = Some(eid) == enemy_laner || Some(eid) == enemy_partner;
            if ep.frontline >= 2 {
                armor_raw += i32::from(ep.frontline) * 18;
                hp_raw += i32::from(ep.frontline) * 16;
                if ep.frontline >= 3 || top_tank.is_none() {
                    top_tank = Some(eid);
                }
            } else if ep.frontline == 1 {
                hp_raw += 12;
            }
            let spell_heal = is_mega_spell_healer(ekey);
            let auto_heal = is_mega_auto_healer(ekey);
            let sustain_heal = is_lifesteal_or_sustain_healer(ekey) || ep.tags.has(SUSTAIN_HEAL);
            if spell_heal || auto_heal || sustain_heal {
                let amt = if spell_heal {
                    48
                } else if auto_heal {
                    46
                } else if in_my_lane {
                    34
                } else {
                    24
                };
                heal_raw += amt;
                if in_my_lane {
                    heal_raw += 22; // Direct lane sustain amplification
                    lane_healer = Some(eid);
                    if Some(eid) == enemy_laner {
                        lane_healer_is_direct_opp = true;
                    }
                    lane_healer_is_auto = is_auto_attack_healer(ekey);
                    top_healer = Some(eid);
                } else if top_healer.is_none() {
                    top_healer = Some(eid);
                }
            }
            if ep.tags.has(HEAVY_SHIELDS) {
                shield_raw += 28;
                if top_shielder.is_none() {
                    top_shielder = Some(eid);
                }
            }
            if ep.dive >= 3 {
                dive_raw += 34;
                if top_diver.is_none() {
                    top_diver = Some(eid);
                }
            } else if ep.dive == 2 {
                dive_raw += 14;
            }
            if ep.tags.has(CRIT_AUTO) || is_as_auto_duelist(ekey) {
                if ep.tags.has(CRIT_AUTO) {
                    crit_raw += 34;
                }
                if Some(eid) == enemy_laner {
                    crit_raw += 24;
                }
                if top_crit.is_none() || Some(eid) == enemy_laner {
                    top_crit = Some(eid);
                }
            }
            if ep.ap >= 65 && top_ap.is_none() {
                top_ap = Some(eid);
            }
            if ep.tags.has(SUPPRESSION) && suppression.is_none() {
                suppression = Some(eid);
            }
            if ep.tags.has(POKE) {
                enemy_poke.push(eid);
            }
            if ep.tags.has(KNOCKUP) {
                ku_cc_raw += 30;
                enemy_knockups.push(eid);
            } else if ep.cc >= 2 && !ep.tags.has(SUPPRESSION) {
                // Pure Suppression is QSS-only (not reduced by Tenacity or Cleanse).
                red_cc_raw += i32::from(ep.cc) * 20;
                enemy_reducible_cc.push(eid);
            }
        }

        let threats = EnemyThreatSummary {
            armor_stack: clamp_u8(armor_raw),
            hp_stack: clamp_u8(hp_raw),
            healing: clamp_u8(heal_raw),
            shields: clamp_u8(shield_raw),
            burst_dive: clamp_u8(dive_raw),
            ap_share: enemy_profile.ap_pct,
            ad_share: enemy_profile.ad_pct,
            crit_auto: clamp_u8(crit_raw),
            reducible_cc: clamp_u8(red_cc_raw),
            knockup_cc: clamp_u8(ku_cc_raw),
            suppression,
            top_tank,
            top_healer,
            top_diver,
            top_ap,
            top_crit,
            top_shielder,
        };

        let heavy_ap = enemy_profile.picked >= 3 && threats.ap_share >= 55;
        let heavy_tanks = threats.armor_stack >= 45;
        let knockup_note = if enemy_knockups.len() >= 2 && enemy_reducible_cc.len() <= 1 {
            Some(enemy_knockups[0])
        } else {
            None
        };

        // --- 2. Core Items (1-2) — live Match-V5 sample overrides offline baseline ---
        let mut observed_games = 0u32;
        let mut keystone = base_spec.keystone;
        let mut keystone_override: Option<u32> = None;
        let mut sec_tree_override: Option<u32> = None;
        let mut preferred_third = base_spec.preferred_third;
        let mut sample_boot: Option<u32> = None;
        let flex_more_durable = base_spec.flex_core.is_some_and(|fc| {
            let cur_hp = item_stats(base_spec.core[0]).hp + item_stats(base_spec.core[1]).hp;
            let flex_hp = item_stats(fc[0]).hp + item_stats(fc[1]).hp;
            flex_hp > cur_hp
        });
        let (core_ids, core_reason) = if let Some(obs) = (effective_variant
            == BuildVariant::Primary)
            .then_some(core_sample)
            .flatten()
            .and_then(|s| s.get(champ_id, role))
            .filter(|o| {
                o.games >= 5 && item_info(o.item1).is_some() && item_info(o.item2).is_some()
            }) {
            observed_games = obs.games;
            if let Some(ks) = Keystone::from_perk_id(obs.keystone) {
                keystone = ks;
                keystone_override = Some(obs.keystone);
            }
            if obs.sec_tree != 0 {
                sec_tree_override = Some(obs.sec_tree);
            }
            if obs.item3 != 0 && item_info(obs.item3).is_some() {
                preferred_third = Some(obs.item3);
            }
            if obs.boots != 0 && item_info(obs.boots).is_some() {
                sample_boot = Some(obs.boots);
            }
            (
                [obs.item1, obs.item2],
                BuildReason::CoreFromMatchSample(obs.games),
            )
        } else if effective_variant == BuildVariant::Primary
            && ally_needs_ap
            && matches!(champ_key, 106 | 24 | 96 | 29)
            && let Some((_, _, alt_spec)) = alt_info
        {
            base_spec = alt_spec;
            preferred_third = alt_spec.preferred_third;
            keystone = alt_spec.keystone;
            (alt_spec.core, BuildReason::CoreAdaptedAllyNeedsAp)
        } else if (base_spec.archetype.is_tank() || matches!(champ_key, 39 | 106 | 75)) && heavy_ap
        {
            (
                base_spec.flex_core.unwrap_or(base_spec.core),
                BuildReason::CoreAdaptedVsAp,
            )
        } else if (matches!(
            base_spec.archetype,
            BuildArchetype::TankArmor | BuildArchetype::TankMr
        ) || matches!(champ_key, 39 | 106 | 75))
            && role != Role::Support
            && lane_is_ap
            && threats.ap_share >= 35
            && let Some(opp) = enemy_laner
            && let Some(fc) = base_spec.flex_core
        {
            (fc, BuildReason::CoreAdaptedVsLaneAp(opp))
        } else if base_spec.archetype == BuildArchetype::TankMr
            && enemy_profile.picked >= 3
            && threats.ad_share >= 65
            && let Some(fc) = base_spec.flex_core
        {
            (fc, BuildReason::CoreAdaptedVsAd)
        } else if solo_frontline
            && base_spec.archetype == BuildArchetype::AdBruiser
            && flex_more_durable
            && let Some(fc) = base_spec.flex_core
        {
            (fc, BuildReason::CoreAdaptedSoloFrontline)
        } else if heavy_tanks
            && base_spec.archetype == BuildArchetype::ApBurst
            && base_spec.flex_core.is_some()
        {
            (
                base_spec.flex_core.unwrap_or(base_spec.core),
                BuildReason::CoreAdaptedVsTanks,
            )
        } else {
            (base_spec.core, BuildReason::ChampionCorePath)
        };

        // Zero-Waste Resist Core Guard (never override live Match-V5 core samples)
        let drop_mr = (enemy_profile.picked >= 3 && threats.ap_share < 24)
            || (enemy_laner.is_some() && !lane_is_ap && threats.ap_share < 22);
        let drop_armor = (enemy_profile.picked >= 3 && threats.ad_share < 26)
            || (lane_is_ap && threats.ap_share >= 50 && base_spec.archetype.is_tank());
        let core_ids = if observed_games == 0 {
            adapt_core_resists(
                core_ids,
                base_spec.archetype,
                base_spec.kit_flags,
                drop_mr,
                drop_armor,
            )
        } else {
            core_ids
        };
        if let Some(p3) = preferred_third
            && ((drop_mr && is_pure_mr_item(p3)) || (drop_armor && is_pure_armor_item(p3)))
        {
            preferred_third = None;
        }

        let core = [
            RecommendedItem {
                id: core_ids[0],
                kind: BuildSlotKind::Core,
                reason: core_reason,
                fit_score: 96,
                timing: None,
            },
            RecommendedItem {
                id: core_ids[1],
                kind: BuildSlotKind::Core,
                reason: core_reason,
                fit_score: 94,
                timing: None,
            },
        ];

        // --- 3. Reactive Boots (respecting knockups vs Tenacity) ---
        let arch_default_boot = match base_spec.archetype {
            BuildArchetype::CritAdc | BuildArchetype::OnHitAdc => 3006, // Berserker's Greaves
            BuildArchetype::ApBurst
            | BuildArchetype::ApBurn
            | BuildArchetype::ApBruiser
            | BuildArchetype::ApAssassin
            | BuildArchetype::ApSupport => 3020, // Sorcerer's Shoes
            BuildArchetype::Enchanter | BuildArchetype::CasterAdc => 3158, // Ionian Boots
            BuildArchetype::TankArmor | BuildArchetype::TankMr | BuildArchetype::TankSupport => {
                3047
            } // Plated Steelcaps
            BuildArchetype::AdBruiser
            | BuildArchetype::AdJuggernaut
            | BuildArchetype::AdAssassin => 3009, // Boots of Swiftness
        };
        let default_boot = sample_boot
            .or(base_spec.preferred_boots)
            .unwrap_or(arch_default_boot);
        let boots = if (threats.crit_auto >= 60
            || (enemy_profile.picked >= 3 && threats.ad_share >= 62 && threats.top_crit.is_some())
            || ((lane_is_crit || lane_is_as_duelist)
                && !heavy_ap
                && threats.reducible_cc < 60
                && matches!(
                    base_spec.archetype,
                    BuildArchetype::TankArmor
                        | BuildArchetype::TankMr
                        | BuildArchetype::AdBruiser
                        | BuildArchetype::AdJuggernaut
                        | BuildArchetype::ApBruiser
                )))
            && (base_spec.archetype.is_tank()
                || matches!(
                    base_spec.archetype,
                    BuildArchetype::AdBruiser
                        | BuildArchetype::AdJuggernaut
                        | BuildArchetype::ApBruiser
                )
                || (matches!(champ_key, 360 | 895 | 157 | 777 | 104)
                    && threats.ad_share >= 65
                    && threats.crit_auto >= 55))
        {
            RecommendedItem {
                id: 3047,
                kind: BuildSlotKind::Boots,
                reason: BuildReason::SteelcapsVsAutoAd(
                    threats.top_crit.or(threats.top_tank).unwrap_or(champ_id),
                ),
                fit_score: 92,
                timing: None,
            }
        } else if threats.reducible_cc >= 40
            && (enemy_reducible_cc.len() >= 2 || heavy_ap)
            && !(matches!(
                base_spec.archetype,
                BuildArchetype::CritAdc | BuildArchetype::OnHitAdc
            ) && !matches!(champ_key, 360 | 895 | 157 | 777 | 23 | 235)
                && !(threats.reducible_cc >= 70 && heavy_ap))
            && !(matches!(
                base_spec.archetype,
                BuildArchetype::Enchanter | BuildArchetype::ApSupport
            ) && !(heavy_ap && threats.reducible_cc >= 60))
            && !(base_spec.archetype == BuildArchetype::TankSupport
                && base_spec.preferred_boots == Some(3009)
                && threats.reducible_cc < 50)
        {
            RecommendedItem {
                id: 3111,
                kind: BuildSlotKind::Boots,
                reason: BuildReason::MercsVsHardCc(enemy_reducible_cc[0]),
                fit_score: 90,
                timing: None,
            }
        } else if knockup_note.is_some()
            && matches!(
                base_spec.archetype,
                BuildArchetype::AdBruiser
                    | BuildArchetype::AdJuggernaut
                    | BuildArchetype::ApBruiser
                    | BuildArchetype::TankArmor
            )
        {
            RecommendedItem {
                id: 3047,
                kind: BuildSlotKind::Boots,
                reason: BuildReason::KnockupsIgnoreTenacity(enemy_knockups[0]),
                fit_score: 88,
                timing: None,
            }
        } else {
            RecommendedItem {
                id: default_boot,
                kind: BuildSlotKind::Boots,
                reason: BuildReason::OffensiveBootsDefault,
                fit_score: 85,
                timing: None,
            }
        };

        // --- 4. Early Component Alerts (timing + ally anti-duplication) ---
        let mut early_alerts = Vec::new();
        let skip_early_gw_for_ally = ally_anti_heal_carrier.is_some()
            && threats.healing < 72
            && lane_healer.is_none()
            && matches!(
                base_spec.archetype,
                BuildArchetype::CritAdc
                    | BuildArchetype::OnHitAdc
                    | BuildArchetype::CasterAdc
                    | BuildArchetype::ApBurst
                    | BuildArchetype::AdAssassin
                    | BuildArchetype::ApAssassin
            );
        if (threats.healing >= 44 || lane_healer.is_some())
            && !skip_early_gw_for_ally
            && let Some(healer) = lane_healer.or(threats.top_healer)
        {
            let hkey = CHAMPIONS[healer].key;
            let healer_is_auto = is_auto_attack_healer(hkey);
            let healer_is_ad = champion_profile(healer).ad >= 60;
            let tanky_bramble_user = base_spec.archetype.is_tank()
                || (base_spec.archetype == BuildArchetype::ApBruiser
                    && (base_spec.kit_flags & KIT_MELEE) != 0)
                || matches!(
                    champ_key,
                    106 | 122 | 875 | 86 | 82 | 75 | 6 | 420 | 48 | 2 | 19 | 233
                );
            let gw_id = if tanky_bramble_user
                && (healer_is_auto || (base_spec.archetype.is_tank() && healer_is_ad))
            {
                3076 // Bramble Vest (800g) — optimal vs auto-attack healers on frontline
            } else if base_spec.archetype.is_ap()
                || base_spec.archetype == BuildArchetype::Enchanter
            {
                3916 // Oblivion Orb (800g)
            } else if base_spec.archetype.is_tank() {
                3076 // Bramble Vest (800g)
            } else {
                3123 // Executioner's Calling (800g) — proactive vs spell healers & on AD fighters
            };
            push_unique_alert(
                &mut early_alerts,
                &core_ids,
                RecommendedItem {
                    id: gw_id,
                    kind: BuildSlotKind::EarlyAlert,
                    reason: BuildReason::AntiHealComponent(healer),
                    fit_score: 90,
                    timing: Some(if lane_healer_is_direct_opp {
                        BuyTiming::BeforeSlot1
                    } else {
                        BuyTiming::AfterSlot1
                    }),
                },
            );
        }
        if let Some(sup) = threats.suppression
            && !base_spec.archetype.is_tank()
            && base_spec.archetype != BuildArchetype::Enchanter
        {
            push_unique_alert(
                &mut early_alerts,
                &core_ids,
                RecommendedItem {
                    id: 3140, // Quicksilver Sash (1300g)
                    kind: BuildSlotKind::EarlyAlert,
                    reason: BuildReason::QssVsSuppression(sup),
                    fit_score: 94,
                    timing: Some(BuyTiming::AfterSlot1),
                },
            );
        } else if heavy_ap
            && base_spec.archetype.is_ad()
            && let Some(ap_threat) = threats.top_ap
        {
            push_unique_alert(
                &mut early_alerts,
                &core_ids,
                RecommendedItem {
                    id: 3155, // Hexdrinker (1300g)
                    kind: BuildSlotKind::EarlyAlert,
                    reason: BuildReason::HexdrinkerVsApBurst(ap_threat),
                    fit_score: 84,
                    timing: Some(if lane_is_ap {
                        BuyTiming::BeforeSlot1
                    } else {
                        BuyTiming::AfterSlot1
                    }),
                },
            );
        }
        if lane_is_crit
            && threats.crit_auto >= 55
            && (base_spec.archetype.is_tank()
                || base_spec.archetype == BuildArchetype::AdJuggernaut)
            && let Some(opp) = enemy_laner
        {
            push_unique_alert(
                &mut early_alerts,
                &core_ids,
                RecommendedItem {
                    id: 3082, // Warden's Mail (1000g)
                    kind: BuildSlotKind::EarlyAlert,
                    reason: BuildReason::WardensVsCritLaner(opp),
                    fit_score: 88,
                    timing: Some(BuyTiming::BeforeSlot1),
                },
            );
        }
        if heavy_ap
            && item_stats(core_ids[0]).mr == 0
            && (base_spec.archetype.is_tank()
                || matches!(
                    base_spec.archetype,
                    BuildArchetype::AdBruiser
                        | BuildArchetype::AdJuggernaut
                        | BuildArchetype::ApBruiser
                ))
            && let Some(ap_threat) = threats.top_ap
        {
            push_unique_alert(
                &mut early_alerts,
                &core_ids,
                RecommendedItem {
                    id: 1057, // Negatron Cloak (850g)
                    kind: BuildSlotKind::EarlyAlert,
                    reason: BuildReason::NegatronVsHeavyAp(ap_threat),
                    fit_score: 84,
                    timing: Some(BuyTiming::AfterBoots),
                },
            );
        }

        // --- 5. Sequential Multi-Axis Slot Optimizer (3rd -> 4th -> 5th) ---
        let mut used_ids = vec![core_ids[0], core_ids[1]];
        let mut used_groups = 0u16;
        let mut defensive_count = 0u8;
        let mut anti_heal_covered = false;
        let mut armor_pen_covered = false;
        let mut magic_pen_covered = false;
        for &cid in &core_ids {
            if let Some(m) = item_meta(cid) {
                used_groups |= m.groups;
                if (m.traits & IT_DEFENSIVE) != 0 && !base_spec.archetype.is_tank() {
                    defensive_count += 1;
                }
                if (m.traits & IT_ANTI_HEAL) != 0 {
                    anti_heal_covered = true;
                }
                if (m.traits & IT_ARMOR_PEN) != 0 {
                    armor_pen_covered = true;
                }
                if (m.traits & IT_MAGIC_PEN) != 0 {
                    magic_pen_covered = true;
                }
            }
        }

        let is_kaisa = champ_key == 145;
        let score_candidate = |m: &crate::item_meta::ItemMeta,
                               built_ids: &[u32],
                               slot_num: usize,
                               def_cnt: u8,
                               ah_cov: bool,
                               ap_cov: bool,
                               mp_cov: bool|
         -> (i32, BuildSlotKind, BuildReason) {
            let item_gold = item_info(m.id).map_or(0, |it| it.gold);
            let mut score = i32::from(m.base_power)
                + archetype_stat_affinity(
                    base_spec.archetype.arch_bit(),
                    item_stats(m.id),
                    item_gold,
                    threats.ad_share,
                    threats.ap_share,
                );
            let mut best_weight = 10i32;
            let mut kind = BuildSlotKind::Scaling;
            let mut reason = BuildReason::ScalingCapstone;

            // Mechanical item-to-item synergy matrix based on already-built slots
            let (syn_delta, syn_anchor) = item_synergy_bonus(m.id, built_ids);
            score += syn_delta;
            if syn_delta >= 12
                && syn_delta > best_weight
                && let Some(anchor) = syn_anchor
            {
                best_weight = syn_delta;
                kind = BuildSlotKind::Scaling;
                reason = BuildReason::ItemSynergy(anchor);
            }

            // Slot-timing curve discipline & rush-item decay
            if (m.traits & IT_RUSH_CORE) != 0 {
                if slot_num >= 1 {
                    score -= 30; // Never recommend early rush/waveclear cores as 5th/6th items
                } else if preferred_third != Some(m.id) {
                    score -= 16;
                }
            }
            if matches!(champ_key, 157 | 777) && (m.traits & IT_CRIT) != 0 {
                let built_crit: u16 = built_ids
                    .iter()
                    .map(|&bid| {
                        let st = item_stats(bid);
                        u16::from(if bid == 3032 && st.crit == 0 {
                            25
                        } else {
                            st.crit
                        })
                    })
                    .sum();
                if built_crit >= 50 {
                    score -= 65; // Yasuo/Yone hit 100% crit on 2 items; prefer fighter/defensive capstones
                }
            }
            if slot_num == 0 {
                if !base_spec.archetype.is_tank()
                    && role != Role::Support
                    && (m.traits & IT_DEFENSIVE) != 0
                    && threats.burst_dive < 62
                    && preferred_third != Some(m.id)
                {
                    score -= 12; // Protect carry 3rd-item DPS spike
                }
                if (!ap_cov && !mp_cov)
                    && threats.armor_stack >= 65
                    && (m.traits & (IT_ARMOR_PEN | IT_MAGIC_PEN)) != 0
                {
                    score += 10;
                }
            } else if (slot_num == 1
                && (!ap_cov && !mp_cov)
                && threats.armor_stack >= 42
                && (m.traits & (IT_ARMOR_PEN | IT_MAGIC_PEN)) != 0)
                || (slot_num >= 2 && def_cnt == 0 && (m.traits & IT_DEFENSIVE) != 0)
            {
                score += 8;
            }
            // Late-slot % Pen baseline for carries (level-16 base resists)
            if slot_num >= 1
                && !ap_cov
                && !mp_cov
                && matches!(
                    base_spec.archetype,
                    BuildArchetype::CritAdc
                        | BuildArchetype::OnHitAdc
                        | BuildArchetype::CasterAdc
                        | BuildArchetype::AdAssassin
                        | BuildArchetype::ApBurst
                        | BuildArchetype::ApBurn
                        | BuildArchetype::ApAssassin
                )
                && (m.traits & (IT_ARMOR_PEN | IT_MAGIC_PEN)) != 0
            {
                score += 12;
            }
            // Magic Pen specialization (Cryptbloom vs Void Staff vs Bloodletter's)
            if !mp_cov {
                if (m.id == 3137
                    && matches!(
                        champ_key,
                        61 | 103 | 910 | 147 | 163 | 800 | 893 | 127 | 518 | 34 | 268 | 25 | 99
                    ))
                    || (m.id == 3135
                        && matches!(
                            champ_key,
                            134 | 7 | 28 | 84 | 55 | 101 | 142 | 112 | 45 | 105
                        ))
                {
                    score += 10;
                } else if m.id == 8010
                    && matches!(
                        champ_key,
                        82 | 50 | 68 | 876 | 63 | 143 | 69 | 27 | 887 | 136 | 30 | 77 | 32
                    )
                {
                    score += 12;
                }
            }
            // On-Hit late-slot defensive intelligence (Wit's End / Terminus -> Jak'Sho)
            if !is_kaisa && base_spec.archetype == BuildArchetype::OnHitAdc && slot_num >= 1 {
                if m.id == 3091 && threats.ap_share >= 35 {
                    score += 16;
                    if 16 > best_weight {
                        best_weight = 16;
                        kind = BuildSlotKind::AntiAp;
                        reason = BuildReason::AntiApDefense(threats.top_ap.unwrap_or(enemies[0]));
                    }
                } else if m.id == 6665 && built_ids.contains(&3302) {
                    score += 10; // LCK/Worlds Terminus + Jak'Sho pairing
                }
            }

            // Signature champion 3rd-item power spike (e.g. Kai'Sa Nashor's, Crit IE, Ahri Deathcap)
            if preferred_third == Some(m.id) {
                let bonus = if slot_num == 0 { 88 } else { 24 };
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    if is_kaisa && m.id == 3115 {
                        kind = BuildSlotKind::Evolve;
                        reason = BuildReason::TripleEvolveSpike;
                    } else if m.id == 3031 {
                        kind = BuildSlotKind::Core;
                        reason = BuildReason::CritPowerSpike;
                    } else {
                        kind = BuildSlotKind::Scaling;
                        reason = BuildReason::ScalingCapstone;
                    }
                }
            }

            // Champion/role-specific Season 16 meta item pool affinity
            if base_spec.preferred_pool.contains(&m.id) {
                score += 18;
            }

            // Armor Pen vs Frontline (plus Mortal Reminder synergy when enemy heals!)
            if !ap_cov && threats.armor_stack >= 42 && (m.traits & IT_ARMOR_PEN) != 0 {
                let tank = threats.top_tank.unwrap_or(enemies[0]);
                let mut bonus = 24 + i32::from(threats.armor_stack / 5);
                if m.id == 3033 && threats.healing >= 35 {
                    bonus += 14;
                    score += bonus;
                    if bonus > best_weight {
                        best_weight = bonus;
                        kind = BuildSlotKind::ArmorPen;
                        reason = BuildReason::MortalReminderVsTanksHeal(
                            tank,
                            threats.top_healer.unwrap_or(tank),
                        );
                    }
                } else {
                    if is_kaisa && m.id == 3302 {
                        bonus += 18;
                    }
                    score += bonus;
                    if bonus > best_weight {
                        best_weight = bonus;
                        kind = BuildSlotKind::ArmorPen;
                        reason = BuildReason::ArmorPenVsFrontline(tank);
                    }
                }
            }

            // Magic Pen vs Frontline (AP carries)
            if !mp_cov
                && threats.armor_stack >= 42
                && (m.traits & IT_MAGIC_PEN) != 0
                && base_spec.archetype.is_ap()
            {
                let tank = threats.top_tank.unwrap_or(enemies[0]);
                let bonus = 24 + i32::from(threats.armor_stack / 5);
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::MagicPen;
                    reason = BuildReason::MagicPenVsFrontline(tank);
                }
            }

            // HP Shred vs HP-stacking tanks
            if threats.hp_stack >= 55 && (m.traits & IT_HP_SHRED) != 0 {
                let tank = threats.top_tank.unwrap_or(enemies[0]);
                let bonus = 16;
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::ArmorPen;
                    reason = BuildReason::HpShredVsStackers(tank);
                }
            }

            // Anti-Heal when team needs healing cut (stronger vs direct lane healer)
            if !ah_cov
                && (threats.healing >= 44 || lane_healer.is_some())
                && (m.traits & IT_ANTI_HEAL) != 0
            {
                let healer = lane_healer.or(threats.top_healer).unwrap_or(enemies[0]);
                let mut bonus = 28 + i32::from(threats.healing / 5);
                if lane_healer.is_some() {
                    bonus += 14;
                    if lane_healer_is_auto
                        && m.id == 3075
                        && (base_spec.archetype.is_tank()
                            || matches!(
                                base_spec.archetype,
                                BuildArchetype::AdBruiser
                                    | BuildArchetype::AdJuggernaut
                                    | BuildArchetype::ApBruiser
                            ))
                    {
                        bonus += 10; // Thornmail dominates vs auto-attack healers in lane
                    }
                } else if ally_anti_heal_carrier.is_some()
                    && threats.healing < 72
                    && m.id != 3033
                    && !base_spec.archetype.is_tank()
                    && role != Role::Support
                {
                    bonus -= 14;
                }
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::AntiHeal;
                    reason = BuildReason::AntiHealComponent(healer);
                }
            }

            // Anti-Dive survival (prefer Zhonya's on Hybrid AP Kai'Sa & AP carries!)
            let dive_threshold = if base_spec.archetype == BuildArchetype::Enchanter {
                54
            } else {
                34
            };
            if threats.burst_dive >= dive_threshold && (m.traits & IT_ANTI_DIVE) != 0 {
                let diver = threats.top_diver.unwrap_or(enemies[0]);
                let mut bonus = if slot_num == 0 && !base_spec.archetype.is_tank() {
                    10
                } else {
                    24 + i32::from(threats.burst_dive / 6)
                };
                if (base_spec.kit_flags & KIT_HYBRID_AP) != 0 && m.id == 3157 {
                    bonus += 24;
                } else if is_kaisa && m.id == 3026 {
                    bonus -= 16; // Prefer Zhonya's over GA on Hybrid Kai'Sa
                }
                if def_cnt >= 1 && !base_spec.archetype.is_tank() {
                    bonus -= 18;
                }
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::AntiDive;
                    reason = BuildReason::AntiDiveSurvival(diver);
                }
            }

            // Anti-AP / MR adaptation
            if heavy_ap && (m.traits & IT_ANTI_AP) != 0 {
                let ap_e = threats.top_ap.unwrap_or(enemies[0]);
                let mut bonus = 22;
                if base_spec.archetype.is_tank() {
                    bonus += 16;
                }
                if (base_spec.kit_flags & KIT_SELF_HEALER) != 0
                    && (m.traits & IT_SELF_HEAL_AMP) != 0
                {
                    bonus += 16;
                    score += bonus;
                    if bonus > best_weight {
                        best_weight = bonus;
                        kind = BuildSlotKind::AntiAp;
                        reason = BuildReason::SelfHealSynergy(ap_e);
                    }
                } else {
                    score += bonus;
                    if bonus > best_weight {
                        best_weight = bonus;
                        kind = BuildSlotKind::AntiAp;
                        reason = BuildReason::AntiApDefense(ap_e);
                    }
                }
            }

            // Zero-Waste Resist Guard: strongly penalize pure MR vs full-AD and pure Armor vs full-AP
            if is_pure_mr_item(m.id) && threats.ap_share < 22 && !lane_is_ap {
                score -= 90;
            }
            if is_pure_armor_item(m.id) && threats.ad_share < 22 && !lane_is_ad {
                score -= 90;
            }

            // Anti-Crit & Anti-AS for Tanks / Bruisers / Juggernauts / Melee AP Bruisers
            if threats.crit_auto >= 55
                && (base_spec.archetype.is_tank()
                    || matches!(
                        base_spec.archetype,
                        BuildArchetype::AdBruiser | BuildArchetype::AdJuggernaut
                    )
                    || (base_spec.archetype == BuildArchetype::ApBruiser
                        && (base_spec.kit_flags & KIT_MELEE) != 0))
            {
                let crit_e = threats.top_crit.unwrap_or(enemies[0]);
                if (m.traits & IT_ANTI_CRIT) != 0 {
                    let bonus = 28;
                    score += bonus;
                    if bonus > best_weight {
                        best_weight = bonus;
                        kind = BuildSlotKind::AntiCrit;
                        reason = BuildReason::AntiCritDefense(crit_e);
                    }
                } else if (m.traits & IT_ANTI_AS) != 0 {
                    score += if lane_is_as_duelist { 24 } else { 18 };
                }
            }

            // Anti-Shield vs heavy shield comps
            if threats.shields >= 50 && (m.traits & IT_ANTI_SHIELD) != 0 {
                let sh = threats.top_shielder.unwrap_or(enemies[0]);
                let bonus = if base_spec.archetype == BuildArchetype::AdAssassin {
                    28
                } else {
                    14
                };
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::AntiShield;
                    reason = BuildReason::AntiShieldVsShielders(sh);
                }
            }

            // Suppression QSS upgrade (Mikael's Blessing does not cleanse suppression)
            if let Some(sup) = threats.suppression
                && (m.traits & IT_QSS) != 0
                && m.id != 3222
                && !base_spec.archetype.is_tank()
            {
                let bonus = 30;
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::AntiSuppression;
                    reason = BuildReason::QssVsSuppression(sup);
                }
            }

            // Support-specific both-teams synergy scoring
            if role == Role::Support {
                if base_spec.archetype == BuildArchetype::Enchanter
                    && m.id == 3504
                    && let Some(carry) = ally_as_carry
                {
                    let bonus = 34;
                    score += bonus;
                    if bonus > best_weight || reason == BuildReason::ScalingCapstone {
                        best_weight = bonus;
                        kind = BuildSlotKind::Scaling;
                        reason = BuildReason::SupportArdentSynergy(carry);
                    }
                }
                if base_spec.archetype == BuildArchetype::Enchanter
                    && m.id == 6616
                    && let Some(ap_ally) = ally_ap_carry
                {
                    let bonus = 32;
                    score += bonus;
                    if bonus > best_weight || reason == BuildReason::ScalingCapstone {
                        best_weight = bonus;
                        kind = BuildSlotKind::Scaling;
                        reason = BuildReason::SupportStaffSynergy(ap_ally);
                    }
                }
                if matches!(
                    base_spec.archetype,
                    BuildArchetype::Enchanter | BuildArchetype::TankSupport
                ) && m.id == 3222
                    && threats.reducible_cc >= 40
                    && !enemy_reducible_cc.is_empty()
                    && ally_carry.is_some()
                {
                    let bonus = 30 + i32::from(threats.reducible_cc / 6);
                    score += bonus;
                    if bonus > best_weight || reason == BuildReason::ScalingCapstone {
                        best_weight = bonus;
                        kind = BuildSlotKind::AntiSuppression;
                        reason = BuildReason::SupportMikaelsVsCc(enemy_reducible_cc[0]);
                    }
                }
                if base_spec.archetype == BuildArchetype::TankSupport
                    && m.id == 3109
                    && let Some(carry) = ally_as_carry
                {
                    let bonus = 24 + if threats.burst_dive >= 34 { 8 } else { 0 };
                    score += bonus;
                    if bonus > best_weight || reason == BuildReason::ScalingCapstone {
                        best_weight = bonus;
                        kind = BuildSlotKind::AntiDive;
                        reason = BuildReason::SupportVowCarry(carry);
                    }
                }
                if matches!(
                    base_spec.archetype,
                    BuildArchetype::TankSupport | BuildArchetype::Enchanter
                ) && m.id == 3190
                    && threats.burst_dive >= 34
                {
                    let bonus = if base_spec.archetype == BuildArchetype::TankSupport {
                        10
                    } else if threats.burst_dive >= 55 {
                        8
                    } else {
                        0
                    };
                    score += bonus;
                    if bonus > 0
                        || matches!(
                            reason,
                            BuildReason::AntiDiveSurvival(_) | BuildReason::ScalingCapstone
                        )
                    {
                        kind = BuildSlotKind::AntiDive;
                        reason = BuildReason::SupportLocketVsBurst(
                            threats.top_diver.unwrap_or(enemies[0]),
                        );
                    }
                }
                if matches!(
                    base_spec.archetype,
                    BuildArchetype::Enchanter | BuildArchetype::TankSupport
                ) && m.id == 3107
                    && enemy_poke.len() >= 2
                {
                    let bonus = 22;
                    score += bonus;
                    if bonus > best_weight || reason == BuildReason::ScalingCapstone {
                        best_weight = bonus;
                        kind = BuildSlotKind::Scaling;
                        reason = BuildReason::SupportRedemptionVsPoke(enemy_poke[0]);
                    }
                }
            }

            // Tank armor/MR balance
            if base_spec.archetype.is_tank() {
                if threats.ad_share >= 56 && (m.traits & IT_ARMOR) != 0 {
                    score += 10;
                }
                if threats.ap_share >= 48 && (m.traits & IT_MR) != 0 {
                    score += 14;
                }
            }

            // Late-slot capstone emphasis
            if slot_num >= 1 && (m.traits & IT_CAPSTONE) != 0 {
                score += 10;
            }
            // Mild self-heal synergy on Spirit Visage / Sundered Sky
            if (base_spec.kit_flags & KIT_SELF_HEALER) != 0 && (m.traits & IT_SELF_HEAL_AMP) != 0 {
                score += 10;
            }
            // Both-teams synergy scoring: allied Enchanter, AP carry MR shred, AD shred, solo frontline
            if !mp_cov
                && threats.armor_stack >= 42
                && (m.id == 8010 || m.id == 8020)
                && let Some(ap_ally) = ally_ap_carry
            {
                let bonus = 26;
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::MagicPen;
                    reason = BuildReason::TeamMrShred(ap_ally);
                }
            }
            if let Some(enc) = ally_enchanter
                && m.id == 3065
                && (m.traits & IT_SELF_HEAL_AMP) != 0
                && threats.ap_share >= 30
                && (base_spec.archetype.is_tank()
                    || matches!(
                        base_spec.archetype,
                        BuildArchetype::AdBruiser
                            | BuildArchetype::AdJuggernaut
                            | BuildArchetype::ApBruiser
                    ))
            {
                let bonus = 24;
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::AntiAp;
                    reason = BuildReason::AllyEnchanterSynergy(enc);
                }
            }
            if ally_frontline_thin
                && slot_num >= 1
                && (m.traits & IT_DEFENSIVE) != 0
                && matches!(
                    base_spec.archetype,
                    BuildArchetype::AdBruiser
                        | BuildArchetype::AdJuggernaut
                        | BuildArchetype::ApBruiser
                )
            {
                let mut bonus = 18;
                if m.id == 6665 && threats.ad_share >= 35 && threats.ap_share >= 35 {
                    bonus += 10; // Jak'Sho excels vs mixed damage when acting as primary frontline
                }
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::AntiDive;
                    reason = BuildReason::SoloFrontlineDefense;
                }
            }
            if !ap_cov && threats.armor_stack >= 42 && ally_profile.ad_pct >= 62 && m.id == 3071 {
                let bonus = 16;
                score += bonus;
                if bonus > best_weight {
                    best_weight = bonus;
                    kind = BuildSlotKind::TeamSynergy;
                    reason = BuildReason::TeamArmorShred;
                }
            }
            if ally_engage_low && matches!(m.id, 6631 | 3116 | 3742 | 2065 | 6694) {
                let bonus = 16;
                score += bonus;
                if bonus > best_weight {
                    kind = BuildSlotKind::Utility;
                    reason = BuildReason::TeamEngageCatch;
                }
            }

            // Avoid stacking pure AD crit items on hybrid AP Kai'Sa if better hybrid options exist
            if is_kaisa && m.id == 3085 {
                score -= 10;
            }

            (score, kind, reason)
        };

        let situational_slots = if role == Role::Support { 2 } else { 3 };
        let mut situational = Vec::new();
        for slot_num in 0..situational_slots {
            let mut candidates = Vec::new();
            for m in ITEM_META {
                if !is_legal_candidate(
                    m.id,
                    base_spec.archetype,
                    base_spec.kit_flags,
                    preferred_third,
                    base_spec.preferred_pool,
                    &used_ids,
                    used_groups,
                ) || item_info(m.id).is_none()
                    || ((m.traits & IT_STACKING_EARLY) != 0
                        && !(slot_num == 0 && preferred_third == Some(m.id)))
                {
                    continue;
                }
                let (raw_score, kind, reason) = score_candidate(
                    m,
                    &used_ids,
                    slot_num,
                    defensive_count,
                    anti_heal_covered,
                    armor_pen_covered,
                    magic_pen_covered,
                );
                candidates.push((Reverse(raw_score), m.id, raw_score, kind, reason, m));
            }
            candidates.sort_by_key(|c| (c.0, c.1));
            if let Some((_, id, raw_score, kind, reason, m)) = candidates.into_iter().next() {
                situational.push(RecommendedItem {
                    id,
                    kind,
                    reason,
                    fit_score: clamp_u8(raw_score),
                    timing: None,
                });
                used_ids.push(id);
                used_groups |= m.groups;
                if (m.traits & IT_DEFENSIVE) != 0 && !base_spec.archetype.is_tank() {
                    defensive_count += 1;
                }
                if (m.traits & IT_ANTI_HEAL) != 0 {
                    anti_heal_covered = true;
                }
                if (m.traits & IT_ARMOR_PEN) != 0 {
                    armor_pen_covered = true;
                }
                if (m.traits & IT_MAGIC_PEN) != 0 {
                    magic_pen_covered = true;
                }
            }
        }

        // --- 6. Top 2 Legal Alternate Swaps (ahead/snowball vs situational tech) ---
        let core_groups: u16 = core_ids
            .iter()
            .filter_map(|&id| item_meta(id))
            .fold(0u16, |acc, m| acc | m.groups);
        let mut alt_candidates = Vec::new();
        for m in ITEM_META {
            if !is_legal_candidate(
                m.id,
                base_spec.archetype,
                base_spec.kit_flags,
                preferred_third,
                base_spec.preferred_pool,
                &used_ids,
                core_groups,
            ) || item_info(m.id).is_none()
            {
                continue;
            }
            let (raw_score, kind, _) = score_candidate(m, &core_ids, 2, 0, false, false, false);
            let swap_reason = if (m.traits & IT_CAPSTONE) != 0 {
                BuildReason::SnowballSwap
            } else {
                BuildReason::TechSwap
            };
            alt_candidates.push((Reverse(raw_score), m.id, raw_score, kind, swap_reason));
        }
        alt_candidates.sort_by_key(|c| (c.0, c.1));
        let swaps: Vec<RecommendedItem> = alt_candidates
            .into_iter()
            .take(2)
            .map(|(_, id, raw_score, kind, reason)| RecommendedItem {
                id,
                kind,
                reason,
                fit_score: clamp_u8(raw_score),
                timing: None,
            })
            .collect();

        // --- 7. Starter Item, Summoner Spell Pair & Full 9-Slot Rune Page ---
        if role == Role::Jungle
            && keystone_override.is_none()
            && keystone == Keystone::GraspOfTheUndying
        {
            keystone = Keystone::Aftershock;
        }
        let laner_is_poke = enemy_laner.is_some_and(|e| champion_profile(e).tags.has(POKE));
        let starter = if role == Role::Jungle {
            if let Some(st) = base_spec.preferred_starter
                && matches!(st, 1101..=1103)
            {
                st
            } else if base_spec.archetype.is_tank()
                || (matches!(
                    base_spec.archetype,
                    BuildArchetype::AdBruiser | BuildArchetype::AdJuggernaut
                ) && threats.reducible_cc >= 40)
            {
                1103 // Mosstomper Seedling
            } else if matches!(
                champ_key,
                120 | 77
                    | 876
                    | 20
                    | 30
                    | 9
                    | 427
                    | 163
                    | 76
                    | 104
                    | 141
                    | 102
                    | 28
                    | 245
                    | 63
                    | 143
                    | 25
            ) {
                1102 // Gustwalker Hatchling
            } else {
                1101 // Scorchclaw Pup
            }
        } else if role == Role::Support {
            3865 // World Atlas
        } else if (base_spec.kit_flags & KIT_MELEE) != 0 && laner_is_poke {
            1054 // Doran's Shield vs poke
        } else if let Some(st) = base_spec.preferred_starter
            && matches!(st, 1054..=1056)
        {
            st
        } else if base_spec.archetype.is_tank() {
            1054 // Doran's Shield
        } else if base_spec.archetype.is_ap() || base_spec.archetype == BuildArchetype::Enchanter {
            1056 // Doran's Ring
        } else {
            1055 // Doran's Blade
        };

        let support_item = (role == Role::Support)
            .then(|| recommend_support_quest(champ_key, base_spec.archetype, &threats, ally_carry));

        let ally_partner = match role {
            Role::Bottom => self.picks()[Role::Support.slot(blue)],
            Role::Support => self.picks()[Role::Bottom.slot(blue)],
            _ => None,
        };
        let spell_plan = recommend_spell_plan(SpellContext {
            champ_id,
            role,
            archetype: base_spec.archetype,
            kit_flags: base_spec.kit_flags,
            enemy_laner,
            enemy_partner,
            enemy_jg,
            ally_partner,
            enemies: &enemies,
            threats: &threats,
            range_disadvantage: matchup.is_some_and(|m| m.range_disadvantage),
        });
        let summoners = spell_plan.primary;

        let rune_page = recommend_rune_page(
            champ_id,
            role,
            base_spec.archetype,
            base_spec.kit_flags,
            base_spec.keystone,
            keystone_override,
            sec_tree_override,
            RuneContext {
                enemy_laner,
                enemy_partner,
                enemy_jg,
                ally_enchanter,
                range_disadvantage: matchup.is_some_and(|m| m.range_disadvantage),
                threats: &threats,
            },
        );
        if let Some(ks) = Keystone::from_perk_id(rune_page.primary[0]) {
            keystone = ks;
        }

        // Synthesize up to 4 highest-impact match priorities explaining the build strategy.
        let mut priorities = Vec::with_capacity(4);
        if let Some(sup) = threats.suppression {
            priorities.push(BuildPriority::QssSuppression(sup));
        }
        if matches!(core_reason, BuildReason::CoreAdaptedAllyNeedsAp) {
            priorities.push(BuildPriority::TeamDamagePivot);
        }
        if matches!(core_reason, BuildReason::CoreAdaptedSoloFrontline)
            || (solo_frontline && base_spec.archetype.is_tank())
        {
            priorities.push(BuildPriority::SoloFrontlineDuty);
        }
        if skip_early_gw_for_ally && let Some(ally) = ally_anti_heal_carrier {
            priorities.push(BuildPriority::AntiHealCoveredByAlly(ally));
        } else if threats.healing >= 44
            && let Some(healer) = threats.top_healer
        {
            priorities.push(BuildPriority::AntiHealNeeded(healer));
        }
        if threats.armor_stack >= 42
            && base_spec.archetype != BuildArchetype::Enchanter
            && let Some(tank) = threats.top_tank
        {
            priorities.push(BuildPriority::TankShred(tank));
        }
        if threats.burst_dive >= 50
            && let Some(diver) = threats.top_diver
        {
            priorities.push(BuildPriority::AntiDiveSurvival(diver));
        }
        if (lane_is_ap || lane_is_crit || laner_is_poke)
            && let Some(opp) = enemy_laner
        {
            priorities.push(BuildPriority::LaneDefense(opp));
        }
        if ally_engage_low {
            priorities.push(BuildPriority::EngageCatch);
        }
        if role == Role::Support
            && let Some(carry) = ally_carry
        {
            priorities.push(BuildPriority::AllySynergy(carry));
        } else if let Some(enc) = ally_enchanter {
            priorities.push(BuildPriority::AllySynergy(enc));
        }
        priorities.truncate(4);

        let mut total_gold = 0u32;
        for id in support_item
            .iter()
            .map(|s| s.id)
            .chain(core_ids.iter().copied())
            .chain(std::iter::once(boots.id))
            .chain(situational.iter().map(|i| i.id))
        {
            total_gold += u32::from(item_info(id).map_or(0, |it| it.gold));
        }

        MatchBuild {
            champ_id,
            role,
            archetype: base_spec.archetype,
            keystone,
            observed_games,
            total_gold,
            starter,
            support_item,
            core,
            boots,
            early_alerts,
            situational,
            swaps,
            priorities,
            threats,
            summoners,
            spell_plan,
            rune_page,
            knockup_note,
            skill_order,
            variant: effective_variant,
            variant_labels,
            matchup,
        }
    }
}
