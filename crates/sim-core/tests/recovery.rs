use sim_core::{persistence, *};
use std::path::PathBuf;
fn directory(test: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("statecraft-recovery-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn setup() -> (Content, World) {
    let c = Content::bundled().unwrap();
    let w = World::new(&c, CountryId("GBR".into()), 5).unwrap();
    (c, w)
}
#[test]
fn damaged_primary_never_overwrites_a_good_backup() {
    let dir = directory("damaged");
    let path = dir.join("campaign.json");
    let (c, mut w) = setup();
    persistence::save(&path, &w, &c).unwrap();
    let original = w.hash();
    w.advance(&c, sim_core::DaySpan::new(1)).unwrap();
    persistence::save(&path, &w, &c).unwrap();
    std::fs::write(&path, b"damaged primary").unwrap();
    w.advance(&c, sim_core::DaySpan::new(1)).unwrap();
    persistence::save(&path, &w, &c).unwrap();
    assert_eq!(
        persistence::load(&path.with_extension("json.bak"), &c)
            .unwrap()
            .hash(),
        original
    );
    assert_eq!(persistence::load(&path, &c).unwrap().hash(), w.hash());
    assert!(dir.join("campaign.json.rejected-1").exists());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn interrupted_valid_write_can_be_reviewed_and_restored_without_losing_originals() {
    let dir = directory("interrupted");
    let path = dir.join("campaign.json");
    let (c, mut w) = setup();
    persistence::save(&path, &w, &c).unwrap();
    let original = w.hash();
    w.advance(&c, sim_core::DaySpan::new(3)).unwrap();
    let pending = path.with_extension("json.tmp");
    std::fs::write(&pending, persistence::encode(&w, &c).unwrap()).unwrap();
    let candidates = persistence::recovery_candidates(&path, &c);
    assert_eq!(candidates.len(), 2);
    assert_eq!(
        candidates
            .iter()
            .find(|r| r.kind == persistence::RecoveryKind::PendingSave)
            .unwrap()
            .day,
        Some(CampaignDay::new(3))
    );
    assert!(persistence::save(&path, &w, &c).is_err());
    let restored = persistence::restore(&path, &pending, &c).unwrap();
    assert_eq!(restored.hash(), w.hash());
    assert!(!pending.exists());
    assert_eq!(
        persistence::load(&dir.join("campaign.json.before-recovery-1"), &c)
            .unwrap()
            .hash(),
        original
    );
    assert!(dir.join("campaign.json.tmp.interrupted-1").exists());
    persistence::save(&path, &restored, &c).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn invalid_restore_does_not_mutate_any_snapshot() {
    let dir = directory("invalid");
    let path = dir.join("campaign.json");
    let (c, w) = setup();
    persistence::save(&path, &w, &c).unwrap();
    let before = std::fs::read(&path).unwrap();
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, b"corrupt").unwrap();
    assert!(persistence::restore(&path, &temp, &c).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(std::fs::read(&temp).unwrap(), b"corrupt");
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn interrupted_backup_is_visible_and_can_be_archived_by_explicit_recovery() {
    let dir = directory("backup-stage");
    let path = dir.join("campaign.json");
    let (c, mut w) = setup();
    persistence::save(&path, &w, &c).unwrap();
    std::fs::write(
        path.with_extension("json.backup.tmp"),
        b"interrupted backup",
    )
    .unwrap();
    w.advance(&c, sim_core::DaySpan::new(1)).unwrap();
    assert!(
        persistence::recovery_candidates(&path, &c)
            .iter()
            .any(|r| r.kind == persistence::RecoveryKind::PendingBackup && r.error.is_some())
    );
    let restored = persistence::restore(&path, &path, &c).unwrap();
    assert_eq!(restored.day.units(), 0);
    assert!(!path.with_extension("json.backup.tmp").exists());
    persistence::save(&path, &w, &c).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn what_a_full_disk_left_of_a_backup_does_not_block_the_next_save() {
    let dir = directory("full-disk");
    let path = dir.join("campaign.json");
    let stage = path.with_extension("json.backup.tmp");
    let (c, mut w) = setup();
    persistence::save(&path, &w, &c).unwrap();
    // Nothing at all, half a campaign, or all of it.
    for halves in 0..=2 {
        let before = persistence::load(&path, &c).unwrap().hash();
        let primary = std::fs::read(&path).unwrap();
        std::fs::write(&stage, &primary[..primary.len() * halves / 2]).unwrap();
        w.advance(&c, sim_core::DaySpan::new(1)).unwrap();
        persistence::save(&path, &w, &c).unwrap();
        let hash = |p: &std::path::Path| persistence::load(p, &c).unwrap().hash();
        assert_eq!(hash(&path), w.hash());
        assert_eq!(hash(&path.with_extension("json.bak")), before);
        assert!(!stage.exists());
    }
    // None of these was worth an archive.
    assert!(!dir.join("campaign.json.backup.tmp.interrupted-1").exists());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn a_whole_campaign_in_an_unfinished_backup_is_kept() {
    let dir = directory("whole-stage");
    let path = dir.join("campaign.json");
    let stage = path.with_extension("json.backup.tmp");
    let (c, mut w) = setup();
    persistence::save(&stage, &w, &c).unwrap();
    let other = w.hash();
    w.advance(&c, sim_core::DaySpan::new(1)).unwrap();
    persistence::save(&path, &w, &c).unwrap();
    persistence::save(&path, &w, &c).unwrap();
    let kept = dir.join("campaign.json.backup.tmp.interrupted-1");
    assert_eq!(persistence::load(&kept, &c).unwrap().hash(), other);
    assert!(!stage.exists());
    std::fs::remove_dir_all(dir).unwrap();
}
/// Two worlds that this version has, in one folder: each snapshot keeps its own.
#[test]
fn a_backup_from_another_world_is_restored_with_that_world() {
    let dir = directory("two-worlds");
    let path = dir.join("campaign.json");
    let current = Content::grand_strategy_world().unwrap();
    let w = World::new(&current, CountryId("KEN".into()), 42).unwrap();
    let earlier = Content::grand_strategy_bundled().unwrap();
    let mut pending = World::new(&earlier, CountryId("BRA".into()), 17).unwrap();
    pending
        .issue(
            &earlier,
            Action::Enact {
                policy: "income_tax".into(),
                value: pending.player_country().tax + 1,
            },
        )
        .unwrap();
    pending.advance(&earlier, DaySpan::new(3)).unwrap();
    persistence::save(&path, &w, &current).unwrap();
    let primary = std::fs::read(&path).unwrap();
    let backup = path.with_extension("json.bak");
    let original = persistence::encode(&pending, &earlier).unwrap();
    std::fs::write(&backup, &original).unwrap();
    let candidates = persistence::recovery_candidates_bundled(&path);
    assert!(candidates.iter().all(|entry| entry.error.is_none()));
    let (resolved, mut restored) = persistence::restore_bundled(&path, &backup).unwrap();
    assert_eq!(resolved.hash(), earlier.hash());
    assert_eq!(restored.hash(), pending.hash());
    assert_eq!(std::fs::read(&backup).unwrap(), original);
    assert_eq!(
        std::fs::read(dir.join("campaign.json.before-recovery-1")).unwrap(),
        primary
    );
    restored.advance(&resolved, DaySpan::new(5)).unwrap();
    pending.advance(&earlier, DaySpan::new(5)).unwrap();
    assert_eq!(restored.hash(), pending.hash());
    std::fs::remove_dir_all(dir).unwrap();
}
/// Saves of worlds that are gone say so in plain words and stay as they were.
#[test]
fn a_save_of_a_world_that_is_gone_is_refused_and_left_alone() {
    let dir = directory("gone");
    let path = dir.join("campaign.json");
    let mut gone = Content::bundled().unwrap();
    gone.id = "initial-2000-elections-v8".into();
    let w = World::new(&gone, CountryId("BRA".into()), 17).unwrap();
    persistence::save(&path, &w, &gone).unwrap();
    let original = std::fs::read(&path).unwrap();
    let error = persistence::load_bundled(&path).unwrap_err();
    assert!(error.contains("another version of the game"), "{error}");
    assert!(error.contains("The file is unchanged"), "{error}");
    let candidates = persistence::recovery_candidates_bundled(&path);
    assert!(candidates.iter().all(|entry| entry.error.is_some()));
    assert!(persistence::restore_bundled(&path, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    // Whoever still has the pack can open it.
    assert_eq!(persistence::load(&path, &gone).unwrap().hash(), w.hash());
    std::fs::remove_dir_all(dir).unwrap();
}
/// A header that names an older format does not get a newer world past the checks.
#[test]
fn a_save_with_a_falsely_old_header_is_refused() {
    let (c, w) = setup();
    let bytes = persistence::encode(&w, &c).unwrap();
    let mut header: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    header["schema"] = (persistence::snapshot_schema(&w) - 1).into();
    assert!(persistence::decode(&serde_json::to_vec(&header).unwrap(), &c).is_err());
}
