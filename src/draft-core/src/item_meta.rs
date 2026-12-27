// Unique item group bitflags (Riot enforces at most one item per group).
pub const GRP_ARMOR_PEN: u16 = 1 << 0;
pub const GRP_MAGIC_PEN: u16 = 1 << 1;
pub const GRP_LIFELINE: u16 = 1 << 2;
pub const GRP_HYDRA: u16 = 1 << 3;
pub const GRP_SPELLBLADE: u16 = 1 << 4;
pub const GRP_TEAR: u16 = 1 << 5;
pub const GRP_IMMOLATE: u16 = 1 << 6;
pub const GRP_ANTI_HEAL: u16 = 1 << 7;
pub const GRP_QUICKSILVER: u16 = 1 << 8;

// Item trait bitflags used by the quantitative slot optimizer.
pub const IT_CRIT: u32 = 1 << 0;
pub const IT_ONHIT: u32 = 1 << 1;
pub const IT_LETHALITY: u32 = 1 << 2;
pub const IT_AD: u32 = 1 << 3;
pub const IT_AP: u32 = 1 << 4;
pub const IT_AS: u32 = 1 << 5;
pub const IT_MANA: u32 = 1 << 6;
pub const IT_HP: u32 = 1 << 7;
pub const IT_ARMOR: u32 = 1 << 8;
pub const IT_MR: u32 = 1 << 9;
pub const IT_ANTI_HEAL: u32 = 1 << 10;
pub const IT_ARMOR_PEN: u32 = 1 << 11;
pub const IT_MAGIC_PEN: u32 = 1 << 12;
pub const IT_HP_SHRED: u32 = 1 << 13;
pub const IT_ANTI_DIVE: u32 = 1 << 14;
pub const IT_ANTI_AP: u32 = 1 << 15;
pub const IT_ANTI_CRIT: u32 = 1 << 16;
pub const IT_ANTI_AS: u32 = 1 << 17;
pub const IT_ANTI_SHIELD: u32 = 1 << 18;
pub const IT_QSS: u32 = 1 << 19;
pub const IT_HEAL_SHIELD: u32 = 1 << 20;
pub const IT_RANGED_ONLY: u32 = 1 << 21;
pub const IT_MELEE_ONLY: u32 = 1 << 22;
pub const IT_CAPSTONE: u32 = 1 << 23;
pub const IT_HYBRID_AP: u32 = 1 << 24;
pub const IT_SELF_HEAL_AMP: u32 = 1 << 25;
pub const IT_DEFENSIVE: u32 = 1 << 26;
pub const IT_STACKING_EARLY: u32 = 1 << 27;
pub const IT_RUSH_CORE: u32 = 1 << 28;

// Archetype compatibility bitflags.
pub const ARCH_CRIT: u16 = 1 << 0;
pub const ARCH_ONHIT: u16 = 1 << 1;
pub const ARCH_CASTER_ADC: u16 = 1 << 2;
pub const ARCH_AP_BURST: u16 = 1 << 3;
pub const ARCH_AP_BURN: u16 = 1 << 4;
pub const ARCH_AP_BRUISER: u16 = 1 << 5;
pub const ARCH_AP_ASSASSIN: u16 = 1 << 6;
pub const ARCH_AD_BRUISER: u16 = 1 << 7;
pub const ARCH_AD_JUGG: u16 = 1 << 8;
pub const ARCH_AD_ASSASSIN: u16 = 1 << 9;
pub const ARCH_TANK: u16 = 1 << 10;
pub const ARCH_TANK_SUP: u16 = 1 << 11;
pub const ARCH_ENCHANTER: u16 = 1 << 12;
pub const ARCH_AP_SUP: u16 = 1 << 13;

const ALL_AP_CARRY: u16 = ARCH_AP_BURST | ARCH_AP_BURN | ARCH_AP_ASSASSIN | ARCH_AP_SUP;
const ALL_AP: u16 = ALL_AP_CARRY | ARCH_AP_BRUISER;
const ALL_ADC: u16 = ARCH_CRIT | ARCH_ONHIT | ARCH_CASTER_ADC;
const ALL_FIGHTER: u16 = ARCH_AD_BRUISER | ARCH_AD_JUGG;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemMeta {
    pub id: u32,
    pub groups: u16,
    pub traits: u32,
    pub arch_mask: u16,
    pub base_power: u8,
}

const fn im(id: u32, groups: u16, traits: u32, arch_mask: u16, base_power: u8) -> ItemMeta {
    ItemMeta {
        id,
        groups,
        traits,
        arch_mask,
        base_power,
    }
}

/// Rich patch 16.24.1 Legendary item metadata covering legality groups, traits, and roles.
pub const ITEM_META: &[ItemMeta] = &[
    // --- Marksman Crit ---
    im(3031, 0, IT_CRIT | IT_AD | IT_CAPSTONE, ARCH_CRIT, 58), // Infinity Edge
    im(
        3032,
        0,
        IT_CRIT | IT_AD | IT_AS | IT_STACKING_EARLY,
        ARCH_CRIT,
        52,
    ), // Yun Tal Wildarrows
    im(
        3033,
        GRP_ARMOR_PEN | GRP_ANTI_HEAL,
        IT_CRIT | IT_AD | IT_ARMOR_PEN | IT_ANTI_HEAL,
        ARCH_CRIT,
        42,
    ), // Mortal Reminder
    im(
        3036,
        GRP_ARMOR_PEN,
        IT_CRIT | IT_AD | IT_ARMOR_PEN,
        ARCH_CRIT,
        48,
    ), // Lord Dominik's Regards
    im(3046, 0, IT_CRIT | IT_AS, ARCH_CRIT, 45),               // Phantom Dancer
    im(
        3085,
        0,
        IT_CRIT | IT_AS | IT_ONHIT | IT_RANGED_ONLY,
        ARCH_CRIT | ARCH_ONHIT,
        46,
    ), // Runaan's Hurricane
    im(
        3087,
        0,
        IT_AD | IT_AS | IT_ONHIT | IT_RUSH_CORE,
        ARCH_CRIT | ARCH_ONHIT,
        42,
    ), // Statikk Shiv
    im(3094, 0, IT_CRIT | IT_AS, ARCH_CRIT, 44),               // Rapid Firecannon
    im(
        3072,
        0,
        IT_AD | IT_SELF_HEAL_AMP | IT_CAPSTONE | IT_DEFENSIVE,
        ARCH_CRIT | ARCH_CASTER_ADC | ARCH_ONHIT,
        49,
    ), // Bloodthirster
    im(
        3508,
        0,
        IT_CRIT | IT_AD | IT_MANA,
        ARCH_CRIT | ARCH_CASTER_ADC,
        48,
    ), // Essence Reaver
    im(
        6673,
        GRP_LIFELINE,
        IT_CRIT | IT_AD | IT_ANTI_DIVE | IT_DEFENSIVE,
        ARCH_CRIT,
        45,
    ), // Immortal Shieldbow
    im(6675, 0, IT_CRIT | IT_AS, ARCH_CRIT, 45),               // Navori Flickerblade
    im(
        6676,
        0,
        IT_CRIT | IT_AD | IT_LETHALITY | IT_RUSH_CORE,
        ARCH_CRIT,
        48,
    ), // The Collector
    // --- On-Hit / Hybrid / AD Defense ---
    im(
        6672,
        0,
        IT_AD | IT_AS | IT_ONHIT | IT_RUSH_CORE,
        ARCH_ONHIT | ARCH_CRIT,
        52,
    ), // Kraken Slayer
    im(
        3124,
        0,
        IT_AD | IT_AP | IT_AS | IT_ONHIT | IT_HYBRID_AP,
        ARCH_ONHIT,
        54,
    ), // Guinsoo's Rageblade
    im(
        3153,
        0,
        IT_AD | IT_AS | IT_ONHIT | IT_HP_SHRED | IT_SELF_HEAL_AMP,
        ARCH_ONHIT,
        52,
    ), // Blade of The Ruined King
    im(
        3091,
        0,
        IT_AS | IT_MR | IT_ONHIT | IT_ANTI_AP | IT_DEFENSIVE,
        ARCH_ONHIT | ARCH_AD_BRUISER,
        40,
    ), // Wit's End
    im(
        3302,
        GRP_ARMOR_PEN,
        IT_AD | IT_AS | IT_ONHIT | IT_ARMOR_PEN | IT_MAGIC_PEN | IT_HYBRID_AP | IT_CAPSTONE,
        ARCH_ONHIT,
        52,
    ), // Terminus
    im(
        3115,
        0,
        IT_AP | IT_AS | IT_ONHIT | IT_HYBRID_AP,
        ARCH_AP_ASSASSIN | ARCH_AP_BURN,
        48,
    ), // Nashor's Tooth
    im(
        3139,
        GRP_QUICKSILVER,
        IT_AD | IT_MR | IT_QSS | IT_ANTI_AP | IT_DEFENSIVE,
        ALL_ADC,
        28,
    ), // Mercurial Scimitar
    im(
        3026,
        0,
        IT_AD | IT_ARMOR | IT_ANTI_DIVE | IT_DEFENSIVE,
        ALL_ADC | ARCH_AD_ASSASSIN | ARCH_AD_BRUISER,
        40,
    ), // Guardian Angel
    // --- Caster ADC / Lethality / AD Assassin ---
    im(
        3004,
        GRP_TEAR,
        IT_AD | IT_MANA | IT_STACKING_EARLY,
        ARCH_CASTER_ADC,
        50,
    ), // Manamune
    im(
        3142,
        0,
        IT_AD | IT_LETHALITY,
        ARCH_AD_ASSASSIN | ARCH_CRIT,
        48,
    ), // Youmuu's Ghostblade
    im(
        6698,
        GRP_HYDRA,
        IT_AD | IT_LETHALITY | IT_MELEE_ONLY,
        ARCH_AD_ASSASSIN,
        48,
    ), // Profane Hydra
    im(
        6699,
        0,
        IT_AD | IT_LETHALITY | IT_ONHIT,
        ARCH_AD_ASSASSIN,
        50,
    ), // Voltaic Cyclosword
    im(
        6694,
        GRP_ARMOR_PEN,
        IT_AD | IT_ARMOR_PEN,
        ARCH_AD_ASSASSIN | ARCH_CASTER_ADC,
        48,
    ), // Serylda's Grudge
    im(
        6695,
        0,
        IT_AD | IT_LETHALITY | IT_ANTI_SHIELD,
        ARCH_AD_ASSASSIN,
        34,
    ), // Serpent's Fang
    im(
        3814,
        0,
        IT_AD | IT_LETHALITY | IT_HP | IT_ANTI_DIVE | IT_ANTI_AP | IT_DEFENSIVE,
        ARCH_AD_ASSASSIN,
        42,
    ), // Edge of Night
    im(6696, 0, IT_AD | IT_LETHALITY, ARCH_AD_ASSASSIN, 44), // Axiom Arc
    im(
        6697,
        0,
        IT_AD | IT_LETHALITY | IT_CAPSTONE | IT_STACKING_EARLY,
        ARCH_AD_ASSASSIN,
        45,
    ), // Hubris
    im(
        3179,
        0,
        IT_AD | IT_LETHALITY | IT_RUSH_CORE,
        ARCH_AD_ASSASSIN,
        46,
    ), // Umbral Glaive
    im(
        3156,
        GRP_LIFELINE,
        IT_AD | IT_MR | IT_ANTI_AP | IT_DEFENSIVE,
        ARCH_CASTER_ADC | ALL_FIGHTER | ARCH_AD_ASSASSIN,
        38,
    ), // Maw of Malmortius
    // --- AD Bruiser / Juggernaut ---
    im(
        3078,
        GRP_SPELLBLADE,
        IT_AD | IT_AS | IT_HP,
        ALL_FIGHTER | ARCH_CASTER_ADC,
        52,
    ), // Trinity Force
    im(
        3071,
        GRP_ARMOR_PEN,
        IT_AD | IT_HP | IT_ARMOR_PEN,
        ALL_FIGHTER,
        50,
    ), // Black Cleaver
    im(
        6610,
        0,
        IT_AD | IT_HP | IT_SELF_HEAL_AMP | IT_MELEE_ONLY,
        ALL_FIGHTER,
        50,
    ), // Sundered Sky
    im(
        6631,
        GRP_HYDRA,
        IT_AD | IT_AS | IT_HP | IT_MELEE_ONLY | IT_RUSH_CORE,
        ALL_FIGHTER,
        50,
    ), // Stridebreaker
    im(
        6692,
        0,
        IT_AD | IT_ANTI_DIVE | IT_RUSH_CORE,
        ARCH_AD_BRUISER | ARCH_AD_ASSASSIN,
        48,
    ), // Eclipse
    im(3161, 0, IT_AD | IT_HP, ALL_FIGHTER | ARCH_CASTER_ADC, 47), // Spear of Shojin
    im(
        3053,
        GRP_LIFELINE,
        IT_AD | IT_HP | IT_ANTI_DIVE | IT_MELEE_ONLY | IT_DEFENSIVE,
        ALL_FIGHTER,
        46,
    ), // Sterak's Gage
    im(
        6333,
        0,
        IT_AD | IT_ARMOR | IT_ANTI_DIVE | IT_MELEE_ONLY | IT_DEFENSIVE,
        ALL_FIGHTER | ARCH_AD_ASSASSIN,
        46,
    ), // Death's Dance
    im(
        3074,
        GRP_HYDRA,
        IT_AD | IT_SELF_HEAL_AMP | IT_MELEE_ONLY | IT_RUSH_CORE,
        ARCH_AD_BRUISER | ARCH_AD_JUGG,
        46,
    ), // Ravenous Hydra
    im(
        3748,
        GRP_HYDRA,
        IT_AD | IT_HP | IT_MELEE_ONLY,
        ARCH_AD_JUGG | ARCH_TANK,
        44,
    ), // Titanic Hydra
    im(3181, 0, IT_AD | IT_HP, ARCH_AD_JUGG | ARCH_AD_BRUISER, 40), // Hullbreaker
    im(
        6609,
        GRP_ANTI_HEAL,
        IT_AD | IT_HP | IT_ANTI_HEAL,
        ALL_FIGHTER | ARCH_AD_ASSASSIN,
        34,
    ), // Chempunk Chainsword
    im(3073, 0, IT_AD | IT_AS | IT_HP, ARCH_AD_BRUISER, 44),       // Experimental Hexplate
    im(
        2501,
        0,
        IT_AD | IT_HP | IT_MELEE_ONLY | IT_CAPSTONE,
        ARCH_AD_JUGG | ARCH_AD_BRUISER,
        46,
    ), // Overlord's Bloodmail
    // --- AP Mage / Assassin / Bruiser ---
    im(
        6655,
        0,
        IT_AP | IT_MANA | IT_RUSH_CORE,
        ARCH_AP_BURST | ARCH_AP_BURN | ARCH_AP_ASSASSIN | ARCH_AP_SUP,
        50,
    ), // Luden's Echo
    im(
        2503,
        0,
        IT_AP | IT_MANA | IT_RUSH_CORE,
        ARCH_AP_BURN | ARCH_AP_BURST | ARCH_AP_SUP,
        50,
    ), // Blackfire Torch
    im(
        3118,
        0,
        IT_AP | IT_MANA | IT_RUSH_CORE,
        ARCH_AP_BURST | ARCH_AP_BURN | ARCH_AP_ASSASSIN | ARCH_AP_SUP,
        48,
    ), // Malignance
    im(
        3003,
        GRP_TEAR | GRP_LIFELINE,
        IT_AP | IT_MANA | IT_ANTI_DIVE | IT_DEFENSIVE | IT_STACKING_EARLY,
        ARCH_AP_BURST | ARCH_AP_BURN,
        46,
    ), // Archangel's Staff
    im(
        6657,
        0,
        IT_AP | IT_HP | IT_MANA | IT_STACKING_EARLY,
        ARCH_AP_BURN | ARCH_AP_BRUISER | ARCH_AP_BURST,
        46,
    ), // Rod of Ages
    im(
        6653,
        0,
        IT_AP | IT_HP | IT_HP_SHRED,
        ARCH_AP_BURN | ARCH_AP_BRUISER | ARCH_AP_SUP,
        52,
    ), // Liandry's Torment
    im(4645, 0, IT_AP | IT_ANTI_SHIELD, ALL_AP_CARRY, 52), // Shadowflame
    im(
        4646,
        0,
        IT_AP | IT_RUSH_CORE,
        ARCH_AP_BURST | ARCH_AP_ASSASSIN,
        47,
    ), // Stormsurge
    im(
        3100,
        GRP_SPELLBLADE,
        IT_AP,
        ARCH_AP_ASSASSIN | ARCH_AP_BURST,
        49,
    ), // Lich Bane
    im(
        4633,
        0,
        IT_AP | IT_HP | IT_SELF_HEAL_AMP | IT_HYBRID_AP,
        ARCH_AP_BRUISER | ARCH_AP_BURN,
        49,
    ), // Riftmaker
    im(
        4628,
        0,
        IT_AP,
        ARCH_AP_BURST | ARCH_AP_BURN | ARCH_AP_SUP,
        48,
    ), // Horizon Focus
    im(
        4629,
        0,
        IT_AP | IT_HP,
        ARCH_AP_BURST | ARCH_AP_BURN | ARCH_AP_BRUISER,
        47,
    ), // Cosmic Drive
    im(
        3116,
        0,
        IT_AP | IT_HP,
        ARCH_AP_BURN | ARCH_AP_BRUISER | ARCH_AP_SUP,
        44,
    ), // Rylai's Crystal Scepter
    im(
        3089,
        0,
        IT_AP | IT_CAPSTONE,
        ARCH_AP_BURST | ARCH_AP_BURN | ARCH_AP_ASSASSIN,
        56,
    ), // Rabadon's Deathcap
    im(3135, GRP_MAGIC_PEN, IT_AP | IT_MAGIC_PEN, ALL_AP_CARRY, 46), // Void Staff
    im(
        3137,
        GRP_MAGIC_PEN,
        IT_AP | IT_MAGIC_PEN | IT_HEAL_SHIELD,
        ALL_AP_CARRY,
        45,
    ), // Cryptbloom
    im(
        8010,
        GRP_MAGIC_PEN,
        IT_AP | IT_HP | IT_MAGIC_PEN,
        ARCH_AP_BRUISER | ARCH_AP_BURN,
        48,
    ), // Bloodletter's Curse
    im(
        3157,
        0,
        IT_AP | IT_ARMOR | IT_ANTI_DIVE | IT_HYBRID_AP | IT_DEFENSIVE,
        ALL_AP,
        44,
    ), // Zhonya's Hourglass
    im(
        3102,
        0,
        IT_AP | IT_MR | IT_ANTI_AP | IT_DEFENSIVE,
        ALL_AP,
        36,
    ), // Banshee's Veil
    im(
        3165,
        GRP_ANTI_HEAL,
        IT_AP | IT_HP | IT_ANTI_HEAL,
        ALL_AP | ARCH_ENCHANTER,
        32,
    ), // Morellonomicon
    im(
        3152,
        0,
        IT_AP | IT_HP,
        ARCH_AP_ASSASSIN | ARCH_AP_BURST | ARCH_AP_SUP,
        45,
    ), // Hextech Rocketbelt
    // --- Tank & Support ---
    im(
        3068,
        GRP_IMMOLATE,
        IT_HP | IT_ARMOR | IT_RUSH_CORE,
        ARCH_TANK,
        50,
    ), // Sunfire Aegis
    im(
        6664,
        GRP_IMMOLATE,
        IT_HP | IT_MR | IT_ANTI_AP | IT_RUSH_CORE,
        ARCH_TANK,
        50,
    ), // Hollow Radiance
    im(
        3084,
        0,
        IT_HP | IT_STACKING_EARLY,
        ARCH_TANK | ARCH_AD_JUGG,
        44,
    ), // Heartsteel
    im(
        6662,
        GRP_SPELLBLADE,
        IT_HP | IT_ARMOR,
        ARCH_TANK | ALL_FIGHTER,
        46,
    ), // Iceborn Gauntlet
    im(
        2502,
        0,
        IT_HP | IT_ARMOR | IT_SELF_HEAL_AMP,
        ARCH_TANK | ARCH_AP_BRUISER,
        50,
    ), // Unending Despair
    im(
        6665,
        0,
        IT_HP | IT_ARMOR | IT_MR | IT_CAPSTONE | IT_DEFENSIVE,
        ARCH_TANK | ALL_FIGHTER | ARCH_AP_BRUISER | ARCH_ONHIT,
        52,
    ), // Jak'Sho, The Protean
    im(
        3075,
        GRP_ANTI_HEAL,
        IT_HP | IT_ARMOR | IT_ANTI_HEAL,
        ARCH_TANK | ALL_FIGHTER | ARCH_TANK_SUP | ARCH_AP_BRUISER,
        42,
    ), // Thornmail
    im(
        3143,
        0,
        IT_HP | IT_ARMOR | IT_ANTI_CRIT | IT_DEFENSIVE,
        ARCH_TANK | ALL_FIGHTER | ARCH_TANK_SUP | ARCH_AP_BRUISER,
        38,
    ), // Randuin's Omen
    im(
        3110,
        0,
        IT_ARMOR | IT_MANA | IT_ANTI_AS | IT_DEFENSIVE,
        ARCH_TANK | ARCH_TANK_SUP | ALL_FIGHTER | ARCH_AP_BRUISER,
        40,
    ), // Frozen Heart
    im(
        2504,
        0,
        IT_HP | IT_MR | IT_ANTI_AP | IT_DEFENSIVE,
        ARCH_TANK | ALL_FIGHTER | ARCH_TANK_SUP | ARCH_AP_BRUISER,
        44,
    ), // Kaenic Rookern
    im(
        4401,
        0,
        IT_HP | IT_MR | IT_ANTI_AP | IT_DEFENSIVE,
        ARCH_TANK | ALL_FIGHTER | ARCH_AP_BRUISER,
        38,
    ), // Force of Nature
    im(
        3065,
        0,
        IT_HP | IT_MR | IT_ANTI_AP | IT_SELF_HEAL_AMP | IT_DEFENSIVE,
        ARCH_TANK | ALL_FIGHTER | ARCH_AP_BRUISER,
        42,
    ), // Spirit Visage
    im(
        3742,
        0,
        IT_HP | IT_ARMOR,
        ARCH_TANK | ARCH_AD_JUGG | ARCH_TANK_SUP | ARCH_AP_BRUISER,
        40,
    ), // Dead Man's Plate
    im(3083, 0, IT_HP, ARCH_TANK | ARCH_TANK_SUP, 36), // Warmog's Armor
    im(
        8020,
        0,
        IT_HP | IT_MR | IT_ANTI_AP,
        ARCH_TANK | ARCH_TANK_SUP | ARCH_AP_BRUISER,
        38,
    ), // Abyssal Mask
    im(
        3190,
        0,
        IT_HP | IT_ARMOR | IT_MR | IT_ANTI_DIVE | IT_DEFENSIVE,
        ARCH_TANK_SUP | ARCH_ENCHANTER,
        52,
    ), // Locket of the Iron Solari
    im(
        3109,
        0,
        IT_HP | IT_ARMOR | IT_ANTI_DIVE | IT_DEFENSIVE,
        ARCH_TANK_SUP,
        50,
    ), // Knight's Vow
    im(3050, 0, IT_HP | IT_ARMOR | IT_MR, ARCH_TANK_SUP, 46), // Zeke's Convergence
    im(6617, 0, IT_AP | IT_HP | IT_HEAL_SHIELD, ARCH_ENCHANTER, 52), // Moonstone Renewer
    im(
        6620,
        0,
        IT_AP | IT_HP | IT_HEAL_SHIELD | IT_RUSH_CORE,
        ARCH_ENCHANTER,
        48,
    ), // Echoes of Helia
    im(
        3107,
        0,
        IT_HP | IT_HEAL_SHIELD | IT_ANTI_DIVE,
        ARCH_ENCHANTER | ARCH_TANK_SUP,
        48,
    ), // Redemption
    im(3504, 0, IT_AP | IT_HEAL_SHIELD, ARCH_ENCHANTER, 45), // Ardent Censer
    im(6616, 0, IT_AP | IT_HEAL_SHIELD, ARCH_ENCHANTER, 45), // Staff of Flowing Water
    im(
        6621,
        0,
        IT_AP | IT_HEAL_SHIELD | IT_CAPSTONE,
        ARCH_ENCHANTER,
        52,
    ), // Dawncore
    im(
        3222,
        0,
        IT_HP | IT_HEAL_SHIELD | IT_ANTI_AP | IT_QSS | IT_DEFENSIVE,
        ARCH_ENCHANTER | ARCH_TANK_SUP,
        36,
    ), // Mikael's Blessing
    im(2065, 0, IT_AP | IT_MANA, ARCH_ENCHANTER | ARCH_TANK_SUP, 42), // Shurelya's Battlesong
    im(4005, 0, IT_AP | IT_MANA, ARCH_ENCHANTER | ARCH_AP_SUP, 46), // Imperial Mandate
    // --- Season 16 Additions (16.24.1 verified) ---
    im(2512, 0, IT_CRIT | IT_AS, ARCH_CRIT | ARCH_ONHIT, 48), // Fiendhunter Bolts
    im(2523, 0, IT_CRIT | IT_AD, ARCH_CRIT, 48),              // Hexoptics C44
    im(
        3095,
        0,
        IT_CRIT | IT_AD | IT_AS | IT_RUSH_CORE,
        ARCH_CRIT,
        46,
    ), // Stormrazor
    im(
        3146,
        0,
        IT_AP | IT_AD | IT_SELF_HEAL_AMP | IT_HYBRID_AP,
        ARCH_AP_ASSASSIN,
        49,
    ), // Hextech Gunblade
    im(
        2517,
        0,
        IT_AD | IT_SELF_HEAL_AMP,
        ARCH_AD_BRUISER | ARCH_AD_JUGG,
        49,
    ), // Endless Hunger
    im(
        2510,
        GRP_SPELLBLADE,
        IT_AP | IT_HP | IT_AS | IT_HYBRID_AP,
        ARCH_AP_ASSASSIN,
        49,
    ), // Dusk and Dawn
    im(2520, 0, IT_AD | IT_LETHALITY, ARCH_AD_ASSASSIN, 51),  // Bastionbreaker
    im(2524, 0, IT_HP | IT_ARMOR | IT_MR, ARCH_TANK_SUP, 48), // Bandlepipes
    im(2522, 0, IT_AP | IT_MANA, ARCH_AP_BURST | ARCH_AP_BURN, 48), // Actualizer
    im(
        2526,
        0,
        IT_HP | IT_MANA | IT_HEAL_SHIELD,
        ARCH_ENCHANTER,
        44,
    ), // Whispering Circlet
    im(
        2525,
        GRP_LIFELINE,
        IT_HP | IT_ANTI_DIVE | IT_DEFENSIVE,
        ARCH_TANK | ARCH_AD_JUGG | ARCH_TANK_SUP,
        46,
    ), // Protoplasm Harness
];

pub fn item_meta(id: u32) -> Option<&'static ItemMeta> {
    ITEM_META.iter().find(|m| m.id == id)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemStats {
    pub id: u32,
    pub ad: u16,
    pub ap: u16,
    pub as_pct: u8,
    pub crit: u8,
    pub lethality: u8,
    pub armor_pen: u8,
    pub magic_pen_pct: u8,
    pub magic_pen_flat: u8,
    pub haste: u8,
    pub hp: u16,
    pub armor: u16,
    pub mr: u16,
    pub mana: u16,
    pub ms_pct: u8,
    pub hsp_pct: u8,
    pub vamp_pct: u8,
}

macro_rules! item_stats {
    ($(($id:literal, $ad:literal, $ap:literal, $as_pct:literal, $crit:literal, $lethality:literal, $armor_pen:literal, $magic_pen_pct:literal, $magic_pen_flat:literal, $haste:literal, $hp:literal, $armor:literal, $mr:literal, $mana:literal, $ms_pct:literal, $hsp_pct:literal, $vamp_pct:literal)),+ ,) => {
        pub const ITEM_STATS: &[ItemStats] = &[
            $(ItemStats {
                id: $id,
                ad: $ad,
                ap: $ap,
                as_pct: $as_pct,
                crit: $crit,
                lethality: $lethality,
                armor_pen: $armor_pen,
                magic_pen_pct: $magic_pen_pct,
                magic_pen_flat: $magic_pen_flat,
                haste: $haste,
                hp: $hp,
                armor: $armor,
                mr: $mr,
                mana: $mana,
                ms_pct: $ms_pct,
                hsp_pct: $hsp_pct,
                vamp_pct: $vamp_pct,
            }),+
        ];
    }
}
include!("../../../assets/items/16.24.1/item_stats.in");

pub fn item_stats(id: u32) -> ItemStats {
    ITEM_STATS
        .binary_search_by_key(&id, |s| s.id)
        .ok()
        .map_or(ItemStats::default(), |i| ITEM_STATS[i])
}

/// Bounded gold-efficiency stat affinity (-8..=18) derived from real patch 16.24.1 stats.
pub fn archetype_stat_affinity(
    arch_bit: u16,
    stats: ItemStats,
    gold: u16,
    ad_share: u8,
    ap_share: u8,
) -> i32 {
    if gold == 0 {
        return 0;
    }
    let ad = i32::from(stats.ad);
    let ap = i32::from(stats.ap);
    let as_p = i32::from(stats.as_pct);
    let crit = i32::from(stats.crit);
    let leth = i32::from(stats.lethality);
    let apen = i32::from(stats.armor_pen);
    let mp_pct = i32::from(stats.magic_pen_pct);
    let mp_flat = i32::from(stats.magic_pen_flat);
    let haste = i32::from(stats.haste);
    let hp = i32::from(stats.hp);
    let armor = i32::from(stats.armor);
    let mr = i32::from(stats.mr);
    let ms = i32::from(stats.ms_pct);
    let hsp = i32::from(stats.hsp_pct);
    let vamp = i32::from(stats.vamp_pct);

    let raw = match arch_bit {
        ARCH_CRIT => ad * 22 + crit * 45 + as_p * 20 + apen * 22 + vamp * 24 + ms * 35,
        ARCH_ONHIT => as_p * 34 + ad * 18 + ap * 14 + apen * 18 + mp_pct * 18 + vamp * 20,
        ARCH_CASTER_ADC => ad * 26 + haste * 30 + apen * 24 + leth * 25 + crit * 14 + hp,
        ARCH_AP_BURST => ap * 24 + mp_flat * 70 + mp_pct * 30 + haste * 22 + hp * 2,
        ARCH_AP_BURN => ap * 22 + hp * 4 + haste * 28 + mp_pct * 26 + mp_flat * 30,
        ARCH_AP_BRUISER => ap * 18 + hp * 6 + haste * 26 + armor * 20 + mr * 20 + mp_pct * 20,
        ARCH_AP_ASSASSIN => ap * 24 + mp_flat * 75 + as_p * 12 + ms * 45 + haste * 18 + vamp * 18,
        ARCH_AD_BRUISER => ad * 24 + hp * 5 + haste * 28 + as_p * 14 + armor * 16 + mr * 16,
        ARCH_AD_JUGG => ad * 20 + hp * 6 + armor * 20 + mr * 20 + haste * 22 + ms * 35,
        ARCH_AD_ASSASSIN => ad * 26 + leth * 80 + apen * 26 + haste * 24 + ms * 45,
        ARCH_TANK | ARCH_TANK_SUP => {
            let aw = 20 + i32::from(ad_share) / 3;
            let mw = 20 + i32::from(ap_share) / 3;
            hp * 5 + armor * aw + mr * mw + haste * 20 + ms * 30
        }
        ARCH_ENCHANTER => hsp * 110 + haste * 34 + ap * 14 + hp * 3 + ms * 35,
        ARCH_AP_SUP => ap * 22 + mp_flat * 65 + mp_pct * 26 + haste * 28 + hp * 2,
        _ => 0,
    };
    let g = i32::from(gold.max(1000));
    ((raw / g) * 6 - 2).clamp(-8, 18)
}

/// Mechanical item-to-item synergy bonus and anchor item ID already in `built_ids`.
pub fn item_synergy_bonus(candidate_id: u32, built_ids: &[u32]) -> (i32, Option<u32>) {
    let mut built_crit = 0u16;
    let mut first_crit = None;
    let mut built_ap = 0u16;
    let mut top_ap = (0u16, None);
    let mut built_resists = 0u16;
    let mut top_resist = (0u16, None);
    let mut built_hp = 0u16;
    let mut top_hp = (0u16, None);
    let mut built_mana = 0u16;
    let mut top_mana = (0u16, None);
    let mut built_ad_items = 0u8;
    let mut has_heartsteel = false;
    let mut has_terminus = false;
    let mut first_onhit = None;
    let mut first_burn = None;
    let mut enchanter_cnt = 0u8;
    let mut first_enchanter = None;
    let mut first_self_heal_shield = None;
    let mut first_burst = None;
    let mut first_bruiser = None;

    for &bid in built_ids {
        let st = item_stats(bid);
        let eff_crit = if bid == 3032 && st.crit == 0 {
            25 // Yun Tal Wildarrows permanently stacks to 25% crit via passive
        } else {
            st.crit
        };
        if eff_crit > 0 {
            built_crit += u16::from(eff_crit);
            if first_crit.is_none() {
                first_crit = Some(bid);
            }
        }
        if st.ap > 0 {
            built_ap += st.ap;
            if st.ap > top_ap.0 {
                top_ap = (st.ap, Some(bid));
            }
        }
        let res = st.armor + st.mr;
        if res > 0 {
            built_resists += res;
            if res > top_resist.0 {
                top_resist = (res, Some(bid));
            }
        }
        if st.hp > 0 {
            built_hp += st.hp;
            if st.hp > top_hp.0 {
                top_hp = (st.hp, Some(bid));
            }
        }
        if st.mana > 0 {
            built_mana += st.mana;
            if st.mana > top_mana.0 {
                top_mana = (st.mana, Some(bid));
            }
        }
        if st.ad >= 30 {
            built_ad_items += 1;
        }
        if bid == 3084 {
            has_heartsteel = true;
        }
        if bid == 3302 {
            has_terminus = true;
        }
        if matches!(bid, 3124 | 3302 | 3115 | 3153 | 6672) && first_onhit.is_none() {
            first_onhit = Some(bid);
        }
        if matches!(bid, 6653 | 2503 | 3116 | 4633) && first_burn.is_none() {
            first_burn = Some(bid);
        }
        if matches!(bid, 6617 | 6620 | 3107 | 3504 | 6616 | 3222 | 2065) {
            enchanter_cnt += 1;
            if first_enchanter.is_none() {
                first_enchanter = Some(bid);
            }
        }
        if matches!(bid, 6610 | 3053 | 4633 | 2502 | 3072 | 6692 | 3074)
            && first_self_heal_shield.is_none()
        {
            first_self_heal_shield = Some(bid);
        }
        if matches!(bid, 4646 | 6655 | 3100 | 3118) && first_burst.is_none() {
            first_burst = Some(bid);
        }
        if matches!(bid, 6610 | 3078 | 6631 | 6692) && first_bruiser.is_none() {
            first_bruiser = Some(bid);
        }
    }

    // Crit-cap discipline: never waste gold over-capping past 100% crit chance.
    if built_crit >= 100 && item_meta(candidate_id).is_some_and(|m| (m.traits & IT_CRIT) != 0) {
        return (-24, None);
    }

    match candidate_id {
        3031 => {
            // Infinity Edge scales with built crit chance
            if built_crit >= 50 {
                (20, first_crit)
            } else if built_crit >= 25 {
                (10, first_crit)
            } else {
                (-16, None)
            }
        }
        3089 => {
            // Rabadon's Deathcap multiplies built AP
            if built_ap >= 160 {
                (22, top_ap.1)
            } else if built_ap >= 90 {
                (12, top_ap.1)
            } else {
                (-18, None)
            }
        }
        6665 => {
            // Jak'Sho pairs with Terminus (LCK/Worlds on-hit combo) and multiplies built resists
            if has_terminus {
                (22, Some(3302))
            } else if built_resists >= 80 {
                (18, top_resist.1)
            } else if built_resists >= 40 {
                (10, top_resist.1)
            } else {
                (0, None)
            }
        }
        2522 => {
            // Actualizer scales with built mana pool
            if built_mana >= 600 {
                (16, top_mana.1)
            } else {
                (0, None)
            }
        }
        3036 | 3033 | 6694 => {
            // Late % Armor Pen scales with accumulated AD items
            if built_ad_items >= 2 {
                (10, first_crit.or(first_bruiser))
            } else {
                (0, None)
            }
        }
        3053 => {
            if built_hp >= 700 {
                (12, top_hp.1)
            } else {
                (0, None)
            }
        }
        6333 => {
            if first_bruiser.is_some() {
                (8, first_bruiser)
            } else {
                (0, None)
            }
        }
        2501 | 2502 | 3748 | 4633 => {
            // Heartsteel / high-HP scalers
            if has_heartsteel {
                (16, Some(3084))
            } else if built_hp >= 700 {
                (16, top_hp.1)
            } else if matches!(candidate_id, 4633) && first_burn.is_some() {
                (14, first_burn)
            } else {
                (0, None)
            }
        }
        3124 | 3302 | 3115 | 3153 | 6672 => {
            if first_onhit.is_some() {
                (12, first_onhit)
            } else {
                (0, None)
            }
        }
        6653 | 2503 | 3116 => {
            if first_burn.is_some() {
                (14, first_burn)
            } else {
                (0, None)
            }
        }
        6621 => {
            // Dawncore scales with enchanter / HSP items
            if enchanter_cnt >= 2 {
                (20, first_enchanter)
            } else if enchanter_cnt == 1 {
                (6, first_enchanter)
            } else {
                (0, None)
            }
        }
        3065 => {
            // Spirit Visage amplifies self-heal/shield cores
            if first_self_heal_shield.is_some() {
                (12, first_self_heal_shield)
            } else {
                (0, None)
            }
        }
        4645 => {
            // Shadowflame pairs strongly with burst AP cores
            if first_burst.is_some() {
                (10, first_burst)
            } else {
                (0, None)
            }
        }
        3161 | 3071 => {
            if first_bruiser.is_some() {
                (8, first_bruiser)
            } else {
                (0, None)
            }
        }
        _ => (0, None),
    }
}
