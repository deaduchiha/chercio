use crate::tactics::{
    ANTI_DIVE, ANTI_MOBILITY, AOE_WOMBO, BLIND_SAFE, DamageKind, ENCHANTER, GLOBAL_PRESSURE,
    HYPERCARRY, KNOCKUP, POKE, SUSTAIN_HEAL, TANK_SHRED, champion_profile,
};
use crate::{Bans, CHAMPIONS, Draft, Role, Sample};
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
    SynergizesWithEnchanter(usize),
    EnablesAllyCarry(usize),
    SynergizesWithKnockup(usize),
    SynergizesWithDive(usize),
    SynergizesWithWombo(usize),
    IconicDuo(usize),
    SafeBlindPick,
    StrongScaling,
    MatchesLaneMeta,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftRisk {
    StacksPhysicalDamage,
    StacksMagicDamage,
    NoTeamFrontline,
    OutrangedInLane(usize),
    VulnerableToDive(usize),
    LowTeamWaveclear,
    NicheRolePick,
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
    ThreatensYourCarry(usize),
    ShutsDownYourDive(usize),
    HighMetaThreat,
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

fn norm_cap(raw: u32, cap: u32) -> u8 {
    ((raw * 100) / cap.max(1)).min(100) as u8
}

fn is_yasuo_or_samira(key: u16) -> bool {
    matches!(key, 157 | 360)
}

fn is_iconic_duo(a: u16, b: u16) -> bool {
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    matches!(
        (x, y),
        // Lucian + Nami / Milio / Braum
        (236, 267) | (236, 902) | (201, 236)
        // Xayah + Rakan
        | (497, 498)
        // Caitlyn + Lux / Morgana
        | (51, 99) | (25, 51)
        // Kog'Maw + Lulu / Milio
        | (96, 117) | (96, 902)
        // Jinx + Lulu / Milio / Thresh
        | (117, 222) | (222, 902) | (222, 412)
        // Kai'Sa + Nautilus / Rell / Leona / Vi
        | (111, 145) | (145, 526) | (89, 145) | (145, 254)
        // Samira + Rell / Nautilus / Alistar
        | (360, 526) | (111, 360) | (12, 360)
        // Kalista + Renata / Thresh / Rell
        | (429, 888) | (412, 429) | (429, 526)
        // Draven + Nautilus / Thresh / Leona
        | (111, 119) | (119, 412) | (89, 119)
        // Yasuo + Diana / Malphite / Yone / Gragas
        | (131, 157) | (54, 157) | (157, 777) | (79, 157)
        // Orianna + Jarvan IV / Rakan / Malphite / Vi / Lee Sin
        | (59, 61) | (61, 497) | (54, 61) | (61, 254) | (61, 64)
        // Zeri + Yuumi / Lulu
        | (221, 350) | (117, 221)
        // Twitch + Lulu / Yuumi / Milio
        | (29, 117) | (29, 350) | (29, 902)
        // Miss Fortune + Amumu / Leona / Rell
        | (21, 32) | (21, 89) | (21, 526)
    )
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
        let mut frontline = 0u32;
        let mut engage = 0u32;
        let mut peel = 0u32;
        let mut cc = 0u32;
        let mut waveclear = 0u32;
        let mut range_sum = 0u32;
        let mut dive = 0u32;
        let mut early = 0u32;
        let mut mid = 0u32;
        let mut late = 0u32;
        let mut poke_count = 0u32;
        let mut wombo_count = 0u32;
        let mut enchanter_count = 0u32;
        let mut hyper_count = 0u32;

        for id in self.picks()[range].iter().copied().flatten() {
            let prof = champion_profile(id);
            let dw = prof.damage_weight();
            picked += 1;
            ad_sum += u32::from(prof.ad) * dw;
            ap_sum += u32::from(prof.ap) * dw;
            frontline += u32::from(prof.frontline);
            engage += u32::from(prof.engage);
            peel += u32::from(prof.peel);
            cc += u32::from(prof.cc);
            waveclear += u32::from(prof.waveclear);
            range_sum += u32::from(prof.range);
            dive += u32::from(prof.dive);
            early += u32::from(prof.early);
            mid += u32::from(prof.mid);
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

        let norm_front = norm_cap(frontline, 8);
        let norm_engage = norm_cap(engage, 8);
        let norm_peel = norm_cap(peel, 7);
        let norm_cc = norm_cap(cc, 9);
        let norm_wave = norm_cap(waveclear, 9);
        let curve_max = picked * 3;
        let norm_early = norm_cap(early, curve_max);
        let norm_mid = norm_cap(mid, curve_max);
        let norm_late = norm_cap(late, curve_max);

        let archetype = if picked < 2 {
            CompArchetype::Balanced
        } else if enchanter_count >= 1 && hyper_count >= 1 && peel >= 3 {
            CompArchetype::ProtectCarry
        } else if engage >= 5 && (wombo_count >= 2 || cc >= 6) {
            CompArchetype::HardEngage
        } else if poke_count >= 2 || (range_sum * 10 >= picked * 22 && waveclear >= 5) {
            CompArchetype::PokeSiege
        } else if dive >= 6 && frontline <= 4 {
            CompArchetype::Pick
        } else if frontline >= 4 && (hyper_count >= 1 || norm_late >= 70) {
            CompArchetype::FrontToBack
        } else if engage >= 4 && cc >= 4 {
            CompArchetype::HardEngage
        } else {
            CompArchetype::Balanced
        };

        let mut warnings = Vec::new();
        if picked >= 3 {
            if ad_pct >= 78 {
                warnings.push(CompWarning::HeavyAd);
            }
            if ap_pct >= 78 {
                warnings.push(CompWarning::HeavyAp);
            }
            if frontline < 3 {
                warnings.push(CompWarning::NoFrontline);
            }
            if engage < 3 {
                warnings.push(CompWarning::NoEngage);
            }
            if cc < 4 {
                warnings.push(CompWarning::LowCc);
            }
            if waveclear < 4 {
                warnings.push(CompWarning::LowWaveclear);
            }
            if peel < 2 {
                warnings.push(CompWarning::NoPeel);
            }
        }
        if picked >= 4 && norm_late < 55 {
            warnings.push(CompWarning::WeakLate);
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

        let allies: Vec<usize> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| {
                if slot != target && (slot < 5) == blue {
                    *pick
                } else {
                    None
                }
            })
            .collect();
        let enemies: Vec<usize> = self
            .picks()
            .iter()
            .enumerate()
            .filter_map(|(slot, pick)| if (slot < 5) != blue { *pick } else { None })
            .collect();
        let enemy_laner = self.picks()[role.slot(!blue)];

        let mut ally_ad = 0u32;
        let mut ally_ap = 0u32;
        let mut ally_front = 0u32;
        let mut ally_engage = 0u32;
        let mut ally_peel = 0u32;
        let mut ally_cc = 0u32;
        let mut ally_wave = 0u32;
        let mut ally_late = 0u32;
        let mut ally_has_carry = false;
        let mut ally_has_enchanter = false;

        for &id in &allies {
            let ap = champion_profile(id);
            let dw = ap.damage_weight();
            ally_ad += u32::from(ap.ad) * dw;
            ally_ap += u32::from(ap.ap) * dw;
            ally_front += u32::from(ap.frontline);
            ally_engage += u32::from(ap.engage);
            ally_peel += u32::from(ap.peel);
            ally_cc += u32::from(ap.cc);
            ally_wave += u32::from(ap.waveclear);
            ally_late += u32::from(ap.late);
            if ap.tags.has(HYPERCARRY) {
                ally_has_carry = true;
            }
            if ap.tags.has(ENCHANTER) {
                ally_has_enchanter = true;
            }
        }
        let ally_dmg_total = ally_ad + ally_ap;
        let ally_ad_pct = (ally_ad * 100).checked_div(ally_dmg_total).unwrap_or(50);
        let ally_ap_pct = if ally_dmg_total > 0 {
            100 - ally_ad_pct
        } else {
            50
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

            let prof = champion_profile(id);
            let mut reasons: Vec<(i32, DraftReason)> = Vec::new();
            let mut risks: Vec<(i32, DraftRisk)> = Vec::new();

            // 1. Viability (0..=100) — honest smoothed lane presence + blind safety when blind.
            let share_score = ((u64::from(share) * 100) / u64::from(max_share)) as i32;
            let raw_viability = if max_obs >= 10 {
                let obs_score = ((u64::from(observed) * 100) / u64::from(max_obs)) as i32;
                (share_score * 4 + obs_score * 6) / 10
            } else {
                // Gentle square-root-like compression so niche viable picks aren't crushed to 0.
                ((share_score * 70) / 100) + 30
            };
            let blind_bonus = if prof.tags.has(BLIND_SAFE) { 10 } else { 0 };
            let viability = clamp_score(
                raw_viability
                    + if enemy_laner.is_none() {
                        blind_bonus
                    } else {
                        0
                    },
            );
            if share_score < 16 && observed < 10 {
                push_risk(&mut risks, 15, DraftRisk::NicheRolePick);
            }
            if enemy_laner.is_none() && prof.tags.has(BLIND_SAFE) {
                push_reason(&mut reasons, 16, DraftReason::SafeBlindPick);
            }

            // 2. Comp Fit (0..=100)
            let mut comp_score = 50i32;
            if ally_count > 0 {
                // Damage balance
                if ally_count >= 2 && ally_ad_pct >= 68 {
                    if prof.ap >= 65 {
                        comp_score += 24;
                        push_reason(&mut reasons, 36, DraftReason::BalancesDamageAp);
                    } else if prof.ap >= 30 {
                        comp_score += 14;
                        push_reason(&mut reasons, 26, DraftReason::BalancesDamageAp);
                    } else if prof.ad >= 80 {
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
                    } else if prof.ap >= 80 {
                        comp_score -= 16;
                        push_risk(&mut risks, 34, DraftRisk::StacksMagicDamage);
                    }
                }

                // Frontline
                if ally_front < 3 {
                    if prof.frontline >= 2 {
                        let lift = 12 + i32::from(prof.frontline) * 4;
                        comp_score += lift;
                        push_reason(&mut reasons, 28, DraftReason::AddsFrontline);
                    } else if ally_count >= 3 && prof.frontline == 0 {
                        comp_score -= 10;
                        push_risk(&mut risks, 26, DraftRisk::NoTeamFrontline);
                    }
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

                // Late-game scaling insurance
                let avg_late = (ally_late * 10) / ally_count;
                if ally_count >= 3 && avg_late < 19 && prof.late == 3 {
                    comp_score += 10;
                    push_reason(&mut reasons, 16, DraftReason::StrongScaling);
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
            let comp = clamp_score(comp_score);

            // 3. Enemy Counter (0..=100)
            let mut counter_score = 50i32;
            if !enemies.is_empty() {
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
            } else if prof.tags.has(BLIND_SAFE) {
                counter_score += 10;
            }
            let counter = clamp_score(counter_score);

            // 4. Ally Synergy (0..=100)
            let mut synergy_score = 50i32;
            if !allies.is_empty() {
                for &ally in &allies {
                    let ap = champion_profile(ally);
                    if prof.tags.has(HYPERCARRY) && ap.tags.has(ENCHANTER) {
                        synergy_score += 24;
                        push_reason(&mut reasons, 34, DraftReason::SynergizesWithEnchanter(ally));
                    } else if prof.tags.has(ENCHANTER) && ap.tags.has(HYPERCARRY) {
                        synergy_score += 24;
                        push_reason(&mut reasons, 34, DraftReason::EnablesAllyCarry(ally));
                    }
                    if (is_yasuo_or_samira(champ.key) && ap.tags.has(KNOCKUP))
                        || (prof.tags.has(KNOCKUP) && is_yasuo_or_samira(CHAMPIONS[ally].key))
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
                    if is_iconic_duo(champ.key, CHAMPIONS[ally].key) {
                        synergy_score += 14;
                        push_reason(&mut reasons, 37, DraftReason::IconicDuo(ally));
                    }
                }
                if ally_has_enchanter && prof.tags.has(HYPERCARRY) {
                    synergy_score += 6;
                }
            }
            let synergy = clamp_score(synergy_score);

            // Blend honest 0..=100 fit score according to selected filter.
            let base_fit = (i32::from(comp) * 35
                + i32::from(counter) * 25
                + i32::from(synergy) * 20
                + i32::from(viability) * 20)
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
        let max_total_rate = CHAMPIONS
            .iter()
            .map(|c| c.rates.iter().copied().max().unwrap_or(0))
            .max()
            .unwrap_or(1)
            .max(1);

        let mut ranked = Vec::new();
        for (id, champ) in CHAMPIONS.iter().enumerate() {
            if bans[id] || self.picks().contains(&Some(id)) {
                continue;
            }
            let top_rate = champ.rates.iter().copied().max().unwrap_or(0);
            if top_rate == 0 {
                continue;
            }
            let prof = champion_profile(id);
            let meta_base = ((u64::from(top_rate) * 50) / u64::from(max_total_rate)) as i32;
            let mut score = 20 + meta_base;
            let mut reason = BanReason::HighMetaThreat;
            let mut best_weight = 10i32;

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
                    reason = BanReason::ShutsDownYourDive(diver);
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
}
