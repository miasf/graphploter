//! 整数の条件で書いた、大きい範囲の個数 $\#\{k\in\mathbb N\mid k\le10^8,\ 2\mid k\}=5\cdot10^7$ を、並べずに。
//!
//! 条件が、番号 $k$ の端（$a\le k\le b$）と、余り・最大公約数の条件（$m\mid k$・$k^2\equiv1\pmod8$・$\gcd(k,10)=1$ の「かつ・または・でない」）だけなら、
//! 成り立つかどうかは周期 $P$（法の最小公倍数）でくり返す。1 周期と、余った分だけを数えて、個数を式で出す:
//! $$\Bigl\lfloor\frac{b-a+1}P\Bigr\rfloor\cdot\#\{\text{1 周期の中}\}+\#\{\text{余った分}\}$$
//! 範囲の狭い集合は、今までの道（要素を並べる）が答える。
//!
//! 上の行 $N=10^8$ で値を決めた文字は、この段の集合と、割り切る番号の和 $\sum_{d\mid N}d$ の行では、値にしてから読む
//! （決めていない文字と読むと、「どの N でも」の文になって、偽と答える）

use super::{Read, Sheet};
use crate::eval::Params;
use crate::expand::plain_conditions::At;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE, Tok};
use crate::views::set_of_sets::{braced, matching};

/// これより狭い範囲は、今までの道で
const FEW: i128 = 4096;
/// 1 周期の長さの上限（数える手間の守り）
const LONG: i128 = 2_000_000;

/// 個数の書き方の頭
const HEADS: [&str; 4] = ["abs(", "{count}", "{card}", "{omicron}"];

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let counted = line.contains('⦃') && line.contains('∣') && HEADS.iter().any(|h| line.contains(h));
    let divided = ["@sumset(", "@prodset("].iter().any(|h| line.contains(h)) && line.contains('∣');
    if !counted && !divided {
        return Ok(None);
    }
    let (valued, names) = with_values(line, sheet).unwrap_or_else(|| (line.to_string(), Vec::new()));
    let sized = if counted { sizes(&valued, sheet.params) } else { None };
    let out = match &sized {
        Some((text, used)) => {
            crate::derivatives::remember(used.clone());
            notes.push("1 周期の中の個数を数えて、周期の数を掛けました".into());
            text.clone()
        }
        None if divided && !names.is_empty() => valued,
        None => return Ok(None),
    };
    crate::derivatives::remember(names);
    Ok(Some(out))
}

/// 一覧の行 `N=2^(31)` で値を決めた 1 字の文字を、値にした文と、その名前
fn with_values(line: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let s = Scan::new(line)?;
    let (mut out, mut from, mut names) = (String::new(), 0, Vec::new());
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if v.chars().count() != 1 || sheet.params.contains_key(v) || line.contains(&format!("({v};")) || line.contains(&format!("({v},")) || line.contains(&format!("⦃{v}∣")) {
            continue;
        }
        let Some(value) = number_row(v, sheet) else { continue };
        out += &s.chars(from, s.start(k));
        out += &format!("({value})");
        from = s.start(k) + 1;
        if !names.contains(v) {
            names.push(v.clone());
        }
    }
    (!names.is_empty()).then(|| (out + &s.chars(from, line.chars().count()), names))
}

/// 名前 `v` を数に決める行 $v=10^8$ が 1 つだけあれば、その右辺
fn number_row(v: &str, sheet: &Sheet) -> Option<String> {
    let mut found = sheet.others.iter().filter_map(|l| l.trim().strip_prefix(v)?.trim_start().strip_prefix('='));
    let right = found.next()?.trim();
    if found.next().is_some() || right.contains(['=', '∣', '@', ';', ',']) || !Scan::new(right)?.names().is_empty() {
        return None;
    }
    let e = crate::parser::parse_with(right, &[]).ok()?;
    crate::judge::rational(&e).map(|_| right.to_string())
}

/// 個数を数にした文と、使ったスライダー。1 つも数えられなければ None
fn sizes(line: &str, params: &Params) -> Option<(String, Vec<String>)> {
    let (mut out, mut rest, mut used, mut any) = (String::new(), line, Vec::new(), false);
    while let Some((at, head)) = HEADS.iter().filter_map(|h| rest.find(h).map(|k| (k, *h))).min() {
        let open = at + head.trim_end_matches('(').len();
        let body = rest[open..].trim_start();
        let start = rest.len() - body.len();
        let end = if body.starts_with(['(', '⦃']) { matching(body)? } else { return any.then(|| (out + rest, used)) };
        let close = start + end + body[end..].chars().next()?.len_utf8();
        let inside = &rest[start..close];
        let set = if inside.starts_with('(') { inside[1..inside.len() - 1].trim() } else { inside };
        out += &rest[..at];
        match braced(set).and_then(|_| count(set, params, &mut used)) {
            Some(n) => {
                out += &format!("({n})");
                any = true;
            }
            None => out += &rest[at..close],
        }
        rest = &rest[close..];
    }
    any.then(|| (out + rest, used))
}

struct Counter<'a> {
    k: &'a str,
    params: &'a Params,
    period: i128,
}

fn lcm(a: i128, b: i128) -> Option<i128> {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    (a / x).checked_mul(b)
}

impl Counter<'_> {
    fn constant(&self, e: &Expr) -> Option<i128> {
        if e.uses_var(self.k) {
            return None;
        }
        At { vars: &[], values: &[], params: self.params }.value(e)
    }

    /// k の整数係数の多項式か
    fn polynomial(&self, e: &Expr) -> bool {
        match e {
            Expr::Var(v) if v == self.k => true,
            Expr::Neg(a) => self.polynomial(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => self.polynomial(a) && self.polynomial(b),
            Expr::Bin(BinOp::Pow, a, n) => matches!(**n, Expr::Num(n) if n.fract() == 0.0 && (1.0..=8.0).contains(&n)) && self.polynomial(a),
            e => self.constant(e).is_some(),
        }
    }

    /// 値が周期的な式か（周期を `period` に入れる）
    fn periodic(&mut self, e: &Expr) -> Option<()> {
        if self.constant(e).is_some() {
            return Some(());
        }
        match e {
            Expr::Neg(a) => self.periodic(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => {
                self.periodic(a)?;
                self.periodic(b)
            }
            Expr::Call(f @ (Func::Mod | Func::Gcd), v) => {
                let [a, b] = v.as_slice() else { return None };
                let (p, n) = if *f == Func::Gcd && self.constant(a).is_some() { (b, a) } else { (a, b) };
                let n = self.constant(n).filter(|n| *n > 0)?;
                if !self.polynomial(p) {
                    return None;
                }
                self.period = lcm(self.period, n).filter(|p| *p <= LONG)?;
                Some(())
            }
            _ => None,
        }
    }

    fn condition(&mut self, f: &Formula) -> Option<()> {
        match f {
            Formula::True | Formula::False => Some(()),
            Formula::Chain(c) => c.exprs.iter().try_for_each(|e| self.periodic(e)),
            Formula::Ne(a, b) => {
                self.periodic(a)?;
                self.periodic(b)
            }
            Formula::Not(a) => self.condition(a),
            Formula::And(v) | Formula::Or(v) => v.iter().try_for_each(|g| self.condition(g)),
            _ => None,
        }
    }

    /// `l rel r` が k の端なら、[下の端, 上の端] を狭める
    fn bound(&self, l: &Expr, rel: Rel, r: &Expr, ends: &mut [Option<i128>; 2]) -> Option<()> {
        let own = |e: &Expr| matches!(e, Expr::Var(v) if v == self.k);
        let (rel, c) = if own(l) {
            (rel, self.constant(r)?)
        } else if own(r) {
            (match rel { Rel::Lt => Rel::Gt, Rel::Le => Rel::Ge, Rel::Gt => Rel::Lt, Rel::Ge => Rel::Le, Rel::Eq => Rel::Eq }, self.constant(l)?)
        } else {
            return None;
        };
        let mut low = |c: i128| ends[0] = Some(ends[0].map_or(c, |e| e.max(c)));
        match rel {
            Rel::Gt => low(c + 1),
            Rel::Ge => low(c),
            Rel::Eq => return None,
            Rel::Lt | Rel::Le => {
                let c = if rel == Rel::Lt { c - 1 } else { c };
                ends[1] = Some(ends[1].map_or(c, |e| e.min(c)));
            }
        }
        Some(())
    }
}

fn flat<'f>(f: &'f Formula, out: &mut Vec<&'f Formula>) {
    match f {
        Formula::And(v) => v.iter().for_each(|g| flat(g, out)),
        f => out.push(f),
    }
}

/// 集合の文の、要素の個数（`used` に使ったスライダーを足す）
fn count(set: &str, params: &Params, used: &mut Vec<String>) -> Option<i128> {
    let SetE::Builder { point: Expr::Var(k), cond } = crate::parser::parse_set(set, &[]).ok()? else { return None };
    // 番号と同じ名前のスライダーは、集合の中では別の文字
    let mut params = params.clone();
    params.remove(&k);
    let mut c = Counter { k: &k, params: &params, period: 1 };
    let mut parts = Vec::new();
    flat(&cond, &mut parts);
    let (mut ends, mut whole, mut rest) = ([None, None], false, Vec::new());
    for f in parts {
        match f {
            Formula::In(Expr::Var(v), SetE::Numbers(s @ ('ℕ' | 'ℤ'))) if *v == k => {
                whole = true;
                if *s == 'ℕ' {
                    ends[0] = Some(ends[0].map_or(1, |e: i128| e.max(1)));
                }
            }
            // a ≤ k ≤ b は 2 つの端。端でない比べは、周期の条件として
            Formula::Chain(Chain { exprs, rels, .. }) if exprs.iter().any(|e| matches!(e, Expr::Var(v) if *v == k)) => {
                for (j, r) in rels.iter().enumerate() {
                    c.bound(&exprs[j], *r, &exprs[j + 1], &mut ends)?;
                }
            }
            f => {
                c.condition(f)?;
                rest.push(f);
            }
        }
    }
    let ([Some(lo), Some(hi)], true) = (ends, whole) else { return None };
    let size = hi.checked_sub(lo)?.checked_add(1)?;
    if size <= FEW || hi.abs().max(lo.abs()) > 1 << 52 {
        return None;
    }
    let p = c.period;
    let vars = [k.clone()];
    let fits = |x: i128| rest.iter().try_fold(true, |t, f| Some(At { vars: &vars, values: &[x.rem_euclid(p) as f64], params: &params }.holds(f)? && t));
    let tally = |from: i128, n: i128| (0..n).try_fold(0i128, |s, j| Some(s + i128::from(fits(from + j)?)));
    let (periods, extra) = (size / p, size % p);
    let found = if periods > 0 { periods * tally(lo, p)? } else { 0 } + tally(lo + periods * p, extra)?;
    let mut names = Vec::new();
    cond.collect_vars(&mut names);
    used.extend(names.into_iter().filter(|n| params.contains_key(n)));
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(set: &str) -> Option<i128> {
        count(set, &[("N".to_string(), num_complex::Complex64::new(1e8, 0.0))].into(), &mut Vec::new())
    }

    /// 1 つずつ数えた個数と同じ。端の開閉・負の番号・「または」も
    #[test]
    fn counts_by_periods() {
        assert_eq!(of("⦃k∣(k∈ℕ)∧(1<=k<=N, 2∣k)⦄"), Some(50_000_000));
        assert_eq!(of("⦃k∣(k∈ℤ)∧(0<=k<1000000,mod((k)-(1),3)=0)⦄"), Some((0..1_000_000).filter(|k| k % 3 == 1).count() as i128));
        assert_eq!(of("⦃k∣(k∈ℕ)∧(k<=10^(5), 3∣k∨5∣k)⦄"), Some((1..=100_000).filter(|k| k % 3 == 0 || k % 5 == 0).count() as i128));
        assert_eq!(of("⦃n∣(n∈ℕ)∧(n<=9999, gcd(n,10)=1)⦄"), Some((1..=9999).filter(|n| n % 2 != 0 && n % 5 != 0).count() as i128));
        assert_eq!(of("⦃k∣(k∈ℤ)∧(-7000<k<=7000, mod(k^(2)+1,5)=0)⦄"), Some((-6999i64..=7000).filter(|k| (k * k + 1) % 5 == 0).count() as i128));
    }

    /// 上の端の無い集合・平方数・狭い範囲は、受けない
    #[test]
    fn other_sets_are_left_alone() {
        assert_eq!(of("⦃k∣(k∈ℕ)∧(2∣k)⦄"), None);
        assert_eq!(of("⦃k∣(k∈ℕ)∧(k^(2)<=10^(9))⦄"), None);
        assert_eq!(of("⦃k∣(k∈ℕ)∧(k<=100, 2∣k)⦄"), None);
        assert_eq!(of("⦃k∣k<=10^(6), 0<=k⦄"), None);
    }
}
