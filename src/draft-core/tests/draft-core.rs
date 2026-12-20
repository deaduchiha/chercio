use draft_core::*;
#[test]
fn rejects_without_mutating() {
    let mut d = FIXTURE;
    assert!(!d.set_pick(10, None));
    assert!(!d.set_pick(4, Some(3)));
    assert!(!d.set_pick(4, Some(16)));
    assert!(d.set_pick(0, Some(3)));
    assert_eq!(d, FIXTURE);
    assert!(d.set_pick(0, None));
    assert!(d.set_pick(4, Some(3)));
}
#[test]
fn sides_and_scores() {
    let bans = Bans::default();
    let r = FIXTURE.recommend(true, &bans);
    assert_eq!(
        r.iter().map(|r| (r.id, r.score)).collect::<Vec<_>>(),
        [(0, 24), (7, 18), (13, 18)]
    );
    assert!(r[0].protected && r[0].pressured);
    let red = FIXTURE.recommend(false, &bans);
    assert!(!red[0].protected && !red[0].pressured);
}
#[test]
fn neutral_ties_and_exclusions() {
    let mut bans = Bans::default();
    let r = Draft::default().recommend(true, &bans);
    assert_eq!(r[0].score, 15);
    assert_eq!((r[1].id, r[2].id), (7, 10));
    for i in POOL {
        bans[i] = i != 10
    }
    assert!(FIXTURE.recommend(true, &bans).is_empty());
    assert_eq!(Draft::default().recommend(true, &bans).len(), 1);
}
