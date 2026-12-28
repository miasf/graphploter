//! 閉包・内部・境界・外部の入った平面・空間の集合どうしの包含 $\overline A=A$・$\partial A\subseteq A$ を、点ごとの近くの様子（[`super::near`]）で比べる。
//!
//! 両辺の条件に出る式 g を集め、点を 3 通りに取る:
//! - 格子の点で、どの g も 0 でない所。近くで符号が変わらないので、符号の組だけで両辺の真偽が決まる
//! - 格子の点で、ある g が 0 の所。所属の判定（[`super::judge`]。式のまま）で決める
//! - g = 0 の上の点（隣り合う格子の点の間のはさみうち）。0 になる g の勾配から近くの符号の組を並べて決める
//!
//! 反例は、0 になる g が 1 種類の式だけのとき（同じ形の式どうし）だけ信じる。ほとんど重なる 2 つの線を、同じ線と見て偽と言わない

use super::near::{around, cells, inside, slope, straddles, Edge, Near};
use super::Answer;
use crate::eval::{Params, Program};
use crate::expand::expand;
use crate::logic::{Op, Topo};
use crate::parser::{BinOp, Expr, Formula, SetE};

/// 式のまま所属を決める点の数（原点に近い順）
const EXACT: usize = 24;
/// 境目の点の数（全体から等しい間で選ぶ）
const EDGES: usize = 600;

/// 比べた答え
pub(crate) enum Compared {
    /// 左にあって右に無い点。`exact` は、式のまま決めた
    Missing { point: Vec<f64>, exact: bool },
    /// 反例が見つからない。`empty` は、左に入る点が 1 つも無かった
    None { empty: bool },
    Unsure(String),
}

struct Test {
    at: Program,
    l: Expr,
    r: Expr,
}

type Tree = Topo<Vec<Vec<(usize, bool, Op)>>>;

struct Pair {
    tests: Vec<Test>,
    sides: [Tree; 2],
}

impl Pair {
    fn read(x: &SetE, y: &SetE, dim: usize, params: &Params) -> Result<Pair, String> {
        let lookup = crate::expand::set_def;
        let names: Vec<String> = ["x", "y", "z"].iter().take(dim).map(|n| n.to_string()).collect();
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut tests: Vec<Test> = Vec::new();
        let mut side = |s: &SetE| -> Result<Tree, String> {
            crate::logic::topology(&Formula::Set(s.clone()), &names, &lookup)?.try_map(&mut |leaf: &Formula| {
                let mut out = Vec::new();
                for clause in crate::logic::clauses(leaf, &names, &lookup)? {
                    let mut lits = Vec::new();
                    for lit in clause {
                        let place = tests.iter().position(|t| t.l == lit.l && t.r == lit.r).map(|k| (k, false));
                        let place = place.or_else(|| tests.iter().position(|t| t.l == lit.r && t.r == lit.l).map(|k| (k, true)));
                        let (k, flip) = match place {
                            Some(p) => p,
                            None => {
                                let diff = Expr::Bin(BinOp::Sub, Box::new(lit.l.clone()), Box::new(lit.r.clone()));
                                let at = Program::compile_with(&expand(&diff, params)?, &vars, params)?;
                                tests.push(Test { at, l: lit.l, r: lit.r });
                                (tests.len() - 1, false)
                            }
                        };
                        lits.push((k, flip, lit.op));
                    }
                    out.push(lits);
                }
                Ok(out)
            })
        };
        let sides = [side(x)?, side(y)?];
        Ok(Pair { tests, sides })
    }

    fn values(&self, cols: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let views: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let count = cols.first().map_or(0, Vec::len);
        self.tests
            .iter()
            .map(|t| {
                let mut out = vec![0.0; count];
                t.at.eval_batch_real(&views, &mut out);
                out
            })
            .collect()
    }

    /// 値の符号（0 の近くは 0）の組と、0 になる式の辺から、左右に入るか
    fn at(&self, signs: &[i8], edges: &[Edge], place: &[Option<(usize, bool)>], cells: &[Vec<i32>]) -> [bool; 2] {
        let near = |k: usize, flip: bool, op: Op| match place[k] {
            Some((edge, turned)) => Near::Sign { edge, flip: flip != turned, op },
            None => {
                let s = if flip { -signs[k] } else { signs[k] };
                Near::Fixed(match op {
                    Op::Lt | Op::Le => s < 0,
                    Op::Eq => false,
                    Op::Ne => true,
                })
            }
        };
        let zero = vec![0; edges.len()];
        [0, 1].map(|side| {
            let tree = self.sides[side].try_map(&mut |c: &Vec<Vec<(usize, bool, Op)>>| Ok(c.iter().map(|l| l.iter().map(|&(k, f, o)| near(k, f, o)).collect()).collect::<Vec<Vec<Near>>>()));
            tree.is_ok_and(|t| inside(&t, &zero, cells))
        })
    }
}

fn norm(p: &[f64]) -> f64 {
    p.iter().map(|v| v * v).sum()
}

/// x ⊆ y か（反例の点を探す）。`grid` は点ごとの成分の列で、1 つの軸に `n` 個ずつ（最後の成分がいちばん速く動く）
pub(crate) fn compare(x: &SetE, y: &SetE, grid: &[Vec<f64>], n: usize, params: &Params) -> Result<Compared, String> {
    let dim = grid.len();
    let count = grid[0].len();
    let pair = Pair::read(x, y, dim, params)?;
    let point = |i: usize| -> Vec<f64> { grid.iter().map(|c| c[i]).collect() };
    let values = pair.values(grid);
    let sign = |v: f64, scale: f64| -> Option<i8> { if !v.is_finite() { None } else if v.abs() <= 1e-9 * scale { Some(0) } else { Some(v.signum() as i8) } };
    // すぐ近くで符号の変わる点（とびの上）は、格子の点では決めない
    let mut still = vec![true; count];
    let step = 1e-6;
    for k in 0..dim {
        for s in [-step, step] {
            let moved: Vec<Vec<f64>> = grid.iter().enumerate().map(|(j, c)| c.iter().map(|v| v + if j == k { s * (1.0 + v.abs()) } else { 0.0 }).collect()).collect();
            for (a, b) in values.iter().zip(pair.values(&moved)) {
                for i in 0..count {
                    // 値の無い所（√ の外・0 で割る所）は、比べの答えが「偽」のまま変わらないかだけを見る
                    still[i] &= a[i].is_finite() == b[i].is_finite() && (!a[i].is_finite() || a[i].signum() == b[i].signum() || a[i].abs() <= 1e-9);
                }
            }
        }
    }
    let mut known: std::collections::HashMap<Vec<i8>, [bool; 2]> = std::collections::HashMap::new();
    let (mut any, mut open) = (false, None::<String>);
    let mut miss: Option<usize> = None;
    let mut on: Vec<usize> = Vec::new();
    for i in 0..count {
        let scale = 1.0 + grid.iter().fold(0.0f64, |m, c| m.max(c[i].abs()));
        let Some(signs) = values.iter().map(|v| sign(v[i], scale)).collect::<Option<Vec<i8>>>() else {
            on.push(i);
            continue;
        };
        if !still[i] || signs.contains(&0) {
            on.push(i);
            continue;
        }
        let place = vec![None; pair.tests.len()];
        let [a, b] = *known.entry(signs).or_insert_with_key(|s| pair.at(s, &[], &place, &[vec![]]));
        any |= a;
        if a && !b && miss.is_none_or(|m| norm(&point(i)) < norm(&point(m))) {
            miss = Some(i);
        }
    }
    if let Some(i) = miss {
        return Ok(Compared::Missing { point: point(i), exact: true });
    }
    // 式の値がちょうど 0 の格子の点: 式のまま
    on.sort_by(|&i, &j| norm(&point(i)).total_cmp(&norm(&point(j))));
    let eliminate = |_: &Formula| Err("この条件は調べられません".to_string());
    let plain = |f: &Formula| if crate::logic::has_quantifier(f, &crate::expand::set_def) { eliminate(f) } else { Ok((f.clone(), Vec::new())) };
    for &i in on.iter().take(EXACT) {
        let at = Expr::Tuple(point(i).into_iter().map(Expr::Num).collect());
        let ask = |s: &SetE| crate::expand::isolated(|| super::judge(&at, s, params, &plain));
        match (ask(x), ask(y)) {
            (Some(Ok(Answer::Yes)), Some(Ok(Answer::No))) => return Ok(Compared::Missing { point: point(i), exact: true }),
            (Some(Ok(Answer::Yes)), Some(Ok(Answer::Yes))) => any = true,
            (Some(Ok(Answer::No)), _) | (_, Some(Ok(Answer::Yes))) => {}
            (Some(Ok(Answer::Unsure(w))), _) | (_, Some(Ok(Answer::Unsure(w)))) => open = open.or(Some(w)),
            _ => {}
        }
    }
    // 境目の上の点: 隣り合う格子の点で符号の変わる所を、はさみうちで
    let mut edge_points: Vec<Vec<f64>> = on.iter().map(|&i| point(i)).collect();
    let stride: Vec<usize> = (0..dim).map(|k| n.pow((dim - 1 - k) as u32)).collect();
    let mut gaps: Vec<(usize, usize, usize)> = Vec::new();
    for (t, v) in values.iter().enumerate() {
        for k in 0..dim {
            for i in 0..count {
                if (i / stride[k]) % n + 1 < n && v[i] * v[i + stride[k]] < 0.0 {
                    gaps.push((t, k, i));
                }
            }
        }
    }
    let every = gaps.len().div_ceil(EDGES).max(1);
    for &(t, k, i) in gaps.iter().step_by(every) {
        let (mut p, mut q) = (point(i), point(i + stride[k]));
        let value = |p: &[f64]| {
            let mut out = [0.0];
            pair.tests[t].at.eval_batch_real(&p.iter().map(std::slice::from_ref).collect::<Vec<_>>(), &mut out);
            out[0]
        };
        let low = values[t][i];
        for _ in 0..60 {
            let m = 0.5 * (p[k] + q[k]);
            let mut c = p.clone();
            c[k] = m;
            if value(&c) * low > 0.0 { p = c } else { q = c }
        }
        // 0 へ行かずにとぶ所は、境目の上の点が決まらない
        if value(&q).abs() <= 1e-9 * (1.0 + q.iter().fold(0.0f64, |m, v| m.max(v.abs()))) {
            edge_points.push(q);
        } else {
            open = open.or(Some("条件の式がとぶ所があります".into()));
        }
    }
    let dirs = around(dim);
    if on.iter().any(|&i| !still[i] && values.iter().all(|v| v[i].is_finite())) {
        open = open.or(Some("条件の式がとぶか、値を失う所があります".into()));
    }
    let mut found: Option<Vec<f64>> = None;
    for p in edge_points {
        let scale = 1.0 + p.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let cols: Vec<Vec<f64>> = p.iter().map(|&v| vec![v]).collect();
        let vs = pair.values(&cols);
        let Some(signs) = vs.iter().map(|v| sign(v[0], scale)).collect::<Option<Vec<i8>>>() else { continue };
        let mut edges: Vec<Edge> = Vec::new();
        let mut place: Vec<Option<(usize, bool)>> = vec![None; signs.len()];
        let mut good = true;
        // 違う形の式が同じ点で 0 になった: ほとんど重なる 2 本かもしれないので、反例にはしない
        let mut mixed = false;
        for (k, t) in pair.tests.iter().enumerate().filter(|(k, _)| signs[*k] == 0) {
            let grad = match slope(&t.at, &p, scale, &dirs) {
                Some(g) => g,
                None if straddles(&t.at, &p, scale, &dirs) => Vec::new(),
                None => {
                    good = false;
                    break;
                }
            };
            let size = grad.iter().map(|g| g * g).sum::<f64>().sqrt();
            let unit: Vec<f64> = grad.iter().map(|g| g / size).collect();
            if let Some(j) = edges.iter().position(|e| !unit.is_empty() && !e.grad.is_empty() && e.grad.iter().zip(&unit).map(|(a, b)| a * b).sum::<f64>().abs() >= 1.0 - 1e-9) {
                let along = edges[j].grad.iter().zip(&unit).map(|(a, b)| a * b).sum::<f64>();
                place[k] = Some((j, along < 0.0));
                mixed = true;
                continue;
            }
            edges.push(Edge { at: t.at.clone(), grad: unit, size });
            place[k] = Some((edges.len() - 1, false));
        }
        let Some(cells) = good.then(|| cells(&edges, dim).ok()).flatten() else {
            open = open.or(Some("境目に、尖った点・いくつもの線の交わる点があります".into()));
            continue;
        };
        let [a, b] = pair.at(&signs, &edges, &place, &cells);
        any |= a;
        if a && !b {
            if mixed {
                open = open.or(Some("2 つの境目がとても近く、同じ線かどうかを決められません".into()));
            } else if found.as_ref().is_none_or(|f| norm(&p) < norm(f)) {
                found = Some(p);
            }
        }
    }
    Ok(match (found, open) {
        (Some(point), _) => Compared::Missing { point, exact: false },
        (None, Some(why)) => Compared::Unsure(why),
        (None, None) => Compared::None { empty: !any },
    })
}
