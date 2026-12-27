//! 絶対値・max・min の場合分けで、等式が恒等的に成り立つ所（面積・体積のある解）と、残りの線・面。
//!
//! $\max(\lvert x\rvert,\lvert y\rvert)=\max(\lvert x\rvert,1)$ は、$\lvert x\rvert\ge1,\ \lvert y\rvert\le\lvert x\rvert$ の全体と、$\lvert x\rvert<1$ の線（面）$\lvert y\rvert=1$。
//! 符号の変わる所を探す道では、値が 0 のままの所は見えず、縁の半端な所だけが出る。
//! 折れ目のある関数を内側から 1 つずつ「$u\ge0$ なら $u$、$u\le0$ なら $-u$」に分け、場合ごとに、折れ目の無い式と、条件の式の組にする。
//! 場合の数の上限は無く、格子の点が 1 つも入らない場合を捨てる（場合の数は、多くても点の数まで）。

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::mesh::{self, Domain, Mesh, Refine};
use crate::parser::{BinOp, Expr};
use crate::system::values_of;

type P3 = [f64; 3];

/// 0 とみなす値（1 の大きさの項の丸めの誤差より少し大きく）
const ZERO: f64 = 1e-12;

/// 場合 1 つ: 折れ目の無い式 F と、条件 G_k ≤ 0
pub(crate) struct Piece {
    pub prog: Program,
    pub cuts: Vec<Program>,
    /// どこでも F = 0
    pub zero: bool,
}

fn sub(a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
}

pub(crate) fn has_crease(e: &Expr) -> bool {
    match e {
        Expr::Neg(a) => has_crease(a),
        Expr::Bin(_, a, b) => has_crease(a) || has_crease(b),
        Expr::Call(Func::Abs | Func::Max | Func::Min, _) => true,
        Expr::Call(_, args) => args.iter().any(has_crease),
        _ => false,
    }
}

/// いちばん内側の折れ目（引数に折れ目の無いもの）
fn innermost(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Neg(a) => innermost(a),
        Expr::Bin(_, a, b) => innermost(a).or_else(|| innermost(b)),
        Expr::Call(f, args) => args.iter().find_map(innermost).or_else(|| matches!(f, Func::Abs | Func::Max | Func::Min).then_some(e)),
        _ => None,
    }
}

/// `e` の中の `from` を全部 `to` に
fn replace(e: &Expr, from: &Expr, to: &Expr) -> Expr {
    if e == from {
        return to.clone();
    }
    match e {
        Expr::Neg(a) => Expr::Neg(Box::new(replace(a, from, to))),
        Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(replace(a, from, to)), Box::new(replace(b, from, to))),
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(|a| replace(a, from, to)).collect()),
        e => e.clone(),
    }
}

/// 折れ目 1 つの場合分け: (代わりの式, 条件 ≤ 0 の式の組)
fn cases(node: &Expr) -> Vec<(Expr, Vec<Expr>)> {
    let Expr::Call(f, args) = node else { return Vec::new() };
    match f {
        Func::Abs if args.len() == 1 => {
            let u = &args[0];
            let minus = Expr::Neg(Box::new(u.clone()));
            vec![(u.clone(), vec![minus.clone()]), (minus, vec![u.clone()])]
        }
        Func::Max | Func::Min => (0..args.len())
            .map(|k| {
                let others = args.iter().enumerate().filter(|(j, a)| *j != k && **a != args[k]);
                (args[k].clone(), others.map(|(_, a)| if *f == Func::Max { sub(a, &args[k]) } else { sub(&args[k], a) }).collect())
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// 等式の両辺を、表示範囲に現れる場合に分ける。恒等的に成り立つ場合が無ければ None。`pts` は調べる点（格子の線に乗らないもの）
pub(crate) fn split(sides: &[Expr; 2], vars: &[&str], params: &Params, pts: &[P3]) -> Option<Vec<Piece>> {
    let whole = sub(&sides[0], &sides[1]);
    if !has_crease(&whole) {
        return None;
    }
    let compile = |e: &Expr| Program::compile_with(e, vars, params).ok();
    let mut out = Vec::new();
    let mut todo: Vec<(Expr, Vec<Expr>, Vec<P3>)> = vec![(whole, Vec::new(), pts.to_vec())];
    while let Some((f, conds, inside)) = todo.pop() {
        let Some(node) = innermost(&f).cloned() else {
            let prog = compile(&f)?;
            // 場合の外の点でも 0（なめらかな式なので、どこでも 0）
            let mut values = values_of(&prog);
            let here = values(&inside);
            let zero = here.iter().all(|v| v.abs() <= ZERO) && values(pts).iter().all(|v| !v.is_finite() || v.abs() <= ZERO * 100.0);
            drop(values);
            out.push(Piece { prog, cuts: conds.iter().map(compile).collect::<Option<_>>()?, zero });
            continue;
        };
        let options = cases(&node);
        if options.is_empty() {
            return None;
        }
        for (to, more) in options {
            let mut left = inside.clone();
            for c in &more {
                let g = compile(c)?;
                let v = values_of(&g)(&left);
                let mut v = v.iter();
                left.retain(|_| v.next().is_some_and(|v| *v <= 0.0));
            }
            if left.is_empty() {
                continue;
            }
            let conds: Vec<Expr> = conds.iter().cloned().chain(more.into_iter().filter(|c| !matches!(c, Expr::Num(_)))).collect();
            todo.push((replace(&f, &node, &to), conds, left));
        }
    }
    out.iter().any(|p| p.zero).then_some(out)
}

/// 点 `p` から向き `d` へ両側に `e` だけ離れた所で、それぞれ F = 0 か（面積・体積のある解の縁か、その中）。
/// `e` は格子の 1 マスの 1/20〜1/10（曲がった縁では、折れ線・三角形の真ん中が縁から少し離れている）
fn beside(prog: &Program, at: &[(P3, P3)], e: f64) -> Vec<[bool; 2]> {
    let pts: Vec<P3> = at.iter().flat_map(|(p, d)| [e, -e].map(|s| [0, 1, 2].map(|c| p[c] + s * d[c]))).collect();
    values_of(prog)(&pts).chunks_exact(2).map(|v| [v[0].abs() <= ZERO, v[1].abs() <= ZERO]).collect()
}

/// 2D: 塗る範囲と、残りの曲線。`n` は塗りの格子
pub(crate) fn flat(pieces: &[Piece], whole: &Program, dom: Domain, n: usize) -> (Mesh, Vec<f32>) {
    let fills = pieces.iter().filter(|p| p.zero).map(|p| mesh::Field::region_strict(&p.cuts, &vec![false; p.cuts.len()]).cap(dom, 2, 0.0, true, n)).collect();
    let size = (dom.hi[0] - dom.lo[0]).min(dom.hi[1] - dom.lo[1]);
    let mut lines: Vec<f32> = Vec::new();
    for p in pieces.iter().filter(|p| !p.zero) {
        let mut line = mesh::implicit_curve_2d(&p.prog, dom, 2 * n).positions;
        for g in &p.cuts {
            crate::system::clip_segments(&mut line, &mut values_of(g), 40);
        }
        for run in crate::system::segments(&line) {
            let (a, b) = (crate::origin::abs3(&run[..3]), crate::origin::abs3(&run[3..6]));
            let (d, len) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]));
            // 長さの無い点は、どの向きにも 0 でない所があるかを見る
            let way = if len > 0.0 { [-d[1] / len, d[0] / len, 0.0] } else { [0.6, 0.8, 0.0] };
            let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.0];
            if beside(whole, &[(mid, way)], 0.05 * size / (2 * n) as f64)[0] == [false, false] {
                lines.extend_from_slice(&run);
            }
        }
    }
    (mesh::merge(fills, false), lines)
}

/// 3D: 中身のある解の縁の面・残りの面と、中身の範囲ごとの条件（切り口・箱の端のふたに使う）
pub(crate) fn solid(pieces: &[Piece], whole: &Program, dom: Domain, n: usize, refine: Refine) -> (Mesh, Vec<Vec<Program>>) {
    let size = (0..3).map(|c| dom.hi[c] - dom.lo[c]).fold(f64::INFINITY, f64::min);
    // 三角形のうち、重心の両側の様子が `keep` を満たすもの
    let filter = |m: &mut Mesh, keep: &dyn Fn([bool; 2]) -> bool| {
        let at = |k: u32| crate::origin::abs3(&m.positions[3 * k as usize..3 * k as usize + 3]);
        let sides: Vec<(P3, P3)> = m
            .indices
            .chunks_exact(3)
            .map(|t| {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
                let w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let len = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt().max(1e-300);
                ([0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0), w.map(|x| x / len))
            })
            .collect();
        let found = beside(whole, &sides, 0.1 * size / n.max(2) as f64);
        let mut found = found.iter();
        m.indices = m.indices.chunks_exact(3).filter(|_| found.next().is_some_and(|b| keep(*b))).flatten().copied().collect();
        m.lod_mesh = None;
        m.lod.clear();
    };
    let mut parts = Vec::new();
    for p in pieces {
        let planes = p.cuts.iter().map(mesh::affine_of).collect::<Option<Vec<_>>>();
        let mut m = if p.zero {
            match planes {
                Some(planes) => mesh::convex_faces(&planes, dom),
                None => crate::system::region_faces(&p.cuts, &[], dom, n, n, Refine::Light, false),
            }
        } else if p.prog.is_constant() {
            continue;
        } else {
            let mut m = mesh::implicit_solid_opt(&p.prog, dom, n, &[], 0, refine);
            m.lod_mesh = None;
            m.lod.clear();
            for g in &p.cuts {
                crate::system::trim_mesh(&mut m, &mut values_of(g), 12);
            }
            m
        };
        if p.zero {
            // 場合どうしの継ぎ目（両側とも解）は、縁ではない
            filter(&mut m, &|b| b != [true, true]);
        } else {
            // 中身のある解の縁は、もう描いた
            filter(&mut m, &|b| b == [false, false]);
        }
        if !m.indices.is_empty() {
            parts.push(m);
        }
    }
    (mesh::merge(parts, false), pieces.iter().filter(|p| p.zero).map(|p| p.cuts.clone()).collect())
}

/// `pts` のうち、式の値が、点とそのすぐまわりの全部で 0 になる点（[`split`] を呼ぶ前の、軽い確かめ）
pub(crate) fn flat_points(prog: &Program, pts: &[P3], e: f64) -> Vec<P3> {
    let mut values = values_of(prog);
    let v = values(pts);
    let zero: Vec<P3> = pts.iter().zip(v).filter(|(_, v)| v.abs() <= ZERO).map(|(p, _)| *p).collect();
    let near: Vec<P3> = zero.iter().flat_map(|p| (0..6).map(move |k| { let mut q = *p; q[k / 2] += if k % 2 == 0 { e } else { -e }; q })).collect();
    let near = values(&near);
    zero.into_iter().zip(near.chunks_exact(6)).filter(|(_, v)| v.iter().all(|v| v.abs() <= ZERO)).map(|(p, _)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOM: Domain = Domain { lo: [-5.0; 3], hi: [5.0; 3] };

    fn points(dims: usize) -> Vec<P3> {
        let n: usize = if dims == 2 { 41 } else { 17 };
        let at = |k: usize, s: f64| -5.0 + 10.0 * (k as f64 + s) / n as f64;
        (0..n.pow(dims as u32)).map(|k| [at(k % n, 0.37), at(k / n % n, 0.61), if dims == 2 { 0.0 } else { at(k / (n * n), 0.29) }]).collect()
    }

    fn area(m: &Mesh) -> f64 {
        let at = |k: u32| crate::origin::abs3(&m.positions[3 * k as usize..3 * k as usize + 3]);
        m.indices.chunks_exact(3).map(|t| {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
            0.5 * ((u[1] * v[2] - u[2] * v[1]).powi(2) + (u[2] * v[0] - u[0] * v[2]).powi(2) + (u[0] * v[1] - u[1] * v[0]).powi(2)).sqrt()
        }).sum()
    }

    fn both(l: &str, r: &str) -> [Expr; 2] {
        [crate::parser::parse(l).unwrap(), crate::parser::parse(r).unwrap()]
    }

    fn plane(l: &str, r: &str) -> Option<(f64, f64)> {
        let s = both(l, r);
        let pieces = split(&s, &["x", "y", "z"], &Params::new(), &points(2))?;
        let whole = Program::compile(&sub(&s[0], &s[1]), &["x", "y", "z"]).unwrap();
        let (m, line) = flat(&pieces, &whole, DOM, 160);
        Some((area(&m), crate::system::curve_length(&line)))
    }

    #[test]
    fn areas_and_lines_in_the_plane() {
        let near = |got: Option<(f64, f64)>, a: f64, l: f64| {
            let (p, q) = got.expect("面積のある解");
            assert!((p - a).abs() < 0.01 * a && (q - l).abs() < 0.01 * l.max(0.1), "面積 {p}（正しくは {a}）・長さ {q}（正しくは {l}）");
        };
        near(plane("max(abs(x),abs(y))", "max(abs(x),1)"), 48.0, 4.0);
        near(plane("min(x,y)", "min(x,1)"), 42.0, 4.0);
        near(plane("max(x,y)", "max(x,-y)"), 25.0, 5.0);
        near(plane("max(x,y)", "max(y,2)"), 25.5, 7.0);
        near(plane("abs(x)+abs(y)", "abs(x+y)"), 50.0, 0.0);
        near(plane("abs(abs(x)-1)", "1-abs(x)"), 20.0, 0.0);
        // 斜めの縁: x + y ≥ 0 の半分と、x + y < 0 の残り −(x + y)(x − y + 1) = 0 の半直線（(−1/2, 1/2) から (−5, −4) まで）
        near(plane("abs(x+y)+max(0,-x-y)(x-y-1)", "x+y"), 50.0, 4.5 * 2f64.sqrt());
        assert!(plane("max(x,y)", "1").is_none());
        assert!(plane("abs(x)", "abs(y)").is_none());
    }

    #[test]
    fn volumes_and_faces_in_space() {
        let s = both("max(abs(x),abs(y))", "max(abs(x),1)");
        let pieces = split(&s, &["x", "y", "z"], &Params::new(), &points(3)).unwrap();
        let whole = Program::compile(&sub(&s[0], &s[1]), &["x", "y", "z"]).unwrap();
        let (m, cuts) = solid(&pieces, &whole, DOM, 60, Refine::Light);
        assert!(!cuts.is_empty());
        // 縁: x = ±1（|y| ≤ 1）が 2 枚で 2·2·10、y = ±x（1 ≤ |x| ≤ 5）が 4 枚で 4·4√2·10、残りの面 y = ±1（|x| ≤ 1）が 2·2·10
        let want = 40.0 + 160.0 * 2f64.sqrt() + 40.0;
        assert!((area(&m) - want).abs() < 0.02 * want, "{} {want}", area(&m));
    }
}
