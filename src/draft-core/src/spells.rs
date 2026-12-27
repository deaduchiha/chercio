use crate::builds::{BuildArchetype, EnemyThreatSummary, SummonerSpell};
use crate::matchups::{is_early_invader, is_heavy_ganker_jg, is_mega_healer_champ};
use crate::tactics::{ENCHANTER, POKE, champion_profile};
use crate::{CHAMPIONS, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellReason {
    JungleStandardSmite,
    JungleGhostTempo,
    JungleIgniteInvade,
    JungleExhaustInvade(usize),
    YuumiNoFlash,
    FlashlessMobileKit,
    CleanseVsLaneCc(usize),
    CleanseVsCompCc(usize),
    ExhaustVsBurst(usize),
    ExhaustVsAllInLane(usize),
    IgniteVsSustain(usize),
    IgniteKillPressure,
    TeleportMacro,
    TeleportVsPoke(usize),
    GhostRunDown,
    GhostKiteFrontline(usize),
    BarrierDuelSafety,
    BarrierVsBurst(usize),
    HealEnchanterSynergy,
    HealLaneSustain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellPlan {
    pub primary: [SummonerSpell; 2],
    pub reason: SpellReason,
    pub alternate: Option<([SummonerSpell; 2], SpellReason)>,
}

#[derive(Clone, Copy, Debug)]
pub struct SpellContext<'a> {
    pub champ_id: usize,
    pub role: Role,
    pub archetype: BuildArchetype,
    pub kit_flags: u16,
    pub enemy_laner: Option<usize>,
    pub enemy_partner: Option<usize>,
    pub enemy_jg: Option<usize>,
    pub ally_partner: Option<usize>,
    pub enemies: &'a [usize],
    pub threats: &'a EnemyThreatSummary,
    pub range_disadvantage: bool,
}

fn same_spell_pair(a: [SummonerSpell; 2], b: [SummonerSpell; 2]) -> bool {
    (a[0] == b[0] && a[1] == b[1]) || (a[0] == b[1] && a[1] == b[0])
}

fn make_plan(
    primary: [SummonerSpell; 2],
    reason: SpellReason,
    alternate: Option<([SummonerSpell; 2], SpellReason)>,
) -> SpellPlan {
    let clean_alt =
        alternate.filter(|(alt, _)| alt[0] != alt[1] && !same_spell_pair(primary, *alt));
    SpellPlan {
        primary,
        reason,
        alternate: clean_alt,
    }
}

fn is_melee_burst_assassin_mid(key: u16) -> bool {
    matches!(
        key,
        238 | 91 | 105 | 246 | 84 | 55 | 950 | 245 | 131 | 39 | 80 | 157 | 777
    )
}

fn is_ranged_burst_mid(key: u16) -> bool {
    matches!(key, 134 | 7 | 142 | 103 | 1 | 99)
}

fn is_long_range_waveclear_mage(key: u16) -> bool {
    matches!(key, 101 | 99 | 910 | 115 | 161 | 61 | 112 | 268 | 34)
}

fn is_squishy_artillery_or_control_mid(key: u16) -> bool {
    matches!(key, 99 | 101 | 161 | 910 | 115 | 800 | 45 | 61 | 112 | 134)
}

fn is_all_in_burst_adc(key: u16) -> bool {
    matches!(key, 360 | 895 | 18 | 119 | 236 | 429 | 157)
}

fn is_mid_lane_lethal_cc(key: u16) -> bool {
    matches!(key, 4 | 127 | 142 | 1 | 45 | 134 | 99 | 103 | 711 | 80)
}

fn is_mid_lane_moderate_cc(key: u16) -> bool {
    matches!(key, 518 | 25 | 13 | 147 | 800 | 50)
}

fn is_jg_cleanse_cc(key: u16) -> bool {
    matches!(key, 113 | 32 | 60 | 57 | 111 | 80 | 25 | 127 | 9)
}

fn is_bot_lane_hard_cc(key: u16) -> bool {
    matches!(
        key,
        89 | 22 | 110 | 25 | 99 | 147 | 44 | 888 | 1 | 518 | 45 | 143 | 32 | 80
    )
}

fn is_bot_lane_moderate_cc(key: u16) -> bool {
    matches!(key, 267 | 432 | 800 | 50 | 43 | 16 | 222)
}

fn is_global_or_dive_cleanse_cc(key: u16) -> bool {
    matches!(key, 4 | 127 | 113 | 32 | 60 | 142 | 1 | 103 | 711 | 57)
}

fn is_top_melee_cleanse_cc(key: u16) -> bool {
    matches!(key, 58 | 85 | 80 | 57 | 127 | 13 | 44)
}

fn recommend_jungle_spells(ctx: SpellContext<'_>, key: u16) -> SpellPlan {
    use SummonerSpell::*;
    let enemy_jg_key = ctx.enemy_jg.map(|id| CHAMPIONS[id].key);
    let enemy_jg_invader = ctx
        .enemy_jg
        .filter(|&id| is_early_invader(CHAMPIONS[id].key));

    if key == 35 {
        // Shaco Jungle runs Ignite + Smite for lethal invade/dueling pressure.
        let alt = if let Some(ejg) = enemy_jg_invader {
            ([Exhaust, Smite], SpellReason::JungleExhaustInvade(ejg))
        } else {
            ([Flash, Smite], SpellReason::JungleStandardSmite)
        };
        return make_plan([Ignite, Smite], SpellReason::JungleIgniteInvade, Some(alt));
    }

    if matches!(key, 120 | 77 | 2 | 887 | 82 | 122 | 27) {
        return make_plan(
            [Ghost, Smite],
            SpellReason::JungleGhostTempo,
            Some(([Flash, Smite], SpellReason::JungleStandardSmite)),
        );
    }

    if key == 30 {
        if let Some(ejg) = enemy_jg_invader {
            return make_plan(
                [Exhaust, Smite],
                SpellReason::JungleExhaustInvade(ejg),
                Some(([Flash, Smite], SpellReason::JungleStandardSmite)),
            );
        }
        let alt_reason = if let Some(ejg) = ctx.enemy_jg {
            SpellReason::JungleExhaustInvade(ejg)
        } else if let Some(diver) = ctx.threats.top_diver {
            SpellReason::ExhaustVsBurst(diver)
        } else {
            SpellReason::JungleStandardSmite
        };
        let _ = enemy_jg_key;
        return make_plan(
            [Flash, Smite],
            SpellReason::JungleStandardSmite,
            Some(([Exhaust, Smite], alt_reason)),
        );
    }

    if matches!(key, 11 | 233 | 102 | 48 | 106 | 19 | 200) {
        return make_plan(
            [Flash, Smite],
            SpellReason::JungleStandardSmite,
            Some(([Ghost, Smite], SpellReason::GhostRunDown)),
        );
    }

    let alt = matches!(
        ctx.archetype,
        BuildArchetype::AdBruiser
            | BuildArchetype::AdJuggernaut
            | BuildArchetype::ApBruiser
            | BuildArchetype::TankArmor
            | BuildArchetype::TankMr
    )
    .then_some(([Ghost, Smite], SpellReason::GhostRunDown));

    make_plan([Flash, Smite], SpellReason::JungleStandardSmite, alt)
}

fn is_top_sustain_laner(key: u16) -> bool {
    is_mega_healer_champ(key) || matches!(key, 114 | 39 | 777 | 48 | 23 | 106 | 75 | 887 | 2)
}

fn recommend_top_spells(ctx: SpellContext<'_>, key: u16) -> SpellPlan {
    use SummonerSpell::*;
    let laner = ctx.enemy_laner;
    let laner_key = laner.map(|id| CHAMPIONS[id].key);
    let laner_is_poke = laner.is_some_and(|id| champion_profile(id).tags.has(POKE));
    let laner_is_mega_healer = laner_key.is_some_and(is_mega_healer_champ);
    let laner_is_sustain = laner_key.is_some_and(is_top_sustain_laner);
    let enemy_ranged_count = ctx
        .enemies
        .iter()
        .filter(|&&e| champion_profile(e).range >= 2)
        .count();
    let heavy_ganker = ctx
        .enemy_jg
        .is_some_and(|id| is_heavy_ganker_jg(CHAMPIONS[id].key));
    let is_melee = (ctx.kit_flags & crate::builds::KIT_MELEE) != 0;

    // Camille: Teleport + Ignite when lane is safe, Flash + Teleport vs poke/heavy gank pressure.
    if key == 164 {
        if ctx.range_disadvantage || laner_is_poke || heavy_ganker {
            return make_plan(
                [Flash, Teleport],
                laner
                    .filter(|_| laner_is_poke)
                    .map_or(SpellReason::TeleportMacro, SpellReason::TeleportVsPoke),
                Some(([Teleport, Ignite], SpellReason::FlashlessMobileKit)),
            );
        }
        let reason = laner.filter(|_| laner_is_mega_healer).map_or(
            SpellReason::FlashlessMobileKit,
            SpellReason::IgniteVsSustain,
        );
        return make_plan(
            [Teleport, Ignite],
            reason,
            Some(([Flash, Teleport], SpellReason::TeleportMacro)),
        );
    }

    // Gwen: Teleport + Ignite into melee sustain/duelists, Teleport + Ghost otherwise.
    if key == 887 {
        let melee_duelist = laner.is_some_and(|id| {
            let p = champion_profile(id);
            p.range == 0 && (is_mega_healer_champ(CHAMPIONS[id].key) || p.frontline >= 2)
        });
        if melee_duelist {
            return make_plan(
                [Teleport, Ignite],
                laner.filter(|_| laner_is_mega_healer).map_or(
                    SpellReason::FlashlessMobileKit,
                    SpellReason::IgniteVsSustain,
                ),
                Some(([Teleport, Ghost], SpellReason::GhostRunDown)),
            );
        }
        return make_plan(
            [Teleport, Ghost],
            SpellReason::GhostRunDown,
            Some(([Teleport, Ignite], SpellReason::FlashlessMobileKit)),
        );
    }

    // Singed: Ghost + Teleport staple.
    if key == 27 {
        let alt = if let Some(opp) = laner.filter(|_| laner_is_mega_healer) {
            ([Ghost, Ignite], SpellReason::IgniteVsSustain(opp))
        } else {
            ([Flash, Ghost], SpellReason::GhostRunDown)
        };
        return make_plan([Ghost, Teleport], SpellReason::GhostRunDown, Some(alt));
    }

    // Shaco Top: Teleport + Ignite.
    if key == 35 {
        return make_plan(
            [Teleport, Ignite],
            SpellReason::FlashlessMobileKit,
            Some(([Flash, Teleport], SpellReason::TeleportMacro)),
        );
    }

    // Garen Top: Flash + Ignite staple (TP vs ranged poke, Ghost as alt vs ranged comps).
    if key == 86 {
        if laner_is_poke || ctx.range_disadvantage {
            return make_plan(
                [Flash, Teleport],
                laner
                    .filter(|_| laner_is_poke)
                    .map_or(SpellReason::TeleportMacro, SpellReason::TeleportVsPoke),
                Some(([Flash, Ghost], SpellReason::GhostRunDown)),
            );
        }
        let reason = laner.filter(|_| laner_is_sustain).map_or(
            SpellReason::IgniteKillPressure,
            SpellReason::IgniteVsSustain,
        );
        let alt = if enemy_ranged_count >= 2 {
            ([Flash, Ghost], SpellReason::GhostRunDown)
        } else {
            ([Flash, Teleport], SpellReason::TeleportMacro)
        };
        return make_plan([Flash, Ignite], reason, Some(alt));
    }

    // Immobile run-down juggernauts & split-pushers favoring Ghost primary.
    if matches!(key, 122 | 2 | 23 | 75) {
        let alt = if matches!(key, 122 | 23)
            && let Some(opp) = laner.filter(|_| laner_is_sustain)
        {
            ([Flash, Ignite], SpellReason::IgniteVsSustain(opp))
        } else {
            ([Flash, Teleport], SpellReason::TeleportMacro)
        };
        return make_plan([Flash, Ghost], SpellReason::GhostRunDown, Some(alt));
    }

    // Quantitative scoring for remaining Top laners (TP vs Ignite vs Ghost).
    let is_kill_bully = matches!(
        key,
        92 | 58 | 240 | 80 | 19 | 17 | 133 | 166 | 68 | 114 | 39 | 157 | 777 | 875 | 48 | 84
    );
    let is_semi_bully = matches!(key, 106 | 82 | 266 | 6);
    let is_ghost_friendly = matches!(key, 82 | 106 | 875 | 36 | 48 | 77 | 266 | 8);

    let mut tp_score = 50i32;
    let mut ig_score = 32i32;
    let mut gh_score = 24i32;

    if ctx.archetype.is_tank() {
        tp_score += 26;
        ig_score -= 10;
    }
    if is_melee && (laner_is_poke || ctx.range_disadvantage) {
        tp_score += 22;
        ig_score -= 16;
    }
    if is_kill_bully {
        ig_score += 22;
        if laner_is_sustain {
            ig_score += 20;
        } else if laner.is_some() && !laner_is_poke && !ctx.range_disadvantage {
            ig_score += 12;
        }
    } else if is_semi_bully && laner_is_sustain && !laner_is_poke && !ctx.range_disadvantage {
        ig_score += 22;
    } else if laner_is_mega_healer && !ctx.archetype.is_tank() {
        ig_score += 16;
    }
    if is_ghost_friendly {
        gh_score += 22;
        if enemy_ranged_count >= 3 && ctx.threats.armor_stack < 65 {
            gh_score += 16;
        }
    }
    if key == 19 {
        // Warwick Top loves Barrier baiting.
        let barrier_alt = Some(([Flash, Barrier], SpellReason::BarrierDuelSafety));
        if ig_score >= tp_score && ig_score >= gh_score {
            let ig_reason = laner.filter(|_| laner_is_mega_healer).map_or(
                SpellReason::IgniteKillPressure,
                SpellReason::IgniteVsSustain,
            );
            return make_plan([Flash, Ignite], ig_reason, barrier_alt);
        }
    }

    let tp_reason = if is_melee
        && laner_is_poke
        && let Some(opp) = laner
    {
        SpellReason::TeleportVsPoke(opp)
    } else {
        SpellReason::TeleportMacro
    };
    let ig_reason = if laner_is_sustain && let Some(opp) = laner {
        SpellReason::IgniteVsSustain(opp)
    } else {
        SpellReason::IgniteKillPressure
    };

    let mut opts = [
        (tp_score, [Flash, Teleport], tp_reason),
        (ig_score, [Flash, Ignite], ig_reason),
        (gh_score, [Flash, Ghost], SpellReason::GhostRunDown),
    ];
    opts.sort_by_key(|o| std::cmp::Reverse(o.0));
    make_plan(opts[0].1, opts[0].2, Some((opts[1].1, opts[1].2)))
}

fn recommend_mid_spells(ctx: SpellContext<'_>, key: u16) -> SpellPlan {
    use SummonerSpell::*;
    let laner = ctx.enemy_laner;
    let laner_key = laner.map(|id| CHAMPIONS[id].key);
    let ejg = ctx.enemy_jg;
    let ejg_key = ejg.map(|id| CHAMPIONS[id].key);

    // Lane-scoped Cleanse scoring: ONLY Mid laner and enemy Jungler matter.
    let exempt_cleanse = matches!(key, 3 | 54 | 31 | 14 | 25);
    let is_assassin_mid = matches!(
        key,
        238 | 91 | 105 | 246 | 84 | 55 | 7 | 950 | 245 | 805 | 517 | 131
    );
    let is_squishy_immobile_mid = is_squishy_artillery_or_control_mid(key)
        || matches!(key, 13 | 136 | 34 | 69 | 163 | 90 | 1 | 711 | 142 | 103);

    let mut mid_cleanse_score = 0i32;
    let mut cleanse_src: Option<(usize, bool)> = None;
    if !exempt_cleanse {
        if let (Some(lid), Some(lk)) = (laner, laner_key) {
            if is_mid_lane_lethal_cc(lk) {
                mid_cleanse_score += 40;
                cleanse_src = Some((lid, true));
            } else if is_mid_lane_moderate_cc(lk) {
                mid_cleanse_score += 25;
                cleanse_src = Some((lid, true));
            }
        }
        if let (Some(jid), Some(jk)) = (ejg, ejg_key)
            && is_jg_cleanse_cc(jk)
        {
            mid_cleanse_score += 30;
            if cleanse_src.is_none() {
                cleanse_src = Some((jid, false));
            }
        }
    }

    let trigger_cleanse = if is_assassin_mid {
        mid_cleanse_score >= 65
    } else if is_squishy_immobile_mid {
        mid_cleanse_score >= 40
    } else {
        mid_cleanse_score >= 55
    };

    if trigger_cleanse && let Some((src, is_lane)) = cleanse_src {
        let reason = if is_lane {
            SpellReason::CleanseVsLaneCc(src)
        } else {
            SpellReason::CleanseVsCompCc(src)
        };
        let fallback = if is_assassin_mid {
            ([Flash, Ignite], SpellReason::IgniteKillPressure)
        } else {
            ([Flash, Teleport], SpellReason::TeleportMacro)
        };
        return make_plan([Flash, Cleanse], reason, Some(fallback));
    }

    // Vladimir Mid: Ghost staple.
    if key == 8 {
        let alt = if laner_key.is_some_and(is_mega_healer_champ)
            && let Some(opp) = laner
        {
            ([Flash, Ignite], SpellReason::IgniteVsSustain(opp))
        } else {
            ([Flash, Teleport], SpellReason::TeleportMacro)
        };
        return make_plan([Flash, Ghost], SpellReason::GhostRunDown, Some(alt));
    }

    // Katarina Mid: Ignite staple (Teleport + Ignite alt).
    if key == 55 {
        return make_plan(
            [Flash, Ignite],
            SpellReason::IgniteKillPressure,
            Some(([Teleport, Ignite], SpellReason::FlashlessMobileKit)),
        );
    }

    // Yasuo / Yone Mid.
    if matches!(key, 157 | 777) {
        if let Some(opp) = laner
            && let Some(lk) = laner_key
            && matches!(lk, 238 | 91 | 105 | 246 | 84 | 55 | 80 | 39 | 950)
        {
            return make_plan(
                [Flash, Exhaust],
                SpellReason::ExhaustVsBurst(opp),
                Some(([Flash, Ignite], SpellReason::IgniteKillPressure)),
            );
        }
        if laner_key.is_some_and(is_long_range_waveclear_mage) {
            return make_plan(
                [Flash, Teleport],
                laner.map_or(SpellReason::TeleportMacro, SpellReason::TeleportVsPoke),
                Some(([Flash, Ignite], SpellReason::IgniteKillPressure)),
            );
        }
        return make_plan(
            [Flash, Ignite],
            SpellReason::IgniteKillPressure,
            Some(([Flash, Teleport], SpellReason::TeleportMacro)),
        );
    }

    // Mid assassins & kill-pressure mids.
    if matches!(
        key,
        238 | 91
            | 105
            | 246
            | 84
            | 7
            | 950
            | 245
            | 142
            | 80
            | 166
            | 18
            | 517
            | 131
            | 1
            | 103
            | 711
            | 893
            | 805
    ) {
        let flexible_tp = matches!(key, 103 | 517 | 84 | 7 | 893 | 711 | 245);
        if flexible_tp && laner_key.is_some_and(is_long_range_waveclear_mage) {
            return make_plan(
                [Flash, Teleport],
                SpellReason::TeleportMacro,
                Some(([Flash, Ignite], SpellReason::IgniteKillPressure)),
            );
        }
        let ig_reason = laner
            .filter(|&id| is_mega_healer_champ(CHAMPIONS[id].key))
            .map_or(
                SpellReason::IgniteKillPressure,
                SpellReason::IgniteVsSustain,
            );
        return make_plan(
            [Flash, Ignite],
            ig_reason,
            Some(([Flash, Teleport], SpellReason::TeleportMacro)),
        );
    }

    // Control / scaling mages & tanks default to Teleport.
    let immune_def_pivot = matches!(key, 3 | 50 | 127 | 38 | 54 | 31 | 14 | 4);
    if !immune_def_pivot
        && let Some(opp) = laner
        && let Some(lk) = laner_key
    {
        if is_melee_burst_assassin_mid(lk) {
            return make_plan(
                [Flash, Exhaust],
                SpellReason::ExhaustVsBurst(opp),
                Some(([Flash, Teleport], SpellReason::TeleportMacro)),
            );
        }
        if is_squishy_artillery_or_control_mid(key) && is_ranged_burst_mid(lk) {
            return make_plan(
                [Flash, Barrier],
                SpellReason::BarrierVsBurst(opp),
                Some(([Flash, Teleport], SpellReason::TeleportMacro)),
            );
        }
    }

    let alt = if laner_key.is_some_and(is_melee_burst_assassin_mid)
        && !immune_def_pivot
        && let Some(opp) = laner
    {
        Some(([Flash, Exhaust], SpellReason::ExhaustVsBurst(opp)))
    } else if matches!(key, 4 | 61 | 112 | 134 | 99 | 101 | 161 | 910 | 800) {
        Some(([Flash, Barrier], SpellReason::BarrierDuelSafety))
    } else {
        Some(([Flash, Ignite], SpellReason::IgniteKillPressure))
    };
    make_plan([Flash, Teleport], SpellReason::TeleportMacro, alt)
}

fn recommend_bot_spells(ctx: SpellContext<'_>, key: u16) -> SpellPlan {
    use SummonerSpell::*;
    let is_apc = matches!(key, 115 | 147 | 910 | 30 | 50 | 800 | 63 | 45 | 69 | 134);
    let ally_supp_key = ctx.ally_partner.map(|id| CHAMPIONS[id].key);
    let ally_enchanter_or_warden = ctx.ally_partner.is_some_and(|id| {
        champion_profile(id).tags.has(ENCHANTER)
            || matches!(CHAMPIONS[id].key, 201 | 44 | 223 | 98 | 3)
    });

    // Lane-weighted Bot Cleanse scoring.
    let mut cleanse_score = 0i32;
    let mut cleanse_src: Option<(usize, bool)> = None;
    for &eid in ctx.enemies {
        let ek = CHAMPIONS[eid].key;
        let in_bot = Some(eid) == ctx.enemy_laner || Some(eid) == ctx.enemy_partner;
        if in_bot {
            if is_bot_lane_hard_cc(ek) {
                cleanse_score += 55;
                cleanse_src = Some((eid, true));
            } else if is_bot_lane_moderate_cc(ek) {
                cleanse_score += 15;
                if cleanse_src.is_none() {
                    cleanse_src = Some((eid, true));
                }
            }
        } else if is_global_or_dive_cleanse_cc(ek) {
            cleanse_score += 35;
            if cleanse_src.is_none() {
                cleanse_src = Some((eid, false));
            }
        } else if is_top_melee_cleanse_cc(ek) {
            cleanse_score += 15;
            if cleanse_src.is_none() {
                cleanse_src = Some((eid, false));
            }
        }
    }
    if key == 15 || ally_supp_key == Some(902) {
        cleanse_score -= 30; // Sivir spell shield or Milio AoE cleanse R
    }

    if cleanse_score >= 55
        && let Some((src, is_lane)) = cleanse_src
    {
        let reason = if is_lane {
            SpellReason::CleanseVsLaneCc(src)
        } else {
            SpellReason::CleanseVsCompCc(src)
        };
        let alt = if is_apc {
            ([Flash, Teleport], SpellReason::TeleportMacro)
        } else if matches!(key, 221 | 895) {
            ([Flash, Ghost], SpellReason::GhostRunDown)
        } else {
            ([Flash, Barrier], SpellReason::BarrierDuelSafety)
        };
        return make_plan([Flash, Cleanse], reason, Some(alt));
    }

    if is_apc {
        let enemy_bot_all_in = ctx
            .enemy_laner
            .filter(|&id| is_all_in_burst_adc(CHAMPIONS[id].key));
        if let Some(opp) = enemy_bot_all_in {
            return make_plan(
                [Flash, Barrier],
                SpellReason::BarrierVsBurst(opp),
                Some(([Flash, Teleport], SpellReason::TeleportMacro)),
            );
        }
        return make_plan(
            [Flash, Teleport],
            SpellReason::TeleportMacro,
            Some(([Flash, Barrier], SpellReason::BarrierDuelSafety)),
        );
    }

    // Exhaust check for short-range/duelist ADCs into burst bot carries or extreme unpeeled dive.
    let duelist_adc = matches!(key, 119 | 236 | 145 | 360 | 895 | 18 | 67 | 429 | 29);
    let enemy_all_in_bot = ctx
        .enemy_laner
        .filter(|&id| is_all_in_burst_adc(CHAMPIONS[id].key));
    if duelist_adc
        && (enemy_all_in_bot.is_some()
            || (ctx.threats.burst_dive >= 65 && !ally_enchanter_or_warden))
    {
        let (target, reason) = if let Some(opp) = enemy_all_in_bot {
            (opp, SpellReason::ExhaustVsAllInLane(opp))
        } else {
            let d = ctx.threats.top_diver.unwrap_or(ctx.enemies[0]);
            (d, SpellReason::ExhaustVsBurst(d))
        };
        let _ = target;
        let alt = if matches!(key, 221 | 895) {
            ([Flash, Ghost], SpellReason::GhostRunDown)
        } else {
            ([Flash, Barrier], SpellReason::BarrierDuelSafety)
        };
        return make_plan([Flash, Exhaust], reason, Some(alt));
    }

    // Ghost core carries (Zeri, Nilah) or kiting hypercarries into low-dive tanky comps.
    if matches!(key, 221 | 895) {
        return make_plan(
            [Flash, Ghost],
            SpellReason::GhostRunDown,
            Some(([Flash, Barrier], SpellReason::BarrierDuelSafety)),
        );
    }
    let kite_hypercarry = matches!(key, 29 | 67 | 222 | 15 | 96 | 429);
    if kite_hypercarry
        && (ctx.threats.armor_stack >= 45 || ctx.threats.hp_stack >= 48)
        && ctx.threats.burst_dive < 34
        && let Some(tank) = ctx.threats.top_tank
    {
        return make_plan(
            [Flash, Ghost],
            SpellReason::GhostKiteFrontline(tank),
            Some(([Flash, Barrier], SpellReason::BarrierDuelSafety)),
        );
    }

    let alt = if kite_hypercarry {
        ([Flash, Ghost], SpellReason::GhostRunDown)
    } else if let Some(diver) = ctx
        .threats
        .top_diver
        .filter(|_| ctx.threats.burst_dive >= 45)
    {
        ([Flash, Exhaust], SpellReason::ExhaustVsBurst(diver))
    } else {
        ([Flash, Heal], SpellReason::HealLaneSustain)
    };
    make_plan([Flash, Barrier], SpellReason::BarrierDuelSafety, Some(alt))
}

fn recommend_support_spells(ctx: SpellContext<'_>, key: u16) -> SpellPlan {
    use SummonerSpell::*;
    let enemy_bot_all_in = ctx
        .enemy_laner
        .filter(|&id| is_all_in_burst_adc(CHAMPIONS[id].key));
    let enemy_healer = ctx.threats.top_healer;

    // Yuumi never takes Flash.
    if key == 350 {
        if ctx.threats.healing >= 44
            && ctx.threats.burst_dive < 34
            && let Some(healer) = enemy_healer
        {
            return make_plan(
                [Ignite, Heal],
                SpellReason::IgniteVsSustain(healer),
                Some(([Exhaust, Heal], SpellReason::YuumiNoFlash)),
            );
        }
        return make_plan(
            [Exhaust, Heal],
            SpellReason::YuumiNoFlash,
            Some(([Ignite, Heal], SpellReason::IgniteKillPressure)),
        );
    }

    // Soraka: Barrier primary to survive focus fire.
    if key == 16 {
        let alt = if let Some(diver) = ctx.threats.top_diver {
            ([Flash, Exhaust], SpellReason::ExhaustVsBurst(diver))
        } else {
            ([Flash, Heal], SpellReason::HealEnchanterSynergy)
        };
        return make_plan([Flash, Barrier], SpellReason::BarrierDuelSafety, Some(alt));
    }

    // Artillery AP supports: NEVER default to Ignite.
    if matches!(key, 101 | 161 | 99 | 910 | 800 | 115) {
        if ctx.threats.burst_dive >= 55
            && let Some(diver) = ctx.threats.top_diver
        {
            return make_plan(
                [Flash, Exhaust],
                SpellReason::ExhaustVsBurst(diver),
                Some(([Flash, Barrier], SpellReason::BarrierDuelSafety)),
            );
        }
        if ctx.threats.burst_dive >= 34 {
            return make_plan(
                [Flash, Barrier],
                SpellReason::BarrierDuelSafety,
                Some(([Flash, Heal], SpellReason::HealLaneSustain)),
            );
        }
        return make_plan(
            [Flash, Heal],
            SpellReason::HealLaneSustain,
            Some(([Flash, Barrier], SpellReason::BarrierDuelSafety)),
        );
    }

    // Enchanters.
    if ctx.archetype == BuildArchetype::Enchanter {
        let aggro_enchanter = matches!(key, 43 | 267);
        if ctx.threats.burst_dive >= 42 || enemy_bot_all_in.is_some() {
            let reason = if let Some(opp) = enemy_bot_all_in {
                SpellReason::ExhaustVsAllInLane(opp)
            } else if let Some(diver) = ctx.threats.top_diver {
                SpellReason::ExhaustVsBurst(diver)
            } else {
                SpellReason::ExhaustVsBurst(ctx.enemies.first().copied().unwrap_or(ctx.champ_id))
            };
            let alt = if aggro_enchanter {
                ([Flash, Ignite], SpellReason::IgniteKillPressure)
            } else {
                ([Flash, Heal], SpellReason::HealEnchanterSynergy)
            };
            return make_plan([Flash, Exhaust], reason, Some(alt));
        }
        if (aggro_enchanter || ctx.threats.healing >= 46) && ctx.threats.burst_dive < 34 {
            let reason = enemy_healer.filter(|_| ctx.threats.healing >= 46).map_or(
                SpellReason::IgniteKillPressure,
                SpellReason::IgniteVsSustain,
            );
            return make_plan(
                [Flash, Ignite],
                reason,
                Some(([Flash, Heal], SpellReason::HealEnchanterSynergy)),
            );
        }
        let alt = if let Some(diver) = ctx.threats.top_diver {
            ([Flash, Exhaust], SpellReason::ExhaustVsBurst(diver))
        } else {
            ([Flash, Ignite], SpellReason::IgniteKillPressure)
        };
        return make_plan([Flash, Heal], SpellReason::HealEnchanterSynergy, Some(alt));
    }

    // Wardens.
    if matches!(key, 201 | 44 | 223 | 98 | 3) {
        if ctx.threats.burst_dive >= 34 || enemy_bot_all_in.is_some() {
            let reason = if let Some(opp) = enemy_bot_all_in {
                SpellReason::ExhaustVsAllInLane(opp)
            } else if let Some(diver) = ctx.threats.top_diver {
                SpellReason::ExhaustVsBurst(diver)
            } else {
                SpellReason::ExhaustVsBurst(ctx.enemies.first().copied().unwrap_or(ctx.champ_id))
            };
            return make_plan(
                [Flash, Exhaust],
                reason,
                Some(([Flash, Ignite], SpellReason::IgniteKillPressure)),
            );
        }
        return make_plan(
            [Flash, Ignite],
            SpellReason::IgniteKillPressure,
            Some(([Flash, Heal], SpellReason::HealLaneSustain)),
        );
    }

    // Utility marksmen supports (Senna / Ashe) in low-kill lanes.
    if matches!(key, 235 | 22) && ctx.threats.burst_dive < 48 && ctx.threats.healing < 44 {
        return make_plan(
            [Flash, Heal],
            SpellReason::HealLaneSustain,
            Some((
                [Flash, Exhaust],
                SpellReason::ExhaustVsBurst(
                    ctx.threats
                        .top_diver
                        .unwrap_or(ctx.enemies.first().copied().unwrap_or(ctx.champ_id)),
                ),
            )),
        );
    }

    // Close/mid-range AP supports & engage/hook supports.
    let dive_threshold = if ctx.archetype == BuildArchetype::ApSupport {
        48
    } else {
        55
    };
    if ctx.threats.burst_dive >= dive_threshold
        && let Some(diver) = ctx.threats.top_diver
    {
        return make_plan(
            [Flash, Exhaust],
            SpellReason::ExhaustVsBurst(diver),
            Some(([Flash, Ignite], SpellReason::IgniteKillPressure)),
        );
    }

    let ig_reason = enemy_healer.filter(|_| ctx.threats.healing >= 44).map_or(
        SpellReason::IgniteKillPressure,
        SpellReason::IgniteVsSustain,
    );
    let alt = if let Some(diver) = ctx.threats.top_diver {
        ([Flash, Exhaust], SpellReason::ExhaustVsBurst(diver))
    } else if let Some(opp) = enemy_bot_all_in {
        ([Flash, Exhaust], SpellReason::ExhaustVsAllInLane(opp))
    } else {
        ([Flash, Heal], SpellReason::HealLaneSustain)
    };
    make_plan([Flash, Ignite], ig_reason, Some(alt))
}

pub fn recommend_spell_plan(ctx: SpellContext<'_>) -> SpellPlan {
    let key = CHAMPIONS[ctx.champ_id].key;
    match ctx.role {
        Role::Jungle => recommend_jungle_spells(ctx, key),
        Role::Top => recommend_top_spells(ctx, key),
        Role::Mid => recommend_mid_spells(ctx, key),
        Role::Bottom => recommend_bot_spells(ctx, key),
        Role::Support => recommend_support_spells(ctx, key),
    }
}
