//! ローグライクのテトリス本体。
//! `tetris_core` の trait を実装し直して作る。`classic` には依存しない。
//! `core` は models と services だけを持つ(段階2)。関心事のフォルダ(`mino/`、`board/` など)は、この下に置く。
pub mod core;
