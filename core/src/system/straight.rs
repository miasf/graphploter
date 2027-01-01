//! 式が全部 1 次（平面）の連立の点（`docs/perf/frames.md`）。
//!
//! $x=a,\ y=b,\ z=c$ のような点の行（軌道の点の並びなど）も、前は 1 つ目の平面のメッシュを作り、その上で 2 つ目の等高線を取って探していた。
//! 点 1 つに 5 ms ほどかかり、点の数だけくり返す。平面 3 枚の交点は 1 つに決まるので、先に解く。

use crate::eval::{OpView, Program};
use crate::parser::BinOp;

/// 命令の値の、1 次式 $ax+by+cz+d$ の係数
type Line = [f64; 4];

/// 式が、四則だけで書いた 1 次式なら、その係数。点の値からは決めない（ほかの所で曲がる式を 1 次と間違えないように）
fn line(prog: &Program) -> Option<Line> {
    if prog.vars().len() != 3 {
        return None;
    }
    let (ops, out) = prog.view();
    let mut at: Vec<Line> = Vec::with_capacity(ops.len());
    let fixed = |l: &Line| (l[..3] == [0.0; 3]).then_some(l[3]);
    for op in &ops {
        let scaled = |l: &Line, k: f64| l.map(|v| v * k);
        at.push(match op {
            OpView::Const(c) if c.im == 0.0 => [0.0, 0.0, 0.0, c.re],
            OpView::Var(k) if *k < 3 => std::array::from_fn(|i| f64::from(u8::from(i == *k))),
            OpView::Neg(a) => scaled(&at[*a], -1.0),
            OpView::Bin(BinOp::Add, a, b) => std::array::from_fn(|i| at[*a][i] + at[*b][i]),
            OpView::Bin(BinOp::Sub, a, b) => std::array::from_fn(|i| at[*a][i] - at[*b][i]),
            OpView::Bin(BinOp::Mul, a, b) => match (fixed(&at[*a]), fixed(&at[*b])) {
                (Some(k), _) => scaled(&at[*b], k),
                (_, Some(k)) => scaled(&at[*a], k),
                _ => return None,
            },
            OpView::Bin(BinOp::Div, a, b) => at[*a].map(|v| v / fixed(&at[*b]).unwrap_or(f64::NAN)),
            _ => return None,
        });
    }
    let l = *at.get(out)?;
    l.iter().all(|v| v.is_finite()).then_some(l)
}

/// 3 枚以上の平面の、ただ 1 つの交点。平面でない式がある・はじめの 3 枚が 1 点で交わらない（平行・同じ直線を通る）なら None
pub(super) fn crossing(progs: &[Program]) -> Option<[f64; 3]> {
    let lines = progs.iter().map(line).collect::<Option<Vec<_>>>()?;
    let [a, b, c, ..] = lines.as_slice() else { return None };
    let size = |l: &Line| (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
    let cross = |p: &Line, q: &Line| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    let (bc, ca, ab) = (cross(b, c), cross(c, a), cross(a, b));
    let det = a[0] * bc[0] + a[1] * bc[1] + a[2] * bc[2];
    // 交わり方が浅い（法線がほぼ同じ平面にある）ときは、今までの道に任せる
    if !(det.abs() > 1e-6 * size(a) * size(b) * size(c)) {
        return None;
    }
    let p: [f64; 3] = std::array::from_fn(|i| -(a[3] * bc[i] + b[3] * ca[i] + c[3] * ab[i]) / det);
    p.iter().all(|v| v.is_finite()).then_some(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Domain;
    use crate::parser::parse;

    fn programs(src: &[&str]) -> Vec<Program> {
        src.iter().map(|s| Program::compile(&parse(s).unwrap(), &["x", "y", "z"]).unwrap()).collect()
    }

    #[test]
    fn one_point_or_nothing() {
        // x = 2, y = −1, z = 0.5
        assert_eq!(crossing(&programs(&["x-2", "y+1", "z-0.5"])), Some([2.0, -1.0, 0.5]));
        // x + y + z = 6, x − y = −1, 2z = 6 → (1, 2, 3)
        let p = crossing(&programs(&["x+y+z-6", "x-y+1", "2z-6"])).unwrap();
        assert!(p.iter().zip([1.0, 2.0, 3.0]).all(|(a, b)| (a - b).abs() < 1e-14), "{p:?}");
        // 平行・同じ直線を通る 3 枚・曲がった式・2 枚
        for src in [&["x-2", "x-3", "z"][..], &["x", "y", "x+y"], &["x^2-1", "y", "z"], &["x y", "y", "z"], &["sin(x)", "y", "z"], &["abs(x)", "y", "z"], &["x", "y"]] {
            assert_eq!(crossing(&programs(src)), None, "{src:?}");
        }
    }

    #[test]
    fn same_points_as_following_the_curve() {
        let dom = Domain { lo: [-4.0; 3], hi: [4.0; 3] };
        // 中・窓の外・4 本目の式と合う・合わない
        for (src, count) in [
            (&["x-2", "y+1", "z-0.5"][..], 1),
            (&["x-5", "y", "z"], 0),
            (&["x+y+z-6", "x-y+1", "z-3"], 1),
            (&["x-1", "y-1", "z-1", "x+y+z-3"], 1),
            (&["x-1", "y-1", "z-1", "x+y+z-2"], 0),
        ] {
            let progs = programs(src);
            let fast = super::super::points_on_curve(&progs, dom, 40, crate::mesh::Refine::Off);
            let slow = super::super::followed_points(&progs, dom, 40, crate::mesh::Refine::Off);
            assert_eq!((fast.len(), slow.len()), (count, count), "{src:?}");
            for (a, b) in fast.iter().zip(&slow) {
                assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12), "{src:?}: {a:?} {b:?}");
            }
        }
    }
}
