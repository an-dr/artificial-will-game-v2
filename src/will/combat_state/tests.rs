use super::*;

#[test]
fn starts_with_three_lives_and_no_progress() {
    assert_eq!(
        CombatState::default().stats(),
        Stats {
            lives: 3,
            experience: 0,
            level: 1,
            coins: 0,
        }
    );
}

#[test]
fn attacks_use_the_latest_authoritative_position_and_monotonic_sequence() {
    let mut state = CombatState::default();
    state.update_position(12.0, 34.0);
    let first = state.attack(Direction::Left);
    let second = state.attack(Direction::Up);

    assert_eq!((first.sequence, first.x, first.y), (1, 12.0, 34.0));
    assert_eq!(first.direction, Direction::Left);
    assert_eq!(first.reach, ATTACK_REACH);
    assert_eq!(first.half_width, ATTACK_HALF_WIDTH);
    assert_eq!(first.damage, ATTACK_DAMAGE);
    assert_eq!(second.sequence, 2);
    assert_eq!(second.direction, Direction::Up);
}

#[test]
fn invalid_transform_snapshots_do_not_poison_attack_origins() {
    let mut state = CombatState::default();
    state.update_position(12.0, 34.0);
    state.update_position(f32::NAN, f32::INFINITY);
    let attack = state.attack(Direction::Down);
    assert_eq!((attack.x, attack.y), (12.0, 34.0));
    assert_eq!(state.position(), (12.0, 34.0));
}

#[test]
fn damage_has_invulnerability_and_zero_lives_defeats_once() {
    let mut state = CombatState::default();
    assert_eq!(state.damage(1), DamageOutcome::Applied);
    assert_eq!(state.stats().lives, 2);
    assert_eq!(state.damage(1), DamageOutcome::Ignored);

    state.tick(DAMAGE_INVULNERABILITY_SECONDS);
    assert_eq!(state.damage(1), DamageOutcome::Applied);
    state.tick(DAMAGE_INVULNERABILITY_SECONDS);
    assert_eq!(state.damage(1), DamageOutcome::Defeated);
    assert_eq!(state.stats().lives, 0);
    assert_eq!(state.damage(1), DamageOutcome::Ignored);
}

#[test]
fn rewards_grow_coins_and_derive_levels_from_experience() {
    let mut state = CombatState::default();
    assert!(state.grant("experience", 2));
    assert!(state.grant("coins", 4));
    assert_eq!(state.stats().level, 1);
    state.grant("experience", 1);
    state.grant("coins", 2);
    assert!(!state.grant("gems", 9), "unknown kinds are ignored");
    assert_eq!(
        state.stats(),
        Stats {
            lives: 3,
            experience: 3,
            level: 2,
            coins: 6,
        }
    );
}

#[test]
fn rewards_saturate_and_are_ignored_after_defeat() {
    let mut state = CombatState::default();
    state.grant("experience", u32::MAX);
    assert!(!state.grant("experience", 1));
    assert_eq!(state.stats().experience, u32::MAX);
    assert_eq!(state.damage(3), DamageOutcome::Defeated);
    assert!(!state.grant("coins", 1));
    assert_eq!(state.stats().coins, 0);
}

#[test]
fn a_new_session_restores_lives_and_keeps_progress() {
    let mut state = CombatState::default();
    state.grant("coins", 5);
    state.damage(3);
    state.new_session();
    assert_eq!(state.stats().lives, STARTING_LIVES);
    assert_eq!(state.stats().coins, 5);
    assert_eq!(state.damage(1), DamageOutcome::Applied);
}

#[test]
fn progress_round_trips_and_rejects_other_records() {
    let progress = Progress {
        experience: 7,
        coins: 300,
    };
    assert_eq!(Progress::decode(&progress.encode()), Some(progress));
    assert_eq!(Progress::decode(&[]), None);
    assert_eq!(Progress::decode(&[2, 0, 0, 0, 0, 0, 0, 0, 0]), None);
    assert_eq!(Progress::decode(&progress.encode()[..5]), None);
}
