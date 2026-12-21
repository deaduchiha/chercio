use draft_core::{
    CHAMPIONS, CoreBuildSample, Draft, IT_MANA, IT_MELEE_ONLY, IT_RANGED_ONLY, ITEMS, KIT_MANALESS,
    Keystone, ObservedCore, ROLES, RUNE_TREES, RUNES, Role, SummonerSpell, champion_core_spec,
    index, item_info, item_meta, rune_info, rune_tree_info,
};

fn build_enemy_draft(keys: [u16; 5]) -> Draft {
    let mut d = Draft::default();
    let roles = [
        Role::Top,
        Role::Jungle,
        Role::Mid,
        Role::Bottom,
        Role::Support,
    ];
    for (r, k) in roles.into_iter().zip(keys) {
        d.set_pick(r.slot(false), index(k));
    }
    d
}

fn assert_rune_page_legal(rp: &draft_core::RunePage, champ_id: usize) {
    let spec = champion_core_spec(champ_id);
    assert!(rune_tree_info(rp.primary_tree).is_some());
    assert!(rune_tree_info(rp.secondary_tree).is_some());
    assert_ne!(
        rp.primary_tree, rp.secondary_tree,
        "Primary and secondary trees must differ for {}",
        CHAMPIONS[champ_id].en
    );
    for (row, &rid) in rp.primary.iter().enumerate() {
        let info = rune_info(rid)
            .unwrap_or_else(|| panic!("Missing rune {rid} for {}", CHAMPIONS[champ_id].en));
        assert_eq!(
            info.tree_id, rp.primary_tree,
            "Wrong primary tree for {rid}"
        );
        assert_eq!(info.row as usize, row, "Wrong primary row for {rid}");
        if (spec.kit_flags & KIT_MANALESS) != 0 {
            assert!(
                !matches!(rid, 8009 | 8226),
                "Manaless champ {} got mana rune {}",
                CHAMPIONS[champ_id].en,
                info.name
            );
        }
    }
    let s0 = rune_info(rp.secondary[0]).expect("Missing secondary rune 0");
    let s1 = rune_info(rp.secondary[1]).expect("Missing secondary rune 1");
    assert_eq!(s0.tree_id, rp.secondary_tree);
    assert_eq!(s1.tree_id, rp.secondary_tree);
    assert!((1..=3).contains(&s0.row) && (1..=3).contains(&s1.row));
    assert_ne!(s0.row, s1.row, "Secondary runes must be on distinct rows");
    if (spec.kit_flags & KIT_MANALESS) != 0 {
        assert!(!matches!(s0.id, 8009 | 8226) && !matches!(s1.id, 8009 | 8226));
    }
}

fn assert_build_legal(draft: &Draft, champ_id: usize, role: Role) {
    let spec = draft_core::champion_role_spec(champ_id, role);
    let build = draft.recommend_build(true, role, champ_id, None);
    assert!(item_info(build.starter).is_some(), "Invalid starter item");
    assert_rune_page_legal(&build.rune_page, champ_id);

    let all_ids: Vec<u32> = build
        .core
        .iter()
        .chain(build.situational.iter())
        .map(|x| x.id)
        .collect();
    let mut seen_groups = 0u16;
    let mut seen_ids = Vec::new();
    for &id in &all_ids {
        assert!(
            item_info(id).is_some(),
            "Invalid item ID {} for {} ({role:?})",
            id,
            CHAMPIONS[champ_id].en
        );
        assert!(
            !seen_ids.contains(&id),
            "Duplicate item {} in build for {} ({role:?})",
            id,
            CHAMPIONS[champ_id].en
        );
        seen_ids.push(id);
        if let Some(m) = item_meta(id) {
            assert_eq!(
                seen_groups & m.groups,
                0,
                "Unique item group conflict on item {} ({}) for {} ({role:?})",
                id,
                item_info(id).unwrap().name,
                CHAMPIONS[champ_id].en
            );
            seen_groups |= m.groups;
            if (spec.kit_flags & KIT_MANALESS) != 0 {
                assert_eq!(
                    m.traits & IT_MANA,
                    0,
                    "Manaless champ {} ({role:?}) given mana item {}",
                    CHAMPIONS[champ_id].en,
                    item_info(id).unwrap().name
                );
            }
            if (spec.kit_flags & draft_core::KIT_MELEE) != 0 {
                assert_eq!(
                    m.traits & IT_RANGED_ONLY,
                    0,
                    "Melee champ {} ({role:?}) given ranged-only item {}",
                    CHAMPIONS[champ_id].en,
                    item_info(id).unwrap().name
                );
            } else {
                assert_eq!(
                    m.traits & IT_MELEE_ONLY,
                    0,
                    "Ranged champ {} ({role:?}) given melee-only item {}",
                    CHAMPIONS[champ_id].en,
                    item_info(id).unwrap().name
                );
            }
        }
    }
    assert_eq!(build.situational.len(), 3);
    assert!(build.total_gold > 10_000);
}

#[test]
fn all_173_champions_produce_legal_builds_and_runes_across_4_comps() {
    assert!(ITEMS.len() >= 180);
    assert_eq!(RUNE_TREES.len(), 5);
    assert!(RUNES.len() >= 60);
    assert_eq!(CHAMPIONS.len(), 173);
    let comps = [
        Draft::example(),
        build_enemy_draft([266, 113, 50, 222, 16]),
        build_enemy_draft([887, 876, 103, 145, 147]),
        build_enemy_draft([23, 203, 157, 51, 412]),
    ];
    for comp in &comps {
        for id in 0..CHAMPIONS.len() {
            assert_build_legal(comp, id, Role::Bottom);
        }
    }
}

#[test]
fn all_865_champion_role_pairs_are_legal() {
    let draft = Draft::example();
    for id in 0..CHAMPIONS.len() {
        for role in ROLES {
            assert_build_legal(&draft, id, role);
        }
    }
}

#[test]
fn kaisa_orders_nashors_3rd_terminus_4th_zhonyas_5th() {
    let draft = Draft::example(); // Ornn, Lee Sin, Orianna, Caitlyn, Rakan
    let kaisa = index(145).unwrap();
    let build = draft.recommend_build(true, Role::Bottom, kaisa, None);
    assert_eq!(build.starter, 1055); // Doran's Blade
    assert_eq!(build.core[0].id, 6672); // Kraken Slayer
    assert_eq!(build.core[1].id, 3124); // Guinsoo's Rageblade
    assert_eq!(
        build.situational[0].id, 3115,
        "Nashor's Tooth should be 3rd"
    );
    assert_eq!(build.situational[1].id, 3302, "Terminus should be 4th");
    assert_eq!(build.situational[2].id, 3157, "Zhonya's should be 5th");
    assert_eq!(build.rune_page.primary[0], 8008); // Lethal Tempo
    assert_eq!(build.rune_page.secondary_tree, 8300); // Inspiration
}

#[test]
fn jinx_orders_ie_3rd_and_ldr_4th() {
    let draft = Draft::example();
    let jinx = index(222).unwrap();
    let build = draft.recommend_build(true, Role::Bottom, jinx, None);
    assert_eq!(build.situational[0].id, 3031, "Infinity Edge should be 3rd");
    assert_eq!(build.situational[1].id, 3036, "LDR should be 4th vs Ornn");
    assert_eq!(build.rune_page.secondary_tree, 8200); // Sorcery scaling
}

#[test]
fn melee_top_vs_poke_adapts_dorans_shield_and_second_wind() {
    let mut draft = Draft::default();
    draft.set_pick(Role::Top.slot(false), index(17)); // Teemo poke top
    let garen = index(86).unwrap();
    let build = draft.recommend_build(true, Role::Top, garen, None);
    assert_eq!(build.starter, 1054); // Doran's Shield
    assert_eq!(build.rune_page.secondary_tree, 8400); // Resolve
    assert!(build.rune_page.secondary.contains(&8444)); // Second Wind
    assert!(build.rune_page.adapted);
}

#[test]
fn enemy_healing_and_suppression_alerts_trigger() {
    let heal_comp = build_enemy_draft([266, 113, 90, 222, 16]);
    let ad = heal_comp.recommend_build(true, Role::Bottom, index(145).unwrap(), None);
    assert!(ad.early_alerts.iter().any(|a| a.id == 3123)); // Executioner's
    assert!(ad.early_alerts.iter().any(|a| a.id == 3140)); // QSS vs Malzahar
    assert_eq!(ad.summoners, [SummonerSpell::Flash, SummonerSpell::Cleanse]);
    assert!(ad.rune_page.primary.contains(&8017)); // Cut Down vs tanks
}

#[test]
fn knockup_comps_set_tenacity_note_and_sample_overrides_core() {
    let draft = Draft::example();
    let garen = index(86).unwrap();
    let b = draft.recommend_build(true, Role::Top, garen, None);
    assert!(b.knockup_note.is_some());
    assert_eq!(b.boots.id, 3047);

    let kaisa = index(145).unwrap();
    let talon = index(91).unwrap();
    let mut by_champ_role = vec![[None; 5]; CHAMPIONS.len()];
    by_champ_role[kaisa][Role::Bottom as usize] = Some(ObservedCore {
        games: 25,
        item1: 3032,
        item2: 3031,
        item3: 3036,
        boots: 3006,
        keystone: 8005,
        sec_tree: 8200,
    });
    // Override Talon Jungle ONLY — Talon Mid must remain unaffected
    by_champ_role[talon][Role::Jungle as usize] = Some(ObservedCore {
        games: 40,
        item1: 6698,
        item2: 6697,
        item3: 2520,
        boots: 3009,
        keystone: 8021,
        sec_tree: 8300,
    });
    let sample = CoreBuildSample {
        matches: 50,
        region: "EUROPE".to_owned(),
        by_champ_role,
    };
    let sbuild = draft.recommend_build(true, Role::Bottom, kaisa, Some(&sample));
    assert_eq!(sbuild.observed_games, 25);
    assert_eq!(sbuild.core[0].id, 3032);
    assert_eq!(sbuild.core[1].id, 3031);
    assert_eq!(sbuild.rune_page.primary[0], 8005); // Press the Attack
    assert_eq!(sbuild.rune_page.secondary_tree, 8200);

    let tjg = draft.recommend_build(true, Role::Jungle, talon, Some(&sample));
    assert_eq!(tjg.observed_games, 40);
    assert_eq!(tjg.core[0].id, 6698);
    let tmid = draft.recommend_build(true, Role::Mid, talon, Some(&sample));
    assert_eq!(tmid.observed_games, 0);
    assert_eq!(tmid.core[0].id, 6698);
    assert_eq!(tmid.core[1].id, 3142);
}

#[test]
fn talon_jungle_vs_mid_matches_season_16_meta() {
    // Low-CC balanced comp so default boots/summoners show cleanly
    let mut draft = Draft::default();
    draft.set_pick(Role::Mid.slot(false), index(55)); // Katarina
    draft.set_pick(Role::Bottom.slot(false), index(145)); // Kai'Sa
    let talon = index(91).unwrap();

    let jg = draft.recommend_build(true, Role::Jungle, talon, None);
    assert_eq!(jg.starter, 1102); // Gustwalker Hatchling
    assert_eq!(jg.summoners, [SummonerSpell::Flash, SummonerSpell::Smite]);
    assert_eq!(jg.core[0].id, 3179); // Umbral Glaive
    assert_eq!(jg.core[1].id, 6699); // Voltaic Cyclosword
    assert_eq!(jg.boots.id, 3009); // Boots of Swiftness
    assert_eq!(jg.situational[0].id, 2520); // Bastionbreaker
    assert_eq!(jg.keystone, Keystone::FleetFootwork);
    assert_eq!(jg.rune_page.primary[0], 8021); // Fleet Footwork
    assert_eq!(jg.rune_page.secondary_tree, 8300); // Inspiration
    assert_eq!(jg.rune_page.secondary, [8304, 8347]); // Magical Footwear + Cosmic Insight

    let mid = draft.recommend_build(true, Role::Mid, talon, None);
    assert_eq!(mid.starter, 1055); // Doran's Blade
    assert_eq!(mid.summoners, [SummonerSpell::Flash, SummonerSpell::Ignite]);
    assert_eq!(mid.core[0].id, 6698); // Profane Hydra
    assert_eq!(mid.core[1].id, 3142); // Youmuu's Ghostblade
    assert_eq!(mid.keystone, Keystone::Electrocute);
    assert_eq!(mid.rune_page.primary[0], 8112); // Electrocute
}

#[test]
fn all_173_champions_in_jungle_and_support_get_correct_starters_and_runes() {
    let draft = Draft::example();
    const LANE_ONLY_RUNES: [u32; 7] = [8437, 8226, 8345, 8139, 8446, 8444, 8473];
    for (id, champ) in CHAMPIONS.iter().enumerate() {
        let jg = draft.recommend_build(true, Role::Jungle, id, None);
        assert!(
            matches!(jg.starter, 1101..=1103),
            "{} in Jungle got non-pet starter {} ({:?})",
            champ.en,
            jg.starter,
            item_info(jg.starter).map(|i| i.name)
        );
        assert_eq!(
            jg.summoners[1],
            SummonerSpell::Smite,
            "{} in Jungle missing Smite",
            champ.en
        );
        assert_rune_page_legal(&jg.rune_page, id);
        for &rid in jg
            .rune_page
            .primary
            .iter()
            .chain(jg.rune_page.secondary.iter())
        {
            assert!(
                !LANE_ONLY_RUNES.contains(&rid),
                "{} in Jungle got lane-only rune {} ({})",
                champ.en,
                rid,
                rune_info(rid).map_or("?", |r| r.name)
            );
        }

        let sup = draft.recommend_build(true, Role::Support, id, None);
        assert_eq!(
            sup.starter, 3865,
            "{} in Support did not get World Atlas (got {})",
            champ.en, sup.starter
        );
        assert_rune_page_legal(&sup.rune_page, id);
    }
}

#[test]
fn skill_orders_alternate_variants_and_matchup_brief_are_valid() {
    let draft = Draft::example();
    for (id, champ) in CHAMPIONS.iter().enumerate() {
        for role in ROLES {
            let sk = draft_core::champion_skill_order(id, role);
            let mut max_sorted = sk.max_order;
            max_sorted.sort_unstable();
            assert_eq!(
                max_sorted,
                ['E', 'Q', 'W'],
                "Invalid max order for {} ({role:?})",
                champ.en
            );
            let mut start_sorted = sk.start;
            start_sorted.sort_unstable();
            assert_eq!(
                start_sorted,
                ['E', 'Q', 'W'],
                "Invalid start order for {} ({role:?})",
                champ.en
            );

            if draft_core::champion_alternate_variant(id, role).is_some() {
                let alt = draft.recommend_build_variant(
                    true,
                    role,
                    id,
                    draft_core::BuildVariant::Alternate,
                    None,
                );
                assert_eq!(alt.variant, draft_core::BuildVariant::Alternate);
                assert!(alt.variant_labels.is_some());
                assert!(item_info(alt.starter).is_some());
                assert_rune_page_legal(&alt.rune_page, id);
                let spec = draft_core::champion_alternate_variant(id, role).unwrap().2;
                let mut seen_groups = 0u16;
                let mut seen_ids = Vec::new();
                for &iid in alt.core.iter().chain(alt.situational.iter()).map(|x| &x.id) {
                    assert!(
                        item_info(iid).is_some(),
                        "Invalid alt item {iid} for {} ({role:?})",
                        champ.en
                    );
                    assert!(
                        !seen_ids.contains(&iid),
                        "Duplicate alt item {iid} for {} ({role:?})",
                        champ.en
                    );
                    seen_ids.push(iid);
                    if let Some(m) = item_meta(iid) {
                        assert_eq!(
                            seen_groups & m.groups,
                            0,
                            "Unique group conflict on alt item {iid} for {} ({role:?})",
                            champ.en
                        );
                        seen_groups |= m.groups;
                        if (spec.kit_flags & KIT_MANALESS) != 0 {
                            assert_eq!(
                                m.traits & IT_MANA,
                                0,
                                "Manaless alt item {iid} for {} ({role:?})",
                                champ.en
                            );
                        }
                        if (spec.kit_flags & draft_core::KIT_MELEE) != 0 {
                            assert_eq!(m.traits & IT_RANGED_ONLY, 0);
                        } else {
                            assert_eq!(m.traits & IT_MELEE_ONLY, 0);
                        }
                    }
                }
            }
        }
    }

    // Talon Jungle max order is W > Q > E
    let talon = index(91).unwrap();
    assert_eq!(
        draft_core::champion_skill_order(talon, Role::Jungle).max_order,
        ['W', 'Q', 'E']
    );

    // MatchupBrief detects HeavyPoke (Garen vs Teemo) and Bot 2v2 partners
    let mut poke_draft = Draft::default();
    poke_draft.set_pick(Role::Top.slot(false), index(17)); // Teemo
    let gb = poke_draft.recommend_build(true, Role::Top, index(86).unwrap(), None);
    let m = gb.matchup.expect("Expected matchup brief");
    assert_eq!(m.opponent, index(17).unwrap());
    assert_eq!(m.threat, draft_core::MatchupThreat::HeavyPoke);

    let bot_b = draft.recommend_build(true, Role::Bottom, index(145).unwrap(), None);
    let bm = bot_b.matchup.expect("Expected Bot 2v2 matchup brief");
    assert_eq!(bm.ally_partner, index(117)); // Lulu
    assert_eq!(bm.enemy_partner, index(497)); // Rakan
}

#[test]
fn mordekaiser_top_reads_both_blue_and_red_teams() {
    // Blue: Mordekaiser, Vi, Ahri, _, Lulu  |  Red: Ornn, Lee Sin, Orianna, Caitlyn, Rakan
    let mut draft = Draft::example();
    let morde = index(82).unwrap();
    draft.set_pick(Role::Top.slot(true), Some(morde));

    let b = draft.recommend_build(true, Role::Top, morde, None);
    assert_eq!(b.starter, 1054); // Doran's Shield
    assert_eq!(b.core[0].id, 3116); // Rylai's Crystal Scepter
    assert_eq!(b.core[1].id, 4633); // Riftmaker
    assert_eq!(b.boots.id, 3047); // Plated Steelcaps
    assert!(b.knockup_note.is_some());
    assert_eq!(b.situational[0].id, 6653); // Liandry's Torment

    let sit_ids: Vec<u32> = b.situational.iter().map(|i| i.id).collect();
    // Must pick true AP juggernaut / both-team items, never glass-cannon mage items
    assert!(
        sit_ids.iter().any(|id| matches!(id, 8010 | 6665 | 3065)),
        "Expected Bloodletter's/Jak'Sho/Spirit Visage in {sit_ids:?}"
    );
    for glass in [3089, 3135, 4645] {
        assert!(
            !sit_ids.contains(&glass),
            "Mordekaiser must not build glass-cannon mage item {glass} (got {sit_ids:?})"
        );
    }

    assert_eq!(b.rune_page.primary[0], 8010); // Conqueror
    assert!(b.rune_page.primary.contains(&8299)); // Last Stand
    assert!(b.rune_page.secondary.contains(&8453)); // Revitalize
    assert_eq!(b.skill_order.max_order, ['Q', 'E', 'W']);
}
