//! 1 回の頼みの中で、同じ陰関数の曲線を 2 度作らない（`docs/perf/frames.md`）。
//!
//! 曲線を描く段と、交点・端の点・見逃した解を探す段（[`crate::system::flat_points`] など）は、同じ式・同じ範囲・同じ細かさの曲線を、
//! それぞれ自分で作っていた。ここで覚えて使い回す。覚えるのは今の頼みの間だけで、数本だけ。
//!
//! 同じ式かは、命令の列の全部の中身で見分ける。中身を文字にできない命令（点ごとの極限・掃引・式で解けない写像）のある式と、
//! 特殊関数の代理のある式は、いつも作る。時間の守りで途中で止めた曲線は覚えない。

use super::{Domain, Mesh};
use crate::eval::Program;
use std::cell::RefCell;

/// 覚えておく曲線の数
const KEEP: usize = 6;

type Curve = (Mesh, Vec<f32>);

thread_local! {
    /// 頼みの番号と、（鍵, 曲線）の並び
    static KNOWN: RefCell<(u64, Vec<(String, Curve)>)> = const { RefCell::new((0, Vec::new())) };
}

/// `make` の作る曲線。今の頼みの中で同じものを作ってあれば、その写し
pub(super) fn curve(prog: &Program, dom: Domain, n: usize, make: impl FnOnce() -> Curve) -> Curve {
    let Some((request, text)) = crate::timing::request_number().zip(prog.whole_text()) else { return make() };
    let key = crate::timing::digest(&[&text, &dom, &n]);
    let found = KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.0 != request {
            *k = (request, Vec::new());
        }
        k.1.iter().find(|c| c.0 == key).map(|c| c.1.clone())
    });
    if let Some(c) = found {
        return c;
    }
    let cuts = crate::timing::cuts();
    let out = make();
    if crate::timing::cuts() == cuts && !crate::timing::is_paused() {
        KNOWN.with(|k| {
            let known = &mut k.borrow_mut().1;
            if known.len() >= KEEP {
                known.remove(0);
            }
            known.push((key, out.clone()));
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;
    use std::cell::Cell;

    fn program(src: &str) -> Program {
        Program::compile(&parse(src).unwrap(), &["x", "y", "z"]).unwrap()
    }

    #[test]
    fn only_the_same_curve_in_the_same_request() {
        let made = Cell::new(0);
        let dom = Domain { lo: [-2.0; 3], hi: [2.0; 3] };
        let wide = Domain { lo: [-3.0; 3], hi: [2.0; 3] };
        let ask = |src: &str, dom: Domain, n: usize| {
            curve(&program(src), dom, n, || {
                made.set(made.get() + 1);
                (Mesh { positions: vec![made.get() as f32], ..Default::default() }, Vec::new())
            })
            .0
            .positions[0]
        };
        {
            let _request = crate::timing::begin_slice();
            assert_eq!(ask("x^2+y^2-1", dom, 40), 1.0);
            assert_eq!(ask("x^2+y^2-1", dom, 40), 1.0);
            // 定数・範囲・細かさのどれが違っても、別の曲線
            assert_eq!(ask("x^2+y^2-1.0000000000000002", dom, 40), 2.0);
            assert_eq!(ask("x^2+y^2-1", wide, 40), 3.0);
            assert_eq!(ask("x^2+y^2-1", dom, 41), 4.0);
            assert_eq!(ask("x^2+y^2-1", dom, 40), 1.0);
        }
        // 次の頼みと、頼みの外では作り直す
        {
            let _request = crate::timing::begin_slice();
            assert_eq!(ask("x^2+y^2-1", dom, 40), 5.0);
        }
        assert_eq!(ask("x^2+y^2-1", dom, 40), 6.0);
        assert_eq!(ask("x^2+y^2-1", dom, 40), 7.0);
    }
}
