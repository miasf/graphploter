//! 厳密値の道の式の形 [`Term`] と、自動の正規化（計画 `docs/plan-exact-core.md` の EX2）。
//!
//! 式は作るたびに正規化する（Wolfram の自動の評価と同じ）。正規化は**いつも正しい書き換えだけ**:
//! - 数どうしは分数のまま計算する。数の根号は「有理数 × $R^{1/n}$」（$R$ は $n$ 乗の因子を持たない 2 以上の整数）にする（$\sqrt8 = 2\sqrt2$）
//! - 和は入れ子をほどき、同類項をまとめ、並べる（数の項は最後に 1 つ）。積も同じ（数の係数は先頭に 1 つ、同じ底のべきはまとめる）
//! - **数だけの式**（文字を含まない式）は、積・整数乗を展開して和の形にする（$(1+\sqrt2)^2 = 3 + 2\sqrt2$）。
//!   分母が「有理数 + 有理数 × 根号 1 つ」か「有理数 + 有理数 × $i$」なら共役を掛けて分母を払う
//! - 文字を含む式は展開しない（$(x+1)^2$ のまま）。数の係数だけは和に配る（$2(x+1) = 2x + 2$）
//! - $\sqrt{x^2}$ を $x$ に、$(x^a)^b$ を $x^{ab}$ にするような、文字の性質が要る書き換えはしない。底が正の数なら $(c^a)^b = c^{ab}$ にする。
//!   性質が要る書き換えは EX8 の [`super::assume::refine`] が、性質の分かる所（記法が束縛した文字・座標）でだけする。
//!   正規化の関数（[`add`]・[`mul`]・[`pow`]・[`call`]）は性質を見ないので、同じ式はいつも同じ形になる
//! - $\ln$ は正の有理数なら素数の対数の和にする（$\ln 8 = 3\ln 2$）。$e^{c\ln a}$ は $a^c$（$a$ は正の数）
//! - 関数は自明な値だけ（$\sin 0$・$\ln 1$）と、整数の関数（階乗・二項係数・GCD・mod）。特別な値の表は文書 8 の SC0

use super::num::{self, Int, Nat, Rat};
use super::{spend, Budget};
use crate::functions::Func;
use dashu::base::Abs;
use std::collections::BTreeMap;

/// 定数の原子（計画の 2.8）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Atom {
    Pi,
    E,
    I,
    EulerGamma,
    Catalan,
}

/// 式の形。`Ord` は「正規の順」（同類項を見つけるための順で、見せる順ではない。見せる順は EX4）
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Term {
    Num(Rat),
    Atom(Atom),
    /// 文字（座標・束縛された変数）
    Sym(String),
    /// 2 個以上。正規の順に並べ、同類項はまとめ済み。数の項は最後に 1 つだけ
    Add(Vec<Term>),
    /// 2 個以上。数の係数は先頭に 1 つだけ。同じ底はまとめ済み
    Mul(Vec<Term>),
    Pow(Box<Term>, Box<Term>),
    Fn(Func, Vec<Term>),
    Tuple(Vec<Term>),
    List(Vec<Term>),
    /// 行列（行の順に並べた成分。文書 8 の LA0）
    Matrix(usize, usize, Vec<Term>),
}

impl Term {
    pub fn int(v: i64) -> Term {
        Term::Num(Rat::from(Int::from(v)))
    }

    pub fn rat(n: i64, d: u64) -> Term {
        Term::Num(Rat::from_parts(Int::from(n), Nat::from(d)))
    }

    pub fn zero() -> Term {
        Term::int(0)
    }

    pub fn one() -> Term {
        Term::int(1)
    }

    pub fn as_rat(&self) -> Option<&Rat> {
        match self {
            Term::Num(q) => Some(q),
            _ => None,
        }
    }

    pub fn is_zero(&self) -> bool {
        matches!(self, Term::Num(q) if q.is_zero())
    }

    pub fn is_one(&self) -> bool {
        matches!(self, Term::Num(q) if *q == Rat::ONE)
    }

    /// 文字を含まない（数だけの）式か
    pub fn is_number(&self) -> bool {
        match self {
            Term::Num(_) | Term::Atom(_) => true,
            Term::Sym(_) => false,
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().all(Term::is_number),
            Term::Pow(b, e) => b.is_number() && e.is_number(),
            Term::Tuple(_) | Term::List(_) | Term::Matrix(..) => false,
        }
    }

    /// 節の数（大きさの上限に使う）
    pub fn size(&self) -> usize {
        match self {
            Term::Num(_) | Term::Atom(_) | Term::Sym(_) => 1,
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => 1 + v.iter().map(Term::size).sum::<usize>(),
            Term::Pow(b, e) => 1 + b.size() + e.size(),
        }
    }

    /// 0 で割った所（$0^{-k}$）を含むか
    pub fn has_division_by_zero(&self) -> bool {
        match self {
            Term::Pow(b, e) => (b.is_zero() && e.as_rat().is_some_and(|q| num::sign(q) < 0)) || b.has_division_by_zero() || e.has_division_by_zero(),
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(Term::has_division_by_zero),
            _ => false,
        }
    }
}

/// 係数と残り（`3x` → (3, x)、`5` → (5, 1)）
pub fn split_coeff(t: &Term) -> (Rat, Term) {
    match t {
        Term::Num(q) => (q.clone(), Term::one()),
        Term::Mul(v) => match v.first() {
            Some(Term::Num(q)) => {
                let rest: Vec<Term> = v[1..].to_vec();
                (q.clone(), if rest.len() == 1 { rest.into_iter().next().unwrap() } else { Term::Mul(rest) })
            }
            _ => (Rat::ONE, t.clone()),
        },
        _ => (Rat::ONE, t.clone()),
    }
}

/// 係数 × 残り（残りは正規化済み・Add でない）
fn with_coeff(c: Rat, rest: Term) -> Term {
    if c.is_zero() {
        return Term::zero();
    }
    if rest.is_one() {
        return Term::Num(c);
    }
    if c == Rat::ONE {
        return rest;
    }
    match rest {
        Term::Mul(v) => {
            let mut out = vec![Term::Num(c)];
            out.extend(v);
            Term::Mul(out)
        }
        other => Term::Mul(vec![Term::Num(c), other]),
    }
}

/// 和（正規化する）
pub fn add(terms: Vec<Term>) -> Term {
    let mut constant = Rat::ZERO;
    let mut map: BTreeMap<Term, Rat> = BTreeMap::new();
    fn push(t: Term, constant: &mut Rat, map: &mut BTreeMap<Term, Rat>) {
        match t {
            Term::Add(v) => {
                for x in v {
                    push(x, constant, map);
                }
            }
            Term::Num(q) => *constant += q,
            other => {
                let (c, r) = split_coeff(&other);
                *map.entry(r).or_insert(Rat::ZERO) += c;
            }
        }
    }
    for t in terms {
        push(t, &mut constant, &mut map);
    }
    // 常用対数の和が 10 の整数乗の対数になれば整数にする（log 2 + log 5 = 1。文書 8 の SC0）
    let logs: Vec<(Term, Rat, Rat)> = map
        .iter()
        .filter_map(|(r, c)| match r {
            Term::Fn(Func::Log10, a) if a.len() == 1 => a[0].as_rat().filter(|q| num::sign(q) > 0).map(|q| (r.clone(), c.clone(), q.clone())),
            _ => None,
        })
        .collect();
    if logs.len() >= 2 {
        let items: Vec<(Rat, Rat)> = logs.iter().map(|(_, c, a)| (c.clone(), a.clone())).collect();
        if let Some(m) = super::values::fold_log10(&items) {
            for (r, _, _) in &logs {
                map.remove(r);
            }
            constant += m;
        }
    }
    // sin²u + cos²u = 1 などの 2 乗の恒等式（identities.rs）。取り出した項を足し直して、もう一度当てる
    for _ in 0..8 {
        let mut extra = Vec::new();
        if !super::identities::pythagorean(&mut map, &mut extra) {
            break;
        }
        for t in extra {
            push(t, &mut constant, &mut map);
        }
    }
    spend(map.len() as u64 + 1);
    let mut out: Vec<Term> = map.into_iter().filter(|(_, c)| !c.is_zero()).map(|(r, c)| with_coeff(c, r)).collect();
    if !constant.is_zero() {
        out.push(Term::Num(constant));
    }
    match out.len() {
        0 => Term::zero(),
        1 => out.pop().unwrap(),
        _ => Term::Add(out),
    }
}

pub fn neg(t: Term) -> Term {
    mul(vec![Term::int(-1), t])
}

pub fn sub(a: Term, b: Term) -> Term {
    add(vec![a, neg(b)])
}

pub fn div(a: Term, b: Term) -> Term {
    mul(vec![a, pow(b, Term::int(-1))])
}

/// 積の因子を集める: 係数と、底 → 指数の和
fn collect(factors: Vec<Term>, coef: &mut Rat, bases: &mut BTreeMap<Term, Vec<Term>>) {
    for f in factors {
        match f {
            Term::Num(q) => *coef *= q,
            Term::Mul(v) => collect(v, coef, bases),
            Term::Pow(b, e) => bases.entry(*b).or_default().push(*e),
            other => bases.entry(other).or_default().push(Term::one()),
        }
    }
}

/// 積（正規化する）
pub fn mul(factors: Vec<Term>) -> Term {
    let mut coef = Rat::ONE;
    let mut bases: BTreeMap<Term, Vec<Term>> = BTreeMap::new();
    collect(factors, &mut coef, &mut bases);
    // 底ごとに指数を足して pow で作り直す。pow の結果に係数や新しい因子が出たら、もう一度集める（数の根号の整理）
    let mut fs: Vec<Term> = Vec::new();
    for _round in 0..4 {
        if coef.is_zero() {
            return Term::zero();
        }
        let mut again: Vec<Term> = Vec::new();
        let mut settled = true;
        for (b, es) in std::mem::take(&mut bases) {
            let e = add(es);
            let p = pow(b, e);
            match p {
                Term::Num(q) => coef *= q,
                Term::Mul(_) => {
                    settled = false;
                    again.push(p);
                }
                other => again.push(other),
            }
        }
        if settled {
            fs = again;
            break;
        }
        collect(again, &mut coef, &mut bases);
        if bases.is_empty() {
            break;
        }
    }
    if !bases.is_empty() {
        // 4 回で落ち着かなかった（起きないはず）: そのまま並べる
        for (b, es) in bases {
            fs.push(pow(b, add(es)));
        }
    }
    if coef.is_zero() {
        return Term::zero();
    }
    combine_radicals(&mut coef, &mut fs);
    spend(fs.len() as u64 + 1);
    // 数だけの積に和があれば展開する。文字を含む積でも、因子が和 1 つだけなら数の係数を配る
    let all_numbers = fs.iter().all(Term::is_number);
    let has_add = fs.iter().any(|f| matches!(f, Term::Add(_)));
    if has_add && all_numbers && fs.len() > 1 {
        return expand_product(coef, fs);
    }
    if fs.len() == 1 && coef != Rat::ONE {
        if let Term::Add(v) = &fs[0] {
            return add(v.iter().map(|t| mul(vec![Term::Num(coef.clone()), t.clone()])).collect());
        }
    }
    fs.sort();
    match (fs.len(), coef == Rat::ONE) {
        (0, _) => Term::Num(coef),
        (1, true) => fs.pop().unwrap(),
        _ => {
            let mut out = Vec::with_capacity(fs.len() + 1);
            if coef != Rat::ONE {
                out.push(Term::Num(coef));
            }
            out.extend(fs);
            Term::Mul(out)
        }
    }
}

/// 数の根号 $R^{1/n}$ どうしで、同じ $n$ のものを 1 つにまとめる（$\sqrt2\sqrt3 = \sqrt6$、$\sqrt2\sqrt6 = 2\sqrt3$）
fn combine_radicals(coef: &mut Rat, fs: &mut Vec<Term>) {
    let mut by_n: BTreeMap<u64, Int> = BTreeMap::new();
    let mut rest = Vec::new();
    for f in fs.drain(..) {
        if let Some((r, n)) = radical_parts(&f) {
            let e = by_n.entry(n).or_insert(Int::ONE);
            *e *= r;
        } else {
            rest.push(f);
        }
    }
    for (n, r) in by_n {
        match rational_power(&Rat::from(r), &Rat::from_parts(Int::ONE, Nat::from(n))) {
            Term::Num(q) => *coef *= q,
            Term::Mul(v) => {
                for t in v {
                    match t {
                        Term::Num(q) => *coef *= q,
                        other => rest.push(other),
                    }
                }
            }
            other => rest.push(other),
        }
    }
    *fs = rest;
}

/// $R^{1/n}$（$R$ は 2 以上の整数）なら (R, n)
fn radical_parts(t: &Term) -> Option<(Int, u64)> {
    let Term::Pow(b, e) = t else { return None };
    let (Term::Num(r), Term::Num(q)) = (&**b, &**e) else { return None };
    let r = num::as_int(r)?;
    if r < Int::from(2) || *q.numerator() != Int::ONE {
        return None;
    }
    Some((r, u64::try_from(q.denominator()).ok()?))
}

/// 数だけの因子の積を、和の形に展開する（大きさは仕事の量で数える）
fn expand_product(coef: Rat, fs: Vec<Term>) -> Term {
    let mut acc: Vec<Term> = vec![Term::Num(coef)];
    for f in fs {
        let parts: Vec<Term> = match f {
            Term::Add(v) => v,
            other => vec![other],
        };
        let mut next = Vec::with_capacity(acc.len() * parts.len());
        for a in &acc {
            for p in &parts {
                next.push(mul(vec![a.clone(), p.clone()]));
            }
        }
        spend(next.len() as u64);
        acc = match add(next) {
            Term::Add(v) => v,
            other => vec![other],
        };
    }
    add(acc)
}

/// $(-1)^s$（$-1 < s \le 1$）の主値。cos・sin の値が表にある $s$ だけ
fn minus_one_power(s: &Rat) -> Option<Term> {
    let d = u64::try_from(s.denominator()).ok()?;
    let nm = i64::try_from(s.numerator()).ok()?;
    // e^{iπs} = cos πs + i sin πs。s = nm/d、d ∈ {1, 2, 3, 4, 6}
    let (c, sn) = trig_pi(nm, d)?;
    Some(add(vec![c, mul(vec![sn, Term::Atom(Atom::I)])]))
}

/// $(\cos\frac{p\pi}{q}, \sin\frac{p\pi}{q})$（表は `values.rs`。分母 1, 2, 3, 4, 5, 6, 8, 10, 12）
pub(crate) fn trig_pi(p: i64, q: u64) -> Option<(Term, Term)> {
    let r = Rat::from_parts(Int::from(p), Nat::from(q));
    super::values::trig_of_pi_multiple(&r).map(|(c, s, _)| (c, s))
}

/// 有理数の有理数乗（計画の EX2 の 1）
pub fn rational_power(b: &Rat, e: &Rat) -> Term {
    if let Some(k) = num::as_int(e) {
        if b.is_zero() {
            return if num::sign(e) > 0 { Term::zero() } else if num::sign(e) == 0 { Term::one() } else { Term::Pow(Box::new(Term::zero()), Box::new(Term::Num(e.clone()))) };
        }
        let Ok(k) = i64::try_from(&k) else { return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone()))) };
        if k.unsigned_abs() > 100_000 {
            return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone())));
        }
        // 2 乗をくり返す漸化式 a_{n+1}=a_n^2+1 は、番号ごとに桁が 2 倍になる。大きすぎる数は、べきのまま
        let bits = (dashu::base::BitTest::bit_len(b.numerator()) + dashu::base::BitTest::bit_len(b.denominator())) as u64 * k.unsigned_abs();
        if bits > 1 << 22 {
            spend(1 << 20);
            return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone())));
        }
        spend(k.unsigned_abs() / 64 + bits / 4096 + 1);
        return Term::Num(b.pow(k as isize));
    }
    if b.is_zero() {
        return if num::sign(e) > 0 { Term::zero() } else { Term::Pow(Box::new(Term::zero()), Box::new(Term::Num(e.clone()))) };
    }
    if num::sign(b) < 0 {
        // 主値: (−b)^e = |b|^e · (−1)^e
        let s = reduce_mod_two(e);
        let mag = rational_power(&b.clone().abs(), e);
        let unit = match minus_one_power(&s) {
            Some(u) => return mul(vec![mag, u]),
            None => Term::Pow(Box::new(Term::int(-1)), Box::new(Term::Num(s))),
        };
        // 表に無い (−1)^s はそのまま因子にする（mul に渡すと、また (−1)^s を作ろうとして戻ってくる）
        if mag.is_one() {
            return unit;
        }
        let (c, rest) = split_coeff(&mag);
        let mut fs: Vec<Term> = match rest {
            Term::Mul(v) => v,
            r if r.is_one() => Vec::new(),
            r => vec![r],
        };
        fs.push(unit);
        fs.sort();
        if c != Rat::ONE {
            fs.insert(0, Term::Num(c));
        }
        return if fs.len() == 1 { fs.pop().unwrap() } else { Term::Mul(fs) };
    }
    // b > 0、e = m/n（n > 1）。b^{m/n} = (x/y)^{1/n}（m < 0 なら分子と分母を入れ替える）
    let m = e.numerator().clone();
    let Ok(n) = u64::try_from(e.denominator()) else { return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone()))) };
    let (num_part, den_part) = (Int::from(b.numerator().clone()), Int::from(b.denominator().clone()));
    let (xb, yb) = if num::sign(&Rat::from(m.clone())) < 0 { (den_part, num_part) } else { (num_part, den_part) };
    let Ok(ma) = usize::try_from(m.clone().abs()) else { return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone()))) };
    if ma > 10_000 {
        return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone())));
    }
    let x = xb.pow(ma);
    let y = yb.pow(ma);
    // 分母の y^{n−1} が大きすぎて作れない（2^{-1/10^{16}}。スライダーの値 10^{16}・10^{-9} の指数）: べきのまま持つ
    if (dashu::base::BitTest::bit_len(&y) as u64).saturating_sub(1).saturating_mul(n) > MOST_ROOT_BITS {
        return Term::Pow(Box::new(Term::Num(b.clone())), Box::new(Term::Num(e.clone())));
    }
    // (x/y)^{1/n} = (x y^{n−1})^{1/n} / y
    let big_n = &x * y.pow(n as usize - 1);
    let (outside, radicand, degree) = root_split(&big_n, n);
    let coef = Rat::from_parts(outside, Nat::ONE) / Rat::from(y);
    if radicand == Int::ONE {
        return Term::Num(coef);
    }
    let rad = Term::Pow(Box::new(Term::Num(Rat::from(radicand))), Box::new(Term::rat(1, degree)));
    if coef == Rat::ONE {
        rad
    } else {
        Term::Mul(vec![Term::Num(coef), rad])
    }
}

/// 根号の中に作ってよい数の大きさ（ビット。$y^{n-1}$ を作って素因数に分ける所の、時間とメモリの守り）
const MOST_ROOT_BITS: u64 = 1 << 20;

/// $s \bmod 2$ を $(-1, 1]$ に寄せる
fn reduce_mod_two(s: &Rat) -> Rat {
    let two = Rat::from(Int::from(2));
    let mut r = s.clone();
    // floor((r + 1) / 2) を引く
    let k = (r.clone() + Rat::ONE) / &two;
    let fl = k.floor();
    r -= Rat::from(fl) * &two;
    if r <= -Rat::ONE {
        r += two;
    }
    r
}

/// $N^{1/n} = c \cdot R^{1/d}$（$R$ は $d$ 乗の因子を持たない。$d \mid n$ まで次数を下げる）
///
/// 桁の多い数の素因数分解は重いので、答えを覚える（近い分数の端を入れた根号の式は、同じ数の根を何度も作る。issue 391）
fn root_split(nn: &Int, n: u64) -> (Int, Int, u64) {
    thread_local! {
        static KNOWN: std::cell::RefCell<std::collections::HashMap<(Int, u64), (Int, Int, u64)>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    // 小さい数は、覚えるより分けるほうが速い
    if u64::try_from(nn).is_ok() {
        return root_split_new(nn, n);
    }
    let key = (nn.clone(), n);
    if let Some(v) = KNOWN.with(|m| m.borrow().get(&key).cloned()) {
        return v;
    }
    let v = root_split_new(nn, n);
    KNOWN.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= 4096 {
            m.clear();
        }
        m.insert(key, v.clone());
    });
    v
}

fn root_split_new(nn: &Int, n: u64) -> (Int, Int, u64) {
    let budget = Budget::new(20_000);
    let (fs, rest) = match num::factor_int(nn, &budget) {
        Ok(v) => v,
        Err(_) => (Vec::new(), Some(nn.clone())),
    };
    let mut outside = Int::ONE;
    let mut parts: Vec<(Int, u64)> = Vec::new();
    for (p, k) in fs {
        let k = k as u64;
        outside *= p.pow((k / n) as usize);
        if k % n != 0 {
            parts.push((p, k % n));
        }
    }
    // 次数を下げる: g = gcd(n, 指数たち)
    let mut g = n;
    for (_, k) in &parts {
        g = gcd_u64(g, *k);
    }
    if rest.is_some() {
        g = 1;
    }
    let d = n / g.max(1);
    let mut radicand = Int::ONE;
    for (p, k) in parts {
        radicand *= p.pow((k / g.max(1)) as usize);
    }
    if let Some(r) = rest {
        radicand *= r.pow(1);
    }
    let degree = if radicand == Int::ONE { 1 } else { d };
    (outside, radicand, degree)
}

fn gcd_u64(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd_u64(b, a % b)
    }
}

/// べき（正規化する）
pub fn pow(b: Term, e: Term) -> Term {
    if e.is_zero() {
        return Term::one();
    }
    if e.is_one() {
        return b;
    }
    if b.is_one() {
        return Term::one();
    }
    if let Some(t) = super::identities::log_ratio_power(&b, &e) {
        return t;
    }
    // 複素数の数のべき（文書 8 の CF0）: 1/(a+bi)、主値の有理数のべき（e^{a+bi} はそのまま。Re・Im・conj の中だけ展開する）
    if let Some(t) = super::complex::power(&b, &e) {
        return t;
    }
    match (&b, &e) {
        (Term::Num(qb), Term::Num(qe)) => return rational_power(qb, qe),
        (Term::Atom(Atom::I), Term::Num(qe)) => {
            if let Some(k) = num::as_int(qe) {
                let r = i64::try_from(&(k % Int::from(4))).unwrap_or(0).rem_euclid(4);
                return match r {
                    0 => Term::one(),
                    1 => Term::Atom(Atom::I),
                    2 => Term::int(-1),
                    _ => neg(Term::Atom(Atom::I)),
                };
            }
            // i^s = e^{iπs/2}
            return pow(Term::Atom(Atom::E), mul(vec![e.clone(), Term::Atom(Atom::Pi), Term::Atom(Atom::I), Term::rat(1, 2)]));
        }
        (Term::Atom(Atom::I), _) => {
            return pow(Term::Atom(Atom::E), mul(vec![e.clone(), Term::Atom(Atom::Pi), Term::Atom(Atom::I), Term::rat(1, 2)]));
        }
        (Term::Atom(Atom::E), _) => {
            if let Some(t) = exp_rules(&e) {
                return t;
            }
        }
        (Term::Pow(c, f), Term::Num(qe)) if num::as_int(qe).is_some() => return pow((**c).clone(), mul(vec![(**f).clone(), e.clone()])),
        // (|u|³)^{2/3} = |u|²・|u³|^{2/3} = |u|²（底は負でない。どちらの指数も正の数）
        (Term::Pow(c, f), Term::Num(qe)) if num::sign(qe) > 0 && matches!(&**c, Term::Fn(Func::Abs, _)) && matches!(&**f, Term::Num(q) if num::sign(q) > 0) => {
            return pow((**c).clone(), mul(vec![(**f).clone(), e.clone()]));
        }
        (Term::Fn(Func::Abs, v), Term::Num(qe)) if num::sign(qe) > 0 && num::as_int(qe).is_none() && matches!(v.as_slice(), [Term::Pow(_, k)] if matches!(&**k, Term::Num(q) if num::sign(q) > 0 && num::as_int(q).is_some())) => {
            let [Term::Pow(u, k)] = v.as_slice() else { unreachable!("上で形を確かめた") };
            return pow(call(Func::Abs, vec![(**u).clone()]), mul(vec![(**k).clone(), e.clone()]));
        }
        (Term::Pow(c, f), _) if is_positive_number(c) => return pow((**c).clone(), mul(vec![(**f).clone(), e.clone()])),
        (Term::Mul(v), Term::Num(qe)) if num::as_int(qe).is_some() => return mul(v.iter().map(|t| pow(t.clone(), e.clone())).collect()),
        (Term::Mul(v), _) => {
            // 正の数の因子は外に出せる: (4x)^{1/2} = 2 x^{1/2}
            let (pos, other): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(is_positive_number);
            if !pos.is_empty() && !other.is_empty() {
                let mut out: Vec<Term> = pos.into_iter().map(|t| pow(t, e.clone())).collect();
                out.push(Term::Pow(Box::new(mul(other)), Box::new(e.clone())));
                return mul(out);
            }
        }
        (Term::Add(_), Term::Num(qe)) if b.is_number() && *qe == Rat::from_parts(Int::ONE, Nat::from(2u8)) && super::algebraic::denest_sqrt(&b).is_some() => {
            return super::algebraic::denest_sqrt(&b).unwrap();
        }
        (Term::Add(_), Term::Num(qe)) if b.is_number() => {
            if let Some(k) = num::as_int(qe).and_then(|k| i64::try_from(&k).ok()) {
                if k > 0 && k <= 64 {
                    return expand_product(Rat::ONE, vec![b.clone(); k as usize]);
                }
                if k < 0 && k >= -64 {
                    if let Some(inv) = conjugate_inverse(&b).or_else(|| super::algebraic::inverse(&b)) {
                        return pow(inv, Term::int(-k));
                    }
                }
            }
        }
        _ => {}
    }
    Term::Pow(Box::new(b), Box::new(e))
}

/// 正の数と分かる式（正の有理数・π・e・正の数の根号とその積）
pub fn is_positive_number(t: &Term) -> bool {
    match t {
        Term::Num(q) => num::sign(q) > 0,
        Term::Atom(Atom::Pi | Atom::E | Atom::EulerGamma | Atom::Catalan) => true,
        Term::Pow(b, e) => is_positive_number(b) && e.as_rat().is_some(),
        Term::Mul(v) => v.iter().all(is_positive_number),
        _ => false,
    }
}

/// $e^{x}$ の規則: $x = \sum c_j \ln a_j + (\text{残り})$ で $a_j$ が正の数なら $\prod a_j^{c_j} \cdot e^{\text{残り}}$。
/// 残りの中の $i\pi s$（$s$ は 6 で割り切れる分母の有理数）は $\cos\pi s + i\sin\pi s$
fn exp_rules(x: &Term) -> Option<Term> {
    let parts: Vec<Term> = match x {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut pulled: Vec<Term> = Vec::new();
    let mut rest: Vec<Term> = Vec::new();
    let mut ipi = Rat::ZERO;
    for p in parts {
        let (c, r) = split_coeff(&p);
        match &r {
            Term::Fn(Func::Ln, a) if a.len() == 1 && is_positive_number(&a[0]) => pulled.push(pow(a[0].clone(), Term::Num(c))),
            Term::Mul(v) if v.len() == 2 && v.contains(&Term::Atom(Atom::Pi)) && v.contains(&Term::Atom(Atom::I)) => ipi += c,
            _ => rest.push(p),
        }
    }
    let mut euler = None;
    if !ipi.is_zero() {
        let s = reduce_mod_two(&ipi);
        match minus_one_power(&s) {
            Some(u) => euler = Some(u),
            None => rest.push(mul(vec![Term::Num(ipi), Term::Atom(Atom::Pi), Term::Atom(Atom::I)])),
        }
    }
    if pulled.is_empty() && euler.is_none() {
        return None;
    }
    let mut out = pulled;
    if let Some(u) = euler {
        out.push(u);
    }
    if !rest.is_empty() {
        out.push(Term::Pow(Box::new(Term::Atom(Atom::E)), Box::new(add(rest))));
    }
    Some(mul(out))
}

/// 実部と虚部（数だけの式で、$i$ 以外の原子が全部実数のとき）
pub fn re_im(t: &Term) -> Option<(Term, Term)> {
    let parts: Vec<Term> = match t {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut re = Vec::new();
    let mut im = Vec::new();
    for p in parts {
        let fs: Vec<Term> = match &p {
            Term::Mul(v) => v.clone(),
            other => vec![other.clone()],
        };
        let has_i = fs.iter().filter(|f| **f == Term::Atom(Atom::I)).count();
        let others: Vec<Term> = fs.iter().filter(|f| **f != Term::Atom(Atom::I)).cloned().collect();
        if !others.iter().all(is_real_number) {
            return None;
        }
        match has_i {
            0 => re.push(p),
            1 => im.push(mul(others)),
            _ => return None,
        }
    }
    Some((add(re), add(im)))
}

/// 実数と分かる数（有理数・π・e・正の数の根号・正の数の対数）
pub(crate) fn is_real_number(t: &Term) -> bool {
    match t {
        Term::Num(_) => true,
        Term::Atom(a) => *a != Atom::I,
        Term::Pow(b, e) if e.as_rat().is_some() && is_positive_number(b) => true,
        // 正の数の実数乗（e^{−√3/2}。文書 8 の CF0）
        Term::Pow(b, e) if is_positive_number(b) && e.is_number() && is_real_number(e) => true,
        // 入れ子の根号 √(10 − 2√5): 中身が実数で、値が正と分かれば実数
        Term::Pow(b, e) => e.as_rat().is_some() && b.is_number() && is_real_number(b) && super::values::real_sign(b) == Some(1),
        Term::Mul(v) | Term::Add(v) => v.iter().all(is_real_number),
        Term::Fn(Func::Ln, a) => a.len() == 1 && is_positive_number(&a[0]),
        // 実数の引数で実数の値になる関数
        Term::Fn(Func::Sin | Func::Cos | Func::Tan | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Asinh | Func::Abs | Func::Zeta | Func::Gamma | Func::Digamma, a) => {
            a.len() == 1 && is_real_number(&a[0])
        }
        _ => false,
    }
}

/// 分母を払う: $a + b\sqrt d$ と $a + bi$（$a, b$ は有理数）の逆数
fn conjugate_inverse(t: &Term) -> Option<Term> {
    let Term::Add(v) = t else { return None };
    if v.len() != 2 {
        return None;
    }
    let a = v.iter().find_map(|p| p.as_rat().cloned())?;
    let other = v.iter().find(|p| p.as_rat().is_none())?;
    let (b, r) = split_coeff(other);
    let norm = match &r {
        Term::Atom(Atom::I) => a.clone() * &a + b.clone() * &b,
        Term::Pow(base, e) if matches!(&**e, Term::Num(q) if *q == Rat::from_parts(Int::ONE, Nat::from(2u8))) => {
            let d = base.as_rat()?.clone();
            a.clone() * &a - b.clone() * &b * d
        }
        _ => return None,
    };
    if norm.is_zero() {
        return None;
    }
    // 1/(a + b r) = (a − b r) / norm
    Some(add(vec![Term::Num(a / &norm), with_coeff(-b / norm, r)]))
}

/// 関数の呼び出し（自明な値と整数の関数だけ計算する）
pub fn call(f: Func, args: Vec<Term>) -> Term {
    if let (Func::Erf | Func::Erfi | Func::Erfc, [z]) = (f, args.as_slice()) {
        if z.is_zero() {
            return if f == Func::Erfc { Term::one() } else { Term::zero() };
        }
    }
    if let Some(t) = call_rules(f, &args) {
        return t;
    }
    if let Some(t) = super::values::special(f, &args) {
        return t;
    }
    // 分数だけの max・min は、その 1 つ
    if let (Func::Max | Func::Min, Some(v)) = (f, args.iter().map(Term::as_rat).collect::<Option<Vec<_>>>()) {
        let best = if f == Func::Max { v.iter().max() } else { v.iter().min() };
        if let Some(q) = best {
            return Term::Num((*q).clone());
        }
    }
    // 平方根の入った数の max・min（min(√34, 1) = 1）も、大小が決まるので 1 つに
    if let (Func::Max | Func::Min, [first, rest @ ..]) = (f, args.as_slice()) {
        let want = if f == Func::Max { 1 } else { -1 };
        let best = rest.iter().try_fold(first, |best, t| {
            let gap = super::algebraic::of_term(&sub(t.clone(), best.clone()))?;
            Some(if gap.sign() == want { t } else { best })
        });
        if let Some(t) = best.filter(|_| args.iter().all(Term::is_number)) {
            return t.clone();
        }
    }
    if let Some(t) = super::identities::call_identity(f, &args) {
        return t;
    }
    // 複素数の数の引数（文書 8 の CF0）: 主値の対数・偏角・三角関数を「実部 + 虚部 i」に
    if let Some(t) = super::complex::call_value(f, &args) {
        return t;
    }
    Term::Fn(f, args)
}

fn int_arg(t: &Term) -> Option<Int> {
    t.as_rat().and_then(num::as_int)
}

/// 1 以上の奇数の整数（4096 以下）なら、その値（実数の n 乗根の n。#165）
pub fn odd_index(t: &Term) -> Option<i64> {
    let k = i64::try_from(int_arg(t)?).ok()?;
    (k >= 1 && k <= 4096 && k % 2 == 1).then_some(k)
}

/// 式が虚数単位 i を含むか
pub fn has_i(t: &Term) -> bool {
    match t {
        Term::Atom(Atom::I) => true,
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_i),
        Term::Pow(b, e) => has_i(b) || has_i(e),
    }
}

/// n 乗根 surd(x, n)・cbrt(x) の規則（計算エンジンの [`crate::functions::surd`] と同じ決まり）:
/// n が 1 以上の奇数で x が実数なら実数の根（負の数は −(−x)^(1/n)）、i を含む x・ほかの n は主値 x^(1/n)。
/// 文字を含む実数の x は surd(x, n) のまま
fn surd_rules(f: Func, a: &[Term]) -> Option<Term> {
    let (x, n) = match (f, a) {
        (Func::Cbrt, [x]) => (x.clone(), Term::int(3)),
        (Func::Surd, [x, n]) => (x.clone(), n.clone()),
        _ => return None,
    };
    let Some(k) = odd_index(&n) else {
        return Some(pow(x, div(Term::one(), n)));
    };
    let root = |b: Term| pow(b, Term::rat(1, k as u64));
    if has_i(&x) {
        return Some(root(x));
    }
    if !x.is_number() {
        return (f == Func::Cbrt).then(|| Term::Fn(Func::Surd, vec![x, Term::int(k)]));
    }
    if x.is_zero() || is_positive_number(&x) {
        return Some(root(x));
    }
    let m = neg(x.clone());
    if is_positive_number(&m) {
        return Some(neg(root(m)));
    }
    // 符号を数値で決める（0 に近くて決まらなければ、そのまま）
    let b = super::ball::value(&x, 128).ok()?;
    if !b.is_real() || b.contains_zero() {
        return (f == Func::Cbrt).then(|| Term::Fn(Func::Surd, vec![x, Term::int(k)]));
    }
    Some(if b.to_f64().0 < 0.0 { neg(root(m)) } else { root(x) })
}

fn call_rules(f: Func, a: &[Term]) -> Option<Term> {
    let one = |v: &[Term]| if v.len() == 1 { Some(v[0].clone()) } else { None };
    match f {
        Func::Sqrt => Some(pow(one(a)?, Term::rat(1, 2))),
        Func::Surd | Func::Cbrt => surd_rules(f, a),
        Func::Exp => Some(pow(Term::Atom(Atom::E), one(a)?)),
        Func::Sin | Func::Tan | Func::Sinh | Func::Tanh | Func::Asin | Func::Atan | Func::Asinh | Func::Atanh if a.len() == 1 && a[0].is_zero() => Some(Term::zero()),
        Func::Cos | Func::Cosh if a.len() == 1 && a[0].is_zero() => Some(Term::one()),
        // ヘヴィサイド関数・デルタ関数: 引数が符号の分かる数なら値（H(0) = 1/2。δ(0) は値が無いのでそのまま）
        Func::Heaviside | Func::Dirac => {
            let x = one(a)?;
            let sg = match x.as_rat() {
                Some(q) => num::sign(q),
                None if is_positive_number(&x) => 1,
                None if is_positive_number(&mul(vec![Term::int(-1), x.clone()])) => -1,
                None => return None,
            };
            match (f, sg) {
                (Func::Heaviside, 0) => Some(Term::rat(1, 2)),
                (Func::Heaviside, s) => Some(Term::int((s > 0) as i64)),
                (_, 0) => None,
                _ => Some(Term::zero()),
            }
        }
        Func::Ln => ln_rules(&one(a)?),
        Func::Log10 => {
            let x = one(a)?;
            let q = x.as_rat()?;
            // 10^k なら k
            let mut k: i64 = 0;
            let mut r = q.clone();
            let ten = Rat::from(Int::from(10));
            if num::sign(&r) <= 0 {
                return None;
            }
            while r >= ten && k < 400 {
                r /= &ten;
                k += 1;
            }
            while r < Rat::ONE && k > -400 {
                r *= &ten;
                k -= 1;
            }
            (r == Rat::ONE).then(|| Term::int(k))
        }
        Func::Abs => {
            let x = one(a)?;
            if let Some(q) = x.as_rat() {
                return Some(Term::Num(q.clone().abs()));
            }
            if is_positive_number(&x) {
                return Some(x);
            }
            if is_positive_number(&neg(x.clone())) {
                return Some(neg(x));
            }
            let (re, im) = re_im(&x)?;
            if im.is_zero() {
                return None;
            }
            // |bi| = |b|（√(4π²) にしない）
            if re.is_zero() {
                let size = call(Func::Abs, vec![im.clone()]);
                if !matches!(size, Term::Fn(Func::Abs, _)) {
                    return Some(size);
                }
            }
            Some(pow(add(vec![mul(vec![re.clone(), re]), mul(vec![im.clone(), im])]), Term::rat(1, 2)))
        }
        Func::Gamma => {
            let n = int_arg(&one(a)?)?;
            if n < Int::ONE || n > Int::from(100_000) {
                return None;
            }
            let k = u64::try_from(&(n - Int::ONE)).ok()?;
            let budget = Budget::new(1_000_000);
            num::factorial(k, &budget).ok().map(|v| Term::Num(Rat::from(v)))
        }
        Func::NCr if a.len() == 2 => {
            let (n, k) = (int_arg(&a[0])?, int_arg(&a[1])?);
            let budget = Budget::new(1_000_000);
            num::binomial(&n, &k, &budget).ok().map(|v| Term::Num(Rat::from(v)))
        }
        // 順列の数 n(n−1)⋯(n−k+1) と、上昇階乗 a(a+1)⋯(a+k−1)（k は 0 からの整数）
        Func::NPr | Func::Pochhammer if a.len() == 2 => {
            let k = int_arg(&a[1]).and_then(|k| u32::try_from(&k).ok()).filter(|k| *k <= 2000)?;
            let from = if f == Func::NPr {
                let n = int_arg(&a[0]).filter(|n| *n >= Int::ZERO)?;
                Rat::from(n - Int::from(k) + Int::ONE)
            } else {
                a[0].as_rat()?.clone()
            };
            // 順列は、k > n なら 0 を通る
            Some(Term::Num((0..k).fold(Rat::ONE, |p, j| p * (from.clone() + Rat::from(Int::from(j))))))
        }
        Func::Gcd if a.len() == 2 => Some(Term::Num(Rat::from(num::gcd(&int_arg(&a[0])?, &int_arg(&a[1])?)))),
        Func::Lcm if a.len() == 2 => Some(Term::Num(Rat::from(num::lcm(&int_arg(&a[0])?, &int_arg(&a[1])?)))),
        // 整数の関数（文書 8 の DM0）。引数が整数でなければ計算しない（今の道は NaN）
        Func::Totient => {
            let n = int_arg(&one(a)?)?;
            if n < Int::ONE {
                return None;
            }
            let budget = Budget::new(200_000);
            num::totient(&n, &budget).ok().map(|v| Term::Num(Rat::from(v)))
        }
        Func::ModInv if a.len() == 2 => {
            let (x, m) = (int_arg(&a[0])?, int_arg(&a[1])?);
            if m.is_zero() {
                return None;
            }
            num::mod_inverse(&x, &m.abs()).map(|v| Term::Num(Rat::from(v)))
        }
        Func::Stirling2 | Func::Stirling1 if a.len() == 2 => {
            let (n, k) = (int_arg(&a[0])?, int_arg(&a[1])?);
            if n < Int::ZERO || k < Int::ZERO || n > Int::from(2000) {
                return None;
            }
            let (n, k) = (u64::try_from(&n).ok()?, u64::try_from(&k).ok()?);
            let budget = Budget::new(1_000_000);
            let of = if f == Func::Stirling2 { num::stirling2 } else { num::stirling1 };
            of(n, k, &budget).ok().map(|v| Term::Num(Rat::from(v)))
        }
        Func::Moebius | Func::Mangoldt | Func::PrimeOmega | Func::PrimeBigOmega => {
            let n = int_arg(&one(a)?)?;
            if n < Int::ONE {
                return None;
            }
            let (factors, None) = num::factor_int(&n, &Budget::new(200_000)).ok()? else { return None };
            Some(match f {
                Func::Moebius if factors.iter().any(|(_, e)| *e > 1) => Term::int(0),
                Func::Moebius => Term::int(if factors.len() % 2 == 0 { 1 } else { -1 }),
                Func::Mangoldt => match factors.as_slice() {
                    [(p, _)] => call(Func::Ln, vec![Term::Num(Rat::from(p.clone()))]),
                    _ => Term::int(0),
                },
                Func::PrimeOmega => Term::int(factors.len() as i64),
                _ => Term::int(factors.iter().map(|(_, e)| i64::from(*e)).sum()),
            })
        }
        // σ_k(n)（k は整数。σ_{−k}(n) = σ_k(n)/n^k）
        Func::DivisorSigma if a.len() == 2 => {
            let (k, n) = (i64::try_from(&int_arg(&a[0])?).ok().filter(|k| k.abs() <= 1000)?, int_arg(&a[1])?);
            if n < Int::ONE {
                return None;
            }
            let (factors, None) = num::factor_int(&n, &Budget::new(200_000)).ok()? else { return None };
            let size = k.unsigned_abs() as usize;
            let mut total = Int::ONE;
            for (p, e) in factors {
                let q = p.pow(size);
                total *= (0..e).fold(Int::ONE, |s, _| s * &q + Int::ONE);
            }
            let whole = Rat::from(total);
            Some(Term::Num(if k < 0 { whole / Rat::from(n.pow(size)) } else { whole }))
        }
        Func::Cantor => {
            let x = a.first()?.as_rat()?;
            let r = match a.get(1) {
                Some(r) => r.as_rat()?.clone(),
                None => Rat::from(Int::ONE) / Rat::from(Int::from(3)),
            };
            crate::selfsimilar::System::cantor(r).ok()?.cdf(x).map(Term::Num)
        }
        Func::PrimePi => {
            let x = one(a)?;
            let x = i64::try_from(&x.as_rat()?.floor()).ok()?;
            let v = crate::arith::prime_count(x as f64);
            v.is_finite().then(|| Term::int(v as i64))
        }
        Func::LegendreSymbol | Func::JacobiSymbol if a.len() == 2 => {
            let (x, n) = (i64::try_from(&int_arg(&a[0])?).ok()?, i64::try_from(&int_arg(&a[1])?).ok()?);
            let v = if f == Func::LegendreSymbol { crate::arith::legendre(x, n) } else { crate::arith::jacobi(x, n) };
            v.map(|v| Term::int(i64::from(v)))
        }
        Func::IsPrime => {
            let n = int_arg(&one(a)?)?;
            num::is_prime_certain(&n).map(|p| Term::int(p as i64))
        }
        // 値としての ∧・∨・⊕・¬（文書 32 の BA1）: 0・1 の数だけ
        f if crate::value_logic::is_op(f) => {
            let bits: Option<Vec<bool>> = a.iter().map(|t| t.as_rat().and_then(|q| if q.is_zero() { Some(false) } else { (*q == Rat::ONE).then_some(true) })).collect();
            crate::value_logic::apply(f, &bits?).map(|v| Term::int(v as i64))
        }
        Func::CondInt => {
            let x: Vec<f64> = a.iter().map(|t| t.as_rat().map(|q| q.to_f64().value())).collect::<Option<_>>()?;
            let v = crate::implicit_maps::whole::value(&x);
            v.is_finite().then(|| Term::int(v as i64))
        }
        Func::Perm => {
            let args: Option<Vec<f64>> = a.iter().map(|t| int_arg(t).and_then(|k| i64::try_from(&k).ok()).map(|k| k as f64)).collect();
            crate::permutation::value(&args?).map(|v| Term::int(v as i64))
        }
        Func::Mod if a.len() == 2 => {
            // mod(a, b) = a − b⌊a/b⌋（今の道と同じ: 結果は b と同じ符号）
            let (x, y) = (a[0].as_rat()?, a[1].as_rat()?);
            if y.is_zero() {
                return None;
            }
            let fl = (x.clone() / y).floor();
            Some(Term::Num(x.clone() - y.clone() * Rat::from(fl)))
        }
        _ => None,
    }
}

/// $\ln$ の規則（正の有理数は素数の対数の和、負の数は $\ln|x| + i\pi$、$\ln e^x = x$（$x$ は実数））
fn ln_rules(x: &Term) -> Option<Term> {
    match x {
        Term::Num(q) => {
            if q.is_zero() {
                return None;
            }
            if num::sign(q) < 0 {
                return Some(add(vec![ln_rules(&Term::Num(q.clone().abs())).unwrap_or_else(|| Term::Fn(Func::Ln, vec![Term::Num(q.clone().abs())])), mul(vec![Term::Atom(Atom::Pi), Term::Atom(Atom::I)])]));
            }
            if *q == Rat::ONE {
                return Some(Term::zero());
            }
            let budget = Budget::new(20_000);
            let (pn, rn) = num::factor_int(&Int::from(q.numerator().clone()), &budget).ok()?;
            let (pd, rd) = num::factor_int(&Int::from(q.denominator().clone()), &budget).ok()?;
            if rn.is_some() || rd.is_some() {
                return None;
            }
            if pn.len() + pd.len() == 1 && pn.iter().chain(pd.iter()).all(|(_, e)| *e == 1) && pd.is_empty() {
                return None; // 素数そのもの: ln p のまま
            }
            let mut out = Vec::new();
            for (p, e) in pn {
                out.push(mul(vec![Term::int(e as i64), Term::Fn(Func::Ln, vec![Term::Num(Rat::from(p))])]));
            }
            for (p, e) in pd {
                out.push(mul(vec![Term::int(-(e as i64)), Term::Fn(Func::Ln, vec![Term::Num(Rat::from(p))])]));
            }
            Some(add(out))
        }
        Term::Atom(Atom::E) => Some(Term::one()),
        Term::Atom(Atom::I) => Some(mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi), Term::Atom(Atom::I)])),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) && is_real_number(e) => Some((**e).clone()),
        Term::Pow(b, e) if is_positive_number(b) && e.as_rat().is_some() => {
            let inner = call(Func::Ln, vec![(**b).clone()]);
            Some(mul(vec![(**e).clone(), inner]))
        }
        Term::Mul(v) if v.iter().all(is_positive_number) => Some(add(v.iter().map(|t| call(Func::Ln, vec![t.clone()])).collect())),
        _ => None,
    }
}
