/// 盤面固有の動き。各エンジンが自前の Board struct に実装する。
/// `self` だけを受け取り、変更後の `Self` を返す。
pub trait BoardService: Sized {
    /// 揃った行を消して詰める。
    fn clear_lines(self) -> Self;
}
