//! 集合の境界の上の積分（文書 11 の BD5）: 平面の領域 D の境界 ∂D・立体 V の境界 ∂V の上の点・重み・向き。
//!
//! 1. 集合 V を囲む箱を、格子の上の所属で探す（限りなく続けば誤り。内部の点が無ければ「内部が無い」）
//! 2. 原子 g_k ごとに、角のある式（abs・max・min）をなめらかな枝に分け（[`branches`]）、枝ごとに零点の線・面 {g = 0} の
//!    粗い標本を取る（`implicit::sample`）
//! 3. 標本の点での、ほかの原子の符号の組ごとに「部分」にする。部分 = 等式 g = 0 + 不等式 σ_j g_j ≥ 0（と枝の条件）。
//!    点と重みは `implicit::nodes`（媒介変数を作らない求積）。1 つの変数だけの不等式は、二分法で詰めた端を `known` に渡す
//! 4. 部分の点で型（BD1 の 3 つ組）を調べ、含む縁・含まない縁なら入れる。V が {g < 0} の側なら符号 +1（`implicit` の枠の
//!    向きのまま）、{g > 0} の側なら −1。切れ目・薄い部分・境界でない部分は入れない。部分の中で型が割れたら、点ごとの型で足す
//!
//! 向き（2.8）: 平面の領域は V を左に見る向き（外側は反時計回り、穴は時計回り）、立体は外向きの法線。
//! **等式の書き方・解いた座標の向きには依らない**（点ごとに、どちら側が V かを型で調べて決める）。
//! 同じ線・面を共有する 2 つの原子（x² + y² ≤ 1 と 2x² + 2y² ≤ 2 の和集合）は、番号の小さい原子の部分にだけ入れる

use super::{Cand, EdgeKind, SetScene};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::implicit::{self, Manifold, Node};
use crate::mesh::Domain;
use crate::parser::{BinOp, Expr};

/// 角のある式を分けた枝の数の上限（超えたら分けない）
const MAX_BRANCHES: usize = 64;
/// 零点の線・面の標本の、射影ごとの種の数（曲線は n 個、曲面は n × n 個）
const SAMPLE_2D: usize = 128;
const SAMPLE_3D: usize = 40;
/// 型を調べるずらす幅 δ（箱の対角線に掛ける）
const SHIFT: f64 = 1e-5;
/// 部分の型が「そろっている」とみなす、多数の型の重みの割合（残りは角のすぐ近くの点の読み違い）
const MAJORITY: f64 = 0.99;
/// 集合を囲む箱を探す格子の分割数（2D・3D）
const GRID: [usize; 2] = [128, 32];

/// 境界の部分 1 つ（原子 `atom` の零点の線・面の、ほかの原子の符号の組 1 つ分）
#[derive(Debug, Clone)]
pub struct Piece {
    pub atom: usize,
    /// 積分の点（重みは弧長・面積。枠は `implicit` の向き: {g < 0} を左に見る接線・{g < 0} から外へ向かう法線）
    pub nodes: Vec<Node>,
    /// 点ごとの向きの符号（V が {g < 0} の側なら +1、{g > 0} の側なら −1、境界でない点は 0）
    pub signs: Vec<f64>,
    /// 部分の型（点の重みの多数決。含む縁か含まない縁）
    pub kind: EdgeKind,
    /// 部分の中で型が割れた（点ごとの型で足した。値は近似）
    pub mixed: bool,
}

/// 境界の部分の全部
#[derive(Debug, Clone)]
pub struct BoundaryParts {
    /// 座標の数（2 か 3）
    pub dims: usize,
    pub pieces: Vec<Piece>,
    /// 薄い部分（内部の無い線・面）を見つけて、入れなかった
    pub thin: bool,
    /// 切れ目（V から抜いた線・面）を見つけて、入れなかった
    pub crack: bool,
    /// 集合の内部（面積・体積のある所）が見つからない（空か、内部の無い線・面だけ）。部分は空
    pub no_interior: bool,
    /// 集合を囲む箱
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    /// 式が使ったパラメータ（値が変わったら計算し直す）
    pub used: Vec<String>,
    /// 集合の面積・体積（自己検査の相手。塗る所の式を、領域の求積で。求められなければ None）
    pub measure: Option<f64>,
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 点の枠から、{g > 0} の側へ向く単位法線（2D は接線を時計回りに 90° 回したもの、3D は e₁ × e₂）
pub fn normal_of(dims: usize, frame: &[[f64; 3]; 2]) -> [f64; 3] {
    if dims == 2 {
        [frame[0][1], -frame[0][0], 0.0]
    } else {
        cross(frame[0], frame[1])
    }
}

impl BoundaryParts {
    /// 連結成分（点が近くでつながっているもの）ごとの、符号付きの面積 ½∮(x dy − y dx)（2D）・体積 ⅓∯ u · n dS（3D）。
    /// 正なら外側の境界（反時計回り・外向き）、負なら穴・空洞の境界。説明の文（「境界は 2 本の曲線」）に使う。
    /// 升（箱の幅の 1/20）でつなぐので、升より近い 2 本の曲線は 1 本に数える
    pub fn components(&self) -> Vec<f64> {
        use std::collections::HashMap;
        let n = self.dims;
        let span = (0..n).map(|a| self.hi[a] - self.lo[a]).fold(0.0f64, f64::max);
        if !(span > 0.0) {
            return Vec::new();
        }
        let h = span / 20.0;
        let key = |u: [f64; 3]| -> [i64; 3] { std::array::from_fn(|a| if a < n { ((u[a] - self.lo[a]) / h).floor() as i64 } else { 0 }) };
        let mut cells: HashMap<[i64; 3], usize> = HashMap::new();
        for p in &self.pieces {
            for (nd, s) in p.nodes.iter().zip(&p.signs) {
                if *s != 0.0 {
                    let len = cells.len();
                    cells.entry(key(nd.u)).or_insert(len);
                }
            }
        }
        let mut parent: Vec<usize> = (0..cells.len()).collect();
        fn find(p: &mut [usize], mut i: usize) -> usize {
            while p[i] != i {
                p[i] = p[p[i]];
                i = p[i];
            }
            i
        }
        let r = if n == 3 { 1 } else { 0 };
        for (c, &i) in &cells {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -r..=r {
                        if let Some(&j) = cells.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                            let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                            if a != b {
                                parent[a] = b;
                            }
                        }
                    }
                }
            }
        }
        let mut sums: HashMap<usize, f64> = HashMap::new();
        for p in &self.pieces {
            for (nd, s) in p.nodes.iter().zip(&p.signs) {
                if *s == 0.0 {
                    continue;
                }
                let Some(&i) = cells.get(&key(nd.u)) else { continue };
                let root = find(&mut parent, i);
                let v = if n == 2 {
                    let t = nd.frame[0];
                    0.5 * (nd.u[0] * t[1] - nd.u[1] * t[0])
                } else {
                    dot(nd.u, normal_of(3, &nd.frame)) / 3.0
                };
                *sums.entry(root).or_insert(0.0) += s * nd.w * v;
            }
        }
        let mut out: Vec<f64> = sums.into_values().collect();
        out.sort_by(|a, b| b.total_cmp(a));
        out
    }
}

/// 角のある式（abs・max・min）を、なめらかな枝に分ける。(枝の式, 枝の条件 c ≥ 0 の並び)。
/// `abs(u)` は u ≥ 0 の枝 u と −u ≥ 0 の枝 −u、`max(a, b)` は a − b ≥ 0 の枝 a と b − a ≥ 0 の枝 b（min は逆）。
/// 枝が [`MAX_BRANCHES`] を超えれば None
pub fn branches(e: &Expr) -> Option<Vec<(Expr, Vec<Expr>)>> {
    fn sub(a: &Expr, b: &Expr) -> Expr {
        Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
    }
    /// 子の枝の組み合わせ（積）
    fn product(parts: Vec<Vec<(Expr, Vec<Expr>)>>) -> Option<Vec<(Vec<Expr>, Vec<Expr>)>> {
        let mut acc: Vec<(Vec<Expr>, Vec<Expr>)> = vec![(Vec::new(), Vec::new())];
        for part in parts {
            let mut next = Vec::with_capacity(acc.len() * part.len());
            for (es, cs) in &acc {
                for (e, c) in &part {
                    let mut es2 = es.clone();
                    es2.push(e.clone());
                    let mut cs2 = cs.clone();
                    cs2.extend(c.iter().cloned());
                    next.push((es2, cs2));
                }
            }
            if next.len() > MAX_BRANCHES {
                return None;
            }
            acc = next;
        }
        Some(acc)
    }
    let kids = |args: &[Expr]| -> Option<Vec<(Vec<Expr>, Vec<Expr>)>> { product(args.iter().map(branches).collect::<Option<Vec<_>>>()?) };
    let out: Vec<(Expr, Vec<Expr>)> = match e {
        Expr::Neg(a) => branches(a)?.into_iter().map(|(x, c)| (Expr::Neg(Box::new(x)), c)).collect(),
        Expr::Bin(op, a, b) => kids(&[(**a).clone(), (**b).clone()])?
            .into_iter()
            .map(|(mut es, c)| {
                let r = es.pop().unwrap_or(Expr::Num(0.0));
                let l = es.pop().unwrap_or(Expr::Num(0.0));
                (Expr::Bin(*op, Box::new(l), Box::new(r)), c)
            })
            .collect(),
        Expr::Call(Func::Abs, args) if args.len() == 1 => {
            let mut v = Vec::new();
            for (u, c) in branches(&args[0])? {
                let mut cp = c.clone();
                cp.push(u.clone());
                v.push((u.clone(), cp));
                let neg = Expr::Neg(Box::new(u));
                let mut cn = c;
                cn.push(neg.clone());
                v.push((neg, cn));
            }
            v
        }
        Expr::Call(f @ (Func::Max | Func::Min), args) if args.len() == 2 => {
            let mut v = Vec::new();
            for (es, c) in kids(args)? {
                let (a, b) = (&es[0], &es[1]);
                // max: a を選ぶのは a ≥ b、min: a を選ぶのは a ≤ b
                let (first, second) = if *f == Func::Max { (sub(a, b), sub(b, a)) } else { (sub(b, a), sub(a, b)) };
                let mut ca = c.clone();
                ca.push(first);
                v.push((a.clone(), ca));
                let mut cb = c;
                cb.push(second);
                v.push((b.clone(), cb));
            }
            v
        }
        Expr::Call(f, args) => kids(args)?.into_iter().map(|(es, c)| (Expr::Call(*f, es), c)).collect(),
        _ => vec![(e.clone(), Vec::new())],
    };
    (out.len() <= MAX_BRANCHES).then_some(out)
}

/// 集合 V を囲む箱。端の書かれていない向きを原点のまわりから 2 倍ずつ広げ、V が箱の端に触れなくなったら、V の点の範囲まで縮める。
/// 格子の点が 1 つも V に入らなければ None（空か、内部の無い線・面だけ）。どこまで広げても端に触れるなら誤り
fn extent(scene: &SetScene) -> Result<Option<([f64; 3], [f64; 3])>, String> {
    let n = scene.dims;
    let g = GRID[n - 2];
    let grid = |lo: [f64; 3], hi: [f64; 3]| -> Option<[(usize, usize); 3]> {
        let total = (g + 1).pow(n as u32);
        let pts: Vec<[f64; 3]> = (0..total)
            .map(|idx| {
                let mut r = idx;
                let mut p = [0.0; 3];
                for (a, x) in p.iter_mut().enumerate().take(n) {
                    *x = lo[a] + (hi[a] - lo[a]) * (r % (g + 1)) as f64 / g as f64;
                    r /= g + 1;
                }
                p
            })
            .collect();
        let inside = scene.member(&pts);
        let mut ext: Option<[(usize, usize); 3]> = None;
        for (idx, _) in inside.iter().enumerate().filter(|(_, b)| **b) {
            let e = ext.get_or_insert([(usize::MAX, 0); 3]);
            let mut r = idx;
            for item in e.iter_mut().take(n) {
                let j = r % (g + 1);
                *item = (item.0.min(j), item.1.max(j));
                r /= g + 1;
            }
        }
        ext
    };
    let mut seen = false;
    for k in -3..=20 {
        let s = 2f64.powi(k);
        let mut lo = [0.0; 3];
        let mut hi = [0.0; 3];
        for a in 0..n {
            lo[a] = -s;
            hi[a] = s;
        }
        let Some(mut ext) = grid(lo, hi) else { continue };
        seen = true;
        if (0..n).any(|a| ext[a].0 == 0 || ext[a].1 == g) {
            continue;
        }
        // V の点の範囲の 3 マス外まで縮める（格子が細い所を外すので余裕を持たせる）。あまり縮まなくなったら終わり
        for _ in 0..60 {
            let mut shrunk = false;
            let (l0, h0) = (lo, hi);
            for a in 0..n {
                let step = (h0[a] - l0[a]) / g as f64;
                lo[a] = l0[a] + step * (ext[a].0 as f64 - 3.0);
                hi[a] = l0[a] + step * (ext[a].1 as f64 + 3.0);
                shrunk |= hi[a] - lo[a] < 0.5 * (h0[a] - l0[a]);
            }
            if !shrunk {
                break;
            }
            match grid(lo, hi) {
                Some(e) => ext = e,
                None => break,
            }
        }
        return Ok(Some((lo, hi)));
    }
    if seen {
        Err("集合が限りなく続いています。境界の上の積分は、不等式で区切った有界な集合で使ってください（例: −1 ≤ x ≤ 1）".into())
    } else {
        Ok(None)
    }
}

/// 1 つの変数 a だけの式 h（ほかの変数は使わない）で、{h ≥ 0} が区間 [lo, hi] の中の 1 つの区間なら、その端（二分法で
/// 隣の浮動小数点数まで詰める）。どこでも成り立たなければ Some(None)、2 つ以上の区間なら None
#[allow(clippy::option_option)]
fn single_interval(h: &Program, a: usize, dims: usize, lo: f64, hi: f64) -> Option<Option<(f64, f64)>> {
    const N: usize = 1024;
    let eval = |ts: &[f64]| -> Vec<bool> {
        let cols: Vec<Vec<f64>> = (0..h.vars().len()).map(|c| if c == a { ts.to_vec() } else { vec![0.0; ts.len()] }).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; ts.len()];
        if !ts.is_empty() {
            h.eval_batch_real(&inputs, &mut out);
        }
        out.iter().map(|v| *v >= 0.0).collect()
    };
    if a >= dims || h.vars().len() <= a {
        return None;
    }
    let ts: Vec<f64> = (0..=N).map(|j| lo + (hi - lo) * j as f64 / N as f64).collect();
    let ok = eval(&ts);
    let runs: Vec<(usize, usize)> = {
        let mut v = Vec::new();
        let mut start = None;
        for (j, &b) in ok.iter().enumerate() {
            match (b, start) {
                (true, None) => start = Some(j),
                (false, Some(s)) => {
                    v.push((s, j - 1));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            v.push((s, N));
        }
        v
    };
    match runs.len() {
        0 => return Some(None),
        1 => {}
        _ => return None,
    }
    let (s, e) = runs[0];
    // 成り立つ側 inside と、成り立たない側 outside の間を詰める
    let edge = |mut inside: f64, mut outside: f64| -> f64 {
        for _ in 0..80 {
            let m = 0.5 * (inside + outside);
            if m == inside || m == outside {
                break;
            }
            if eval(&[m])[0] {
                inside = m;
            } else {
                outside = m;
            }
        }
        inside
    };
    let l = if s == 0 { lo } else { edge(ts[s], ts[s - 1]) };
    let r = if e == N { hi } else { edge(ts[e], ts[e + 1]) };
    Some(Some((l, r)))
}

/// 部分の不等式（式と、コンパイルしたもの）
struct Ineq {
    expr: Expr,
    prog: Program,
}

/// 箱と、1 つの変数だけの不等式から、変数ごとの端。どこでも成り立たない不等式があれば None（部分は空）
fn known_of(ineqs: &[Ineq], vars: &[String], lo: [f64; 3], hi: [f64; 3]) -> Option<Vec<(Option<f64>, Option<f64>)>> {
    let dims = vars.len();
    let mut known: Vec<(f64, f64)> = (0..dims).map(|a| (lo[a], hi[a])).collect();
    for q in ineqs {
        let used: Vec<usize> = (0..dims).filter(|&a| q.expr.uses_var(&vars[a])).collect();
        let [a] = used[..] else { continue };
        match single_interval(&q.prog, a, dims, known[a].0, known[a].1) {
            Some(Some((l, r))) => known[a] = (l, r),
            Some(None) => return None,
            None => {}
        }
    }
    Some(known.into_iter().map(|(l, h)| (Some(l), Some(h))).collect())
}

/// 単位法線 ν から、`implicit` と同じ向きの枠（2D: {g < 0} を左に見る接線、3D: e₁ × e₂ = ν）
fn frame_of(dims: usize, nu: [f64; 3]) -> Option<[[f64; 3]; 2]> {
    if dims == 2 {
        return Some([[-nu[1], nu[0], 0.0], [0.0; 3]]);
    }
    let k = (0..3).min_by(|&i, &j| nu[i].abs().total_cmp(&nu[j].abs())).unwrap_or(0);
    let mut axis = [0.0; 3];
    axis[k] = 1.0;
    let e1 = cross(nu, axis);
    let len = dot(e1, e1).sqrt();
    if !(len > 1e-300) {
        return None;
    }
    let e1 = [e1[0] / len, e1[1] / len, e1[2] / len];
    Some([e1, cross(nu, e1)])
}

/// 枝の式 g が、ある変数 v の 1 次式 b v + c（b は 0 でない数、c は v を含まない式）なら (v の番号, b, c)。
/// 線分・平面の部分は、v を解いて残りの変数の領域の求積（`region::quadrature`）にする（端の √ の形もなめらかに扱えて、
/// 等式のまま求めるより正確。円柱のふた・立方体の面・ひし形の辺）
fn affine_in(g: &Expr, vars: &[String], params: &Params) -> Option<(usize, f64, Expr)> {
    // どの変数についても 1 次（勾配が定数）であること。y − √x（y について 1 次）は、解くと弧長の重みが x = 0 で発散して
    // 求積の精度が落ちるので、等式のままの求積にする
    for v in vars {
        let d = crate::diff::diff(g, v).ok()?;
        if vars.iter().any(|w| d.uses_var(w)) {
            return None;
        }
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut best: Option<(usize, f64, Expr)> = None;
    for (a, v) in vars.iter().enumerate() {
        if !g.uses_var(v) {
            continue;
        }
        let Some((_, _, c, Some(av), Some(bv))) = crate::solve::quadratic(g, v, &names, params) else { continue };
        if av.abs() > 1e-12 * bv.abs() || !(bv.abs() > 0.0) || !bv.is_finite() || c.uses_var(v) {
            continue;
        }
        if best.as_ref().is_none_or(|b| bv.abs() > b.1.abs()) {
            best = Some((a, bv, c));
        }
    }
    best
}

/// 1 次式の枝 g = b v + c = 0 の上の点と重み（v = −c / b を残りの変数の領域 {ineqs ≥ 0} の上で求積）。
/// 重みは弧長・面積（残りの変数の求積の重み × |∇g| / |b|）。求積できなければ None
#[allow(clippy::too_many_arguments)]
fn flat_nodes(
    affine: &(usize, f64, Expr),
    grads: &[Program],
    ineqs: &[Ineq],
    vars: &[String],
    params: &Params,
    lo: [f64; 3],
    hi: [f64; 3],
    used: &mut Vec<String>,
) -> Option<Vec<Node>> {
    let (a, b, c) = affine;
    let dims = vars.len();
    let others: Vec<usize> = (0..dims).filter(|i| i != a).collect();
    let names: Vec<&str> = others.iter().map(|&i| vars[i].as_str()).collect();
    let v = Expr::Neg(Box::new(Expr::Bin(BinOp::Div, Box::new(c.clone()), Box::new(Expr::Num(*b)))));
    let put = |e: &Expr| e.substitute(&|name: &str| (name == vars[*a]).then(|| v.clone()));
    let mut progs = Vec::with_capacity(ineqs.len());
    for q in ineqs {
        let p = Program::compile_with(&put(&q.expr), &names, params).ok()?;
        used.extend(p.used_params().iter().cloned());
        progs.push(p);
    }
    let vp = Program::compile_with(&v, &names, params).ok()?;
    let known: Vec<(Option<f64>, Option<f64>)> = others.iter().map(|&i| (Some(lo[i]), Some(hi[i]))).collect();
    let pts = crate::region::quadrature(progs, others.len(), &known).ok()?;
    if pts.is_empty() {
        return Some(Vec::new());
    }
    // 点を元の変数に戻す
    let cols: Vec<Vec<f64>> = (0..others.len()).map(|k| pts.iter().map(|(p, _)| p[k]).collect()).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut vs = vec![0.0; pts.len()];
    vp.eval_batch_real(&inputs[..vp.vars().len().min(inputs.len())], &mut vs);
    let us: Vec<[f64; 3]> = pts
        .iter()
        .zip(&vs)
        .map(|((p, _), &x)| {
            let mut u = [0.0; 3];
            for (k, &i) in others.iter().enumerate() {
                u[i] = p[k];
            }
            u[*a] = x;
            u
        })
        .collect();
    let ucols: Vec<Vec<f64>> = (0..dims).map(|i| us.iter().map(|u| u[i]).collect()).collect();
    let uin: Vec<&[f64]> = ucols.iter().map(Vec::as_slice).collect();
    let gradv: Vec<Vec<f64>> = grads
        .iter()
        .map(|g| {
            let mut out = vec![0.0; us.len()];
            g.eval_batch_real(&uin[..g.vars().len().min(uin.len())], &mut out);
            out
        })
        .collect();
    let mut out = Vec::with_capacity(us.len());
    for (i, (u, (_, w))) in us.iter().zip(&pts).enumerate() {
        let gv = [gradv[0][i], gradv[1][i], if dims == 3 { gradv[2][i] } else { 0.0 }];
        let len = dot(gv, gv).sqrt();
        if !(len.is_finite() && len > 0.0 && u.iter().all(|x| x.is_finite())) {
            continue;
        }
        let nu = [gv[0] / len, gv[1] / len, gv[2] / len];
        let Some(frame) = frame_of(dims, nu) else { continue };
        out.push(Node { u: *u, w: w * len / b.abs(), frame });
    }
    Some(out)
}

/// 箱の格子に、まわり（座標の向きに 1 マス）も全部 V に入る点があるか（集合に内部があるか）
fn has_interior(scene: &SetScene, lo: [f64; 3], hi: [f64; 3]) -> bool {
    let n = scene.dims;
    let g = GRID[n - 2];
    let total = (g + 1).pow(n as u32);
    let idx = |c: [usize; 3]| (0..n).rev().fold(0, |acc, a| acc * (g + 1) + c[a]);
    let pts: Vec<[f64; 3]> = (0..total)
        .map(|i| {
            let mut r = i;
            let mut p = [0.0; 3];
            for (a, x) in p.iter_mut().enumerate().take(n) {
                *x = lo[a] + (hi[a] - lo[a]) * (r % (g + 1)) as f64 / g as f64;
                r /= g + 1;
            }
            p
        })
        .collect();
    let inside = scene.member(&pts);
    (0..total).any(|i| {
        if !inside[i] {
            return false;
        }
        let mut c = [0usize; 3];
        let mut r = i;
        for x in c.iter_mut().take(n) {
            *x = r % (g + 1);
            r /= g + 1;
        }
        (0..n).all(|a| {
            if c[a] == 0 || c[a] == g {
                return false;
            }
            let (mut m, mut p) = (c, c);
            m[a] -= 1;
            p[a] += 1;
            inside[idx(m)] && inside[idx(p)]
        })
    })
}

/// 集合 V の面積・体積（自己検査の相手。塗る所の式 max_k min_j (−s_j g_j) ≥ 0 を、箱の中で `region::quadrature` で求積する）。
/// 等式のかたまりは面積・体積 0 なので落とし、≠ は面積・体積を変えないので落とす。求積できなければ None
fn reference_measure(scene: &SetScene, exprs: &[Expr], vars: &[String], params: &Params, lo: [f64; 3], hi: [f64; 3]) -> Option<f64> {
    use super::Rel;
    let clauses = scene.fill_clauses().ok()?;
    let mut alts: Vec<Expr> = Vec::new();
    for c in &clauses {
        if c.iter().any(|l| l.rel == Rel::Eq) {
            continue;
        }
        let gs: Vec<Expr> = c
            .iter()
            .filter(|l| matches!(l.rel, Rel::Lt | Rel::Le))
            .map(|l| {
                // s g ⋚ 0 を −s g ≥ 0 に
                let g = exprs[l.atom].clone();
                if l.flip {
                    g
                } else {
                    Expr::Neg(Box::new(g))
                }
            })
            .collect();
        alts.push(gs.into_iter().reduce(|a, b| Expr::Call(Func::Min, vec![a, b])).unwrap_or(Expr::Num(1.0)));
    }
    let g = alts.into_iter().reduce(|a, b| Expr::Call(Func::Max, vec![a, b]))?;
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let prog = Program::compile_with(&g, &names, params).ok()?;
    let n = vars.len();
    let known: Vec<(Option<f64>, Option<f64>)> = (0..n).map(|a| (Some(lo[a]), Some(hi[a]))).collect();
    let pts = crate::region::quadrature(vec![prog], n, &known).ok()?;
    Some(pts.iter().map(|(_, w)| w).sum())
}

/// 集合 `scene`（座標は `vars`。2 つか 3 つ）の境界の部分。式は座標 `vars` とパラメータ `params` でコンパイルする。
/// `scene` の原子には式があること（[`SetScene::from_topo`] で作ったもの）。表示範囲には依らない（2.5）
pub fn boundary_parts(scene: &mut SetScene, vars: &[String], params: &Params) -> Result<BoundaryParts, String> {
    let dims = scene.dims;
    if !(2..=3).contains(&dims) || vars.len() != dims {
        return Err("境界の上の積分は、平面の集合 {(x, y) | …} か空間の集合 {(x, y, z) | …} で使ってください".into());
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut used: Vec<String> = Vec::new();
    let mut compile = |e: &Expr| -> Result<Program, String> {
        let p = Program::compile_with(e, &names, params).map_err(|_| format!("境界の上の積分の集合は、変数 {} とパラメータだけの式で書いてください", vars.join(", ")))?;
        used.extend(p.used_params().iter().cloned());
        Ok(p)
    };
    let empty = |lo, hi, no_interior| BoundaryParts { dims, pieces: Vec::new(), thin: false, crack: false, no_interior, lo, hi, used: Vec::new(), measure: None };
    let Some((lo, hi)) = extent(scene)? else {
        return Ok(empty([0.0; 3], [0.0; 3], true));
    };
    scene.set_view(&Domain { lo, hi });
    let diag = (0..dims).map(|a| (hi[a] - lo[a]).powi(2)).sum::<f64>().sqrt();
    let delta = SHIFT * diag;
    let mut out = empty(lo, hi, false);
    let n_atoms = scene.atoms.len();
    let mut exprs: Vec<Expr> = Vec::with_capacity(n_atoms);
    for a in &scene.atoms {
        exprs.push(a.expr.clone().ok_or("内部エラー: 境界の上の積分の原子に式がありません")?);
    }
    // 原子の不等式 g ≥ 0・−g ≥ 0（使うときに作る）
    let mut signed: Vec<[Option<Program>; 2]> = vec![[None, None]; n_atoms];
    let mut flat_used: Vec<String> = Vec::new();
    for k in 0..n_atoms {
        let brs = branches(&exprs[k]).unwrap_or_else(|| vec![(exprs[k].clone(), Vec::new())]);
        for (g, conds) in brs {
            let gp = compile(&g)?;
            let grads = vars.iter().map(|v| compile(&crate::diff::diff(&g, v)?)).collect::<Result<Vec<_>, String>>()?;
            let cond_ineqs: Vec<Ineq> = conds.into_iter().map(|c| Ok(Ineq { prog: compile(&c)?, expr: c })).collect::<Result<_, String>>()?;
            let Some(known) = known_of(&cond_ineqs, vars, lo, hi) else { continue };
            let base = Manifold { p: dims, eqs: vec![gp.clone()], grads: vec![grads.clone()], ineqs: cond_ineqs.iter().map(|q| q.prog.clone()).collect(), known };
            let sample = implicit::sample(&base, if dims == 2 { SAMPLE_2D } else { SAMPLE_3D });
            if sample.is_empty() {
                continue;
            }
            let affine = affine_in(&g, vars, params);
            let pts: Vec<[f64; 3]> = sample.iter().map(|s| s.u).collect();
            let vals = scene.values(&pts);
            let eps = scene.eps.clone();
            // 標本の点の型
            let normals: Vec<[f64; 3]> = sample.iter().map(|s| normal_of(dims, &s.frame)).collect();
            let types = scene.triples(Cand::Zero(k), &pts, &normals, delta);
            let edge = |i: usize| matches!(types[i].kind(), EdgeKind::Closed | EdgeKind::Open);
            // ほかの原子の扱い: 標本の半分以上で 0 なら同じ線・面を共有する原子（符号の組に入れない）。
            // 縁の点で定義されない原子は符号の組に入れない（部分の型が割れれば、点ごとの型で足す）。
            // 定義されない点がどれも縁でなければ（y ≤ √x の、x < 0 の y = 0）、組に入れて、定義される所だけを部分にする
            let near = |j: usize, i: usize| vals[j][i].abs() <= eps[j];
            let shared: Vec<bool> = (0..n_atoms).map(|j| j != k && (0..pts.len()).filter(|&i| near(j, i)).count() * 2 >= pts.len()).collect();
            let loose: Vec<bool> = (0..n_atoms).map(|j| j != k && !shared[j] && (0..pts.len()).any(|i| !vals[j][i].is_finite() && edge(i))).collect();
            let normal_atoms: Vec<usize> = (0..n_atoms).filter(|&j| j != k && !shared[j] && !loose[j]).collect();
            // 符号の組ごとの標本の点（番号の小さい原子と同じ線の上の点・ほかの原子の零点の上の点・定義されない点は除く）
            let mut groups: Vec<(Vec<bool>, Vec<usize>)> = Vec::new();
            for i in 0..pts.len() {
                if (0..k).any(|j| near(j, i)) || normal_atoms.iter().any(|&j| near(j, i) || !vals[j][i].is_finite()) {
                    continue;
                }
                let key: Vec<bool> = normal_atoms.iter().map(|&j| vals[j][i] > 0.0).collect();
                match groups.iter_mut().find(|g| g.0 == key) {
                    Some(g) => g.1.push(i),
                    None => groups.push((key, vec![i])),
                }
            }
            for (key, members) in groups {
                let count = |want: &[EdgeKind]| members.iter().filter(|&&i| want.contains(&types[i].kind())).count();
                let edges = count(&[EdgeKind::Closed, EdgeKind::Open]);
                if edges * 10 < members.len() {
                    // 境界でない（内部・外部・薄い部分・切れ目）
                    if count(&[EdgeKind::Thin]) * 2 > members.len() {
                        out.thin = true;
                    }
                    if count(&[EdgeKind::Crack]) * 2 > members.len() {
                        out.crack = true;
                    }
                    continue;
                }
                // 部分 = 等式 g = 0 + 枝の条件 + σ_j g_j ≥ 0
                let mut all: Vec<Ineq> = cond_ineqs.iter().map(|q| Ineq { expr: q.expr.clone(), prog: q.prog.clone() }).collect();
                for (&j, &positive) in normal_atoms.iter().zip(&key) {
                    let expr = if positive { exprs[j].clone() } else { Expr::Neg(Box::new(exprs[j].clone())) };
                    let slot = &mut signed[j][usize::from(!positive)];
                    if slot.is_none() {
                        *slot = Some(compile(&expr)?);
                    }
                    all.push(Ineq { prog: slot.clone().ok_or("内部エラー")?, expr });
                }
                let Some(known) = known_of(&all, vars, lo, hi) else { continue };
                // 1 次式（線分・平面）は残りの変数の領域の求積、ほかは等式のままの求積
                let flat = affine.as_ref().and_then(|af| flat_nodes(af, &grads, &all, vars, params, lo, hi, &mut flat_used));
                let mut nodes = match flat {
                    Some(n) => n,
                    None => {
                        let m = Manifold { p: dims, eqs: vec![gp.clone()], grads: vec![grads.clone()], ineqs: all.iter().map(|q| q.prog.clone()).collect(), known };
                        match implicit::nodes(&m) {
                            Ok(n) => n,
                            Err(_) => continue,
                        }
                    }
                };
                // 番号の小さい原子と同じ線・面の上の点は、その原子の部分で足す
                if k > 0 && !nodes.is_empty() {
                    let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                    let v = scene.values(&at);
                    let mut keep = (0..nodes.len()).map(|i| !(0..k).any(|j| v[j][i].abs() <= eps[j]));
                    nodes.retain(|_| keep.next().unwrap_or(true));
                }
                if nodes.is_empty() {
                    continue;
                }
                let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                let ns: Vec<[f64; 3]> = nodes.iter().map(|n| normal_of(dims, &n.frame)).collect();
                let ts = scene.triples(Cand::Zero(k), &at, &ns, delta);
                let signs: Vec<f64> = ts
                    .iter()
                    .map(|t| match t.kind() {
                        EdgeKind::Closed | EdgeKind::Open if t.minus && !t.plus => 1.0,
                        EdgeKind::Closed | EdgeKind::Open => -1.0,
                        _ => 0.0,
                    })
                    .collect();
                // 重みの多数決
                let total: f64 = nodes.iter().map(|n| n.w).sum();
                let weight = |s: f64| nodes.iter().zip(&signs).filter(|(_, &x)| x == s).map(|(n, _)| n.w).sum::<f64>();
                let (best, wbest) = [1.0, -1.0, 0.0].into_iter().map(|s| (s, weight(s))).fold((0.0, -1.0), |a, b| if b.1 > a.1 { b } else { a });
                let closed = nodes.iter().zip(&ts).filter(|(_, t)| t.kind() == EdgeKind::Closed).map(|(n, _)| n.w).sum::<f64>();
                let open = nodes.iter().zip(&ts).filter(|(_, t)| t.kind() == EdgeKind::Open).map(|(n, _)| n.w).sum::<f64>();
                let kind = if closed >= open { EdgeKind::Closed } else { EdgeKind::Open };
                if wbest >= MAJORITY * total {
                    if best == 0.0 {
                        continue;
                    }
                    let n = nodes.len();
                    out.pieces.push(Piece { atom: k, nodes, signs: vec![best; n], kind, mixed: false });
                } else {
                    out.pieces.push(Piece { atom: k, nodes, signs, kind, mixed: true });
                }
            }
        }
    }
    // 部分が無く、内部も無い（内部の無い線・面だけの集合。(x² + y² − 1)² ≤ 0 の円）
    if out.pieces.is_empty() && !has_interior(scene, lo, hi) {
        out.no_interior = true;
    }
    if !out.pieces.is_empty() {
        out.measure = reference_measure(scene, &exprs, vars, params, lo, hi);
    }
    used.extend(flat_used);
    used.sort();
    used.dedup();
    out.used = used;
    Ok(out)
}
