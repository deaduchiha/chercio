use crate::builds::{BuildArchetype, EnemyThreatSummary, KIT_MANALESS, KIT_MELEE, Keystone};
use crate::tactics::{POKE, champion_profile};
use crate::{CHAMPIONS, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuneTreeInfo {
    pub id: u32,
    pub name: &'static str,
    pub icon: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuneInfo {
    pub id: u32,
    pub tree_id: u32,
    pub row: u8,
    pub name: &'static str,
    pub icon: &'static str,
}

macro_rules! rune_trees {
    ($(($id:literal, $name:literal, $icon:literal)),+ ,) => {
        pub const RUNE_TREES: &[RuneTreeInfo] = &[
            $(RuneTreeInfo { id: $id, name: $name, icon: $icon }),+
        ];
    }
}

macro_rules! runes {
    ($(($id:literal, $tree:literal, $row:literal, $name:literal, $icon:literal)),+ ,) => {
        pub const RUNES: &[RuneInfo] = &[
            $(RuneInfo { id: $id, tree_id: $tree, row: $row, name: $name, icon: $icon }),+
        ];
    }
}

include!("../../../assets/runes/16.24.1/runes.in");

pub fn rune_tree_info(id: u32) -> Option<&'static RuneTreeInfo> {
    RUNE_TREES
        .binary_search_by_key(&id, |t| t.id)
        .ok()
        .map(|i| &RUNE_TREES[i])
}

pub fn rune_info(id: u32) -> Option<&'static RuneInfo> {
    RUNES
        .binary_search_by_key(&id, |r| r.id)
        .ok()
        .map(|i| &RUNES[i])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffenseShard {
    AttackSpeed,
    AdaptiveForce,
    AbilityHaste,
}

impl OffenseShard {
    pub const fn label(self) -> &'static str {
        match self {
            Self::AttackSpeed => "+10% AS",
            Self::AdaptiveForce => "+9 Adaptive",
            Self::AbilityHaste => "+8 Haste",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlexShard {
    AdaptiveForce,
    MoveSpeed,
    ScalingHealth,
}

impl FlexShard {
    pub const fn label(self) -> &'static str {
        match self {
            Self::AdaptiveForce => "+9 Adaptive",
            Self::MoveSpeed => "+2.5% MS",
            Self::ScalingHealth => "Scaling HP",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefenseShard {
    FlatHealth,
    TenacitySlowResist,
    ScalingHealth,
}

impl DefenseShard {
    pub const fn label(self) -> &'static str {
        match self {
            Self::FlatHealth => "+65 HP",
            Self::TenacitySlowResist => "+10% Tenacity",
            Self::ScalingHealth => "Scaling HP",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunePageReason {
    StandardKitOptimal,
    CutDownVsTanks(usize),
    ResolveSecondWindVsPoke(usize),
    ResolveBonePlatingVsBurst(usize),
    TenacityShardVsCc(usize),
    EarlyHpVsAllIn(usize),
    GuardianVsEngage(usize),
    FleetSustainVsDoublePoke(usize),
    AbsorbLifeVsPoke(usize),
    ScalingStormVsTanks,
    RevitalizeWithEnchanter(usize),
    NoFreeBootsVsPoke(usize),
    PtaVsSquishies,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RuneContext<'a> {
    pub enemy_laner: Option<usize>,
    pub enemy_partner: Option<usize>,
    pub enemy_jg: Option<usize>,
    pub ally_enchanter: Option<usize>,
    pub range_disadvantage: bool,
    pub threats: &'a EnemyThreatSummary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunePage {
    pub primary_tree: u32,
    pub primary: [u32; 4],
    pub secondary_tree: u32,
    pub secondary: [u32; 2],
    pub shards: (OffenseShard, FlexShard, DefenseShard),
    pub adapted: bool,
    pub reason: RunePageReason,
}

fn keystone_to_tree_and_id(ks: Keystone) -> (u32, u32) {
    match ks {
        Keystone::PressTheAttack => (8000, 8005),
        Keystone::LethalTempo => (8000, 8008),
        Keystone::Conqueror => (8000, 8010),
        Keystone::FleetFootwork => (8000, 8021),
        Keystone::Electrocute => (8100, 8112),
        Keystone::DarkHarvest => (8100, 8128),
        Keystone::HailOfBlades => (8100, 9923),
        Keystone::SummonAery => (8200, 8214),
        Keystone::ArcaneComet => (8200, 8229),
        Keystone::PhaseRush => (8200, 8230),
        Keystone::GlacialAugment => (8300, 8351),
        Keystone::FirstStrike => (8300, 8369),
        Keystone::GraspOfTheUndying => (8400, 8437),
        Keystone::Aftershock => (8400, 8439),
        Keystone::Guardian => (8400, 8465),
    }
}

impl Default for &'static EnemyThreatSummary {
    fn default() -> Self {
        static EMPTY: EnemyThreatSummary = EnemyThreatSummary {
            armor_stack: 0,
            hp_stack: 0,
            healing: 0,
            shields: 0,
            burst_dive: 0,
            ap_share: 0,
            ad_share: 0,
            crit_auto: 0,
            reducible_cc: 0,
            knockup_cc: 0,
            suppression: None,
            top_tank: None,
            top_healer: None,
            top_diver: None,
            top_ap: None,
            top_crit: None,
            top_shielder: None,
        };
        &EMPTY
    }
}

/// Generates a legal, matchup-adapted 9-slot patch 16.24.1 Rune Page for any champion.
#[allow(clippy::too_many_arguments)]
pub fn recommend_rune_page(
    champ_id: usize,
    role: Role,
    arch: BuildArchetype,
    kit_flags: u16,
    base_keystone: Keystone,
    keystone_override: Option<u32>,
    sec_tree_override: Option<u32>,
    ctx: RuneContext<'_>,
) -> RunePage {
    let key = CHAMPIONS[champ_id].key;
    let manaless = (kit_flags & KIT_MANALESS) != 0;
    let melee = (kit_flags & KIT_MELEE) != 0;
    let enemy_laner = ctx.enemy_laner;
    let threats = ctx.threats;

    // 1. Primary Tree & Keystone (Garen uses Conqueror + Sorcery Celerity/Axiom by default)
    let (mut primary_tree, mut keystone_id) = if key == 86 {
        (8000, 8010)
    } else if let Some(ov) = keystone_override
        && let Some(ri) = rune_info(ov)
        && ri.row == 0
    {
        (ri.tree_id, ri.id)
    } else {
        keystone_to_tree_and_id(base_keystone)
    };

    // Guard against mismatched override if missing, and swap lane-only Grasp in Jungle
    if rune_info(keystone_id).is_none() {
        let pair = keystone_to_tree_and_id(base_keystone);
        primary_tree = pair.0;
        keystone_id = pair.1;
    }
    if role == Role::Jungle && keystone_id == 8437 && keystone_override.is_none() {
        keystone_id = 8439; // Aftershock (Grasp cannot proc on jungle monsters)
    }

    let tank_heavy = threats.armor_stack >= 42 || threats.hp_stack >= 50;
    let laner_is_poke = enemy_laner.is_some_and(|e| champion_profile(e).tags.has(POKE));
    let partner_is_poke = ctx
        .enemy_partner
        .is_some_and(|e| champion_profile(e).tags.has(POKE));
    let laner_is_burst = enemy_laner.is_some_and(|e| champion_profile(e).dive >= 3);
    let laner_is_early_threat = enemy_laner.is_some_and(|e| {
        let p = champion_profile(e);
        p.early >= 3 || p.dive >= 3
    }) || ctx.enemy_jg.is_some_and(|j| {
        let p = champion_profile(j);
        p.early >= 3 && p.dive >= 3
    });

    let mut adapted = false;
    let mut reason = RunePageReason::StandardKitOptimal;

    // 1b. Enchanter Support Guardian pivot into hard-engage/dive Bot lanes (never Yuumi)
    let bot_engage_threat = [enemy_laner, ctx.enemy_partner]
        .into_iter()
        .flatten()
        .find(|&e| {
            let ep = champion_profile(e);
            (ep.engage >= 3 && ep.cc >= 2) || ep.dive >= 3
        });
    let mut guardian_pivot = false;
    if keystone_override.is_none()
        && role == Role::Support
        && arch == BuildArchetype::Enchanter
        && key != 350
        && threats.burst_dive >= 60
        && let Some(threat) = bot_engage_threat
    {
        primary_tree = 8400;
        keystone_id = 8465; // Guardian
        guardian_pivot = true;
        adapted = true;
        reason = RunePageReason::GuardianVsEngage(threat);
    }

    // 1c. Bot 2v2 double-poke sustain pivot to Fleet Footwork
    let mut fleet_poke_pivot = false;
    if !guardian_pivot
        && keystone_override.is_none()
        && role == Role::Bottom
        && primary_tree == 8000
        && !matches!(key, 222 | 145)
        && laner_is_poke
        && partner_is_poke
        && ctx.range_disadvantage
        && let Some(opp) = enemy_laner
    {
        keystone_id = 8021; // Fleet Footwork
        fleet_poke_pivot = true;
        adapted = true;
        reason = RunePageReason::FleetSustainVsDoublePoke(opp);
    }

    // 1d. Squishy-comp PTA pivot on Kai'Sa/Vayne/Tristana, Volibear Top LT/PTA & Orianna Aery vs Phase Rush
    if !guardian_pivot
        && !fleet_poke_pivot
        && keystone_override.is_none()
        && role == Role::Bottom
        && matches!(key, 145 | 67 | 18)
        && threats.armor_stack < 20
        && threats.hp_stack < 35
        && enemy_laner.is_some()
    {
        primary_tree = 8000;
        keystone_id = 8005; // Press the Attack
        adapted = true;
        reason = RunePageReason::PtaVsSquishies;
    } else if keystone_override.is_none() && key == 106 && role == Role::Top {
        primary_tree = 8000;
        keystone_id = if laner_is_poke || ctx.range_disadvantage {
            8005 // Press the Attack into ranged/poke Top laners
        } else {
            8008 // Lethal Tempo in melee Top duels
        };
    } else if keystone_override.is_none()
        && key == 61
        && role == Role::Mid
        && threats.burst_dive < 45
        && !laner_is_burst
    {
        primary_tree = 8200;
        keystone_id = 8214; // Summon Aery in low-dive mage lanes
    }

    let needs_early_boots = matches!(role, Role::Top | Role::Mid | Role::Bottom)
        && (laner_is_poke
            || partner_is_poke
            || ctx.range_disadvantage
            || ctx.enemy_partner.is_some_and(|p| {
                matches!(
                    CHAMPIONS[p].key,
                    53 | 412 | 111 | 555 | 25 | 99 | 101 | 161 | 63 | 143
                )
            }));

    // 2. Primary Rows 1-3 (guaranteed valid in primary_tree, zero mana runes on manaless!)
    let (p1, p2, p3) = match primary_tree {
        // Precision (8000)
        8000 => {
            let r1 = if fleet_poke_pivot {
                9101 // Absorb Life
            } else if melee && matches!(role, Role::Top | Role::Mid) && laner_is_poke {
                if !adapted && let Some(opp) = enemy_laner {
                    adapted = true;
                    reason = RunePageReason::AbsorbLifeVsPoke(opp);
                }
                9101 // Absorb Life for lane poke sustain
            } else if !manaless
                && matches!(
                    key,
                    81 | 42 | 236 | 498 | 15 | 21 | 901 | 202 | 51 | 22 | 110 | 96
                )
            {
                8009 // Presence of Mind
            } else {
                9111 // Triumph
            };
            let r2 = if matches!(key, 202 | 51 | 360 | 895 | 523 | 21 | 119) {
                9103 // Legend: Bloodline
            } else if matches!(
                key,
                81 | 901 | 42 | 266 | 92 | 799 | 58 | 64 | 254 | 59 | 141 | 80 | 240 | 120 | 904
            ) {
                9105 // Legend: Haste
            } else {
                9104 // Legend: Alacrity
            };
            let r3 = if matches!(
                arch,
                BuildArchetype::AdBruiser
                    | BuildArchetype::AdJuggernaut
                    | BuildArchetype::ApBruiser
            ) || matches!(key, 157 | 777 | 23)
            {
                8299 // Last Stand
            } else if tank_heavy {
                if let Some(tank) = threats.top_tank {
                    adapted = true;
                    reason = RunePageReason::CutDownVsTanks(tank);
                }
                8017 // Cut Down
            } else {
                8014 // Coup de Grace
            };
            (r1, r2, r3)
        }
        // Domination (8100)
        8100 => {
            let r1 = if role == Role::Jungle {
                if matches!(
                    arch,
                    BuildArchetype::ApAssassin
                        | BuildArchetype::AdAssassin
                        | BuildArchetype::AdBruiser
                        | BuildArchetype::AdJuggernaut
                ) || matches!(key, 245 | 60 | 76 | 517 | 121 | 107 | 35 | 64 | 59 | 141)
                {
                    8143 // Sudden Impact
                } else {
                    8126 // Cheap Shot
                }
            } else if matches!(
                arch,
                BuildArchetype::ApAssassin | BuildArchetype::AdAssassin
            ) || matches!(key, 103 | 7 | 893)
            {
                if key == 103 {
                    8139 // Taste of Blood for Ahri lane sustain
                } else {
                    8143 // Sudden Impact
                }
            } else if matches!(key, 555 | 22 | 11) {
                8126 // Cheap Shot
            } else {
                8139 // Taste of Blood
            };
            let r2 = if role == Role::Jungle || role == Role::Support {
                8141 // Deep Ward
            } else {
                8140 // Grisly Mementos
            };
            let r3 = if matches!(key, 103 | 127 | 9 | 1 | 711 | 517 | 555 | 238 | 84 | 131) {
                8106 // Ultimate Hunter
            } else if role == Role::Jungle {
                8105 // Relentless Hunter
            } else {
                8135 // Treasure Hunter
            };
            (r1, r2, r3)
        }
        // Sorcery (8200)
        8200 => {
            let r1 = if role == Role::Jungle {
                if matches!(key, 30 | 9 | 63 | 143 | 56 | 32) {
                    8224 // Axiom Arcanist
                } else {
                    8275 // Nimbus Cloak
                }
            } else if manaless {
                if matches!(key, 120 | 8 | 27 | 79) {
                    8275 // Nimbus Cloak
                } else {
                    8224 // Axiom Arcanist
                }
            } else if arch == BuildArchetype::AdBruiser || arch == BuildArchetype::AdJuggernaut {
                8224 // Axiom Arcanist
            } else {
                8226 // Manaflow Band
            };
            let r2 = if matches!(key, 86 | 120 | 27 | 79 | 8) {
                8234 // Celerity
            } else if matches!(arch, BuildArchetype::CritAdc) {
                8233 // Absolute Focus
            } else {
                8210 // Transcendence
            };
            let r3 = if role == Role::Jungle {
                8232 // Waterwalking
            } else if matches!(key, 69 | 13 | 136 | 112 | 8 | 45 | 147 | 37) {
                8236 // Gathering Storm
            } else if threats.armor_stack >= 45 {
                if !adapted {
                    adapted = true;
                    reason = RunePageReason::ScalingStormVsTanks;
                }
                8236 // Gathering Storm vs tanky scaling comps
            } else {
                8237 // Scorch
            };
            (r1, r2, r3)
        }
        // Inspiration (8300)
        8300 => {
            let r1 = if role == Role::Support && arch == BuildArchetype::TankSupport {
                8306 // Hextech Flashtraption
            } else if needs_early_boots
                || matches!(arch, BuildArchetype::AdAssassin | BuildArchetype::ApBurst)
            {
                8321 // Cash Back (skip Free Boots vs poke/hook/outranged lanes)
            } else {
                8304 // Magical Footwear
            };
            let r2 = if matches!(role, Role::Top | Role::Mid | Role::Bottom) && !manaless {
                8345 // Biscuit Delivery
            } else {
                8313 // Triple Tonic
            };
            let r3 = if matches!(key, 22 | 516 | 113) {
                8410 // Approach Velocity
            } else {
                8347 // Cosmic Insight
            };
            (r1, r2, r3)
        }
        // Resolve (8400)
        _ => {
            let r1 = if role == Role::Jungle {
                if matches!(key, 72 | 78 | 254 | 77 | 106 | 59 | 98 | 131) {
                    8401 // Shield Bash
                } else {
                    8463 // Font of Life
                }
            } else if role == Role::Support {
                if matches!(key, 111 | 78 | 223 | 98 | 3 | 497) {
                    8401 // Shield Bash on shielded engage/warden supports
                } else {
                    8463 // Font of Life
                }
            } else if matches!(key, 897 | 164 | 78 | 223 | 14) {
                8401 // Shield Bash
            } else {
                8446 // Demolish
            };
            let r2 = if guardian_pivot {
                8473 // Bone Plating for Guardian anti-engage pivot
            } else if role == Role::Jungle {
                8429 // Conditioning (no lane poke/burst pivot in Jungle)
            } else if laner_is_poke {
                if let Some(e) = enemy_laner {
                    adapted = true;
                    reason = RunePageReason::ResolveSecondWindVsPoke(e);
                }
                8444 // Second Wind
            } else if laner_is_burst {
                if let Some(e) = enemy_laner {
                    adapted = true;
                    reason = RunePageReason::ResolveBonePlatingVsBurst(e);
                }
                8473 // Bone Plating
            } else {
                8429 // Conditioning
            };
            let r3 = if arch == BuildArchetype::Enchanter {
                8453 // Revitalize
            } else if threats.reducible_cc >= 40 {
                8242 // Unflinching
            } else if let Some(enc) = ctx.ally_enchanter {
                if !adapted {
                    adapted = true;
                    reason = RunePageReason::RevitalizeWithEnchanter(enc);
                }
                8453 // Revitalize amplified by allied enchanter
            } else {
                8451 // Overgrowth
            };
            (r1, r2, r3)
        }
    };

    // 3. Secondary Tree & 2 Distinct-Row Runes
    let explicit_sec =
        sec_tree_override.filter(|&st| st != primary_tree && rune_tree_info(st).is_some());
    let (mut sec_tree, mut s1, mut s2) = if guardian_pivot {
        if !manaless {
            (8200, 8226, 8210) // Manaflow Band + Transcendence
        } else {
            (8200, 8224, 8210) // Axiom Arcanist + Transcendence
        }
    } else if let Some(st) = explicit_sec {
        match st {
            8000 => (8000, 9111, 9104), // Triumph + Legend: Alacrity
            8100 if role == Role::Jungle => (8100, 8143, 8105), // Sudden Impact + Relentless Hunter
            8100 => (8100, 8143, 8106), // Sudden Impact + Ultimate Hunter
            8200 if role == Role::Jungle => (8200, 8233, 8232), // Absolute Focus + Waterwalking
            8200 if !manaless => (8200, 8226, 8210), // Manaflow Band + Transcendence
            8200 => (8200, 8224, 8210), // Axiom Arcanist + Transcendence
            8300 => (8300, 8304, 8347), // Magical Footwear + Cosmic Insight
            _ if role == Role::Jungle => (8400, 8429, 8451), // Conditioning + Overgrowth
            _ => (8400, 8473, 8451),    // Bone Plating + Overgrowth
        }
    } else if role == Role::Jungle {
        match primary_tree {
            8000 if matches!(key, 234 | 11 | 233 | 200 | 56) => (8100, 8143, 8135), // Sudden Impact + Treasure Hunter
            8000 => (8300, 8304, 8347), // Magical Footwear + Cosmic Insight
            8100 if arch.is_ap() => (8200, 8233, 8232), // Absolute Focus + Waterwalking
            8100 => (8300, 8304, 8347), // Magical Footwear + Cosmic Insight
            8200 => (8300, 8304, 8347), // Magical Footwear + Cosmic Insight
            8300 => (8200, 8234, 8232), // Celerity + Waterwalking
            _ => (8300, 8304, 8347),    // Resolve -> Magical Footwear + Cosmic Insight
        }
    } else {
        match (primary_tree, arch) {
            // Garen signature: Celerity + Axiom Arcanist
            (8000, BuildArchetype::AdJuggernaut) if key == 86 && role != Role::Jungle => {
                (8200, 8224, 8234)
            }
            // Jhin signature: Celerity + Gathering Storm
            (8000, BuildArchetype::CritAdc) if key == 202 => (8200, 8234, 8236),
            // Ezreal & Smolder: Biscuit Delivery + Jack Of All Trades (no Free Boots trap)
            (8000, BuildArchetype::CasterAdc) if !manaless && matches!(key, 81 | 901) => {
                (8300, 8345, 8316)
            }
            // Melee crit carries (Yasuo, Yone, Tryndamere): Resolve secondary, never Free Boots
            (8000, BuildArchetype::CritAdc) if matches!(key, 157 | 777 | 23) => {
                let s1 = if laner_is_poke { 8444 } else { 8473 }; // Second Wind vs poke, Bone Plating vs melee
                let s2 = if matches!(key, 157 | 777) {
                    8451 // Overgrowth
                } else {
                    8453 // Revitalize on Tryndamere Q heal
                };
                (8400, s1, s2)
            }
            // Hypercarry ADCs (Jinx, Aphelios, Twitch, Zeri, Sivir, Tristana): Sorcery scaling
            (8000, BuildArchetype::CritAdc) if matches!(key, 222 | 523 | 29 | 221 | 15 | 18) => {
                (8200, 8233, 8236) // Absolute Focus + Gathering Storm
            }
            // Kai'Sa & other ADCs: Inspiration
            (
                8000,
                BuildArchetype::OnHitAdc | BuildArchetype::CritAdc | BuildArchetype::CasterAdc,
            ) => {
                if manaless {
                    (8300, 8304, 8347) // Magical Footwear + Cosmic Insight
                } else {
                    (8300, 8304, 8345) // Magical Footwear + Biscuit Delivery
                }
            }
            // Bruisers / Fighters
            (8000, _) => {
                let is_shield_bruiser = matches!(key, 106 | 164 | 875 | 98 | 897 | 799 | 92);
                let s1 = if is_shield_bruiser && !laner_is_poke && !laner_is_burst {
                    8401 // Shield Bash for shield-trading bruisers
                } else {
                    8473 // Bone Plating
                };
                let s2 = if (kit_flags & crate::builds::KIT_SELF_HEALER) != 0
                    || matches!(key, 106 | 875 | 98 | 799)
                {
                    8453 // Revitalize (amps W heals/shields & omnivamp/sustain)
                } else if let Some(enc) = ctx.ally_enchanter {
                    if !adapted {
                        adapted = true;
                        reason = RunePageReason::RevitalizeWithEnchanter(enc);
                    }
                    8453 // Revitalize amplified by allied enchanter
                } else {
                    8451 // Overgrowth
                };
                (8400, s1, s2)
            }
            // Ahri & Domination mages
            (8100, _) if !manaless => (8200, 8226, 8210), // Manaflow Band + Transcendence
            (8100, _) => (8400, 8444, 8451), // Manaless assassin -> Second Wind + Overgrowth
            // Sorcery Enchanters
            (8200, BuildArchetype::Enchanter) => (8400, 8473, 8453), // Bone Plating + Revitalize
            // Sorcery Mages
            (8200, _) => (8300, 8304, 8347), // Magical Footwear + Cosmic Insight
            // Inspiration
            (8300, _) if !manaless => (8200, 8226, 8210),
            (8300, _) => (8400, 8473, 8451),
            // Resolve Tanks / Tank Supports
            (8400, BuildArchetype::TankSupport) => (8300, 8306, 8347), // Hexflash + Cosmic Insight
            (8400, _) if !manaless => (8300, 8345, 8347),              // Biscuit + Cosmic Insight
            _ => (8000, 9111, 9105),                                   // Triumph + Legend: Haste
        }
    };

    // Dynamic matchup secondary pivot for squishy/melee laners (unless sample overrode secondary)
    if explicit_sec.is_none()
        && primary_tree != 8400
        && matches!(role, Role::Top | Role::Mid)
        && (melee || matches!(arch, BuildArchetype::ApBurst | BuildArchetype::AdAssassin))
    {
        let resolve_s2 = if (kit_flags & crate::builds::KIT_SELF_HEALER) != 0
            || matches!(key, 106 | 875 | 98 | 799)
        {
            8453 // Revitalize
        } else if let Some(enc) = ctx.ally_enchanter {
            if !adapted {
                adapted = true;
                reason = RunePageReason::RevitalizeWithEnchanter(enc);
            }
            8453 // Revitalize with allied enchanter
        } else {
            8451 // Overgrowth
        };
        if laner_is_poke && let Some(e) = enemy_laner {
            sec_tree = 8400;
            s1 = 8444; // Second Wind
            s2 = resolve_s2;
            adapted = true;
            reason = RunePageReason::ResolveSecondWindVsPoke(e);
        } else if laner_is_burst && let Some(e) = enemy_laner {
            sec_tree = 8400;
            s1 = 8473; // Bone Plating
            s2 = resolve_s2;
            adapted = true;
            reason = RunePageReason::ResolveBonePlatingVsBurst(e);
        }
    }

    // Avoid Magical Footwear trap in poke, hook, or outranged lanes (never affects Jungle).
    if explicit_sec.is_none() && sec_tree == 8300 && s1 == 8304 && needs_early_boots {
        s1 = 8321; // Cash Back (distinct row from row-2 Biscuits / row-3 Cosmic Insight)
        if !adapted && let Some(threat) = enemy_laner.or(ctx.enemy_partner) {
            adapted = true;
            reason = RunePageReason::NoFreeBootsVsPoke(threat);
        }
    }

    // 4. Stat Shards (Offense, Flex, Defense)
    let offense = if key == 202 {
        OffenseShard::AdaptiveForce // Jhin scales poorly with attack speed shard
    } else if matches!(
        key,
        268 | 10
            | 887
            | 131
            | 245
            | 17
            | 61
            | 112
            | 103
            | 4
            | 82
            | 106
            | 102
            | 518
            | 85
            | 122
            | 875
            | 86
            | 48
            | 24
            | 39
            | 234
            | 157
            | 777
            | 23
            | 2
            | 200
            | 11
            | 233
            | 164
            | 114
            | 98
            | 897
            | 516
            | 113
    ) {
        OffenseShard::AttackSpeed
    } else if matches!(
        key,
        8 | 13 | 69 | 910 | 147 | 43 | 79 | 92 | 266 | 799 | 238
    ) || matches!(
        arch,
        BuildArchetype::Enchanter | BuildArchetype::TankSupport
    ) {
        OffenseShard::AbilityHaste
    } else {
        match arch {
            BuildArchetype::CritAdc | BuildArchetype::OnHitAdc | BuildArchetype::CasterAdc => {
                OffenseShard::AttackSpeed
            }
            BuildArchetype::AdBruiser | BuildArchetype::AdJuggernaut
                if role == Role::Jungle || matches!(key, 19 | 56 | 254 | 62 | 5) =>
            {
                OffenseShard::AttackSpeed
            }
            _ => OffenseShard::AdaptiveForce,
        }
    };

    let flex = if matches!(key, 86 | 120 | 27 | 77 | 876 | 122)
        || (ctx.range_disadvantage && melee && matches!(role, Role::Top | Role::Mid))
    {
        FlexShard::MoveSpeed
    } else if arch.is_tank() || arch == BuildArchetype::Enchanter {
        FlexShard::ScalingHealth
    } else {
        FlexShard::AdaptiveForce
    };

    let defense = if ((melee || arch.is_tank()) && threats.reducible_cc >= 40)
        || threats.reducible_cc >= 70
    {
        if !adapted && let Some(e) = enemy_laner.or(threats.top_tank) {
            adapted = true;
            reason = RunePageReason::TenacityShardVsCc(e);
        }
        DefenseShard::TenacitySlowResist
    } else if laner_is_early_threat {
        if !adapted && let Some(e) = enemy_laner.or(ctx.enemy_jg) {
            adapted = true;
            reason = RunePageReason::EarlyHpVsAllIn(e);
        }
        DefenseShard::FlatHealth
    } else {
        DefenseShard::ScalingHealth
    };

    RunePage {
        primary_tree,
        primary: [keystone_id, p1, p2, p3],
        secondary_tree: sec_tree,
        secondary: [s1, s2],
        shards: (offense, flex, defense),
        adapted,
        reason,
    }
}
