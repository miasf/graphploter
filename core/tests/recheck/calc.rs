//! 検算の計算: 文字に値を入れて、行の両辺を数として計算する。値には丸めの見積もりを付け、差が見積もりより十分大きいときだけ「違う」と言う。
//! 判定の段も計算エンジンの値の道も呼ばない

use super::read::{truth, Ex, Fold, Names, Quant, Rel};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

// ---- 複素数 ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C(pub f64, pub f64);
impl C {
    fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
    fn add(self, b: C) -> C {
        C(self.0 + b.0, self.1 + b.1)
    }
    fn sub(self, b: C) -> C {
        C(self.0 - b.0, self.1 - b.1)
    }
    fn mul(self, b: C) -> C {
        if self.1 == 0.0 && b.1 == 0.0 {
            return C(self.0 * b.0, 0.0);
        }
        C(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
    fn div(self, b: C) -> C {
        if self.1 == 0.0 && b.1 == 0.0 {
            return C(self.0 / b.0, 0.0);
        }
        let d = b.0 * b.0 + b.1 * b.1;
        C((self.0 * b.0 + self.1 * b.1) / d, (self.1 * b.0 - self.0 * b.1) / d)
    }
    fn ln(self) -> C {
        C(self.abs().ln(), self.1.atan2(self.0))
    }
    fn exp(self) -> C {
        let r = self.0.exp();
        if self.1 == 0.0 {
            return C(r, 0.0);
        }
        C(r * self.1.cos(), r * self.1.sin())
    }
    fn sqrt(self) -> C {
        if self.1 == 0.0 {
            return if self.0 >= 0.0 { C(self.0.sqrt(), 0.0) } else { C(0.0, (-self.0).sqrt()) };
        }
        let (r, t) = (self.abs().sqrt(), self.1.atan2(self.0) / 2.0);
        C(r * t.cos(), r * t.sin())
    }
    fn neg(self) -> C {
        C(0.0 - self.0, 0.0 - self.1)
    }
    fn finite(self) -> bool {
        self.0.is_finite() && self.1.is_finite()
    }
}

const EPS: f64 = 2.3e-16;

/// 値と、丸めの見積もり
#[derive(Clone, Debug)]
pub enum V {
    N(C, f64),
    M(usize, usize, Vec<(C, f64)>),
    B(Tv),
}

/// 真偽（None は決まらない）と、確かか（全部は調べていない真・見つからなかった偽は、確かでない）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tv(pub Option<bool>, pub bool);
const YES: Tv = Tv(Some(true), true);
const NO: Tv = Tv(Some(false), true);
const HUH: Tv = Tv(None, false);

#[derive(Clone, Debug, PartialEq)]
pub enum Er {
    /// この道具では計算できない
    Cannot(String),
    /// その値では式に値が無い
    Undef,
    /// 計算の量を超えた
    Heavy,
}
type R<T> = Result<T, Er>;
fn cannot<T>(s: impl Into<String>) -> R<T> {
    Err(Er::Cannot(s.into()))
}

#[derive(Clone, Debug)]
pub enum Def {
    Val(Ex),
    Fun(Vec<String>, Ex),
    /// a_(n+s)=式
    Seq(String, i64, Ex),
}

#[derive(Default, Clone)]
pub struct Sheet {
    pub defs: HashMap<String, Def>,
    pub kinds: HashMap<String, Ex>,
    pub names: Names,
    /// 複素数の書き方が出てくるか（出てこなければ、負の数の根号・対数は値が無いと読む）
    pub complex: bool,
    pub fixed: HashMap<String, V>,
    /// 決めていないベクトルの次元
    pub space: usize,
    /// 決めていない集合の文字
    pub sets: Vec<String>,
    /// 座標 z まで使う一覧か
    pub solid: bool,
    /// ∇ のある一覧か（決めていない f は 2 変数の関数）
    pub field: bool,
}

pub struct World<'a> {
    pub sheet: &'a Sheet,
    pub seed: u64,
    pub vars: RefCell<HashMap<String, V>>,
    /// 値を選んだ名前（解いて動かしてよい実数）
    pub moved: RefCell<Vec<String>>,
    pub left: Cell<u64>,
    depth: Cell<usize>,
    /// 「ならば」の数と、前提を満たした数
    pub imps: Cell<u64>,
    pub hits: Cell<u64>,
    salt: Cell<u64>,
}

type Env = Vec<(String, V)>;

pub fn mix(mut h: u64) -> u64 {
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58476d1ce4e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d049bb133111eb);
    h ^ (h >> 31)
}
pub struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        mix(self.0)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    /// 広い範囲の実数: 小さい整数・半分・0 の近く・ふつうの大きさ・大きい数
    fn real(&mut self) -> f64 {
        match self.below(12) {
            0..=2 => self.below(7) as f64 - 3.0,
            3 => (self.below(13) as f64 - 6.0) / 2.0,
            4 => (self.unit() - 0.5) * 0.02,
            5 => (self.unit() - 0.5) * 60.0,
            _ => (self.unit() - 0.5) * 6.0,
        }
    }
}
fn num(x: f64) -> V {
    V::N(C(x, 0.0), 0.0)
}

pub fn show(v: &V) -> String {
    let one = |z: &C| if z.1 == 0.0 { format!("{}", z.0) } else { format!("{}{:+}i", z.0, z.1) };
    match v {
        V::N(z, _) => one(z),
        V::M(r, c, v) => format!("[{}]", (0..*r).map(|i| (0..*c).map(|j| one(&v[i * c + j].0)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")),
        V::B(t) => format!("{:?}", t.0),
    }
}

// ---- 値の四則（丸めの見積もりつき） ----
type N = (C, f64);
fn whole(z: C) -> bool {
    z.0.fract() == 0.0 && z.1.fract() == 0.0 && z.abs() < 9e15
}
fn rounded(z: C, e: f64) -> N {
    (z, if e == 0.0 && whole(z) { 0.0 } else { e + EPS * z.abs() })
}
fn add(a: N, b: N) -> N {
    rounded(a.0.add(b.0), a.1 + b.1)
}
fn sub(a: N, b: N) -> N {
    rounded(a.0.sub(b.0), a.1 + b.1)
}
fn mul(a: N, b: N) -> N {
    let e = if a.1 == 0.0 && b.1 == 0.0 { 0.0 } else { a.0.abs() * b.1 + b.0.abs() * a.1 + a.1 * b.1 };
    let z = a.0.mul(b.0);
    rounded(z, if e.is_nan() { f64::INFINITY } else { e })
}
fn div(a: N, b: N) -> R<N> {
    if b.0.abs() <= b.1 * 4.0 {
        return Err(Er::Undef);
    }
    if !b.0.finite() {
        return if a.0.finite() { Ok((C(0.0, 0.0), 0.0)) } else { Err(Er::Undef) };
    }
    let z = a.0.div(b.0);
    Ok(rounded(z, a.1 / b.0.abs() + z.abs() * b.1 / b.0.abs()))
}
fn checked(a: N) -> R<N> {
    if a.0 .0.is_nan() || a.0 .1.is_nan() || a.1.is_nan() || (a.1.is_infinite() && a.0.finite()) {
        Err(Er::Undef)
    } else {
        Ok(a)
    }
}

/// 1 変数の関数: 引数を見積もりの幅だけ動かして、値の見積もりを作る
fn through(a: N, f: impl Fn(C) -> C) -> R<N> {
    let z = f(a.0);
    if a.0.finite() && !z.finite() {
        return Err(Er::Undef);
    }
    let mut e = if whole(z) && a.1 == 0.0 && (a.0 == C(0.0, 0.0) || a.0 == one() || z.mul(z) == a.0) { 0.0 } else { 4.0 * EPS * z.abs() };
    // 引数が割り切れない数なら、入力そのものの丸めも見る
    let d = if a.1 > 0.0 { a.1.max(2.0 * EPS * a.0.abs()) } else if whole(a.0) { 0.0 } else { EPS * a.0.abs() };
    if d > 0.0 && a.0.finite() {
        let mut steps = vec![C(d, 0.0), C(-d, 0.0)];
        if a.0 .1 != 0.0 {
            steps.extend([C(0.0, d), C(0.0, -d)]);
        }
        for s in steps {
            let t = f(a.0.add(s)).sub(z).abs();
            e = e.max(if t.is_nan() { 0.0 } else { t * 1.5 });
        }
    }
    checked((z, e))
}

fn power(a: N, b: N, complex: bool) -> R<N> {
    if b.1 == 0.0 && b.0 .1 == 0.0 && b.0 .0.fract() == 0.0 && b.0 .0.abs() <= 4096.0 {
        let n = b.0 .0 as i64;
        if n == 0 {
            return if a.0.abs() <= a.1 { Err(Er::Undef) } else { Ok((C(1.0, 0.0), 0.0)) };
        }
        let (mut r, mut p, mut k) = ((C(1.0, 0.0), 0.0), a, n.unsigned_abs());
        while k > 0 {
            if k & 1 == 1 {
                r = mul(r, p);
            }
            k >>= 1;
            if k > 0 {
                p = mul(p, p);
            }
        }
        if r.0.abs() == 0.0 && a.0.abs() > 0.0 {
            return Ok((C(0.0, 0.0), 1e-300));
        }
        return checked(if n < 0 { div((C(1.0, 0.0), 0.0), r)? } else { r });
    }
    if a.0.abs() <= a.1 {
        return if a.1 == 0.0 && b.0 .0 > b.1 { Ok((C(0.0, 0.0), 0.0)) } else { Err(Er::Undef) };
    }
    if a.0 .1 == 0.0 && b.0 .1 == 0.0 && a.0 .0 > a.1 {
        let z = a.0 .0.powf(b.0 .0);
        if z == 0.0 || z.is_infinite() {
            // 小さすぎる値は、この後で根を取ると失われる
            return if z == 0.0 { Ok((C(0.0, 0.0), 1e-300)) } else { Err(Er::Undef) };
        }
        let e = z.abs() * (b.0 .0.abs() * a.1 / a.0 .0 + b.1 * a.0 .0.ln().abs() + 8.0 * EPS * (1.0 + (b.0 .0 * a.0 .0.ln()).abs()));
        return checked((C(z, 0.0), if whole(C(z, 0.0)) && a.1 + b.1 == 0.0 && b.0 .0.fract() == 0.0 { 0.0 } else { e }));
    }
    if !complex && a.0 .1 == 0.0 {
        return Err(Er::Undef);
    }
    let l = through(a, C::ln)?;
    through(mul(b, l), C::exp)
}

fn gamma(z: C) -> C {
    const G: [f64; 9] = [0.999_999_999_999_809_9, 676.5203681218851, -1259.1392167224028, 771.323_428_777_653_1, -176.615_029_162_140_6, 12.507343278686905, -0.13857109526572012, 9.984_369_578_019_572e-6, 1.5056327351493116e-7];
    let pi = std::f64::consts::PI;
    if z.0 < 0.5 {
        let s = sin(C(pi * z.0, pi * z.1));
        return C(pi, 0.0).div(s.mul(gamma(C(1.0 - z.0, -z.1))));
    }
    let z = C(z.0 - 1.0, z.1);
    let mut x = C(G[0], 0.0);
    for (k, g) in G.iter().enumerate().skip(1) {
        x = x.add(C(*g, 0.0).div(C(z.0 + k as f64, z.1)));
    }
    let t = C(z.0 + 7.5, z.1);
    C((2.0 * pi).sqrt(), 0.0).mul(C(z.0 + 0.5, z.1).mul(t.ln()).exp()).mul(t.neg().exp()).mul(x)
}
fn sin(z: C) -> C {
    if z.1 == 0.0 {
        return C(z.0.sin(), 0.0);
    }
    C(z.0.sin() * z.1.cosh(), z.0.cos() * z.1.sinh())
}
fn cos(z: C) -> C {
    if z.1 == 0.0 {
        return C(z.0.cos(), 0.0);
    }
    C(z.0.cos() * z.1.cosh(), -z.0.sin() * z.1.sinh())
}
fn sinh(z: C) -> C {
    if z.1 == 0.0 {
        return C(z.0.sinh(), 0.0);
    }
    C(z.0.sinh() * z.1.cos(), z.0.cosh() * z.1.sin())
}
fn cosh(z: C) -> C {
    if z.1 == 0.0 {
        return C(z.0.cosh(), 0.0);
    }
    C(z.0.cosh() * z.1.cos(), z.0.sinh() * z.1.sin())
}
fn one() -> C {
    C(1.0, 0.0)
}

/// 実数の入力だけの関数
fn on_reals(a: N, ok: impl Fn(f64) -> bool, f: impl Fn(f64) -> f64) -> R<N> {
    if a.0 .1 != 0.0 {
        return cannot("複素数での逆関数");
    }
    if !ok(a.0 .0) {
        return Err(Er::Undef);
    }
    through(a, |z| C(f(z.0), 0.0))
}

fn elementary(f: &str, a: N, complex: bool) -> R<N> {
    let pole = |d: N| if d.0.abs() <= d.1.max(1e-15) * 4.0 { Err(Er::Undef) } else { Ok(d) };
    match f {
        "sin" => through(a, sin),
        "cos" => through(a, cos),
        "tan" => div(through(a, sin)?, pole(through(a, cos)?)?),
        "cot" => div(through(a, cos)?, pole(through(a, sin)?)?),
        "sec" => div((one(), 0.0), pole(through(a, cos)?)?),
        "csc" => div((one(), 0.0), pole(through(a, sin)?)?),
        "sinh" => through(a, sinh),
        "cosh" => through(a, cosh),
        "tanh" => {
            if a.0 .1 == 0.0 {
                through(a, |z| C(z.0.tanh(), 0.0))
            } else {
                div(through(a, sinh)?, through(a, cosh)?)
            }
        }
        "coth" => div(through(a, cosh)?, pole(through(a, sinh)?)?),
        "sech" => div((one(), 0.0), through(a, cosh)?),
        "csch" => div((one(), 0.0), pole(through(a, sinh)?)?),
        "exp" => through(a, C::exp),
        "ln" | "log" => {
            if a.0.abs() <= a.1 || a.0.abs() == 0.0 || (!complex && a.0 .0 < 0.0 && a.0 .1 == 0.0) {
                return Err(Er::Undef);
            }
            through(a, C::ln)
        }
        "sqrt" => {
            if a.0.abs() <= a.1 && a.0 .1 == 0.0 {
                return Ok((C(a.0 .0.max(0.0).sqrt(), 0.0), a.1.sqrt()));
            }
            if !complex && a.0 .0 < 0.0 && a.0 .1 == 0.0 {
                return Err(Er::Undef);
            }
            through(a, C::sqrt)
        }
        "arcsin" | "asin" => on_reals(a, |x| x.abs() <= 1.0, f64::asin),
        "arccos" | "acos" => on_reals(a, |x| x.abs() <= 1.0, f64::acos),
        "arctan" | "atan" => on_reals(a, |_| true, f64::atan),
        "arcsinh" | "arsinh" => on_reals(a, |_| true, f64::asinh),
        "arccosh" | "arcosh" => on_reals(a, |x| x >= 1.0, f64::acosh),
        "arctanh" | "artanh" => on_reals(a, |x| x.abs() < 1.0, f64::atanh),
        "Re" => Ok((C(a.0 .0, 0.0), a.1)),
        "Im" => Ok((C(a.0 .1, 0.0), a.1)),
        "conj" => Ok((C(a.0 .0, -a.0 .1), a.1)),
        "abs" => {
            let z = C(a.0.abs(), 0.0);
            Ok((z, if a.0 .1 == 0.0 { a.1 } else { a.1 + EPS * z.0 }))
        }
        "arg" => {
            if a.0.abs() <= a.1 {
                return Err(Er::Undef);
            }
            through(a, |z| C(z.1.atan2(z.0), 0.0))
        }
        "sgn" | "sign" => {
            if a.1 > 0.0 && a.0.abs() <= a.1 {
                return Err(Er::Undef);
            }
            if a.0 .1 != 0.0 {
                return cannot("複素数の符号");
            }
            Ok((C(if a.0 .0 == 0.0 { 0.0 } else { a.0 .0.signum() }, 0.0), 0.0))
        }
        "floor" | "ceil" | "round" => {
            if a.0 .1 != 0.0 {
                return cannot("複素数の床");
            }
            let g = |x: f64| match f {
                "floor" => x.floor(),
                "ceil" => x.ceil(),
                _ => x.round(),
            };
            if a.1 > 0.0 && g(a.0 .0 - a.1) != g(a.0 .0 + a.1) {
                return Err(Er::Undef);
            }
            Ok((C(g(a.0 .0), 0.0), 0.0))
        }
        "cis" => through(a, |z| C(z.0.cos(), z.0.sin())),
        _ => cannot(format!("関数 {f}")),
    }
}

/// 行列式（部分軸選択の消去。見積もりも一緒に運ぶ）と階数
fn eliminate(n: usize, m: usize, v: &[N]) -> R<(N, usize, bool)> {
    let mut a = v.to_vec();
    let mut d: N = (one(), 0.0);
    let (mut r, mut sure) = (0, true);
    for c in 0..m {
        if r == n {
            break;
        }
        let p = (r..n).max_by(|i, j| a[i * m + c].0.abs().total_cmp(&a[j * m + c].0.abs())).unwrap();
        let top = a[p * m + c];
        if top.0.abs() <= 20.0 * top.1 + 1e-300 {
            d = (C(0.0, 0.0), (r..n).map(|i| a[i * m + c].1).fold(0.0, f64::max) * d.0.abs().max(1.0) * 10.0);
            continue;
        }
        if top.0.abs() < 1e-6 {
            sure = false;
        }
        if p != r {
            for j in 0..m {
                a.swap(p * m + j, r * m + j);
            }
            d.0 = d.0.neg();
        }
        d = mul(d, top);
        for i in r + 1..n {
            let f = div(a[i * m + c], top)?;
            for j in c..m {
                a[i * m + j] = sub(a[i * m + j], mul(f, a[r * m + j]));
            }
        }
        r += 1;
    }
    Ok((d, r, sure))
}
/// 余因子で開く（整数の行列で、割り算をしないので正確）
fn det(n: usize, v: &[N]) -> R<N> {
    if n == 0 {
        return Ok((one(), 0.0));
    }
    if n > 5 {
        return Ok(eliminate(n, n, v)?.0);
    }
    if n == 1 {
        return Ok(v[0]);
    }
    let mut s: N = (C(0.0, 0.0), 0.0);
    for j in 0..n {
        let mut w = vec![];
        for i in 1..n {
            for k in 0..n {
                if k != j {
                    w.push(v[i * n + k]);
                }
            }
        }
        let t = mul(v[j], det(n - 1, &w)?);
        s = if j % 2 == 0 { add(s, t) } else { sub(s, t) };
    }
    Ok(s)
}
fn product(a: &V, b: &V) -> R<V> {
    let (V::M(r, k, x), V::M(k2, c, y)) = (a, b) else { unreachable!() };
    if k != k2 {
        return cannot("行列の形が合わない積");
    }
    let mut w = Vec::with_capacity(r * c);
    for i in 0..*r {
        for j in 0..*c {
            let mut s: N = (C(0.0, 0.0), 0.0);
            for l in 0..*k {
                s = add(s, mul(x[i * k + l], y[l * c + j]));
            }
            w.push(s);
        }
    }
    Ok(if *r == 1 && *c == 1 { V::N(w[0].0, w[0].1) } else { V::M(*r, *c, w) })
}
fn unit(n: usize) -> V {
    V::M(n, n, (0..n * n).map(|k| (C((k / n == k % n) as u8 as f64, 0.0), 0.0)).collect())
}
fn inverse(a: &V) -> R<V> {
    let V::M(n, m, v) = a else { unreachable!() };
    if n != m {
        return cannot("正方でない行列の逆");
    }
    let d = det(*n, v)?;
    if d.0.abs() <= 4.0 * d.1 {
        return Err(Er::Undef);
    }
    let mut w = vec![(C(0.0, 0.0), 0.0); n * n];
    for i in 0..*n {
        for j in 0..*n {
            let mut s = vec![];
            for p in 0..*n {
                for q in 0..*n {
                    if p != i && q != j {
                        s.push(v[p * n + q]);
                    }
                }
            }
            let mut c = det(n - 1, &s)?;
            if (i + j) % 2 == 1 {
                c.0 = c.0.neg();
            }
            w[j * n + i] = div(c, d)?;
        }
    }
    Ok(V::M(*n, *n, w))
}
fn each(a: &V, f: impl Fn(N) -> R<N>) -> R<V> {
    Ok(match a {
        V::N(z, e) => {
            let r = f((*z, *e))?;
            V::N(r.0, r.1)
        }
        V::M(r, c, v) => V::M(*r, *c, v.iter().map(|x| f(*x)).collect::<R<_>>()?),
        V::B(_) => return cannot("真偽の四則"),
    })
}

fn and(a: Tv, b: Tv) -> Tv {
    match (a.0, b.0) {
        (Some(false), _) | (_, Some(false)) => Tv(Some(false), (a.0 == Some(false) && a.1) || (b.0 == Some(false) && b.1)),
        (Some(true), Some(true)) => Tv(Some(true), a.1 && b.1),
        _ => HUH,
    }
}
fn not(a: Tv) -> Tv {
    Tv(a.0.map(|b| !b), a.1)
}
fn or(a: Tv, b: Tv) -> Tv {
    not(and(not(a), not(b)))
}

/// 2 つの数が等しいか
fn same(a: N, b: N) -> Tv {
    if !a.0.finite() || !b.0.finite() {
        return if a.0 == b.0 { YES } else if a.0.finite() == b.0.finite() || (a.1.is_finite() && b.1.is_finite()) { NO } else { HUH };
    }
    let d = a.0.sub(b.0).abs();
    let big = a.0.abs().max(b.0.abs());
    let e = a.1 + b.1;
    if d <= 10.0 * e + 4.0 * EPS * big {
        return Tv(Some(true), e <= 1e-5 * (1.0 + big) && big < 1e12);
    }
    if d > 1e3 * e + 1e-11 * big {
        return NO;
    }
    HUH
}
fn less(a: N, b: N, or_same: bool) -> R<Tv> {
    if a.0 .1.abs() > a.1 || b.0 .1.abs() > b.1 {
        return Err(Er::Undef);
    }
    let (x, y) = (a.0 .0, b.0 .0);
    if x == y && a.1 + b.1 == 0.0 {
        return Ok(Tv(Some(or_same), true));
    }
    match same(a, b).0 {
        Some(false) => Ok(Tv(Some(x < y), true)),
        // 丸めの幅の中: ≤ はほぼ等しいので真と見てよいが、確かではない
        Some(true) if or_same => Ok(Tv(Some(true), false)),
        _ => Ok(HUH),
    }
}

/// 中身を決めていない関数の候補（数の係数は小さい整数）
fn library(k: usize, a: f64, b: f64, x: N, complex: bool) -> R<N> {
    let (na, nb): (N, N) = ((C(a, 0.0), 0.0), (C(b, 0.0), 0.0));
    let ax = mul(na, x);
    Ok(match k {
        0 => add(ax, nb),
        1 => mul(nb, through(ax, C::exp)?),
        2 => add(mul(na, mul(x, x)), mul(nb, x)),
        3 => ax,
        4 => mul(nb, elementary("sin", ax, complex)?),
        5 => mul(nb, elementary("cos", ax, complex)?),
        6 => add(mul(mul(x, x), x), ax),
        7 => nb,
        8 => mul(nb, elementary("ln", x, complex)?),
        9 => power(x, na, complex)?,
        10 => div(nb, add(mul(x, x), (one(), 0.0)))?,
        11 => mul(nb, through(mul(x, x), |z| z.neg().exp())?),
        12 => add(through(x, C::exp)?, ax),
        13 => add(mul(mul(x, x), mul(x, x)), mul(nb, mul(x, x))),
        14 => add(elementary("sin", x, complex)?, mul(nb, elementary("cos", x, complex)?)),
        _ => through(ax, C::exp)?,
    })
}

impl<'a> World<'a> {
    pub fn new(sheet: &'a Sheet, seed: u64, left: u64) -> Self {
        World { sheet, seed, vars: RefCell::new(sheet.fixed.clone()), moved: RefCell::default(), left: Cell::new(left), depth: Cell::new(0), imps: Cell::new(0), hits: Cell::new(0), salt: Cell::new(0) }
    }
    fn rng(&self, name: &str) -> Rng {
        let mut h = mix(self.seed.wrapping_mul(0x9e3779b97f4a7c15) ^ 77);
        for b in name.bytes() {
            h = mix(h ^ b as u64);
        }
        Rng(h)
    }
    fn fresh(&self, name: &str) -> Rng {
        self.salt.set(self.salt.get() + 1);
        let mut r = self.rng(name);
        r.0 ^= mix(self.salt.get());
        r
    }

    /// 決めていない文字の値
    fn free(&self, n: &str) -> R<V> {
        if let Some(v) = self.vars.borrow().get(n) {
            return Ok(v.clone());
        }
        // x_1 は、x がベクトルか数列なら、その 1 番目
        if let Some((base, k)) = n.rsplit_once('_') {
            if let (Ok(k), true) = (k.parse::<f64>(), self.sheet.defs.contains_key(base) || self.sheet.kinds.contains_key(base)) {
                if !self.sheet.kinds.contains_key(n) {
                    return self.indexed(base, &[Ex::Num(k)], &format!("{k}"), &mut vec![]);
                }
            }
        }
        let mut r = self.rng(n);
        let v = match self.sheet.kinds.get(n) {
            Some(d) => {
                self.deeper()?;
                let v = self.sample(d, &mut r, &mut vec![]);
                self.depth.set(self.depth.get() - 1);
                v?
            }
            None => self.default(n, &mut r)?,
        };
        if matches!(v, V::N(C(_, i), _) if i == 0.0) && !self.whole_letter(n) {
            self.moved.borrow_mut().push(n.into());
        }
        self.vars.borrow_mut().insert(n.into(), v.clone());
        Ok(v)
    }
    fn whole_letter(&self, n: &str) -> bool {
        match self.sheet.kinds.get(n) {
            Some(d) => {
                let mut y = false;
                d.each(&mut |e| y |= matches!(e, Ex::Base('ℤ' | 'ℕ' | 'ℚ')) || matches!(e, Ex::Set(_)));
                y
            }
            None => matches!(n, "n" | "m" | "k" | "N"),
        }
    }
    fn default(&self, n: &str, r: &mut Rng) -> R<V> {
        let first = n.chars().next().unwrap_or(' ');
        if first.is_uppercase() {
            if n.contains('_') {
                return cannot("番号のある大文字");
            }
            return Ok(num(r.real()));
        }
        Ok(match n {
            "n" | "m" | "k" | "N" => num(r.below(6) as f64 + 1.0),
            "z" | "w" if self.sheet.complex => self.complex(r),
            _ if n.starts_with("vec") => V::M(self.sheet.space, 1, (0..self.sheet.space).map(|_| (C(r.real(), 0.0), 0.0)).collect()),
            _ => num(r.real()),
        })
    }
    fn complex(&self, r: &mut Rng) -> V {
        let y = if r.below(5) == 0 { 0.0 } else { r.real() };
        V::N(C(r.real(), y), 0.0)
    }

    fn get(&self, n: &str, env: &mut Env) -> R<V> {
        if let Some((_, v)) = env.iter().rev().find(|(m, _)| m == n) {
            return Ok(v.clone());
        }
        if let Some(v) = self.sheet.fixed.get(n) {
            return Ok(v.clone());
        }
        match self.sheet.defs.get(n) {
            Some(Def::Val(e)) => {
                self.deeper()?;
                let r = self.value(e, env);
                self.depth.set(self.depth.get() - 1);
                return r;
            }
            Some(Def::Fun(p, _)) if p.len() == 1 => {
                self.deeper()?;
                let r = self.get(&p[0], env).and_then(|x| self.call(n, 0, vec![x], env));
                self.depth.set(self.depth.get() - 1);
                return r;
            }
            Some(_) => return cannot("関数・数列の名前だけの使い方"),
            None => {}
        }
        match n {
            "pi" => return Ok(V::N(C(std::f64::consts::PI, 0.0), 1.3e-16)),
            "e" => return Ok(V::N(C(std::f64::consts::E, 0.0), 1.5e-16)),
            "i" => return Ok(V::N(C(0.0, 1.0), 0.0)),
            "I" | "E" if !self.sheet.kinds.contains_key(n) => return Ok(num(1.0)),
            "O" if !self.sheet.kinds.contains_key(n) => return Ok(num(0.0)),
            _ => {}
        }
        self.free(n)
    }
    /// y=… の y' で、どの文字について微分するか
    fn letter(&self, b: &Ex) -> &'static str {
        if b.mentions("x") || !b.mentions("t") {
            "x"
        } else {
            "t"
        }
    }
    fn deeper(&self) -> R<()> {
        self.depth.set(self.depth.get() + 1);
        if self.depth.get() > 60 {
            return cannot("定義が自分に戻る");
        }
        Ok(())
    }

    fn call(&self, f: &str, primes: usize, args: Vec<V>, env: &mut Env) -> R<V> {
        if primes > 0 {
            // y=… と決めた文字の y'
            if let (Some(Def::Val(b)), [V::N(x, ex)]) = (self.sheet.defs.get(f), &args[..]) {
                let v = self.letter(b);
                return self.diff(v, primes, (*x, *ex), b, env);
            }
            let [V::N(x, ex)] = args[..] else { return cannot("多変数の関数のプライム") };
            return self.slope((x, ex), |s, t| s.call(f, primes - 1, vec![V::N(t, ex)], env));
        }
        match self.sheet.defs.get(f) {
            Some(Def::Fun(p, body)) => {
                let args = match &args[..] {
                    // f(p)（p は点）
                    [V::M(r, 1, v)] if *r == p.len() && *r > 1 => v.iter().map(|x| V::N(x.0, x.1)).collect(),
                    _ => args,
                };
                if p.len() != args.len() {
                    return cannot("引数の数");
                }
                self.deeper()?;
                let n = env.len();
                env.extend(p.iter().cloned().zip(args));
                let r = self.value(body, env);
                env.truncate(n);
                self.depth.set(self.depth.get() - 1);
                r
            }
            Some(_) => cannot("関数でない名前の呼び出し"),
            None => {
                if let [V::N(x, e), V::N(y, g)] = args[..] {
                    return self.two(f, (x, e), (y, g));
                }
                let [V::N(x, e)] = args[..] else { return cannot("決めていない多変数の関数") };
                let mut r = self.rng(f);
                let pick = |r: &mut Rng| [1.0, 2.0, -1.0, 3.0, 0.5, -2.0][r.below(6)];
                let (k, a, b) = (r.below(16), pick(&mut r), pick(&mut r));
                let y = library(k, a, b, (x, e), self.sheet.complex)?;
                Ok(V::N(y.0, y.1))
            }
        }
    }

    /// 決めていない 2 変数の関数の候補
    fn two(&self, f: &str, x: N, y: N) -> R<V> {
        let mut r = self.rng(f);
        let (k, a) = (r.below(6), [1.0, 2.0, -1.0, 3.0][r.below(4)]);
        let c = (C(a, 0.0), 0.0);
        let v = match k {
            0 => mul(mul(x, x), y),
            1 => through(add(x, mul(c, y)), sin)?,
            2 => mul(through(x, C::exp)?, through(mul(c, y), cos)?),
            3 => add(mul(x, mul(x, x)), mul(c, mul(y, y))),
            4 => add(mul(c, mul(x, y)), y),
            _ => div((one(), 0.0), add(add(mul(x, x), mul(y, y)), (one(), 0.0)))?,
        };
        Ok(V::N(v.0, v.1))
    }

    /// 導関数: 6 次の中心差分を 2 つの幅で。幅の差を見積もりにする
    fn slope(&self, x: N, mut f: impl FnMut(&Self, C) -> R<V>) -> R<V> {
        let mut at = |h: f64| -> R<V> {
            let mut s: Option<V> = None;
            for (k, w) in [(1.0, 45.0), (2.0, -9.0), (3.0, 1.0)] {
                for g in [1.0, -1.0] {
                    let v = f(self, x.0.add(C(k * h * g, 0.0)))?;
                    let t = each(&v, |y| Ok((y.0.mul(C(w * g / (60.0 * h), 0.0)), y.1 * f64::abs(w) / (60.0 * h) + EPS * y.0.abs() / h)))?;
                    s = Some(match s {
                        None => t,
                        Some(s) => self.plus(&s, &t, false)?,
                    });
                }
            }
            Ok(s.unwrap())
        };
        let (a, b) = (at(0.016)?, at(0.008)?);
        match (&a, &b) {
            (V::N(p, _), V::N(q, e)) => Ok(V::N(*q, e + 2.0 * p.sub(*q).abs() + x.1 * 10.0)),
            (V::M(r, c, p), V::M(_, _, q)) => Ok(V::M(*r, *c, p.iter().zip(q).map(|(p, q)| (q.0, q.1 + 2.0 * p.0.sub(q.0).abs() + x.1 * 10.0)).collect())),
            _ => cannot("微分"),
        }
    }

    fn plus(&self, a: &V, b: &V, minus: bool) -> R<V> {
        let op = |x: N, y: N| if minus { sub(x, y) } else { add(x, y) };
        Ok(match (a, b) {
            (V::N(x, e), V::N(y, g)) => {
                let r = checked(op((*x, *e), (*y, *g)))?;
                V::N(r.0, r.1)
            }
            (V::M(r, c, x), V::M(r2, c2, y)) if r == r2 && c == c2 => V::M(*r, *c, x.iter().zip(y).map(|(x, y)| op(*x, *y)).collect()),
            // A − 3I: 単位行列は数 1 で運ぶ
            (V::M(r, c, _), V::N(..)) if r == c => self.plus(a, &self.times(b, &unit(*r))?, minus)?,
            (V::N(..), V::M(r, c, _)) if r == c => self.plus(&self.times(a, &unit(*r))?, b, minus)?,
            _ => return cannot("形の違う和"),
        })
    }
    fn times(&self, a: &V, b: &V) -> R<V> {
        match (a, b) {
            (V::N(x, e), _) => each(b, |y| checked(mul((*x, *e), y))),
            (_, V::N(y, e)) => each(a, |x| checked(mul(x, (*y, *e)))),
            (V::M(..), V::M(..)) => product(a, b),
            _ => cannot("真偽の積"),
        }
    }

    pub fn number(&self, e: &Ex, env: &mut Env) -> R<N> {
        match self.value(e, env)? {
            V::N(z, e) => Ok((z, e)),
            _ => cannot("数でない所"),
        }
    }
    fn int(&self, e: &Ex, env: &mut Env) -> R<i64> {
        let (z, d) = self.number(e, env)?;
        if z.1 == 0.0 && (z.0 - z.0.round()).abs() <= 1e-9 + d && z.0.abs() < 1e15 {
            return Ok(z.0.round() as i64);
        }
        Err(Er::Undef)
    }

    pub fn value(&self, e: &Ex, env: &mut Env) -> R<V> {
        if self.left.get() == 0 || env.len() > 200 {
            return Err(Er::Heavy);
        }
        self.left.set(self.left.get() - 1);
        Ok(match e {
            Ex::Num(n) => num(*n),
            Ex::Inf => V::N(C(f64::INFINITY, 0.0), 0.0),
            Ex::Var(n) => self.get(n, env)?,
            Ex::Sub(n, subs, text) => self.indexed(n, subs, text, env)?,
            Ex::Call(f, p, a) => {
                let a = if a.is_empty() && self.sheet.field && *p == 0 {
                    self.params_of(f)?.iter().map(|x| self.get(x, env)).collect::<R<_>>()?
                } else if a.is_empty() {
                    let x = match self.sheet.defs.get(f) {
                        Some(Def::Fun(p, _)) if p.len() == 1 => p[0].clone(),
                        Some(Def::Val(b)) if *p > 0 => self.letter(b).into(),
                        Some(_) => return cannot("関数の名前だけの使い方"),
                        None => "x".into(),
                    };
                    vec![self.get(&x, env)?]
                } else {
                    a.iter().map(|a| self.value(a, env)).collect::<R<_>>()?
                };
                self.call(f, *p, a, env)?
            }
            Ex::Neg(a) => each(&self.value(a, env)?, |x| Ok((x.0.neg(), x.1)))?,
            Ex::Add(a, b) | Ex::Take(a, b) => {
                let (x, y) = (self.value(a, env)?, self.value(b, env)?);
                self.plus(&x, &y, matches!(e, Ex::Take(..)))?
            }
            Ex::Mul(a, b) => {
                let (x, y) = (self.value(a, env)?, self.value(b, env)?);
                self.times(&x, &y)?
            }
            Ex::Dot(a, b) => {
                let (x, y) = (self.value(a, env)?, self.value(b, env)?);
                match (&x, &y) {
                    (V::M(r, 1, v), V::M(r2, 1, _)) if r == r2 && *r > 1 => {
                        if self.sheet.complex {
                            return cannot("複素ベクトルの内積の向き");
                        }
                        product(&V::M(1, *r, v.clone()), &y)?
                    }
                    _ => self.times(&x, &y)?,
                }
            }
            Ex::Cross(a, b) => {
                let (x, y) = (self.value(a, env)?, self.value(b, env)?);
                match (&x, &y) {
                    (V::M(3, 1, p), V::M(3, 1, q)) => {
                        let c = |i: usize, j: usize| sub(mul(p[i], q[j]), mul(p[j], q[i]));
                        V::M(3, 1, vec![c(1, 2), c(2, 0), c(0, 1)])
                    }
                    (V::N(..), V::N(..)) => self.times(&x, &y)?,
                    _ => return cannot("× の意味"),
                }
            }
            Ex::Div(a, b) => {
                let d = self.number(b, env)?;
                each(&self.value(a, env)?, |x| checked(div(x, d)?))?
            }
            Ex::Pow(a, b) => self.raise(a, b, env)?,
            Ex::Fact(a) => {
                let n = self.int(a, env)?;
                if !(0..=170).contains(&n) {
                    return Err(Er::Undef);
                }
                let f = (1..=n).fold(1.0, |s, k| s * k as f64);
                V::N(C(f, 0.0), if n <= 18 { 0.0 } else { f * 1e-15 })
            }
            Ex::Tuple(v) => {
                let w: Vec<N> = v.iter().map(|e| self.number(e, env)).collect::<R<_>>()?;
                V::M(w.len(), 1, w)
            }
            Ex::Mat(rows) => {
                // 区画で書いた行列は読まない
                let w: Vec<N> = rows.iter().flatten().map(|e| self.number(e, env)).collect::<R<_>>()?;
                if w.len() == 1 {
                    V::N(w[0].0, w[0].1)
                } else {
                    V::M(rows.len(), rows[0].len(), w)
                }
            }
            Ex::Cases(v) => {
                for (x, c) in v {
                    match c {
                        None => return self.value(x, env),
                        Some(c) => match self.truth(c, env)? {
                            Tv(Some(true), true) => return self.value(x, env),
                            Tv(Some(false), true) => {}
                            _ => return Err(Er::Undef),
                        },
                    }
                }
                return Err(Er::Undef);
            }
            Ex::Fun(f, a) => self.fun(f, a, env)?,
            Ex::Folded(f, n, a, b, body) => self.folded(*f, n, a, b, body, env)?,
            Ex::Over(f, names, c, body) => self.over(*f, names, c, body, env)?,
            Ex::Circle(z, c, body) => self.circle(z, c, body, env)?,
            Ex::Diff(n, k, body) => {
                let (x, ex) = self.number(&Ex::Var(n.clone()), env)?;
                let mut odd = false;
                body.each(&mut |e| odd |= matches!(e, Ex::Fun("conj" | "abs" | "Re" | "Im" | "arg", _)));
                if odd && x.1 != 0.0 {
                    return cannot("正則でない関数の複素微分");
                }
                self.diff(n, *k, (x, ex), body, env)?
            }
            Ex::Res(n, a, body) => self.residue(n, a, body, env)?,
            Ex::Partial(f, by, a) => {
                let p = self.params_of(f)?;
                let at: Vec<V> = if a.is_empty() { p.iter().map(|x| self.get(x, env)).collect::<R<_>>()? } else { a.iter().map(|a| self.value(a, env)).collect::<R<_>>()? };
                let which: Vec<usize> = by.iter().map(|b| p.iter().position(|q| q == b).ok_or(Er::Cannot("偏微分の文字".into()))).collect::<R<_>>()?;
                if at.len() != p.len() || which.len() > 3 {
                    return cannot("偏導関数の引数");
                }
                self.partial(f, &which, at, env)?
            }
            Ex::Nabla(k, body) => self.nabla(k, body, env)?,
            Ex::Lim(n, a, side, body) => self.limit(n, a, *side, body, env)?,
            Ex::Best(top, n, d, body) => self.best(*top, n, d, body, env)?,
            _ if truth(e) => V::B(self.truth(e, env)?),
            _ => return cannot("集合を数として使う所"),
        })
    }

    fn diff(&self, n: &str, k: usize, x: N, body: &Ex, env: &mut Env) -> R<V> {
        if k == 0 {
            env.push((n.into(), V::N(x.0, x.1)));
            let r = self.value(body, env);
            env.pop();
            return r;
        }
        if k > 4 {
            return cannot("5 階より高い微分");
        }
        self.slope(x, |s, t| s.diff(n, k - 1, (t, x.1), body, env))
    }

    /// 関数を決めたときの文字。決めていない関数は (x, y)
    fn params_of(&self, f: &str) -> R<Vec<String>> {
        Ok(match self.sheet.defs.get(f) {
            Some(Def::Fun(p, _)) => p.clone(),
            None => vec!["x".into(), "y".into()],
            _ => return cannot("偏微分する関数"),
        })
    }
    fn partial(&self, f: &str, by: &[usize], at: Vec<V>, env: &mut Env) -> R<V> {
        let Some((k, rest)) = by.split_last() else { return self.call(f, 0, at, env) };
        let V::N(x, e) = at[*k] else { return cannot("偏微分の点") };
        self.slope((x, e), |s, t| {
            let mut a = at.clone();
            a[*k] = V::N(t, e);
            s.partial(f, rest, a, env)
        })
    }

    /// 座標 x, y（z もある一覧では z まで）での ∇
    fn nabla(&self, k: &str, body: &Ex, env: &mut Env) -> R<V> {
        // ∇f(a,b) は、∇f の点 (a,b) での値。∇f(n) は差分
        if let Ex::Call(f, 0, a) = body {
            if !a.is_empty() && !a.iter().all(|a| matches!(a, Ex::Var(x) if matches!(x.as_str(), "x" | "y" | "z"))) {
                let n = self.params_of(f)?.len();
                let at: Vec<V> = a.iter().map(|a| self.value(a, env)).collect::<R<_>>()?;
                let at = match &at[..] {
                    [V::M(r, 1, v)] if *r == n => v.iter().map(|x| V::N(x.0, x.1)).collect(),
                    _ => at,
                };
                if k != "grad" || at.len() != n || n < 2 {
                    return cannot("∇ の点");
                }
                let v = (0..n).map(|i| if let V::N(z, e) = self.partial(f, &[i], at.clone(), env)? { Ok((z, e)) } else { cannot("∇ の成分") }).collect::<R<Vec<N>>>()?;
                return Ok(V::M(n, 1, v));
            }
        }
        // 決めていない場・位置ベクトルの長さ r は、座標の関数のつもり
        let mut odd = false;
        body.each(&mut |e| odd |= matches!(e, Ex::Var(n) if !self.sheet.defs.contains_key(n) && !self.sheet.fixed.contains_key(n) && (n.starts_with("vec_") || matches!(n.as_str(), "r" | "rho" | "u" | "v" | "w") || n.chars().all(char::is_uppercase))));
        if odd {
            return cannot("決めていない場の ∇");
        }
        let here = |s: &Self, by: &[usize], env: &mut Env| -> R<V> { s.along(by, body, env) };
        let first = here(self, &[], env)?;
        let n = match (&first, k) {
            (V::M(r, 1, _), "div" | "rot") => *r,
            (V::N(..), "grad" | "lap") => if self.sheet.solid { 3 } else { 2 },
            (V::M(..), "lap") => if self.sheet.solid { 3 } else { 2 },
            _ => return cannot("∇ の相手"),
        };
        let part = |v: V, i: usize| match v {
            V::M(_, 1, v) if i < v.len() => Ok(v[i]),
            V::N(z, e) => Ok((z, e)),
            _ => cannot("∇ の成分"),
        };
        match k {
            "grad" => {
                let v = (0..n).map(|i| part(here(self, &[i], env)?, 0)).collect::<R<Vec<N>>>()?;
                Ok(V::M(n, 1, v))
            }
            "lap" => {
                let mut s = here(self, &[0, 0], env)?;
                for i in 1..n {
                    s = self.plus(&s, &here(self, &[i, i], env)?, false)?;
                }
                Ok(s)
            }
            "div" => {
                let mut s: N = (C(0.0, 0.0), 0.0);
                for i in 0..n {
                    s = add(s, part(here(self, &[i], env)?, i)?);
                }
                Ok(V::N(s.0, s.1))
            }
            _ => {
                let d = (0..n).map(|i| here(self, &[i], env)).collect::<R<Vec<V>>>()?;
                let c = |i: usize, j: usize| -> R<N> { Ok(sub(part(d[i].clone(), j)?, part(d[j].clone(), i)?)) };
                if n == 2 {
                    let z = c(0, 1)?;
                    return Ok(V::N(z.0, z.1));
                }
                if n != 3 {
                    return cannot("回転の次元");
                }
                Ok(V::M(3, 1, vec![c(1, 2)?, c(2, 0)?, c(0, 1)?]))
            }
        }
    }
    /// 中身を、座標の番号 by について順に微分した値
    fn along(&self, by: &[usize], body: &Ex, env: &mut Env) -> R<V> {
        let Some((k, rest)) = by.split_last() else {
            // 関数の名前だけなら、座標での値
            if let Ex::Call(f, 0, a) | Ex::Partial(f, _, a) = body {
                if a.is_empty() && matches!(body, Ex::Call(..)) {
                    let p = self.params_of(f)?;
                    let at = p.iter().map(|x| self.get(x, env)).collect::<R<Vec<V>>>()?;
                    return self.call(f, 0, at, env);
                }
            }
            return self.value(body, env);
        };
        let name = ["x", "y", "z"][*k];
        let V::N(x, e) = self.get(name, env)? else { return cannot("座標") };
        self.slope((x, e), |s, t| {
            env.push((name.into(), V::N(t, e)));
            let r = s.along(rest, body, env);
            env.pop();
            r
        })
    }

    /// 点のまわりの小さい円で積分した留数。半径を変えて同じなら、中にほかの極は無い
    fn residue(&self, z: &str, a: &Ex, body: &Ex, env: &mut Env) -> R<V> {
        let (a, _) = self.number(a, env)?;
        if !a.finite() {
            return cannot("無限遠点の留数");
        }
        // 関数の名前だけの中身
        let run = |r: f64, env: &mut Env| -> R<N> {
            let n = 64;
            let mut s: N = (C(0.0, 0.0), 0.0);
            for k in 0..n {
                let t = std::f64::consts::TAU * (k as f64 + 0.31) / n as f64;
                let u = C(r * t.cos(), r * t.sin());
                let at = V::N(a.add(u), 0.0);
                let y = match body {
                    Ex::Call(f, 0, v) if v.is_empty() => self.call(f, 0, vec![at], env)?,
                    _ => self.with(z, at, body, env)?,
                };
                let V::N(y, e) = y else { return cannot("留数の中身") };
                s = add(s, mul((y, e), (C(u.0 / n as f64, u.1 / n as f64), EPS * r)));
            }
            Ok(s)
        };
        let (p, q) = (run(0.07, env)?, run(0.004, env)?);
        let d = p.0.sub(q.0).abs().max(run(0.02, env)?.0.sub(q.0).abs());
        if d > 1e-6 * (1.0 + p.0.abs()) {
            return cannot("留数が落ち着かない");
        }
        Ok(V::N(p.0, p.1 + 3.0 * d))
    }

    fn indexed(&self, n: &str, subs: &[Ex], text: &str, env: &mut Env) -> R<V> {
        let full = format!("{n}_{text}");
        if env.iter().any(|(m, _)| *m == full) || self.sheet.defs.contains_key(&full) || self.sheet.fixed.contains_key(&full) || self.sheet.kinds.contains_key(&full) {
            return self.get(&full, env);
        }
        if let Some(Def::Seq(p, s, body)) = self.sheet.defs.get(n) {
            let [k] = subs else { return cannot("添字の数") };
            let k = self.int(k, env)?;
            let key = format!("{n}_{k}");
            if let Some(Def::Val(v)) = self.sheet.defs.get(&key) {
                return self.value(v, env);
            }
            if let Some(v) = self.sheet.fixed.get(&key).or(self.vars.borrow().get(&key)) {
                return Ok(v.clone());
            }
            let back = body.mentions(n);
            if back && k.abs() > 400 {
                return Err(Er::Heavy);
            }
            if back && self.depth.get() > 50 {
                return cannot("漸化式の段が深い");
            }
            // 漸化式は小さい番号から順に
            let low = self.sheet.defs.keys().chain(self.sheet.fixed.keys()).filter_map(|d| d.strip_prefix(&format!("{n}_"))?.parse::<i64>().ok()).min();
            if back {
                let Some(low) = low else { return cannot("初めの値の無い漸化式") };
                if k < low {
                    return Err(Er::Undef);
                }
            }
            self.deeper()?;
            env.push((p.clone(), num((k - s) as f64)));
            let r = self.value(body, env);
            env.pop();
            self.depth.set(self.depth.get() - 1);
            let r = r?;
            if back {
                self.vars.borrow_mut().insert(key, r.clone());
            }
            return Ok(r);
        }
        let known = env.iter().any(|(m, _)| m == n) || self.sheet.defs.contains_key(n) || self.sheet.kinds.contains_key(n) || self.sheet.fixed.contains_key(n);
        if known {
            let v = self.get(n, env)?;
            let V::M(r, c, v) = v else { return cannot("数の名前に付いた添字") };
            let mut ks = vec![];
            for s in subs {
                match s {
                    Ex::Mul(a, b) => ks.extend([self.int(a, env)?, self.int(b, env)?]),
                    Ex::Num(x) if c > 1 && subs.len() == 1 && *x >= 11.0 && *x < 100.0 => ks.extend([*x as i64 / 10, *x as i64 % 10]),
                    _ => ks.push(self.int(s, env)?),
                }
            }
            let (i, j) = match ks[..] {
                [i] if c == 1 || r == 1 => (i, 1),
                [i, j] => (i, j),
                _ => return cannot("行列の添字"),
            };
            let (i, j) = if r == 1 && ks.len() == 1 { (1, i) } else { (i, j) };
            if i < 1 || j < 1 || i as usize > r || j as usize > c {
                return Err(Er::Undef);
            }
            let x = v[(i as usize - 1) * c + j as usize - 1];
            return Ok(V::N(x.0, x.1));
        }
        if n.chars().next().is_some_and(char::is_uppercase) {
            return cannot("決めていない大文字");
        }
        // 番号の文字が束縛されていれば x_(i) の i 番目、そうでなければ 1 つの名前
        let [s] = subs else { return cannot("添字の数") };
        let tied = {
            let mut y = false;
            s.each(&mut |e| y |= matches!(e, Ex::Var(v) if env.iter().any(|(m, _)| m == v) || matches!(v.as_str(), "n" | "k" | "m")));
            y || matches!(s, Ex::Num(_))
        };
        if !tied {
            return self.free(&full);
        }
        let k = self.int(s, env)?;
        self.free(&format!("{n}_{k}"))
    }

    fn raise(&self, a: &Ex, b: &Ex, env: &mut Env) -> R<V> {
        let p = self.value(a, env)?;
        let q = self.value(b, env)?;
        match (&p, &q) {
            (V::N(x, e), V::N(y, g)) => {
                // e^(z) は指数関数（複素数の指数でも 1 つに決まる）
                if matches!(a, Ex::Var(n) if n == "e") && !self.sheet.defs.contains_key("e") && !self.sheet.fixed.contains_key("e") {
                    let r = through((*y, *g), C::exp)?;
                    return Ok(V::N(r.0, r.1));
                }
                let r = power((*x, *e), (*y, *g), self.sheet.complex)?;
                Ok(V::N(r.0, r.1))
            }
            (V::M(n, m, _), V::N(..)) => {
                if n != m {
                    // |v|^2 を v^2 と書く流儀がある
                    return cannot("ベクトルの冪");
                }
                let k = self.int(b, env)?;
                if k.abs() > 64 {
                    return Err(Er::Undef);
                }
                let base = if k < 0 { inverse(&p)? } else { p.clone() };
                let mut r = unit(*n);
                for _ in 0..k.abs() {
                    r = product(&r, &base)?;
                }
                Ok(r)
            }
            (V::N(..), V::M(n, m, v)) if n == m && matches!(a, Ex::Var(x) if x == "e") => {
                let size: f64 = v.iter().map(|x| x.0.abs()).fold(0.0, f64::max) * *n as f64;
                let s = size.max(1.0).log2().ceil() as i32 + 3;
                if s > 12 {
                    return Err(Er::Undef);
                }
                let small = each(&q, |x| Ok((x.0.mul(C(0.5f64.powi(s), 0.0)), x.1 * 0.5f64.powi(s))))?;
                let (mut sum, mut t) = (unit(*n), unit(*n));
                for k in 1..18 {
                    t = each(&product(&t, &small)?, |x| div(x, (C(k as f64, 0.0), 0.0)))?;
                    sum = self.plus(&sum, &t, false)?;
                }
                for _ in 0..s {
                    sum = product(&sum, &sum)?;
                }
                Ok(sum)
            }
            _ => cannot("行列の冪"),
        }
    }

    fn fun(&self, f: &str, a: &[Ex], env: &mut Env) -> R<V> {
        if f == "abs" && a.len() == 1 && self.is_set(&a[0], env) {
            let Some(v) = self.list(&a[0], env)? else { return cannot("元の数を数えられない集合") };
            return Ok(num(self.distinct(v)?.len() as f64));
        }
        let v: Vec<V> = a.iter().map(|a| self.value(a, env)).collect::<R<_>>()?;
        let ints = || -> R<Vec<i64>> {
            v.iter()
                .map(|v| match v {
                    V::N(C(x, y), e) if *y == 0.0 && *e <= 1e-9 && x.fract() == 0.0 && x.abs() < 9e15 => Ok(*x as i64),
                    V::N(..) => Err(Er::Undef),
                    _ => cannot("整数の関数の引数"),
                })
                .collect()
        };
        let plain = |v: &V| match v {
            V::N(z, e) => Ok((*z, *e)),
            _ => cannot("関数の引数が数でない"),
        };
        let gcd = |mut a: i64, mut b: i64| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a.abs()
        };
        Ok(match (f, &v[..]) {
            ("transpose" | "adjoint", [V::N(z, e)]) => V::N(if f == "adjoint" { C(z.0, -z.1) } else { *z }, *e),
            ("transpose" | "adjoint", [V::M(r, c, v)]) => V::M(
                *c,
                *r,
                (0..r * c)
                    .map(|k| {
                        let x = v[(k % r) * c + k / r];
                        if f == "adjoint" {
                            (C(x.0 .0, -x.0 .1), x.1)
                        } else {
                            x
                        }
                    })
                    .collect(),
            ),
            ("det", [V::M(r, c, v)]) if r == c => {
                let d = det(*r, v)?;
                V::N(d.0, d.1)
            }
            ("tr", [V::M(r, c, v)]) if r == c => {
                let d = (0..*r).fold((C(0.0, 0.0), 0.0), |s, i| add(s, v[i * c + i]));
                V::N(d.0, d.1)
            }
            ("rank", [V::M(r, c, v)]) => {
                let (_, k, sure) = eliminate(*r, *c, v)?;
                if !sure {
                    return Err(Er::Undef);
                }
                num(k as f64)
            }
            ("abs" | "norm", [V::M(r, c, v)]) => {
                if *c != 1 && *r != 1 {
                    return cannot("行列のノルムか行列式か");
                }
                let s = v.iter().fold((C(0.0, 0.0), 0.0), |s, x| add(s, mul((C(x.0 .0, -x.0 .1), x.1), *x)));
                let r = elementary("sqrt", s, false)?;
                V::N(r.0, r.1)
            }
            ("norm", [V::N(..)]) => return cannot("数のノルム"),
            ("conj", [V::M(..)]) => each(&v[0], |x| Ok((C(x.0 .0, -x.0 .1), x.1)))?,
            ("max" | "min", _) if !v.is_empty() => {
                let mut best = plain(&v[0])?;
                for x in &v[1..] {
                    let x = plain(x)?;
                    if x.0 .1 != 0.0 || best.0 .1 != 0.0 {
                        return Err(Er::Undef);
                    }
                    if (x.0 .0 > best.0 .0) == (f == "max") {
                        best = (x.0, x.1.max(best.1));
                    }
                }
                V::N(best.0, best.1)
            }
            ("gcd", _) => num(ints()?.into_iter().fold(0, gcd) as f64),
            ("lcm", _) => num(ints()?.into_iter().fold(1, |a, b| if a == 0 || b == 0 { 0 } else { (a / gcd(a, b) * b).abs() }) as f64),
            ("mod", [..]) if v.len() == 2 => {
                let k = ints()?;
                if k[1] <= 0 {
                    return Err(Er::Undef);
                }
                num(k[0].rem_euclid(k[1]) as f64)
            }
            ("nCr" | "nPr", [..]) if v.len() == 2 => {
                let k = ints()?;
                let (n, r) = (k[0], k[1]);
                if n < 0 {
                    return Err(Er::Undef);
                }
                let mut t = 1.0;
                if r < 0 || r > n {
                    t = 0.0;
                } else {
                    for j in 0..r {
                        t *= (n - j) as f64;
                        if f == "nCr" {
                            t /= (j + 1) as f64;
                        }
                    }
                }
                V::N(C(t, 0.0), if t < 9e15 { 0.0 } else { t * 1e-14 })
            }
            ("logbase", [b, x]) => {
                let (b, x) = (plain(b)?, plain(x)?);
                let d = div(elementary("ln", x, self.sheet.complex)?, elementary("ln", b, self.sheet.complex)?)?;
                V::N(d.0, d.1)
            }
            ("surd", [x, n]) => {
                let (x, n) = (plain(x)?, plain(n)?);
                let odd = n.0 .0.fract() == 0.0 && n.0 .0 as i64 % 2 != 0;
                if x.0 .1 == 0.0 && x.0 .0 < 0.0 && odd && !self.sheet.complex {
                    let r = power((x.0.neg(), x.1), div((one(), 0.0), n)?, false)?;
                    return Ok(V::N(r.0.neg(), r.1));
                }
                let r = power(x, div((one(), 0.0), n)?, self.sheet.complex)?;
                V::N(r.0, r.1)
            }
            ("phi" | "mu" | "tau" | "sigma" | "omega", [_]) => {
                let n = ints()?[0];
                if !(1..=1_000_000).contains(&n) {
                    return Err(Er::Undef);
                }
                num(arithmetic(f, n) as f64)
            }
            ("gamma", [x]) => {
                let x = plain(x)?;
                if x.0 .1 == 0.0 && x.0 .0 <= 0.0 && (x.0 .0 - x.0 .0.round()).abs() < 1e-6 {
                    return Err(Er::Undef);
                }
                let r = through(x, gamma)?;
                if x.1 == 0.0 && whole(x.0) && x.0 .0 < 18.0 && x.0 .1 == 0.0 {
                    return Ok(num((1..x.0 .0 as i64).fold(1.0, |s, k| s * k as f64)));
                }
                V::N(r.0, r.1 + 1e-13 * r.0.abs())
            }
            ("root", [_]) => {
                let n = ints()?[0];
                if n < 1 {
                    return Err(Er::Undef);
                }
                let t = std::f64::consts::TAU / n as f64;
                V::N(C(t.cos(), t.sin()), 3e-16)
            }
            ("zeta", [x]) => {
                let x = plain(x)?;
                if x.0 .0 < 1.5 {
                    return cannot("ゼータ関数の解析接続");
                }
                // オイラー・マクローリン
                let s = x.0;
                let p = |n: f64, s: C| s.neg().mul(C(n.ln(), 0.0)).exp();
                let n = 30.0;
                let mut t = (1..30).fold(C(0.0, 0.0), |t, k| t.add(p(k as f64, s)));
                t = t.add(p(n, s).mul(C(0.5, 0.0))).add(p(n, s.sub(one())).div(s.sub(one())));
                let b = s.mul(p(n, s.add(one())));
                t = t.add(b.mul(C(1.0 / 12.0, 0.0)));
                t = t.sub(b.mul(s.add(one())).mul(s.add(C(2.0, 0.0))).mul(C(1.0 / (720.0 * n * n), 0.0)));
                V::N(t, 1e-9 + x.1 * 10.0)
            }
            (_, [x]) => {
                let r = elementary(f, plain(x)?, self.sheet.complex)?;
                V::N(r.0, r.1)
            }
            _ => return cannot(format!("関数 {f}")),
        })
    }

    // ---- 和・積・積分・極限 ----
    fn with(&self, n: &str, v: V, body: &Ex, env: &mut Env) -> R<V> {
        env.push((n.into(), v));
        let r = self.value(body, env);
        env.pop();
        r
    }
    fn folded(&self, f: Fold, n: &str, a: &Ex, b: &Ex, body: &Ex, env: &mut Env) -> R<V> {
        if f == Fold::Int {
            return self.integral(n, a, b, body, env);
        }
        let a = self.int(a, env)?;
        let (hi, _) = self.number(b, env)?;
        let join = |s: &World, x: Option<V>, y: V| match x {
            None => Ok(y),
            Some(x) if f == Fold::Sum => s.plus(&x, &y, false),
            Some(x) => s.times(&x, &y),
        };
        if hi.0.is_finite() {
            let b = self.int(b, env)?;
            if b - a > 20000 {
                return Err(Er::Heavy);
            }
            let mut s = None;
            for k in a..=b {
                s = Some(join(self, s, self.with(n, num(k as f64), body, env)?)?);
            }
            return Ok(s.unwrap_or(num((f == Fold::Prod) as u8 as f64)));
        }
        if hi.0 < 0.0 {
            return Err(Er::Undef);
        }
        // 無限の和・積: 2^k 項までの値の並びから極限を見積もる
        let (mut s, mut seen, mut small, mut steps) = (None, vec![], 0, vec![]);
        for j in 0..4096i64 {
            let t = match self.with(n, num((a + j) as f64), body, env) {
                // 階乗のあふれ: 小さい項が続いていれば、そこで終わり
                Err(Er::Undef) if small >= 4 => return s.ok_or(Er::Undef),
                t => t?,
            };
            let V::N(z, _) = t else { return cannot("行列の無限和") };
            let tiny = if f == Fold::Sum { z.abs() } else { z.sub(one()).abs() };
            s = Some(join(self, s, t)?);
            let Some(V::N(now, e)) = s else { unreachable!() };
            if !now.finite() {
                return Err(Er::Undef);
            }
            small = if tiny <= 1e-17 * (1.0 + now.abs()) { small + 1 } else { 0 };
            if small >= 24 {
                return Ok(V::N(now, e + 1e-15 * now.abs()));
            }
            if (j + 1i64).count_ones() == 1 && j >= 7 {
                seen.push((now, e));
                steps.push(tiny);
            }
        }
        // 項が 0 に近づいていなければ、2^k 項までの和が同じでも収束しない
        if steps[steps.len() - 1] > 0.7 * steps[steps.len() - 4] {
            return cannot("級数が落ち着かない");
        }
        let r = settle(&seen)?;
        Ok(V::N(r.0, r.1))
    }

    fn integral(&self, n: &str, a: &Ex, b: &Ex, body: &Ex, env: &mut Env) -> R<V> {
        let (a, b) = (self.number(a, env)?, self.number(b, env)?);
        if a.0 .1 != 0.0 || b.0 .1 != 0.0 {
            return cannot("複素数の端の積分");
        }
        let (lo, hi) = (a.0 .0, b.0 .0);
        if lo == hi {
            return Ok(num(0.0));
        }
        // 二重指数の変数変換。x と重み
        let at = |t: f64| -> (f64, f64) {
            let (s, c) = (std::f64::consts::FRAC_PI_2 * t.sinh(), std::f64::consts::FRAC_PI_2 * t.cosh());
            match (lo.is_finite(), hi.is_finite()) {
                (true, true) => {
                    let w = (hi - lo) / 2.0;
                    let q = (-s.abs()).exp() / s.cosh(); // 1 − |tanh s|
                    let x = if s < 0.0 { lo + w * q } else { hi - w * q };
                    (x, w * c / (s.cosh() * s.cosh()))
                }
                (true, false) => (lo + s.exp(), c * s.exp()),
                (false, true) => (hi - s.exp(), c * s.exp()),
                _ => (s.sinh(), c * s.cosh()),
            }
        };
        let end = if lo.is_finite() && hi.is_finite() { 3.4 } else { 4.2 };
        let mut sharp = false;
        body.each(&mut |e| sharp |= matches!(e, Ex::Num(x) if *x >= 1000.0));
        if sharp {
            return cannot("鋭い山があり得る積分");
        }
        // 長さが無限の範囲: 値が小さすぎる・大きすぎる文字があると、山の位置と幅が刻みに合わない
        if !(lo.is_finite() && hi.is_finite()) {
            let odd = |v: &V| matches!(v, V::N(z, _) if (z.abs() != 0.0 && z.abs() < 0.1) || z.abs() > 9.0);
            if env.iter().any(|(_, v)| odd(v)) || self.vars.borrow().values().any(odd) {
                return Err(Er::Undef);
            }
        }
        let slack = (a.1 + b.1) * 10.0;
        let mut total = (C(0.0, 0.0), 0.0);
        let mut last: Option<N> = None;
        let mut h = 0.5;
        for level in 0..6 {
            let m = (end / h) as i64;
            for k in -m..=m {
                if level > 0 && k % 2 == 0 {
                    continue;
                }
                let (x, w) = at(k as f64 * h);
                if x <= lo.min(hi) || x >= lo.max(hi) || w.abs() < 1e-300 || !x.is_finite() || !w.is_finite() {
                    continue;
                }
                let y = match self.with(n, V::N(C(x, 0.0), 0.0), body, env) {
                    Ok(V::N(z, e)) if z.finite() => (z, e),
                    Ok(V::N(..)) | Err(Er::Undef) if k.abs() as f64 * h > 2.5 => continue,
                    Ok(V::N(..)) => return Err(Er::Undef),
                    Ok(_) => return cannot("ベクトルの積分"),
                    Err(e) => return Err(e),
                };
                total = add(total, mul(y, (C(w, 0.0), 0.0)));
            }
            let now: N = (total.0.mul(C(h, 0.0)), total.1 * h);
            if !now.0.finite() {
                return Err(Er::Undef);
            }
            if let Some(l) = last {
                let d = l.0.sub(now.0).abs();
                if (level >= 3 && d <= 1e-11 * (1.0 + now.0.abs())) || (level == 5 && d <= 1e-5 * (1.0 + now.0.abs())) {
                    return Ok(V::N(now.0, now.1 + 3.0 * d + 1e-13 * now.0.abs() + slack));
                }
            }
            last = Some(now);
            h /= 2.0;
        }
        cannot("数値積分が落ち着かない")
    }

    fn circle(&self, z: &str, c: &Ex, body: &Ex, env: &mut Env) -> R<V> {
        let Ex::Chain(l, r) = c else { return cannot("積分路") };
        let ([(Rel::Eq, r)], Ex::Fun("abs", a)) = (&r[..], &**l) else { return cannot("積分路") };
        let mid = match &a[0] {
            Ex::Var(n) if n == z => num(0.0),
            Ex::Take(p, q) if matches!(&**p, Ex::Var(n) if n == z) && !q.mentions(z) => self.value(q, env)?,
            Ex::Add(p, q) if matches!(&**p, Ex::Var(n) if n == z) && !q.mentions(z) => self.value(&Ex::Neg(q.clone()), env)?,
            _ => return cannot("積分路"),
        };
        let V::N(mid, _) = mid else { return cannot("積分路") };
        let (r, _) = self.number(r, env)?;
        if r.1 != 0.0 || r.0 <= 0.0 {
            return Err(Er::Undef);
        }
        let run = |n: usize, env: &mut Env| -> R<N> {
            let mut s: N = (C(0.0, 0.0), 0.0);
            for k in 0..n {
                let t = std::f64::consts::TAU * (k as f64 + 0.37) / n as f64;
                let u = C(r.0 * t.cos(), r.0 * t.sin());
                let V::N(y, e) = self.with(z, V::N(mid.add(u), 0.0), body, env)? else { return cannot("線積分の中身") };
                s = add(s, mul((y, e), (C(-u.1, u.0), EPS * r.0)));
            }
            Ok(mul(s, (C(std::f64::consts::TAU / n as f64, 0.0), 0.0)))
        };
        let (mut a, mut n) = (run(64, env)?, 128);
        while n <= 2048 {
            let b = run(n, env)?;
            let d = a.0.sub(b.0).abs();
            if d <= 1e-9 * (1.0 + b.0.abs()) {
                return Ok(V::N(b.0, b.1 + 2.0 * d + 1e-14));
            }
            (a, n) = (b, n * 2);
        }
        cannot("線積分が落ち着かない")
    }

    fn limit(&self, n: &str, a: &Ex, side: i8, body: &Ex, env: &mut Env) -> R<V> {
        let (a, _) = self.number(a, env)?;
        let mut sharp = false;
        body.each(&mut |e| sharp |= matches!(e, Ex::Num(x) if *x >= 100.0) || matches!(e, Ex::Pow(a, b) if matches!((&**a, &**b), (Ex::Num(a), Ex::Num(b)) if a.powf(*b) >= 100.0)));
        if sharp {
            return cannot("大きな数のある極限");
        }
        let one_side = |env: &mut Env, s: f64, from: i32| -> R<N> {
            let mut v = vec![];
            for k in from..from + 10 {
                let x = if a.0.is_finite() { a.add(C(s * 0.5f64.powi(k), 0.0)) } else { C(a.0.signum() * 2f64.powi(k), 0.0) };
                let V::N(y, e) = self.with(n, V::N(x, 0.0), body, env)? else { return cannot("数でない極限") };
                v.push((y, e));
            }
            settle(&v)
        };
        if !a.0.is_finite() {
            let r = one_side(env, 1.0, 3)?;
            return Ok(V::N(r.0, r.1));
        }
        let sides: &[f64] = match side {
            1 => &[1.0],
            -1 => &[-1.0],
            _ => &[1.0, -1.0],
        };
        let v: Vec<N> = sides.iter().map(|s| one_side(env, *s, 4)).collect::<R<_>>()?;
        if v.len() == 2 && same(v[0], v[1]).0 != Some(true) {
            return Err(Er::Undef);
        }
        Ok(V::N(v[0].0, v.iter().map(|x| x.1).fold(0.0, f64::max)))
    }

    fn best(&self, top: bool, n: &str, d: &Ex, body: &Ex, env: &mut Env) -> R<V> {
        let keep = |a: Option<N>, b: N| match a {
            Some(a) if (a.0 .0 >= b.0 .0) == top => Some(a),
            _ => Some(b),
        };
        let real = |v: V| match v {
            V::N(C(x, y), e) if y == 0.0 => Ok((C(x, 0.0), e)),
            V::N(..) => Err(Er::Undef),
            _ => cannot("数でない最大・最小"),
        };
        if let Some(v) = self.list(d, env)? {
            let mut b = None;
            for x in v {
                b = keep(b, real(self.with(n, x, body, env)?)?);
            }
            return b.map(|b| V::N(b.0, b.1)).ok_or(Er::Undef);
        }
        let Ex::Interval(_, a, b, _) = d else { return cannot("最大・最小の範囲") };
        let (a, b) = (self.number(a, env)?.0 .0, self.number(b, env)?.0 .0);
        if !(a.is_finite() && b.is_finite() && a < b) {
            return cannot("長さが有限でない範囲の最大・最小");
        }
        let mut sharp = false;
        body.each(&mut |e| sharp |= matches!(e, Ex::Num(x) if *x >= 100.0) || matches!(e, Ex::Pow(a, _) if matches!(**a, Ex::Num(x) if x == 10.0)));
        if sharp {
            return cannot("鋭い山があり得る最大・最小");
        }
        const G: usize = 400;
        let at = |k: f64| a + (b - a) * k / G as f64;
        let f = |x: f64, env: &mut Env| -> R<N> { real(self.with(n, V::N(C(x, 0.0), 0.0), body, env)?) };
        let mut best: Option<(N, usize)> = None;
        for k in 0..=G {
            let y = f(at(k as f64), env)?;
            if best.is_none_or(|(b, _)| (y.0 .0 > b.0 .0) == top && y.0 .0 != b.0 .0) {
                best = Some((y, k));
            }
        }
        let (mut y, k) = best.unwrap();
        let (mut l, mut r) = (at(k.saturating_sub(1) as f64), at((k + 1).min(G) as f64));
        for _ in 0..60 {
            let (p, q) = (l + (r - l) * 0.382, l + (r - l) * 0.618);
            let (u, v) = (f(p, env)?, f(q, env)?);
            for t in [u, v] {
                if (t.0 .0 > y.0 .0) == top {
                    y = t;
                }
            }
            if (u.0 .0 > v.0 .0) == top {
                r = q;
            } else {
                l = p;
            }
        }
        Ok(V::N(y.0, y.1 + 1e-12 * (1.0 + y.0.abs())))
    }

    fn over(&self, f: Fold, names: &[String], c: &Ex, body: &Ex, env: &mut Env) -> R<V> {
        let [d] = names else { return cannot("2 つ以上の文字の条件の和") };
        // 範囲が有限と分かる形だけ: d∣n・d∈有限集合・a≤d≤b
        let mut cands: Option<Vec<V>> = None;
        let mut stack = vec![c];
        while let Some(x) = stack.pop() {
            match x {
                Ex::And(a, b) => stack.extend([&**a, &**b]),
                Ex::Chain(a, v) => match (&**a, &v[..]) {
                    (Ex::Var(n), [(Rel::Divides, m)]) if n == d && !m.mentions(d) => {
                        let m = self.int(m, env)?;
                        if m == 0 || m.abs() > 20000 {
                            return Err(Er::Undef);
                        }
                        cands = Some((1..=m.abs()).filter(|k| m % k == 0).map(|k| num(k as f64)).collect());
                    }
                    (Ex::Var(n), [(Rel::In, s)]) if n == d => cands = cands.or(self.list(s, env)?),
                    (lo, [(Rel::Le | Rel::Lt, Ex::Var(n)), (Rel::Le | Rel::Lt, hi)]) if n == d => {
                        let (lo, hi) = (self.int(lo, env)?, self.int(hi, env)?);
                        if hi - lo > 5000 {
                            return Err(Er::Heavy);
                        }
                        cands = cands.or(Some((lo..=hi).map(|k| num(k as f64)).collect()));
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        let Some(cands) = cands else { return cannot("条件の和の範囲") };
        let mut s = num((f == Fold::Prod) as u8 as f64);
        for v in cands {
            env.push((d.clone(), v.clone()));
            let ok = self.truth(c, env);
            env.pop();
            match ok? {
                Tv(Some(true), true) => {
                    let t = self.with(d, v, body, env)?;
                    s = if f == Fold::Sum { self.plus(&s, &t, false)? } else { self.times(&s, &t)? };
                }
                Tv(Some(false), true) => {}
                _ => return Err(Er::Undef),
            }
        }
        Ok(s)
    }

    // ---- 集合 ----
    pub fn is_set(&self, e: &Ex, env: &Env) -> bool {
        self.set_like(e, env, 0)
    }
    fn set_like(&self, e: &Ex, env: &Env, depth: usize) -> bool {
        match e {
            Ex::Interval(..) | Ex::Set(_) | Ex::Such(..) | Ex::Base(_) | Ex::Cup(..) | Ex::Cap(..) | Ex::Minus(..) | Ex::Mats(..) => true,
            Ex::Cross(a, _) | Ex::Pow(a, _) => self.set_like(a, env, depth),
            // x=y, y=x のように、互いに決める行では止まる
            Ex::Var(n) => depth < 20 && !env.iter().any(|(m, _)| m == n) && matches!(self.sheet.defs.get(n), Some(Def::Val(d)) if self.set_like(d, env, depth + 1)),
            _ => false,
        }
    }
    fn distinct(&self, v: Vec<V>) -> R<Vec<V>> {
        let mut out: Vec<V> = vec![];
        for x in v {
            let mut new = true;
            for y in &out {
                match self.equal(&x, y)?.0 {
                    Some(true) => new = false,
                    Some(false) => {}
                    None => return Err(Er::Undef),
                }
            }
            if new {
                out.push(x);
            }
        }
        Ok(out)
    }
    /// 有限集合の元の全部
    fn list(&self, e: &Ex, env: &mut Env) -> R<Option<Vec<V>>> {
        let cut = |v: Vec<V>| if v.len() > 5000 { Err(Er::Heavy) } else { Ok(Some(v)) };
        Ok(match e {
            Ex::Set(v) => Some(v.iter().map(|e| self.value(e, env)).collect::<R<_>>()?),
            Ex::Var(n) if self.is_set(e, env) => {
                let Some(Def::Val(d)) = self.sheet.defs.get(n) else { return Ok(None) };
                self.list(d, env)?
            }
            Ex::Cap(a, b) => {
                for (p, q) in [(a, b), (b, a)] {
                    if let (Ex::Base(c @ ('ℤ' | 'ℕ')), Ex::Interval(l, lo, hi, r)) = (&**p, &**q) {
                        let (x, y) = (self.number(lo, env)?, self.number(hi, env)?);
                        if !x.0 .0.is_finite() || !y.0 .0.is_finite() {
                            return Ok(None);
                        }
                        let (mut s, mut t) = (x.0 .0.ceil(), y.0 .0.floor());
                        if !l && s == x.0 .0 {
                            s += 1.0;
                        }
                        if !r && t == y.0 .0 {
                            t -= 1.0;
                        }
                        if *c == 'ℕ' {
                            s = s.max(1.0);
                        }
                        if t - s > 5000.0 {
                            return Err(Er::Heavy);
                        }
                        return Ok(Some((s as i64..=t as i64).map(|k| num(k as f64)).collect()));
                    }
                    if let Some(v) = self.list(p, env)? {
                        let mut out = vec![];
                        for x in v {
                            match self.member(&x, q, env)? {
                                Tv(Some(true), true) => out.push(x),
                                Tv(Some(false), true) => {}
                                _ => return Err(Er::Undef),
                            }
                        }
                        return Ok(Some(out));
                    }
                }
                None
            }
            Ex::Minus(a, b) => match self.list(a, env)? {
                Some(v) => {
                    let mut out = vec![];
                    for x in v {
                        match self.member(&x, b, env)? {
                            Tv(Some(false), true) => out.push(x),
                            Tv(Some(true), true) => {}
                            _ => return Err(Er::Undef),
                        }
                    }
                    Some(out)
                }
                None => None,
            },
            Ex::Cup(a, b) => match (self.list(a, env)?, self.list(b, env)?) {
                (Some(mut a), Some(b)) => {
                    a.extend(b);
                    cut(a)?
                }
                _ => None,
            },
            Ex::Such(x, c) => {
                // ⦃x∣x∈有限集合 ∧ …⦄
                let Ex::Var(n) = &**x else { return Ok(None) };
                let mut dom = None;
                let mut stack = vec![&**c];
                while let Some(y) = stack.pop() {
                    match y {
                        Ex::And(a, b) => stack.extend([&**a, &**b]),
                        Ex::Chain(a, v) => {
                            if let (Ex::Var(m), [(Rel::In, s)]) = (&**a, &v[..]) {
                                if m == n {
                                    dom = dom.or(self.list(s, env)?);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                let Some(dom) = dom else { return Ok(None) };
                let mut out = vec![];
                for v in dom {
                    env.push((n.clone(), v.clone()));
                    let t = self.truth(c, env);
                    env.pop();
                    match t? {
                        Tv(Some(true), true) => out.push(v),
                        Tv(Some(false), true) => {}
                        _ => return Err(Er::Undef),
                    }
                }
                Some(out)
            }
            _ => None,
        })
    }

    pub fn member(&self, v: &V, s: &Ex, env: &mut Env) -> R<Tv> {
        let whole = |z: &C, e: f64| -> Tv {
            let d = (z.0 - z.0.round()).abs();
            if z.1 == 0.0 && d == 0.0 {
                YES
            } else if z.1.abs() > e || d > 1e3 * e + 1e-9 {
                NO
            } else if e <= 1e-6 {
                Tv(Some(true), false)
            } else {
                HUH
            }
        };
        Ok(match (s, v) {
            (Ex::Base('ℝ'), V::N(z, e)) => Tv(Some(z.1.abs() <= *e && z.0.is_finite()), true),
            (Ex::Base('ℂ'), V::N(z, _)) => Tv(Some(z.finite()), true),
            (Ex::Base('ℤ'), V::N(z, e)) => whole(z, *e),
            (Ex::Base('ℕ'), V::N(z, e)) => {
                if z.0 == 0.0 && z.1 == 0.0 {
                    HUH // 0 を入れる流儀と入れない流儀
                } else {
                    and(whole(z, *e), Tv(Some(z.0 > 0.0), true))
                }
            }
            (Ex::Base('ℚ'), V::N(z, e)) => {
                if z.1.abs() > *e {
                    return Ok(NO);
                }
                let y = (1..=60).any(|q| {
                    let t = z.0 * q as f64;
                    (t - t.round()).abs() <= 1e-13 * (1.0 + t.abs())
                });
                if y {
                    Tv(Some(true), false)
                } else {
                    HUH
                }
            }
            (Ex::Interval(l, a, b, r), V::N(z, e)) => {
                let (a, b) = (self.number(a, env)?, self.number(b, env)?);
                if z.1.abs() > *e {
                    return Ok(NO);
                }
                and(less(a, (*z, *e), *l)?, less((*z, *e), b, *r)?)
            }
            (Ex::Tuple(t), V::N(z, e)) if t.len() == 2 => {
                let (a, b) = (self.number(&t[0], env)?, self.number(&t[1], env)?);
                if z.1.abs() > *e {
                    return Ok(NO);
                }
                and(less(a, (*z, *e), false)?, less((*z, *e), b, false)?)
            }
            (Ex::Set(w), _) => {
                let mut t = NO;
                for x in w {
                    let x = self.value(x, env)?;
                    t = or(t, self.equal(v, &x)?);
                }
                t
            }
            (Ex::Cup(a, b), _) => or(self.member(v, a, env)?, self.member(v, b, env)?),
            (Ex::Cap(a, b), _) => and(self.member(v, a, env)?, self.member(v, b, env)?),
            (Ex::Minus(a, b), _) => and(self.member(v, a, env)?, not(self.member(v, b, env)?)),
            (Ex::Mats(a, b, f), V::M(r, c, w)) => {
                let t = Tv(Some(self.int(a, env)? == *r as i64 && self.int(b, env)? == *c as i64), true);
                let f = Ex::Base(*f);
                w.iter().try_fold(t, |t, x| Ok(and(t, self.member(&V::N(x.0, x.1), &f, env)?)))?
            }
            (Ex::Cross(a, b), V::M(r, 1, w)) => {
                // 左から順にくくられた直積
                let mut parts = vec![&**b];
                let mut l = &**a;
                while let Ex::Cross(p, q) = l {
                    parts.push(q);
                    l = p;
                }
                parts.push(l);
                parts.reverse();
                if parts.len() != *r {
                    return cannot("直積の成分の数");
                }
                let mut t = YES;
                for (x, s) in w.iter().zip(parts) {
                    t = and(t, self.member(&V::N(x.0, x.1), s, env)?);
                }
                t
            }
            (Ex::Pow(a, n), V::M(r, 1, w)) => {
                if self.int(n, env)? != *r as i64 {
                    return Ok(NO);
                }
                w.iter().try_fold(YES, |t, x| Ok(and(t, self.member(&V::N(x.0, x.1), a, env)?)))?
            }
            (Ex::Such(x, c), _) => match (&**x, v) {
                (Ex::Var(n), _) => {
                    env.push((n.clone(), v.clone()));
                    let t = self.truth(c, env);
                    env.pop();
                    t?
                }
                (Ex::Tuple(t), V::M(r, 1, w)) if t.len() == *r && t.iter().all(|e| matches!(e, Ex::Var(_))) => {
                    let n = env.len();
                    for (e, x) in t.iter().zip(w) {
                        let Ex::Var(m) = e else { unreachable!() };
                        env.push((m.clone(), V::N(x.0, x.1)));
                    }
                    let t = self.truth(c, env);
                    env.truncate(n);
                    t?
                }
                _ => match self.list(s, env)? {
                    Some(w) => w.iter().try_fold(NO, |t, x| Ok::<_, Er>(or(t, self.equal(v, x)?)))?,
                    None => return cannot("像で書いた集合"),
                },
            },
            (Ex::Var(n), _) if self.is_set(s, env) => {
                let Some(Def::Val(d)) = self.sheet.defs.get(n) else { unreachable!() };
                self.deeper()?;
                let r = self.member(v, d, env);
                self.depth.set(self.depth.get() - 1);
                r?
            }
            _ => return cannot("集合の形"),
        })
    }

    /// 集合から 1 つ選ぶ
    pub fn sample(&self, s: &Ex, r: &mut Rng, env: &mut Env) -> R<V> {
        if let Some(v) = self.list(s, env)? {
            return if v.is_empty() { Err(Er::Undef) } else { Ok(v[r.below(v.len())].clone()) };
        }
        Ok(match s {
            Ex::Base('B') => V::B(if r.below(2) == 0 { YES } else { NO }),
            Ex::Base('ℝ') => num(r.real()),
            Ex::Base('ℂ') => self.complex(r),
            Ex::Base('ℤ') => num(r.below(15) as f64 - 7.0),
            Ex::Base('ℕ') => num(if r.below(4) == 0 { r.below(40) } else { r.below(7) } as f64 + 1.0),
            Ex::Base(_) => num((r.below(25) as f64 - 12.0) / 4.0),
            Ex::Interval(l, a, b, h) => self.between(*l, a, b, *h, r, env)?,
            Ex::Tuple(t) if t.len() == 2 => self.between(false, &t[0], &t[1], false, r, env)?,
            Ex::Var(n) if self.is_set(s, env) => {
                let Some(Def::Val(d)) = self.sheet.defs.get(n) else { unreachable!() };
                self.sample(d, r, env)?
            }
            Ex::Cup(a, b) => self.sample(if r.below(2) == 0 { a } else { b }, r, env)?,
            Ex::Cap(a, b) => {
                // 整数の側から選ぶと、区間に入りやすい
                let (a, b) = if matches!(**b, Ex::Base('ℤ' | 'ℕ')) { (b, a) } else { (a, b) };
                for k in 0..60 {
                    let mut v = self.sample(a, r, env)?;
                    if k > 20 {
                        if let (Ex::Base('ℤ' | 'ℕ'), V::N(z, 0.0)) = (&**a, self.sample(b, r, env)?) {
                            v = num(z.0.round());
                        }
                    }
                    if self.member(&v, b, env)?.0 == Some(true) && self.member(&v, a, env)?.0 == Some(true) {
                        return Ok(v);
                    }
                }
                return Err(Er::Undef);
            }
            Ex::Minus(a, b) => {
                for _ in 0..60 {
                    let v = self.sample(a, r, env)?;
                    if self.member(&v, b, env)?.0 == Some(false) {
                        return Ok(v);
                    }
                }
                return Err(Er::Undef);
            }
            Ex::Cross(a, b) => {
                let (x, y) = (self.sample(a, r, env)?, self.sample(b, r, env)?);
                let flat = |v: V| match v {
                    V::N(z, e) => vec![(z, e)],
                    V::M(_, _, v) => v,
                    _ => vec![],
                };
                let mut v = flat(x);
                v.extend(flat(y));
                V::M(v.len(), 1, v)
            }
            Ex::Pow(a, n) if self.is_set(a, env) => {
                let n = self.int(n, env)?;
                if !(2..=6).contains(&n) {
                    return if n == 1 { self.sample(a, r, env) } else { Err(Er::Undef) };
                }
                let mut v = vec![];
                for _ in 0..n {
                    let V::N(z, e) = self.sample(a, r, env)? else { return cannot("直積の直積") };
                    v.push((z, e));
                }
                V::M(n as usize, 1, v)
            }
            Ex::Mats(a, b, f) => {
                let side = |s: &Self, e: &Ex, env: &mut Env| match e {
                    Ex::Var(_) => s.int(e, env).map(|k| if (2..=3).contains(&k) { k } else { 2 + k.rem_euclid(2) }),
                    _ => s.int(e, env),
                };
                let (n, m) = (side(self, a, env)?, side(self, b, env)?);
                for (e, k) in [(a, n), (b, m)] {
                    if let Ex::Var(x) = &**e {
                        self.vars.borrow_mut().insert(x.clone(), num(k as f64));
                    }
                }
                if !(1..=4).contains(&n) || !(1..=4).contains(&m) {
                    return Err(Er::Undef);
                }
                let (small, low) = (r.below(3) > 0, r.below(4) == 0);
                let mut v: Vec<N> = (0..n * m)
                    .map(|_| {
                        let mut x = || if small || matches!(f, 'ℤ' | 'ℚ') { r.below(7) as f64 - 3.0 } else { r.real() };
                        let p = x();
                        (C(p, if *f == 'ℂ' { x() } else { 0.0 }), 0.0)
                    })
                    .collect();
                // ときどき、階数の落ちた行列
                if low && n > 1 {
                    let (n, m) = (n as usize, m as usize);
                    for j in 0..m {
                        v[(n - 1) * m + j] = add(v[j], v[j]);
                    }
                }
                V::M(n as usize, m as usize, v)
            }
            Ex::Such(x, c) => {
                let Ex::Var(n) = &**x else {
                    if let Ex::Tuple(t) = &**x {
                        for _ in 0..80 {
                            let v = V::M(t.len(), 1, t.iter().map(|_| (C(r.real() * 0.5, 0.0), 0.0)).collect());
                            if self.member(&v, s, env)?.0 == Some(true) {
                                return Ok(v);
                            }
                        }
                    }
                    return Err(Er::Undef);
                };
                let mut dom = None;
                let mut stack = vec![&**c];
                while let Some(y) = stack.pop() {
                    match y {
                        Ex::And(a, b) => stack.extend([&**a, &**b]),
                        Ex::Chain(a, v) => {
                            if let (Ex::Var(m), [(Rel::In, s)]) = (&**a, &v[..]) {
                                if m == n {
                                    dom = Some(s);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                for _ in 0..80 {
                    let v = match dom {
                        Some(d) => self.sample(d, r, env)?,
                        None => num(r.real()),
                    };
                    if self.member(&v, s, env)?.0 == Some(true) {
                        return Ok(v);
                    }
                }
                return Err(Er::Undef);
            }
            _ => return cannot("集合から元を選ぶ"),
        })
    }
    fn between(&self, l: bool, a: &Ex, b: &Ex, h: bool, r: &mut Rng, env: &mut Env) -> R<V> {
        let (a, b) = (self.number(a, env)?.0 .0, self.number(b, env)?.0 .0);
        if a > b || (a == b && !(l && h)) {
            return Err(Er::Undef);
        }
        let x = match (a.is_finite(), b.is_finite()) {
            (true, true) => match r.below(8) {
                0 if l => a,
                1 if h => b,
                2 => a + (b - a) * 1e-3 * (r.unit() + 0.01),
                3 => b - (b - a) * 1e-3 * (r.unit() + 0.01),
                4 => a + (b - a) * (1 + r.below(3)) as f64 / 4.0,
                _ => a + (b - a) * (r.unit() * 0.998 + 0.001),
            },
            (true, false) | (false, true) => {
                let d = match r.below(8) {
                    0 => (r.unit() + 0.01) * 1e-2,
                    1 | 2 => 1.0 + r.below(4) as f64,
                    3 => (r.unit() + 0.05) * 40.0,
                    4 if if a.is_finite() { l } else { h } => 0.0,
                    _ => (r.unit() + 0.01) * 4.0,
                };
                if a.is_finite() {
                    a + d
                } else {
                    b - d
                }
            }
            _ => r.real(),
        };
        Ok(num(x))
    }

    // ---- 真偽 ----
    fn equal(&self, a: &V, b: &V) -> R<Tv> {
        Ok(match (a, b) {
            (V::N(x, e), V::N(y, g)) => same((*x, *e), (*y, *g)),
            (V::M(r, c, x), V::M(r2, c2, y)) => {
                if r != r2 || c != c2 {
                    return cannot("形の違う行列の等号");
                }
                x.iter().zip(y).fold(YES, |t, (x, y)| and(t, same(*x, *y)))
            }
            (V::M(r, c, _), V::N(z, e)) | (V::N(z, e), V::M(r, c, _)) => {
                // A=O・A=I・A=3I
                if r != c && z.abs() != 0.0 {
                    return cannot("行列と数の等号");
                }
                let m = if matches!(a, V::M(..)) { a } else { b };
                let V::M(_, _, v) = m else { unreachable!() };
                (0..r * c).fold(YES, |t, k| and(t, same(v[k], if r == c && k / c == k % c { (*z, *e) } else { (C(0.0, 0.0), 0.0) })))
            }
            (V::B(x), V::B(y)) => or(and(*x, *y), and(not(*x), not(*y))),
            _ => return cannot("種類の違う等号"),
        })
    }

    /// 2 つの集合の元の候補
    fn probes(&self, a: &Ex, b: &Ex, env: &mut Env) -> Vec<V> {
        let mut v = vec![];
        let mut r = self.fresh("probe");
        for s in [a, b] {
            if let Ok(Some(w)) = self.list(s, env) {
                v.extend(w);
            }
            for _ in 0..12 {
                if let Ok(x) = self.sample(s, &mut r, env) {
                    v.push(x);
                }
            }
        }
        for _ in 0..12 {
            v.push(num(r.real()));
            v.push(V::M(2, 1, vec![(C(r.real(), 0.0), 0.0), (C(r.real(), 0.0), 0.0)]));
        }
        v
    }

    fn relate(&self, r: Rel, a: &Ex, b: &Ex, env: &mut Env) -> R<Tv> {
        let pair = |e: &Ex| matches!(e, Ex::Tuple(t) if t.len() == 2);
        match r {
            Rel::In | Rel::NotIn => {
                let v = self.value(a, env)?;
                let t = self.member(&v, b, env)?;
                return Ok(if r == Rel::In { t } else { not(t) });
            }
            Rel::Divides => {
                let (a, b) = (self.int(a, env)?, self.int(b, env)?);
                return if a == 0 { Err(Er::Undef) } else { Ok(Tv(Some(b % a == 0), true)) };
            }
            _ => {}
        }
        let (sa, sb) = (self.is_set(a, env), self.is_set(b, env));
        if sa || sb || r == Rel::Sub {
            if !(sa || pair(a)) || !(sb || pair(b)) || !matches!(r, Rel::Sub | Rel::Eq | Rel::Ne) {
                return cannot("集合の関係");
            }
            let mut t = Tv(Some(true), false);
            let mut used = 0;
            for v in self.probes(a, b, env) {
                // 平面の集合に数を聞くような、形の合わない候補は飛ばす
                let (x, y) = match (self.member(&v, a, env), self.member(&v, b, env)) {
                    (Ok(x), Ok(y)) => (x, y),
                    (Err(Er::Heavy), _) | (_, Err(Er::Heavy)) => return Err(Er::Heavy),
                    _ => continue,
                };
                used += 1;
                let sub = or(not(x), y);
                let one = if r == Rel::Sub { sub } else { and(sub, or(x, not(y))) };
                if one == NO {
                    t = NO;
                    break;
                }
            }
            if used < 5 {
                return cannot("集合の元の候補");
            }
            return Ok(if r == Rel::Ne { not(t) } else { t });
        }
        let (x, y) = (self.value(a, env)?, self.value(b, env)?);
        Ok(match r {
            Rel::Eq => self.equal(&x, &y)?,
            Rel::Ne => not(self.equal(&x, &y)?),
            _ => {
                let (V::N(p, e), V::N(q, g)) = (x, y) else { return cannot("数でない大小") };
                let (p, q) = ((p, e), (q, g));
                match r {
                    Rel::Lt => less(p, q, false)?,
                    Rel::Le => less(p, q, true)?,
                    Rel::Gt => less(q, p, false)?,
                    _ => less(q, p, true)?,
                }
            }
        })
    }

    pub fn truth(&self, e: &Ex, env: &mut Env) -> R<Tv> {
        Ok(match e {
            Ex::Chain(a, v) => {
                let mut l = &**a;
                let mut t = YES;
                for (r, b) in v {
                    t = and(t, self.relate(*r, l, b, env)?);
                    l = b;
                }
                t
            }
            Ex::Not(a) => not(self.truth(a, env)?),
            Ex::And(a, b) => {
                let x = self.truth(a, env)?;
                if x == NO {
                    return Ok(NO);
                }
                and(x, self.truth(b, env)?)
            }
            Ex::Or(a, b) => {
                let x = self.truth(a, env)?;
                if x == YES {
                    return Ok(YES);
                }
                or(x, self.truth(b, env)?)
            }
            Ex::Imp(a, b) => {
                let x = self.truth(a, env)?;
                self.imps.set(self.imps.get() + 1);
                if x == NO {
                    return Ok(YES);
                }
                self.hits.set(self.hits.get() + (x.0 == Some(true)) as u64);
                or(not(x), self.truth(b, env)?)
            }
            Ex::Iff(a, b) => {
                let (x, y) = (self.truth(a, env)?, self.truth(b, env)?);
                or(and(x, y), and(not(x), not(y)))
            }
            Ex::Quant(q, n, d, body) => self.quantify(*q, n, d.as_deref(), body, env)?,
            _ => match self.value(e, env)? {
                V::B(t) => t,
                _ => return cannot("真偽にならない式"),
            },
        })
    }

    fn quantify(&self, q: Quant, n: &str, d: Option<&Ex>, body: &Ex, env: &mut Env) -> R<Tv> {
        let level = env.len();
        let try_one = |v: V, env: &mut Env| -> R<Tv> {
            env.push((n.to_string(), v));
            let t = self.truth(body, env);
            env.truncate(level);
            t
        };
        // 反例の値が決めてあれば、その値だけを入れる
        if q == Quant::All {
            if let Some(v) = self.sheet.fixed.get(n).cloned() {
                if let Some(d) = d {
                    if self.member(&v, d, env)?.0 == Some(false) {
                        return cannot("反例の値が量化の範囲に無い");
                    }
                }
                return Ok(match try_one(v, env)? {
                    NO => NO,
                    t => Tv(t.0, false),
                });
            }
        }
        if let Some(all) = d.map(|d| self.list(d, env)).transpose()?.flatten() {
            let mut hits = 0;
            let mut t = if q == Quant::All { YES } else { NO };
            for v in self.distinct(all)? {
                let x = try_one(v, env)?;
                match q {
                    Quant::All => t = and(t, x),
                    Quant::Any => t = or(t, x),
                    Quant::One => {
                        if x.0.is_none() || !x.1 {
                            return Ok(HUH);
                        }
                        hits += (x.0 == Some(true)) as usize;
                    }
                }
                if (q == Quant::All && t == NO) || (q == Quant::Any && t == YES) {
                    return Ok(t);
                }
            }
            return Ok(if q == Quant::One { Tv(Some(hits == 1), true) } else { t });
        }
        let mut r = self.fresh(n);
        let pick = |r: &mut Rng, env: &mut Env| match d {
            Some(d) => self.sample(d, r, env),
            None => self.default(n, r),
        };
        if q == Quant::All {
            let times = [10, 4, 2, 2, 1][level.min(4)];
            let mut t = Tv(Some(true), false);
            let mut met = 0;
            for _ in 0..times {
                let v = match pick(&mut r, env) {
                    Err(Er::Undef) => continue,
                    v => v?,
                };
                match try_one(v, env) {
                    Err(Er::Undef) => {}
                    x => {
                        met += 1;
                        t = and(t, x?);
                    }
                }
                if t == NO {
                    return Ok(NO);
                }
            }
            return if met == 0 { Err(Er::Undef) } else { Ok(t) };
        }
        if q == Quant::One {
            return Ok(HUH);
        }
        let mut seen: Vec<(f64, f64)> = vec![];
        for k in 0..40 {
            let v = match if k < 8 && d.is_none() { Ok(num(k as f64 - 3.0)) } else { pick(&mut r, env) } {
                Err(Er::Undef) => continue,
                v => v?,
            };
            match try_one(v.clone(), env) {
                Err(Er::Undef) => {}
                x => {
                    if x? == YES {
                        return Ok(YES);
                    }
                }
            }
            // 等式なら、符号の変わり目を覚えておく
            if let (Ex::Chain(a, c), V::N(z, _)) = (body, &v) {
                if let ([(Rel::Eq, b)], 0.0) = (&c[..], z.1) {
                    if let Ok(g) = self.gap(n, z.0, a, b, env) {
                        seen.push((z.0, g));
                    }
                }
            }
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        for w in seen.windows(2) {
            if w[0].1.signum() == w[1].1.signum() {
                continue;
            }
            let Ex::Chain(a, c) = body else { unreachable!() };
            let (mut l, mut h) = (w[0].0, w[1].0);
            for _ in 0..70 {
                let m = (l + h) / 2.0;
                match self.gap(n, m, a, &c[0].1, env) {
                    Ok(g) if g.signum() == w[0].1.signum() => l = m,
                    Ok(_) => h = m,
                    Err(_) => break,
                }
            }
            let x = V::N(C(l, 0.0), 4.0 * EPS * (1.0 + l.abs()));
            if let Some(d) = d {
                if self.member(&x, d, env)?.0 != Some(true) {
                    continue;
                }
            }
            if let Ok(t) = try_one(x, env) {
                if t.0 == Some(true) {
                    return Ok(YES);
                }
            }
        }
        Ok(Tv(Some(false), false))
    }
    fn gap(&self, n: &str, x: f64, a: &Ex, b: &Ex, env: &mut Env) -> R<f64> {
        let (V::N(p, _), V::N(q, _)) = (self.with(n, num(x), a, env)?, self.with(n, num(x), b, env)?) else { return cannot("数でない等式") };
        let d = p.sub(q);
        if d.1.abs() > 1e-9 || !d.0.is_finite() {
            return Err(Er::Undef);
        }
        Ok(d.0)
    }
}

/// 数論の関数（約数を 1 つずつ見る）
fn arithmetic(f: &str, n: i64) -> i64 {
    let gcd = |mut a: i64, mut b: i64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let prime = |p: i64| p > 1 && (2..).take_while(|d| d * d <= p).all(|d| p % d != 0);
    let divisors = || (1..=n).filter(|d| n % d == 0);
    match f {
        "phi" => (1..=n).filter(|k| gcd(*k, n) == 1).count() as i64,
        "tau" => divisors().count() as i64,
        "sigma" => divisors().sum(),
        "omega" => divisors().filter(|p| prime(*p)).count() as i64,
        _ => {
            if divisors().any(|d| d > 1 && n % (d * d) == 0) {
                0
            } else if divisors().filter(|p| prime(*p)).count() % 2 == 0 {
                1
            } else {
                -1
            }
        }
    }
}

/// 2 倍ずつ進めた値の並びの行き先（Wynn の ε 算法）。落ち着かなければ断る
fn settle(v: &[N]) -> R<N> {
    let n = v.len();
    if v.iter().any(|x| !x.0.finite()) {
        return Err(Er::Undef);
    }
    let gaps: Vec<f64> = v.windows(2).map(|w| w[1].0.sub(w[0].0).abs()).collect();
    let (last, scale) = (v[n - 1], 1.0 + v[n - 1].0.abs());
    if gaps[n - 2] <= 1e-13 * scale && gaps[n - 3] <= 1e-13 * scale {
        return Ok((last.0, last.1 + 1e-12 * scale));
    }
    // 差が一定の割合で縮んでいる所だけを使う
    if !gaps.windows(2).skip(n / 2).all(|g| g[1] < 0.8 * g[0] || g[1] <= 1e-12 * scale) {
        return cannot("極限が落ち着かない");
    }
    let run = |v: &[N]| -> C {
        let mut old = vec![C(0.0, 0.0); v.len() + 1];
        let mut now: Vec<C> = v.iter().map(|x| x.0).collect();
        let mut best = now[now.len() - 1];
        let mut k = 0;
        while now.len() > 1 {
            let mut new = vec![];
            for j in 0..now.len() - 1 {
                let d = now[j + 1].sub(now[j]);
                if d.abs() < 1e-15 * scale {
                    return if k % 2 == 0 { now[j + 1] } else { best };
                }
                new.push(old[j + 1].add(C(1.0, 0.0).div(d)));
            }
            old = now;
            now = new;
            k += 1;
            if k % 2 == 0 {
                best = now[now.len() - 1];
            }
        }
        best
    };
    let (a, b, c) = (run(v), run(&v[..n - 1]), run(&v[..n - 2]));
    let e = 10.0 * (a.sub(b).abs() + b.sub(c).abs()) + 10.0 * last.1 + 1e-12 * scale;
    if !a.finite() || e > 1e-4 * scale {
        return cannot("極限が落ち着かない");
    }
    Ok((a, e.max(2e-5 * scale)))
}
