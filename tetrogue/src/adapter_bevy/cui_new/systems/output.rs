use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind, MinoState};
use bevy::prelude::*;
use num_complex::Complex;
use std::collections::BTreeMap;
use std::io::{Write, stdout};

/// 画面での見た目。表示する1文字を持つ。`Mino` と同じ Entity に付けて、描画に使う。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Display(pub char);

/// `I` や `T` のように、ミノの種類を表す1文字にする。
impl From<MinoKind> for Display {
    fn from(kind: MinoKind) -> Self {
        Self(match kind {
            MinoKind::I => 'I',
            MinoKind::O => 'O',
            MinoKind::T => 'T',
            MinoKind::S => 'S',
            MinoKind::Z => 'Z',
            MinoKind::J => 'J',
            MinoKind::L => 'L',
        })
    }
}

/// 盤面のセル(実部が 0 なら空きの `.`、`GARBAGE` ならせり上がりの `#`、それ以外は `MinoKind::id`)を1文字にする。
/// 知らない値は、せり上がりと同じ `#` にする。
impl From<Complex<i32>> for Display {
    fn from(cell: Complex<i32>) -> Self {
        match cell.re {
            0 => Self('.'),
            GARBAGE => Self('#'),
            id => MinoKind::from_id(id).map_or(Self('#'), Self::from),
        }
    }
}

/// 追加された `Mino` の Entity に、その種類の `Display` を付ける。
pub fn display_system(mut commands: Commands, minos: Query<(Entity, &Mino), Added<Mino>>) {
    for (entity, mino) in &minos {
        commands.entity(entity).insert(Display::from(mino.kind()));
    }
}

/// 画面に表示する文字列を作る。画面のクリアに使う制御文字は含めない。
/// `minos` は、盤面に重ねる操作中のミノ、Next、Hold を、`Display` と組にしたもの。
/// 操作中のミノは盤面に重ねて表示し、`board` は変更しない。
pub(in crate::adapter_bevy::cui_new) fn screen(
    board: &Board,
    minos: &[(Mino, Display)],
    next_visible_count: usize,
    game_over: bool,
) -> String {
    let frame = format!("+{}+", "-".repeat(board.width() * 2 + 1));
    let hold = minos
        .iter()
        .find(|(mino, _)| matches!(mino.state(), MinoState::Hold { .. }))
        .map_or('-', |(_, display)| display.0);
    // 順番(count)の小さい順に並べる。
    let next = minos
        .iter()
        .filter_map(|(mino, display)| match mino.state() {
            MinoState::Next { count } => Some((count, display.0.to_string())),
            _ => None,
        })
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .take(next_visible_count)
        .collect::<Vec<_>>()
        .join(" ");
    let (moving, letter) = minos
        .iter()
        .find(|(mino, _)| matches!(mino.state(), MinoState::Move { .. }))
        .map_or((vec![], ' '), |(mino, display)| (mino.cells(), display.0));
    let rows = board
        .rows()
        .iter()
        .enumerate()
        .skip(board.hidden_rows())
        .map(|(i, line)| {
            let cells = line
                .iter()
                .enumerate()
                .map(|(j, &cell)| {
                    let at = Index {
                        i: i as i32,
                        j: j as i32,
                    };
                    if moving.contains(&at) {
                        letter
                    } else {
                        Display::from(cell).0
                    }
                    .to_string()
                })
                .collect::<Vec<_>>()
                .join(" ");
            format!("| {cells} |\n")
        })
        .collect::<String>();
    let notice = if game_over { "GAME OVER\n" } else { "" };
    format!("Hold: {hold}\nNext: {next}\n{frame}\n{rows}{frame}\n{notice}")
}

/// `text` が、前に出力した画面 `last` と違うときだけ、`last` を `text` に更新して真を返す。
/// 接地中は、ロックダウンのタイマーで `Mino` が毎フレーム変わるが、画面は変わらないので、出力し直さない。
pub(in crate::adapter_bevy::cui_new) fn changed(last: &mut Option<String>, text: &str) -> bool {
    if last.as_deref() == Some(text) {
        return false;
    }
    *last = Some(text.to_owned());
    true
}

/// 画面が変わったときだけ、ターミナルに画面を出力する。`(&Mino, &Display)` を問い合わせて組み立てる。
pub fn output_system(
    mut last: Local<Option<String>>,
    config: Res<BoardConfig>,
    game: Single<(&Board, Has<GameOver>)>,
    minos: Query<(&Mino, &Display)>,
) -> Result {
    let (board, game_over) = *game;
    let minos = minos
        .iter()
        .map(|(mino, display)| (*mino, *display))
        .collect::<Vec<_>>();
    let text = screen(board, &minos, config.next_visible_count, game_over);
    if !changed(&mut last, &text) {
        return Ok(());
    }
    stdout()
        .lock()
        .write_all(format!("\x1b[2J\x1b[H{text}").as_bytes())?;
    stdout().lock().flush()?;
    Ok(())
}
