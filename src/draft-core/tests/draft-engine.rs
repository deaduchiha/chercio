use draft_core::{
    CHAMPIONS, CompWarning, DRAFT_FILTERS, DamageKind, Draft, DraftFilter, DraftReason, NO_BANS,
    Role, TANK_SHRED, champion_profile, index, lookup_profile_by_key,
};

#[test]
fn all_173_champions_have_valid_curated_profiles() {
    assert_eq!(CHAMPIONS.len(), 173);
    for (id, champ) in CHAMPIONS.iter().enumerate() {
        assert!(
            lookup_profile_by_key(champ.key).is_some(),
            "Missing curated profile for {} ({})",
            champ.en,
            champ.key
        );
        let p = champion_profile(id);
        assert_eq!(p.ad + p.ap, 100, "{} ad+ap must equal 100", champ.en);
        assert!(p.frontline <= 3 && p.engage <= 3 && p.peel <= 3);
        assert!(p.cc <= 3 && p.waveclear <= 3 && p.range <= 3 && p.dive <= 3);
        assert!((1..=3).contains(&p.early));
        assert!((1..=3).contains(&p.mid));
        assert!((1..=3).contains(&p.late));
    }
}

#[test]
fn heavy_ad_team_warns_and_boosts_ap_picks() {
    let mut draft = Draft::default();
    // Blue: Garen (top), Lee Sin (jg), Yasuo (mid), Jinx (bot) -> very heavy AD
    draft.set_pick(Role::Top.slot(true), index(86));
    draft.set_pick(Role::Jungle.slot(true), index(64));
    draft.set_pick(Role::Mid.slot(true), index(157));
    draft.set_pick(Role::Bottom.slot(true), index(222));

    let profile = draft.analyze_team(true);
    assert!(profile.ad_pct >= 78);
    assert!(profile.warnings.contains(&CompWarning::HeavyAd));

    let ap_picks = draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::NeedAp, 5);
    assert_eq!(ap_picks.len(), 5);
    assert!(matches!(
        ap_picks[0].damage,
        DamageKind::Magic | DamageKind::Hybrid
    ));
    assert!(ap_picks[0].reasons.contains(&DraftReason::BalancesDamageAp));
}

#[test]
fn enemy_tanks_elevate_tank_shredders_with_named_reason() {
    let mut draft = Draft::default();
    let ornn = index(516).unwrap();
    let sejuani = index(113).unwrap();
    draft.set_pick(Role::Top.slot(false), Some(ornn));
    draft.set_pick(Role::Jungle.slot(false), Some(sejuani));

    let picks = draft.suggest(
        true,
        Role::Bottom,
        &NO_BANS,
        None,
        DraftFilter::TankShred,
        5,
    );
    assert_eq!(picks.len(), 5);
    assert!(champion_profile(picks[0].id).tags.has(TANK_SHRED));
    assert!(
        picks[0].reasons.iter().any(
            |r| matches!(r, DraftReason::CountersEnemyTank(id) if *id == ornn || *id == sejuani)
        )
    );
}

#[test]
fn ally_lulu_synergizes_with_hypercarry_bot() {
    let mut draft = Draft::default();
    let lulu = index(117).unwrap();
    draft.set_pick(Role::Support.slot(true), Some(lulu));

    let picks = draft.suggest(true, Role::Bottom, &NO_BANS, None, DraftFilter::BestFit, 5);
    assert!(picks.iter().any(|p| {
        p.reasons
            .contains(&DraftReason::SynergizesWithEnchanter(lulu))
    }));
}

#[test]
fn enemy_dive_comp_boosts_anti_dive_picks() {
    let mut draft = Draft::default();
    let lee = index(64).unwrap();
    let rakan = index(497).unwrap();
    let vi = index(254).unwrap();
    draft.set_pick(Role::Jungle.slot(false), Some(lee));
    draft.set_pick(Role::Support.slot(false), Some(rakan));
    draft.set_pick(Role::Top.slot(false), Some(vi));

    let picks = draft.suggest(true, Role::Support, &NO_BANS, None, DraftFilter::BestFit, 5);
    assert!(picks.iter().any(|p| {
        p.reasons
            .iter()
            .any(|r| matches!(r, DraftReason::CountersEnemyDive(_)))
    }));
}

#[test]
fn filters_respect_bans_and_shift_rankings() {
    let draft = Draft::example();
    let mut bans = NO_BANS;
    let first_best = draft.suggest(true, Role::Bottom, &bans, None, DraftFilter::BestFit, 5);
    assert_eq!(first_best.len(), 5);
    bans[first_best[0].id] = true;

    for filter in DRAFT_FILTERS {
        let picks = draft.suggest(true, Role::Bottom, &bans, None, filter, 5);
        assert_eq!(picks.len(), 5);
        assert!(picks.iter().all(|p| !bans[p.id]));
        assert!(picks.iter().all(|p| !draft.picks().contains(&Some(p.id))));
        assert!(picks.windows(2).all(|w| w[0].fit_score >= w[1].fit_score));
    }

    let engage_picks = draft.suggest(
        true,
        Role::Support,
        &NO_BANS,
        None,
        DraftFilter::NeedEngage,
        5,
    );
    assert!(champion_profile(engage_picks[0].id).engage >= 2);
}

#[test]
fn empty_draft_produces_clean_profiles_and_suggestions() {
    let draft = Draft::default();
    let blue = draft.analyze_team(true);
    let red = draft.analyze_team(false);
    assert_eq!(blue.picked, 0);
    assert_eq!(red.picked, 0);
    assert!(blue.warnings.is_empty());
    assert_eq!(blue.ad_pct, 0);
    assert_eq!(blue.ap_pct, 0);
    assert!(draft.win_condition(true).is_none());

    let picks = draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::SafeBlind, 5);
    assert_eq!(picks.len(), 5);
    assert!(picks.iter().all(|p| !p.reasons.is_empty()));
}

#[test]
fn role_weighted_damage_keeps_enchanter_from_skewing_split() {
    let mut draft = Draft::default();
    // Garen (AD 95, w=4), Vi (AD 95, w=4), Ahri (AP 95, w=4), Lulu (AP 100, w=1 enchanter)
    draft.set_pick(Role::Top.slot(true), index(86));
    draft.set_pick(Role::Jungle.slot(true), index(254));
    draft.set_pick(Role::Mid.slot(true), index(103));
    draft.set_pick(Role::Support.slot(true), index(117));
    let profile = draft.analyze_team(true);
    assert!(
        profile.ad_pct >= 58,
        "Expected role-weighted AD >= 58%, got {}%",
        profile.ad_pct
    );
}

#[test]
fn iconic_duos_and_ban_advisor_detect_pairings() {
    let mut draft = Draft::default();
    let rakan = index(497).unwrap();
    let xayah = index(498).unwrap();
    draft.set_pick(Role::Support.slot(false), Some(rakan));

    let ban_ideas = draft.suggest_bans(true, &NO_BANS, 5);
    assert_eq!(ban_ideas.len(), 5);
    assert!(ban_ideas.iter().any(|b| b.id == xayah
        && matches!(b.reason, draft_core::BanReason::DeniesEnemyDuo(e) if e == rakan)));

    // Ally Rakan boosts Xayah as an iconic duo
    let mut ally_draft = Draft::default();
    ally_draft.set_pick(Role::Support.slot(true), Some(rakan));
    let bot_picks = ally_draft.suggest(true, Role::Bottom, &NO_BANS, None, DraftFilter::BestFit, 5);
    assert!(
        bot_picks
            .iter()
            .any(|p| p.id == xayah && p.reasons.contains(&DraftReason::IconicDuo(rakan)))
    );
}

#[test]
fn preview_pick_and_win_condition_report_accurate_deltas() {
    let mut draft = Draft::default();
    draft.set_pick(Role::Top.slot(true), index(86));
    draft.set_pick(Role::Jungle.slot(true), index(64));
    draft.set_pick(Role::Bottom.slot(true), index(222));
    let ahri = index(103).unwrap();
    let delta = draft.preview_pick(true, Role::Mid, ahri);
    assert!(delta.ad_after < delta.ad_before);
    assert!(delta.cleared_warnings.contains(&CompWarning::HeavyAd));

    let example = Draft::example();
    assert!(example.win_condition(true).is_some());
    assert!(example.win_condition(false).is_some());
}

#[test]
fn my_pool_filter_restricts_and_ranks_player_champions() {
    let draft = Draft::example();
    let jinx = index(222).unwrap();
    let kaisa = index(145).unwrap();
    let ahri = index(103).unwrap();
    let pool = [jinx, kaisa, ahri];
    let picks = draft.suggest_with_pool(
        true,
        Role::Bottom,
        &NO_BANS,
        None,
        DraftFilter::MyPool,
        &pool,
        5,
    );
    assert!(!picks.is_empty());
    assert!(picks.iter().all(|p| pool.contains(&p.id)));
}

#[test]
fn hard_counters_and_kit_shutdowns_surface_named_reasons() {
    let mut top_draft = Draft::default();
    let jax = index(24).unwrap();
    top_draft.set_pick(Role::Top.slot(false), Some(jax));
    let top_picks = top_draft.suggest(true, Role::Top, &NO_BANS, None, DraftFilter::BestFit, 10);
    let malph = index(54).unwrap();
    assert!(
        top_picks
            .iter()
            .any(|p| p.id == malph && p.reasons.contains(&DraftReason::HardCountersLane(jax))),
        "Expected Malphite with HardCountersLane(Jax)"
    );

    let mut supp_draft = Draft::default();
    let blitz = index(53).unwrap();
    let naut = index(111).unwrap();
    supp_draft.set_pick(Role::Support.slot(false), Some(blitz));
    supp_draft.set_pick(Role::Jungle.slot(false), Some(naut));
    let supp_picks = supp_draft.suggest(
        true,
        Role::Support,
        &NO_BANS,
        None,
        DraftFilter::BestFit,
        20,
    );
    let morg = index(25).unwrap();
    assert!(
        supp_picks.iter().any(|p| p.id == morg
            && p.reasons.iter().any(
                |r| matches!(r, DraftReason::KitCountersEnemy(e) if *e == blitz || *e == naut)
            )),
        "Expected Morgana with KitCountersEnemy(Blitzcrank/Nautilus)"
    );

    let mut dive_draft = Draft::default();
    let lee = index(64).unwrap();
    let vi = index(254).unwrap();
    let rakan = index(497).unwrap();
    dive_draft.set_pick(Role::Jungle.slot(false), Some(lee));
    dive_draft.set_pick(Role::Top.slot(false), Some(vi));
    dive_draft.set_pick(Role::Support.slot(false), Some(rakan));
    let supp_poppy_picks = dive_draft.suggest(
        true,
        Role::Support,
        &NO_BANS,
        None,
        DraftFilter::BestFit,
        20,
    );
    let poppy = index(78).unwrap();
    assert!(
        supp_poppy_picks.iter().any(|p| p.id == poppy
            && p.reasons
                .iter()
                .any(|r| matches!(r, DraftReason::KitCountersEnemy(_)))),
        "Expected Poppy with KitCountersEnemy against dash-heavy comp"
    );

    let mut ult_draft = Draft::default();
    let amumu = index(32).unwrap();
    ult_draft.set_pick(Role::Jungle.slot(false), Some(amumu));
    ult_draft.set_pick(Role::Top.slot(false), Some(malph));
    let mid_picks = ult_draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::BestFit, 15);
    let sylas = index(517).unwrap();
    assert!(
        mid_picks.iter().any(|p| p.id == sylas
            && p.reasons
                .iter()
                .any(|r| matches!(r, DraftReason::StealsGameUlt(e) if *e == amumu || *e == malph))),
        "Expected Sylas with StealsGameUlt"
    );
}

#[test]
fn countered_pick_flags_lane_counter_risk() {
    let mut draft = Draft::default();
    let malph = index(54).unwrap();
    let jax = index(24).unwrap();
    draft.set_pick(Role::Top.slot(false), Some(malph));
    let picks = draft.suggest(true, Role::Top, &NO_BANS, None, DraftFilter::BestFit, 173);
    let jax_pick = picks.iter().find(|p| p.id == jax).expect("Jax in list");
    assert!(
        jax_pick
            .risks
            .contains(&draft_core::DraftRisk::CounteredInLane(malph))
    );
}

#[test]
fn heavy_enemy_ad_elevates_armor_tanks() {
    let mut draft = Draft::default();
    draft.set_pick(Role::Top.slot(false), index(86));
    draft.set_pick(Role::Jungle.slot(false), index(64));
    draft.set_pick(Role::Mid.slot(false), index(157));
    draft.set_pick(Role::Bottom.slot(false), index(222));
    let top_picks = draft.suggest(true, Role::Top, &NO_BANS, None, DraftFilter::BestFit, 10);
    let malph = index(54).unwrap();
    assert!(
        top_picks
            .iter()
            .any(|p| p.id == malph && p.reasons.contains(&DraftReason::StacksResistanceIntoComp)),
        "Expected Malphite with StacksResistanceIntoComp vs full AD"
    );
}

#[test]
fn mid_jungle_and_bot_lane_2v2_synergies_trigger() {
    let mut mj_draft = Draft::default();
    let lee = index(64).unwrap();
    mj_draft.set_pick(Role::Jungle.slot(true), Some(lee));
    let mid_picks = mj_draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::BestFit, 10);
    assert!(
        mid_picks
            .iter()
            .any(|p| p.reasons.contains(&DraftReason::MidJungleSynergy(lee))),
        "Expected MidJungleSynergy with AD Jungle Lee Sin"
    );

    let mut bot_draft = Draft::default();
    let cait = index(51).unwrap();
    bot_draft.set_pick(Role::Bottom.slot(true), Some(cait));
    let supp_picks = bot_draft.suggest(
        true,
        Role::Support,
        &NO_BANS,
        None,
        DraftFilter::BestFit,
        15,
    );
    assert!(
        supp_picks
            .iter()
            .any(|p| p.reasons.contains(&DraftReason::BotLaneSynergy(cait))),
        "Expected BotLaneSynergy with Caitlyn"
    );
}

#[test]
fn hover_aware_ban_advisor_suggests_hard_counters() {
    let draft = Draft::default();
    let naut = index(111).unwrap();
    let morg = index(25).unwrap();
    let bans = draft.suggest_bans_for(true, &NO_BANS, Some(Role::Support), Some(naut), 10);
    assert!(
        bans.iter().any(|b| b.id == morg
            && matches!(b.reason, draft_core::BanReason::CountersYourPick(id) if id == naut)),
        "Expected Morgana ban when hovering Nautilus"
    );

    let malph = index(54).unwrap();
    let sylas = index(517).unwrap();
    let top_bans = draft.suggest_bans_for(true, &NO_BANS, Some(Role::Top), Some(malph), 10);
    assert!(
        top_bans.iter().any(|b| b.id == sylas
            && matches!(b.reason, draft_core::BanReason::CountersYourPick(id) if id == malph)),
        "Expected Sylas ban when hovering Malphite"
    );
}

#[test]
fn blind_pick_rewards_flex_champions_without_breaking_ordering() {
    let draft = Draft::default();
    let picks = draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::BestFit, 20);
    assert!(picks.windows(2).all(|w| w[0].fit_score >= w[1].fit_score));
    assert!(
        picks
            .iter()
            .any(|p| p.reasons.contains(&DraftReason::FlexPickValue)),
        "Expected FlexPickValue on empty enemy draft"
    );
}

#[test]
fn all_matchup_keys_exist_in_roster() {
    for &key in draft_core::all_referenced_matchup_keys() {
        assert!(
            index(key).is_some(),
            "Matchup key {key} missing from CHAMPIONS roster"
        );
    }
    for &key in draft_core::SYLAS_TOP_ULTS {
        assert!(
            index(key).is_some(),
            "Sylas ult key {key} missing from CHAMPIONS roster"
        );
    }
}

#[test]
fn flex_roster_unlocks_multi_role_picks() {
    let poppy = index(78).unwrap();
    let gragas = index(79).unwrap();
    let talon = index(91).unwrap();
    let mel = index(800).unwrap();
    assert!(draft_core::flex_role_count(poppy) >= 3);
    assert!(draft_core::flex_role_count(gragas) >= 4);
    assert!(draft_core::flex_role_count(talon) >= 2);
    assert!(draft_core::flex_role_count(mel) >= 3);

    // Poppy can now be suggested in Top & Jungle against dashers
    let mut draft = Draft::default();
    let camille = index(164).unwrap();
    draft.set_pick(Role::Top.slot(false), Some(camille));
    let top_picks = draft.suggest(true, Role::Top, &NO_BANS, None, DraftFilter::BestFit, 25);
    assert!(
        top_picks.iter().any(|p| p.id == poppy),
        "Expected Poppy to appear in Top lane suggestions vs Camille"
    );

    let mut jg_draft = Draft::default();
    let lee = index(64).unwrap();
    jg_draft.set_pick(Role::Jungle.slot(false), Some(lee));
    let jg_picks = jg_draft.suggest(true, Role::Jungle, &NO_BANS, None, DraftFilter::BestFit, 25);
    assert!(
        jg_picks.iter().any(|p| p.id == poppy),
        "Expected Poppy to appear in Jungle suggestions vs Lee Sin"
    );
}

#[test]
fn mid_jungle_tempo_rewards_push_roam_and_warns_double_passive() {
    // Push-and-roam tempo: Lee Sin JG + Ahri Mid
    let mut tempo_draft = Draft::default();
    let lee = index(64).unwrap();
    let ahri = index(103).unwrap();
    tempo_draft.set_pick(Role::Jungle.slot(true), Some(lee));
    let mid_picks = tempo_draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::BestFit, 173);
    let ahri_pick = mid_picks
        .iter()
        .find(|p| p.id == ahri)
        .expect("Ahri in Mid picks");
    assert!(
        ahri_pick
            .reasons
            .contains(&DraftReason::StrongMidJungleTempo(lee)),
        "Expected StrongMidJungleTempo(Lee Sin) on Ahri, got {:?}",
        ahri_pick.reasons
    );

    // Double-passive warning: Karthus JG + Kassadin Mid
    let mut passive_draft = Draft::default();
    let karthus = index(30).unwrap();
    let kassadin = index(38).unwrap();
    passive_draft.set_pick(Role::Jungle.slot(true), Some(karthus));
    let passive_picks =
        passive_draft.suggest(true, Role::Mid, &NO_BANS, None, DraftFilter::BestFit, 173);
    let kass_pick = passive_picks
        .iter()
        .find(|p| p.id == kassadin)
        .expect("Kassadin in Mid picks");
    assert!(
        kass_pick
            .risks
            .contains(&draft_core::DraftRisk::PassiveMidJungle(karthus)),
        "Expected PassiveMidJungle(Karthus) on Kassadin, got {:?}",
        kass_pick.risks
    );
}

#[test]
fn support_triangle_and_jungle_invade_counters_trigger() {
    // Support triangle: Warden (Braum) beats Engage (Leona)
    let mut supp_draft = Draft::default();
    let leona = index(89).unwrap();
    let braum = index(201).unwrap();
    supp_draft.set_pick(Role::Support.slot(false), Some(leona));
    let supp_picks = supp_draft.suggest(
        true,
        Role::Support,
        &NO_BANS,
        None,
        DraftFilter::BestFit,
        173,
    );
    let braum_pick = supp_picks
        .iter()
        .find(|p| p.id == braum)
        .expect("Braum in Support picks");
    assert!(
        braum_pick
            .reasons
            .contains(&DraftReason::SupportTriangleAdvantage(leona)),
        "Expected SupportTriangleAdvantage(Leona) on Braum, got {:?}",
        braum_pick.reasons
    );

    // Jungle invade counter: Early invader (Lee Sin) punishes passive farmer (Karthus)
    let mut jg_draft = Draft::default();
    let karthus = index(30).unwrap();
    let lee = index(64).unwrap();
    jg_draft.set_pick(Role::Jungle.slot(false), Some(karthus));
    let jg_picks = jg_draft.suggest(
        true,
        Role::Jungle,
        &NO_BANS,
        None,
        DraftFilter::BestFit,
        173,
    );
    let lee_pick = jg_picks
        .iter()
        .find(|p| p.id == lee)
        .expect("Lee Sin in Jungle picks");
    assert!(
        lee_pick
            .reasons
            .contains(&DraftReason::PunishesEnemyJungleTempo(karthus)),
        "Expected PunishesEnemyJungleTempo(Karthus) on Lee Sin, got {:?}",
        lee_pick.reasons
    );
}

#[test]
fn weakside_anchor_and_resource_conflict_trigger() {
    let mut draft = Draft::default();
    let jinx = index(222).unwrap();
    let ornn = index(516).unwrap();
    let vayne = index(67).unwrap();
    draft.set_pick(Role::Bottom.slot(true), Some(jinx));
    let top_picks = draft.suggest(true, Role::Top, &NO_BANS, None, DraftFilter::BestFit, 173);
    let ornn_pick = top_picks
        .iter()
        .find(|p| p.id == ornn)
        .expect("Ornn in Top picks");
    assert!(
        ornn_pick.reasons.contains(&DraftReason::ReliableWeakside),
        "Expected ReliableWeakside on Ornn with ally Jinx, got {:?}",
        ornn_pick.reasons
    );
    let vayne_pick = top_picks
        .iter()
        .find(|p| p.id == vayne)
        .expect("Vayne in Top picks");
    assert!(
        vayne_pick
            .risks
            .contains(&draft_core::DraftRisk::ResourceConflict),
        "Expected ResourceConflict on Vayne top with ally Jinx, got {:?}",
        vayne_pick.risks
    );
}

#[test]
fn split_push_archetype_detected_for_duelist_core() {
    let mut draft = Draft::default();
    // Fiora (Top) + Tryndamere (Mid? No, just Fiora + Yorick or Fiora + Jax)
    draft.set_pick(Role::Top.slot(true), index(114)); // Fiora
    draft.set_pick(Role::Mid.slot(true), index(83)); // Yorick
    let profile = draft.analyze_team(true);
    assert_eq!(
        profile.archetype,
        draft_core::CompArchetype::SplitPush,
        "Expected SplitPush archetype for Fiora + Yorick, got {:?}",
        profile.archetype
    );
}

#[test]
fn evaluate_pick_scores_arbitrary_and_picked_champions() {
    let draft = Draft::example();
    let jinx = index(222).unwrap();
    let garen = index(86).unwrap();

    // Arbitrary unpicked candidate (even if banned in mask)
    let mut bans = NO_BANS;
    bans[jinx] = true;
    let eval_jinx = draft
        .evaluate_pick(true, Role::Bottom, jinx, &bans, None)
        .expect("evaluate_pick should score Jinx even if banned");
    assert_eq!(eval_jinx.id, jinx);
    assert!(eval_jinx.fit_score <= 100);
    assert!(!eval_jinx.reasons.is_empty());

    // Already-picked champion evaluates cleanly against the remaining 9 slots
    let eval_garen = draft
        .evaluate_pick(true, Role::Top, garen, &NO_BANS, None)
        .expect("evaluate_pick should score already-picked Garen");
    assert_eq!(eval_garen.id, garen);
    assert!(eval_garen.fit_score <= 100);
    assert!(
        draft
            .evaluate_pick(true, Role::Top, 9999, &NO_BANS, None)
            .is_none()
    );
}

#[test]
fn blind_exposure_penalizes_uncovered_counters_and_reacts_to_bans() {
    let draft = Draft::default();
    let malphite = index(54).unwrap();
    let open = draft
        .evaluate_pick(true, Role::Top, malphite, &NO_BANS, None)
        .expect("Malphite blind eval");
    assert!(
        open.risks
            .iter()
            .any(|r| matches!(r, draft_core::DraftRisk::HighBlindExposure(_))),
        "Expected HighBlindExposure for blind Malphite, got {:?}",
        open.risks
    );

    // Ban all popular Top counters to Malphite -> score improves and exposure clears.
    let mut bans = NO_BANS;
    for key in [
        517, 82, 887, 68, 31, 420, 875, 106, 6, 126, 10, 266, 41, 164, 150, 92, 122, 114, 2, 74,
        83, 17, 14, 36, 48, 75,
    ] {
        if let Some(id) = index(key) {
            bans[id] = true;
        }
    }
    let safe = draft
        .evaluate_pick(true, Role::Top, malphite, &bans, None)
        .expect("Malphite safe blind eval");
    assert!(
        safe.fit_score > open.fit_score,
        "Banning Malphite counters should improve blind fit score ({} > {})",
        safe.fit_score,
        open.fit_score
    );
    assert!(
        !safe
            .risks
            .iter()
            .any(|r| matches!(r, draft_core::DraftRisk::HighBlindExposure(_))),
        "Expected HighBlindExposure cleared after banning counters, got {:?}",
        safe.risks
    );
}

#[test]
fn comp_coherence_rewards_fit_and_flags_anti_synergy() {
    // PokeSiege core: Jayce (Top), Nidalee (JG), Varus (Bot)
    let mut poke = Draft::default();
    poke.set_pick(Role::Top.slot(true), index(126));
    poke.set_pick(Role::Jungle.slot(true), index(76));
    poke.set_pick(Role::Bottom.slot(true), index(110));
    assert_eq!(
        poke.analyze_team(true).archetype,
        draft_core::CompArchetype::PokeSiege
    );

    let xerath = index(101).unwrap();
    let leona = index(89).unwrap();
    let x_eval = poke
        .evaluate_pick(true, Role::Support, xerath, &NO_BANS, None)
        .unwrap();
    assert!(
        x_eval.reasons.contains(&DraftReason::CompletesTeamComp),
        "Expected CompletesTeamComp on Xerath in PokeSiege, got {:?}",
        x_eval.reasons
    );
    let l_eval = poke
        .evaluate_pick(true, Role::Support, leona, &NO_BANS, None)
        .unwrap();
    assert!(
        l_eval
            .risks
            .contains(&draft_core::DraftRisk::BreaksTeamComp),
        "Expected BreaksTeamComp on Leona in PokeSiege, got {:?}",
        l_eval.risks
    );

    // Zero sustained objective DPS comp triggers LowObjectiveDps
    let mut no_dps = Draft::default();
    no_dps.set_pick(Role::Top.slot(true), index(516)); // Ornn
    no_dps.set_pick(Role::Jungle.slot(true), index(113)); // Sejuani
    no_dps.set_pick(Role::Mid.slot(true), index(127)); // Lissandra
    no_dps.set_pick(Role::Bottom.slot(true), index(202)); // Jhin (low DPS vs Baron)
    assert!(
        no_dps
            .analyze_team(true)
            .warnings
            .contains(&CompWarning::LowObjectiveDps),
        "Expected LowObjectiveDps warning, got {:?}",
        no_dps.analyze_team(true).warnings
    );
}

#[test]
fn systematic_kit_counters_and_bot_cross_lane_work() {
    // 1. Channel interrupt vs Katarina
    let mut ch = Draft::default();
    let kat = index(55).unwrap();
    let liss = index(127).unwrap();
    ch.set_pick(Role::Mid.slot(false), Some(kat));
    let liss_eval = ch
        .evaluate_pick(true, Role::Mid, liss, &NO_BANS, None)
        .unwrap();
    assert!(
        liss_eval
            .reasons
            .contains(&DraftReason::InterruptsEnemyChannel(kat)),
        "Expected InterruptsEnemyChannel(Katarina), got {:?}",
        liss_eval.reasons
    );

    // 2. Projectile block (Braum vs MF + Ashe)
    let mut proj = Draft::default();
    let mf = index(21).unwrap();
    let ashe = index(22).unwrap();
    let braum = index(201).unwrap();
    proj.set_pick(Role::Bottom.slot(false), Some(mf));
    proj.set_pick(Role::Support.slot(false), Some(ashe));
    let braum_eval = proj
        .evaluate_pick(true, Role::Support, braum, &NO_BANS, None)
        .unwrap();
    assert!(
        braum_eval
            .reasons
            .iter()
            .any(|r| matches!(r, DraftReason::BlocksEnemyProjectiles(_))),
        "Expected BlocksEnemyProjectiles on Braum, got {:?}",
        braum_eval.reasons
    );
    assert!(
        braum_eval
            .reasons
            .contains(&DraftReason::CountersBotLanePartner(mf)),
        "Expected CountersBotLanePartner(MF) on Braum, got {:?}",
        braum_eval.reasons
    );

    // 3. Cross-lane penalty (Samira into enemy Braum)
    let mut vs_braum = Draft::default();
    vs_braum.set_pick(Role::Support.slot(false), Some(braum));
    let samira = index(360).unwrap();
    let sam_eval = vs_braum
        .evaluate_pick(true, Role::Bottom, samira, &NO_BANS, None)
        .unwrap();
    assert!(
        sam_eval
            .risks
            .contains(&draft_core::DraftRisk::CounteredByBotPartner(braum)),
        "Expected CounteredByBotPartner(Braum) on Samira, got {:?}",
        sam_eval.risks
    );

    // 4. Stealth reveal vs Evelynn
    let mut st = Draft::default();
    let eve = index(28).unwrap();
    let tf = index(4).unwrap();
    st.set_pick(Role::Jungle.slot(false), Some(eve));
    let tf_eval = st
        .evaluate_pick(true, Role::Mid, tf, &NO_BANS, None)
        .unwrap();
    assert!(
        tf_eval
            .reasons
            .contains(&DraftReason::RevealsEnemyStealth(eve)),
        "Expected RevealsEnemyStealth(Evelynn) on TF, got {:?}",
        tf_eval.reasons
    );

    // 5. Dynamic Sejuani melee synergy
    let mut sej_d = Draft::default();
    let sej = index(113).unwrap();
    let jax = index(24).unwrap();
    sej_d.set_pick(Role::Jungle.slot(true), Some(sej));
    let jax_eval = sej_d
        .evaluate_pick(true, Role::Top, jax, &NO_BANS, None)
        .unwrap();
    assert!(
        jax_eval
            .reasons
            .contains(&DraftReason::MeleeSynergySetup(sej)),
        "Expected MeleeSynergySetup(Sejuani) on Jax, got {:?}",
        jax_eval.reasons
    );
}

#[test]
fn ban_advisor_respects_enemy_open_roles_and_outlook_computes_macro_edge() {
    // Enemy already locked Bot (Caitlyn) and Support (Leona); Top/JG/Mid are open.
    let mut draft = Draft::default();
    draft.set_pick(Role::Bottom.slot(false), index(51));
    draft.set_pick(Role::Support.slot(false), index(89));
    draft.set_pick(Role::Top.slot(true), index(516)); // Ornn locked on Blue
    draft.set_pick(Role::Mid.slot(true), index(103)); // Ahri locked on Blue (2v2 enables outlook)

    let bans = draft.suggest_bans(true, &NO_BANS, 10);
    assert!(!bans.is_empty());
    for b in &bans {
        let rates = CHAMPIONS[b.id].rates;
        assert!(
            rates[Role::Top as usize] >= 400
                || rates[Role::Jungle as usize] >= 400
                || rates[Role::Mid as usize] >= 400,
            "Ban {} should be playable in an open enemy role (Top/JG/Mid), rates={rates:?}",
            CHAMPIONS[b.id].en
        );
    }

    let outlook = draft
        .draft_outlook(true, &NO_BANS)
        .expect("Expected DraftOutlook with 2 enemy picks");
    assert_eq!(outlook.top_prio, draft_core::LaneEdge::Unmatched);
    assert_eq!(outlook.open_threats.len(), 3);

    let full = Draft::example();
    let full_ol = full
        .draft_outlook(true, &NO_BANS)
        .expect("Expected outlook on Draft::example");
    assert_ne!(full_ol.top_prio, draft_core::LaneEdge::Unmatched);
    assert_ne!(full_ol.jg_tempo, draft_core::LaneEdge::Unmatched);
    assert_ne!(full_ol.mid_prio, draft_core::LaneEdge::Unmatched);
    assert!(full_ol.open_threats.is_empty()); // All 5 enemy roles locked
}

#[test]
fn draft_engine_v3_concave_viability_open_bot_ap_free_scaling_and_gank_risk() {
    // 1. Open-Bot AD projection: Top AD + JG AD (Bot open) elevates AP Mid & flags AD Mid.
    let mut open_bot = Draft::default();
    open_bot.set_pick(Role::Top.slot(true), index(86)); // Garen (AD)
    open_bot.set_pick(Role::Jungle.slot(true), index(64)); // Lee Sin (AD)
    let ahri = index(103).unwrap();
    let zed = index(238).unwrap();
    let ahri_eval = open_bot
        .evaluate_pick(true, Role::Mid, ahri, &NO_BANS, None)
        .unwrap();
    assert!(
        ahri_eval.reasons.contains(&DraftReason::BalancesDamageAp),
        "Expected BalancesDamageAp with open Bot projection, got {:?}",
        ahri_eval.reasons
    );
    let zed_eval = open_bot
        .evaluate_pick(true, Role::Mid, zed, &NO_BANS, None)
        .unwrap();
    assert!(
        zed_eval
            .risks
            .contains(&draft_core::DraftRisk::StacksPhysicalDamage),
        "Expected StacksPhysicalDamage on Zed with open Bot projection, got {:?}",
        zed_eval.risks
    );

    // 2. Bot ADC is NEVER penalized with NoTeamFrontline even when allies are all squishy.
    let mut squishy_allies = Draft::default();
    squishy_allies.set_pick(Role::Top.slot(true), index(126)); // Jayce
    squishy_allies.set_pick(Role::Jungle.slot(true), index(121)); // Kha'Zix
    squishy_allies.set_pick(Role::Mid.slot(true), index(101)); // Xerath
    squishy_allies.set_pick(Role::Support.slot(true), index(117)); // Lulu
    let jinx_eval = squishy_allies
        .evaluate_pick(true, Role::Bottom, index(222).unwrap(), &NO_BANS, None)
        .unwrap();
    assert!(
        !jinx_eval
            .risks
            .contains(&draft_core::DraftRisk::NoTeamFrontline),
        "Bot ADC must never receive NoTeamFrontline risk: {:?}",
        jinx_eval.risks
    );

    // 3. FreeScalingLane triggers for hypercarries into low-dive passive comps.
    let mut passive_enemy = Draft::default();
    passive_enemy.set_pick(Role::Top.slot(false), index(516)); // Ornn (engage 3? use Mundo 36)
    passive_enemy.set_pick(Role::Top.slot(false), index(36)); // Dr. Mundo
    passive_enemy.set_pick(Role::Jungle.slot(false), index(427)); // Ivern
    passive_enemy.set_pick(Role::Mid.slot(false), index(13)); // Ryze
    passive_enemy.set_pick(Role::Bottom.slot(false), index(81)); // Ezreal
    passive_enemy.set_pick(Role::Support.slot(false), index(16)); // Soraka
    let kog_eval = passive_enemy
        .evaluate_pick(true, Role::Bottom, index(96).unwrap(), &NO_BANS, None)
        .unwrap();
    assert!(
        kog_eval.reasons.contains(&DraftReason::FreeScalingLane),
        "Expected FreeScalingLane on Kog'Maw vs passive comp, got {:?}",
        kog_eval.reasons
    );

    // 4. GankVulnerable triggers for immobile squishy mid into Elise + Lissandra.
    let mut gank_setup = Draft::default();
    let elise = index(60).unwrap();
    gank_setup.set_pick(Role::Jungle.slot(false), Some(elise));
    gank_setup.set_pick(Role::Mid.slot(false), index(127)); // Lissandra
    let xerath_eval = gank_setup
        .evaluate_pick(true, Role::Mid, index(101).unwrap(), &NO_BANS, None)
        .unwrap();
    assert!(
        xerath_eval
            .risks
            .contains(&draft_core::DraftRisk::GankVulnerable(elise)),
        "Expected GankVulnerable(Elise) on Xerath vs Elise+Lissandra, got {:?}",
        xerath_eval.risks
    );

    // 5. StacksHealingWeakness triggers on a 3rd mega-healer ally.
    let mut heal_stack = Draft::default();
    heal_stack.set_pick(Role::Top.slot(true), index(266)); // Aatrox
    heal_stack.set_pick(Role::Jungle.slot(true), index(19)); // Warwick
    let soraka_eval = heal_stack
        .evaluate_pick(true, Role::Support, index(16).unwrap(), &NO_BANS, None)
        .unwrap();
    assert!(
        soraka_eval
            .risks
            .contains(&draft_core::DraftRisk::StacksHealingWeakness),
        "Expected StacksHealingWeakness on 3rd mega-healer, got {:?}",
        soraka_eval.risks
    );

    // 6. EnablesResetCarry triggers for hard engage + Viego.
    let mut reset_d = Draft::default();
    let viego = index(234).unwrap();
    reset_d.set_pick(Role::Jungle.slot(true), Some(viego));
    let naut_eval = reset_d
        .evaluate_pick(true, Role::Support, index(111).unwrap(), &NO_BANS, None)
        .unwrap();
    assert!(
        naut_eval
            .reasons
            .contains(&DraftReason::EnablesResetCarry(viego)),
        "Expected EnablesResetCarry(Viego) on Nautilus, got {:?}",
        naut_eval.reasons
    );

    // 7. Role-aware profiles: Support Ashe does NOT clear LowObjectiveDps, Karma Mid counts as carry AP.
    let mut no_obj = Draft::default();
    no_obj.set_pick(Role::Top.slot(true), index(516)); // Ornn
    no_obj.set_pick(Role::Jungle.slot(true), index(113)); // Sejuani
    no_obj.set_pick(Role::Mid.slot(true), index(127)); // Lissandra
    no_obj.set_pick(Role::Bottom.slot(true), index(202)); // Jhin
    no_obj.set_pick(Role::Support.slot(true), index(22)); // Ashe Support
    assert!(
        no_obj
            .analyze_team(true)
            .warnings
            .contains(&CompWarning::LowObjectiveDps),
        "Support Ashe must not clear LowObjectiveDps"
    );

    let mut karma_mid = Draft::default();
    karma_mid.set_pick(Role::Top.slot(true), index(86)); // Garen AD
    karma_mid.set_pick(Role::Mid.slot(true), index(43)); // Karma Mid AP (weight 4)
    assert!(
        karma_mid.analyze_team(true).ap_pct >= 45,
        "Karma Mid should contribute full carry AP damage, got {}%",
        karma_mid.analyze_team(true).ap_pct
    );

    // 8. Tiered hard counters (Rammus vs Master Yi, Malphite vs Jax, Galio vs Fizz).
    assert_eq!(
        draft_core::direct_counter(33, 11, true),
        Some((26, draft_core::CounterKind::LaneCounter))
    );
    assert_eq!(
        draft_core::direct_counter(54, 24, true),
        Some((26, draft_core::CounterKind::LaneCounter))
    );
    assert_eq!(
        draft_core::direct_counter(3, 105, true),
        Some((26, draft_core::CounterKind::LaneCounter))
    );
}
