//! 表示範囲の点で調べた包含を、ふつうの表示範囲（−10〜10）の点でも調べる。
//!
//! 集合の条件を式のまま解けないとき、[`super::sets`] は表示範囲の格子の点で調べる。原点から離れた所や、とても狭い・広い範囲を見ていると、
//! 左の集合の点が 1 つも見つからず、同じ文が「確かめられません」になったり、反例を見落としたりした。
//! 反例の点は、どこで見つけても反例なので、見つからなかったときだけ、ふつうの範囲でもう 1 度調べる

const USUAL: [f64; 6] = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];

/// 調べている間だけ、表示範囲を [`USUAL`] にする
struct Seen([f64; 6], (f64, f64));

impl Drop for Seen {
    fn drop(&mut self) {
        crate::expand::set_view_box(self.0);
        crate::expand::set_view_x(self.1 .0, self.1 .1);
    }
}

/// ふつうの表示範囲で `f`。もうその範囲なら None
pub(super) fn again<T>(f: impl FnOnce() -> T) -> Option<T> {
    let now = Seen(crate::expand::view_box(), crate::expand::view_x());
    if now.0 == USUAL {
        return None;
    }
    crate::expand::set_view_box(USUAL);
    crate::expand::set_view_x(USUAL[0], USUAL[1]);
    Some(f())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_view_comes_back() {
        let far = [37.0, 52.0, 1.0, 2.0, 3.0, 4.0];
        crate::expand::set_view_box(far);
        crate::expand::set_view_x(37.0, 52.0);
        assert_eq!(super::again(crate::expand::view_box), Some(super::USUAL));
        assert_eq!((crate::expand::view_box(), crate::expand::view_x()), (far, (37.0, 52.0)));
        crate::expand::set_view_box(super::USUAL);
        assert_eq!(super::again(|| 1), None);
    }
}
