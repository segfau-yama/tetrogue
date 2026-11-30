use super::mino::MinoKind;

/// 次に出てくるミノの待ち行列。先頭が次に出る。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Next(pub Vec<MinoKind>);
