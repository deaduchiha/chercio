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
    assert_eq!(
        build.support_item.is_some(),
        role == Role::Support,
        "support_item mismatch for {} ({role:?})",
        CHAMPIONS[champ_id].en
    );
    if let Some(sup) = build.support_item {
        assert!(
            item_info(sup.id).is_some(),
            "Invalid support quest item {}",
            sup.id
        );
        assert!(
            matches!(sup.id, 3869 | 3870 | 3871 | 3876 | 3877),
            "Unexpected support quest item {} for {}",
            sup.id,
            CHAMPIONS[champ_id].en
        );
        assert!(
            !all_ids.contains(&sup.id) && !build.swaps.iter().any(|s| s.id == sup.id),
            "Duplicate support quest item {} in build for {} ({role:?})",
            sup.id,
            CHAMPIONS[champ_id].en
        );
    }
    for &id in all_ids.iter().chain(build.swaps.iter().map(|s| &s.id)) {
        assert!(
            !matches!(id, 3869 | 3870 | 3871 | 3876 | 3877),
            "Support quest item {} leaked into core/sit/swaps for {} ({role:?})",
            id,
            CHAMPIONS[champ_id].en
        );
    }
    let expected_sit = if role == Role::Support { 2 } else { 3 };
    assert_eq!(build.situational.len(), expected_sit);
    let min_gold = if role == Role::Support { 8_500 } else { 10_000 };
    assert!(
        build.total_gold > min_gold,
        "Total gold {} too low for {} ({role:?})",
        build.total_gold,
        CHAMPIONS[champ_id].en
    );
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

#[test]
fn support_quest_upgrades_and_support_builds_adapt_to_both_teams() {
    use draft_core::{BuildArchetype, BuildReason, BuildVariant, SummonerSpell};

    let mut base_draft = Draft::example();
    let jinx = index(222).unwrap();
    let lulu = index(117).unwrap();
    base_draft.set_pick(Role::Bottom.slot(true), Some(jinx));

    // 1. Dream Maker (3870) on Enchanter Lulu with allied hypercarry Jinx
    let lulu_b = base_draft.recommend_build(true, Role::Support, lulu, None);
    assert_eq!(lulu_b.starter, 3865);
    assert_eq!(lulu_b.support_item.unwrap().id, 3870);
    assert_eq!(lulu_b.situational.len(), 2);
    assert!(lulu_b.core.iter().any(|i| i.id == 3504)); // Ardent Censer
    assert_eq!(lulu_b.boots.id, 3158); // Ionian Boots
    assert!(!matches!(lulu_b.summoners[1], SummonerSpell::Ignite)); // Enchanter prefers Heal/Exhaust

    // 2. Celestial Opposition (3869) on Leona vs heavy dive/burst
    let dive_draft = build_enemy_draft([86, 254, 238, 145, 89]); // Garen, Vi, Zed, Kai'Sa, Leona
    let leona = index(89).unwrap();
    let mut leona_draft = dive_draft.clone();
    leona_draft.set_pick(Role::Bottom.slot(true), Some(jinx));
    leona_draft.set_pick(Role::Support.slot(true), Some(leona));
    let leona_b = leona_draft.recommend_build(true, Role::Support, leona, None);
    assert_eq!(leona_b.support_item.unwrap().id, 3869);
    assert!(
        leona_b
            .situational
            .iter()
            .any(|i| i.id == 3109 && matches!(i.reason, BuildReason::SupportVowCarry(_))),
        "Expected Knight's Vow with carry synergy on Leona, got {:?}",
        leona_b.situational
    );

    // 3. Solstice Sleigh (3876) on Rakan/Blitz with carry vs low dive
    let low_dive = build_enemy_draft([516, 57, 61, 51, 201]); // Ornn, Maokai, Orianna, Caitlyn, Braum
    let mut rakan_draft = low_dive.clone();
    rakan_draft.set_pick(Role::Bottom.slot(true), Some(jinx));
    let rakan = index(497).unwrap();
    let rakan_b = rakan_draft.recommend_build(true, Role::Support, rakan, None);
    assert_eq!(rakan_b.support_item.unwrap().id, 3876);
    assert_eq!(rakan_b.boots.id, 3111); // Mercs into Maokai + Orianna + Braum heavy CC
    let mut low_cc = build_enemy_draft([516, 64, 8, 81, 16]); // Ornn, Lee Sin, Vlad, Ezreal, Soraka (mixed, no crit, low CC)
    low_cc.set_pick(Role::Bottom.slot(true), Some(jinx));
    assert_eq!(
        low_cc
            .recommend_build(true, Role::Support, rakan, None)
            .boots
            .id,
        3158 // Ionian Boots on Rakan when CC is light
    );
    let blitz = index(53).unwrap();
    let blitz_b = rakan_draft.recommend_build(true, Role::Support, blitz, None);
    assert_eq!(blitz_b.support_item.unwrap().id, 3876);
    assert_eq!(
        low_cc
            .recommend_build(true, Role::Support, blitz, None)
            .boots
            .id,
        3009 // Swifties on Blitzcrank
    );

    // 4. Zaz'Zak's Realmspike (3871) on AP Supports (Lux, Swain)
    let lux = index(99).unwrap();
    let lux_b = base_draft.recommend_build(true, Role::Support, lux, None);
    assert_eq!(lux_b.archetype, BuildArchetype::ApSupport);
    assert_eq!(lux_b.support_item.unwrap().id, 3871);
    assert_eq!(lux_b.core[0].id, 3118); // Malignance
    assert_eq!(lux_b.core[1].id, 4628); // Horizon Focus

    let swain = index(50).unwrap();
    let swain_b = base_draft.recommend_build(true, Role::Support, swain, None);
    assert_eq!(swain_b.archetype, BuildArchetype::ApSupport);
    assert_eq!(swain_b.support_item.unwrap().id, 3871);
    assert_eq!(swain_b.core[0].id, 3116); // Rylai's

    // 5. Bloodsong (3877) on Pyke and Senna Primary; Enchanter Senna switches to Dream Maker
    let pyke = index(555).unwrap();
    let pyke_b = base_draft.recommend_build(true, Role::Support, pyke, None);
    assert_eq!(pyke_b.support_item.unwrap().id, 3877);
    assert_eq!(pyke_b.boots.id, 3009); // Swifties

    let senna = index(235).unwrap();
    let senna_ad = base_draft.recommend_build(true, Role::Support, senna, None);
    assert_eq!(senna_ad.support_item.unwrap().id, 3877);
    let senna_enc = base_draft.recommend_build_variant(
        true,
        Role::Support,
        senna,
        BuildVariant::Alternate,
        None,
    );
    assert_eq!(senna_enc.archetype, BuildArchetype::Enchanter);
    assert_eq!(senna_enc.support_item.unwrap().id, 3870);
    assert_eq!(senna_enc.core[0].id, 6620); // Echoes of Helia
    assert_eq!(senna_enc.core[1].id, 6617); // Moonstone Renewer

    // 6. Bard Swifties + DMP + Locket; Yuumi never takes Flash; Shen Support uses TankSupport
    let bard = index(432).unwrap();
    let bard_b = base_draft.recommend_build(true, Role::Support, bard, None);
    assert_eq!(bard_b.boots.id, 3009);
    assert_eq!(bard_b.core[0].id, 3742); // Dead Man's Plate
    assert_eq!(bard_b.core[1].id, 3190); // Locket

    let yuumi = index(350).unwrap();
    let yuumi_b = base_draft.recommend_build(true, Role::Support, yuumi, None);
    assert!(!yuumi_b.summoners.contains(&SummonerSpell::Flash));
    assert_eq!(yuumi_b.support_item.unwrap().id, 3870);

    let shen = index(98).unwrap();
    let shen_b = base_draft.recommend_build(true, Role::Support, shen, None);
    assert_eq!(shen_b.archetype, BuildArchetype::TankSupport);
    assert_eq!(shen_b.core[0].id, 3190);
    assert_eq!(shen_b.core[1].id, 3109);

    // 7. Ardent vs Staff of Flowing Water adapts to allied carry type on Sona (low CC)
    let sona = index(37).unwrap();
    let mut ap_ally_draft = low_cc.clone();
    assert!(ap_ally_draft.set_pick(Role::Bottom.slot(true), index(115))); // Ziggs (AP bot)
    assert!(ap_ally_draft.set_pick(Role::Mid.slot(true), index(134))); // Syndra (AP mid)
    let sona_staff = ap_ally_draft.recommend_build(true, Role::Support, sona, None);
    assert!(
        sona_staff
            .situational
            .iter()
            .any(|i| i.id == 6616 && matches!(i.reason, BuildReason::SupportStaffSynergy(_))),
        "Expected Staff of Flowing Water on Sona with Syndra + Ezreal, got {:?}",
        sona_staff.situational
    );
    let mut hyper_ally_draft = low_cc.clone();
    hyper_ally_draft.set_pick(Role::Bottom.slot(true), Some(jinx));
    let sona_ardent = hyper_ally_draft.recommend_build(true, Role::Support, sona, None);
    assert!(
        sona_ardent
            .situational
            .iter()
            .any(|i| i.id == 3504 && matches!(i.reason, BuildReason::SupportArdentSynergy(_))),
        "Expected Ardent Censer on Sona with Jinx, got {:?}",
        sona_ardent.situational
    );

    // 8. Mikael's Blessing on Enchanter vs heavy reducible CC (Ashe + Leona + Lissandra)
    let mut cc_draft = build_enemy_draft([516, 113, 127, 22, 89]); // Ornn, Sejuani, Lissandra, Ashe, Leona
    cc_draft.set_pick(Role::Bottom.slot(true), Some(jinx));
    let milio = index(902).unwrap();
    let milio_b = cc_draft.recommend_build(true, Role::Support, milio, None);
    assert!(
        milio_b
            .situational
            .iter()
            .any(|i| i.id == 3222 && matches!(i.reason, BuildReason::SupportMikaelsVsCc(_))),
        "Expected Mikael's Blessing vs heavy reducible CC, got {:?}",
        milio_b.situational
    );
}

#[test]
fn item_stats_and_synergy_matrix_cover_all_meta_items() {
    use draft_core::{ITEM_META, item_stats, item_synergy_bonus};

    for m in ITEM_META {
        let info = item_info(m.id).unwrap_or_else(|| panic!("Missing item_info for {}", m.id));
        assert!(info.gold > 0, "Zero gold for {} ({})", info.name, m.id);
        let st = item_stats(m.id);
        assert_eq!(
            st.id, m.id,
            "Missing item_stats for {} ({})",
            info.name, m.id
        );
    }

    // Infinity Edge rewards built crit and penalizes 0 crit
    let (ie_0, _) = item_synergy_bonus(3031, &[]);
    let (ie_25, ie_a1) = item_synergy_bonus(3031, &[3032]); // Yun Tal (25% crit)
    let (ie_50, ie_a2) = item_synergy_bonus(3031, &[3032, 3046]); // Yun Tal + PD (50% crit)
    assert!(ie_0 < 0);
    assert!(ie_25 > 0 && ie_a1 == Some(3032));
    assert!(ie_50 > ie_25 && ie_a2 == Some(3032));

    // Rabadon's Deathcap scales with built AP
    let (dc_low, _) = item_synergy_bonus(3089, &[]);
    let (dc_high, dc_anchor) = item_synergy_bonus(3089, &[6655, 4645]); // Luden's + Shadowflame
    assert!(dc_low < 0);
    assert!(dc_high >= 20 && dc_anchor.is_some());

    // Jak'Sho scales with built resists
    let (js_low, _) = item_synergy_bonus(6665, &[]);
    let (js_high, _) = item_synergy_bonus(6665, &[3068, 2504]); // Sunfire + Kaenic
    assert!(js_high > js_low && js_high >= 15);

    // Heartsteel synergizes with Bloodmail / Unending Despair / Riftmaker
    for scaler in [2501, 2502, 4633] {
        let (bonus, anchor) = item_synergy_bonus(scaler, &[3084]);
        assert_eq!(bonus, 16, "Expected Heartsteel synergy for {scaler}");
        assert_eq!(anchor, Some(3084));
    }
}

#[test]
fn dynamic_cores_ally_synergy_and_anti_duplication_work() {
    use draft_core::{BuildArchetype, BuildPriority, BuildReason, BuyTiming};

    // 1. Cleanse does NOT fire on knockup-only Draft::example(), DOES fire vs Leona/Ashe
    let jinx = index(222).unwrap();
    let example_jinx = Draft::example().recommend_build(true, Role::Bottom, jinx, None);
    assert_eq!(
        example_jinx.summoners,
        [SummonerSpell::Flash, SummonerSpell::Barrier],
        "Knockup-only enemy comp must not force Cleanse on ADC"
    );
    let cc_comp = build_enemy_draft([516, 113, 127, 22, 89]); // Ornn, Sejuani, Lissandra, Ashe, Leona
    let cc_jinx = cc_comp.recommend_build(true, Role::Bottom, jinx, None);
    assert_eq!(
        cc_jinx.summoners,
        [SummonerSpell::Flash, SummonerSpell::Cleanse]
    );

    // 2. Tank vs AP Top laner pivots core to MR flex core
    let mut ap_lane = Draft::default();
    ap_lane.set_pick(Role::Top.slot(false), index(17)); // Teemo (AP)
    ap_lane.set_pick(Role::Mid.slot(false), index(103)); // Ahri (AP)
    let ornn = index(516).unwrap();
    let ornn_b = ap_lane.recommend_build(true, Role::Top, ornn, None);
    assert!(
        matches!(
            ornn_b.core[0].reason,
            BuildReason::CoreAdaptedVsLaneAp(_) | BuildReason::CoreAdaptedVsAp
        ),
        "Expected Ornn MR core pivot vs AP top, got {:?}",
        ornn_b.core[0].reason
    );

    // 3. 4-AD ally team pivots Volibear/Jax to AP/Hybrid core
    let mut ad_heavy_ally = Draft::example();
    let voli = index(106).unwrap();
    ad_heavy_ally.set_pick(Role::Top.slot(true), Some(voli));
    ad_heavy_ally.set_pick(Role::Jungle.slot(true), index(64)); // Lee Sin AD
    ad_heavy_ally.set_pick(Role::Mid.slot(true), index(238)); // Zed AD
    ad_heavy_ally.set_pick(Role::Bottom.slot(true), index(222)); // Jinx AD
    ad_heavy_ally.set_pick(Role::Support.slot(true), index(555)); // Pyke AD
    let voli_b = ad_heavy_ally.recommend_build(true, Role::Top, voli, None);
    assert_eq!(voli_b.core[0].reason, BuildReason::CoreAdaptedAllyNeedsAp);
    assert_eq!(voli_b.archetype, BuildArchetype::ApBruiser);
    assert!(voli_b.priorities.contains(&BuildPriority::TeamDamagePivot));

    // 4. Ally AoE GW carrier (Brand) suppresses redundant early GW on ADC into moderate healing,
    //    but keeps early GW into extreme healing/mega healer comps.
    let mut mod_heal = build_enemy_draft([86, 64, 50, 51, 497]); // Swain = 46 healing (< 72)
    mod_heal.set_pick(Role::Support.slot(true), index(63)); // Brand AoE GW carrier
    let cait_skip = mod_heal.recommend_build(true, Role::Bottom, index(51).unwrap(), None);
    assert!(
        !cait_skip.early_alerts.iter().any(|a| a.id == 3123),
        "Brand ally should cover moderate healing so ADC skips early Executioner's"
    );
    assert!(
        cait_skip
            .priorities
            .iter()
            .any(|p| matches!(p, BuildPriority::AntiHealCoveredByAlly(_)))
    );

    let mut extreme_heal = build_enemy_draft([266, 64, 50, 51, 16]); // Aatrox + Swain + Soraka (>= 72)
    extreme_heal.set_pick(Role::Support.slot(true), index(63)); // Brand
    let cait_buy = extreme_heal.recommend_build(true, Role::Bottom, index(51).unwrap(), None);
    assert!(
        cait_buy
            .early_alerts
            .iter()
            .any(|a| a.id == 3123 && a.timing == Some(BuyTiming::AfterSlot1)),
        "Extreme healing must still trigger early Executioner's with AfterSlot1 timing"
    );
}

#[test]
fn adaptive_runes_v3_pivot_guardian_absorb_life_and_shards() {
    use draft_core::RunePageReason;

    // 1. Enchanter Lulu into Leona + Zed + Vi dive pivots to Guardian (8465)
    let dive_comp = build_enemy_draft([86, 254, 238, 145, 89]); // Garen, Vi, Zed, Kai'Sa, Leona
    let lulu = index(117).unwrap();
    let lulu_b = dive_comp.recommend_build(true, Role::Support, lulu, None);
    assert_eq!(lulu_b.rune_page.primary_tree, 8400);
    assert_eq!(lulu_b.rune_page.primary[0], 8465); // Guardian
    assert_eq!(lulu_b.keystone, Keystone::Guardian);
    assert!(matches!(
        lulu_b.rune_page.reason,
        RunePageReason::GuardianVsEngage(_)
    ));

    // 2. Melee Top (Garen) into poke (Teemo) picks Absorb Life (9101) + Second Wind (8444)
    let mut poke_top = Draft::default();
    poke_top.set_pick(Role::Top.slot(false), index(17)); // Teemo
    let garen_b = poke_top.recommend_build(true, Role::Top, index(86).unwrap(), None);
    assert!(garen_b.rune_page.primary.contains(&9101)); // Absorb Life
    assert!(garen_b.rune_page.secondary.contains(&8444)); // Second Wind

    // 3. Bruiser (Darius) with ally Enchanter (Lulu) takes Revitalize (8453) in Resolve
    let mut enc_ally = Draft::default();
    enc_ally.set_pick(Role::Support.slot(true), Some(lulu));
    enc_ally.set_pick(Role::Top.slot(false), index(516)); // Ornn (low reducible CC)
    let darius_b = enc_ally.recommend_build(true, Role::Top, index(122).unwrap(), None);
    assert_eq!(darius_b.rune_page.secondary_tree, 8400);
    assert!(
        darius_b.rune_page.secondary.contains(&8453),
        "Expected Revitalize with ally Lulu, got {:?}",
        darius_b.rune_page.secondary
    );

    // 4. Sorcery mage (Lux Mid) into tank-heavy comp pivots Scorch -> Gathering Storm (8236)
    let tank_comp = build_enemy_draft([516, 113, 31, 51, 89]); // Ornn, Sejuani, Cho'Gath, Caitlyn, Leona
    let lux_b = tank_comp.recommend_build(true, Role::Mid, index(99).unwrap(), None);
    assert_eq!(lux_b.rune_page.primary_tree, 8200);
    assert!(
        lux_b.rune_page.primary.contains(&8236),
        "Expected Gathering Storm vs heavy tanks, got {:?}",
        lux_b.rune_page.primary
    );
}
