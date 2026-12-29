//! 平面・空間・複素数の集合の ∂・閉包・内部・外部に、点が入るか（#388）。
//!
//! 点 p の上で値が 0 でない比べ $g\lessgtr0$ は、p の近くで真偽が変わらない。値が 0 のものだけを残し、p での勾配から、
//! 近くにある「g の符号の組み合わせ」（[`cells`]）を並べる。勾配が独立なら全部の組み合わせ、平面で 3 本以上が 1 点で交わるなら、
//! 線の上と線の間の扇。位相の演算は、この組み合わせの上の「近くのどれか」「近くの全部」になる（入れ子でも同じ）。
//!
//! 勾配が 0 の点（尖った点・自分と交わる点・$(x^2+y^2-1)^2$ の円）、接している 2 つの線、とびのある式では決めず、理由を言う

use super::{Answer, Judge, Number, Stop};
use crate::eval::Program;
use crate::expand::expand;
use crate::logic::{Lit, Op, Topo, TopoOp};
use crate::parser::{BinOp, Expr, Formula, SetE};

/// 点の近くを見る向きの数（1 つの座標平面ごと）
const AROUND: usize = 16;

/// 点の上で 0 になる式
pub(super) struct Edge {
    pub(super) at: Program,
    /// 長さ 1 の勾配と、元の長さ。角（$|x|+|y|=1$ の頂点）で勾配は決まらないが、すぐ近くに正の所も負の所もあるときは空
    pub(super) grad: Vec<f64>,
    pub(super) size: f64,
}

/// 条件 1 つ: 近くでいつも同じ真偽か、`edges[k]` の符号（`flip` なら逆）で決まる
pub(super) enum Near {
    Fixed(bool),
    Sign { edge: usize, flip: bool, op: Op },
}

fn unsure<T>(why: &str) -> Result<T, Unclear> {
    Err(Unclear::Why(why.into()))
}

pub(super) enum Unclear {
    Why(String),
    Stop(Stop),
}

impl From<Stop> for Unclear {
    fn from(s: Stop) -> Unclear {
        Unclear::Stop(s)
    }
}

impl From<String> for Unclear {
    fn from(e: String) -> Unclear {
        Unclear::Stop(Stop::Fail(e))
    }
}

/// 点のまわりを見る向き（長さ 1）
pub(super) fn around(dims: usize) -> Vec<Vec<f64>> {
    let mut out = Vec::new();
    for a in 0..dims {
        for b in a + 1..dims {
            for k in 0..AROUND {
                // 座標軸・対角線とちょうど重ならない向きも混ぜる
                let t = std::f64::consts::TAU * (k as f64 + if k % 2 == 0 { 0.0 } else { 0.13 }) / AROUND as f64;
                let mut d = vec![0.0; dims];
                (d[a], d[b]) = (t.cos(), t.sin());
                out.push(d);
            }
        }
    }
    out
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// p + h·d での値
fn values(at: &Program, p: &[f64], h: f64, dirs: &[Vec<f64>]) -> Vec<f64> {
    let cols: Vec<Vec<f64>> = (0..p.len()).map(|c| dirs.iter().map(|d| p[c] + h * d[c]).collect()).collect();
    let mut out = vec![0.0; dirs.len()];
    at.eval_batch_real(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    out
}

/// p の近くで、値の符号が `sign` のままか
fn steady(at: &Program, p: &[f64], scale: f64, sign: i32, dirs: &[Vec<f64>]) -> bool {
    let same = |h: f64| values(at, p, h * scale, dirs).iter().all(|v| v.is_finite() && *v * f64::from(sign) > 0.0);
    (4..=9).any(|k| same(10f64.powi(-k)) && same(10f64.powi(-k - 1)))
}

/// p の近くで、値が 1 次式と同じ動きをするときの勾配（どの向きにも確かめる）
pub(super) fn slope(at: &Program, p: &[f64], scale: f64, dirs: &[Vec<f64>]) -> Option<Vec<f64>> {
    let n = p.len();
    let axes: Vec<Vec<f64>> = (0..2 * n).map(|k| (0..n).map(|c| if c == k / 2 { if k % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 }).collect()).collect();
    (3..=6).find_map(|k| {
        let h = 10f64.powi(-k) * scale;
        let v = values(at, p, h, &axes);
        let g: Vec<f64> = v.chunks_exact(2).map(|w| (w[0] - w[1]) / (2.0 * h)).collect();
        let size = dot(&g, &g).sqrt();
        let straight = |h: f64| dirs.iter().zip(values(at, p, h, dirs)).all(|(d, v)| (v / h - dot(&g, d)).abs() <= 0.02 * size);
        (size.is_finite() && size > 0.0 && straight(h) && straight(h * 0.1)).then_some(g)
    })
}

/// 0 になる点 p の、どんなに近くにも正の所と負の所があるか（2 つの大きさで確かめる）。連続な式なら、間に 0 の所もある
pub(super) fn straddles(at: &Program, p: &[f64], scale: f64, dirs: &[Vec<f64>]) -> bool {
    let both = |h: f64| {
        let v = values(at, p, h * scale, dirs);
        // 平らに近い点（$x^3$）の値の丸めを、正負と数えない
        let tiny = 1e-13 * scale;
        v.iter().all(|v| v.is_finite()) && v.iter().any(|v| *v > tiny) && v.iter().any(|v| *v < -tiny) && v.iter().all(|v| v.abs() <= 1e3 * h * scale)
    };
    both(1e-3) && both(1e-4) && both(1e-5)
}

/// 勾配が独立か（長さ 1 のベクトルを直交化した残りの長さで）
fn independent(edges: &[Edge]) -> bool {
    let mut base: Vec<Vec<f64>> = Vec::new();
    edges.iter().all(|e| {
        let mut v = e.grad.clone();
        for b in &base {
            let k = dot(&v, b);
            v.iter_mut().zip(b).for_each(|(x, y)| *x -= k * y);
        }
        let size = dot(&v, &v).sqrt();
        base.push(v.iter().map(|x| x / size).collect());
        size > 1e-4
    })
}

/// p の近く（と p 自身。すべて 0）にある、符号の組み合わせの全部
pub(super) fn cells(edges: &[Edge], dims: usize) -> Result<Vec<Vec<i32>>, Unclear> {
    // 1 つの式だけなら、正の所・負の所・0 の所が近くにあると分かれば足りる
    if edges.len() > 1 && edges.iter().any(|e| e.grad.is_empty()) {
        return unsure("角のある境目と、ほかの境目が、この点で交わっています");
    }
    if let [_] = edges {
        return Ok(vec![vec![-1], vec![0], vec![1]]);
    }
    if edges.len() <= dims && independent(edges) {
        return Ok((0..3usize.pow(edges.len() as u32)).map(|k| (0..edges.len()).map(|j| (k / 3usize.pow(j as u32) % 3) as i32 - 1).collect()).collect());
    }
    if dims != 2 {
        return unsure("いくつもの面が、この点で交わっています");
    }
    // 平面で 3 本以上: 線の向きで切った扇と、線そのもの（どの 2 本も向きが違う。[`merge`]）
    let mut turns: Vec<(f64, usize)> = edges
        .iter()
        .enumerate()
        .flat_map(|(k, e)| {
            let t = e.grad[0].atan2(-e.grad[1]);
            [(t.rem_euclid(std::f64::consts::TAU), k), ((t + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU), k)]
        })
        .collect();
    turns.sort_by(|a, b| a.0.total_cmp(&b.0));
    let signs = |t: f64, on: Option<usize>| -> Vec<i32> {
        edges.iter().enumerate().map(|(k, e)| if on == Some(k) { 0 } else if dot(&e.grad, &[t.cos(), t.sin()]) > 0.0 { 1 } else { -1 }).collect()
    };
    let mut out = vec![vec![0; edges.len()]];
    for (i, (t, k)) in turns.iter().enumerate() {
        let next = turns.get(i + 1).map_or(turns[0].0 + std::f64::consts::TAU, |n| n.0);
        out.push(signs(*t, Some(*k)));
        out.push(signs((t + next) / 2.0, None));
    }
    Ok(out)
}

/// 符号の組み合わせ `s` の所が集合に入るか。位相の演算は、`s` のすぐ近くにある組み合わせ（0 の所だけが変わる）を見る
pub(super) fn inside(t: &Topo<Vec<Vec<Near>>>, s: &[i32], cells: &[Vec<i32>]) -> bool {
    let near = |a: &Topo<Vec<Vec<Near>>>, want: bool| cells.iter().filter(|c| s.iter().zip(*c).all(|(a, b)| *a == 0 || a == b)).any(|c| inside(a, c, cells) == want);
    match t {
        Topo::Leaf(clauses) => clauses.iter().any(|c| {
            c.iter().all(|l| match l {
                Near::Fixed(b) => *b,
                Near::Sign { edge, flip, op } => {
                    let v = if *flip { -s[*edge] } else { s[*edge] };
                    match op {
                        Op::Lt => v < 0,
                        Op::Le => v <= 0,
                        Op::Eq => v == 0,
                        Op::Ne => v != 0,
                    }
                }
            })
        }),
        Topo::Not(a) => !inside(a, s, cells),
        Topo::And(v) => v.iter().all(|a| inside(a, s, cells)),
        Topo::Or(v) => v.iter().any(|a| inside(a, s, cells)),
        Topo::Op(TopoOp::Closure, a) => near(a, true),
        Topo::Op(TopoOp::Interior, a) => !near(a, false),
        Topo::Op(TopoOp::Boundary, a) => near(a, true) && near(a, false),
        Topo::Op(TopoOp::Exterior, a) => !near(a, true),
    }
}

/// 全部のかたまりに、点の上で成り立つ等式があるか（曲線・曲面・点の集まり）
fn thin(t: &Topo<Vec<Vec<Near>>>) -> bool {
    match t {
        Topo::Leaf(cs) => {
            let live = |c: &&Vec<Near>| !c.iter().any(|l| matches!(l, Near::Fixed(false)));
            cs.iter().any(|c| live(&c)) && cs.iter().filter(live).all(|c| c.iter().any(|l| matches!(l, Near::Sign { op: Op::Eq, .. })))
        }
        Topo::Op(_, a) => thin(a),
        Topo::Not(_) => false,
        Topo::And(v) => v.iter().any(thin),
        Topo::Or(v) => v.iter().all(thin),
    }
}

impl Judge<'_> {
    /// 点 p が、位相の演算の入った平面・空間の集合 s に入るか
    #[inline(never)]
    pub(super) fn near(&self, p: &Expr, s: &SetE) -> Result<Answer, Stop> {
        match self.near_or_why(p, s) {
            Ok(a) => Ok(a),
            Err(Unclear::Why(why)) => Ok(Answer::Unsure(why)),
            Err(Unclear::Stop(e)) => Err(e),
        }
    }

    fn near_or_why(&self, p: &Expr, s: &SetE) -> Result<Answer, Unclear> {
        let lookup = crate::expand::set_def;
        let ps = crate::relation::order::flat_points(p);
        let names: Vec<String> = ["x", "y", "z", "w"].iter().take(ps.len()).map(|n| n.to_string()).collect();
        let mut at = Vec::new();
        for e in &ps {
            match self.number(e)?.value.map(crate::eval::as_real) {
                Some(v) if v.is_finite() => at.push(v),
                _ => return Ok(Answer::No),
            }
        }
        let scale = 1.0 + at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let dirs = around(at.len());
        let mut edges: Vec<Edge> = Vec::new();
        let mut stopped: Option<Unclear> = None;
        let tree = crate::logic::topology(&Formula::Set(s.clone()), &names, &lookup)?;
        let tree = tree.try_map(&mut |leaf: &Formula| {
            // 有限個の条件に直せない集合（点の列の像など）は、直せない理由を言う
            let clauses = (self.eliminate)(leaf).and_then(|(leaf, _)| crate::logic::clauses(&leaf, &names, &lookup));
            let clauses = clauses.map_err(|e| {
                stopped = Some(Unclear::Why(e.clone()));
                e
            })?;
            let mut read = |l: &Lit| self.beside(l, &names, &ps, &at, scale, &dirs, &mut edges);
            let mut out = Vec::new();
            for c in &clauses {
                let mut lits = Vec::new();
                for l in c {
                    lits.push(read(l).map_err(|e| {
                        stopped = Some(e);
                        String::new()
                    })?);
                }
                out.push(lits);
            }
            Ok(out)
        });
        let tree = match (tree, stopped) {
            (_, Some(e)) => return Err(e),
            (t, None) => t?,
        };
        if thin(&tree) && matches!(tree, Topo::Op(TopoOp::Boundary | TopoOp::Interior | TopoOp::Exterior, _)) {
            crate::expand::add_note(if at.len() == 2 { "平面の中で決めました（曲線は、平面の中ではすべての点が境界）" } else { "空間の中で決めました（曲面は、空間の中ではすべての点が境界）" });
        }
        let cells = cells(&edges, at.len())?;
        Ok(Answer::of(inside(&tree, &vec![0; edges.len()], &cells)))
    }

    /// 条件 1 つの、点の近くでの様子
    #[allow(clippy::too_many_arguments)]
    fn beside(&self, l: &Lit, names: &[String], ps: &[Expr], at: &[f64], scale: f64, dirs: &[Vec<f64>], edges: &mut Vec<Edge>) -> Result<Near, Unclear> {
        let put = |e: &Expr| e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| ps[k].clone()));
        let (a, b): (Number, Number) = (self.number(&put(&l.l))?, self.number(&put(&l.r))?);
        let sign = match (a.value, b.value) {
            (Some(_), Some(_)) => self.compare(&a, &b),
            _ => None,
        };
        let Some(sign) = sign else { return unsure("条件の式が、この点で値を持ちません") };
        if self.close.get() {
            return unsure(super::CLOSE);
        }
        let diff = Expr::Bin(BinOp::Sub, Box::new(l.l.clone()), Box::new(l.r.clone()));
        let open = expand(&diff, self.params)?;
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let program = Program::compile_with(&open, &vars, self.params)?;
        if sign != 0 {
            if !steady(&program, at, scale, sign, dirs) {
                return unsure("条件の式が、この点のすぐ近くで、とぶか値を失います");
            }
            return Ok(Near::Fixed(match l.op {
                Op::Lt | Op::Le => sign < 0,
                Op::Eq => false,
                Op::Ne => true,
            }));
        }
        let Some(g) = slope(&program, at, scale, dirs) else {
            if straddles(&program, at, scale, dirs) {
                edges.push(Edge { at: program, grad: Vec::new(), size: 0.0 });
                return Ok(Near::Sign { edge: edges.len() - 1, flip: false, op: l.op });
            }
            return unsure("条件の式の傾きが、この点で 0 か、1 つに決まりません（かど・尖った点・交わる点）");
        };
        let size = dot(&g, &g).sqrt();
        let edge = Edge { at: program, grad: g.iter().map(|x| x / size).collect(), size };
        for (k, e) in edges.iter().enumerate() {
            // 角の辺は向きが無い（[`cells`] で断る）
            let c = dot(&e.grad, &edge.grad);
            if c.abs() < 1.0 - 1e-9 {
                continue;
            }
            // 向きの同じ 2 つの線: 同じ式（の定数倍）なら 1 つに。ちがう式なら接しているので決めない
            let h = 0.05 * scale;
            let (u, v) = (values(&e.at, at, h, dirs), values(&edge.at, at, h, dirs));
            if u.iter().zip(&v).all(|(u, v)| (u / e.size - c.signum() * v / edge.size).abs() <= 1e-9 * scale) {
                return Ok(Near::Sign { edge: k, flip: c < 0.0, op: l.op });
            }
            return unsure("2 つの境目が、この点で接しています");
        }
        edges.push(edge);
        Ok(Near::Sign { edge: edges.len() - 1, flip: false, op: l.op })
    }
}
