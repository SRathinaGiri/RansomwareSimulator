use ransomware_awareness_simulator::{
    impact::{rupees, Impact},
    simulation::{Method, Phase, Simulation},
    virtual_fs::samples,
};
use std::{fs, time::Duration};

fn seconds(value: u64) -> Duration {
    Duration::from_secs(value)
}

fn attack(demo: &mut Simulation) {
    demo.start();
    demo.tick(seconds(5), 1.);
    assert_eq!(demo.phase(), Phase::Attack);
    assert_eq!(demo.cursor(), 18);
    demo.tick(seconds(5), 1.);
    assert_eq!(demo.phase(), Phase::Ransom);
    assert_eq!(demo.cursor(), 36);
}

#[test]
fn generates_distinct_fictional_documents() {
    let files = samples();
    assert_eq!(files.len(), 36);
    let names: std::collections::HashSet<_> = files.iter().map(|file| file.name).collect();
    assert_eq!(names.len(), 36);
    assert!(files.iter().all(|file| !file.bytes().is_empty()));
    let json = serde_json::to_value(files).unwrap();
    assert_eq!(json[0]["name"], "Trial Balance FY 2025-26.xlsx");
    assert_eq!(json[35]["folder"], "Clients");
}

#[test]
fn transitions_pause_and_resume() {
    let mut demo = Simulation::default();
    demo.recover(Method::Key);
    assert_eq!(demo.phase(), Phase::Ready);
    demo.start();
    demo.set_paused(true);
    demo.tick(seconds(5), 1.);
    assert_eq!(demo.cursor(), 0);
    demo.set_paused(false);
    demo.tick(seconds(2), 2.5);
    assert_eq!(demo.cursor(), 18);
    assert!(demo.preview(0).is_none());
    assert!(demo.preview(35).is_some());
    demo.tick(seconds(5), 1.);
    assert_eq!(demo.phase(), Phase::Ransom);
}

#[test]
fn recovers_and_verifies_every_sample_using_either_method() {
    for method in [Method::Key, Method::Backup] {
        let mut demo = Simulation::default();
        attack(&mut demo);
        demo.recover(method);
        assert_eq!(demo.phase(), Phase::Recover);
        demo.tick(seconds(2), 1.);
        assert_eq!(demo.cursor(), 18);
        demo.tick(seconds(2), 1.);
        assert_eq!(demo.phase(), Phase::Restored);
        assert_eq!(demo.affected_bytes(), 0);
        for (i, sample) in samples().iter().enumerate() {
            assert!(demo.restored(i));
            assert_eq!(demo.preview(i), Some(sample.text()));
        }
    }
}

#[test]
fn reset_discards_simulation_state() {
    let mut demo = Simulation::default();
    attack(&mut demo);
    demo.tick(seconds(42), 1.);
    demo.recover(Method::Backup);
    demo.tick(seconds(2), 1.);
    demo.set_paused(true);
    demo.reset();
    assert_eq!(demo.phase(), Phase::Ready);
    assert_eq!(demo.cursor(), 0);
    assert!(!demo.paused());
    assert_eq!(demo.seconds_remaining(), 86400);
    for (i, sample) in samples().iter().enumerate() {
        assert_eq!(demo.preview(i), Some(sample.text()));
        assert!(demo.technical(i).is_none());
    }
}

#[test]
fn countdown_expiration_preserves_both_recovery_paths() {
    for method in [Method::Key, Method::Backup] {
        let mut demo = Simulation::default();
        attack(&mut demo);
        let bytes = demo.affected_bytes();
        demo.tick(seconds(86401), 1.);
        assert_eq!(demo.seconds_remaining(), 0);
        assert_eq!(demo.phase(), Phase::Ransom);
        assert_eq!(demo.affected_bytes(), bytes);
        demo.recover(method);
        demo.tick(seconds(5), 1.);
        assert_eq!(demo.phase(), Phase::Restored);
    }
}

#[test]
fn computes_impact_excluding_ransom() {
    let impact = Impact::default();
    assert_eq!(impact.productivity(), 300000.);
    assert_eq!(impact.revenue(), 240000.);
    assert_eq!(impact.total(), 680000.);
    assert_eq!(rupees(impact.total()), "₹6,80,000.00");
    assert_eq!(rupees(12345678.5), "₹1,23,45,678.50");
}

#[test]
fn physical_fixture_is_unchanged_after_attack_and_recovery() {
    // The test harness is the only code that creates or removes this fixture.
    let directory =
        std::env::temp_dir().join(format!("awareness-test-{:016x}", rand::random::<u64>()));
    fs::create_dir(&directory).unwrap();
    let file = directory.join("TrialBalance.xlsx");
    fs::write(&file, b"physical sentinel").unwrap();
    let mut demo = Simulation::default();
    attack(&mut demo);
    demo.recover(Method::Key);
    demo.tick(seconds(5), 1.);
    demo.reset();
    assert_eq!(fs::read(&file).unwrap(), b"physical sentinel");
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    fs::remove_file(file).unwrap();
    fs::remove_dir(directory).unwrap();
}
