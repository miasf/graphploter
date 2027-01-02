//! 文字の性質・符号の判定・条件（計画 `docs/plan-exact-core.md` の EX8）。
//!
//! 文字（[`Term::Sym`]）ごとに性質（整数・自然数・実数・正・0 以上・0 でない・負・0 以下）を [`Assumptions`] に持ち、
//! **性質が足りるときだけ**値の変わらない書き換えをする（[`refine`]）:
//! $\sin n\pi = 0$、$\cos n\pi = (-1)^n$、$\sin\frac{(2n+1)\pi}{2} = (-1)^n$、$e^{2\pi i n} = 1$、$(-1)^{2n} = 1$、
//! $\sqrt{x^2} = |x|$（実数）・$x$（0 以上）、$|x| = x$（0 以上）、$\ln e^x = x$（実数）、$e^{c\ln x} = x^c$（正）。
//!
//! 性質は式の形から決める（計画の 2.9。利用者が書く仕組みはまだ無い）。決めるのは `convert.rs`:
//! - Σ の添字は整数（下端が 1 以上なら自然数）、$n \to \infty$ の数列の極限の $n$ は自然数
//! - 座標と媒介変数は実数、積分の変数は積分の区間の中の実数、極限の変数は近づく先のそばの実数
//!
//! 書き換えは正規化（`term.rs`）には入れない（性質の分からない所で $\sqrt{x^2} = x$ にしないため）。
//! 場合で答えが変わる規則は [`split_cases`] で条件（[`Condition`]）つきの答えにする（$\int x^n dx$ の $n = -1$）

use super::ball;
use super::num::{self, Int, Rat};
use super::term::{add, call, mul, neg, pow, split_coeff, Atom, Term};
use crate::functions::Func;
use std::collections::BTreeMap;

/// 文字の性質（ビットの組）。[`Props::closed`] で含意を足した形にして持つ
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Props(u8);

impl Props {
    pub const NONE: Props = Props(0);
    pub const INTEGER: Props = Props(1);
    /// 1 以上の整数（日本の教科書の自然数）
    pub const NATURAL: Props = Props(1 << 1);
    pub const REAL: Props = Props(1 << 2);
    pub const POSITIVE: Props = Props(1 << 3);
    pub const NONNEG: Props = Props(1 << 4);
    pub const NONZERO: Props = Props(1 << 5);
    pub const NEGATIVE: Props = Props(1 << 6);
    pub const NONPOS: Props = Props(1 << 7);

    /// 含意で閉じる（自然数 → 整数・正、整数 → 実数、正 → 0 以上・0 でない、0 以上かつ 0 でない → 正 …）
    pub fn closed(self) -> Props {
        let (int, nat, real, pos, nonneg, nonzero, negv, nonpos) =
            (Self::INTEGER.0, Self::NATURAL.0, Self::REAL.0, Self::POSITIVE.0, Self::NONNEG.0, Self::NONZERO.0, Self::NEGATIVE.0, Self::NONPOS.0);
        let mut b = self.0;
        loop {
            let before = b;
            if b & nat != 0 {
                b |= int | pos;
            }
            if b & pos != 0 {
                b |= nonneg | nonzero;
            }
            if b & negv != 0 {
                b |= nonpos | nonzero;
            }
            if b & (int | nonneg | nonpos) != 0 {
                b |= real;
            }
            if b & nonneg != 0 && b & nonzero != 0 {
                b |= pos;
            }
            if b & nonpos != 0 && b & nonzero != 0 {
                b |= negv;
            }
            if b & int != 0 && b & pos != 0 {
                b |= nat;
            }
            if b == before {
                return Props(b);
            }
        }
    }

    /// `p` の性質を全部持つか
    pub fn has(self, p: Props) -> bool {
        self.closed().0 & p.0 == p.0
    }
}

impl std::ops::BitOr for Props {
    type Output = Props;
    fn bitor(self, o: Props) -> Props {
        Props(self.0 | o.0).closed()
    }
}

/// 文字ごとの性質
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assumptions {
    map: BTreeMap<String, Props>,
}

impl Assumptions {
    pub fn new() -> Self {
        Assumptions::default()
    }

    /// `name` の性質を `p` にした組（テストと組み立て用）
    pub fn with(mut self, name: &str, p: Props) -> Self {
        self.set(name, p);
        self
    }

    /// `name` の性質を `p` に置き換え、前の性質を返す（束縛の外で [`Assumptions::restore`] に渡して戻す）
    pub fn set(&mut self, name: &str, p: Props) -> Option<Props> {
        self.map.insert(name.to_string(), p.closed())
    }

    pub fn restore(&mut self, name: &str, old: Option<Props>) {
        match old {
            Some(p) => self.map.insert(name.to_string(), p),
            None => self.map.remove(name),
        };
    }

    pub fn get(&self, name: &str) -> Props {
        self.map.get(name).copied().unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.map.values().all(|p| *p == Props::NONE)
    }

    /// 式に、性質を持つ文字があるか
    fn mentions(&self, t: &Term) -> bool {
        match t {
            Term::Sym(s) => self.get(s) != Props::NONE,
            Term::Num(_) | Term::Atom(_) => false,
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|x| self.mentions(x)),
            Term::Pow(b, e) => self.mentions(b) || self.mentions(e),
        }
    }
}

// ---------------------------------------------------------------- 性質の決め方（計画の 2.9）

/// Σ の添字の性質（整数で、下端 `lo` 以上）
pub fn index_props(lo: &Int) -> Props {
    if *lo >= Int::ONE {
        Props::NATURAL
    } else if *lo >= Int::ZERO {
        Props::INTEGER | Props::NONNEG
    } else {
        Props::INTEGER
    }
}

/// 端の符号（`±∞` は `Pos`・`Neg`）から、その間（端を含む）の実数の変数の性質（積分の変数）
pub fn interval_props(lo: Sign, hi: Sign) -> Props {
    let pos = |s: Sign| matches!(s, Sign::Pos);
    let nonneg = |s: Sign| matches!(s, Sign::Pos | Sign::Zero | Sign::NonNeg);
    let negv = |s: Sign| matches!(s, Sign::Neg);
    let nonpos = |s: Sign| matches!(s, Sign::Neg | Sign::Zero | Sign::NonPos);
    if pos(lo) && pos(hi) {
        Props::POSITIVE
    } else if nonneg(lo) && nonneg(hi) {
        Props::NONNEG
    } else if negv(lo) && negv(hi) {
        Props::NEGATIVE
    } else if nonpos(lo) && nonpos(hi) {
        Props::NONPOS
    } else {
        Props::REAL
    }
}

/// 極限の変数の性質（近づく先 `point` のそば。`point` は ±∞ なら `Pos`・`Neg`、`side` は 0（両側）・1（右）・−1（左））。
/// 極限はそばの値だけで決まるので、そばで成り立つ性質を使ってよい
pub fn limit_props(point: Sign, infinite: bool, side: i32) -> Props {
    match (point, infinite) {
        (Sign::Pos, true) => Props::POSITIVE,
        (Sign::Neg, true) => Props::NEGATIVE,
        (Sign::Pos, false) => Props::POSITIVE,
        (Sign::Neg, false) => Props::NEGATIVE,
        (Sign::Zero, false) => match side {
            1 => Props::POSITIVE,
            -1 => Props::NEGATIVE,
            _ => Props::REAL | Props::NONZERO,
        },
        _ => Props::REAL,
    }
}

// ---------------------------------------------------------------- 符号の判定

/// 符号（実数と分からないものは `Unknown`）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Pos,
    Neg,
    Zero,
    NonNeg,
    NonPos,
    /// 0 でない実数（符号は分からない: $(-1)^n$）
    NonZero,
    Unknown,
}

/// 実数の値の符号の集まり（ビット: 負・0・正）
const N: u8 = 1;
const Z: u8 = 2;
const P: u8 = 4;
const ANY: u8 = N | Z | P;
const SIGNS: [u8; 3] = [N, Z, P];

fn add_sets(a: u8, b: u8) -> u8 {
    let mut r = 0;
    for x in SIGNS.iter().filter(|s| a & **s != 0) {
        for y in SIGNS.iter().filter(|s| b & **s != 0) {
            r |= match (*x, *y) {
                (Z, s) | (s, Z) => s,
                (P, P) => P,
                (N, N) => N,
                _ => ANY,
            };
        }
    }
    r
}

fn mul_sets(a: u8, b: u8) -> u8 {
    let mut r = 0;
    for x in SIGNS.iter().filter(|s| a & **s != 0) {
        for y in SIGNS.iter().filter(|s| b & **s != 0) {
            r |= match (*x, *y) {
                (Z, _) | (_, Z) => Z,
                (P, P) | (N, N) => P,
                _ => N,
            };
        }
    }
    r
}

fn sym_info(p: Props) -> Option<u8> {
    if !p.has(Props::REAL) {
        return None;
    }
    let mut s = ANY;
    if p.has(Props::NONNEG) {
        s &= Z | P;
    }
    if p.has(Props::NONPOS) {
        s &= N | Z;
    }
    if p.has(Props::NONZERO) {
        s &= N | P;
    }
    (s != 0).then_some(s)
}

/// 文字を含まない数の符号（値で決める。EX3 のボール）
fn number_info(t: &Term) -> Option<u8> {
    match t {
        Term::Num(q) => return Some(match num::sign(q) {
            1 => P,
            -1 => N,
            _ => Z,
        }),
        Term::Atom(Atom::I) => return None,
        Term::Atom(_) => return Some(P),
        _ => {}
    }
    if !super::term::is_real_number(t) {
        // 構造で実数と分からない数（主値の根号の入れ子など）は値で決める
        let b = ball::value(t, 64).ok()?;
        if !b.is_real() {
            return None;
        }
    }
    match super::values::real_sign(t) {
        Some(1) => Some(P),
        Some(-1) => Some(N),
        Some(_) => Some(Z),
        None => Some(ANY),
    }
}

/// 実数と分かれば、値の符号の集まり（実数と分からなければ None）。値は定義された所だけを考える（$x^{-2}$ は正）
fn info(t: &Term, a: &Assumptions) -> Option<u8> {
    if t.is_number() {
        return number_info(t);
    }
    match t {
        Term::Sym(s) => sym_info(a.get(s)),
        Term::Add(v) => v.iter().try_fold(Z, |acc, x| Some(add_sets(acc, info(x, a)?))),
        Term::Mul(v) => v.iter().try_fold(P, |acc, x| Some(mul_sets(acc, info(x, a)?))),
        Term::Pow(b, e) => pow_info(b, e, a),
        Term::Fn(f, args) => fn_info(*f, args, a),
        _ => None,
    }
}

fn pow_info(b: &Term, e: &Term, a: &Assumptions) -> Option<u8> {
    if let Some(q) = e.as_rat() {
        let bs = info(b, a)?;
        if let Some(k) = num::as_int(q) {
            let even = !dashu::base::BitTest::bit(&k, 0);
            let negative = k < Int::ZERO;
            let mut r = 0;
            for s in SIGNS.iter().filter(|s| bs & **s != 0) {
                r |= match *s {
                    // 0 の負のべきは定義されない（定義された所だけを考える）
                    Z => {
                        if negative {
                            0
                        } else {
                            Z
                        }
                    }
                    P => P,
                    _ => {
                        if even {
                            P
                        } else {
                            N
                        }
                    }
                };
            }
            return (r != 0).then_some(r);
        }
        // 整数でない有理数乗（主値）: 底が 0 以上の実数のときだけ実数（負の数の主値は複素数）
        if bs & N != 0 {
            return None;
        }
        let mut r = 0;
        if bs & P != 0 {
            r |= P;
        }
        if bs & Z != 0 && num::sign(q) > 0 {
            r |= Z;
        }
        return (r != 0).then_some(r);
    }
    // 指数が文字の式
    if *b == Term::Atom(Atom::E) {
        return info(e, a).map(|_| P);
    }
    let bs = info(b, a);
    if bs == Some(P) && info(e, a).is_some() {
        return Some(P);
    }
    if is_integer(e, a) {
        if b.as_rat().is_some_and(|q| *q == -Rat::ONE) {
            return Some(match parity(e, a) {
                Some(true) => P,
                Some(false) => N,
                None => N | P,
            });
        }
        // 0 でない実数の整数乗は 0 でない実数
        if let Some(s) = bs {
            if s & Z == 0 {
                return Some(if s == P { P } else { N | P });
            }
        }
    }
    None
}

fn fn_info(f: Func, args: &[Term], a: &Assumptions) -> Option<u8> {
    let [u] = args else {
        // 実数の n 乗根 surd(u, n)（n は奇数）は u と同じ符号
        if let (Func::Surd, [u, n]) = (f, args) {
            if super::term::odd_index(n).is_some() {
                return info(u, a);
            }
        }
        return None;
    };
    let s = info(u, a);
    match f {
        // |u| は複素数でも 0 以上の実数
        Func::Abs => Some(match s {
            Some(Z) => Z,
            Some(x) if x & Z == 0 => P,
            _ => Z | P,
        }),
        Func::Exp | Func::Cosh => s.map(|_| P),
        // 0 で 0 の単調増加の奇関数は、中身と同じ符号
        Func::Sinh | Func::Tanh | Func::Asinh | Func::Atan | Func::Cbrt | Func::Sign => s,
        Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Floor | Func::Ceil | Func::Round | Func::Gamma | Func::Zeta | Func::Digamma => {
            if f == Func::Gamma && s == Some(P) {
                return Some(P);
            }
            s.map(|_| ANY)
        }
        Func::Ln | Func::Log10 => (s == Some(P)).then_some(ANY),
        _ => None,
    }
}

/// 符号（計画の EX8 の 3）。文字が無ければ EX3 の値、あれば性質と式の形（正の数の和・積・偶数乗）から
pub fn sign(t: &Term, a: &Assumptions) -> Sign {
    match info(t, a) {
        Some(P) => Sign::Pos,
        Some(N) => Sign::Neg,
        Some(Z) => Sign::Zero,
        Some(s) if s == Z | P => Sign::NonNeg,
        Some(s) if s == N | Z => Sign::NonPos,
        Some(s) if s == N | P => Sign::NonZero,
        _ => Sign::Unknown,
    }
}

/// 実数と分かるか
pub fn is_real(t: &Term, a: &Assumptions) -> bool {
    info(t, a).is_some()
}

/// 共役 $\bar t$。実数と分かっている文字・$i$・$e$ の肩と、四則・整数乗・三角関数だけでできた式なら、$i$ を $-i$ に替えた式
/// （$\overline{(1+i)t}=(1-i)t$・$\overline{e^{it}}=e^{-it}$。$t$ が実数か分からなければ None）
pub fn conjugate(t: &Term, a: &Assumptions) -> Option<Term> {
    if is_real(t, a) {
        return Some(t.clone());
    }
    let all = |v: &[Term]| v.iter().map(|x| conjugate(x, a)).collect::<Option<Vec<_>>>();
    match t {
        Term::Atom(Atom::I) => Some(neg(Term::Atom(Atom::I))),
        Term::Add(v) => all(v).map(add),
        Term::Mul(v) => all(v).map(mul),
        Term::Pow(b, n) if n.as_rat().is_some_and(|r| num::as_int(r).is_some()) => Some(pow(conjugate(b, a)?, (**n).clone())),
        Term::Pow(b, z) if **b == Term::Atom(Atom::E) => Some(pow((**b).clone(), conjugate(z, a)?)),
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh), z) => Some(call(*f, all(z)?)),
        _ => None,
    }
}

/// 整数と分かるか
pub fn is_integer(t: &Term, a: &Assumptions) -> bool {
    match t {
        Term::Num(q) => num::as_int(q).is_some(),
        Term::Sym(s) => a.get(s).has(Props::INTEGER),
        Term::Add(v) | Term::Mul(v) => v.iter().all(|x| is_integer(x, a)),
        Term::Pow(b, e) => {
            if !is_integer(b, a) || !is_integer(e, a) {
                return false;
            }
            // ±1 はどの整数乗も整数。ほかは指数が 0 以上のときだけ
            b.as_rat().is_some_and(|q| *q == Rat::ONE || *q == -Rat::ONE) || info(e, a).is_some_and(|s| s & N == 0)
        }
        Term::Fn(Func::Floor | Func::Ceil | Func::Round, x) => x.len() == 1 && is_real(&x[0], a),
        Term::Fn(Func::Abs | Func::Sign, x) => x.len() == 1 && is_integer(&x[0], a),
        _ => false,
    }
}

/// 整数の式の偶奇（Some(true) は偶数、Some(false) は奇数、分からなければ None）
pub fn parity(t: &Term, a: &Assumptions) -> Option<bool> {
    if !is_integer(t, a) {
        return None;
    }
    if is_integer(&mul(vec![Term::rat(1, 2), t.clone()]), a) {
        return Some(true);
    }
    if is_integer(&mul(vec![Term::rat(1, 2), add(vec![t.clone(), Term::int(-1)])]), a) {
        return Some(false);
    }
    None
}

// ---------------------------------------------------------------- 書き換え

/// 性質が足りるときだけ、値の変わらない書き換えをする（計画の EX8 の 4）。下から作り直し、節ごとに規則を当てる
pub fn refine(t: &Term, a: &Assumptions) -> Term {
    if a.is_empty() || !a.mentions(t) {
        return t.clone();
    }
    refine_at(t, a, 0)
}

fn refine_at(t: &Term, a: &Assumptions, depth: usize) -> Term {
    if !a.mentions(t) {
        return t.clone();
    }
    let r = |x: &Term| refine_at(x, a, depth);
    let built = match t {
        Term::Add(v) => add(v.iter().map(r).collect()),
        Term::Mul(v) => mul(v.iter().map(r).collect()),
        Term::Pow(b, e) => pow(r(b), r(e)),
        Term::Fn(f, v) => call(*f, v.iter().map(r).collect()),
        Term::Tuple(v) => Term::Tuple(v.iter().map(r).collect()),
        Term::List(v) => Term::List(v.iter().map(r).collect()),
        Term::Matrix(rows, cols, v) => Term::Matrix(*rows, *cols, v.iter().map(r).collect()),
        other => other.clone(),
    };
    match rule(&built, a) {
        // 規則が作った式にも、もう一度当てる（√(x²) → |x| → x）。深さで必ず止める
        Some(next) if depth < 8 => refine_at(&next, a, depth + 1),
        Some(next) => next,
        None => built,
    }
}

/// 1 つの節に当てる規則（当たらなければ None）
fn rule(t: &Term, a: &Assumptions) -> Option<Term> {
    match t {
        Term::Fn(f, args) => match (f, args.as_slice()) {
            (Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot, [u]) => trig_shift(*f, u, a),
            (Func::Abs, [u]) => match info(u, a)? {
                s if s & N == 0 => Some(u.clone()),
                s if s & P == 0 => Some(neg(u.clone())),
                _ => None,
            },
            // ln e^u = u（u は実数）
            (Func::Ln, [Term::Pow(b, u)]) if **b == Term::Atom(Atom::E) && is_real(u, a) => Some((**u).clone()),
            (Func::Floor | Func::Ceil | Func::Round, [u]) if is_integer(u, a) => Some(u.clone()),
            (Func::Sign, [u]) => match info(u, a)? {
                P => Some(Term::one()),
                N => Some(Term::int(-1)),
                Z => Some(Term::zero()),
                _ => None,
            },
            _ => None,
        },
        Term::Pow(b, e) => {
            if b.as_rat().is_some_and(|q| *q == -Rat::ONE) {
                return minus_one_power(e, a);
            }
            if **b == Term::Atom(Atom::E) {
                return exp_shift(e, a);
            }
            // 0^{n+1} = 0（指数が正と分かるとき）
            if b.is_zero() {
                return (sign(e, a) == Sign::Pos).then(Term::zero);
            }
            match &**b {
                Term::Pow(u, k) => power_of_power(u, k, e, a),
                // |u|^{2m} = u^{2m}（u は実数）
                Term::Fn(Func::Abs, u) if u.len() == 1 && is_real(&u[0], a) && e.as_rat().is_some_and(|q| num::as_int(q).is_some_and(|k| !dashu::base::BitTest::bit(&k, 0))) => {
                    Some(pow(u[0].clone(), (**e).clone()))
                }
                Term::Mul(v) => power_of_product(v, e, a),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 中身 u を「残り r + h·π/2」に分ける（h は文字を含む整数の式）。文字を含まないずれは正規化（`identities.rs`）が扱う
fn split_half_pi(u: &Term, a: &Assumptions) -> Option<(Term, Term)> {
    let parts: Vec<Term> = match u {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let inv_pi = pow(Term::Atom(Atom::Pi), Term::int(-1));
    let (mut h, mut rest) = (Vec::new(), Vec::new());
    for p in parts {
        let q = mul(vec![Term::int(2), p.clone(), inv_pi.clone()]);
        if is_integer(&q, a) {
            h.push(q);
        } else {
            rest.push(p);
        }
    }
    let h = add(h);
    if h.is_number() {
        return None;
    }
    Some((add(rest), h))
}

/// $f(r + m\pi)$・$f(r + m\pi + \frac{\pi}{2})$（$m$ は整数の式）
fn trig_shift(f: Func, u: &Term, a: &Assumptions) -> Option<Term> {
    let (r, h) = split_half_pi(u, a)?;
    let even = parity(&h, a)?;
    let m = if even { mul(vec![Term::rat(1, 2), h]) } else { mul(vec![Term::rat(1, 2), add(vec![h, Term::int(-1)])]) };
    let sgn = pow(Term::int(-1), m);
    let g = |f: Func| call(f, vec![r.clone()]);
    let out = if even {
        // f(r + mπ): sin・cos・sec・csc は (−1)^m 倍、tan・cot は周期 π
        match f {
            Func::Tan | Func::Cot => g(f),
            _ => mul(vec![sgn, g(f)]),
        }
    } else {
        // f(r + mπ + π/2): sin → cos、cos → −sin、tan → −cot、sec → −csc、csc → sec、cot → −tan
        match f {
            Func::Sin => mul(vec![sgn, g(Func::Cos)]),
            Func::Cos => neg(mul(vec![sgn, g(Func::Sin)])),
            Func::Tan => neg(g(Func::Cot)),
            Func::Sec => neg(mul(vec![sgn, g(Func::Csc)])),
            Func::Csc => mul(vec![sgn, g(Func::Sec)]),
            _ => neg(g(Func::Tan)),
        }
    };
    // 定義されない値（cot 0・csc 0: もとの tan (2m+1)π/2 など）は作らない
    (!undefined_call(&out)).then_some(out)
}

fn undefined_call(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Cot | Func::Csc, v) => v.len() == 1 && v[0].is_zero(),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(undefined_call),
        Term::Pow(b, e) => undefined_call(b) || undefined_call(e),
        _ => false,
    }
}

/// $(-1)^e$: e の和の項のうち、整数の係数 × 整数の式は係数を 2 で割った余りにする（$(-1)^{2n} = 1$、$(-1)^{3n} = (-1)^n$）、
/// 整数の定数は符号にする（$(-1)^{n+1} = -(-1)^n$）。$(-1)^z = e^{i\pi z}$ は和を積に分けられるので、ほかの項はそのまま残す
fn minus_one_power(e: &Term, a: &Assumptions) -> Option<Term> {
    if e.is_number() {
        return None;
    }
    let parts: Vec<Term> = match e {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let (mut flip, mut changed) = (false, false);
    let mut keep = Vec::new();
    for p in parts {
        let (c, s) = split_coeff(&p);
        if let Some(ci) = num::as_int(&c) {
            let odd = dashu::base::BitTest::bit(&ci, 0);
            if s.is_one() {
                flip ^= odd;
                changed = true;
                continue;
            }
            if is_integer(&s, a) {
                if !odd {
                    changed = true;
                    continue;
                }
                if c != Rat::ONE {
                    changed = true;
                }
                keep.push(s);
                continue;
            }
        }
        keep.push(p);
    }
    if !changed {
        return None;
    }
    let base = pow(Term::int(-1), add(keep));
    Some(if flip { neg(base) } else { base })
}

/// $e^u$: u の和の項のうち、文字を含む「$i\pi$ × 整数」は $(-1)^h$ に（$e^{2\pi i n} = 1$）、$c \ln w$（w は正）は $w^c$ にする
fn exp_shift(u: &Term, a: &Assumptions) -> Option<Term> {
    if u.is_number() {
        return None;
    }
    let parts: Vec<Term> = match u {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let inv = pow(mul(vec![Term::Atom(Atom::Pi), Term::Atom(Atom::I)]), Term::int(-1));
    let (mut h, mut pulled, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for p in parts {
        let q = mul(vec![p.clone(), inv.clone()]);
        if !q.is_number() && is_integer(&q, a) {
            h.push(q);
            continue;
        }
        let (c, r) = split_coeff(&p);
        if let Term::Fn(Func::Ln, w) = &r {
            if w.len() == 1 && !w[0].is_number() && info(&w[0], a) == Some(P) {
                pulled.push(pow(w[0].clone(), Term::Num(c)));
                continue;
            }
        }
        rest.push(p);
    }
    if h.is_empty() && pulled.is_empty() {
        return None;
    }
    let mut out = pulled;
    if !h.is_empty() {
        out.push(pow(Term::int(-1), add(h)));
    }
    out.push(pow(Term::Atom(Atom::E), add(rest)));
    Some(mul(out))
}

/// $(u^k)^e$（e は整数でない。整数なら正規化がまとめる）
fn power_of_power(u: &Term, k: &Term, e: &Term, a: &Assumptions) -> Option<Term> {
    let s = info(u, a)?;
    let ke = || mul(vec![k.clone(), e.clone()]);
    // u > 0: (u^k)^e = u^{ke}（k, e は実数）
    if s == P && is_real(k, a) && is_real(e, a) {
        return Some(pow(u.clone(), ke()));
    }
    let (kq, eq) = (k.as_rat()?, e.as_rat()?);
    // u ≥ 0 で k, e が正の数
    if s & N == 0 && num::sign(kq) > 0 && num::sign(eq) > 0 {
        return Some(pow(u.clone(), ke()));
    }
    // u が実数で k が偶数: u^k = |u|^k、(|u|^k)^e = |u|^{ke}（√(x²) = |x|）
    if num::as_int(kq).is_some_and(|k| !dashu::base::BitTest::bit(&k, 0)) {
        return Some(pow(call(Func::Abs, vec![u.clone()]), ke()));
    }
    None
}

/// $(\prod f_i)^e$（e は整数でない）: 0 以上の実数の因子は外に出せる（$\sqrt{4x^2} = 2|x|$、$\sqrt{x^2y^2} = |x||y|$）
fn power_of_product(v: &[Term], e: &Term, a: &Assumptions) -> Option<Term> {
    if !is_real(e, a) || e.as_rat().is_some_and(|q| num::as_int(q).is_some()) {
        return None;
    }
    let (nonneg, other): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|f| info(f, a).is_some_and(|s| s & N == 0));
    if !nonneg.iter().any(|f| !f.is_number()) {
        return None;
    }
    let mut out: Vec<Term> = nonneg.into_iter().map(|f| pow(f, e.clone())).collect();
    if !other.is_empty() {
        out.push(pow(mul(other), e.clone()));
    }
    Some(mul(out))
}

/// 対数を分ける（EX9 の変形に使う。性質が要るので正規化にも [`refine`] にも入れない）:
/// $\ln(ab) = \ln a + \ln b$（$a, b$ が正）、$\ln w^c = c\ln w$（$w$ が正で $c$ が実数）
pub fn expand_log(t: &Term, a: &Assumptions) -> Term {
    let r = |x: &Term| expand_log(x, a);
    let built = match t {
        Term::Add(v) => add(v.iter().map(r).collect()),
        Term::Mul(v) => mul(v.iter().map(r).collect()),
        Term::Pow(b, e) => pow(r(b), r(e)),
        Term::Fn(f, v) => call(*f, v.iter().map(r).collect()),
        other => other.clone(),
    };
    let Term::Fn(Func::Ln, args) = &built else { return built };
    let [w] = args.as_slice() else { return built };
    match w {
        Term::Mul(v) if v.iter().all(|f| info(f, a) == Some(P)) => add(v.iter().map(|f| expand_log(&call(Func::Ln, vec![f.clone()]), a)).collect()),
        Term::Pow(b, c) if info(b, a) == Some(P) && is_real(c, a) => mul(vec![(**c).clone(), expand_log(&call(Func::Ln, vec![(**b).clone()]), a)]),
        _ => built,
    }
}

// ---------------------------------------------------------------- 条件

/// 答えに付ける条件（計画の EX8 の 5）
#[derive(Clone, Debug, PartialEq)]
pub enum Condition {
    Eq(Term, Term),
    Ne(Term, Term),
    Gt(Term, Term),
    Ge(Term, Term),
    IsInteger(Term),
}

impl Condition {
    /// 性質から成り立つか決める（決まらなければ None）
    pub fn decide(&self, a: &Assumptions) -> Option<bool> {
        let diff = |l: &Term, r: &Term| add(vec![l.clone(), neg(r.clone())]);
        match self {
            Condition::Eq(l, r) => {
                let d = diff(l, r);
                match info(&d, a) {
                    Some(Z) => Some(true),
                    Some(s) if s & Z == 0 => Some(false),
                    // 実数と分からない数（複素数）は値で 0 か決める
                    None if d.is_number() => ball::is_zero(&d, &mut Vec::new()),
                    _ => None,
                }
            }
            Condition::Ne(l, r) => Condition::Eq(l.clone(), r.clone()).decide(a).map(|b| !b),
            Condition::Gt(l, r) => match info(&diff(l, r), a)? {
                P => Some(true),
                s if s & P == 0 => Some(false),
                _ => None,
            },
            Condition::Ge(l, r) => match info(&diff(l, r), a)? {
                s if s & N == 0 => Some(true),
                N => Some(false),
                _ => None,
            },
            Condition::IsInteger(t) => {
                if is_integer(t, a) {
                    Some(true)
                } else if t.as_rat().is_some() {
                    Some(false)
                } else {
                    None
                }
            }
        }
    }

    /// 画面に添える LaTeX（「（$n \ne -1$ のとき）」の中身）
    pub fn latex(&self) -> String {
        let st = super::latex::Style::default();
        let tex = |t: &Term| super::latex::to_latex(t, &st);
        match self {
            Condition::Eq(l, r) => format!("{}={}", tex(l), tex(r)),
            Condition::Ne(l, r) => format!("{}\\ne {}", tex(l), tex(r)),
            Condition::Gt(l, r) => format!("{}>{}", tex(l), tex(r)),
            Condition::Ge(l, r) => format!("{}\\ge {}", tex(l), tex(r)),
            Condition::IsInteger(t) => format!("{}\\in\\mathbb{{Z}}", tex(t)),
        }
    }
}

/// 条件つきの答えの 1 つ
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub term: Term,
    pub conditions: Vec<Condition>,
}

/// 規則が「$l \ne r$ のとき general、$l = r$ のとき special」と場合を分けるときの答え。
/// 性質で決まれば 1 つ（条件なし）、決まらなければ条件つきの 2 つ（general が先）
pub fn split_cases(l: &Term, r: &Term, a: &Assumptions, general: impl FnOnce() -> Term, special: impl FnOnce() -> Term) -> Vec<Case> {
    match Condition::Eq(l.clone(), r.clone()).decide(a) {
        Some(true) => vec![Case { term: special(), conditions: Vec::new() }],
        Some(false) => vec![Case { term: general(), conditions: Vec::new() }],
        None => vec![
            Case { term: general(), conditions: vec![Condition::Ne(l.clone(), r.clone())] },
            Case { term: special(), conditions: vec![Condition::Eq(l.clone(), r.clone())] },
        ],
    }
}

// ---------------------------------------------------------------- 照らし合わせに入れる値

/// 性質を満たす有理数の値（`k` 番目。計画の 2.4 の 5: 答えが文字を含むときに入れる値）。
/// 実数の文字には負の値も入れる（√(x²) を x にするような誤りを見つけるため）
pub fn sample(p: Props, k: usize) -> Term {
    const MIXED: [(i64, u64); 8] = [(3, 7), (-5, 3), (11, 4), (2, 9), (-7, 5), (13, 6), (5, 8), (-1, 3)];
    const POS: [(i64, u64); 8] = [(3, 7), (5, 3), (11, 4), (2, 9), (7, 5), (13, 6), (5, 8), (1, 3)];
    const INTS: [i64; 8] = [3, -2, 5, 1, -4, 2, 0, -1];
    const NONZERO_INTS: [i64; 8] = [3, -2, 5, 1, -4, 2, 7, -1];
    const NATS: [i64; 8] = [3, 1, 5, 2, 4, 7, 6, 8];
    const NONNEG_INTS: [i64; 8] = [3, 0, 5, 2, 4, 1, 6, 7];
    let k = k % 8;
    let p = p.closed();
    if p.has(Props::INTEGER) {
        return Term::int(if p.has(Props::NATURAL) {
            NATS[k]
        } else if p.has(Props::NONNEG) {
            NONNEG_INTS[k]
        } else if p.has(Props::NEGATIVE) {
            -NATS[k]
        } else if p.has(Props::NONPOS) {
            -NONNEG_INTS[k]
        } else if p.has(Props::NONZERO) {
            NONZERO_INTS[k]
        } else {
            INTS[k]
        });
    }
    let (n, d) = if p.has(Props::NONNEG) {
        POS[k]
    } else if p.has(Props::NONPOS) {
        let (n, d) = POS[k];
        (-n, d)
    } else {
        MIXED[k]
    };
    Term::rat(n, d)
}

/// 文字 `names` に入れる値の組を `count` 組（文字ごとに番号をずらす）
pub fn sample_points(names: &[String], a: &Assumptions, count: usize) -> Vec<Vec<(String, Term)>> {
    (0..count)
        .map(|k| {
            names
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let v = sample(a.get(n), k + 3 * i);
                    // シートの行が複素数と決めた文字（letter_kinds.rs）は、実部と虚部のある値で
                    let v = if a.get(n) == Props::NONE && crate::letter_kinds::is_complex(n) { add(vec![v, mul(vec![sample(Props::REAL, k + 3 * i + 5), Term::Atom(Atom::I)])]) } else { v };
                    (n.clone(), v)
                })
                .collect()
        })
        .collect()
}
