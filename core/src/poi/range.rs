//! 範囲と ● ・○（文書 15 の PI5・2.3）。
//!
//! ● か ○ か（点が集合に入るか）は、文書 11 の BD1 の所属の式（[`SetScene`]）の中心の所属（[`SetScene::center_at`]。
//! BD2 の白丸・黒丸を決めるのと同じ値）で決める。自前で「範囲に入るか」を書かない。
//!
//! - 曲線の行（範囲の無い曲線も）: 等式 1 本と範囲の不等式の [`SetScene::from_system`]。点の上で曲線の等式が 0 にならない
//!   （定義されない・跳びの向こう側の極限）なら、その原子は「定義されない」として渡す（`y=\sqrt x/\sqrt x` の (0, 1) は ○）。
//!   端点は、点と、曲線の上の両隣の点（[`Probe`]。曲線が続かない側・跳びの向こう側は「入らない」）の所属が混ざる
//!   （曲線の中での境界点。相対位相）ときだけ出す。両隣とも入らず点だけ入るなら孤立した点。
//!   ほかの種類（極値・零点・切片・交点など）は、点が集合に入るときだけ（範囲の外の点は出ない。D7）
//! - 領域の行: どの種類も、点が境界点（[`SetScene::place`] が [`Place::Boundary`]）のときだけ。境界の線の端点は「角」にする
//!
//! 端点の候補は、範囲の不等式の原子の符号の変わり目（[`super::cross_points`] で、曲線と原子の 0 の線の交点）、
//! 定義域の縁・跳び（[`domain_ends`]）、媒介変数の範囲の両端（[`super::param_points`]）。計算する範囲 R の端は候補にしない。

use super::{at1, eval1, eval2, grid_scale, snap, Curve, ParamCurve, Poi, CORNER, END, ISOLATED, XINT, YINT, ZERO};
use crate::boundary::{self, Place, SetScene};
use crate::eval::{as_real, Params, Program};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

type P2 = [f64; 2];

/// 両隣の点を、点から離す長さ（R の大きさに掛ける）。範囲の原子の許し ε（|g| の最大の 10⁻⁶ 倍）より十分大きく、
/// BD2 の点の型のずらす幅 δ（表示範囲の対角線の 10⁻⁴ 倍）と同じ大きさ
const SIDE_STEP: f64 = 1e-4;
/// 両隣の点が、点からこの倍より遠ければ、跳びの向こう側（同じ枝でない）として捨てる
const SIDE_REACH: f64 = 10.0;
/// 定義域の縁・跳びを探す標本の数
const EDGE_STEPS: usize = 2000;

/// 曲線の上で、点の両隣の点を探す形
pub enum Probe {
    /// 媒介変数表示 γ(t)（陽関数は γ(x) = (x, f(x))）と、t の範囲を 2,000 等分した標本
    Param { x: Program, y: Program, range: (f64, f64), ts: Vec<f64>, xs: Vec<f64>, ys: Vec<f64>, step: f64 },
    /// 陰関数 F = 0（`fscale` は R の上の |F| の大きさ）
    Implicit { f: Program, fx: Program, fy: Program, fscale: f64, step: f64 },
    None,
}

impl Probe {
    /// 曲線から作る（媒介変数表示があればそちら）。`rbox` は計算する範囲 R [x0, x1, y0, y1]
    pub fn of(c: &Curve, params: &Params, rbox: [f64; 4]) -> Probe {
        let step = SIDE_STEP * (rbox[1] - rbox[0]).max(rbox[3] - rbox[2]);
        if let Some(pc) = &c.param {
            let var = pc.var.as_str();
            let comp = |e: &Expr| Program::compile_with(e, &[var], params).ok();
            let (t0, t1) = pc.range;
            if let (Some(x), Some(y)) = (comp(&pc.comps[0]), comp(&pc.comps[1])) {
                if t0.is_finite() && t1.is_finite() && t1 > t0 {
                    let n = EDGE_STEPS;
                    let ts: Vec<f64> = (0..=n).map(|i| if i == n { t1 } else { t0 + (t1 - t0) * i as f64 / n as f64 }).collect();
                    let (xs, ys) = (eval1(&x, &ts), eval1(&y, &ts));
                    return Probe::Param { x, y, range: (t0, t1), ts, xs, ys, step };
                }
            }
        }
        if let Some((f, names)) = &c.implicit {
            let vars = [names[0].as_str(), names[1].as_str()];
            let d = |v: &str| crate::diff::diff(f, v).ok().and_then(|e| Program::compile_with(&e, &vars, params).ok());
            if let (Ok(fp), Some(fx), Some(fy)) = (Program::compile_with(f, &vars, params), d(vars[0]), d(vars[1])) {
                let fscale = grid_scale(&fp, rbox);
                return Probe::Implicit { f: fp, fx, fy, fscale, step };
            }
        }
        Probe::None
    }

    /// 点 p の両隣の、曲線の上の点（R の大きさの 10⁻⁴ ほど離れた所）。曲線が続かない側（範囲の外・値が無い）・
    /// 跳びの向こう側（点からその 10 倍より遠い）は None
    pub fn sides(&self, p: P2) -> [Option<P2>; 2] {
        let d2 = |q: P2| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
        let fin = |q: P2| q[0].is_finite() && q[1].is_finite();
        match self {
            Probe::Param { x, y, range: (t0, t1), ts, xs, ys, step } => {
                let gam = |t: f64| [at1(x, t), at1(y, t)];
                // 点に一番近い標本と、その両隣の区間で |γ(t) − p|² を三分探索
                let Some(i) = (0..ts.len()).filter(|&i| fin([xs[i], ys[i]])).min_by(|&a, &b| d2([xs[a], ys[a]]).total_cmp(&d2([xs[b], ys[b]]))) else {
                    return [None, None];
                };
                let (mut lo, mut hi) = (ts[i.saturating_sub(1)], ts[(i + 1).min(ts.len() - 1)]);
                let dist = |t: f64| {
                    let q = gam(t);
                    if fin(q) {
                        d2(q)
                    } else {
                        f64::INFINITY
                    }
                };
                for _ in 0..100 {
                    let (u, v) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if dist(u) > dist(v) {
                        lo = u;
                    } else {
                        hi = v;
                    }
                }
                let t = 0.5 * (lo + hi);
                let span = t1 - t0;
                [-1.0, 1.0].map(|s: f64| {
                    // t から s の向きへ、点から step 以上離れるまで刻みを倍にする（曲線が続かない側は、範囲の外に出るか値が無いまま終わる）
                    let mut dt = 1e-13 * span;
                    for _ in 0..64 {
                        let u = t + s * dt;
                        if u < *t0 - 1e-12 * span || u > *t1 + 1e-12 * span {
                            return None;
                        }
                        let q = gam(u);
                        if fin(q) {
                            let d = d2(q).sqrt();
                            if d >= *step {
                                return (d <= SIDE_REACH * step).then_some(q);
                            }
                        }
                        dt *= 2.0;
                    }
                    None
                })
            }
            Probe::Implicit { f, fx, fy, fscale, step } => {
                let v = |pr: &Program, q: P2| eval2(pr, &[q[0]], &[q[1]])[0];
                let (gx, gy) = (v(fx, p), v(fy, p));
                let n = gx.hypot(gy);
                if !(n.is_finite() && n > 0.0) {
                    return [None, None];
                }
                let tan = [-gy / n, gx / n];
                [-1.0, 1.0].map(|s: f64| {
                    // 接線の向きへ step ずらして、F = 0 へ勾配の向きのニュートン法で寄せる
                    let mut q = [p[0] + s * step * tan[0], p[1] + s * step * tan[1]];
                    for _ in 0..8 {
                        let (fv, a, b) = (v(f, q), v(fx, q), v(fy, q));
                        let g2 = a * a + b * b;
                        if !(fv.is_finite() && g2 > 0.0 && g2.is_finite()) {
                            return None;
                        }
                        let (dx, dy) = (fv * a / g2, fv * b / g2);
                        if dx.hypot(dy) > *step {
                            return None;
                        }
                        q = [q[0] - dx, q[1] - dy];
                    }
                    let ok = v(f, q).abs() <= 1e-9 * fscale && d2(q).sqrt() <= SIDE_REACH * step;
                    ok.then_some(q)
                })
            }
            Probe::None => [None, None],
        }
    }
}

/// 範囲・領域の判定（2.3）。曲線の行と領域の行
pub struct Judge {
    scene: SetScene,
    region: bool,
    /// 曲線の等式の原子の番号（[`SetScene::from_system`] の先頭）
    eqs: Vec<usize>,
    /// 点のまわりを調べる半径（BD2 の `outline_2d` と同じ、表示範囲の対角線の 10⁻⁴ 倍）
    delta: f64,
    probe: Probe,
    /// 陽関数の行なら値の座標（0: x = f(y)、1: y = f(x)。定義域の縁の端点に零点を足すのに使う）
    explicit: Option<usize>,
}

impl Judge {
    /// 曲線の行。`scene` は [`SetScene::from_system`]（等式は先頭の `n_eqs` 個）で、`dims = 2` にして `set_view` を済ませたもの
    pub fn curve(scene: SetScene, n_eqs: usize, probe: Probe, explicit: Option<usize>) -> Judge {
        let delta = 1e-4 * scene.size;
        Judge { eqs: (0..n_eqs).collect(), delta, scene, region: false, probe, explicit }
    }

    /// 領域の行。`scene` は BD2 の線と同じ所属の式（`dims = 2` にして `set_view` を済ませたもの）
    pub fn region(scene: SetScene) -> Judge {
        let delta = 1e-4 * scene.size;
        Judge { eqs: Vec::new(), delta, scene, region: true, probe: Probe::None, explicit: None }
    }

    /// 点が集合に入るか（BD1 の中心の所属）。曲線の等式が点の上で（許しの中で）0 でなければ、その原子は定義されないとして渡す
    /// （面の等式は、渡さなければ「ちょうど 0」として扱われるため。跳びの向こう側の極限・定義されない点は ○）
    pub fn center(&self, p: [f64; 3]) -> bool {
        let p = [p[0], p[1], 0.0];
        let undefined: Vec<usize> = self
            .eqs
            .iter()
            .copied()
            .filter(|&j| {
                let v = boundary::atom_values_at(&self.scene, j, &[p])[0];
                !(v.is_finite() && v.abs() <= self.scene.eps[j])
            })
            .collect();
        self.scene.center_at(p, &self.scene.atoms_zero_at(p), &undefined, self.delta)
    }

    /// 曲線の上の点（両隣の点）が集合に入るか（点は曲線の上なので、等式は「ちょうど 0」のまま）
    fn member_on_curve(&self, q: P2) -> bool {
        let p = [q[0], q[1], 0.0];
        self.scene.center_at(p, &self.scene.atoms_zero_at(p), &[], self.delta)
    }

    /// 交点（相手の行との）を出すなら、その塗り。曲線の行は集合に入る点だけ（●）、領域の行は境界点だけ（入れば ●）
    pub fn admit(&self, p: [f64; 3]) -> Option<bool> {
        let c = self.center(p);
        if self.region {
            (self.scene.place([p[0], p[1], 0.0], self.delta) == Place::Boundary).then_some(c)
        } else {
            c.then_some(true)
        }
    }

    /// 点の並びに判定をかける（2.3 の 2）。同じ場所の種類は、端点とそれ以外で別に判定し、残った種類だけ付ける
    pub fn keep(&self, pts: Vec<Poi>, size: f64) -> Vec<Poi> {
        let mut out = Vec::with_capacity(pts.len());
        for mut q in pts {
            if !q.p.iter().all(|v| v.is_finite()) {
                continue;
            }
            q.p = q.p.map(|v| v + 0.0); // −0 は 0 にする（札に −0 と出さない）
            let c = q.filled && self.center(q.p);
            if self.region {
                if self.scene.place([q.p[0], q.p[1], 0.0], self.delta) != Place::Boundary {
                    continue;
                }
                for k in &mut q.kinds {
                    if *k == END {
                        *k = CORNER;
                    }
                }
                q.kinds.sort_unstable();
                q.kinds.dedup();
                q.filled = c;
                out.push(q);
                continue;
            }
            let sides = if q.kinds.contains(&END) { self.probe.sides([q.p[0], q.p[1]]) } else { [None, None] };
            let side_in = sides.map(|s| s.is_some_and(|s| self.member_on_curve(s)));
            // 曲線の中での位置: 点と両隣が全部入れば内点、全部入らなければ外点、混ざれば境界点（端点）
            let boundary = !(c && side_in[0] && side_in[1]) && (c || side_in[0] || side_in[1]);
            let mut kinds = Vec::with_capacity(q.kinds.len());
            for &k in &q.kinds {
                if k == END {
                    if boundary {
                        // 両隣とも入らず点だけ入る（範囲の境目に曲線が接するだけの点）は、孤立した点
                        kinds.push(if c && !side_in[0] && !side_in[1] { ISOLATED } else { END });
                    }
                } else if c {
                    kinds.push(k);
                }
            }
            // 定義域の縁の ● の端点が軸の上なら、零点・切片（√x の原点。符号が変わらないので零点の道では見つからない）。
            // 曲線が軸の上に続く（floor(x) の [0, 1)）なら付けない
            if q.edge && c && kinds.contains(&END) {
                let leaves = |k: usize| sides.iter().flatten().any(|s| snap(s[k], size) != 0.0);
                match self.explicit {
                    Some(a) => {
                        if q.p[a] == 0.0 && leaves(a) {
                            kinds.push(ZERO);
                        }
                    }
                    None => {
                        if q.p[1] == 0.0 && leaves(1) {
                            kinds.push(XINT);
                        }
                        if q.p[0] == 0.0 && leaves(0) {
                            kinds.push(YINT);
                        }
                    }
                }
            }
            if kinds.is_empty() {
                continue;
            }
            kinds.sort_unstable();
            kinds.dedup();
            q.kinds = kinds;
            q.filled = c;
            out.push(q);
        }
        out
    }
}

/// 定義域の縁と跳び（D25）: γ(t)（陽関数は γ(x) = (x, f(x))）の t を 2,000 等分して、値がある所と無い所の境・値が跳ぶ所を
/// 二分法（64 回。浮動小数点の隣どうしまで）で詰め、片側の極限の点を端点（種類 14、`edge`）にする。挟んだ区間の t は BD2 と同じく
/// 簡単な数へ寄せる（[`boundary::snap_between`]。陽関数の横の座標が 0・1 ちょうどになる）。
/// その t で γ が定義されて端の点と同じなら塗り ●、そうでなければ ○（陽関数では、この後の BD1 の所属も同じ答えになる。
/// 媒介変数の曲線は像なので、BD1 の式では決められない）。
/// 値が R の大きさの 10 倍より遠い端（極へ発散する切れ目 `1/x`）は捨てる。t の範囲の両端は候補にしない（R の端・媒介変数の両端は別の道）
pub fn domain_ends(pc: &ParamCurve, params: &Params, rbox: [f64; 4]) -> Vec<Poi> {
    let (t0, t1) = pc.range;
    if !(t0.is_finite() && t1.is_finite() && t1 > t0) {
        return Vec::new();
    }
    let var = pc.var.as_str();
    let c = |e: &Expr| Program::compile_with(e, &[var], params).ok();
    let (Some(xp), Some(yp)) = (c(&pc.comps[0]), c(&pc.comps[1])) else { return Vec::new() };
    // 媒介変数そのものの成分（陽関数の横の座標）。端点のその座標は、寄せた t にする
    let ident: [bool; 2] = [0, 1].map(|k| matches!(&pc.comps[k], Expr::Var(v) if v == var));
    let n = EDGE_STEPS;
    let span = t1 - t0;
    let ts: Vec<f64> = (0..=n).map(|i| if i == n { t1 } else { t0 + span * i as f64 / n as f64 }).collect();
    let gam = |ts: &[f64]| -> Vec<P2> { eval1(&xp, ts).into_iter().zip(eval1(&yp, ts)).map(|(a, b)| [a, b]).collect() };
    let fin = |q: &P2| q[0].is_finite() && q[1].is_finite();
    let dist = |a: &P2, b: &P2| (a[0] - b[0]).hypot(a[1] - b[1]);
    let g = gam(&ts);
    let size = (rbox[1] - rbox[0]).max(rbox[3] - rbox[2]);
    let d: Vec<f64> = (0..n).map(|i| if fin(&g[i]) && fin(&g[i + 1]) { dist(&g[i], &g[i + 1]) } else { f64::NAN }).collect();
    // (有限な側の t, もう片側の t)
    let mut edges: Vec<(f64, f64)> = Vec::new();
    let mut jumps: Vec<(f64, f64)> = Vec::new();
    for i in 0..n {
        match (fin(&g[i]), fin(&g[i + 1])) {
            (true, false) => edges.push((ts[i], ts[i + 1])),
            (false, true) => edges.push((ts[i + 1], ts[i])),
            (true, true) => {
                // 隣の区間より 4 倍以上大きく動く区間（跳びの候補。なめらかな所は、二分法で差が 0 に近づくので捨てられる）
                let nb = |j: Option<usize>| j.and_then(|j| d.get(j)).copied().filter(|v| v.is_finite()).unwrap_or(0.0);
                let around = nb(i.checked_sub(1)).max(nb(Some(i + 1)));
                if d[i] > 1e-9 * size && d[i] > 4.0 * around {
                    jumps.push((ts[i], ts[i + 1]));
                }
            }
            _ => {}
        }
    }
    const MAX: usize = 4 * EDGE_STEPS;
    edges.truncate(MAX);
    jumps.truncate(MAX);
    // 値がある所と無い所の境（全部の区間をまとめて計算する）
    let (mut ea, mut eb): (Vec<f64>, Vec<f64>) = edges.iter().copied().unzip();
    for _ in 0..64 {
        let mids: Vec<f64> = ea.iter().zip(&eb).map(|(a, b)| 0.5 * (a + b)).collect();
        let gm = gam(&mids);
        for k in 0..mids.len() {
            if mids[k] == ea[k] || mids[k] == eb[k] {
                continue;
            }
            if fin(&gm[k]) {
                ea[k] = mids[k];
            } else {
                eb[k] = mids[k];
            }
        }
    }
    // 跳び: 差の大きいほうの半分を残す（なめらかなら差は 0 に近づく）
    let (mut ja, mut jb): (Vec<f64>, Vec<f64>) = jumps.iter().copied().unzip();
    let (mut ga, mut gb) = (gam(&ja), gam(&jb));
    let mut alive = vec![true; ja.len()];
    for _ in 0..64 {
        let mids: Vec<f64> = ja.iter().zip(&jb).map(|(a, b)| 0.5 * (a + b)).collect();
        let gm = gam(&mids);
        for k in 0..mids.len() {
            if !alive[k] || mids[k] == ja[k] || mids[k] == jb[k] {
                continue;
            }
            if !fin(&gm[k]) {
                alive[k] = false; // 間に値の無い所（1 点だけ値の無い所・極のちょうど上）。値の無い所の境は上の道で拾う
                continue;
            }
            if dist(&ga[k], &gm[k]) >= dist(&gm[k], &gb[k]) {
                jb[k] = mids[k];
                gb[k] = gm[k];
            } else {
                ja[k] = mids[k];
                ga[k] = gm[k];
            }
        }
    }
    let center = [(rbox[0] + rbox[1]) / 2.0, (rbox[2] + rbox[3]) / 2.0];
    let far = |q: &P2| (q[0] - center[0]).abs() > 10.0 * size || (q[1] - center[1]).abs() > 10.0 * size;
    let tol = 1e-9 * size;
    let mut out = Vec::new();
    let mut push = |t: f64, q: P2, filled: bool| {
        let mut q = q;
        for k in 0..2 {
            if ident[k] {
                q[k] = t;
            }
        }
        if fin(&q) && !far(&q) {
            out.push(Poi { p: [snap(q[0], size), snap(q[1], size), 0.0], kinds: vec![END], filled, partners: Vec::new(), edge: true });
        }
    };
    for k in 0..ea.len() {
        let t = boundary::snap_between(ea[k], eb[k], span);
        let at = gam(&[t])[0];
        if fin(&at) {
            push(t, at, true);
        } else {
            push(t, gam(&[ea[k]])[0], false);
        }
    }
    for k in 0..ja.len() {
        if !alive[k] || !(dist(&ga[k], &gb[k]) > 1e-6 * size) {
            continue;
        }
        let t = boundary::snap_between(ja[k], jb[k], span);
        let at = gam(&[t])[0];
        for side in [ga[k], gb[k]] {
            let mut s = side;
            for j in 0..2 {
                if ident[j] {
                    s[j] = t;
                }
            }
            push(t, side, fin(&at) && dist(&at, &s) <= tol);
        }
    }
    out
}

/// 領域の境界の原子 g（変数は表示中の 3 つの座標の名前。縦の座標は 0 を入れる）の 0 の線を、曲線の形にする。
/// 2D の縦の座標（y）について 1 次（∂g/∂y が 0 でない定数）なら陽関数 y = f(x) にして、f も返す（D27: 陽関数の名前で点を出す）
pub fn boundary_curve(g: &Expr, shown: &[String; 3], d: &[f64; 6], params: &Params) -> (Curve, Option<Expr>) {
    let g0 = g.substitute(&|v: &str| (v == shown[2]).then_some(Expr::Num(0.0)));
    let implicit = Some((g0.clone(), [shown[0].clone(), shown[1].clone()]));
    let slope = crate::diff::diff(&g0, &shown[1]).ok().filter(|dy| !shown.iter().any(|v| dy.uses_var(v))).and_then(|dy| {
        let p = Program::compile_with(&dy, &[], params).ok()?;
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        let c = as_real(o[0]);
        (c.is_finite() && c != 0.0).then_some(c)
    });
    let Some(c) = slope else { return (Curve { implicit, param: None }, None) };
    // g = c y + g(x, 0) なので y = −g(x, 0)/c
    let rest = g0.substitute(&|v: &str| (v == shown[1]).then_some(Expr::Num(0.0)));
    let f = if c == 1.0 {
        Expr::Neg(Box::new(rest))
    } else if c == -1.0 {
        rest
    } else {
        Expr::Neg(Box::new(Expr::Bin(BinOp::Div, Box::new(rest), Box::new(Expr::Num(c)))))
    };
    let param = ParamCurve { comps: [Expr::Var(shown[0].clone()), f.clone()], var: shown[0].clone(), range: (d[0], d[1]) };
    (Curve { implicit, param: Some(param) }, Some(f))
}
