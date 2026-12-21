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
