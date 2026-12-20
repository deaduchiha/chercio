use draft_core::*;
#[test]
fn roster_and_all_roles() {
    assert_eq!(CHAMPIONS.len(), 173);
    let d = Draft::default();
    for (i, c) in CHAMPIONS.iter().enumerate() {
        assert_eq!(index(c.key), Some(i));
        assert!(!c.tags.is_empty() && c.rates.iter().any(|r| *r > 0));
    }
    for role in ROLES {
        for side in [true, false] {
            let r = d.recommend(side, role, &NO_BANS, None);
            assert_eq!(r.len(), 3);
            assert!(r.iter().all(|c| c.share > 0));
            assert_eq!(r, d.recommend(side, role, &NO_BANS, None));
            assert!(r.windows(2).all(|pair| pair[0].share >= pair[1].share));
        }
    }
}
#[test]
fn exclusions_and_invalid_edits() {
    let mut d = Draft::default();
    let r = d.recommend(true, Role::Mid, &NO_BANS, None);
    let mut bans = NO_BANS;
    bans[r[0].id] = true;
    assert!(d.set_pick(7, Some(r[1].id)));
    let before = d.clone();
    assert!(!d.set_pick(0, Some(r[1].id)));
    assert!(!d.set_pick(10, None));
    assert!(!d.set_pick(4, Some(CHAMPIONS.len())));
    assert_eq!(d, before);
    assert!(
        d.recommend(true, Role::Mid, &bans, None)
            .iter()
            .all(|c| !bans[c.id] && c.id != r[1].id)
    );
    assert!(
        d.recommend(false, Role::Top, &[true; CHAMPIONS.len()], None)
            .is_empty()
    );
}
#[test]
fn aggregate_changes_only_its_role() {
    let d = Draft::default();
    let mut s = Sample {
        matches: 100,
        region: "test".into(),
        counts: vec![[0; 5]; CHAMPIONS.len()],
    };
    let id = index(86).unwrap();
    s.counts[id][0] = 80;
    let r = d.recommend(true, Role::Top, &NO_BANS, Some(&s));
    assert_eq!(r[0].id, id);
    assert_eq!(r[0].observed, 80);
    assert_eq!(
        d.recommend(true, Role::Mid, &NO_BANS, Some(&s)),
        d.recommend(true, Role::Mid, &NO_BANS, None)
    );
}
