use std::ops::Add;

/// 自前の小さな複素数。盤面のセルと、ミノのセルを表す。
/// 盤面のセルは実数(`im` が 0)、ミノのセルは実部のない虚数(`re` が 0)で表す。
/// 0 は空きで、0 以外の値は、ミノの種類(`MinoKind::id`)などを表す。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Complex {
    pub re: i32,
    pub im: i32,
}

impl Complex {
    pub const ZERO: Complex = Complex { re: 0, im: 0 };

    /// 実数。盤面のセル。
    pub const fn real(re: i32) -> Self {
        Self { re, im: 0 }
    }

    /// 実部のない虚数。ミノのセル。
    pub const fn imaginary(im: i32) -> Self {
        Self { re: 0, im }
    }

    /// 実部と虚部がともに 0 でない(実数のセルと虚数のセルが重なっている)か。
    pub const fn is_overlapped(self) -> bool {
        self.re != 0 && self.im != 0
    }
}

impl Add for Complex {
    type Output = Complex;

    fn add(self, other: Complex) -> Complex {
        Complex {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }
}
