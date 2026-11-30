use crate::adapter_bevy::cui_new::config::HandlingConfig;
use crate::adapter_bevy::cui_new::models::{CuiShift, ShiftKeys, ShiftMove, Side};
use std::time::Duration;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn handling(das_ms: u32, arr_ms: u32, dcd_ms: u32) -> HandlingConfig {
    HandlingConfig {
        das_ms,
        arr_ms,
        dcd_ms,
        sdf: 20.0,
    }
}

const NONE: ShiftKeys = ShiftKeys {
    left_held: false,
    right_held: false,
    left_pressed: false,
    right_pressed: false,
};
const PRESS_R: ShiftKeys = ShiftKeys {
    right_held: true,
    right_pressed: true,
    ..NONE
};
const PRESS_L: ShiftKeys = ShiftKeys {
    left_held: true,
    left_pressed: true,
    ..NONE
};
const HOLD_R: ShiftKeys = ShiftKeys {
    right_held: true,
    ..NONE
};
const HOLD_L: ShiftKeys = ShiftKeys {
    left_held: true,
    ..NONE
};

fn mv(side: Side, count: usize) -> Option<ShiftMove> {
    Some(ShiftMove { side, count })
}

/// 各 delta(ミリ秒)を順に進めた、各更新の結果。
fn run(
    shift: CuiShift,
    keys: ShiftKeys,
    h: &HandlingConfig,
    deltas: &[u64],
) -> (CuiShift, Vec<Option<ShiftMove>>) {
    deltas.iter().fold((shift, vec![]), |(s, out), d| {
        let (s, m) = s.tick(keys, h, ms(*d));
        (s, [out, vec![m]].concat())
    })
}

#[test]
fn press_moves_one_immediately() {
    let (_, m) = CuiShift::default().tick(PRESS_R, &handling(150, 30, 0), ms(16));
    assert_eq!(m, mv(Side::Right, 1));
}

#[test]
fn no_move_without_keys() {
    let (s, m) = CuiShift::default().tick(NONE, &handling(150, 30, 0), ms(16));
    assert_eq!((s, m), (CuiShift::default(), None));
}

#[test]
fn no_move_before_das() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(16));
    let (_, out) = run(s, HOLD_R, &h, &[100, 49]);
    assert_eq!(out, [None, None]);
}

#[test]
fn press_delta_is_not_counted_as_das() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(1000));
    let (_, out) = run(s, HOLD_R, &h, &[149, 1]);
    assert_eq!(out, [None, mv(Side::Right, 1)]);
}

#[test]
fn moves_once_when_das_passes() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (_, out) = run(s, HOLD_R, &h, &[100, 50]);
    assert_eq!(out, [None, mv(Side::Right, 1)]);
}

#[test]
fn moves_at_arr_interval() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_L, &h, ms(0));
    let (_, out) = run(s, HOLD_L, &h, &[150, 29, 1, 30, 10, 20]);
    assert_eq!(
        out,
        [
            mv(Side::Left, 1),
            None,
            mv(Side::Left, 1),
            mv(Side::Left, 1),
            None,
            mv(Side::Left, 1)
        ]
    );
}

#[test]
fn large_delta_moves_in_bulk() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (_, out) = run(s, HOLD_R, &h, &[240]);
    assert_eq!(out, [mv(Side::Right, 4)]);
}

#[test]
fn zero_arr_moves_to_wall() {
    let h = handling(150, 0, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (_, out) = run(s, HOLD_R, &h, &[149, 1, 16]);
    assert_eq!(
        out,
        [
            None,
            mv(Side::Right, usize::MAX),
            mv(Side::Right, usize::MAX)
        ]
    );
}

#[test]
fn right_wins_when_both_pressed() {
    let keys = ShiftKeys {
        left_held: true,
        right_held: true,
        left_pressed: true,
        right_pressed: true,
    };
    let (_, m) = CuiShift::default().tick(keys, &handling(150, 30, 0), ms(16));
    assert_eq!(m, mv(Side::Right, 1));
}

#[test]
fn switching_to_opposite_key_restarts_das() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (s, _) = run(s, HOLD_R, &h, &[200]);
    let both = ShiftKeys {
        left_held: true,
        ..NONE
    };
    // 右を離して左を押し続けている。この更新は動かさず、delta も数えない。
    let (s, m) = s.tick(both, &h, ms(500));
    assert_eq!(m, None);
    let (_, out) = run(s, HOLD_L, &h, &[149, 1]);
    assert_eq!(out, [None, mv(Side::Left, 1)]);
}

#[test]
fn release_stops_and_resets() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (s, _) = run(s, HOLD_R, &h, &[200]);
    let (s, m) = s.tick(NONE, &h, ms(16));
    assert_eq!((s, m), (CuiShift::default(), None));
}

#[test]
fn repress_after_release_restarts() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (s, _) = run(s, HOLD_R, &h, &[200]);
    let (s, _) = s.tick(NONE, &h, ms(16));
    let (s, m) = s.tick(PRESS_R, &h, ms(16));
    assert_eq!(m, mv(Side::Right, 1));
    let (_, out) = run(s, HOLD_R, &h, &[149, 1]);
    assert_eq!(out, [None, mv(Side::Right, 1)]);
}

#[test]
fn cut_stops_during_dcd_then_resumes() {
    let h = handling(150, 30, 100);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (s, _) = run(s, HOLD_R, &h, &[300]);
    // held=300, start=max(400,150)=400
    let (s, out) = run(s.cut(&h), HOLD_R, &h, &[50, 49, 1, 30]);
    assert_eq!(out, [None, None, mv(Side::Right, 1), mv(Side::Right, 1)]);
    assert_eq!(s.cut(&handling(150, 30, 0)), s);
}

#[test]
fn cut_with_zero_dcd_changes_nothing() {
    let h = handling(150, 30, 0);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (s, _) = run(s, HOLD_R, &h, &[200]);
    assert_eq!(s.cut(&h), s);
}

#[test]
fn cut_without_side_changes_nothing() {
    let h = handling(150, 30, 100);
    assert_eq!(CuiShift::default().cut(&h), CuiShift::default());
}

#[test]
fn cut_during_das_waits_for_das() {
    let h = handling(150, 30, 100);
    let (s, _) = CuiShift::default().tick(PRESS_R, &h, ms(0));
    let (s, _) = run(s, HOLD_R, &h, &[20]);
    // held=20, start=max(120,150)=150。DAS は溜め直さない。
    let (_, out) = run(s.cut(&h), HOLD_R, &h, &[129, 1]);
    assert_eq!(out, [None, mv(Side::Right, 1)]);
}
