//! 決まった代数の関係と微分の決まりを持つ関数の等式（ヤコビの楕円関数 [`super::jacobi_laws`]・ワイエルシュトラスの $\wp$ [`super::wp_laws`]）。
//!
//! 関数を文字 $s=\operatorname{sn}u$・$P=\wp(z)$ に置き、関係（$c^2=1-s^2$・$Q^2=4P^3-g_2P-g_3$）を使って、多項式の比の標準の形にする。
//! 標準の形が 0 なら恒等式、0 でなければ恒等式でない（関係は、関数の間の関係の全部なので、どちらもちょうど決まる）。
//! 微分 $\frac d{du}$ は文字ごとの決まりから、$\lim_{z\to0}$ はべき級数の初めの項から計算する

use super::chance::poly::{Frac, Key, Poly};
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 虚数単位の文字
pub(super) const I: &str = "#i";

pub(super) fn num(n: i64) -> Frac {
    Frac::of(Poly::num(Rat::from(n)))
}

pub(super) fn var(n: &str) -> Frac {
    Frac::of(Poly::var(n))
}

/// 単項式の書き直し $m\to p$
pub(super) type Rule = (Key, Poly);

/// 書き直せなくなるまで。終わる並べ方の決まりだけを渡す
pub(super) fn reduced(p: &Poly, rules: &[Rule]) -> Option<Poly> {
    let mut p = p.clone();
    for _ in 0..400 {
        let hit = p.0.iter().find_map(|(k, c)| rules.iter().find(|(m, _)| m.iter().all(|(n, e)| k.get(n).is_some_and(|f| f >= e))).map(|r| (k.clone(), c.clone(), r)));
        let Some((_, _, (m, by))) = hit else { return Some(p) };
        // 同じ決まりの当たる項を、まとめて
        let (mut rest, mut moved) = (Poly::num(Rat::ZERO), Poly::num(Rat::ZERO));
        for (k, c) in p.0 {
            if m.iter().all(|(n, e)| k.get(n).is_some_and(|f| f >= e)) {
                let mut k = k;
                for (n, e) in m {
                    let f = k.get_mut(n)?;
                    *f -= e;
                    if *f == 0 {
                        k.remove(n);
                    }
                }
                let v = moved.0.entry(k).or_insert(Rat::ZERO);
                *v = v.clone() + c;
            } else {
                rest.0.insert(k, c);
            }
        }
        p = rest.add(&moved.mul(by)?);
    }
    None
}

/// 関数の文字と、その決まり
pub(super) trait Laws {
    fn rules(&self) -> Vec<Rule>;
    /// 名前（関数を置いた文字か、ふつうの文字）の値
    fn leaf(&self, name: &str, primes: u8) -> Option<Frac>;
    /// 文字 `of` を `by` で微分したもの（`by` に依らなければ 0）
    fn slope(&self, of: &str, by: &str) -> Option<Frac>;
    /// 文字 `of` の、`by` $\to0$ でのべき級数の初めの項（`#r` は、切り捨てた高い次数の分）。`by` に依らなければ None
    fn series(&self, of: &str, by: &str) -> Option<Frac>;
    /// 根号 $\sqrt{1-k^2}$ の値
    fn root(&self, of: &Frac) -> Option<Frac>;
}

/// 決まりで整えた比
pub(super) fn neat(f: &Frac, rules: &[Rule]) -> Option<Frac> {
    let (top, low) = (reduced(&f.0, rules)?, reduced(&f.1, rules)?);
    (!low.is_zero()).then(|| if top.is_zero() { Frac::of(top) } else { Frac(top, low) })
}

/// 文字に比を入れる（入れない文字は None）
pub(super) fn filled(f: &Frac, by: &dyn Fn(&str) -> Option<Frac>) -> Option<Frac> {
    let one = |p: &Poly| -> Option<Frac> {
        let mut out = num(0);
        for (k, c) in &p.0 {
            let mut t = Frac::of(Poly::num(c.clone()));
            for (n, e) in k {
                t = t.mul(&by(n).unwrap_or_else(|| var(n)).pow(*e)?)?;
            }
            out = out.add(&t)?;
        }
        Some(out)
    };
    one(&f.0)?.div(&one(&f.1)?)
}

/// 比の微分
pub(super) fn slope(f: &Frac, by: &str, laws: &dyn Laws) -> Option<Frac> {
    let one = |p: &Poly| -> Option<Frac> {
        let mut out = num(0);
        for n in p.letters() {
            let d = laws.slope(&n, by)?;
            if d.0.is_zero() {
                continue;
            }
            // ∂p/∂n
            let mut part = Poly::num(Rat::ZERO);
            for (k, c) in &p.0 {
                let Some(e) = k.get(&n).copied() else { continue };
                let mut k = k.clone();
                if e == 1 {
                    k.remove(&n);
                } else {
                    k.insert(n.clone(), e - 1);
                }
                part = part.add(&Poly([(k, c.clone() * Rat::from(e))].into_iter().collect()));
            }
            out = out.add(&Frac::of(part).mul(&d)?)?;
        }
        Some(out)
    };
    let (a, b) = (Frac::of(f.0.clone()), Frac::of(f.1.clone()));
    if f.1.letters().is_empty() {
        return one(&f.0)?.div(&b);
    }
    one(&f.0)?.mul(&b)?.sub(&a.mul(&one(&f.1)?)?)?.div(&b.mul(&b)?)
}

/// $\lim_{v\to0}$。級数の切り捨てた所が効くか、値が無ければ None
fn limit(f: &Frac, by: &str, laws: &dyn Laws, rules: &[Rule]) -> Option<Frac> {
    let put = |p: &Poly| -> Option<Frac> {
        let mut out = num(0);
        for (k, c) in &p.0 {
            let mut t = Frac::of(Poly::num(c.clone()));
            for (n, e) in k {
                let v = laws.series(n, by).unwrap_or_else(|| var(n));
                t = t.mul(&v.pow(*e)?)?;
            }
            out = out.add(&t)?;
        }
        Some(out)
    };
    let f = neat(&put(&f.0)?.div(&put(&f.1)?)?, rules)?;
    // いちばん低い次数の係数
    let lowest = |p: &Poly| -> Option<(u32, Poly)> {
        let at = p.0.keys().map(|k| k.get(by).copied().unwrap_or(0)).min()?;
        let lead = p.0.iter().filter(|(k, _)| k.get(by).copied().unwrap_or(0) == at).map(|(k, c)| { let mut k = k.clone(); k.remove(by); (k, c.clone()) }).collect();
        Some((at, Poly(lead)))
    };
    if f.0.is_zero() {
        return Some(f);
    }
    let ((a, top), (b, low)) = (lowest(&f.0)?, lowest(&f.1)?);
    if a < b || [&top, &low].iter().any(|p| p.letters().iter().any(|n| n.starts_with("#r"))) {
        return None;
    }
    if a > b { Some(num(0)) } else { Some(Frac(top, low)) }
}

/// 式の値
pub(super) fn eval(e: &Expr, laws: &dyn Laws, rules: &[Rule]) -> Option<Frac> {
    let go = |e: &Expr| eval(e, laws, rules);
    let out = match e {
        Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
        Expr::Const(Constant::I) => var(I),
        Expr::Const(Constant::Pi) => var("pi"),
        Expr::Var(n) => laws.leaf(n, 0)?,
        Expr::Prime { name, order } => laws.leaf(name, *order)?,
        Expr::Neg(a) => go(a)?.neg(),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add => go(a)?.add(&go(b)?)?,
            BinOp::Sub => go(a)?.sub(&go(b)?)?,
            BinOp::Mul => go(a)?.mul(&go(b)?)?,
            BinOp::Div => go(a)?.div(&go(b)?)?,
            BinOp::Pow => {
                let n = go(b)?;
                let n = n.letters().is_empty().then(|| n.eval(&|_| None)).flatten()?;
                if n == Rat::from_parts(1.into(), 2u8.into()) {
                    return laws.root(&go(a)?);
                }
                let n: i64 = as_int(&n)?.try_into().ok()?;
                let p = go(a)?.pow(u32::try_from(n.unsigned_abs()).ok().filter(|n| *n <= 12)?)?;
                if n < 0 { num(1).div(&p)? } else { p }
            }
        },
        Expr::Call(Func::Sqrt, a) => laws.root(&go(a.first()?)?)?,
        Expr::Binder { op, var: v, args, body } if op == "diff" => {
            let order = match args.as_slice() {
                [] => 1,
                [Expr::Num(k)] if (1.0..=6.0).contains(k) => *k as usize,
                _ => return None,
            };
            let mut f = go(body)?;
            for _ in 0..order {
                f = neat(&slope(&f, v, laws)?, rules)?;
            }
            f
        }
        Expr::Binder { op, var: v, args, body } if op == "lim" && matches!(args.as_slice(), [Expr::Num(z)] if *z == 0.0) => limit(&go(body)?, v, laws, rules)?,
        _ => return None,
    };
    neat(&out, rules)
}

/// 掛ける項の組の上限（1 秒ほど）
const WORK: u64 = 400_000;

/// [`holds`] の仕事を区切ったもの。使い切れば、その旨の文
pub(super) fn settled(row: &str, laws: &dyn Laws) -> Result<Option<bool>, String> {
    match super::chance::poly::within(WORK, || holds(row, laws)) {
        (true, None) => Err("計算が大きすぎます（引数の足し算の項か、倍数を小さくしてください）".into()),
        (_, v) => Ok(v),
    }
}

/// 等式の鎖 $a=b=\cdots$ の、左右が恒等的に同じか
fn holds(row: &str, laws: &dyn Laws) -> Option<bool> {
    let rules = laws.rules();
    let sides = crate::views::set_of_sets::split(row, |c| c == '=');
    if sides.len() < 2 {
        return None;
    }
    let sides = sides.iter().map(|t| eval(&crate::parser::parse(t.trim()).ok()?, laws, &rules)).collect::<Option<Vec<_>>>()?;
    let mut all = true;
    for w in sides.windows(2) {
        all &= neat(&w[0].sub(&w[1])?, &rules)?.0.is_zero();
    }
    Some(all)
}

/// 引数の式 $2u-\frac v2+iK'$ の、項ごとの文字・虚数単位が付くか・係数
pub(super) fn linear(e: &Expr, letters: &dyn Fn(&str, u8) -> bool) -> Option<Vec<(String, bool, Rat)>> {
    struct Plain<'a>(&'a dyn Fn(&str, u8) -> bool);
    impl Laws for Plain<'_> {
        fn rules(&self) -> Vec<Rule> {
            vec![imaginary()]
        }
        fn leaf(&self, name: &str, primes: u8) -> Option<Frac> {
            (self.0)(name, primes).then(|| var(&format!("{name}{}", "'".repeat(primes.into()))))
        }
        fn slope(&self, _: &str, _: &str) -> Option<Frac> {
            None
        }
        fn series(&self, _: &str, _: &str) -> Option<Frac> {
            None
        }
        fn root(&self, _: &Frac) -> Option<Frac> {
            None
        }
    }
    let laws = Plain(letters);
    let f = eval(e, &laws, &laws.rules())?;
    let d = f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten()?;
    f.0 .0
        .iter()
        .map(|(k, c)| {
            let mut names = k.iter().filter(|(n, _)| *n != I);
            let (n, e) = names.next()?;
            (names.next().is_none() && *e == 1).then(|| (n.clone(), k.contains_key(I), c.clone() / d.clone()))
        })
        .collect()
}

/// $i^2=-1$
pub(super) fn imaginary() -> Rule {
    (Key::from([(I.to_string(), 2)]), Poly::num(-Rat::ONE))
}

/// 1 文字か、ギリシャ文字 `{alpha}`・数と文字の積 `2u` の、括弧の無い引数。引数と残り
pub(super) fn bare_argument(t: &str) -> Option<(String, &str)> {
    let t = t.trim_start();
    let digits = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    let (n, rest) = t.split_at(digits);
    let word = if let Some(r) = rest.strip_prefix('{') {
        r.find('}').map(|e| e + 2).filter(|e| rest[1..e - 1].chars().all(|c| c.is_ascii_alphabetic()))
    } else {
        rest.chars().next().filter(char::is_ascii_alphabetic).map(|_| 1)
    };
    // jacobiCN のような関数の名前・u(…) は、引数でない
    let next = word.and_then(|w| rest[w..].chars().next());
    let word = word.filter(|w| *w > 1 || !next.is_some_and(|c| c.is_ascii_alphanumeric() && rest.chars().take_while(char::is_ascii_alphabetic).count() > 2));
    match word {
        Some(w) => Some((format!("{n}{}", &rest[..w]), &rest[w..])),
        None if !n.is_empty() => Some((n.to_string(), rest)),
        None => None,
    }
}

/// 関数の後ろの、プライム・累乗・引数を読む。返すのは（プライムの数・累乗の文・括弧の中・残り）。引数が無ければ、括弧の中は None
pub(super) type After<'a> = (u8, String, Option<String>, &'a str);

pub(super) fn after(t: &str, bare: bool) -> Option<After<'_>> {
    let mut rest = t.trim_start();
    let mut primes = 0;
    let mut power = String::new();
    loop {
        if let Some(r) = rest.strip_prefix('\'') {
            primes += 1;
            rest = r;
        } else if let Some(r) = rest.strip_prefix('^') {
            let end = crate::views::set_of_sets::matching(r)?;
            let inner = r[1..end].trim();
            // ℘^((3))(z) は 3 階の導関数
            if let Some(k) = inner.strip_prefix('(').and_then(|k| k.strip_suffix(')')).and_then(|k| k.trim().parse::<u8>().ok()).filter(|_| power.is_empty() && primes == 0) {
                primes = k;
            } else if power.is_empty() {
                power = format!("^{}", &r[..=end]);
            } else {
                return None;
            }
            rest = &r[end + 1..];
        } else {
            break;
        }
        let gap = rest.trim_start();
        if gap.starts_with(['\'', '^', '(']) {
            rest = gap;
        }
    }
    let now = rest.trim_start();
    if now.starts_with('(') {
        let end = crate::views::set_of_sets::matching(now)?;
        return Some((primes, power, Some(now[1..end].to_string()), &now[end + 1..]));
    }
    if let Some((a, r)) = bare.then(|| bare_argument(now)).flatten() {
        return Some((primes, power, Some(a), r));
    }
    Some((primes, power, None, rest))
}
