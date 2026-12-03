use bevy::prelude::Component;

/// メニューの項目。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    /// 新しいランを始める。
    #[default]
    Start,
    /// アプリを終了する。
    Quit,
}

impl Choice {
    /// 画面に出す順。
    pub const ALL: [Choice; 2] = [Choice::Start, Choice::Quit];
}

/// メニューの選択。選んでいる項目を持つ。先頭は「ラン開始」。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Menu {
    selected: Choice,
}

impl Menu {
    pub fn selected(&self) -> Choice {
        self.selected
    }

    /// 1つ上の項目を選ぶ。先頭の上は末尾。
    pub fn up(self) -> Self {
        self.step(Choice::ALL.len() - 1)
    }

    /// 1つ下の項目を選ぶ。末尾の下は先頭。
    pub fn down(self) -> Self {
        self.step(1)
    }

    fn step(self, offset: usize) -> Self {
        let index = Choice::ALL
            .iter()
            .position(|&choice| choice == self.selected)
            .unwrap_or(0);
        Self {
            selected: Choice::ALL[(index + offset) % Choice::ALL.len()],
        }
    }
}

/// メニューの項目の文字(UI)。どの項目かを持つ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItem(pub Choice);
