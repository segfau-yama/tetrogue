/// T-Spin の種類。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TSpin {
    #[default]
    None,
    /// T-Spin Mini。
    Mini,
    /// 通常の T-Spin。
    Full,
}
