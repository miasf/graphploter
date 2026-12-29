//! 式で解けない写像の値 `f(x)`（文書 13 の RL9）: 関係の等式 $g(x, y) = 0$ を、点ごとに $y$ について数で解く。
//!
//! `f = ⦃(x, y) ∣ x = y^3 + y⦄` のように `y = 式` の形に解けない関係（RL2 の [`super::function_of`] が None）でも、
//! 等式が 1 本で左右の変数が 1 つずつなら、`f(式)` を「$g(式, y) = 0$ の根」の節（[`OP`]）にする。
//! 評価器はこの節を 1 つの命令（[`ImplicitRoot`]）にして、点ごとに次の順で根を求める（結果は点の値だけで決まり、
//! 計算の順・まとめ方によらない）。
//!
//! 1. $y$ の標本（[`scan_points`]。0 と $\pm 2^k$（$k = -20, \dots, 40$）、終域が有界の区間なら等分の 32 点も。終域の外は除く）
//! 2. $\partial g / \partial y$ の区間演算で、点の座標の箱と標本の範囲の上で符号が変わらなければ（$g$ が $y$ について狭義単調）、
//!    標本の上の二分探索で符号の変わる隣り合う 2 点を見つける。そうでなければ全部の標本で $g$ を求め、符号の変化と 0 を数える
//! 3. 符号の変わる 2 点の間を Illinois 法（3 回に 1 回は二分法）で詰める。詰めた後の $\lvert g\rvert$ が両端の大きいほうの
//!    $10^{-6}$ 倍以下にならなければ、根ではなく極・段差として捨てる（RL5 のファイバーと同じ考え）
//! 4. 根がちょうど 1 つなら、その値。0 個（$y$ が無い）・2 個以上（$y$ が 1 つに決まらない）なら NaN
//!
//! 微分（`f'(x)`）は陰関数の微分 $-g_x / g_y$（[`crate::diff::diff`] がこの節を読む）。区間演算・GLSL には移さない
//! （この命令を含む式は区間演算が使えない式で、GPU の描き方では誤り）。

use crate::eval::{Params, Program};
use crate::parser::{Expr, SetE};
use std::sync::Mutex;

/// 根の節の名前（`Expr::Binder { op: OP, var: VAR, args: [下の端, 上の端], body: g }`。端は y を探す範囲（終域の区間。無ければ ±∞））
pub const OP: &str = "#implicit_root";
/// 行の文に書く名前 `@rootof(y,下の端,上の端) (g)`（`implicit_maps` が作る定義。展開の段で [`OP`] の節になる）
pub const TEXT: &str = "rootof";
/// 根の節が束縛する変数の名前（利用者の変数と重ならない。`f(y)` の引数の y を取り込まない）
pub const VAR: &str = "#y";

/// 値がいつもちょうど 1 つあると確かめた節の、束縛する変数の名前（文書 36 の RG5。文の判定 `judge` が、値を文字のまま使える）
pub const SURE: &str = "#y1";
/// 行の文での、確かめた節の印（[`TEXT`] の 4 つ目の引数）
pub const MARKED: f64 = 1.0;

/// 標本の 2 のべきの指数の範囲（$2^{-20} \approx 10^{-6}$ 〜 $2^{40} \approx 10^{12}$）
const POW_LO: i32 = -20;
const POW_HI: i32 = 40;
/// 有界な終域を等分する数
const UNIFORM: usize = 32;
/// 1 点で詰める符号の変化の上限（これより多ければ、根が 2 つ以上なので NaN）
const MAX_BRACKETS: usize = 8;
/// 詰める回数の上限（二分法を 3 回に 1 回混ぜるので、幅は 3 回で半分以下になる）
const MAX_STEPS: usize = 200;
/// 詰めた後の |g| が、両端の |g| の大きいほうのこの倍以下なら根（極・段差を根にしない）
const ACCEPT: f64 = 1e-6;

/// $g(\text{座標}, y) = 0$ を $y$ について解く命令（[`crate::eval`] の `Op::Root`）
pub struct ImplicitRoot {
    /// g（変数は使う座標と、最後に y）
    body: Program,
    /// ∂g/∂y（変数は body と同じ）。区間演算が使えるときだけ（単調かの確かめ）
    slope: Option<Program>,
    /// y の標本（小さい順）
    grid: Vec<f64>,
    /// 前の呼び出しの座標と結果（実数の道が NaN で複素数の道に回ったとき、同じ点をもう一度解かない）
    memo: Mutex<Option<(Vec<u64>, Vec<f64>)>>,
}

impl std::fmt::Debug for ImplicitRoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ImplicitRoot({} 個の標本)", self.grid.len())
    }
}

/// y の標本: 0 と $\pm 2^k$、端（有限なら）、有界なら等分の点。`[lo, hi]` の外は除く
pub fn scan_points(lo: f64, hi: f64) -> Vec<f64> {
    let mut g = vec![0.0];
    for k in POW_LO..=POW_HI {
        let v = 2f64.powi(k);
        g.push(v);
        g.push(-v);
    }
    if lo.is_finite() {
        g.push(lo);
    }
    if hi.is_finite() {
        g.push(hi);
    }
    if lo.is_finite() && hi.is_finite() && lo < hi {
        g.extend((1..UNIFORM).map(|j| lo + (hi - lo) * j as f64 / UNIFORM as f64));
    }
    g.retain(|&v| lo <= v && v <= hi);
    g.sort_by(f64::total_cmp);
    g.dedup();
    g
}

/// 詰めている途中の、符号の変わる 2 点
struct Bracket {
    /// 何番目の点か
    point: usize,
    a: f64,
    b: f64,
    fa: f64,
    fb: f64,
    /// Illinois 法で値を半分にした後の fa・fb（次の点を選ぶのに使う）
    wa: f64,
    wb: f64,
    /// 前の回に動かした端（−1: a、1: b、0: まだ）
    side: i8,
    /// 初めの両端の |g| の大きいほう
    scale: f64,
    done: bool,
}

impl ImplicitRoot {
    /// 中身 `body` を、座標 `coords`（この順の列で計算する）と束縛する変数 `var` の式としてコンパイルする。`range` は y を探す範囲
    pub(crate) fn compile(body: &Expr, coords: &[&str], var: &str, params: &Params, (lo, hi): (f64, f64)) -> Result<ImplicitRoot, String> {
        let mut vars = coords.to_vec();
        vars.push(var);
        let prog = Program::compile_with(body, &vars, params)?;
        let slope = crate::diff::diff(body, var)
            .ok()
            .and_then(|d| Program::compile_with(&d, &vars, params).ok())
            .filter(Program::supports_interval);
        let grid = scan_points(lo, hi);
        Ok(ImplicitRoot { body: prog, slope, grid, memo: Mutex::new(None) })
    }

    /// 中身で使ったパラメータ
    pub(crate) fn used_params(&self) -> &[String] {
        self.body.used_params()
    }

    /// 1 点での値
    pub(crate) fn eval_one(&self, coords: &[f64]) -> f64 {
        let cols: Vec<[f64; 1]> = coords.iter().map(|&c| [c]).collect();
        let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut out = [0.0];
        self.eval(&refs, &mut out);
        out[0]
    }

    /// `cols` は座標の列（[`ImplicitRoot::body`] の y 以外の変数の順）。結果は `dst`（同じ長さ）。
    /// 評価器の CHUNK の計算（`chunk_real`・`chunk_complex`）に埋め込まない（呼び出しのたびの作業領域が大きくなり、
    /// この命令を使わない式まで遅くなる）
    #[inline(never)]
    pub(crate) fn eval(&self, cols: &[&[f64]], dst: &mut [f64]) {
        let len = dst.len();
        let k = cols.len();
        let key: Vec<u64> = (0..len).flat_map(|p| cols.iter().map(move |c| c[p].to_bits())).collect();
        if let Ok(memo) = self.memo.lock() {
            if let Some((keys, vals)) = memo.as_ref() {
                if *keys == key {
                    dst.copy_from_slice(vals);
                    return;
                }
            }
        }
        // 同じ座標の点は 1 回だけ解く（陽関数の曲面の格子では、x だけの式が行ごとに同じ値になる）
        let mut slot = vec![0usize; len];
        let mut uniq: Vec<usize> = Vec::new();
        let mut seen: crate::adaptive::HashMap<&[u64], usize> = Default::default();
        for p in 0..len {
            let bits = &key[p * k..(p + 1) * k];
            slot[p] = *seen.entry(bits).or_insert_with(|| {
                uniq.push(p);
                uniq.len() - 1
            });
        }
        let pts: Vec<Vec<f64>> = (0..k).map(|c| uniq.iter().map(|&p| cols[c][p]).collect()).collect();
        let vals = self.solve(&pts, uniq.len());
        for (d, &s) in dst.iter_mut().zip(&slot) {
            *d = vals[s];
        }
        if let Ok(mut memo) = self.memo.lock() {
            *memo = Some((key, dst.to_vec()));
        }
    }

    /// g を (座標の点 `who[j]`, y = `ys[j]`) で求める
    fn g_at(&self, pts: &[Vec<f64>], who: &[usize], ys: &[f64]) -> Vec<f64> {
        let mut cols: Vec<Vec<f64>> = pts.iter().map(|c| who.iter().map(|&p| c[p]).collect()).collect();
        cols.push(ys.to_vec());
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; ys.len()];
        self.body.eval_batch_real(&refs, &mut out);
        out
    }

    /// 座標の点（`pts[c][p]`。n 個）ごとの根
    fn solve(&self, pts: &[Vec<f64>], n: usize) -> Vec<f64> {
        let mut out = vec![f64::NAN; n];
        let grid = &self.grid;
        if grid.is_empty() || n == 0 {
            return out;
        }
        let ok: Vec<usize> = (0..n).filter(|&p| pts.iter().all(|c| c[p].is_finite())).collect();
        // 根がちょうどその点にある（g = 0）点の値と、根の数
        let mut found: Vec<(usize, f64)> = Vec::new();
        let mut brackets: Vec<Bracket> = Vec::new();
        let mut scan: Vec<usize> = Vec::new();
        if self.monotone(pts, &ok) {
            self.bisect_grid(pts, &ok, &mut found, &mut brackets, &mut scan);
        } else {
            scan = ok;
        }
        self.scan(pts, &scan, &mut found, &mut brackets);
        self.refine(pts, &mut brackets);
        let mut count = vec![0usize; n];
        for &(p, y) in &found {
            count[p] += 1;
            out[p] = y;
        }
        for b in &brackets {
            let (y, f) = if b.fa.abs() <= b.fb.abs() { (b.a, b.fa) } else { (b.b, b.fb) };
            if f.abs() <= ACCEPT * b.scale {
                count[b.point] += 1;
                out[b.point] = y;
            }
        }
        for p in 0..n {
            if count[p] != 1 {
                out[p] = f64::NAN;
            }
        }
        out
    }

    /// 点の座標の箱と標本の範囲の上で、∂g/∂y の符号が変わらない（定義されて連続で 0 を含まない）か
    fn monotone(&self, pts: &[Vec<f64>], ok: &[usize]) -> bool {
        use crate::interval::{Dec, Interval};
        let Some(slope) = &self.slope else { return false };
        if ok.is_empty() {
            return false;
        }
        let mut boxes: Vec<Interval> = pts
            .iter()
            .map(|c| {
                let (lo, hi) = ok.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &p| (l.min(c[p]), h.max(c[p])));
                Interval::new(lo, hi)
            })
            .collect();
        boxes.push(Interval::new(self.grid[0], self.grid[self.grid.len() - 1]));
        let d = slope.eval_interval_dec(&boxes);
        if d.is_empty() || d.dec < Dec::Dac {
            return false;
        }
        let i = d.interval();
        i.lo > 0.0 || i.hi < 0.0
    }

    /// g が y について単調な点: 標本の両端で符号を見て、二分探索で符号の変わる隣り合う 2 点を見つける。
    /// 途中で値が無い（NaN）点は、全部の標本を調べる側（`scan`）へ回す
    fn bisect_grid(&self, pts: &[Vec<f64>], ok: &[usize], found: &mut Vec<(usize, f64)>, brackets: &mut Vec<Bracket>, scan: &mut Vec<usize>) {
        let grid = &self.grid;
        let last = grid.len() - 1;
        let lo_v = self.g_at(pts, ok, &vec![grid[0]; ok.len()]);
        let hi_v = self.g_at(pts, ok, &vec![grid[last]; ok.len()]);
        // (点, 下の番号, 上の番号, 下の値, 上の値)
        let mut live: Vec<(usize, usize, usize, f64, f64)> = Vec::new();
        for (j, &p) in ok.iter().enumerate() {
            let (a, b) = (lo_v[j], hi_v[j]);
            if a.is_nan() || b.is_nan() {
                scan.push(p);
            } else if a == 0.0 {
                found.push((p, grid[0]));
            } else if b == 0.0 {
                found.push((p, grid[last]));
            } else if (a < 0.0) != (b < 0.0) {
                live.push((p, 0, last, a, b));
            }
        }
        while live.iter().any(|t| t.2 - t.1 > 1) {
            let (wide, narrow): (Vec<_>, Vec<_>) = live.into_iter().partition(|t| t.2 - t.1 > 1);
            live = narrow;
            let who: Vec<usize> = wide.iter().map(|t| t.0).collect();
            let ys: Vec<f64> = wide.iter().map(|t| grid[(t.1 + t.2) / 2]).collect();
            let vs = self.g_at(pts, &who, &ys);
            for (t, v) in wide.into_iter().zip(vs) {
                let m = (t.1 + t.2) / 2;
                if v.is_nan() {
                    scan.push(t.0);
                } else if v == 0.0 {
                    found.push((t.0, grid[m]));
                } else if (v < 0.0) == (t.3 < 0.0) {
                    live.push((t.0, m, t.2, v, t.4));
                } else {
                    live.push((t.0, t.1, m, t.3, v));
                }
            }
        }
        for (p, i, j, fa, fb) in live {
            brackets.push(new_bracket(p, grid[i], grid[j], fa, fb));
        }
    }

    /// 全部の標本で g を求め、ちょうど 0 の標本と符号の変わる隣り合う 2 点を集める（多すぎれば、その点は根が 2 つ以上）
    fn scan(&self, pts: &[Vec<f64>], who: &[usize], found: &mut Vec<(usize, f64)>, brackets: &mut Vec<Bracket>) {
        if who.is_empty() {
            return;
        }
        let grid = &self.grid;
        let m = grid.len();
        // 点を少しずつまとめて（列が大きくなりすぎないように）
        for part in who.chunks(64) {
            let rep: Vec<usize> = part.iter().flat_map(|&p| std::iter::repeat_n(p, m)).collect();
            let ys: Vec<f64> = part.iter().flat_map(|_| grid.iter().copied()).collect();
            let vs = self.g_at(pts, &rep, &ys);
            for (j, &p) in part.iter().enumerate() {
                let v = &vs[j * m..(j + 1) * m];
                let zeros: Vec<usize> = (0..m).filter(|&i| v[i] == 0.0).collect();
                let changes: Vec<usize> = (0..m - 1)
                    .filter(|&i| v[i] != 0.0 && v[i + 1] != 0.0 && !v[i].is_nan() && !v[i + 1].is_nan() && (v[i] < 0.0) != (v[i + 1] < 0.0))
                    .collect();
                if zeros.len() + changes.len() > MAX_BRACKETS {
                    // 根が多すぎる: 2 つ以上として数える
                    found.push((p, f64::NAN));
                    found.push((p, f64::NAN));
                    continue;
                }
                found.extend(zeros.iter().map(|&i| (p, grid[i])));
                brackets.extend(changes.iter().map(|&i| new_bracket(p, grid[i], grid[i + 1], v[i], v[i + 1])));
            }
        }
    }

    /// 符号の変わる 2 点の間を詰める（Illinois 法。3 回に 1 回は二分法）。すべての点をまとめて 1 回ずつ計算する
    fn refine(&self, pts: &[Vec<f64>], brackets: &mut [Bracket]) {
        for step in 0..MAX_STEPS {
            let live: Vec<usize> = (0..brackets.len()).filter(|&i| !brackets[i].done).collect();
            if live.is_empty() {
                break;
            }
            let ys: Vec<f64> = live
                .iter()
                .map(|&i| {
                    let b = &brackets[i];
                    let mid = 0.5 * (b.a + b.b);
                    if step % 3 == 2 {
                        return mid;
                    }
                    let c = (b.a * b.wb - b.b * b.wa) / (b.wb - b.wa);
                    if c > b.a && c < b.b { c } else { mid }
                })
                .collect();
            let who: Vec<usize> = live.iter().map(|&i| brackets[i].point).collect();
            let vs = self.g_at(pts, &who, &ys);
            for ((&i, &c), &v) in live.iter().zip(&ys).zip(&vs) {
                let b = &mut brackets[i];
                if !(c > b.a && c < b.b) || v.is_nan() {
                    // 幅が丸めの刻みまで縮んだ・間に値の無い所がある
                    b.done = true;
                    continue;
                }
                if v == 0.0 {
                    (b.a, b.b, b.fa, b.fb) = (c, c, 0.0, 0.0);
                    b.done = true;
                    continue;
                }
                if (v < 0.0) == (b.fa < 0.0) {
                    (b.a, b.fa, b.wa) = (c, v, v);
                    if b.side == -1 {
                        b.wb *= 0.5;
                    }
                    b.side = -1;
                } else {
                    (b.b, b.fb, b.wb) = (c, v, v);
                    if b.side == 1 {
                        b.wa *= 0.5;
                    }
                    b.side = 1;
                }
                if b.b - b.a <= 2.0 * f64::EPSILON * b.a.abs().max(b.b.abs()) {
                    b.done = true;
                }
            }
        }
    }
}

fn new_bracket(point: usize, a: f64, b: f64, fa: f64, fb: f64) -> Bracket {
    Bracket { point, a, b, fa, fb, wa: fa, wb: fb, side: 0, scale: fa.abs().max(fb.abs()), done: false }
}

/// 関係を写像として使う値（[`super::function_of`] で式に解ければその式。解けず、等式 1 本で左右の変数が 1 つずつなら、
/// 数で解く根の節を定義域・終域の条件で包んだ式と、その説明）。写像でなければ RL2 と同じ（None・Err）
pub fn function_or_root(
    r: &super::Relation,
    params: &Params,
    expand: &mut dyn FnMut(&Expr) -> Result<Expr, String>,
) -> Result<Option<(Expr, Option<String>)>, String> {
    if let Some(found) = super::function_of(r, params, expand)? {
        return Ok(Some(found));
    }
    let Some(eqs) = super::equations(&r.cond) else { return Ok(None) };
    if eqs.len() != 1 || r.left.vars.len() != 1 || r.right.vars.len() != 1 {
        return Ok(None);
    }
    let v = &r.right.vars[0];
    let (a, b) = (expand(&eqs[0].0)?, expand(&eqs[0].1)?);
    let g = Expr::Bin(crate::parser::BinOp::Sub, Box::new(a), Box::new(b));
    if !g.uses_var(v) {
        return Ok(None);
    }
    let body = g.substitute(&|n: &str| (n == v).then(|| Expr::Var(VAR.into())));
    let (lo, hi) = search_range(r.right.set.as_ref(), params, expand);
    let root = Expr::Binder { op: OP.into(), var: VAR.into(), args: vec![Expr::Num(lo), Expr::Num(hi)], body: Box::new(body) };
    let conds = super::conditions(r, std::slice::from_ref(&root), None)?;
    let value = super::guarded(root, &conds)?;
    let note = format!("{}({}) は、{v} を数値で解いています（式で解けないため。計算が遅くなることがあります）", r.name, r.left.vars[0]);
    Ok(Some((value, Some(note))))
}

/// y を探す範囲: 終域が端の数の区間ならその区間（開いた端も含める。外は終域の条件で NaN になる）、ほかは全体
fn search_range(set: Option<&SetE>, params: &Params, expand: &mut dyn FnMut(&Expr) -> Result<Expr, String>) -> (f64, f64) {
    let Some(SetE::Interval { lo, hi, .. }) = set else { return (f64::NEG_INFINITY, f64::INFINITY) };
    let mut value = |e: &Expr, fallback: f64| -> f64 {
        let Ok(e) = expand(e) else { return fallback };
        let Ok(prog) = Program::compile_with(&e, &[], params) else { return fallback };
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if v.is_nan() { fallback } else { v }
    };
    let (lo, hi) = (value(lo, f64::NEG_INFINITY), value(hi, f64::INFINITY));
    if lo <= hi { (lo, hi) } else { (f64::NEG_INFINITY, f64::INFINITY) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn root(src: &str) -> ImplicitRoot {
        let g = parse(src).unwrap();
        ImplicitRoot::compile(&g, &["x"], "y", &Params::new(), (f64::NEG_INFINITY, f64::INFINITY)).unwrap()
    }

    #[test]
    fn cubic_is_monotone_and_exact() {
        let r = root("y^3 + y - x");
        assert!(r.slope.is_some());
        assert_eq!(r.eval_one(&[2.0]), 1.0);
        assert_eq!(r.eval_one(&[0.0]), 0.0);
        let xs: Vec<f64> = (0..101).map(|k| -50.0 + k as f64).collect();
        let mut out = vec![0.0; xs.len()];
        r.eval(&[&xs], &mut out);
        for (x, y) in xs.iter().zip(&out) {
            assert!((y * y * y + y - x).abs() <= 1e-12 * (1.0 + x.abs()), "x = {x}: y = {y}");
        }
    }

    #[test]
    fn several_roots_or_none_are_nan() {
        // y³ − y = x: |x| < 2/(3√3) で根が 3 つ
        let r = root("y^3 - y - x");
        assert!(r.eval_one(&[0.1]).is_nan());
        let y = r.eval_one(&[5.0]);
        assert!((y * y * y - y - 5.0).abs() < 1e-12, "{y}");
        // eʸ = x: x ≤ 0 で根が無い
        let e = root("exp(y) - x");
        assert!(e.eval_one(&[-1.0]).is_nan());
        assert!((e.eval_one(&[3.0]) - 3f64.ln()).abs() < 1e-14);
        // 極は根にしない: 1/(y − 1/3) = x は x = 0 で根が無い（y = 1/3 の極で符号が変わる）
        let p = root("1/(y - 1/3) - x");
        assert!(p.eval_one(&[0.0]).is_nan());
        assert!((p.eval_one(&[3.0]) - 2.0 / 3.0).abs() < 1e-14);
    }

    #[test]
    fn range_limits_the_roots() {
        // y² = x を [0, ∞) で: 正の根だけ
        let g = parse("y^2 - x").unwrap();
        let r = ImplicitRoot::compile(&g, &["x"], "y", &Params::new(), (0.0, f64::INFINITY)).unwrap();
        assert!((r.eval_one(&[2.0]) - 2f64.sqrt()).abs() < 1e-15);
        assert_eq!(r.eval_one(&[0.0]), 0.0);
        assert!(r.eval_one(&[-1.0]).is_nan());
        let grid = scan_points(10.0, 11.0);
        assert_eq!(grid.len(), UNIFORM + 1);
    }
}
