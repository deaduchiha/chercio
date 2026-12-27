use crate::matchups::{
    CounterKind, blocks_key_projectiles, bot_cross_lane_delta, countered_by_enemy, direct_counter,
    flex_role_count, has_channeled_ult, has_point_click_setup, has_reliable_interrupt,
    is_anti_cc_or_suppression, is_armor_counter_into_ad, is_early_invader, is_heavy_ganker_jg,
    is_iconic_duo, is_mega_healer_champ, is_mr_counter_into_ap, is_passive_farmer_jg,
    is_projectile_reliant, is_reset_carry, is_shield_breaker, is_stealth_or_flank_threat,
    is_weakside_anchor, reveals_or_locks_stealth, support_style, support_triangle_beats,
};
use crate::meta::{
    champion_role_profile, concave_role_viability, has_sustained_objective_dps_in_role,
    role_damage_weight, role_meta_adjustment,
};
use crate::tactics::{
    ANTI_DIVE, ANTI_MOBILITY, AOE_WOMBO, BLIND_SAFE, CRIT_AUTO, DamageKind, ENCHANTER,
    GLOBAL_PRESSURE, HEAVY_SHIELDS, HYPERCARRY, KNOCKUP, POKE, SPLIT_PUSH, SUPPRESSION,
    SUSTAIN_HEAL, TANK_SHRED, champion_profile,
};
use crate::{Bans, CHAMPIONS, Draft, ROLES, Role, Sample};
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DraftFilter {
    #[default]
    BestFit,
    SafeBlind,
    NeedAp,
    NeedEngage,
    TankShred,
    MyPool,
}

pub const DRAFT_FILTERS: [DraftFilter; 6] = [
    DraftFilter::BestFit,
    DraftFilter::SafeBlind,
    DraftFilter::NeedAp,
    DraftFilter::NeedEngage,
    DraftFilter::TankShred,
    DraftFilter::MyPool,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompArchetype {
    HardEngage,
    FrontToBack,
    Pick,
    PokeSiege,
    SplitPush,
    ProtectCarry,
    Balanced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompWarning {
    HeavyAd,
    HeavyAp,
    NoFrontline,
    NoEngage,
    LowCc,
    LowWaveclear,
    NoPeel,
    WeakLate,
    LowObjectiveDps,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamProfile {
    pub picked: u8,
    pub ad_pct: u8,
    pub ap_pct: u8,
    pub frontline: u8,
    pub engage: u8,
    pub peel: u8,
    pub cc: u8,
    pub waveclear: u8,
    pub early: u8,
    pub mid: u8,
    pub late: u8,
    pub archetype: CompArchetype,
    pub warnings: Vec<CompWarning>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftReason {
    BalancesDamageAp,
    BalancesDamageAd,
    AddsFrontline,
    AddsHardEngage,
    AddsPeelDisengage,
    AddsWaveclear,
    AddsHardCc,
    CountersEnemyTank(usize),
    CountersEnemyDive(usize),
    CountersEnemyPoke(usize),
    CountersEnemyMobility(usize),
    HardCountersLane(usize),
    KitCountersEnemy(usize),
    StealsGameUlt(usize),
    StacksResistanceIntoComp,
    CountersEnemyComp,
    AddsSplitPushPressure,
    SynergizesWithEnchanter(usize),
    EnablesAllyCarry(usize),
    SynergizesWithKnockup(usize),
    SynergizesWithDive(usize),
    SynergizesWithWombo(usize),
    MidJungleSynergy(usize),
    StrongMidJungleTempo(usize),
    BotLaneSynergy(usize),
    IconicDuo(usize),
    SafeBlindPick,
    FlexPickValue,
    ReliableWeakside,
    MatchesTempoCurve,
    SupportTriangleAdvantage(usize),
    PunishesEnemyJungleTempo(usize),
    AnswersEnemyHealing(usize),
    StrongScaling,
    MatchesLaneMeta,
    CompletesTeamComp,
    InterruptsEnemyChannel(usize),
    BlocksEnemyProjectiles(usize),
    RevealsEnemyStealth(usize),
    CountersBotLanePartner(usize),
    MeleeSynergySetup(usize),
    AddsObjectiveDps,
    FreeScalingLane,
    EnablesResetCarry(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftRisk {
    StacksPhysicalDamage,
    StacksMagicDamage,
    NoTeamFrontline,
    OutrangedInLane(usize),
    CounteredInLane(usize),
    VulnerableToDive(usize),
    PassiveMidJungle(usize),
    ResourceConflict,
    TempoMismatch,
    LowTeamWaveclear,
    NicheRolePick,
    HighBlindExposure(usize),
    BreaksTeamComp,
    CounteredByBotPartner(usize),
    GankVulnerable(usize),
    StacksHealingWeakness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreBreakdown {
    pub comp: u8,
    pub counter: u8,
    pub synergy: u8,
    pub viability: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompDelta {
    pub ad_before: u8,
    pub ad_after: u8,
    pub late_before: u8,
    pub late_after: u8,
    pub frontline_delta: i8,
    pub engage_delta: i8,
    pub cleared_warnings: Vec<CompWarning>,
    pub added_warnings: Vec<CompWarning>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BanReason {
    DeniesEnemyDuo(usize),
    DeniesEnemyComp,
    CountersYourPick(usize),
    ThreatensYourCarry(usize),
    ShutsDownYourDive(usize),
    HighMetaThreat,
    TargetsEnemyOpenRole(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BanSuggestion {
    pub id: usize,
    pub threat_score: u8,
    pub reason: BanReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamePhase {
    EarlyTempo,
    MidSpike,
    LateScaling,
    EvenCurve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyFocus {
    WatchEngage,
    WatchDive,
    WatchPoke,
    WatchScaling,
    WatchFrontline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinPlan {
    pub phase: GamePhase,
    pub style: CompArchetype,
    pub enemy_focus: EnemyFocus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompMatchupEdge {
    Favorable,
    Even,
    Unfavorable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneEdge {
    Ahead,
    Even,
    Behind,
    Unmatched,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftOutlook {
    pub comp_edge: CompMatchupEdge,
    pub top_prio: LaneEdge,
    pub mid_prio: LaneEdge,
    pub bot_prio: LaneEdge,
    pub jg_tempo: LaneEdge,
    pub open_threats: Vec<usize>,
    pub win_plan: WinPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftPick {
    pub id: usize,
    pub fit_score: u8,
    pub breakdown: ScoreBreakdown,
    pub share: u32,
    pub observed: u32,
    pub damage: DamageKind,
    pub reasons: Vec<DraftReason>,
    pub risks: Vec<DraftRisk>,
}

fn clamp_score(value: i32) -> u8 {
    value.clamp(0, 100) as u8
}

/// Smooth non-saturating axis compression so strong picks and elite counterpicks stay separated.
fn soft_axis(raw: i32) -> u8 {
    let d = raw - 50;
    let mapped = if d >= 0 {
        let s = if d <= 30 {
            d
        } else if d <= 60 {
            30 + (d - 30) / 2
        } else {
            45 + (d - 60) / 4
        };
        50 + s
    } else {
        let a = -d;
        let s = if a <= 30 {
            a
        } else if a <= 60 {
            30 + (a - 30) / 2
        } else {
            45 + (a - 60) / 4
        };
        50 - s
    };
    mapped.clamp(1, 99) as u8
}

fn classify_archetype(ids: &[usize]) -> CompArchetype {
    let picked = ids.len() as u32;
    if picked < 2 {
        return CompArchetype::Balanced;
    }
    let mut frontline = 0u32;
    let mut engage = 0u32;
    let mut peel = 0u32;
    let mut cc = 0u32;
    let mut waveclear = 0u32;
    let mut range_sum = 0u32;
    let mut dive = 0u32;
    let mut late = 0u32;
    let mut poke_count = 0u32;
    let mut wombo_count = 0u32;
    let mut enchanter_count = 0u32;
    let mut hyper_count = 0u32;
    let mut split_count = 0u32;
    for &id in ids {
        let prof = champion_profile(id);
        frontline += u32::from(prof.frontline);
        engage += u32::from(prof.engage);
        peel += u32::from(prof.peel);
        cc += u32::from(prof.cc);
        waveclear += u32::from(prof.waveclear);
        range_sum += u32::from(prof.range);
        dive += u32::from(prof.dive);
        late += u32::from(prof.late);
        if prof.tags.has(POKE) {
            poke_count += 1;
        }
        if prof.tags.has(AOE_WOMBO) {
            wombo_count += 1;
        }
        if prof.tags.has(ENCHANTER) {
            enchanter_count += 1;
        }
        if prof.tags.has(HYPERCARRY) {
            hyper_count += 1;
        }
        if prof.tags.has(SPLIT_PUSH) {
            split_count += 1;
        }
    }
    let norm_late = norm_cap(late, picked * 3);
    if enchanter_count >= 1 && hyper_count >= 1 && peel >= 3 {
        CompArchetype::ProtectCarry
    } else if engage >= 5 && (wombo_count >= 2 || cc >= 6) {
        CompArchetype::HardEngage
    } else if poke_count >= 2 || (range_sum * 10 >= picked * 22 && waveclear >= 5) {
        CompArchetype::PokeSiege
    } else if split_count >= 2 && frontline <= 4 {
        CompArchetype::SplitPush
    } else if dive >= 6 && frontline <= 4 {
        CompArchetype::Pick
    } else if frontline >= 4 && (hyper_count >= 1 || norm_late >= 70) {
        CompArchetype::FrontToBack
    } else if engage >= 4 && cc >= 4 {
        CompArchetype::HardEngage
    } else {
        CompArchetype::Balanced
    }
}

fn norm_cap(raw: u32, cap: u32) -> u8 {
    ((raw * 100) / cap.max(1)).min(100) as u8
}

fn is_yasuo_or_samira(key: u16) -> bool {
    matches!(key, 157 | 360)
}

fn push_reason(list: &mut Vec<(i32, DraftReason)>, weight: i32, reason: DraftReason) {
    if weight <= 0 {
        return;
    }
    if let Some(existing) = list.iter_mut().find(|(_, r)| *r == reason) {
        if weight > existing.0 {
            existing.0 = weight;
        }
    } else {
        list.push((weight, reason));
    }
}

fn push_risk(list: &mut Vec<(i32, DraftRisk)>, weight: i32, risk: DraftRisk) {
    if weight <= 0 {
        return;
    }
    if let Some(existing) = list.iter_mut().find(|(_, r)| *r == risk) {
        if weight > existing.0 {
            existing.0 = weight;
        }
    } else {
        list.push((weight, risk));
    }
}

impl Draft {
    pub fn analyze_team(&self, blue: bool) -> TeamProfile {
        let range = if blue { 0..5 } else { 5..10 };
        let mut picked = 0u32;
        let mut ad_sum = 0u32;
        let mut ap_sum = 0u32;
        let mut front_raw = 0u32;
        let mut engage_raw = 0u32;
        let mut peel_raw = 0u32;
        let mut cc_raw = 0u32;
        let mut wave_raw = 0u32;
        let mut early = 0u32;
        let mut mid = 0u32;
        let mut late = 0u32;
        let mut team_ids = Vec::with_capacity(5);
        let mut has_obj_dps = false;

        for (i, pick) in self.picks()[range].iter().enumerate() {
            let Some(id) = *pick else { continue };
            let slot_role = ROLES[i];
            let prof = champion_role_profile(id, slot_role);
            let dw = role_damage_weight(id, slot_role);
            team_ids.push(id);
            picked += 1;
            ad_sum += u32::from(prof.ad) * dw;
            ap_sum += u32::from(prof.ap) * dw;
            front_raw += u32::from(prof.frontline);
            engage_raw += u32::from(prof.engage);
            peel_raw += u32::from(prof.peel);
            cc_raw += u32::from(prof.cc);
            wave_raw += u32::from(prof.waveclear);
            early += u32::from(prof.early);
            mid += u32::from(prof.mid);
            late += u32::from(prof.late);
            if has_sustained_objective_dps_in_role(id, slot_role) {
                has_obj_dps = true;
            }
        }

        if picked == 0 {
            return TeamProfile {
                picked: 0,
                ad_pct: 0,
                ap_pct: 0,
                frontline: 0,
                engage: 0,
                peel: 0,
                cc: 0,
                waveclear: 0,
                early: 0,
                mid: 0,
                late: 0,
                archetype: CompArchetype::Balanced,
                warnings: Vec::new(),
            };
        }

        let dmg_total = (ad_sum + ap_sum).max(1);
        let ad_pct = ((ad_sum * 100 + dmg_total / 2) / dmg_total).min(100) as u8;
        let ap_pct = 100 - ad_pct;

        let norm_front = norm_cap(front_raw, 8);
        let norm_engage = norm_cap(engage_raw, 8);
        let norm_peel = norm_cap(peel_raw, 7);
        let norm_cc = norm_cap(cc_raw, 9);
        let norm_wave = norm_cap(wave_raw, 9);
        let curve_max = picked * 3;
        let norm_early = norm_cap(early, curve_max);
        let norm_mid = norm_cap(mid, curve_max);
        let norm_late = norm_cap(late, curve_max);

        let archetype = classify_archetype(&team_ids);

        let mut warnings = Vec::new();
        if picked >= 3 {
            if ad_pct >= 78 {
                warnings.push(CompWarning::HeavyAd);
            }
            if ap_pct >= 78 {
                warnings.push(CompWarning::HeavyAp);
            }
            if front_raw < 3 {
                warnings.push(CompWarning::NoFrontline);
            }
            if engage_raw < 3 {
                warnings.push(CompWarning::NoEngage);
            }
            if cc_raw < 4 {
                warnings.push(CompWarning::LowCc);
            }
            if wave_raw < 4 {
                warnings.push(CompWarning::LowWaveclear);
            }
            if peel_raw < 2 {
                warnings.push(CompWarning::NoPeel);
            }
        }
        if picked >= 4 && norm_late < 55 {
            warnings.push(CompWarning::WeakLate);
        }
        if picked >= 4 && !has_obj_dps {
            warnings.push(CompWarning::LowObjectiveDps);
        }

        TeamProfile {
            picked: picked as u8,
            ad_pct,
            ap_pct,
            frontline: norm_front,
            engage: norm_engage,
            peel: norm_peel,
            cc: norm_cc,
            waveclear: norm_wave,
            early: norm_early,
            mid: norm_mid,
            late: norm_late,
            archetype,
            warnings,
        }
    }

    pub fn suggest(
        &self,
        blue: bool,
        role: Role,
        bans: &Bans,
        sample: Option<&Sample>,
        filter: DraftFilter,
        limit: usize,
    ) -> Vec<DraftPick> {
        self.suggest_with_pool(blue, role, bans, sample, filter, &[], limit)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn suggest_with_pool(
        &self,
        blue: bool,
        role: Role,
        bans: &Bans,
        sample: Option<&Sample>,
        filter: DraftFilter,
        my_pool: &[usize],
        limit: usize,
    ) -> Vec<DraftPick> {
        if limit == 0 {
            return Vec::new();
        }
        let target = role.slot(blue);
        let role_idx = role as usize;
        let use_pool_filter = filter == DraftFilter::MyPool && !my_pool.is_empty();
        let max_share = CHAMPIONS
            .iter()
            .map(|c| c.rates[role_idx])
            .max()
            .unwrap_or(1)
            .max(1);
        let max_obs = sample
            .map(|s| s.counts.iter().map(|r| r[role_idx]).max().unwrap_or(0))
            .unwrap_or(0);

        let allies_with_roles: Vec<(Role, usize)> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| {
                if slot != target && (slot < 5) == blue {
                    pick.map(|id| (ROLES[slot % 5], id))
                } else {
                    None
                }
            })
            .collect();
        let allies: Vec<usize> = allies_with_roles.iter().map(|&(_, id)| id).collect();
        let enemies: Vec<usize> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| if (slot < 5) != blue { *pick } else { None })
            .collect();
        let enemy_laner = self.picks()[role.slot(!blue)];
        let enemy_profile = self.analyze_team(!blue);
        let before_profile = self.analyze_team(blue);
        let ally_partner_slot = match role {
            Role::Mid => Some(Role::Jungle.slot(blue)),
            Role::Jungle => Some(Role::Mid.slot(blue)),
            Role::Bottom => Some(Role::Support.slot(blue)),
            Role::Support => Some(Role::Bottom.slot(blue)),
            Role::Top => None,
        };
        let ally_partner = ally_partner_slot.and_then(|s| self.picks()[s]);

        let mut ally_ad = 0u32;
        let mut ally_ap = 0u32;
        let mut ally_front = 0u32;
        let mut ally_engage = 0u32;
        let mut ally_peel = 0u32;
        let mut ally_cc = 0u32;
        let mut ally_wave = 0u32;
        let mut ally_early = 0u32;
        let mut ally_late = 0u32;
        let mut ally_has_carry = false;
        let mut ally_has_enchanter = false;
        let mut ally_mega_healers = 0u32;

        for &(arole, id) in &allies_with_roles {
            let ap = champion_role_profile(id, arole);
            let dw = role_damage_weight(id, arole);
            ally_ad += u32::from(ap.ad) * dw;
            ally_ap += u32::from(ap.ap) * dw;
            ally_front += u32::from(ap.frontline);
            ally_engage += u32::from(ap.engage);
            ally_peel += u32::from(ap.peel);
            ally_cc += u32::from(ap.cc);
            ally_wave += u32::from(ap.waveclear);
            ally_early += u32::from(ap.early);
            ally_late += u32::from(ap.late);
            if ap.tags.has(HYPERCARRY) {
                ally_has_carry = true;
            }
            if ap.tags.has(ENCHANTER) {
                ally_has_enchanter = true;
            }
            if is_mega_healer_champ(CHAMPIONS[id].key) {
                ally_mega_healers += 1;
            }
        }
        let ally_dmg_total = ally_ad + ally_ap;
        let ally_ad_pct = (ally_ad * 100).checked_div(ally_dmg_total).unwrap_or(50);
        let ally_ap_pct = if ally_dmg_total > 0 {
            100 - ally_ad_pct
        } else {
            50
        };
        let open_bot_projection =
            role != Role::Bottom && self.picks()[Role::Bottom.slot(blue)].is_none();
        let proj_ad_pct = if open_bot_projection {
            let p_ad = ally_ad + 300;
            let p_ap = ally_ap + 40;
            (p_ad * 100) / (p_ad + p_ap).max(1)
        } else {
            ally_ad_pct
        };
        let ally_count = allies.len() as u32;

        let enemy_tank_ids: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&id| champion_profile(id).frontline >= 2)
            .collect();
        let enemy_tank_heavy = enemies
            .iter()
            .any(|&id| champion_profile(id).frontline >= 3)
            || enemy_tank_ids.len() >= 2;

        let enemy_dive_ids: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&id| champion_profile(id).dive >= 3)
            .collect();
        let enemy_dive_total: u32 = enemies
            .iter()
            .map(|&id| u32::from(champion_profile(id).dive))
            .sum();
        let enemy_dive_heavy = enemy_dive_total >= 6 || enemy_dive_ids.len() >= 2;

        let enemy_poke_ids: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&id| champion_profile(id).tags.has(POKE))
            .collect();

        let enemy_mobile_ids: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&id| {
                let p = champion_profile(id);
                p.dive >= 3 || CHAMPIONS[id].tags.contains(&"Assassin")
            })
            .collect();
        let enemy_shield_ids: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&id| champion_profile(id).tags.has(HEAVY_SHIELDS))
            .collect();
        let enemy_crit_count = enemies
            .iter()
            .filter(|&&id| champion_profile(id).tags.has(CRIT_AUTO))
            .count();
        let enemy_suppression_id = enemies
            .iter()
            .copied()
            .find(|&id| champion_profile(id).tags.has(SUPPRESSION));
        let enemy_healers: Vec<usize> = enemies
            .iter()
            .copied()
            .filter(|&id| champion_profile(id).tags.has(SUSTAIN_HEAL))
            .collect();
        let enemy_jg_id = self.picks()[Role::Jungle.slot(!blue)];
        let enemy_bot_id = self.picks()[Role::Bottom.slot(!blue)];
        let enemy_supp_id = self.picks()[Role::Support.slot(!blue)];
        let ally_arch = classify_archetype(&allies);
        let ally_has_obj_dps = allies_with_roles
            .iter()
            .any(|&(arole, id)| has_sustained_objective_dps_in_role(id, arole));
        let _ = max_share;

        let mut ranked = Vec::new();
        for (id, champ) in CHAMPIONS.iter().enumerate() {
            if bans[id] || self.picks().contains(&Some(id)) {
                continue;
            }
            if use_pool_filter && !my_pool.contains(&id) {
                continue;
            }
            let share = champ.rates[role_idx];
            let observed = sample
                .and_then(|s| s.counts.get(id))
                .map_or(0, |r| r[role_idx]);
            if !use_pool_filter && share == 0 && observed < 10 {
                continue;
            }

            let prof = champion_role_profile(id, role);
            let mut reasons: Vec<(i32, DraftReason)> = Vec::new();
            let mut risks: Vec<(i32, DraftRisk)> = Vec::new();

            // 1. Viability (0..=100) — concave role staple curve + Patch 16.24.1 reliability adjustment.
            let share_score = concave_role_viability(share, role);
            let meta_adj = role_meta_adjustment(champ.key, role);
            let raw_viability = if max_obs >= 10 {
                let obs_score = ((u64::from(observed) * 100) / u64::from(max_obs)) as i32;
                (share_score * 4 + obs_score * 6) / 10 + meta_adj
            } else {
                share_score + meta_adj
            };
            let blind_bonus = if prof.tags.has(BLIND_SAFE) { 10 } else { 0 };
            let flex_bonus = if enemies.len() <= 1 && flex_role_count(id) >= 2 {
                8
            } else {
                0
            };
            let mut blind_penalty = 0i32;
            let mut open_counter_count = 0i32;
            let mut worst_open_counter: Option<usize> = None;
            if enemy_laner.is_none() && matches!(role, Role::Top | Role::Mid | Role::Support) {
                let mut worst_rate = 0u32;
                for (eid, echamp) in CHAMPIONS.iter().enumerate() {
                    if eid == id || bans[eid] || self.picks().contains(&Some(eid)) {
                        continue;
                    }
                    let erate = echamp.rates[role_idx];
                    if erate >= 800 && direct_counter(echamp.key, champ.key, true).is_some() {
                        open_counter_count += 1;
                        if erate > worst_rate {
                            worst_rate = erate;
                            worst_open_counter = Some(eid);
                        }
                    }
                }
                let min_cnt = if role == Role::Support { 3 } else { 2 };
                if open_counter_count >= min_cnt
                    && let Some(wc) = worst_open_counter
                {
                    blind_penalty = (open_counter_count * 4).min(16);
                    push_risk(&mut risks, 32, DraftRisk::HighBlindExposure(wc));
                }
            }
            let viability = clamp_score(
                raw_viability
                    + if enemy_laner.is_none() {
                        blind_bonus
                    } else {
                        0
                    }
                    + flex_bonus
                    - if blind_penalty > 0 { 4 } else { 0 },
            );
            if share_score < 16 && observed < 10 {
                push_risk(&mut risks, 15, DraftRisk::NicheRolePick);
            }
            if enemy_laner.is_none() && prof.tags.has(BLIND_SAFE) {
                push_reason(&mut reasons, 16, DraftReason::SafeBlindPick);
            }
            if flex_bonus > 0 {
                push_reason(&mut reasons, 14, DraftReason::FlexPickValue);
            }

            // 2. Comp Fit (0..=100)
            let mut comp_score = 50i32;
            if ally_count > 0 {
                // Damage balance (includes anticipated open-Bot AD projection; Support never penalized)
                if ally_count >= 2
                    && (ally_ad_pct >= 68 || (open_bot_projection && proj_ad_pct >= 72))
                {
                    if prof.ap >= 65 {
                        comp_score += if ally_ad_pct >= 68 { 24 } else { 22 };
                        push_reason(&mut reasons, 36, DraftReason::BalancesDamageAp);
                    } else if prof.ap >= 30 {
                        comp_score += 14;
                        push_reason(&mut reasons, 26, DraftReason::BalancesDamageAp);
                    } else if prof.ad >= 80 && role != Role::Support {
                        comp_score -= 16;
                        push_risk(&mut risks, 34, DraftRisk::StacksPhysicalDamage);
                    }
                } else if ally_count >= 2 && ally_ap_pct >= 68 {
                    if prof.ad >= 65 {
                        comp_score += 24;
                        push_reason(&mut reasons, 36, DraftReason::BalancesDamageAd);
                    } else if prof.ad >= 30 {
                        comp_score += 14;
                        push_reason(&mut reasons, 26, DraftReason::BalancesDamageAd);
                    } else if prof.ap >= 80 && role != Role::Support {
                        comp_score -= 16;
                        push_risk(&mut risks, 34, DraftRisk::StacksMagicDamage);
                    }
                }

                // Frontline (never penalize Bot ADCs or control Mids for lacking frontline)
                if ally_front < 3 {
                    if prof.frontline >= 2 {
                        let lift = 12 + i32::from(prof.frontline) * 4;
                        comp_score += lift;
                        push_reason(&mut reasons, 28, DraftReason::AddsFrontline);
                    } else if ally_count >= 3
                        && prof.frontline == 0
                        && matches!(role, Role::Top | Role::Jungle | Role::Support)
                    {
                        comp_score -= 10;
                        push_risk(&mut risks, 26, DraftRisk::NoTeamFrontline);
                    }
                }

                // Healing-stack anti-synergy (3+ mega-healers creates severe GW vulnerability)
                if ally_mega_healers >= 2 && is_mega_healer_champ(champ.key) {
                    comp_score -= 8;
                    push_risk(&mut risks, 25, DraftRisk::StacksHealingWeakness);
                }

                // Engage
                if ally_engage < 3 && prof.engage >= 2 {
                    comp_score += 10 + i32::from(prof.engage) * 3;
                    push_reason(&mut reasons, 24, DraftReason::AddsHardEngage);
                }

                // Peel (extra valuable if team already has a hypercarry or low peel)
                if ((ally_peel < 2 && ally_count >= 2) || ally_has_carry) && prof.peel >= 2 {
                    comp_score += 8 + i32::from(prof.peel) * 3;
                    push_reason(&mut reasons, 20, DraftReason::AddsPeelDisengage);
                }

                // Hard CC
                if ally_cc < 4 && prof.cc >= 2 {
                    comp_score += 8 + i32::from(prof.cc) * 2;
                    push_reason(&mut reasons, 18, DraftReason::AddsHardCc);
                }

                // Waveclear
                if ally_wave < 4 && ally_count >= 2 {
                    if prof.waveclear >= 2 {
                        comp_score += 8 + i32::from(prof.waveclear) * 2;
                        push_reason(&mut reasons, 18, DraftReason::AddsWaveclear);
                    } else if ally_count >= 3 && prof.waveclear == 0 && role != Role::Support {
                        comp_score -= 8;
                        push_risk(&mut risks, 20, DraftRisk::LowTeamWaveclear);
                    }
                }

                // Late-game scaling insurance & tempo curve alignment
                let avg_early = (ally_early * 10) / ally_count;
                let avg_late = (ally_late * 10) / ally_count;
                if ally_count >= 3 && avg_late < 19 && prof.late == 3 {
                    comp_score += 10;
                    push_reason(&mut reasons, 16, DraftReason::StrongScaling);
                }
                if ally_count >= 2
                    && ((avg_early >= 24 && prof.early == 3) || (avg_late >= 24 && prof.late == 3))
                {
                    comp_score += 8;
                    push_reason(&mut reasons, 19, DraftReason::MatchesTempoCurve);
                } else if ally_count >= 3
                    && ((avg_early >= 25 && prof.early == 1 && prof.late == 3)
                        || (avg_late >= 25 && prof.late == 1 && prof.early == 3))
                {
                    comp_score -= 6;
                    push_risk(&mut risks, 19, DraftRisk::TempoMismatch);
                }

                // Strongside / Weakside resource allocation for Top lane
                if role == Role::Top && ally_has_carry {
                    if is_weakside_anchor(champ.key) {
                        comp_score += 10;
                        push_reason(&mut reasons, 25, DraftReason::ReliableWeakside);
                    } else if prof.tags.has(HYPERCARRY)
                        || (prof.tags.has(SPLIT_PUSH) && prof.frontline == 0 && prof.peel == 0)
                    {
                        comp_score -= 10;
                        push_risk(&mut risks, 28, DraftRisk::ResourceConflict);
                    }
                }

                // Own-team archetype coherence & anti-synergy
                if ally_count >= 2 {
                    match ally_arch {
                        CompArchetype::PokeSiege => {
                            if (prof.dive >= 3 || prof.engage >= 3)
                                && prof.range == 0
                                && !prof.tags.has(POKE)
                                && !prof.tags.has(ANTI_DIVE)
                            {
                                comp_score -= 12;
                                push_risk(&mut risks, 31, DraftRisk::BreaksTeamComp);
                            } else if prof.tags.has(POKE)
                                || prof.peel >= 2
                                || prof.tags.has(ANTI_DIVE)
                            {
                                comp_score += 12;
                                push_reason(&mut reasons, 27, DraftReason::CompletesTeamComp);
                            }
                        }
                        CompArchetype::ProtectCarry => {
                            if prof.tags.has(ENCHANTER) || prof.peel >= 2 || prof.frontline >= 2 {
                                comp_score += 12;
                                push_reason(&mut reasons, 27, DraftReason::CompletesTeamComp);
                            } else if prof.tags.has(SPLIT_PUSH)
                                && prof.peel == 0
                                && prof.frontline <= 1
                            {
                                comp_score -= 12;
                                push_risk(&mut risks, 31, DraftRisk::BreaksTeamComp);
                            }
                        }
                        CompArchetype::HardEngage => {
                            if prof.tags.has(AOE_WOMBO) || prof.engage >= 2 || prof.dive >= 2 {
                                comp_score += 12;
                                push_reason(&mut reasons, 27, DraftReason::CompletesTeamComp);
                            } else if prof.tags.has(POKE)
                                && prof.engage == 0
                                && !prof.tags.has(AOE_WOMBO)
                                && role != Role::Bottom
                            {
                                comp_score -= 10;
                                push_risk(&mut risks, 29, DraftRisk::BreaksTeamComp);
                            }
                        }
                        CompArchetype::SplitPush => {
                            if prof.tags.has(SPLIT_PUSH)
                                || prof.tags.has(GLOBAL_PRESSURE)
                                || (prof.waveclear >= 2 && prof.peel >= 2)
                            {
                                comp_score += 10;
                                push_reason(&mut reasons, 26, DraftReason::CompletesTeamComp);
                            }
                        }
                        CompArchetype::Pick => {
                            if prof.tags.has(GLOBAL_PRESSURE) || (prof.cc >= 2 && prof.dive >= 2) {
                                comp_score += 10;
                                push_reason(&mut reasons, 26, DraftReason::CompletesTeamComp);
                            }
                        }
                        CompArchetype::FrontToBack => {
                            if prof.frontline >= 2
                                || prof.tags.has(HYPERCARRY)
                                || prof.tags.has(TANK_SHRED)
                                || prof.tags.has(ENCHANTER)
                            {
                                comp_score += 10;
                                push_reason(&mut reasons, 26, DraftReason::CompletesTeamComp);
                            }
                        }
                        CompArchetype::Balanced => (),
                    }
                }

                // Sustained Baron/tower objective DPS insurance
                if ally_count >= 3
                    && !ally_has_obj_dps
                    && has_sustained_objective_dps_in_role(id, role)
                {
                    comp_score += 14;
                    push_reason(&mut reasons, 29, DraftReason::AddsObjectiveDps);
                }

                // Marginal CompWarning delta (reward fixing team flaws, softly penalize adding them)
                if ally_count >= 2 {
                    let mut after_draft = self.clone();
                    after_draft.0[target] = Some(id);
                    let after_profile = after_draft.analyze_team(blue);
                    let cleared = before_profile
                        .warnings
                        .iter()
                        .filter(|w| !after_profile.warnings.contains(w))
                        .count() as i32;
                    let added = after_profile
                        .warnings
                        .iter()
                        .filter(|w| {
                            !before_profile.warnings.contains(w)
                                && !(role == Role::Support
                                    && matches!(w, CompWarning::HeavyAd | CompWarning::HeavyAp))
                                && !(matches!(role, Role::Bottom | Role::Mid)
                                    && matches!(w, CompWarning::NoFrontline))
                        })
                        .count() as i32;
                    comp_score += (cleared * 7).min(14) - (added * 5).min(10);
                }
            } else {
                // Empty ally side: slightly favor versatile, blind-safe, well-rounded profiles.
                if prof.tags.has(BLIND_SAFE) {
                    comp_score += 10;
                }
                if prof.waveclear >= 2 {
                    comp_score += 4;
                }
                if prof.cc >= 2 {
                    comp_score += 4;
                }
            }
            let comp = soft_axis(comp_score);

            // 3. Enemy Counter (0..=100)
            let mut counter_score = 50i32 - blind_penalty;
            if enemy_laner.is_none()
                && matches!(role, Role::Top | Role::Mid | Role::Support)
                && open_counter_count == 0
                && prof.tags.has(BLIND_SAFE)
            {
                counter_score += 6;
            }
            if !enemies.is_empty() {
                // Direct hard counters, kit shutdowns, and Sylas game-changing ult theft
                let mut direct_bonus = 0i32;
                let mut direct_penalty = 0i32;
                for &enemy in &enemies {
                    let same_lane = Some(enemy) == enemy_laner;
                    let ekey = CHAMPIONS[enemy].key;
                    if let Some((lift, kind)) = direct_counter(champ.key, ekey, same_lane) {
                        direct_bonus += lift;
                        match kind {
                            CounterKind::StealsGameUlt => {
                                push_reason(&mut reasons, 44, DraftReason::StealsGameUlt(enemy));
                            }
                            CounterKind::KitShutdown => {
                                push_reason(
                                    &mut reasons,
                                    if same_lane { 42 } else { 36 },
                                    DraftReason::KitCountersEnemy(enemy),
                                );
                            }
                            CounterKind::LaneCounter => {
                                push_reason(&mut reasons, 41, DraftReason::HardCountersLane(enemy));
                            }
                        }
                    }
                    if let Some(pen) = countered_by_enemy(champ.key, ekey, same_lane) {
                        direct_penalty += pen;
                        if same_lane {
                            push_risk(&mut risks, 40, DraftRisk::CounteredInLane(enemy));
                        } else if pen >= 12 {
                            push_risk(&mut risks, 30, DraftRisk::CounteredInLane(enemy));
                        }
                    }
                }
                counter_score += direct_bonus.min(34) - direct_penalty.min(28);

                // Enemy team archetype macro counters
                if enemy_profile.picked >= 2 {
                    match enemy_profile.archetype {
                        CompArchetype::PokeSiege => {
                            if prof.engage >= 3 || prof.dive >= 3 || prof.tags.has(SUSTAIN_HEAL) {
                                counter_score += 12;
                                push_reason(&mut reasons, 26, DraftReason::CountersEnemyComp);
                            }
                        }
                        CompArchetype::SplitPush => {
                            if prof.tags.has(GLOBAL_PRESSURE) || prof.engage >= 3 {
                                counter_score += 12;
                                push_reason(&mut reasons, 25, DraftReason::CountersEnemyComp);
                            }
                        }
                        CompArchetype::HardEngage => {
                            if prof.peel >= 3 || prof.tags.has(ANTI_DIVE) {
                                counter_score += 12;
                                push_reason(&mut reasons, 26, DraftReason::CountersEnemyComp);
                            }
                            if matches!(role, Role::Top | Role::Mid) && prof.tags.has(SPLIT_PUSH) {
                                counter_score += 12;
                                push_reason(&mut reasons, 25, DraftReason::AddsSplitPushPressure);
                            }
                        }
                        CompArchetype::ProtectCarry => {
                            if prof.dive >= 3
                                || prof.tags.has(GLOBAL_PRESSURE)
                                || prof.tags.has(AOE_WOMBO)
                            {
                                counter_score += 10;
                                push_reason(&mut reasons, 24, DraftReason::CountersEnemyComp);
                            }
                        }
                        CompArchetype::Pick => {
                            if prof.frontline >= 2 && prof.peel >= 2 {
                                counter_score += 10;
                                push_reason(&mut reasons, 23, DraftReason::CountersEnemyComp);
                            }
                        }
                        CompArchetype::FrontToBack => {
                            if prof.tags.has(TANK_SHRED) || prof.tags.has(POKE) {
                                counter_score += 10;
                                push_reason(&mut reasons, 23, DraftReason::CountersEnemyComp);
                            }
                        }
                        CompArchetype::Balanced => (),
                    }
                }

                // Resistance, shield-break, crit, and suppression kit answers
                if enemies.len() >= 3
                    && ((enemy_profile.ad_pct >= 75 && is_armor_counter_into_ad(champ.key))
                        || (enemy_profile.ap_pct >= 72 && is_mr_counter_into_ap(champ.key)))
                {
                    counter_score += 20;
                    push_reason(&mut reasons, 39, DraftReason::StacksResistanceIntoComp);
                }
                if enemy_crit_count >= 2 && is_armor_counter_into_ad(champ.key) {
                    counter_score += 10;
                    push_reason(&mut reasons, 31, DraftReason::StacksResistanceIntoComp);
                }
                if is_shield_breaker(champ.key)
                    && (enemy_shield_ids.len() >= 2
                        || enemy_laner.is_some_and(|l| enemy_shield_ids.contains(&l)))
                    && let Some(&target_enemy) = enemy_shield_ids.first()
                {
                    counter_score += 14;
                    push_reason(
                        &mut reasons,
                        33,
                        DraftReason::KitCountersEnemy(target_enemy),
                    );
                }
                if let Some(sup_enemy) = enemy_suppression_id
                    && is_anti_cc_or_suppression(champ.key)
                {
                    counter_score += 12;
                    push_reason(&mut reasons, 32, DraftReason::KitCountersEnemy(sup_enemy));
                }
                if enemy_healers.len() >= 2
                    && (prof.cc >= 3 || prof.tags.has(SUPPRESSION) || prof.tags.has(POKE))
                {
                    counter_score += 10;
                    push_reason(
                        &mut reasons,
                        27,
                        DraftReason::AnswersEnemyHealing(enemy_healers[0]),
                    );
                }
                if role == Role::Support
                    && let Some(es) = enemy_supp_id
                    && let (Some(our_style), Some(their_style)) =
                        (support_style(champ.key), support_style(CHAMPIONS[es].key))
                {
                    if support_triangle_beats(our_style, their_style) {
                        counter_score += 12;
                        push_reason(&mut reasons, 34, DraftReason::SupportTriangleAdvantage(es));
                    } else if support_triangle_beats(their_style, our_style) {
                        counter_score -= 8;
                        push_risk(&mut risks, 24, DraftRisk::CounteredInLane(es));
                    }
                }
                if role == Role::Jungle
                    && let Some(ejg) = enemy_jg_id
                {
                    let ekey = CHAMPIONS[ejg].key;
                    if is_early_invader(champ.key) && is_passive_farmer_jg(ekey) {
                        counter_score += 14;
                        push_reason(&mut reasons, 35, DraftReason::PunishesEnemyJungleTempo(ejg));
                    } else if is_passive_farmer_jg(champ.key) && is_early_invader(ekey) {
                        counter_score -= 10;
                        push_risk(&mut risks, 26, DraftRisk::CounteredInLane(ejg));
                    }
                }

                if enemy_tank_heavy && prof.tags.has(TANK_SHRED) {
                    let target_enemy = enemy_tank_ids[0];
                    let lift = 22 + if enemy_tank_ids.len() >= 2 { 8 } else { 0 };
                    counter_score += lift;
                    push_reason(
                        &mut reasons,
                        38,
                        DraftReason::CountersEnemyTank(target_enemy),
                    );
                }

                if enemy_dive_heavy && (prof.tags.has(ANTI_DIVE) || prof.peel >= 3) {
                    let target_enemy = enemy_dive_ids.first().copied().unwrap_or(enemies[0]);
                    let lift = if prof.tags.has(ANTI_DIVE) { 24 } else { 14 };
                    counter_score += lift;
                    push_reason(
                        &mut reasons,
                        35,
                        DraftReason::CountersEnemyDive(target_enemy),
                    );
                } else if enemy_dive_heavy
                    && prof.range >= 2
                    && prof.frontline == 0
                    && prof.peel == 0
                    && !prof.tags.has(ANTI_DIVE)
                {
                    let target_enemy = enemy_dive_ids.first().copied().unwrap_or(enemies[0]);
                    counter_score -= 14;
                    push_risk(&mut risks, 28, DraftRisk::VulnerableToDive(target_enemy));
                }

                if enemy_poke_ids.len() >= 2 && (prof.engage >= 3 || prof.tags.has(SUSTAIN_HEAL)) {
                    counter_score += 18;
                    push_reason(
                        &mut reasons,
                        27,
                        DraftReason::CountersEnemyPoke(enemy_poke_ids[0]),
                    );
                }

                if !enemy_mobile_ids.is_empty() && prof.tags.has(ANTI_MOBILITY) {
                    counter_score += 16;
                    push_reason(
                        &mut reasons,
                        25,
                        DraftReason::CountersEnemyMobility(enemy_mobile_ids[0]),
                    );
                }

                // Systematic kit-vs-kit answers across all 173 champions
                if has_reliable_interrupt(champ.key)
                    && let Some(&ch) = enemies
                        .iter()
                        .find(|&&e| has_channeled_ult(CHAMPIONS[e].key))
                {
                    counter_score += 12;
                    push_reason(&mut reasons, 31, DraftReason::InterruptsEnemyChannel(ch));
                }
                if blocks_key_projectiles(champ.key) {
                    let proj_enemies: Vec<usize> = enemies
                        .iter()
                        .copied()
                        .filter(|&e| is_projectile_reliant(CHAMPIONS[e].key))
                        .collect();
                    let lane_proj = enemy_laner.is_some_and(|l| proj_enemies.contains(&l));
                    if (proj_enemies.len() >= 2 || lane_proj)
                        && let Some(&pe) = proj_enemies.first()
                    {
                        counter_score += 14;
                        push_reason(&mut reasons, 34, DraftReason::BlocksEnemyProjectiles(pe));
                    }
                }
                if reveals_or_locks_stealth(champ.key)
                    && let Some(&st) = enemies
                        .iter()
                        .find(|&&e| is_stealth_or_flank_threat(CHAMPIONS[e].key))
                {
                    counter_score += 12;
                    push_reason(&mut reasons, 33, DraftReason::RevealsEnemyStealth(st));
                }

                // Cross-lane Bot 2v2 checks (Bot vs enemy Support, Support vs enemy Bot)
                if role == Role::Bottom
                    && let Some(es) = enemy_supp_id
                {
                    let delta = bot_cross_lane_delta(champ.key, Role::Bottom, CHAMPIONS[es].key);
                    if delta > 0 {
                        counter_score += delta;
                        push_reason(&mut reasons, 33, DraftReason::CountersBotLanePartner(es));
                    } else if delta < 0 {
                        counter_score += delta;
                        push_risk(&mut risks, 31, DraftRisk::CounteredByBotPartner(es));
                    }
                } else if role == Role::Support
                    && let Some(eb) = enemy_bot_id
                {
                    let delta = bot_cross_lane_delta(champ.key, Role::Support, CHAMPIONS[eb].key);
                    if delta > 0 {
                        counter_score += delta;
                        push_reason(&mut reasons, 33, DraftReason::CountersBotLanePartner(eb));
                    } else if delta < 0 {
                        counter_score += delta;
                        push_risk(&mut risks, 31, DraftRisk::CounteredByBotPartner(eb));
                    }
                }

                if let Some(laner) = enemy_laner {
                    let lp = champion_profile(laner);
                    if role == Role::Bottom && lp.range == 3 && prof.range <= 1 && prof.dive == 0 {
                        counter_score -= 14;
                        push_risk(&mut risks, 26, DraftRisk::OutrangedInLane(laner));
                    } else if matches!(role, Role::Top | Role::Mid)
                        && lp.range >= 2
                        && prof.range == 0
                        && prof.dive == 0
                        && prof.frontline <= 1
                    {
                        counter_score -= 10;
                        push_risk(&mut risks, 22, DraftRisk::OutrangedInLane(laner));
                    }
                    if lp.frontline >= 3 && prof.tags.has(TANK_SHRED) {
                        counter_score += 10;
                        push_reason(&mut reasons, 30, DraftReason::CountersEnemyTank(laner));
                    }
                    if lp.dive >= 3 && prof.tags.has(ANTI_DIVE) {
                        counter_score += 10;
                        push_reason(&mut reasons, 28, DraftReason::CountersEnemyDive(laner));
                    }
                }

                // Free scaling lane: reward hyperscalers into low-dive, low-engage passive comps
                if enemy_dive_total <= 4
                    && enemy_profile.engage < 65
                    && enemy_laner.is_none_or(|l| champion_profile(l).early <= 2)
                    && prof.late == 3
                    && (prof.tags.has(HYPERCARRY) || prof.early <= 2)
                {
                    counter_score += 12;
                    push_reason(&mut reasons, 26, DraftReason::FreeScalingLane);
                }

                // Gank vulnerability: immobile squishy laners into heavy gank JG + CC lane setup
                if matches!(role, Role::Top | Role::Mid | Role::Bottom)
                    && let Some(ejg) = enemy_jg_id
                    && is_heavy_ganker_jg(CHAMPIONS[ejg].key)
                    && let Some(laner) = enemy_laner
                    && (champion_profile(laner).cc >= 2
                        || has_point_click_setup(CHAMPIONS[laner].key))
                    && prof.frontline == 0
                    && prof.dive == 0
                    && !prof.tags.has(ANTI_DIVE)
                    && !prof.tags.has(BLIND_SAFE)
                {
                    counter_score -= 10;
                    push_risk(&mut risks, 29, DraftRisk::GankVulnerable(ejg));
                }
            } else if prof.tags.has(BLIND_SAFE) {
                counter_score += 10;
            }
            let counter = soft_axis(counter_score);

            // 4. Ally Synergy (0..=100)
            let mut synergy_score = 50i32;
            let mut sej_melee_bonus = 0i32;
            if !allies.is_empty() {
                for &ally in &allies {
                    let ap = champion_profile(ally);
                    let akey = CHAMPIONS[ally].key;
                    if prof.tags.has(HYPERCARRY) && ap.tags.has(ENCHANTER) {
                        synergy_score += 24;
                        push_reason(&mut reasons, 34, DraftReason::SynergizesWithEnchanter(ally));
                    } else if prof.tags.has(ENCHANTER) && ap.tags.has(HYPERCARRY) {
                        synergy_score += 24;
                        push_reason(&mut reasons, 34, DraftReason::EnablesAllyCarry(ally));
                    }
                    if (is_yasuo_or_samira(champ.key) && ap.tags.has(KNOCKUP))
                        || (prof.tags.has(KNOCKUP) && is_yasuo_or_samira(akey))
                    {
                        synergy_score += 22;
                        push_reason(&mut reasons, 33, DraftReason::SynergizesWithKnockup(ally));
                    }
                    if prof.dive >= 2
                        && (ap.dive >= 2 || ap.tags.has(GLOBAL_PRESSURE))
                        && (prof.dive == 3 || ap.dive == 3)
                    {
                        synergy_score += 8;
                        push_reason(&mut reasons, 19, DraftReason::SynergizesWithDive(ally));
                    }
                    if prof.tags.has(AOE_WOMBO) && ap.tags.has(AOE_WOMBO) {
                        synergy_score += 10;
                        push_reason(&mut reasons, 21, DraftReason::SynergizesWithWombo(ally));
                    }
                    if is_iconic_duo(champ.key, akey) {
                        synergy_score += 14;
                        push_reason(&mut reasons, 37, DraftReason::IconicDuo(ally));
                    }
                    // Dynamic Sejuani melee synergy, Nidalee/Elise point-click setup, Orianna ball delivery
                    if ((champ.key == 113 && ap.range == 0) || (akey == 113 && prof.range == 0))
                        && sej_melee_bonus < 16
                    {
                        let add = if sej_melee_bonus == 0 { 10 } else { 6 };
                        sej_melee_bonus += add;
                        synergy_score += add;
                        push_reason(&mut reasons, 28, DraftReason::MeleeSynergySetup(ally));
                    }
                    if (matches!(champ.key, 76 | 60) && has_point_click_setup(akey))
                        || (matches!(akey, 76 | 60) && has_point_click_setup(champ.key))
                    {
                        synergy_score += 12;
                        push_reason(&mut reasons, 29, DraftReason::MeleeSynergySetup(ally));
                    }
                    if (champ.key == 61 && ap.range == 0 && ap.dive >= 2)
                        || (akey == 61 && prof.range == 0 && prof.dive >= 2)
                    {
                        synergy_score += 10;
                        push_reason(&mut reasons, 27, DraftReason::MeleeSynergySetup(ally));
                    }
                    if role == Role::Bottom
                        && champ.key == 145
                        && ap.cc >= 2
                        && ap.engage >= 2
                        && Some(ally) == ally_partner
                    {
                        synergy_score += 10;
                        push_reason(&mut reasons, 26, DraftReason::BotLaneSynergy(ally));
                    }
                    // Reset-carry synergy with hard engage & pick CC
                    if (is_reset_carry(akey) && prof.engage >= 2 && prof.cc >= 2)
                        || (is_reset_carry(champ.key) && ap.engage >= 2 && ap.cc >= 2)
                    {
                        synergy_score += 10;
                        push_reason(&mut reasons, 28, DraftReason::EnablesResetCarry(ally));
                    }
                }
                if ally_has_enchanter && prof.tags.has(HYPERCARRY) {
                    synergy_score += 6;
                }
                // Role-specific 2v2 synergies (Mid-Jungle and Bot-Support)
                if let Some(partner_id) = ally_partner {
                    let pp = champion_profile(partner_id);
                    if matches!(role, Role::Mid | Role::Jungle) {
                        let dmg_split =
                            (prof.ap >= 65 && pp.ad >= 65) || (prof.ad >= 65 && pp.ap >= 65);
                        if dmg_split {
                            synergy_score += 10;
                            push_reason(
                                &mut reasons,
                                23,
                                DraftReason::MidJungleSynergy(partner_id),
                            );
                        }
                        let cc_setup = (prof.cc >= 2 && (pp.dive >= 2 || pp.damage_weight() == 4))
                            || (pp.cc >= 2 && (prof.dive >= 2 || prof.damage_weight() == 4));
                        if cc_setup && !dmg_split {
                            synergy_score += 8;
                            push_reason(
                                &mut reasons,
                                20,
                                DraftReason::MidJungleSynergy(partner_id),
                            );
                        }
                        let push_and_roam = prof.waveclear >= 2
                            && prof.early >= 2
                            && pp.early >= 2
                            && (is_early_invader(champ.key)
                                || is_early_invader(CHAMPIONS[partner_id].key)
                                || prof.tags.has(GLOBAL_PRESSURE)
                                || pp.tags.has(GLOBAL_PRESSURE));
                        if push_and_roam {
                            synergy_score += 10;
                            push_reason(
                                &mut reasons,
                                27,
                                DraftReason::StrongMidJungleTempo(partner_id),
                            );
                        }
                        let both_passive = prof.early == 1
                            && pp.early == 1
                            && (is_passive_farmer_jg(champ.key)
                                || is_passive_farmer_jg(CHAMPIONS[partner_id].key));
                        if both_passive {
                            synergy_score -= 10;
                            push_risk(&mut risks, 27, DraftRisk::PassiveMidJungle(partner_id));
                        }
                    } else if matches!(role, Role::Bottom | Role::Support) {
                        let poke_pair = prof.tags.has(POKE) && pp.tags.has(POKE);
                        let all_in_pair = (role == Role::Support
                            && prof.engage >= 2
                            && (pp.dive >= 1 || pp.range <= 2))
                            || (role == Role::Bottom
                                && pp.engage >= 2
                                && (prof.dive >= 1 || prof.range <= 2));
                        if poke_pair || all_in_pair {
                            synergy_score += 10;
                            push_reason(&mut reasons, 24, DraftReason::BotLaneSynergy(partner_id));
                        }
                    }
                }
            }
            let synergy = soft_axis(synergy_score);

            // Dynamic pick-order and role-aware scoring weights
            let (w_comp, w_counter, w_synergy, w_viab) = if enemies.is_empty() {
                (28, 18, 22, 32)
            } else if enemies.len() == 1 && enemy_laner.is_none() {
                (32, 22, 22, 24)
            } else if enemy_laner.is_none() {
                (36, 24, 24, 16)
            } else if matches!(role, Role::Top | Role::Mid) {
                (26, 46, 16, 12)
            } else if role == Role::Jungle {
                (32, 34, 22, 12)
            } else {
                (28, 32, 28, 12)
            };
            let base_fit = (i32::from(comp) * w_comp
                + i32::from(counter) * w_counter
                + i32::from(synergy) * w_synergy
                + i32::from(viability) * w_viab)
                / 100;

            let filtered_fit = match filter {
                DraftFilter::BestFit | DraftFilter::MyPool => base_fit,
                DraftFilter::SafeBlind => {
                    let safe_rating = if prof.tags.has(BLIND_SAFE) { 92 } else { 32 }
                        + if prof.waveclear >= 2 { 6 } else { 0 };
                    (i32::from(comp) * 22
                        + i32::from(counter) * 14
                        + i32::from(synergy) * 14
                        + i32::from(viability) * 24
                        + safe_rating.min(100) * 26)
                        / 100
                }
                DraftFilter::NeedAp => {
                    let delta = if prof.ap >= 65 {
                        28
                    } else if prof.ap >= 30 {
                        14
                    } else {
                        -28
                    };
                    if prof.ap >= 30 {
                        push_reason(&mut reasons, 40, DraftReason::BalancesDamageAp);
                    }
                    base_fit + delta
                }
                DraftFilter::NeedEngage => {
                    let delta = if prof.engage >= 3 && prof.cc >= 2 {
                        30
                    } else if prof.engage >= 2 && prof.cc >= 2 {
                        18
                    } else if prof.engage == 0 {
                        -22
                    } else {
                        -6
                    };
                    if prof.engage >= 2 {
                        push_reason(&mut reasons, 40, DraftReason::AddsHardEngage);
                    }
                    base_fit + delta
                }
                DraftFilter::TankShred => {
                    let delta = if prof.tags.has(TANK_SHRED) {
                        30
                    } else if prof.damage_kind() == DamageKind::Hybrid {
                        6
                    } else {
                        -18
                    };
                    if prof.tags.has(TANK_SHRED) {
                        let target_enemy = enemy_tank_ids
                            .first()
                            .copied()
                            .or_else(|| enemies.first().copied());
                        if let Some(tid) = target_enemy {
                            push_reason(&mut reasons, 42, DraftReason::CountersEnemyTank(tid));
                        } else {
                            push_reason(&mut reasons, 42, DraftReason::StrongScaling);
                        }
                    }
                    base_fit + delta
                }
            };

            let fit_score = clamp_score(filtered_fit);

            reasons.sort_by_key(|(w, _)| Reverse(*w));
            let mut final_reasons: Vec<DraftReason> =
                reasons.into_iter().take(4).map(|(_, r)| r).collect();
            if final_reasons.is_empty() {
                final_reasons.push(if prof.tags.has(BLIND_SAFE) {
                    DraftReason::SafeBlindPick
                } else if prof.late == 3 {
                    DraftReason::StrongScaling
                } else {
                    DraftReason::MatchesLaneMeta
                });
            }

            risks.sort_by_key(|(w, _)| Reverse(*w));
            let final_risks: Vec<DraftRisk> = risks.into_iter().take(2).map(|(_, r)| r).collect();

            ranked.push((
                Reverse(fit_score),
                Reverse(viability),
                champ.key,
                DraftPick {
                    id,
                    fit_score,
                    breakdown: ScoreBreakdown {
                        comp,
                        counter,
                        synergy,
                        viability,
                    },
                    share,
                    observed,
                    damage: prof.damage_kind(),
                    reasons: final_reasons,
                    risks: final_risks,
                },
            ));
        }

        ranked.sort_by_key(|r| (r.0, r.1, r.2));
        if ranked.is_empty() && use_pool_filter {
            return self.suggest_with_pool(
                blue,
                role,
                bans,
                sample,
                DraftFilter::BestFit,
                &[],
                limit,
            );
        }
        ranked.into_iter().take(limit).map(|r| r.3).collect()
    }

    pub fn evaluate_pick(
        &self,
        blue: bool,
        role: Role,
        champ_id: usize,
        bans: &Bans,
        sample: Option<&Sample>,
    ) -> Option<DraftPick> {
        if champ_id >= CHAMPIONS.len() {
            return None;
        }
        let mut draft = self.clone();
        let slot = role.slot(blue);
        if draft.0[slot] == Some(champ_id) {
            draft.0[slot] = None;
        }
        let mut eval_bans = *bans;
        eval_bans[champ_id] = false;
        draft
            .suggest_with_pool(
                blue,
                role,
                &eval_bans,
                sample,
                DraftFilter::MyPool,
                &[champ_id],
                1,
            )
            .into_iter()
            .next()
    }

    pub fn preview_pick(&self, blue: bool, role: Role, champ_id: usize) -> CompDelta {
        let before = self.analyze_team(blue);
        let mut after_draft = self.clone();
        if champ_id < CHAMPIONS.len() {
            after_draft.0[role.slot(blue)] = Some(champ_id);
        }
        let after = after_draft.analyze_team(blue);
        let cleared_warnings = before
            .warnings
            .iter()
            .copied()
            .filter(|w| !after.warnings.contains(w))
            .collect();
        let added_warnings = after
            .warnings
            .iter()
            .copied()
            .filter(|w| !before.warnings.contains(w))
            .collect();
        CompDelta {
            ad_before: before.ad_pct,
            ad_after: after.ad_pct,
            late_before: before.late,
            late_after: after.late,
            frontline_delta: i8::try_from(i16::from(after.frontline) - i16::from(before.frontline))
                .unwrap_or(0),
            engage_delta: i8::try_from(i16::from(after.engage) - i16::from(before.engage))
                .unwrap_or(0),
            cleared_warnings,
            added_warnings,
        }
    }

    pub fn suggest_bans(&self, blue: bool, bans: &Bans, limit: usize) -> Vec<BanSuggestion> {
        self.suggest_bans_for(blue, bans, None, None, limit)
    }

    pub fn suggest_bans_for(
        &self,
        blue: bool,
        bans: &Bans,
        my_role: Option<Role>,
        planned_champ: Option<usize>,
        limit: usize,
    ) -> Vec<BanSuggestion> {
        if limit == 0 {
            return Vec::new();
        }
        let allies: Vec<usize> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| if (slot < 5) == blue { *pick } else { None })
            .collect();
        let enemies: Vec<usize> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| if (slot < 5) != blue { *pick } else { None })
            .collect();
        let ally_carry = allies
            .iter()
            .copied()
            .find(|&id| champion_profile(id).tags.has(HYPERCARRY));
        let ally_dive = allies
            .iter()
            .copied()
            .find(|&id| champion_profile(id).dive >= 3);
        let ally_dive_total: u32 = allies
            .iter()
            .map(|&id| u32::from(champion_profile(id).dive))
            .sum();
        let enemy_has_hypercarry = enemies
            .iter()
            .any(|&id| champion_profile(id).tags.has(HYPERCARRY));
        let enemy_has_enchanter = enemies
            .iter()
            .any(|&id| champion_profile(id).tags.has(ENCHANTER));
        let enemy_wombo_count = enemies
            .iter()
            .filter(|&&id| champion_profile(id).tags.has(AOE_WOMBO))
            .count();
        let max_total_rate = CHAMPIONS
            .iter()
            .map(|c| c.rates.iter().copied().max().unwrap_or(0))
            .max()
            .unwrap_or(1)
            .max(1);

        let enemy_open_roles: [bool; 5] =
            std::array::from_fn(|r| self.picks()[ROLES[r].slot(!blue)].is_none());
        let any_enemy_open = enemy_open_roles.iter().any(|&o| o);
        let any_enemy_locked = !enemies.is_empty();

        let mut ranked = Vec::new();
        for (id, champ) in CHAMPIONS.iter().enumerate() {
            if bans[id] || self.picks().contains(&Some(id)) {
                continue;
            }
            let top_rate = champ.rates.iter().copied().max().unwrap_or(0);
            if top_rate == 0 {
                continue;
            }
            if any_enemy_locked
                && any_enemy_open
                && !(0..5).any(|r| enemy_open_roles[r] && champ.rates[r] >= 400)
            {
                continue;
            }
            let prof = champion_profile(id);
            let meta_base = ((u64::from(top_rate) * 50) / u64::from(max_total_rate)) as i32;
            let mut score = 20 + meta_base;
            let mut reason = BanReason::HighMetaThreat;
            let mut best_weight = 10i32;

            if let Some(r) = my_role
                && champ.rates[r as usize] >= 3000
            {
                score += 6;
            }

            if enemies.len() >= 2 && any_enemy_open {
                for (r_idx, &r_open) in enemy_open_roles.iter().enumerate() {
                    if !r_open || champ.rates[r_idx] < 400 {
                        continue;
                    }
                    if let Some(ally_id) = self.picks()[ROLES[r_idx].slot(blue)]
                        && direct_counter(champ.key, CHAMPIONS[ally_id].key, true).is_some()
                    {
                        score += 26;
                        if 34 > best_weight {
                            best_weight = 34;
                            reason = BanReason::TargetsEnemyOpenRole(ally_id);
                        }
                        break;
                    }
                }
            }

            if let Some(&enemy) = enemies
                .iter()
                .find(|&&e| is_iconic_duo(champ.key, CHAMPIONS[e].key))
            {
                score += 40;
                if 40 > best_weight {
                    best_weight = 40;
                    reason = BanReason::DeniesEnemyDuo(enemy);
                }
            }
            if let Some(my_id) = planned_champ
                && my_id < CHAMPIONS.len()
                && my_id != id
                && let Some((lift, _)) = direct_counter(champ.key, CHAMPIONS[my_id].key, true)
            {
                score += 20 + lift;
                if 36 > best_weight {
                    best_weight = 36;
                    reason = BanReason::CountersYourPick(my_id);
                }
            }
            if let Some(carry) = ally_carry
                && (prof.dive >= 3 || (prof.engage >= 3 && prof.cc >= 3))
            {
                score += 24;
                if 28 > best_weight {
                    best_weight = 28;
                    reason = BanReason::ThreatensYourCarry(carry);
                }
            }
            if let Some(diver) = ally_dive
                && ally_dive_total >= 5
                && prof.tags.has(ANTI_DIVE)
            {
                score += 26;
                if 30 > best_weight {
                    best_weight = 30;
                    reason = BanReason::ShutsDownYourDive(diver);
                }
            }
            if enemy_has_hypercarry && !enemy_has_enchanter && prof.tags.has(ENCHANTER) {
                score += 22;
                if 29 > best_weight {
                    reason = BanReason::DeniesEnemyComp;
                }
            } else if enemy_wombo_count >= 2 && prof.tags.has(AOE_WOMBO) {
                score += 20;
                if 26 > best_weight {
                    reason = BanReason::DeniesEnemyComp;
                }
            }

            let threat_score = clamp_score(score);
            ranked.push((
                Reverse(threat_score),
                champ.key,
                BanSuggestion {
                    id,
                    threat_score,
                    reason,
                },
            ));
        }

        ranked.sort_by_key(|r| (r.0, r.1));
        ranked.into_iter().take(limit).map(|r| r.2).collect()
    }

    pub fn win_condition(&self, blue: bool) -> Option<WinPlan> {
        let ours = self.analyze_team(blue);
        let theirs = self.analyze_team(!blue);
        if ours.picked < 2 || theirs.picked < 2 {
            return None;
        }
        let early_diff = i16::from(ours.early) - i16::from(theirs.early);
        let late_diff = i16::from(ours.late) - i16::from(theirs.late);
        let mid_diff = i16::from(ours.mid) - i16::from(theirs.mid);

        let phase = if late_diff >= 8 {
            GamePhase::LateScaling
        } else if early_diff >= 8 {
            GamePhase::EarlyTempo
        } else if mid_diff >= 8 {
            GamePhase::MidSpike
        } else if ours.late >= ours.early + 10 {
            GamePhase::LateScaling
        } else if ours.early >= ours.late + 10 {
            GamePhase::EarlyTempo
        } else {
            GamePhase::EvenCurve
        };

        let enemy_dive_raw: u32 = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| if (slot < 5) != blue { *pick } else { None })
            .map(|id| u32::from(champion_profile(id).dive))
            .sum();

        let enemy_focus = if theirs.archetype == CompArchetype::PokeSiege {
            EnemyFocus::WatchPoke
        } else if enemy_dive_raw >= 7 {
            EnemyFocus::WatchDive
        } else if theirs.engage >= 75 {
            EnemyFocus::WatchEngage
        } else if theirs.frontline >= 75 {
            EnemyFocus::WatchFrontline
        } else {
            EnemyFocus::WatchScaling
        };

        Some(WinPlan {
            phase,
            style: ours.archetype,
            enemy_focus,
        })
    }

    pub fn draft_outlook(&self, blue: bool, bans: &Bans) -> Option<DraftOutlook> {
        let win_plan = self.win_condition(blue)?;
        let ours = self.analyze_team(blue);
        let theirs = self.analyze_team(!blue);

        let comp_edge = match (ours.archetype, theirs.archetype) {
            (CompArchetype::HardEngage, CompArchetype::PokeSiege) => CompMatchupEdge::Favorable,
            (CompArchetype::HardEngage, CompArchetype::ProtectCarry | CompArchetype::SplitPush) => {
                CompMatchupEdge::Unfavorable
            }
            (CompArchetype::HardEngage, CompArchetype::FrontToBack) if theirs.peel >= 55 => {
                CompMatchupEdge::Unfavorable
            }
            (
                CompArchetype::PokeSiege,
                CompArchetype::FrontToBack | CompArchetype::ProtectCarry,
            ) => CompMatchupEdge::Favorable,
            (CompArchetype::PokeSiege, CompArchetype::HardEngage | CompArchetype::Pick) => {
                CompMatchupEdge::Unfavorable
            }
            (CompArchetype::ProtectCarry, CompArchetype::HardEngage | CompArchetype::Pick) => {
                CompMatchupEdge::Favorable
            }
            (CompArchetype::ProtectCarry, CompArchetype::PokeSiege | CompArchetype::SplitPush) => {
                CompMatchupEdge::Unfavorable
            }
            (CompArchetype::SplitPush, CompArchetype::HardEngage | CompArchetype::ProtectCarry) => {
                CompMatchupEdge::Favorable
            }
            (CompArchetype::SplitPush, CompArchetype::Pick) => CompMatchupEdge::Unfavorable,
            (CompArchetype::Pick, CompArchetype::PokeSiege | CompArchetype::SplitPush) => {
                CompMatchupEdge::Favorable
            }
            (CompArchetype::Pick, CompArchetype::FrontToBack | CompArchetype::ProtectCarry) => {
                CompMatchupEdge::Unfavorable
            }
            (CompArchetype::FrontToBack, CompArchetype::Pick) => CompMatchupEdge::Favorable,
            (CompArchetype::FrontToBack, CompArchetype::HardEngage) if ours.peel >= 55 => {
                CompMatchupEdge::Favorable
            }
            (CompArchetype::FrontToBack, CompArchetype::PokeSiege) => CompMatchupEdge::Unfavorable,
            _ => CompMatchupEdge::Even,
        };

        let solo_lane_edge = |role: Role| -> (LaneEdge, i32) {
            let (Some(a), Some(e)) = (
                self.picks()[role.slot(blue)],
                self.picks()[role.slot(!blue)],
            ) else {
                return (LaneEdge::Unmatched, 0);
            };
            let ap = champion_profile(a);
            let ep = champion_profile(e);
            let mut diff = (i32::from(ap.early) + i32::from(ap.waveclear) + i32::from(ap.range))
                - (i32::from(ep.early) + i32::from(ep.waveclear) + i32::from(ep.range));
            if direct_counter(CHAMPIONS[a].key, CHAMPIONS[e].key, true).is_some() {
                diff += 2;
            }
            if direct_counter(CHAMPIONS[e].key, CHAMPIONS[a].key, true).is_some() {
                diff -= 2;
            }
            let edge = if diff >= 2 {
                LaneEdge::Ahead
            } else if diff <= -2 {
                LaneEdge::Behind
            } else {
                LaneEdge::Even
            };
            (edge, diff)
        };

        let (top_prio, _) = solo_lane_edge(Role::Top);
        let (mid_prio, mid_diff) = solo_lane_edge(Role::Mid);

        let bot_prio = {
            let a_bot = self.picks()[Role::Bottom.slot(blue)];
            let a_sup = self.picks()[Role::Support.slot(blue)];
            let e_bot = self.picks()[Role::Bottom.slot(!blue)];
            let e_sup = self.picks()[Role::Support.slot(!blue)];
            if (a_bot.is_none() && a_sup.is_none()) || (e_bot.is_none() && e_sup.is_none()) {
                LaneEdge::Unmatched
            } else {
                let mut diff = 0i32;
                let pair_stat = |opt: Option<usize>| {
                    opt.map(|id| {
                        let p = champion_profile(id);
                        i32::from(p.early) + i32::from(p.waveclear) + i32::from(p.range)
                    })
                    .unwrap_or(0)
                };
                if let (Some(a), Some(e)) = (a_bot, e_bot) {
                    diff += pair_stat(Some(a)) - pair_stat(Some(e));
                    if direct_counter(CHAMPIONS[a].key, CHAMPIONS[e].key, true).is_some() {
                        diff += 2;
                    }
                    if direct_counter(CHAMPIONS[e].key, CHAMPIONS[a].key, true).is_some() {
                        diff -= 2;
                    }
                }
                if let (Some(a), Some(e)) = (a_sup, e_sup) {
                    diff += pair_stat(Some(a)) - pair_stat(Some(e));
                    if let (Some(os), Some(ts)) = (
                        support_style(CHAMPIONS[a].key),
                        support_style(CHAMPIONS[e].key),
                    ) {
                        if support_triangle_beats(os, ts) {
                            diff += 2;
                        } else if support_triangle_beats(ts, os) {
                            diff -= 2;
                        }
                    }
                }
                if let (Some(ab), Some(es)) = (a_bot, e_sup) {
                    let d =
                        bot_cross_lane_delta(CHAMPIONS[ab].key, Role::Bottom, CHAMPIONS[es].key);
                    diff += d.signum();
                }
                if let (Some(asup), Some(eb)) = (a_sup, e_bot) {
                    let d =
                        bot_cross_lane_delta(CHAMPIONS[asup].key, Role::Support, CHAMPIONS[eb].key);
                    diff += d.signum();
                }
                if diff >= 2 {
                    LaneEdge::Ahead
                } else if diff <= -2 {
                    LaneEdge::Behind
                } else {
                    LaneEdge::Even
                }
            }
        };

        let jg_tempo = if let (Some(a), Some(e)) = (
            self.picks()[Role::Jungle.slot(blue)],
            self.picks()[Role::Jungle.slot(!blue)],
        ) {
            let ak = CHAMPIONS[a].key;
            let ek = CHAMPIONS[e].key;
            let mut diff = i32::from(champion_profile(a).early)
                - i32::from(champion_profile(e).early)
                + mid_diff.clamp(-2, 2);
            if is_early_invader(ak) && is_passive_farmer_jg(ek) {
                diff += 2;
            } else if is_passive_farmer_jg(ak) && is_early_invader(ek) {
                diff -= 2;
            }
            if direct_counter(ak, ek, true).is_some() {
                diff += 2;
            }
            if direct_counter(ek, ak, true).is_some() {
                diff -= 2;
            }
            if diff >= 2 {
                LaneEdge::Ahead
            } else if diff <= -2 {
                LaneEdge::Behind
            } else {
                LaneEdge::Even
            }
        } else {
            LaneEdge::Unmatched
        };

        let enemy_has_open = ROLES.iter().any(|r| self.picks()[r.slot(!blue)].is_none());
        let open_threats = if enemy_has_open {
            self.suggest_bans_for(blue, bans, None, None, 3)
                .into_iter()
                .map(|b| b.id)
                .collect()
        } else {
            Vec::new()
        };

        Some(DraftOutlook {
            comp_edge,
            top_prio,
            mid_prio,
            bot_prio,
            jg_tempo,
            open_threats,
            win_plan,
        })
    }
}
