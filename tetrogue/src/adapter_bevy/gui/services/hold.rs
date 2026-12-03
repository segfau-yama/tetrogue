use super::GuiServices;
use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::core::services::{BevyHoldService, BevySpawnService};
use crate::adapter_bevy::gui::models::{GuiHold, GuiMino, GuiNext};
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::spawn::SpawnService;

/// Next・操作中のミノ・Hold を、core の配列(`Vec<Mino>`)にまとめる。
fn gather(hold: GuiHold, next: &GuiNext, mino: Option<GuiMino>) -> Vec<Mino> {
    next.0
        .iter()
        .copied()
        .chain(mino.map(|mino| mino.0))
        .chain(hold.0)
        .collect()
}

/// core の配列を、(Hold、Next、操作中のミノ)に分ける。配列の中の順番は保つ。
fn scatter(minos: Vec<Mino>) -> (GuiHold, GuiNext, Option<GuiMino>) {
    let pick = |state: MinoState| {
        minos
            .iter()
            .copied()
            .filter(move |mino| mino.state == state)
    };
    (
        GuiHold(pick(MinoState::Hold).next()),
        GuiNext(pick(MinoState::Next).collect()),
        pick(MinoState::Move).next().map(GuiMino),
    )
}

impl GuiServices {
    /// 操作中のミノをホールドする。戻り値は (Hold、Next、操作中のミノ)。
    /// ホールドできないとき(ホールドしたあと、固定するまで)は、受け取ったものをそのまま返す。
    /// ホールドが空だったときは、Next の先頭を新しい操作中のミノにする。
    pub fn hold(hold: GuiHold, next: GuiNext, mino: GuiMino) -> (GuiHold, GuiNext, GuiMino) {
        let held = BevyHoldService::hold(gather(hold, &next, Some(mino)));
        let (new_hold, ..) = scatter(held.clone());
        if new_hold == hold {
            return (hold, next, mino);
        }
        let (new_hold, new_next, new_mino) = scatter(BevySpawnService::next(held));
        match new_mino {
            Some(new_mino) => (new_hold, new_next, new_mino),
            None => (hold, next, mino),
        }
    }

    /// ホールドのロックを解除する。
    pub fn unlock_hold(hold: GuiHold) -> GuiHold {
        scatter(BevyHoldService::unlock_hold(gather(
            hold,
            &GuiNext::default(),
            None,
        )))
        .0
    }

    /// Next が表示数に満たなければ、1巡分を補う。
    pub fn fill_next(next: GuiNext) -> GuiNext {
        GuiNext(BevySpawnService::fill_next(next.0))
    }

    /// 操作中のミノがなければ、Next の先頭を、新しい操作中のミノにする。戻り値は (Next、操作中のミノ)。
    /// Next が空なら、操作中のミノは `None`。Next は補わない。
    pub fn spawn(next: GuiNext) -> (GuiNext, Option<GuiMino>) {
        let (_, next, mino) = scatter(BevySpawnService::next(next.0));
        (next, mino)
    }
}
