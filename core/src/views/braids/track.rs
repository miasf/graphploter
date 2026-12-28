//! 根を追う計算（[`super`]）。式は知っているが、行の書き方・文は知らない。
//!
//! 係数 $a_k(t)$ の刻み $[t_0,t_1]$ の上での動き $\Delta_k=\sup\lvert a_k(t)-a_k(t_0)\rvert$ を区間の計算で押さえ、どの根 $r_i$ についても、
//! 半径 $\rho_i$ = 次の根までの距離の 1/4 の円の上で
//! $$\sum_k\Delta_k(\lvert r_i\rvert+\rho_i)^k<\lvert a_d\rvert\,\rho_i\prod_{j\ne i}(\lvert r_i-r_j\rvert-\rho_i)\le\lvert P(z,t_0)\rvert$$
//! が成り立つときだけ、その刻みを使う（ルーシェの定理: 刻みの間ずっと、どの円の中にも根が 1 本ずつある）。だから番号は並べ直しで入れ替わらない。
//! 成り立たなければ刻みを半分にする。刻みがなくなる所は、根が重なる・先頭の係数が 0・係数が無限大か飛ぶ、のどれかを調べて [`Stop`] に入れる。
//! 区間の計算ができない関数のある係数は、刻みの中の標本で動きを見積もる（[`Walk::sampled`]）

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::{self, Interval};
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;
use std::rc::Rc;

const ZERO: C = C::new(0.0, 0.0);
/// 刻みの下限（道の長さとの比）。これより縮めないと確かめられない所は、特別な所として調べる
const SHORTEST: f64 = 1e-11;
/// 根が重なっていると見る近さ（根の大きさとの比）。倍精度では、重なった 2 本は √ε ≈ 10⁻⁸ ほど離れて求まる
const TOUCH: f64 = 1e-6;

// ---------------------------------------------------------------------------
// 係数
// ---------------------------------------------------------------------------

/// 複素数の範囲。`im` が無ければ、ちょうど実数
#[derive(Clone, Copy, Debug)]
struct Rect {
    re: Interval,
    im: Option<Interval>,
}

impl Rect {
    fn point(z: C) -> Rect {
        Rect { re: Interval::point(z.re), im: (z.im != 0.0).then(|| Interval::point(z.im)) }
    }

    fn add(self, o: Rect) -> Option<Rect> {
        let im = match (self.im, o.im) {
            (Some(a), Some(b)) => Some(interval::add(a, b)?),
            (a, b) => a.or(b),
        };
        Some(Rect { re: interval::add(self.re, o.re)?, im })
    }

    fn neg(self) -> Rect {
        let flip = |a: Interval| Interval::new(-a.hi, -a.lo);
        Rect { re: flip(self.re), im: self.im.map(flip) }
    }

    fn mul(self, o: Rect) -> Option<Rect> {
        let part = |a: Option<Interval>, b: Option<Interval>| match (a, b) {
            (Some(a), Some(b)) => interval::mul(a, b).map(Some),
            _ => Some(None),
        };
        let (rr, ii) = (interval::mul(self.re, o.re)?, part(self.im, o.im)?);
        let (ri, ir) = (part(Some(self.re), o.im)?, part(self.im, Some(o.re))?);
        let im = match (ri, ir) {
            (Some(a), Some(b)) => Some(interval::add(a, b)?),
            (a, b) => a.or(b),
        };
        Some(Rect { re: ii.map_or(Some(rr), |ii| interval::sub(rr, ii))?, im })
    }

    fn inverse(self) -> Option<Rect> {
        let one = Interval::point(1.0);
        let Some(im) = self.im else { return Some(Rect { re: interval::div(one, self.re)?, im: None }) };
        let size = interval::add(interval::powi(self.re, 2)?, interval::powi(im, 2)?)?;
        if size.lo <= 0.0 {
            return None;
        }
        Some(Rect { re: interval::div(self.re, size)?, im: Some(interval::div(Interval::new(-im.hi, -im.lo), size)?) })
    }

    fn power(self, n: u32) -> Option<Rect> {
        if self.im.is_none() {
            return Some(Rect { re: interval::powi(self.re, n as i32)?, im: None });
        }
        (0..n).try_fold(Rect::point(C::new(1.0, 0.0)), |p, _| p.mul(self))
    }

    fn exp(self) -> Option<Rect> {
        let size = interval::exp(self.re)?;
        let Some(im) = self.im else { return Some(Rect { re: size, im: None }) };
        Some(Rect { re: interval::mul(size, interval::cos(im)?)?, im: Some(interval::mul(size, interval::sin(im)?)?) })
    }

    /// `from` からいちばん遠い所までの距離
    fn reach(&self, from: C) -> f64 {
        let far = |i: Interval, x: f64| (i.lo - x).abs().max((i.hi - x).abs());
        far(self.re, from.re).hypot(self.im.map_or(from.im.abs(), |i| far(i, from.im)))
    }
}

/// 式の値の範囲（`t` の範囲から。押さえ方を知らない関数・0 での割り算などは None）
fn enclose(e: &Expr, name: &str, t: Interval, params: &Params) -> Option<Rect> {
    let of = |e: &Expr| enclose(e, name, t, params);
    let real = |r: Rect, f: fn(Interval) -> Option<Interval>| if r.im.is_some() { None } else { Some(Rect { re: f(r.re)?, im: None }) };
    match e {
        Expr::Num(v) => Some(Rect::point(C::new(*v, 0.0))),
        Expr::Const(Constant::Pi) => Some(Rect::point(C::new(std::f64::consts::PI, 0.0))),
        Expr::Const(Constant::E) => Some(Rect::point(C::new(std::f64::consts::E, 0.0))),
        Expr::Const(Constant::I) => Some(Rect::point(C::new(0.0, 1.0))),
        Expr::Var(v) if v == name => Some(Rect { re: t, im: None }),
        Expr::Var(v) => params.get(v).map(|z| Rect::point(*z)),
        Expr::Neg(a) => Some(of(a)?.neg()),
        Expr::Bin(BinOp::Add, a, b) => of(a)?.add(of(b)?),
        Expr::Bin(BinOp::Sub, a, b) => of(a)?.add(of(b)?.neg()),
        Expr::Bin(BinOp::Mul, a, b) => of(a)?.mul(of(b)?),
        Expr::Bin(BinOp::Div, a, b) => of(a)?.mul(of(b)?.inverse()?),
        Expr::Bin(BinOp::Pow, a, b) => {
            if matches!(**a, Expr::Const(Constant::E)) {
                return of(b)?.exp();
            }
            let whole = match &**b {
                Expr::Num(n) => Some(*n),
                Expr::Neg(n) => if let Expr::Num(n) = **n { Some(-n) } else { None },
                _ => None,
            };
            match whole.filter(|n| n.fract() == 0.0 && n.abs() < 1e6) {
                Some(n) if n >= 0.0 => of(a)?.power(n as u32),
                Some(n) => of(a)?.power(-n as u32)?.inverse(),
                // 正の数の累乗
                None => {
                    let base = of(a)?;
                    if base.im.is_some() || base.re.lo <= 0.0 {
                        return None;
                    }
                    of(b)?.mul(Rect { re: interval::ln(base.re)?, im: None })?.exp()
                }
            }
        }
        Expr::Call(f, args) => {
            let [a] = args.as_slice() else { return None };
            let a = of(a)?;
            match f {
                Func::Exp => a.exp(),
                Func::Re => Some(Rect { re: a.re, im: None }),
                Func::Im => Some(Rect { re: a.im.unwrap_or(Interval::point(0.0)), im: None }),
                Func::Conj => Some(Rect { im: a.im.map(|i| Interval::new(-i.hi, -i.lo)), ..a }),
                Func::Abs => match a.im {
                    None => real(a, interval::abs),
                    Some(im) => {
                        let size = interval::add(interval::powi(a.re, 2)?, interval::powi(im, 2)?)?;
                        Some(Rect { re: interval::sqrt(Interval::new(size.lo.max(0.0), size.hi))?, im: None })
                    }
                },
                Func::Cos | Func::Sin => match a.im {
                    None => real(a, if *f == Func::Cos { interval::cos } else { interval::sin }),
                    // cos z = (e^{iz} + e^{−iz})/2、sin z = (e^{iz} − e^{−iz})/(2i)
                    Some(_) => {
                        let up = a.mul(Rect::point(C::new(0.0, 1.0)))?;
                        let (p, q) = (up.exp()?, up.neg().exp()?);
                        if *f == Func::Cos { p.add(q)?.mul(Rect::point(C::new(0.5, 0.0))) } else { p.add(q.neg())?.mul(Rect::point(C::new(0.0, -0.5))) }
                    }
                },
                Func::Sqrt if a.re.lo >= 0.0 => real(a, interval::sqrt),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 未知の文字の多項式の形（葉は未知の文字の無い式の番号）。展開した係数の式を作らないので、$(z-1)^{100}$ でも重くならない
#[derive(Debug, Clone)]
enum Node {
    Leaf(usize),
    Unknown,
    Neg(Box<Node>),
    Add(Box<Node>, Box<Node>),
    Mul(Box<Node>, Box<Node>),
    Over(Box<Node>, usize),
    Pow(Box<Node>, u32),
}

/// 道の 1 つの区切り: 係数が $t$ の式の多項式と、$t$ の動く範囲（`to < from` なら逆向き）
#[derive(Debug, Clone)]
pub(super) struct Part {
    root: Rc<Node>,
    leaves: Rc<Vec<(Expr, Program)>>,
    name: String,
    params: Rc<Params>,
    /// 読む次数（上の係数が、どの t でも 0 のとき、式の形の次数より小さい）
    top: usize,
    pub from: f64,
    pub to: f64,
}

/// 式を多項式の形に。未知の文字の多項式でなければ None
fn build(e: &Expr, unknown: &str, leaves: &mut Vec<Expr>) -> Option<Node> {
    if !e.uses_var(unknown) {
        leaves.push(e.clone());
        return Some(Node::Leaf(leaves.len() - 1));
    }
    let mut of = |e: &Expr| build(e, unknown, leaves).map(Box::new);
    Some(match e {
        Expr::Var(_) => Node::Unknown,
        Expr::Neg(a) => Node::Neg(of(a)?),
        Expr::Bin(BinOp::Add, a, b) => Node::Add(of(a)?, of(b)?),
        Expr::Bin(BinOp::Sub, a, b) => {
            let a = of(a)?;
            Node::Add(a, Box::new(Node::Neg(of(b)?)))
        }
        Expr::Bin(BinOp::Mul, a, b) => Node::Mul(of(a)?, of(b)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(unknown) => {
            let a = of(a)?;
            leaves.push((**b).clone());
            Node::Over(a, leaves.len() - 1)
        }
        Expr::Bin(BinOp::Pow, a, b) => match **b {
            Expr::Num(n) if n.fract() == 0.0 && (0.0..1e6).contains(&n) => Node::Pow(of(a)?, n as u32),
            _ => return None,
        },
        _ => return None,
    })
}

/// 係数の計算に要る足し算・掛け算（数と範囲で同じ道を使う）
trait Number: Copy {
    fn plus(self, o: Self) -> Option<Self>;
    fn times(self, o: Self) -> Option<Self>;
    fn minus(self) -> Self;
    fn flipped(self) -> Option<Self>;
    fn whole(v: f64) -> Self;
}

impl Number for C {
    fn plus(self, o: C) -> Option<C> {
        Some(self + o)
    }
    fn times(self, o: C) -> Option<C> {
        Some(self * o)
    }
    fn minus(self) -> C {
        -self
    }
    fn flipped(self) -> Option<C> {
        Some(self.inv())
    }
    fn whole(v: f64) -> C {
        C::new(v, 0.0)
    }
}

impl Number for Rect {
    fn plus(self, o: Rect) -> Option<Rect> {
        self.add(o)
    }
    fn times(self, o: Rect) -> Option<Rect> {
        self.mul(o)
    }
    fn minus(self) -> Rect {
        self.neg()
    }
    fn flipped(self) -> Option<Rect> {
        self.inverse()
    }
    fn whole(v: f64) -> Rect {
        Rect::point(C::new(v, 0.0))
    }
}

/// 多項式の係数（None は、決まって 0）
fn spread<N: Number>(node: &Node, leaves: &[N]) -> Option<Vec<Option<N>>> {
    let product = |a: &[Option<N>], b: &[Option<N>]| -> Option<Vec<Option<N>>> {
        let mut out: Vec<Option<N>> = vec![None; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                if let (Some(x), Some(y)) = (x, y) {
                    let v = x.times(*y)?;
                    out[i + j] = Some(match out[i + j] {
                        Some(w) => w.plus(v)?,
                        None => v,
                    });
                }
            }
        }
        Some(out)
    };
    Some(match node {
        Node::Leaf(k) => vec![Some(leaves[*k])],
        Node::Unknown => vec![None, Some(N::whole(1.0))],
        Node::Neg(a) => spread(a, leaves)?.into_iter().map(|c| c.map(N::minus)).collect(),
        Node::Add(a, b) => {
            let (mut a, mut b) = (spread(a, leaves)?, spread(b, leaves)?);
            if a.len() < b.len() {
                std::mem::swap(&mut a, &mut b);
            }
            for (x, y) in a.iter_mut().zip(b) {
                *x = match (*x, y) {
                    (Some(x), Some(y)) => Some(x.plus(y)?),
                    (x, y) => x.or(y),
                };
            }
            a
        }
        Node::Mul(a, b) => product(&spread(a, leaves)?, &spread(b, leaves)?)?,
        Node::Over(a, k) => {
            let by = leaves[*k].flipped()?;
            product(&spread(a, leaves)?, &[Some(by)])?
        }
        Node::Pow(a, n) => {
            let a = spread(a, leaves)?;
            let mut out = vec![Some(N::whole(1.0))];
            for _ in 0..*n {
                out = product(&out, &a)?;
            }
            out
        }
    })
}

impl Part {
    /// 展開した式 `p`（文字は `unknown` と `name` とスライダーだけ）から
    pub fn new(p: &Expr, unknown: &str, name: &str, params: &Params, from: f64, to: f64) -> Option<Part> {
        let mut leaves = Vec::new();
        let root = build(p, unknown, &mut leaves)?;
        let leaves = leaves.into_iter().map(|e| Program::compile_with(&e, &[name], params).ok().map(|p| (e, p))).collect::<Option<Vec<_>>>()?;
        Some(Part { root: Rc::new(root), leaves: Rc::new(leaves), name: name.into(), params: Rc::new(params.clone()), top: usize::MAX, from, to })
    }

    /// 同じ式で、範囲だけ替えたもの
    pub fn over(&self, from: f64, to: f64) -> Part {
        Part { from, to, ..self.clone() }
    }

    /// 次数 `top` までの多項式として読む
    pub fn up_to(&self, top: usize) -> Part {
        Part { top, ..self.clone() }
    }

    pub fn length(&self) -> f64 {
        (self.to - self.from).abs()
    }

    /// 進んだ長さ `s` の所の $t$
    fn time(&self, s: f64) -> f64 {
        if s >= self.length() {
            return self.to;
        }
        self.from + s * (self.to - self.from).signum()
    }

    /// $t$ での係数 $a_0,\dots,a_d$（次数は式の形のまま）
    pub fn at_time(&self, t: f64) -> Vec<C> {
        let values: Vec<C> = self
            .leaves
            .iter()
            .map(|(_, p)| {
                let mut out = [ZERO];
                p.eval_batch(&[&[t]], &mut out);
                out[0]
            })
            .collect();
        spread(&self.root, &values).unwrap_or_default().into_iter().take(self.top.saturating_add(1)).map(|c| c.unwrap_or(ZERO)).collect()
    }

    fn at(&self, s: f64) -> Vec<C> {
        self.at_time(self.time(s))
    }

    /// 長さ `a` 〜 `b` の間の、係数の `from` からの動きの上限。2 つ目は、標本で見積もったか
    fn moves(&self, a: f64, b: f64, from: &[C]) -> (Vec<f64>, bool) {
        let (p, q) = (self.time(a), self.time(b));
        let t = Interval::new(p.min(q), p.max(q));
        let boxes: Option<Vec<Rect>> = self.leaves.iter().map(|(e, _)| enclose(e, &self.name, t, &self.params)).collect();
        if let Some(c) = boxes.and_then(|b| spread(&self.root, &b)) {
            return (c.iter().zip(from).map(|(c, f)| c.map_or(f.norm(), |c| c.reach(*f))).collect(), false);
        }
        let mut out = vec![0.0f64; from.len()];
        for k in 1..=24 {
            // 等間隔だと周期とそろうことがあるので、黄金比でずらした所
            let u = if k == 24 { 1.0 } else { (k as f64 * 0.618_033_988_749_894_8).fract() };
            for (o, (c, f)) in out.iter_mut().zip(self.at(a + (b - a) * u).iter().zip(from)) {
                let d = (c - f).norm();
                *o = if d.is_nan() { f64::INFINITY } else { o.max(d) };
            }
        }
        (out.into_iter().map(|d| 2.0 * d).collect(), true)
    }
}

// ---------------------------------------------------------------------------
// 根
// ---------------------------------------------------------------------------

fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

fn largest(a: &[C]) -> f64 {
    a.iter().map(|c| c.norm()).fold(0.0, f64::max)
}

/// 根の全部（アバース法。`start` があれば、そこから）。先頭の係数が 0 か、係数が有限でなければ None
pub(super) fn roots(a: &[C], start: Option<&[C]>) -> Option<Vec<C>> {
    let d = a.len() - 1;
    if !a.iter().all(|c| finite(*c)) || a[d] == ZERO {
        return None;
    }
    let turn = |k: usize, r: f64, by: f64| C::from_polar(r, std::f64::consts::TAU * k as f64 / d as f64 + by);
    // 根の大きさの目安: max |a_k/a_d|^{1/(d−k)}（藤原の上界の半分）
    let size = (0..d).map(|k| (a[k].norm() / a[d].norm()).powf(1.0 / (d - k) as f64)).fold(0.0, f64::max);
    if size == 0.0 {
        return Some(vec![ZERO; d]);
    }
    let begin: Vec<C> = match start {
        Some(z) => z.to_vec(),
        None => (0..d).map(|k| turn(k, size, 0.4)).collect(),
    };
    let mut z = begin;
    for round in 0..400 {
        let mut moved = 0.0f64;
        for i in 0..d {
            let (mut p, mut dp, mut noise) = (ZERO, ZERO, 0.0);
            for c in a.iter().rev() {
                dp = dp * z[i] + p;
                p = p * z[i] + c;
                noise = noise * z[i].norm() + c.norm();
            }
            if p.norm() <= 2e-16 * noise {
                continue;
            }
            let push: C = (0..d).filter(|j| *j != i).map(|j| (z[i] - z[j]).inv()).filter(|v| finite(*v)).sum();
            let step = p / (dp - p * push);
            if !finite(step) {
                z[i] += turn(round + i, 1e-8 * size, 0.3);
                moved = f64::INFINITY;
                continue;
            }
            z[i] -= step;
            moved = moved.max(step.norm());
        }
        if moved <= 4e-16 * size {
            break;
        }
    }
    z.iter().all(|v| finite(*v)).then_some(z)
}

/// 根ごとの、次の根までの距離
fn gaps(z: &[C]) -> Vec<f64> {
    (0..z.len()).map(|i| (0..z.len()).filter(|j| *j != i).map(|j| (z[i] - z[j]).norm()).fold(f64::INFINITY, f64::min)).collect()
}

/// いちばん近い 2 本（距離・番号）
pub(super) fn closest(z: &[C]) -> (f64, usize, usize) {
    let mut out = (f64::INFINITY, 0, 0);
    for i in 0..z.len() {
        for j in i + 1..z.len() {
            let d = (z[i] - z[j]).norm();
            if d < out.0 {
                out = (d, i, j);
            }
        }
    }
    out
}

/// 求めた根 $r_j$ の誤差の分 $\sum_j\lvert w_j\rvert$、$w_j=P(r_j)/(a_d\prod_{k\ne j}(r_j-r_k))$（ラグランジュの補間で、ちょうど
/// $P(z)=a_d\prod_j(z-r_j)\,(1+\sum_jw_j/(z-r_j))$）。$P(r_j)$ の計算の丸めも足す
fn rounding(a: &[C], z: &[C]) -> f64 {
    let d = z.len();
    let lead = a[d].norm();
    (0..d)
        .map(|j| {
            let (mut p, mut size) = (ZERO, 0.0);
            for c in a.iter().rev() {
                p = p * z[j] + c;
                size = size * z[j].norm() + c.norm();
            }
            let apart: f64 = (0..d).filter(|k| *k != j).map(|k| (z[j] - z[k]).norm()).product();
            (p.norm() + 4.0 * d as f64 * f64::EPSILON * size) / (lead * apart)
        })
        .sum()
}

/// 刻みの間ずっと、どの根の周りの円にも根が 1 本ずつあるか（頭の説明の不等式。`slack` は [`rounding`]）
fn separate(a: &[C], z: &[C], gap: &[f64], moves: &[f64], slack: f64) -> bool {
    let lead = a[a.len() - 1].norm();
    (0..z.len()).all(|i| {
        let rho = gap[i] / 4.0;
        let r = z[i].norm() + rho;
        let change = moves.iter().rev().fold(0.0, |s, m| s * r + m);
        let wall = (0..z.len()).filter(|j| *j != i).map(|j| (z[i] - z[j]).norm() - rho).product::<f64>() * lead * rho;
        // どの根までも ρ より近くない
        change < (0.9 - slack / rho) * wall
    })
}

/// `next` の根を、前の根 `z` の円（次の根までの距離の 1/4）に 1 本ずつ入れた並び。入らなければ None
fn matched(z: &[C], gap: &[f64], next: &[C]) -> Option<Vec<C>> {
    let mut used = vec![false; next.len()];
    z.iter()
        .zip(gap)
        .map(|(z, g)| {
            let k = (0..next.len()).filter(|k| !used[*k]).min_by(|a, b| (next[*a] - z).norm().total_cmp(&(next[*b] - z).norm()))?;
            used[k] = true;
            // 円の縁の丸めの分だけ緩める
            ((next[k] - z).norm() <= g * 0.2501).then_some(next[k])
        })
        .collect()
}

/// 近いものから順に対応させた並び（特別な所をまたぐときの、色だけのため）
fn nearest(z: &[C], next: &[C]) -> Vec<C> {
    let mut pairs: Vec<(f64, usize, usize)> = (0..z.len()).flat_map(|i| (0..next.len()).map(move |k| ((next[k] - z[i]).norm(), i, k))).collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![None; z.len()];
    let mut used = vec![false; next.len()];
    for (_, i, k) in pairs {
        if out[i].is_none() && !used[k] {
            out[i] = Some(next[k]);
            used[k] = true;
        }
    }
    out.into_iter().flatten().collect()
}

// ---------------------------------------------------------------------------
// 追う
// ---------------------------------------------------------------------------

/// 番号を続けられない所
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// 根が重なる（重なる所）
    Merge(C),
    /// 先頭の係数が 0（根が無限遠へ）
    Lead,
    /// 係数が無限大
    Pole,
    /// 係数が飛ぶ
    Jump,
    /// どれとも言えない（近すぎて確かめられない）
    Unsure,
}

/// 番号を続けられない所 1 つ
#[derive(Debug, Clone, Copy)]
pub(super) struct Stop {
    /// 区切りの番号と、その中の $t$
    pub part: usize,
    pub t: f64,
    pub kind: Kind,
}

/// 追った点 1 つ
#[derive(Debug, Clone)]
pub(super) struct Sample {
    pub part: usize,
    /// 道の始めからの長さ
    pub s: f64,
    pub t: f64,
    pub z: Vec<C>,
    /// 前の点から番号を確かめて続いているか
    pub joined: bool,
}

/// 根を追った道（途中で止めて、続きから進められる）
#[derive(Debug, Clone, Default)]
pub(super) struct Walk {
    pub samples: Vec<Sample>,
    pub stops: Vec<Stop>,
    /// 係数の動きを、区間の計算でなく標本で見積もった刻みがある
    pub sampled: bool,
    pub done: bool,
    part: usize,
    /// 区切りの中の長さと、次に試す刻み
    at: f64,
    step: f64,
}

/// 切れ目の次の所（[`Walk::cross`]）
struct Beyond {
    at: f64,
    z: Vec<C>,
}

impl Walk {
    fn push(&mut self, parts: &[Part], z: Vec<C>, joined: bool) {
        let before: f64 = parts[..self.part].iter().map(Part::length).sum();
        self.samples.push(Sample { part: self.part, s: before + self.at, t: parts[self.part].time(self.at), z, joined });
    }

    /// 進める。`enough` が真を返したら止まる（続きは、もう一度呼ぶ）。始めの点の根が求まらなければ、その所を調べてから先へ
    pub fn run(&mut self, parts: &[Part], enough: impl Fn() -> bool) {
        while !self.done {
            let part = &parts[self.part];
            let total = part.length();
            if self.step == 0.0 {
                self.step = total / 64.0;
            }
            if self.samples.is_empty() {
                match roots(&part.at(0.0), None) {
                    Some(z) => self.push(parts, z, false),
                    None => {
                        if !self.cross(parts, &[]) {
                            self.done = true;
                        }
                        continue;
                    }
                }
            }
            if self.at >= total {
                if self.part + 1 == parts.len() {
                    self.done = true;
                    break;
                }
                // 区切りの終わりの点は、次の区切りの始めの点（道がつながることは、呼ぶ側が確かめる）
                let z = self.samples.last().map(|s| s.z.clone()).unwrap_or_default();
                self.part += 1;
                self.at = 0.0;
                self.step = 0.0;
                self.push(parts, z, true);
                continue;
            }
            let z = self.samples.last().map(|s| s.z.clone()).unwrap_or_default();
            match self.advance(part, &z) {
                Some(next) => self.push(parts, next, true),
                None => {
                    if !self.cross(parts, &z) {
                        self.done = true;
                    }
                }
            }
            if enough() {
                break;
            }
        }
    }

    /// 1 刻み進む。刻みを下限まで縮めても確かめられなければ None
    fn advance(&mut self, part: &Part, z: &[C]) -> Option<Vec<C>> {
        let total = part.length();
        let a = part.at(self.at);
        if !a.iter().all(|c| finite(*c)) {
            return None;
        }
        let (gap, slack) = (gaps(z), rounding(&a, z));
        // 1 回の刻みは、道の 1/64 まで（標本で見積もる係数は 1/512 まで）
        let mut h = self.step.min(total / 64.0);
        while h > SHORTEST * total {
            let to = if self.at + h >= total * (1.0 - 1e-15) { total } else { self.at + h };
            let (moves, sampled) = part.moves(self.at, to, &a);
            if sampled && h > total / 512.0 {
                h = total / 512.0;
                self.sampled = true;
                continue;
            }
            if separate(&a, z, &gap, &moves, slack) {
                if let Some(next) = roots(&part.at(to), Some(z)).and_then(|n| matched(z, &gap, &n)) {
                    self.at = to;
                    self.step = 1.7 * h;
                    self.sampled |= sampled;
                    return Some(next);
                }
            }
            h *= 0.5;
        }
        None
    }

    /// 特別な所をまたぐ: 先で追える所を探し、間のどこで何が起きるかを調べる。道の終わりまで追えなければ偽
    fn cross(&mut self, parts: &[Part], z: &[C]) -> bool {
        let part = &parts[self.part];
        let total = part.length();
        let from = self.at;
        let mut w = 100.0 * SHORTEST * total;
        let beyond = loop {
            let at = from + w;
            if at >= total {
                break None;
            }
            // この幅の 1/64 を 1 刻みで進めるなら、特別な所は抜けている
            if let Some(r) = roots(&part.at(at), None) {
                let a = part.at(at);
                let to = (at + w / 64.0).min(total);
                let (moves, _) = part.moves(at, to, &a);
                if separate(&a, &r, &gaps(&r), &moves, rounding(&a, &r)) {
                    break Some(Beyond { at, z: r });
                }
            }
            w *= 2.0;
        };
        let to = beyond.as_ref().map_or(total, |b| b.at);
        let (at, kind) = look(part, from, to);
        self.stops.push(Stop { part: self.part, t: at, kind });
        let last = beyond.is_none();
        let (at, next) = match beyond {
            Some(b) => (b.at, Some(b.z)),
            None => (total, roots(&part.at(total), None)),
        };
        self.at = at;
        self.step = w / 64.0;
        match next {
            Some(r) => {
                let r = if z.is_empty() { r } else { nearest(z, &r) };
                self.push(parts, r, false);
            }
            // 終わりの点に根が無い（先頭の係数が 0）
            None if self.part + 1 == parts.len() => return false,
            None => {}
        }
        // 最後の区切りでなければ、次の区切りへ（始めの点が同じ特別な所なので、そこでまた調べる）
        !last || self.part + 1 < parts.len() && !self.samples.is_empty()
    }
}

/// `lo` 〜 `hi` の中で `f` がいちばん小さい所（1 つの谷とみて狭める）
fn valley(lo: f64, hi: f64, f: impl Fn(f64) -> f64) -> (f64, f64) {
    const G: f64 = 0.618_033_988_749_894_8;
    let (mut a, mut b) = (lo, hi);
    let (mut p, mut q) = (b - G * (b - a), a + G * (b - a));
    let (mut u, mut v) = (f(p), f(q));
    for _ in 0..90 {
        if u <= v {
            (b, q, v) = (q, p, u);
            p = b - G * (b - a);
            u = f(p);
        } else {
            (a, p, u) = (p, q, v);
            q = a + G * (b - a);
            v = f(q);
        }
    }
    [lo, hi, p, q].into_iter().map(|x| (x, f(x))).fold((lo, f64::INFINITY), |m, x| if x.1 < m.1 { x } else { m })
}

/// 区切りの長さ `from` 〜 `to` の間で起きていること（$t$ と種類）
fn look(part: &Part, from: f64, to: f64) -> (f64, Kind) {
    let total = part.length();
    // 係数の大きさの目安（特別な所の外）
    let usual: Vec<f64> = {
        let v: Vec<Vec<C>> = [0.137, 0.271, 0.439, 0.618, 0.853].iter().map(|u| part.at(u * total)).collect();
        (0..v[0].len()).map(|k| v.iter().map(|a| a[k].norm()).filter(|x| x.is_finite()).fold(0.0, f64::max)).collect()
    };
    let size = usual.iter().copied().fold(0.0, f64::max).max(1e-300);
    let broken = |x: f64| if x.is_finite() { x } else { f64::INFINITY };
    let (pole, small) = valley(from, to, |s| {
        let m = largest(&part.at(s));
        if m.is_finite() { 1.0 / m } else { 0.0 }
    });
    if small * size < 1e-6 {
        return (settle(part, pole, |s| broken(1.0 / largest(&part.at(s)).min(1e300)) * size < 1e-9), Kind::Pole);
    }
    let d = usual.len() - 1;
    let lead = |s: f64| broken(part.at(s)[d].norm());
    let (at, v) = valley(from, to, lead);
    if v <= 1e-8 * usual[d].max(1e-12 * size) {
        return (settle(part, at, |s| lead(s) <= 1e-9 * usual[d]), Kind::Lead);
    }
    // 根の大きさの目安（重なる所が 0 のこともあるので、その所の根の大きさとは比べない）
    let scale = {
        let mut v: Vec<f64> = [0.137, 0.271, 0.439, 0.618, 0.853].iter().filter_map(|u| roots(&part.at(u * total), None)).map(|z| z.iter().map(|z| z.norm()).fold(0.0, f64::max)).collect();
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(1.0).max(1e-300)
    };
    let gap = |s: f64| roots(&part.at(s), None).map_or(f64::INFINITY, |z| closest(&z).0 / scale);
    let (at, v) = valley(from, to, gap);
    // m 重の根は ε^{1/m} ほど離れて求まる
    let touch = |s: f64| {
        let Some(z) = roots(&part.at(s), None) else { return false };
        let (_, i, _) = closest(&z);
        let m = z.iter().filter(|w| (*w - z[i]).norm() < 1e-2 * scale).count().max(2);
        gap(s) <= TOUCH.max(10.0 * f64::EPSILON.powf(1.0 / m as f64))
    };
    if v.is_finite() && touch(at) {
        let t = settle(part, at, touch);
        // 1 本ずつは √ε ほどずれて求まるので、m 本の平均から、P の m − 1 階の微分の根（重ならない根）へ寄せる
        let middle = roots(&part.at_time(t), None).map_or(ZERO, |z| {
            let (_, i, _) = closest(&z);
            let near: Vec<C> = z.iter().copied().filter(|w| (w - z[i]).norm() < 1e-3 * scale).collect();
            let middle = near.iter().sum::<C>() / near.len() as f64;
            let mut a = part.at_time(t);
            for _ in 1..near.len() {
                a = a.iter().enumerate().skip(1).map(|(k, c)| c * k as f64).collect();
            }
            let better = (0..4).fold(middle, |z, _| {
                let (p, dp) = a.iter().rev().fold((ZERO, ZERO), |(p, dp), c| (p * z + c, dp * z + p));
                z - p / dp
            });
            if (better - middle).norm() < 1e-3 * scale { better } else { middle }
        });
        return (t, Kind::Merge(middle));
    }
    // 幅のとても狭い間に、係数が大きく変わる
    let (a, b) = (part.at(from), part.at(to));
    if to - from <= 1e-4 * total && a.iter().zip(&b).any(|(a, b)| (a - b).norm() > 1e-2 * size) {
        return (settle(part, 0.5 * (from + to), |s| (from..=to).contains(&s)), Kind::Jump);
    }
    (part.time(at), Kind::Unsure)
}

/// 見つけた所の $t$ を、近くのきれいな数（分数・π の分数倍・道の端）に。そこでも `same` が成り立つときだけ
fn settle(part: &Part, s: f64, same: impl Fn(f64) -> bool) -> f64 {
    let t = part.time(s);
    let sign = (part.to - part.from).signum();
    let near = 1e-6 * part.length();
    let mut tries = vec![part.from, part.to];
    for unit in [1.0, std::f64::consts::PI] {
        // 分母の小さい順
        tries.extend((1..=60).map(|q| unit * (t / unit * q as f64).round() / q as f64));
    }
    tries.into_iter().filter(|x| (x - t).abs() <= near).find(|x| same((x - part.from) * sign)).unwrap_or(t)
}

/// 番号を確かめながら、点 `from` の根から `to`（同じ区切りの $t$）まで続けた根
pub(super) fn carry(part: &Part, from: f64, to: f64, z: &[C]) -> Option<Vec<C>> {
    if from == to {
        return Some(z.to_vec());
    }
    let own = part.over(from, to);
    let mut w = Walk { samples: vec![Sample { part: 0, s: 0.0, t: from, z: z.to_vec(), joined: true }], ..Default::default() };
    w.run(std::slice::from_ref(&own), || false);
    (w.stops.is_empty() && w.done).then(|| w.samples.pop().map(|s| s.z)).flatten()
}

/// 係数の組が、定数倍を除いて同じか（同じ根）
pub(super) fn same_roots(a: &[C], b: &[C]) -> bool {
    let (x, y) = (a[a.len() - 1], b[b.len() - 1]);
    let size = largest(a) * largest(b);
    a.len() == b.len() && size.is_finite() && a.iter().zip(b).all(|(p, q)| (p * y - q * x).norm() <= 1e-9 * size)
}

/// 値が 0 でない係数のある、いちばん上の次数（どの $t$ でも 0 の先頭の係数を除く）
pub(super) fn degree(parts: &[Part]) -> usize {
    let all: Vec<Vec<C>> = parts.iter().flat_map(|p| [0.0, 0.1373, 0.3819, 0.5772, 0.7071, 0.9142].map(|u| p.at(u * p.length()))).collect();
    let n = all.iter().map(Vec::len).max().unwrap_or(1);
    (0..n).rev().find(|k| all.iter().any(|a| a.get(*k).is_some_and(|c| !finite(*c) || c.norm() > 1e-14 * largest(a)))).unwrap_or(0)
}

/// 式の形の次数
pub(super) fn written_degree(part: &Part) -> usize {
    part.at(0.3 * part.length()).len().saturating_sub(1)
}

/// どの $t$ でも重なった根がある（重なった因子のある式）か
pub(super) fn repeated(parts: &[Part]) -> bool {
    parts.iter().all(|p| {
        [0.1373, 0.3819, 0.5772, 0.8093].iter().all(|u| {
            roots(&p.at(u * p.length()), None).is_some_and(|z| closest(&z).0 <= TOUCH * z.iter().map(|z| z.norm()).fold(1e-300, f64::max))
        })
    })
}

/// 点 `s`（追った点の間）の近くで、いちばん近づいた 2 本の距離を、$t$ を細かくして求める: (距離, 区切り, t, 番号 2 つ)
pub(super) fn nearest_approach(parts: &[Part], w: &Walk) -> Option<(f64, usize, f64, usize, usize)> {
    let all: Vec<(f64, usize, usize)> = w.samples.iter().map(|s| closest(&s.z)).collect();
    let mut order: Vec<usize> = (0..all.len()).filter(|&k| (k == 0 || all[k - 1].0 >= all[k].0) && (k + 1 == all.len() || all[k + 1].0 >= all[k].0)).collect();
    order.sort_by(|a, b| all[*a].0.total_cmp(&all[*b].0));
    order.truncate(6);
    let mut best: Option<(f64, usize, f64, usize, usize)> = None;
    for k in order {
        let here = &w.samples[k];
        let part = &parts[here.part];
        let side = |j: usize| w.samples.get(j).filter(|s| s.part == here.part).map_or(here.t, |s| s.t);
        let (a, b) = (side(k.wrapping_sub(1)), side(k + 1));
        let gap = |t: f64| roots(&part.at_time(t), Some(&here.z)).map_or(f64::INFINITY, |z| closest(&z).0);
        let (t, d) = if a == b { (here.t, all[k].0) } else { valley(a.min(b), a.max(b), gap) };
        // きれいな t で同じ距離なら、そちらを言う
        let nice = [part.from, part.to, here.t].into_iter().find(|x| (x - t).abs() <= 1e-3 * part.length() && gap(*x) <= d * (1.0 + 1e-9)).unwrap_or(t);
        if best.is_none_or(|b| d < b.0 * (1.0 - 1e-9)) {
            // どの 2 本かは、番号の付いた近くの点から
            let z = roots(&part.at_time(nice), Some(&here.z)).map(|z| self::nearest(&here.z, &z)).unwrap_or_else(|| here.z.clone());
            let (_, i, j) = closest(&z);
            best = Some((d, here.part, nice, i, j));
        }
    }
    best
}
