//! 包絡線と、通過領域の境目（`docs/plan-locus-complex-integral.md` の L6）。
//!
//! 族 F(x, y, a) = 0 を、x, y の多項式で、係数が a の有理式・三角関数・指数関数のもの（L4 と同じ置き換えの文字 u）とみて、
//! 分母 L(u) を払った多項式 N(u, x, y) にする（[`Family`]）。
//! - 包絡線（直線でない族。直線の族は `locus.rs` が接点の軌跡にする）: N = 0 と ∂N/∂u = 0 から u を消す
//!   （L4 と同じ辞書式順序のグレブナー基底。分母が 0 の所はラビノビッチの変数 w で除く）。[`envelope_equation`]
//! - 通過領域 ∃a ∈ [a₀, a₁], F(x, y, a) = 0: 点 p が入るのは、N(u; p) が a の範囲に当たる u の範囲（[`Piece`]）のどこかで 0 に
//!   なるとき。多項式は連続なので「範囲の端と、範囲の中の ∂N/∂u = 0 の点での値の 最小 ≤ 0 ≤ 最大」と同じ（等分点の近似ではない）。
//!   この判定は、境目が包絡線の a が範囲に入る部分と、端の曲線 F(x, y, a₀) = 0・F(x, y, a₁) = 0 の和に含まれることを、
//!   式を作らずにそのまま使う形。領域は格子の三角形ごとに、入る・入らないの変わる辺を二分法で詰めて塗り、境目の線もその点を結ぶ（[`Sweep::region`]）

use super::{converter, coords_only, equation_of, normalize, scaled, CPoly, Equation, Mode, RatFn, ELIMINATE_WORK, T5};
use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{self, Poly as UPoly};
use crate::exact::Budget;
use crate::mesh::Mesh;
use crate::parser::{BinOp, Expr};
use dashu::base::BitTest;
use std::collections::HashMap;

/// x, y の多項式で、係数が u の有理関数（x の指数, y の指数）
type XY = Vec<([u16; 2], RatFn)>;

/// x, y の次数の上限（族の式としては十分。大きい式で格子の計算が重くならないように）
const MAX_XY: u16 = 12;

const NOT_POLY: &str = "包絡線・通過領域を正確に求めるのは、x, y の多項式（係数は動かす文字の式）の族だけです";

fn xy_add(a: &XY, b: &XY, neg: bool) -> Option<XY> {
    let mut out = a.clone();
    for (m, c) in b {
        let c = if neg { c.neg() } else { c.clone() };
        match out.iter_mut().find(|t| t.0 == *m) {
            Some(t) => t.1 = t.1.add(&c)?,
            None => out.push((*m, c)),
        }
    }
    out.retain(|t| !t.1.num.is_zero());
    Some(out)
}

fn xy_mul(a: &XY, b: &XY) -> Option<XY> {
    let mut out: XY = Vec::new();
    for (ma, ca) in a {
        for (mb, cb) in b {
            let m = [ma[0] + mb[0], ma[1] + mb[1]];
            if m[0] + m[1] > MAX_XY {
                return None;
            }
            out = xy_add(&out, &vec![(m, ca.mul(cb)?)], false)?;
        }
    }
    Some(out)
}

/// 式を x, y の多項式（係数は u の有理関数）にする。`names` は横・縦の座標の名前
fn to_xy(cv: &super::Convert, names: [&str; 2], e: &Expr) -> Result<XY, String> {
    let big = || "式の次数が高すぎるので、正確には求められません".to_string();
    if !names.iter().any(|n| e.uses_var(n)) {
        let c = cv.to_fn(e)?;
        return Ok(if c.num.is_zero() { Vec::new() } else { vec![([0, 0], c)] });
    }
    match e {
        Expr::Var(n) if n == names[0] => Ok(vec![([1, 0], RatFn::constant(Rat::ONE))]),
        Expr::Var(_) => Ok(vec![([0, 1], RatFn::constant(Rat::ONE))]),
        Expr::Neg(a) => Ok(to_xy(cv, names, a)?.into_iter().map(|(m, c)| (m, c.neg())).collect()),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add | BinOp::Sub => xy_add(&to_xy(cv, names, a)?, &to_xy(cv, names, b)?, *op == BinOp::Sub).ok_or_else(big),
            BinOp::Mul => xy_mul(&to_xy(cv, names, a)?, &to_xy(cv, names, b)?).ok_or_else(big),
            BinOp::Div => {
                if names.iter().any(|n| b.uses_var(n)) {
                    return Err(NOT_POLY.into());
                }
                let d = cv.to_fn(b)?;
                to_xy(cv, names, a)?.into_iter().map(|(m, c)| c.div(&d).map(|c| (m, c))).collect::<Option<XY>>().ok_or_else(big)
            }
            BinOp::Pow => {
                let n = cv.integer(b).filter(|n| (0..=MAX_XY as i64).contains(n)).ok_or_else(|| NOT_POLY.to_string())?;
                let base = to_xy(cv, names, a)?;
                let mut r: XY = vec![([0, 0], RatFn::constant(Rat::ONE))];
                for _ in 0..n {
                    r = xy_mul(&r, &base).ok_or_else(big)?;
                }
                Ok(r)
            }
        },
        _ => Err(NOT_POLY.into()),
    }
}

/// 族 F(x, y, a) = N(u, x, y) / L(u)（u は L4 の置き換えの文字）
pub struct Family {
    /// N の項（[u, x, y] の指数と整数の係数）
    terms: Vec<([u16; 3], Int)>,
    /// 分母 L(u)（モニック）
    den: UPoly,
    mode: Mode,
    /// 基本の周波数 g（三角関数は u = tan(g a / 2)、指数関数は u = e^{g a}）
    base: f64,
    /// 数値で計算する形: u の次数ごとの (x の指数, y の指数, 係数)。係数は全体を 2 のべきで割ってある
    coef: Vec<Vec<(i32, i32, f64)>>,
    /// v = 1/u で書き直した多項式の次数 max(deg_u N, deg L)（u = ∞ の所の値も正しく出る）
    deg: usize,
}

impl Family {
    /// 族の式 `g`（= 0 の左辺。展開した後）、動かす文字 `var`、横・縦の座標の名前 `names`、パラメータの値 `params`
    pub fn new(g: &Expr, var: &str, names: [&str; 2], params: &Params) -> Result<Family, String> {
        if !g.uses_var(var) {
            return Err(format!("族の式が {var} を使っていません"));
        }
        if !names.iter().any(|n| g.uses_var(n)) {
            return Err(format!("族の式が {}, {} を使っていません", names[0], names[1]));
        }
        let cv = converter(std::slice::from_ref(g), var, params)?;
        let xy = to_xy(&cv, names, g)?;
        let (mode, base) = (cv.mode.unwrap_or(Mode::Plain), cv.base.to_f64().value());
        // 分母の最小公倍数 L と、分母を払った係数
        let mut den = UPoly::constant(Rat::ONE);
        for (_, c) in &xy {
            let g = poly::gcd(&den, &c.den);
            den = den.mul(&c.den).divrem(&g).0;
        }
        let parts: Vec<([u16; 2], UPoly)> = xy.iter().map(|(m, c)| (*m, c.num.mul(&den.divrem(&c.den).0))).collect();
        let scale = Rat::from(super::den_lcm(&parts.iter().map(|p| &p.1).collect::<Vec<_>>()));
        let mut terms = Vec::new();
        for (m, p) in &parts {
            for (k, c) in p.0.iter().enumerate() {
                if !c.is_zero() {
                    terms.push(([k as u16, m[0], m[1]], num::as_int(&(c.clone() * &scale)).ok_or_else(|| NOT_POLY.to_string())?));
                }
            }
        }
        if !terms.iter().any(|t| t.0[0] > 0) {
            return Err(format!("族の式が {var} によりません"));
        }
        let top = terms.iter().map(|t| t.1.bit_len()).max().unwrap_or(0).saturating_sub(60);
        let deg_n = terms.iter().map(|t| t.0[0] as usize).max().unwrap_or(0);
        let mut coef = vec![Vec::new(); deg_n + 1];
        for (m, c) in &terms {
            coef[m[0] as usize].push((m[1] as i32, m[2] as i32, scaled(c, top)));
        }
        let deg = deg_n.max(den.deg().max(0) as usize);
        Ok(Family { terms, den, mode, base, coef, deg })
    }

    /// 点 (x, y) での N の u の係数（低い次数から）
    fn u_coeffs(&self, x: f64, y: f64) -> Vec<f64> {
        let mut out = vec![0.0; self.deg + 1];
        self.u_coeffs_into(x, y, &mut out);
        out
    }

    /// [`Family::u_coeffs`] を `out`（長さ deg + 1）に書く
    fn u_coeffs_into(&self, x: f64, y: f64, out: &mut [f64]) {
        out.iter_mut().for_each(|v| *v = 0.0);
        for (k, ts) in self.coef.iter().enumerate() {
            out[k] = ts.iter().map(|&(i, j, c)| c * x.powi(i) * y.powi(j)).sum();
        }
    }

    /// a の範囲 [lo, hi]（有限）に当たる u（か v = 1/u）の範囲
    fn pieces(&self, lo: f64, hi: f64) -> Option<Vec<Piece>> {
        if !(lo.is_finite() && hi.is_finite() && lo <= hi) {
            return None;
        }
        Some(match self.mode {
            Mode::Plain => vec![Piece { rev: false, lo, hi }],
            Mode::Exp => {
                let (p, q) = ((self.base * lo).exp(), (self.base * hi).exp());
                vec![Piece { rev: false, lo: p.min(q), hi: p.max(q) }]
            }
            Mode::Trig => {
                let (p, q) = (self.base * lo, self.base * hi);
                trig_pieces(p.min(q), p.max(q))
            }
        })
    }
}

/// u（`rev` なら v = 1/u）の閉区間
#[derive(Clone, Copy, Debug)]
struct Piece {
    rev: bool,
    lo: f64,
    hi: f64,
}

/// θ の範囲 [t0, t1]（u = tan(θ/2)）を、|τ| ≤ π/2 の所は u ∈ [−1, 1] の区間、|τ| ≥ π/2 の所は v = cot(τ/2) ∈ [−1, 1] の区間にする
/// （τ は θ を (−π, π] に移したもの。τ = π が u = ∞ で、v = 0）
fn trig_pieces(t0: f64, t1: f64) -> Vec<Piece> {
    use std::f64::consts::{FRAC_PI_2, PI};
    if t1 - t0 >= 2.0 * PI {
        return vec![Piece { rev: false, lo: -1.0, hi: 1.0 }, Piece { rev: true, lo: -1.0, hi: 1.0 }];
    }
    let s = t0 - 2.0 * PI * (t0 / (2.0 * PI)).round();
    let e = s + (t1 - t0);
    let arcs = if e > PI { vec![(s, PI), (-PI, e - 2.0 * PI)] } else { vec![(s, e)] };
    let cot = |x: f64| x.cos() / x.sin();
    let mut out = Vec::new();
    for (a, b) in arcs {
        for (lo, hi, rev) in [(-PI, -FRAC_PI_2, true), (-FRAC_PI_2, FRAC_PI_2, false), (FRAC_PI_2, PI, true)] {
            let (p, q) = (a.max(lo), b.min(hi));
            if p > q {
                continue;
            }
            out.push(if rev {
                // cot は (−π/2, 0)・(0, π/2) で減る
                Piece { rev: true, lo: cot(q / 2.0).clamp(-1.0, 1.0), hi: cot(p / 2.0).clamp(-1.0, 1.0) }
            } else {
                Piece { rev: false, lo: (p / 2.0).tan(), hi: (q / 2.0).tan() }
            });
        }
    }
    out
}

fn eval1(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, &a| acc * x + a)
}

/// 多項式 c（低い次数から）が [lo, hi] で 0 になるか（端と、中の極値での値の 最小 ≤ 0 ≤ 最大）
fn has_root(c: &[f64], lo: f64, hi: f64) -> bool {
    let (fa, fb) = (eval1(c, lo), eval1(c, hi));
    if !(fa.is_finite() && fb.is_finite()) {
        return false;
    }
    if fa == 0.0 || fb == 0.0 || (fa < 0.0) != (fb < 0.0) {
        return true;
    }
    // 2 次以下（直線の族など、よくある形）は、頂点だけを見る（根を探す関数の割り当てを避けて速く）
    let deg = c.iter().rposition(|v| *v != 0.0).unwrap_or(0);
    if deg <= 1 {
        return false;
    }
    if deg == 2 {
        let r = -c[1] / (2.0 * c[2]);
        if !(r > lo && r < hi) {
            return false;
        }
        let v = eval1(c, r);
        return v == 0.0 || (v < 0.0) != (fa < 0.0);
    }
    let d: Vec<f64> = (1..c.len()).map(|i| i as f64 * c[i]).collect();
    crate::groebner::real_roots(&d).into_iter().filter(|r| *r > lo && *r < hi).any(|r| {
        let v = eval1(c, r);
        v == 0.0 || (v < 0.0) != (fa < 0.0)
    })
}

/// 通過領域 ∃a ∈ [a₀, a₁], F(x, y, a) = 0（2D）
pub struct Sweep {
    fam: Family,
    pieces: Vec<Piece>,
}

impl Sweep {
    /// 族の式 `g`（= 0 の左辺）と範囲。多項式の族でない・範囲が有限でないなら、理由
    pub fn new(g: &Expr, var: &str, names: [&str; 2], params: &Params, range: (f64, f64)) -> Result<Sweep, String> {
        let fam = Family::new(g, var, names, params)?;
        let pieces = fam.pieces(range.0, range.1).ok_or_else(|| "範囲が有限でないので、正確には求められません".to_string())?;
        Ok(Sweep { fam, pieces })
    }

    /// 点 (x, y) を通る族の曲線が、範囲の中にあるか
    pub fn contains(&self, x: f64, y: f64) -> bool {
        // 係数は次数 7 まで手元の配列に（割り当てを避ける）
        let mut buf = [0.0f64; 8];
        let mut rbuf = [0.0f64; 8];
        let big;
        let c: &[f64] = if self.fam.deg < 8 {
            self.fam.u_coeffs_into(x, y, &mut buf[..=self.fam.deg]);
            &buf[..=self.fam.deg]
        } else {
            big = self.fam.u_coeffs(x, y);
            &big
        };
        if c.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let rev_big: Vec<f64>;
        let rev: &[f64] = if c.len() <= 8 {
            for (k, v) in c.iter().rev().enumerate() {
                rbuf[k] = *v;
            }
            &rbuf[..c.len()]
        } else {
            rev_big = c.iter().rev().copied().collect();
            &rev_big
        };
        self.pieces.iter().any(|p| has_root(if p.rev { rev } else { c }, p.lo, p.hi))
    }

    /// 横 `x`・縦 `y` の範囲を n × n のマスに分け、領域の塗り（縦 0 の平面の三角形）と境目の線（(x, y, 0) の並び。NaN の組で区切る）。
    /// 入る点と入らない点を結ぶ辺の上の境目の点は、二分法を `iters` 回して詰める
    /// 境目の線は、隣り合う 2 点の間の本当の境目が線分から表示範囲の幅の 10⁻⁴ より離れていれば、間の点を `depth` 段まで足す
    /// （境目の角（包絡線と端の直線の継ぎ目）が、格子の 1 マスの分だけ丸まらないように）
    pub fn region(&self, x: (f64, f64), y: (f64, f64), n: usize, iters: usize, depth: usize) -> (Mesh, Vec<f32>) {
        let n = n.max(2);
        let m = n + 1;
        let pt = |k: usize| [x.0 + (x.1 - x.0) * (k % m) as f64 / n as f64, y.0 + (y.1 - y.0) * (k / m) as f64 / n as f64];
        let inside: Vec<bool> = (0..m * m).map(|k| {
            let p = pt(k);
            self.contains(p[0], p[1])
        }).collect();
        let mut mesh = Mesh::default();
        let mut grid_vertex: Vec<u32> = vec![u32::MAX; m * m];
        let mut cross_vertex: HashMap<(usize, usize), u32> = HashMap::new();
        let mut cross_at: HashMap<(usize, usize), [f64; 2]> = HashMap::new();
        let mut segments: Vec<[(usize, usize); 2]> = Vec::new();
        for j in 0..n {
            for i in 0..n {
                let (a, b, c, d) = (j * m + i, j * m + i + 1, (j + 1) * m + i, (j + 1) * m + i + 1);
                for tri in [[a, b, d], [a, d, c]] {
                    let count = tri.iter().filter(|&&k| inside[k]).count();
                    if count == 0 {
                        continue;
                    }
                    let mut poly: Vec<u32> = Vec::with_capacity(4);
                    let mut keys: Vec<(usize, usize)> = Vec::with_capacity(2);
                    for e in 0..3 {
                        let (p, q) = (tri[e], tri[(e + 1) % 3]);
                        if inside[p] {
                            if grid_vertex[p] == u32::MAX {
                                let v = pt(p);
                                grid_vertex[p] = push(&mut mesh, v);
                            }
                            poly.push(grid_vertex[p]);
                        }
                        if inside[p] != inside[q] {
                            let key = (p.min(q), p.max(q));
                            let v = match cross_vertex.get(&key) {
                                Some(&v) => v,
                                None => {
                                    let (inn, out) = if inside[p] { (pt(p), pt(q)) } else { (pt(q), pt(p)) };
                                    let at = self.bisect(inn, out, iters);
                                    let v = push(&mut mesh, at);
                                    cross_vertex.insert(key, v);
                                    cross_at.insert(key, at);
                                    v
                                }
                            };
                            poly.push(v);
                            keys.push(key);
                        }
                    }
                    for k in 1..poly.len().saturating_sub(1) {
                        let t = [poly[0], poly[k], poly[k + 1]];
                        // 境目の点が格子の点に重なると、面積の無い三角形になる（描かない）
                        let v = |i: u32| [mesh.positions[3 * i as usize], mesh.positions[3 * i as usize + 1]];
                        let (p0, p1, p2) = (v(t[0]), v(t[1]), v(t[2]));
                        if (p1[0] - p0[0]) * (p2[1] - p0[1]) != (p1[1] - p0[1]) * (p2[0] - p0[0]) {
                            mesh.indices.extend_from_slice(&t);
                        }
                    }
                    if let [k0, k1] = keys.as_slice() {
                        segments.push([*k0, *k1]);
                    }
                }
            }
        }
        mesh.normals = (0..mesh.positions.len() / 3).flat_map(|_| [0.0f32, 0.0, 1.0]).collect();
        let tol = 1e-4 * (x.1 - x.0).abs().max((y.1 - y.0).abs());
        let between = |p: [f64; 2], q: [f64; 2]| {
            let mut out = Vec::new();
            self.refine(p, q, depth, iters, tol, &mut out);
            out
        };
        (mesh, chain(&segments, &cross_at, &between))
    }

    /// 境目の点 p・q の間の本当の境目の点を、線分の中点から垂直に二分法で探す。線分から `tol` より離れていれば足し、両側をくり返す
    fn refine(&self, p: [f64; 2], q: [f64; 2], depth: usize, iters: usize, tol: f64, out: &mut Vec<[f64; 2]>) {
        if depth == 0 {
            return;
        }
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let len = dx.hypot(dy);
        if !(len > tol) {
            return;
        }
        let m = [0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1])];
        let nrm = [-dy / len, dx / len];
        let s = self.contains(m[0], m[1]);
        // 探す幅は線分の長さの半分（隣の別の境目を拾わないように）
        let h = 0.5 * len;
        let Some(r) = [h, -h].iter().map(|&t| [m[0] + t * nrm[0], m[1] + t * nrm[1]]).find(|r| self.contains(r[0], r[1]) != s) else { return };
        let b = if s { self.bisect(m, r, iters) } else { self.bisect(r, m, iters) };
        if (b[0] - m[0]).hypot(b[1] - m[1]) <= tol {
            return;
        }
        self.refine(p, b, depth - 1, iters, tol, out);
        out.push(b);
        self.refine(b, q, depth - 1, iters, tol, out);
    }

    /// 入る点 `inn` と入らない点 `out` の間の境目を二分法で詰める
    fn bisect(&self, mut inn: [f64; 2], mut out: [f64; 2], iters: usize) -> [f64; 2] {
        for _ in 0..iters {
            let mid = [0.5 * (inn[0] + out[0]), 0.5 * (inn[1] + out[1])];
            if mid == inn || mid == out {
                break;
            }
            if self.contains(mid[0], mid[1]) {
                inn = mid;
            } else {
                out = mid;
            }
        }
        [0.5 * (inn[0] + out[0]), 0.5 * (inn[1] + out[1])]
    }
}

fn push(mesh: &mut Mesh, p: [f64; 2]) -> u32 {
    let k = (mesh.positions.len() / 3) as u32;
    mesh.positions.extend_from_slice(&crate::origin::xy32(p[0], p[1]));
    k
}

/// 線分（境目の点の鍵の組）を、つながった折れ線にする（(x, y, 0) の並び、NaN の組で区切る）
/// 線分の間には `between`（[`Sweep::refine`] で足した点）を入れる
fn chain(segments: &[[(usize, usize); 2]], at: &HashMap<(usize, usize), [f64; 2]>, between: &dyn Fn([f64; 2], [f64; 2]) -> Vec<[f64; 2]>) -> Vec<f32> {
    let mut by_key: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (s, seg) in segments.iter().enumerate() {
        for k in seg {
            by_key.entry(*k).or_default().push(s);
        }
    }
    let mut used = vec![false; segments.len()];
    let mut out: Vec<f32> = Vec::new();
    let emit = |line: &[(usize, usize)], out: &mut Vec<f32>| {
        if !out.is_empty() {
            out.extend_from_slice(&[f32::NAN; 3]);
        }
        for (j, k) in line.iter().enumerate() {
            let p = at[k];
            if j > 0 {
                for r in between(at[&line[j - 1]], p) {
                    out.extend_from_slice(&crate::origin::xy32(r[0], r[1]));
                }
            }
            out.extend_from_slice(&crate::origin::xy32(p[0], p[1]));
        }
    };
    // 端（つながる線分が 1 本の点）から始めて、それから輪
    let mut starts: Vec<usize> = (0..segments.len()).filter(|&s| segments[s].iter().any(|k| by_key[k].len() == 1)).collect();
    starts.extend(0..segments.len());
    for s0 in starts {
        if used[s0] {
            continue;
        }
        used[s0] = true;
        let [k0, k1] = segments[s0];
        // 端の点から始める
        let (first, mut cur) = if by_key[&k1].len() == 1 && by_key[&k0].len() != 1 { (k1, k0) } else { (k0, k1) };
        let mut line = vec![first, cur];
        loop {
            let next = by_key[&cur].iter().copied().find(|&s| !used[s]);
            let Some(s) = next else { break };
            used[s] = true;
            cur = if segments[s][0] == cur { segments[s][1] } else { segments[s][0] };
            line.push(cur);
        }
        emit(&line, &mut out);
    }
    out
}

/// 直線でない族の包絡線: N = 0 と ∂N/∂u = 0（と、分母が 0 でない条件）から u を消した多項式。
/// 曲線にならない（点だけ・平面全体）・重なった因子がある・計算が大きすぎるときは、理由
pub fn envelope_equation(fam: &Family, deadline: f64) -> Result<Equation, String> {
    let n5: T5 = fam.terms.iter().map(|(m, c)| ([0, m[0], m[1], m[2], 0], c.clone())).collect();
    let nu: T5 = fam.terms.iter().filter(|(m, _)| m[0] > 0).map(|(m, c)| ([0, m[0] - 1, m[1], m[2], 0], c.clone() * Int::from(m[0]))).collect();
    let mut ideal = vec![n5, nu];
    // 分母が 0 の所（指数関数は u = 0 も）を除く: w·L(u) − 1
    let l = if fam.mode == Mode::Exp { fam.den.mul(&UPoly::x()) } else { fam.den.clone() };
    if l.deg() > 0 {
        let scale = Rat::from(super::den_lcm(&[&l]));
        let mut t: T5 = l.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(j, c)| ([1, j as u16, 0, 0, 0], num::as_int(&(c.clone() * &scale)).unwrap())).collect();
        t.push(([0; 5], -num::as_int(&scale).unwrap()));
        ideal.push(t);
    }
    let basis = crate::groebner::reduced_basis(ideal, &Budget::new(ELIMINATE_WORK), deadline, 200)
        .ok_or_else(|| "計算が大きすぎるので、包絡線の方程式は求められません".to_string())?;
    let elim: Vec<CPoly> = basis.iter().filter_map(coords_only).map(normalize).collect();
    let f = match elim.as_slice() {
        [] => return Err("族の曲線が平面を覆うので、包絡線はありません".into()),
        [f] if f.iter().all(|t| t.0 == [0, 0, 0]) => return Err("族のどの 2 つの曲線も接しないので、包絡線はありません".into()),
        [f] => f.clone(),
        _ => return Err("包絡線が曲線になりません（点だけです）".into()),
    };
    if !squarefree(&f) {
        return Err("包絡線の方程式に重なった因子があるので、まだ描けません".into());
    }
    Ok(equation_of(vec![f], true, None))
}

/// 2 変数の多項式に重なった因子が無いか（横・縦の一方に一般の有理数を入れた 1 変数の多項式で確かめる）
fn squarefree(f: &CPoly) -> bool {
    for k in 0..2 {
        let v = Rat::from_parts_signed(Int::from(if k == 0 { 3 } else { -5 }), Int::from(if k == 0 { 7 } else { 11 }));
        let deg = f.iter().map(|t| t.0[1 - k]).max().unwrap_or(0) as usize;
        if deg == 0 {
            continue;
        }
        let mut c = vec![Rat::ZERO; deg + 1];
        for (m, a) in f {
            let mut t = Rat::from(a.clone());
            for _ in 0..m[k] {
                t = t * &v;
            }
            c[m[1 - k] as usize] += t;
        }
        let p = UPoly::new(c);
        if p.deg() >= 1 && poly::gcd(&p, &p.deriv()).deg() > 0 {
            return false;
        }
    }
    true
}

/// 多項式（座標の指数と整数の係数）を、横・縦の座標 `names` の式にする（描く用。係数は f64）
pub fn poly_expr(f: &[([u16; 3], Int)], names: [&str; 2]) -> Expr {
    let top = f.iter().map(|t| t.1.bit_len()).max().unwrap_or(0).saturating_sub(60);
    let mut sum: Option<Expr> = None;
    for (m, c) in f {
        let mut term = Expr::Num(scaled(c, top));
        for (k, name) in names.iter().enumerate() {
            if m[k] > 0 {
                let v = Expr::Var((*name).to_string());
                let p = if m[k] == 1 { v } else { Expr::Bin(BinOp::Pow, Box::new(v), Box::new(Expr::Num(m[k] as f64))) };
                term = Expr::Bin(BinOp::Mul, Box::new(term), Box::new(p));
            }
        }
        sum = Some(match sum {
            None => term,
            Some(s) => Expr::Bin(BinOp::Add, Box::new(s), Box::new(term)),
        });
    }
    sum.unwrap_or(Expr::Num(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(src: &str) -> Family {
        let e = crate::parser::parse(src).unwrap();
        Family::new(&e, "a", ["x", "y"], &Params::new()).unwrap()
    }

    #[test]
    fn lines_sweep_region() {
        let e = crate::parser::parse("y - (2*a*x - a^2)").unwrap();
        let s = Sweep::new(&e, "a", ["x", "y"], &Params::new(), (0.0, 1.0)).unwrap();
        // 0 ≤ x ≤ 1 では min(0, 2x − 1) ≤ y ≤ x²
        assert!(s.contains(0.5, 0.2));
        assert!(!s.contains(0.5, 0.3));
        assert!(s.contains(0.25, -0.4));
        assert!(!s.contains(0.25, -0.6));
        // x < 0 では 2x − 1 ≤ y ≤ 0、x > 1 では 0 ≤ y ≤ 2x − 1
        assert!(s.contains(-1.0, -2.5) && !s.contains(-1.0, 0.1) && !s.contains(-1.0, -3.1));
        assert!(s.contains(2.0, 2.9) && !s.contains(2.0, 3.1) && !s.contains(2.0, -0.1));
    }

    #[test]
    fn trig_family_pieces() {
        // x cos a + y sin a = 1、0 ≤ a ≤ π/2: 単位円の 1/4 の外側の、2 本の接線の間
        let e = crate::parser::parse("x*cos(a) + y*sin(a) - 1").unwrap();
        let s = Sweep::new(&e, "a", ["x", "y"], &Params::new(), (0.0, std::f64::consts::FRAC_PI_2)).unwrap();
        assert!(s.contains(1.0, 1.0));
        assert!(!s.contains(0.5, 0.5));
        assert!(s.contains(-1.0, 1.0), "a = π/2 の直線 y = 1 の上");
        assert!(!s.contains(-1.0, 0.5));
        // a が 1 周すれば、単位円の外側全部
        let all = Sweep::new(&e, "a", ["x", "y"], &Params::new(), (0.0, 7.0)).unwrap();
        assert!(all.contains(-2.0, 0.1) && all.contains(-1.0, 0.0) && !all.contains(0.3, -0.2));
    }

    #[test]
    fn circles_envelope() {
        let eq = envelope_equation(&family("(x-a)^2 + y^2 - 1"), f64::INFINITY).unwrap();
        assert_eq!(eq.text, "y^2-1");
        // x cos a + y sin a = 1 は直線の族だが、消去でも単位円になる
        let eq = envelope_equation(&family("x*cos(a) + y*sin(a) - 1"), f64::INFINITY).unwrap();
        assert_eq!(eq.text, "x^2+y^2-1");
        // すべて原点を通る直線の族には包絡線が無い
        assert!(envelope_equation(&family("y - a*x"), f64::INFINITY).is_err());
    }
}

