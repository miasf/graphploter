//! 複素数の行の、枝を続けた値（文書 44 の CN7）。
//!
//! [`super::follow`] は値の集合の近さで続けるので、たまたま 2 つの値が重なる所（$(z-1)\sqrt z$ の $z=1$）でも止まる。ここでは、
//! 多価の関数の場所（√・ln・有理数乗・arcsin など）ごとに、**中身 u が枝分かれの値（√・ln なら 0 と ∞、arcsin なら ±1 と ∞）を回る様子**を追い、
//! 場所ごとの枝の番号を持つ。値はいつも「主値と番号」から計算するので、何周しても誤差がたまらない。
//!
//! 1 歩は、枝分かれの値までの隔たり $\lvert u-b\rvert$ の [`STEP`] 倍より $u$ が動かないときだけ信じる。端の値だけを比べると、$z^2$ のように
//! 飛んだ先でたまたま同じ値になる歩を見落とすので、両端での動く速さも見る。信じられなければ歩を半分にする。
//! 枝分かれの起きる点のすぐ近く（`near`）に来たら、そこで止める（別の枝へ黙って移らない）。
//!
//! 大文字の Log・Arg は主値のまま（番号を持たない）。

use super::{principal_roots, rational, root_of_unity, turn, Family, Gen, Kind, Scan};
use crate::contour::principal::argument;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::TAU;

const STEP: f64 = 0.2;
/// 速さを見る小さな歩（1 歩との比）
const PEEK: f64 = 1e-3;
/// 線分 1 本で値を計算する回数の上限
const BUDGET: usize = 40_000;
const ZERO: C = C::new(0.0, 0.0);
const ONE: C = C::new(1.0, 0.0);
const I: C = C::new(0.0, 1.0);

/// 多価の関数の場所の種類
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// $u^{p/q}$（√ は 1/2）
    Root(i64, i64),
    /// 有理数でない定数の累乗
    Power(C),
    /// 指数も動く累乗
    Turn,
    /// 枝の値が $s_jP+b_j+k\cdot$ 一定の数（対数・逆三角関数・逆双曲線関数）
    Shift(Func),
}

struct Spot {
    shape: Shape,
    /// 中身 u（内側の場所の値を使う）
    inner: Program,
    /// 指数（[`Shape::Turn`] だけ）
    power: Option<Program>,
    /// 中身 u から主値
    main: Program,
    /// 枝分かれの起きる u の値（∞ のほか）
    at: Vec<C>,
    gen: Option<Gen>,
    /// 中身に別の場所が無いときの、中身の式
    plain: Option<Expr>,
}

/// 式と、多価の関数の場所
pub struct Carrier {
    spots: Vec<Spot>,
    whole: Program,
}

/// 枝の番号 (k, j)。(0, 0) が主値。j は arcsin などの 2 通り（$P$ と $\pi-P$）のどちらか
pub type Sheet = (i64, usize);

/// 道の途中の様子
#[derive(Debug, Clone)]
pub struct State {
    pub z: C,
    /// 場所ごとの枝の番号
    pub sheets: Vec<Sheet>,
    inner: Vec<C>,
    value: Vec<C>,
}

/// 続けられなかった理由
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// 場所の中身が、枝分かれの値（∞ なら None）になる点の上か、すぐ近く
    Branch { spot: usize, value: Option<C> },
    /// 場所の中身が飛んでいる・値が無い
    Broken { spot: usize },
    /// 細かくしても決まらない
    Budget,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub at: C,
    pub why: Why,
}

fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

/// 負の実軸の上は、上の側（偏角 π）にそろえる
fn upper(u: C) -> C {
    C::new(u.re, if u.im == 0.0 { 0.0 } else { u.im })
}

fn columns_at(z: C, value: &[C]) -> Vec<f64> {
    let mut v = vec![z.re, z.im];
    v.extend(value.iter().flat_map(|w| [w.re, w.im]));
    v
}

fn eval(p: &Program, inputs: &[f64]) -> C {
    let cols: Vec<&[f64]> = inputs.iter().map(std::slice::from_ref).collect();
    let mut out = [ZERO];
    p.eval_batch(&cols, &mut out);
    out[0]
}

fn pair(re: &str, im: &str) -> Expr {
    let i_im = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var(im.into())));
    Expr::Bin(BinOp::Add, Box::new(Expr::Var(re.into())), Box::new(i_im))
}

/// 枝を持たない関数（続けた値を入れて、そのまま計算する）。Arg は、主値と決めてある関数
fn kept(f: Func) -> bool {
    use Func::*;
    matches!(f, Abs | Re | Im | Conj | Arg | Floor | Ceil | Round | Sign | Heaviside | Min | Max | Mod | Guard)
}

/// 式の中の多価の関数の場所を、内側から集める。中に場所があれば true
fn gather(e: &Expr, scan: &Scan, out: &mut Vec<(Expr, Family)>) -> Result<bool, String> {
    if matches!(e, Expr::Num(_) | Expr::Const(_) | Expr::Var(_)) || argument(e).is_some() || !scan.depends(e) {
        return Ok(false);
    }
    // 0 以上の実数の √・ln は、分かれない
    let size = |e: &Expr| matches!(e, Expr::Call(Func::Abs, _));
    let (inside, family) = match e {
        Expr::Neg(a) => (gather(a, scan, out)?, None),
        Expr::Bin(op, a, b) => {
            let inside = gather(a, scan, out)? | gather(b, scan, out)?;
            (inside, if *op == BinOp::Pow && !size(a) { scan.pow_rules(a, b) } else { None })
        }
        Expr::Call(f, args) => {
            let mut inside = false;
            for a in args {
                inside |= gather(a, scan, out)?;
            }
            match scan.kind(*f, args, e) {
                Kind::Site(_) if size(&args[0]) && matches!(f, Func::Sqrt | Func::Ln | Func::Log10) => (inside, None),
                Kind::Site(Family::Infinite(Gen::Lambert)) => return Err("W".into()),
                Kind::Site(family) => (inside, Some(family)),
                Kind::Plain => (inside, None),
                Kind::RuleLess(_) if kept(*f) || (*f == Func::Piece && !inside) => (inside, None),
                Kind::RuleLess(name) => return Err(name.into()),
            }
        }
        _ => return Err("この形の式".into()),
    };
    let Some(family) = family else { return Ok(inside) };
    if !out.iter().any(|(n, _)| n == e) {
        out.push((e.clone(), family));
    }
    Ok(true)
}

impl Carrier {
    /// 式 `e`（変数は実部 `vars[0]`・虚部 `vars[1]`）から。続け方の決まりの無い関数があれば、その名前を誤りにする
    pub fn new(e: &Expr, vars: [&str; 2], params: &Params) -> Result<Carrier, String> {
        let e = principal_roots(e);
        let scan = Scan { vars: &vars, params, sites: Vec::new() };
        let mut nodes = Vec::new();
        gather(&e, &scan, &mut nodes)?;
        let names: Vec<[String; 2]> = (0..nodes.len()).map(|k| [format!("#s{k}r"), format!("#s{k}i")]).collect();
        let swap = |e: &Expr, upto: usize| {
            e.rewrite(&|x| {
                if argument(x).is_some() {
                    return Some(x.clone());
                }
                nodes[..upto].iter().position(|(n, _)| n == x).map(|k| pair(&names[k][0], &names[k][1]))
            })
        };
        let columns = |upto: usize| -> Vec<&str> { vars.into_iter().chain(names[..upto].iter().flatten().map(String::as_str)).collect() };
        let u = pair("#ur", "#ui");
        let of_u = |e: &Expr| Program::compile_with(e, &["#ur", "#ui"], params);
        let mut spots = Vec::new();
        for (k, (node, family)) in nodes.iter().enumerate() {
            let gen = match family {
                Family::Infinite(g) => Some(*g),
                Family::Finite(_) => None,
            };
            let (inner, shape, main, power) = match node {
                Expr::Bin(BinOp::Pow, a, b) if gen == Some(Gen::Turn) => {
                    let main = Expr::Bin(BinOp::Pow, Box::new(u.clone()), Box::new(pair("#vr", "#vi")));
                    let main = Program::compile_with(&main, &["#ur", "#ui", "#vr", "#vi"], params)?;
                    (&**a, Shape::Turn, main, Some(Program::compile_with(&swap(b, k), &columns(k), params)?))
                }
                Expr::Bin(BinOp::Pow, a, b) => {
                    let c = scan.const_value(b).ok_or("この形の式")?;
                    let shape = rational(c.re).filter(|_| c.im == 0.0).map_or(Shape::Power(c), |(p, q)| Shape::Root(p, q));
                    (&**a, shape, of_u(&Expr::Bin(BinOp::Pow, Box::new(u.clone()), b.clone()))?, None)
                }
                Expr::Call(f, args) => {
                    let shape = if *f == Func::Sqrt { Shape::Root(1, 2) } else { Shape::Shift(*f) };
                    (&args[0], shape, of_u(&Expr::Call(*f, vec![u.clone()]))?, None)
                }
                _ => return Err("この形の式".into()),
            };
            let at = match shape {
                Shape::Shift(Func::Asin | Func::Acos | Func::Atanh | Func::Acosh) => vec![ONE, -ONE],
                Shape::Shift(Func::Atan | Func::Asinh) => vec![I, -I],
                _ => vec![ZERO],
            };
            let put = swap(inner, k);
            let plain = (put == *inner).then(|| inner.clone());
            spots.push(Spot { shape, inner: Program::compile_with(&put, &columns(k), params)?, power, main, at, gen, plain });
        }
        let whole = Program::compile_with(&swap(&e, nodes.len()), &columns(nodes.len()), params)?;
        Ok(Carrier { spots, whole })
    }

    /// 場所の種類（内側から）。空なら、どう動かしても主値のまま
    pub fn shapes(&self) -> Vec<Shape> {
        self.spots.iter().map(|s| s.shape).collect()
    }

    /// 枝分かれの起きる点を探す式（中身の式と、枝分かれの値）。中身に別の多価の関数がある場所は None
    pub fn sources(&self) -> Vec<Option<(Expr, Vec<C>)>> {
        self.spots.iter().map(|s| s.plain.clone().map(|e| (e, s.at.clone()))).collect()
    }

    /// 全部の場所を続けた、式の値
    pub fn value(&self, s: &State) -> C {
        eval(&self.whole, &columns_at(s.z, &s.value))
    }

    fn state(&self, z: C, sheet: impl Fn(usize, &Spot, C, &[f64]) -> Sheet) -> State {
        let mut s = State { z, sheets: Vec::new(), inner: Vec::new(), value: Vec::new() };
        for (k, spot) in self.spots.iter().enumerate() {
            let row = columns_at(z, &s.value);
            let u = upper(eval(&spot.inner, &row));
            let n = sheet(k, spot, u, &row);
            s.value.push(spot.on(u, n, &row));
            s.inner.push(u);
            s.sheets.push(n);
        }
        s
    }

    /// 点 z で、枝の番号を決めた様子（`sheets` に無い場所は主値）
    pub fn begin(&self, z: C, sheets: &[Sheet]) -> State {
        self.state(z, |k, _, _, _| sheets.get(k).copied().unwrap_or((0, 0)))
    }

    /// `from` のすぐ近くの点 z での様子（番号は、続くように選ぶ）
    fn place(&self, z: C, from: &State) -> State {
        self.state(z, |k, spot, u, row| spot.next(from.inner[k], u, from.sheets[k], from.value[k], row))
    }

    /// 場所の中身が枝分かれの値になる点が、`near` より近くにあるか
    pub fn close(&self, s: &State, near: f64) -> Option<Stop> {
        let d = (0.1 * near).max(1e-9 * s.z.norm()).max(1e-13);
        let around = [self.place(s.z + d, s), self.place(s.z + I * d, s)];
        for (k, spot) in self.spots.iter().enumerate() {
            let u = s.inner[k];
            if !finite(u) {
                return Some(Stop { at: s.z, why: Why::Broken { spot: k } });
            }
            // 正則でない中身もあるので、横と縦の動きの大きい方で
            let speed = around.iter().map(|m| (m.inner[k] - u).norm() / d).fold(0.0, f64::max);
            for &b in &spot.at {
                let gap = (u - b).norm();
                if gap <= 1e-15 * (u.norm() + b.norm()) {
                    return Some(Stop { at: s.z, why: Why::Branch { spot: k, value: Some(b) } });
                }
                if gap < near * speed {
                    let (at, value) = self.locate(s, k, b, near);
                    return Some(Stop { at, why: Why::Branch { spot: k, value } });
                }
            }
        }
        None
    }

    /// 枝分かれの起きる点の位置と、そこでの中身の値（∞ なら None）。u − b か 1/(u − b) の零点を、ニュートン法で
    fn locate(&self, s: &State, k: usize, b: C, near: f64) -> (C, Option<C>) {
        let d = 1e-5 * near.max(1e-12);
        for pole in [false, true] {
            let of = |m: &State| if pole { 1.0 / (m.inner[k] - b) } else { m.inner[k] - b };
            let mut m = s.clone();
            for _ in 0..80 {
                let q = of(&m);
                let step = q * 2.0 * d / (of(&self.place(m.z + d, &m)) - of(&self.place(m.z - d, &m)));
                if q == ZERO || (finite(step) && step.norm() <= 1e-9 * near) {
                    let at = if q == ZERO { m.z } else { m.z - step };
                    // 位置の丸めの誤差（1e-17 など）は、文に出さない
                    let tidy = |v: f64| if v.abs() <= 1e-6 * near { 0.0 } else { v };
                    return (C::new(tidy(at.re), tidy(at.im)), (!pole).then_some(b));
                }
                if !finite(step) || (m.z - step - s.z).norm() > 50.0 * near {
                    break;
                }
                m = self.place(m.z - step, &m);
            }
        }
        // 位置を詰められなくても、中身の大きさから、どちらの側かは言える
        (s.z, (s.inner[k].norm() < 1e6).then_some(b))
    }

    /// 線分 `s.z` → `to` に沿って続ける。止まったら、そこまでの様子と理由
    pub fn walk(&self, s: &State, to: C, near: f64) -> Result<State, (State, Stop)> {
        let from = s.z;
        let whole = to - from;
        if whole == ZERO || self.spots.is_empty() {
            return Ok(State { z: to, ..s.clone() });
        }
        let mut cur = s.clone();
        let (mut t, mut h, mut used) = (0.0f64, 1.0f64, 0);
        while t < 1.0 {
            let end = t + h >= 1.0 - 1e-15;
            let h1 = if end { 1.0 - t } else { h };
            let next = self.place(if end { to } else { from + whole * (t + h1) }, &cur);
            used += 1;
            if self.sure(&cur, &next, whole * h1) {
                cur = next;
                if let Some(stop) = self.close(&cur, near) {
                    return Err((cur, stop));
                }
                t = if end { 1.0 } else { t + h1 };
                h = (h1 * 2.0).min(1.0);
            } else {
                h = h1 / 2.0;
                if h < 1e-13 {
                    // 枝分かれの起きる点のちょうど上へ向かっているか、中身が飛んでいる
                    let spot = (0..self.spots.len()).find(|&k| !finite(next.inner[k]) || (next.inner[k] - cur.inner[k]).norm() > 1e-9 * (1.0 + cur.inner[k].norm()));
                    let stop = self.close(&cur, near.max(1e-9 * whole.norm())).unwrap_or(Stop { at: cur.z, why: Why::Broken { spot: spot.unwrap_or(0) } });
                    return Err((cur, stop));
                }
            }
            if used > BUDGET {
                let at = cur.z;
                return Err((cur, Stop { at, why: Why::Budget }));
            }
        }
        Ok(cur)
    }

    /// 1 歩 a → b の、番号の選び方を信じてよいか
    fn sure(&self, a: &State, b: &State, step: C) -> bool {
        let ahead = self.place(a.z + step * PEEK, a);
        let behind = self.place(b.z - step * PEEK, b);
        self.spots.iter().enumerate().all(|(k, spot)| {
            let (u, v) = (a.inner[k], b.inner[k]);
            let (du, dv) = ((ahead.inner[k] - u).norm() / PEEK, (behind.inner[k] - v).norm() / PEEK);
            spot.at.iter().all(|&c| {
                let (p, q) = ((u - c).norm(), (v - c).norm());
                (v - u).norm() <= STEP * p.min(q) && du <= STEP * p && dv <= STEP * q
            })
        })
    }
}

impl Spot {
    /// 中身 u の、枝 (k, j) の値
    fn on(&self, u: C, (k, j): Sheet, row: &[f64]) -> C {
        let v = self.power.as_ref().map(|p| eval(p, row));
        let p = match v {
            Some(v) => eval(&self.main, &[u.re, u.im, v.re, v.im]),
            None => eval(&self.main, &[u.re, u.im]),
        };
        if (k, j) == (0, 0) {
            return p;
        }
        match (self.shape, self.gen) {
            (Shape::Root(m, q), _) => root_of_unity(k * m, q) * p,
            (Shape::Power(a), _) => turn(a, k) * p,
            (Shape::Turn, _) => p * (v.unwrap_or(ZERO) * C::new(0.0, TAU * k as f64)).exp(),
            (Shape::Shift(_), Some(Gen::Affine { parts, step, .. })) => p * parts[j].0 + parts[j].1 + step * k as f64,
            _ => p,
        }
    }

    /// 中身が u0 から u1 へ少し動いたときの、続く枝
    fn next(&self, u0: C, u1: C, (k, j): Sheet, before: C, row: &[f64]) -> Sheet {
        let f = match self.shape {
            Shape::Shift(f) if !matches!(f, Func::Ln | Func::Log10) => f,
            // 対数の仲間: 中身の偏角が ±π の切れ目を越えた回数だけ
            _ => {
                let r = ((u0.arg() + (u1 / u0).arg() - u1.arg()) / TAU).round();
                return (k + if r.is_finite() { r as i64 } else { 0 }, j);
            }
        };
        // 前の値を、中身の動いた分だけ動かした値に、一番近い枝
        let slope = match f {
            Func::Asin => 1.0 / before.cos(),
            Func::Acos => -1.0 / before.sin(),
            Func::Atan => before.cos() * before.cos(),
            Func::Asinh => 1.0 / before.cosh(),
            Func::Acosh => 1.0 / before.sinh(),
            _ => ONE - before.tanh() * before.tanh(),
        };
        let aim = before + slope * (u1 - u0);
        let aim = if finite(aim) { aim } else { before };
        let len = self.gen.map_or(1, |g| g.per());
        (k - 2..=k + 2)
            .flat_map(|k| (0..len).map(move |j| (k, j)))
            .map(|n| (n, (self.on(u1, n, row) - aim).norm()))
            .filter(|(_, d)| d.is_finite())
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or((k, j), |(n, _)| n)
    }
}
