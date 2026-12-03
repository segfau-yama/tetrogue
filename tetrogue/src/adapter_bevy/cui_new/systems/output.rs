use crate::adapter_bevy::cui_new::config::BoardConfig;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiGameOver, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_new::services::CuiServices;
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::placement::PlacementService;
use bevy::prelude::*;
use std::io::{Write, stdout};

/// 画面に表示する文字列を作る。画面のクリアに使う制御文字は含めない。
/// 操作中のミノは盤面の複製に重ねて表示し、`board` は変更しない。
pub(in crate::adapter_bevy::cui_new) fn screen(
    board: &CuiBoard,
    mino: &CuiMino,
    next: &CuiNext,
    hold: &CuiHold,
    next_visible_count: usize,
    game_over: bool,
) -> String {
    let frame = format!("+{}+", "-".repeat(board.width() * 2 + 1));
    // 固定できるように、ロックダウンを確定させたミノを重ねる。
    let rows = CuiServices::lock(&CuiMino::lock_down(*mino), board.clone())
        .unwrap_or_else(|| board.clone())
        .to_string()
        .lines()
        .map(|line| format!("| {line} |\n"))
        .collect::<String>();
    let notice = if game_over { "GAME OVER\n" } else { "" };
    format!(
        "Hold: {hold}\nNext: {}\n{frame}\n{rows}{frame}\n{notice}",
        next.preview(next_visible_count)
    )
}

/// `text` が、前に出力した画面 `last` と違うときだけ、`last` を `text` に更新して真を返す。
/// 接地中は、ロックダウンのタイマーで `CuiMino` が毎フレーム変わるが、画面は変わらないので、出力し直さない。
pub(in crate::adapter_bevy::cui_new) fn changed(last: &mut Option<String>, text: &str) -> bool {
    if last.as_deref() == Some(text) {
        return false;
    }
    *last = Some(text.to_owned());
    true
}

/// 表示する内容が変わったときだけ、ターミナルに画面を出力する。
pub fn output_system(
    mut last: Local<Option<String>>,
    config: Res<BoardConfig>,
    game: Single<
        (&CuiBoard, &CuiMino, &CuiNext, &CuiHold, Has<CuiGameOver>),
        Or<(
            Changed<CuiBoard>,
            Changed<CuiMino>,
            Changed<CuiNext>,
            Changed<CuiHold>,
            Added<CuiGameOver>,
        )>,
    >,
) -> Result {
    let (board, mino, next, hold, game_over) = *game;
    let text = screen(
        board,
        mino,
        next,
        hold,
        config.next_visible_count,
        game_over,
    );
    if !changed(&mut last, &text) {
        return Ok(());
    }
    stdout()
        .lock()
        .write_all(format!("\x1b[2J\x1b[H{text}").as_bytes())?;
    stdout().lock().flush()?;
    Ok(())
}
