//! 微分の作用素の行 $D=\frac d{dx}$ と、それを使う行。$(D^2-3D+2)y=0$・$D(x^3)$・$(xD)^2f$・$[D,x]=1$・$xD\ne Dx$。
//!
//! - 作用素は $\sum_ka_k(x)D^k$（係数は式）の形で計算する。積は $D\circ a=aD+a'$ を使うので、$xD$ と $Dx$ は別のもの
//! - 項の終わりが作用素の行（$Dx-xD=1$・$(D-1)(D-2)=\dots$）は**作用素どうし**の等式で、関数は掛ける作用素。項の終わりが関数の行
//!   （$Dx^3=3x^2$）は、作用素を掛けた値。どちらに読んだかを答えに書く
//! - 決めていない関数の文字 $y$・$u$ に掛けた等式は、微分方程式 $y''-3y'+2y=0$ に直して、今までの道に渡す
//! - $D$ を決めていない $(D^2-3D+2)y=0$ は、$D=\frac d{dx}$ と読んで、注に書く

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{answered, pieces, shown, words, Edit};
use crate::complex_rows::{self, Page, Told};
use crate::exact::assume::{Assumptions, Props};
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::{commands, diff, num, solve};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 階数・冪の限り
const ORDER: usize = 40;

/// 作用素 $\sum a_kD^k$（番号が階数）
type Oper = Vec<Term>;

/// 決めていない関数の文字を 1 次で含む式: 文字の無い部分と、文字ごとの作用素
#[derive(Clone, Debug, Default)]
struct Lin {
    known: Option<Term>,
    parts: BTreeMap<String, Oper>,
}

#[derive(Clone, Debug)]
enum Val {
    Op(Oper),
    Fun(Lin),
}

/// 作用素の行の名前と、作用素
struct Book<'a> {
    page: &'a Page<'a>,
    var: String,
    ops: Vec<(String, Oper)>,
    /// 使った名前
    used: std::cell::RefCell<Vec<String>>,
    /// 決めていない関数の文字も読むか
    open: bool,
    /// 決めていない定数の文字
    constants: std::cell::RefCell<Vec<String>>,
    /// 「どの関数でも」（∀f）の行か
    every: bool,
}

fn tidy(t: Term) -> Term {
    let t = commands::expand(&t);
    if vanish::vanishes(&t) { Term::zero() } else { t }
}

fn trim(mut a: Oper) -> Oper {
    while a.last().is_some_and(Term::is_zero) {
        a.pop();
    }
    a
}

fn derivative(t: &Term, var: &str, times: usize) -> Result<Term, String> {
    let mut t = t.clone();
    for _ in 0..times {
        t = tidy(diff::diff(&t, var).map_err(complex_rows::why)?);
    }
    Ok(t)
}

fn plus(a: &Oper, b: &Oper) -> Oper {
    let at = |v: &Oper, k: usize| v.get(k).cloned().unwrap_or_else(Term::zero);
    trim((0..a.len().max(b.len())).map(|k| tidy(add(vec![at(a, k), at(b, k)]))).collect())
}

fn minus(a: &Oper) -> Oper {
    a.iter().map(|t| neg(t.clone())).collect()
}

/// $A\circ B$（$aD^m\circ bD^n=a\sum_r\binom mr b^{(r)}D^{m-r+n}$）
fn compose(a: &Oper, b: &Oper, var: &str) -> Result<Oper, String> {
    if a.len() + b.len() > ORDER + 2 {
        return Err("作用素の階数が大きすぎます".into());
    }
    let mut out: Vec<Vec<Term>> = vec![Vec::new(); (a.len() + b.len()).max(1)];
    for (n, bn) in b.iter().enumerate().filter(|x| !x.1.is_zero()) {
        let mut slope = bn.clone();
        for r in 0..a.len() {
            for (m, am) in a.iter().enumerate().skip(r).filter(|x| !x.1.is_zero()) {
                let c = (0..r).fold(1i64, |c, j| c * (m - j) as i64 / (j + 1) as i64);
                out[m - r + n].push(mul(vec![Term::int(c), am.clone(), slope.clone()]));
            }
            slope = derivative(&slope, var, 1)?;
            if slope.is_zero() {
                break;
            }
        }
    }
    Ok(trim(out.into_iter().map(|v| tidy(add(v))).collect()))
}

impl Lin {
    fn of(t: Term) -> Lin {
        Lin { known: Some(t), parts: BTreeMap::new() }
    }

    fn value(&self) -> Term {
        self.known.clone().unwrap_or_else(Term::zero)
    }

    fn plus(&self, o: &Lin) -> Lin {
        let mut parts = self.parts.clone();
        for (n, op) in &o.parts {
            let sum = plus(parts.get(n).unwrap_or(&Vec::new()), op);
            parts.insert(n.clone(), sum);
        }
        parts.retain(|_, v| !v.is_empty());
        Lin { known: Some(tidy(add(vec![self.value(), o.value()]))), parts }
    }
}

impl Book<'_> {
    fn apply(&self, a: &Oper, f: &Lin) -> Result<Lin, String> {
        let known = f.value();
        let mut sum = Vec::new();
        let mut slope = known;
        for (k, c) in a.iter().enumerate() {
            if k > 0 {
                slope = derivative(&slope, &self.var, 1)?;
            }
            sum.push(mul(vec![c.clone(), slope.clone()]));
        }
        let mut parts = BTreeMap::new();
        for (n, op) in &f.parts {
            parts.insert(n.clone(), compose(a, op, &self.var)?);
        }
        parts.retain(|_, v: &mut Oper| !v.is_empty());
        Ok(Lin { known: Some(tidy(add(sum))), parts })
    }

    /// 関数を掛ける作用素
    fn times(&self, v: &Val) -> Result<Oper, String> {
        match v {
            Val::Op(o) => Ok(o.clone()),
            Val::Fun(f) if f.parts.is_empty() => Ok(trim(vec![f.value()])),
            Val::Fun(_) => Err("決めていない関数を掛ける作用素は、まだ計算できません".into()),
        }
    }

    fn sum(&self, a: Val, b: Val) -> Result<Val, String> {
        Ok(match (&a, &b) {
            (Val::Fun(f), Val::Fun(g)) => Val::Fun(f.plus(g)),
            _ => Val::Op(plus(&self.times(&a)?, &self.times(&b)?)),
        })
    }

    fn product(&self, a: &Val, b: &Val) -> Result<Val, String> {
        Ok(match (a, b) {
            (Val::Op(a), Val::Fun(f)) => Val::Fun(self.apply(a, f)?),
            (Val::Fun(f), Val::Fun(g)) if f.parts.is_empty() => Val::Fun(self.apply(&trim(vec![f.value()]), g)?),
            (Val::Fun(f), Val::Fun(g)) if g.parts.is_empty() => Val::Fun(self.apply(&trim(vec![g.value()]), f)?),
            (Val::Fun(_), Val::Fun(_)) => return Err("決めていない関数どうしの積は、作用素の行では読めません".into()),
            (a, b) => Val::Op(compose(&self.times(a)?, &self.times(b)?, &self.var)?),
        })
    }

    fn power(&self, a: &Val, k: usize) -> Result<Val, String> {
        match a {
            Val::Op(o) => {
                let mut out: Oper = vec![Term::one()];
                for _ in 0..k {
                    out = compose(&out, o, &self.var)?;
                }
                Ok(Val::Op(out))
            }
            Val::Fun(f) if f.parts.is_empty() => Ok(Val::Fun(Lin::of(tidy(pow(f.value(), Term::int(k as i64)))))),
            Val::Fun(_) => Err("決めていない関数の冪は、作用素の行では読めません".into()),
        }
    }

    fn named(&self, t: Option<&Tok>) -> Option<&Oper> {
        let Some(Tok::Var(v)) = t else { return None };
        self.ops.iter().find(|o| o.0 == *v).map(|o| &o.1)
    }

    /// 字句 k が、相手の無い微分 `@diff(x)`・`@diff(x,2)` なら、階数と終わり
    fn bare(&self, s: &Scan, k: usize) -> Option<(usize, usize)> {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") {
            return None;
        }
        let end = s.close(k + 1)?;
        let order = match s.arguments(k + 1, end).as_slice() {
            [v] if v.trim() == self.var => 1,
            [v, n] if v.trim() == self.var => n.trim().parse().ok().filter(|n| *n <= ORDER)?,
            _ => return None,
        };
        Some((order, end))
    }

    /// 字句の間に、作用素があるか
    fn operates(&self, s: &Scan, a: usize, b: usize) -> bool {
        (a..b).any(|k| self.named(s.tok(k)).is_some() || self.bare(s, k).is_some())
    }

    /// 和（字句 a から b の手前）。`whole` なら、関数は掛ける作用素
    fn total(&self, s: &Scan, a: usize, b: usize, whole: bool) -> Result<Val, String> {
        let mut out: Option<Val> = None;
        for (from, to, minus_sign) in summands(s, a, b)? {
            let mut v = self.term(s, from, to, whole)?;
            if minus_sign {
                v = self.product(&Val::Fun(Lin::of(Term::int(-1))), &v)?;
            }
            out = Some(match out {
                None => v,
                Some(o) => self.sum(o, v)?,
            });
        }
        out.ok_or_else(|| "式がありません".into())
    }

    /// 項の終わりが作用素か
    fn ends(&self, s: &Scan, a: usize, b: usize) -> bool {
        if b <= a {
            return false;
        }
        let last = b - 1;
        if self.named(s.tok(last)).is_some() {
            return true;
        }
        if !matches!(s.tok(last), Some(Tok::RParen | Tok::RBracket)) {
            return false;
        }
        let Some(open) = (a..last).find(|k| s.close(*k) == Some(last)) else { return false };
        // `@diff(x)`・累乗 `(…)^(2)`・作用素の括弧
        if open > a && self.bare(s, open - 1).is_some() {
            return true;
        }
        if open > a && s.tok(open - 1) == Some(&Tok::Caret) {
            return self.ends(s, a, open - 1);
        }
        if !self.operates(s, open + 1, last) {
            return false;
        }
        if s.tok(last) == Some(&Tok::RBracket) || s.arguments(open, last).len() == 2 {
            return true;
        }
        summands(s, open + 1, last).is_ok_and(|v| v.iter().any(|t| self.ends(s, t.0, t.1)))
    }

    /// 積
    fn term(&self, s: &Scan, a: usize, b: usize, whole: bool) -> Result<Val, String> {
        let mut factors: Vec<Val> = Vec::new();
        let mut k = a;
        let mut divide = false;
        while k < b {
            match s.tok(k) {
                Some(Tok::Star | Tok::Compose | Tok::Ast) => {
                    k += 1;
                    continue;
                }
                Some(Tok::Slash) if k > a => {
                    divide = true;
                    k += 1;
                    continue;
                }
                _ => {}
            }
            let (mut v, mut next) = if let Some(o) = self.named(s.tok(k)) {
                if let Some(Tok::Var(n)) = s.tok(k) {
                    let mut u = self.used.borrow_mut();
                    if !u.contains(n) {
                        u.push(n.clone());
                    }
                }
                (Val::Op(o.clone()), k + 1)
            } else if let Some((n, end)) = self.bare(s, k) {
                let mut o = vec![Term::zero(); n];
                o.push(Term::one());
                (Val::Op(o), end + 1)
            } else if matches!(s.tok(k), Some(Tok::LParen | Tok::LBracket)) && s.close(k).is_some_and(|e| e < b && self.operates(s, k + 1, e)) {
                let end = s.close(k).expect("閉じ括弧");
                let v = if s.tok(k) == Some(&Tok::LBracket) {
                    // 交換子
                    let Some(cut) = (k + 1..end).find(|j| s.tok(*j) == Some(&Tok::Comma) && s.around(*j).first() == Some(&k)) else { return Err("[A, B] の形で書いてください".into()) };
                    let (p, q) = (self.times(&self.total(s, k + 1, cut, true)?)?, self.times(&self.total(s, cut + 1, end, true)?)?);
                    Val::Op(plus(&compose(&p, &q, &self.var)?, &minus(&compose(&q, &p, &self.var)?)))
                } else {
                    // (Dx-xD)f の括弧の中は作用素どうし
                    let whole = whole || self.operates(s, end + 1, b) || summands(s, k + 1, end)?.iter().any(|t| self.ends(s, t.0, t.1));
                    self.total(s, k + 1, end, whole)?
                };
                (v, end + 1)
            } else {
                // 作用素の無い所をまとめて
                let mut j = k;
                while j < b && self.named(s.tok(j)).is_none() && self.bare(s, j).is_none() && !(j > k && s.tok(j) == Some(&Tok::Slash) && (j + 1..b).any(|i| self.operates(s, i, i + 1))) {
                    if matches!(s.tok(j), Some(Tok::LParen | Tok::LBracket | Tok::LMat)) {
                        let Some(end) = s.close(j) else { return Err("括弧が閉じていません".into()) };
                        if self.operates(s, j + 1, end) {
                            if j == k || matches!(s.tok(j - 1), Some(Tok::Func(_) | Tok::Caret | Tok::Op(_))) {
                                return Err("関数の中の作用素は読めません".into());
                            }
                            break;
                        }
                        j = end + 1;
                    } else {
                        j += 1;
                    }
                }
                let text = s.chars(s.start(k), s.end(j - 1));
                let text = text.trim().trim_end_matches(['*', '∘']);
                if j == b && !whole && factors.iter().any(|f| matches!(f, Val::Op(_))) {
                    if let Some((f, at)) = self.point_value(text)? {
                        let mut out = Val::Fun(f);
                        while let Some(g) = factors.pop() {
                            out = self.product(&g, &out)?;
                        }
                        let Val::Fun(f) = out else { return Err("作用素の値が関数になりません".into()) };
                        let v = diff::subst_checked(&f.value(), &self.var, &at).map_err(|_| "その点では値がありません")?;
                        return Ok(Val::Fun(Lin::of(tidy(v))));
                    }
                }
                (Val::Fun(self.function(text)?), j)
            };
            if s.tok(next) == Some(&Tok::Caret) && next < b {
                let Some(end) = s.close(next + 1).filter(|e| *e < b) else { return Err("作用素の冪は D^2 のように書いてください".into()) };
                let e = s.chars(s.end(next + 1), s.start(end));
                let Some(n) = e.trim().parse::<usize>().ok().filter(|n| *n <= ORDER) else { return Err("作用素の冪は、0 以上の整数にしてください".into()) };
                v = self.power(&v, n)?;
                next = end + 1;
            }
            // (Df)(2): 作用素を掛けた関数の、点での値
            if let (Val::Fun(f), true, true) = (&v, s.tok(next) == Some(&Tok::LParen) && next < b, s.tok(next - 1) == Some(&Tok::RParen) && self.operates(s, k, next)) {
                if let Some(end) = s.close(next).filter(|e| *e < b) {
                    let inner = s.chars(s.end(next), s.start(end));
                    let at = self.function(&inner)?;
                    if at.parts.is_empty() && (inner.trim() == self.var || !solve::contains(&at.value(), &self.var)) {
                        if inner.trim() != self.var {
                            if !f.parts.is_empty() {
                                return Err("決めていない関数の、点での値は決まりません".into());
                            }
                            v = Val::Fun(Lin::of(tidy(diff::subst_checked(&f.value(), &self.var, &at.value()).map_err(|_| "その点では値がありません")?)));
                        }
                        next = end + 1;
                    }
                }
            }
            if divide {
                let Val::Fun(f) = &v else { return Err("作用素で割る書き方は、まだ読めません".into()) };
                if !f.parts.is_empty() || solve::contains(&f.value(), &self.var) {
                    return Err("作用素を割るのは、数だけにしてください".into());
                }
                v = Val::Fun(Lin::of(pow(f.value(), Term::int(-1))));
                divide = false;
                // 数なので、どこに掛けても同じ
                factors.insert(0, v);
            } else {
                factors.push(v);
            }
            k = next;
        }
        let mut out = factors.pop().ok_or("式がありません")?;
        if whole {
            out = Val::Op(self.times(&out)?);
        }
        // D^2f(1): 点の値は、微分してから入れる（[`Book::function`] が点を残す）
        while let Some(f) = factors.pop() {
            out = self.product(&f, &out)?;
        }
        Ok(out)
    }

    /// 決めた関数の点の値 `f(2)` なら、関数と点
    fn point_value(&self, text: &str) -> Result<Option<(Lin, Term)>, String> {
        let Some(s) = Scan::new(text) else { return Ok(None) };
        let Some(Tok::Var(f)) = s.tok(0) else { return Ok(None) };
        if s.tok(1) != Some(&Tok::LParen) || s.close(1).map(|e| e + 1) != Some(s.len_tokens()) || self.page.function(f).is_none_or(|x| x.0.len() != 1) {
            return Ok(None);
        }
        let at = self.function(&s.chars(s.end(1), s.start(s.len_tokens() - 1)))?;
        if !at.parts.is_empty() || solve::contains(&at.value(), &self.var) {
            return Ok(None);
        }
        Ok(Some((self.function(&crate::generic::body::written(f))?, at.value())))
    }

    /// 関数・積分の中の作用素 $\int_0^1D(x^2)\,dx$ を、先に計算した文
    fn opened(&self, line: &str) -> Result<String, String> {
        let mut text = line.to_string();
        for _ in 0..20 {
            let Some(s) = Scan::new(&text) else { return Ok(text) };
            let n = s.len_tokens();
            let group = (0..n).find_map(|k| {
                let open = match s.tok(k)? {
                    Tok::Func(_) => k + 1,
                    Tok::Op(o) if o != "diff" => {
                        let end = s.close(k + 1)?;
                        if s.tok(end + 1) == Some(&Tok::LParen) { end + 1 } else { k + 1 }
                    }
                    _ => return None,
                };
                let end = (s.tok(open) == Some(&Tok::LParen)).then(|| s.close(open))??;
                self.operates(&s, open + 1, end).then_some((open, end))
            });
            let Some((open, end)) = group else { return Ok(text) };
            let Val::Fun(f) = self.total(&s, open + 1, end, false)? else { return Err("関数の中の作用素は、関数に掛けてください".into()) };
            if !f.parts.is_empty() {
                return Err("関数の中では、決めていない関数の微分は計算できません".into());
            }
            text = format!("{}{}{}", s.chars(0, s.start(open)), complex_rows::text(&f.value()), s.chars(s.end(end), s.len()));
        }
        Ok(text)
    }

    /// 作用素の無い式
    fn function(&self, text: &str) -> Result<Lin, String> {
        let mut text = text.to_string();
        // 引数を略した関数の名前 f → f(x)、決めていない関数の f(x) → f
        let mut unknown: Vec<String> = Vec::new();
        if let Some(s) = Scan::new(&text) {
            let (mut out, mut from) = (String::new(), 0);
            // 積分・和の番号の文字
            let bound: Vec<String> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if crate::generic::body::binds(o))).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k + 2) { Some(v.clone()) } else { None }).collect();
            for k in 0..s.len_tokens() {
                let Some(Tok::Var(v)) = s.tok(k) else { continue };
                if bound.contains(v) {
                    continue;
                }
                let called = s.tok(k + 1) == Some(&Tok::LParen);
                if let Some((args, _)) = self.page.function(v) {
                    if !called && args.len() == 1 {
                        out.push_str(&s.chars(from, s.end(k)));
                        out.push_str(&format!("({})", self.var));
                        from = s.end(k);
                    }
                    self.used.borrow_mut().push(v.clone());
                    continue;
                }
                if *v == self.var || self.page.taken(v) {
                    if self.page.taken(v) {
                        self.used.borrow_mut().push(v.clone());
                    }
                    continue;
                }
                let letter = matches!(v.as_str(), "y" | "u" | "v" | "w" | "f" | "g" | "h" | "p" | "q" | "phi" | "varphi" | "psi") || matches!(v.as_str(), "x" | "z") && self.var == "t";
                // 決めていない定数の文字 a・n・λ
                let constant = !called && !matches!(v.as_str(), "x" | "y" | "z" | "t") && (v.chars().count() == 1 || matches!(v.as_str(), "alpha" | "beta" | "lambda" | "mu" | "omega" | "theta" | "nu" | "sigma"));
                if !letter && constant && self.open {
                    let mut c = self.constants.borrow_mut();
                    if !c.contains(v) {
                        c.push(v.clone());
                    }
                    continue;
                }
                if !letter || !self.open {
                    return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
                }
                if !unknown.contains(v) {
                    unknown.push(v.clone());
                }
                if called {
                    let end = s.close(k + 1).ok_or("括弧が閉じていません")?;
                    if s.chars(s.end(k + 1), s.start(end)).trim() == self.var {
                        out.push_str(&s.chars(from, s.end(k)));
                        from = s.end(end);
                    }
                }
            }
            out.push_str(&s.chars(from, s.len()));
            text = out;
        }
        let free: Vec<String> = unknown.iter().cloned().chain([self.var.clone()]).chain(self.constants.borrow().iter().cloned()).collect();
        let t = term(&text, self.page, &free)?;
        let mut out = Lin::default();
        let mut rest = t;
        for n in &unknown {
            let c = solve::poly_in(&rest, n).filter(|c| c.len() <= 2).ok_or("決めていない関数の、1 次でない式は、作用素の行では読めません")?;
            let zero = Term::zero();
            if let Some(k) = c.get(1).filter(|k| !k.is_zero()) {
                if unknown.iter().any(|m| solve::contains(k, m)) {
                    return Err("決めていない関数どうしの積は、作用素の行では読めません".into());
                }
                out.parts.insert(n.clone(), vec![k.clone()]);
            }
            rest = c.first().unwrap_or(&zero).clone();
        }
        out.known = Some(rest);
        Ok(out)
    }
}

fn term(text: &str, page: &Page, free: &[String]) -> Result<Term, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    vanish::expr_with(&e, page.params, free).map(|t| t.0)
}

/// 括弧の外の + と − で分けた項（字句の範囲と、引くか）
pub(super) fn summands(s: &Scan, a: usize, b: usize) -> Result<Vec<(usize, usize, bool)>, String> {
    let mut out = Vec::new();
    let (mut from, mut sign) = (a, false);
    let mut k = a;
    while k < b {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => k = s.close(k).filter(|e| *e < b).ok_or("括弧が閉じていません")?,
            Some(t @ (Tok::Plus | Tok::Minus)) => {
                if k > from {
                    out.push((from, k, sign));
                    sign = false;
                }
                sign ^= *t == Tok::Minus;
                from = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    if from >= b {
        return Err("式が途中で終わっています".into());
    }
    out.push((from, b, sign));
    Ok(out)
}

/// 文 `@diff(x)`・`@diff(x,2)` の変数の名前（全部同じなら）
fn variable(texts: &[&str]) -> Option<String> {
    let mut found: Option<String> = None;
    for t in texts {
        let s = Scan::new(t)?;
        for k in (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "diff")) {
            let args = s.arguments(k + 1, s.close(k + 1)?);
            let v = args.first()?.trim().to_string();
            if found.as_ref().is_some_and(|f| *f != v) || v.chars().count() != 1 {
                return None;
            }
            found = Some(v);
        }
    }
    found
}

/// 作用素を決める行 `D=…` の、名前と右辺（右辺のどこかに、相手の無い微分か、ほかの作用素）
fn definition(line: &str) -> Option<(String, &str)> {
    let (l, r) = line.split_once('=')?;
    if r.contains(['=', '<', '>', ',', '∣', '⇔']) && !r.contains("@diff(") || l.contains('(') {
        return None;
    }
    let name = crate::views::set_of_sets::name_of(l)?;
    (!matches!(name.as_str(), "x" | "y" | "z" | "t")).then_some((name, r.trim()))
}

/// 一覧の、作用素の行
fn book<'a>(page: &'a Page<'a>) -> Option<Book<'a>> {
    let heads: Vec<(String, &str)> = page.lines.iter().filter_map(|l| definition(l)).collect();
    let bare: Vec<&(String, &str)> = heads.iter().filter(|h| h.1.contains("@diff(")).collect();
    if bare.is_empty() {
        return None;
    }
    let var = variable(&bare.iter().map(|h| h.1).collect::<Vec<_>>())?;
    let mut b = Book { page, var, ops: Vec::new(), used: Default::default(), open: false, constants: Default::default(), every: false };
    // ほかの作用素で決める行もあるので、増えなくなるまで
    loop {
        let before = b.ops.len();
        for (n, r) in &heads {
            if b.ops.iter().any(|o| o.0 == *n) {
                continue;
            }
            let Some(s) = Scan::new(r) else { continue };
            let end = s.len_tokens();
            if !b.operates(&s, 0, end) || !summands(&s, 0, end).is_ok_and(|v| v.iter().any(|t| b.ends(&s, t.0, t.1))) {
                continue;
            }
            if let Ok(o) = b.total(&s, 0, end, true).and_then(|v| b.times(&v)) {
                b.ops.push((n.clone(), o));
            }
        }
        if b.ops.len() == before {
            break;
        }
    }
    b.used.borrow_mut().clear();
    (!b.ops.is_empty()).then_some(b)
}

/// $a_nD^n+\dots$（`name` は微分の記号）。`tex` でなければ地の文
fn normal(o: &Oper, name: &str, tex: bool) -> String {
    if o.is_empty() {
        return "0".into();
    }
    let show = |t: &Term| if tex { complex_rows::latex(t) } else { words(t) };
    let mut out = String::new();
    for (k, c) in o.iter().enumerate().rev().filter(|x| !x.1.is_zero()) {
        let c = complex_rows::neat(c);
        let sum = matches!(c, Term::Add(_));
        let mut t = show(&c);
        let d = match (k, tex) {
            (0, _) => String::new(),
            (1, _) => name.to_string(),
            (k, true) => format!("{name}^{{{k}}}"),
            (k, false) => format!("{name}{}", crate::derivatives::show::raised(&k.to_string()).unwrap_or_else(|| format!("^{k}"))),
        };
        if k > 0 {
            if t == "1" {
                t.clear();
            } else if t == "-1" || t == "−1" {
                t.truncate(t.len() - 1);
            } else if sum {
                t = if tex { format!("\\left({t}\\right)") } else { format!("({t})") };
            }
        }
        let negative = t.starts_with(['-', '−']);
        if !out.is_empty() {
            if negative {
                let rest = t.trim_start_matches(['-', '−']).to_string();
                out.push_str(if tex { "-" } else { " − " });
                t = rest;
            } else {
                out.push_str(if tex { "+" } else { " + " });
            }
        }
        // x d/dx の間は空ける
        if k > 0 && !t.is_empty() && !t.ends_with('−') && name.chars().count() > 1 && !tex {
            t.push(' ');
        }
        out.push_str(&t);
        out.push_str(&d);
    }
    out
}

/// 独立変数の字を、横軸の x に替えるか
fn on_axis(b: &Book, y: &str) -> bool {
    b.var != "x" && y != "x"
}

/// 微分方程式の文 `y''-3y'+2y=右辺`
fn equation(b: &Book, y: &str, op: &Oper, rest: &Term) -> String {
    let name = crate::generic::body::written(y);
    // 今までの道の微分方程式は、x の関数か、t の関数 x。D=d/dt の y は、横軸の字を x にする
    let turned = |t: &Term| if on_axis(b, y) { diff::subst(t, &b.var, &Term::Sym("x".into())) } else { t.clone() };
    let mut out = String::new();
    for (k, c) in op.iter().enumerate().rev().filter(|x| !x.1.is_zero()) {
        let d = format!("{name}{}", "'".repeat(k));
        let c = &turned(c);
        let q = c.as_rat();
        let (sign, size) = match q {
            Some(q) if num::sign(q) < 0 => ("-", neg(c.clone())),
            _ => (if out.is_empty() { "" } else { "+" }, c.clone()),
        };
        out.push_str(sign);
        if !size.is_one() {
            out.push_str(&if size.as_rat().is_some_and(|q| num::as_int(q).is_some()) { crate::exact::latex::to_engine(&size) } else { complex_rows::text(&size) });
        }
        out.push_str(&d);
    }
    format!("{out}={}", if rest.is_zero() { "0".to_string() } else { complex_rows::text(&turned(rest)) })
}

fn names_of(b: &Book) -> Vec<String> {
    b.constants.borrow().iter().cloned().chain([b.var.clone()]).collect()
}

fn real(names: &[String]) -> Assumptions {
    names.iter().fold(Assumptions::new(), |a, n| a.with(n, Props::REAL))
}

/// 名前の表に無い $D$ を使う $(D^2-3D+2)y=0$ か
fn customary(page: &Page, line: &str) -> bool {
    if page.taken("D") || !line.contains('=') || !["(D^(", "(D+", "(D-", "( D", "D^("].iter().any(|w| line.contains(w)) || line.contains(['⦃', '∣', '@', '∈', '⟦']) {
        return false;
    }
    // 左辺が D の式の括弧と、決めていない関数の文字だけ
    let Some((l, _)) = line.split_once('=') else { return false };
    let Some(s) = Scan::new(l) else { return false };
    let n = s.len_tokens();
    n > 3 && matches!(s.tok(n - 1), Some(Tok::Var(v)) if matches!(v.as_str(), "y" | "u" | "w") && !page.taken(v)) && s.uses("D").next().is_some() && s.names().iter().all(|v| matches!(v.as_str(), "D" | "x" | "y" | "u" | "w") || page.params.contains_key(v)) && (0..n).all(|k| !matches!(s.tok(k), Some(Tok::Func(_) | Tok::Op(_))))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let any = page.lines.iter().any(|l| l.contains("@diff("));
    if !any && !page.lines.iter().any(|l| l.contains('D')) {
        return Ok(edit);
    }
    // 定義の行を開いてから
    let mut out: Result<Edit, String> = Ok(Edit::default());
    if any {
        // 作用素の行・相手の無い微分が無ければ帰る
        let loose = |l: &String| {
            let Some(s) = Scan::new(l) else { return false };
            (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.close(k + 1).is_some_and(|e| matches!(s.tok(e + 1), None | Some(Tok::Plus | Tok::Minus | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Rel(_)))))
        };
        let any = |l: &String| l.contains('=') && Scan::new(l).is_some_and(|s| s.names().iter().any(|n| matches!(n.as_str(), "f" | "g" | "h" | "u" | "v" | "phi" | "varphi" | "psi") && !page.taken(n)));
        if !page.lines.iter().any(loose) && !rows.iter().any(any) {
            return Ok(edit);
        }
        out = page.with("0", |_| lines(page, rows));
    }
    if let Ok(e) = &mut out {
        edit.lines.append(&mut e.lines);
        edit.rows.append(&mut e.rows);
    }
    out?;
    for (r, row) in rows.iter().enumerate() {
        if edit.rows.iter().any(|x| x.0 == r) || !customary(page, row.trim()) {
            continue;
        }
        let made = page.with("0", |_| {
            let b = Book { page, var: "x".into(), ops: vec![("D".into(), vec![Term::zero(), Term::one()])], used: Default::default(), open: true, constants: Default::default(), every: false };
            row_of(&b, row.trim())
        });
        if let Ok(Some((t, mut told))) = made {
            told.names.retain(|n| n != "D");
            told.note("D は d/dx と読みました（ほかの作用素なら、D = … の行を足してください）");
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}

/// 「どの関数でも」の等式: $\forall f\ (D(xf)-xDf=f)$ と、$D$ の行の無い $\frac d{dx}(xf(x))-x\frac d{dx}f(x)=f(x)$。
/// ∀ の無い行は、恒等式のときだけ答える（ほかは微分方程式かもしれない）
fn for_any(b: &Book, line: &str) -> Option<(String, Told)> {
    let (q, body) = super::quantified(line);
    if !body.contains('=') || body.contains(['⇒', '⇔', '⦃', '∈', '∧', '∨']) {
        return None;
    }
    let s = Scan::new(&body)?;
    let function = |n: &str| matches!(n, "f" | "g" | "h" | "u" | "v" | "phi" | "varphi" | "psi") && !b.page.taken(n) && b.page.function(n).is_none();
    if q.is_empty() {
        // 名前の付いた作用素の行は、いつもの道
        let any = s.names().iter().any(|n| function(n));
        if !b.ops.is_empty() || !any || !line.contains("@diff(") {
            return None;
        }
    } else if q.iter().any(|x| x.exists || x.range.is_some() || !function(&x.letter)) || !b.operates(&s, 0, s.len_tokens()) {
        return None;
    }
    let b = Book { page: b.page, var: b.var.clone(), ops: b.ops.clone(), used: Default::default(), open: true, constants: Default::default(), every: true };
    let (t, told) = row_of(&b, &body).ok()??;
    let kind = crate::derivatives::answered(&t)?.kind;
    (!q.is_empty() && kind.starts_with("成り立") || kind.starts_with("成り立つ（真）")).then_some((t, told))
}

fn lines(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let named = book(page);
    // 名前の無い `[@diff(x),x]=1` の行
    let nameless = named.is_none();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        // 変数の違う作用素が並ぶ一覧の X=∂_x（ベクトル場）は、矢印の図の道に
        if nameless && definition(line).is_some() && page.lines.iter().any(|l| l == line) {
            continue;
        }
        let own;
        let b = match &named {
            Some(b) => b,
            None => {
                let Some(var) = variable(&[line]).filter(|_| line.contains("@diff(")) else { continue };
                own = Book { page, var, ops: Vec::new(), used: Default::default(), open: true, constants: Default::default(), every: false };
                &own
            }
        };
        let b = &Book { page, var: b.var.clone(), ops: b.ops.clone(), used: Default::default(), open: true, constants: Default::default(), every: false };
        if let Some((n, _)) = definition(line).filter(|d| b.ops.iter().any(|o| o.0 == d.0) && page.lines.iter().find(|l| definition(l).is_some_and(|x| x.0 == d.0)).is_some_and(|l| l == line)) {
            let o = b.ops.iter().find(|o| o.0 == n).expect("作用素").1.clone();
            let d = format!("d/d{}", b.var);
            let kind = format!("微分の作用素 {} = {}。{}(f) は関数、{0} の積は続けて掛けること", shown(&n), normal(&o, &d, false).replace(&format!("{d}²"), &format!("d²/d{}²", b.var)).replace(&format!("{d}³"), &format!("d³/d{}³", b.var)), shown(&n));
            edit.rows.push((r, answered(kind, "", Some(&n)), Told::default()));
            continue;
        }
        if let Some(answer) = for_any(b, line) {
            edit.rows.push((r, answer.0, answer.1));
            continue;
        }
        let Some(s) = Scan::new(line) else { continue };
        if !b.operates(&s, 0, s.len_tokens()) || line.contains(['⦃', '∣', '⇒', '⇔', '@']) && nameless && line.matches('@').count() != line.matches("@diff(").count() {
            continue;
        }
        if nameless && !(0..s.len_tokens()).any(|k| b.bare(&s, k).is_some_and(|(_, e)| matches!(s.tok(e + 1), None | Some(Tok::Plus | Tok::Minus | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Rel(_))))) {
            continue;
        }
        match row_of(b, line).or_else(|e| derivative_text(b, line).map(|t| Some((t, told(b)))).ok_or(e)) {
            Ok(Some((t, told))) => edit.rows.push((r, t, told)),
            Ok(None) => {}
            // 名前の無い微分の行は、今までの道の誤りのまま
            Err(_) if nameless => {}
            Err(e) => return Err(e),
        }
    }
    let Some(b) = named else { return Ok(edit) };
    for l in &page.lines {
        if definition(l).is_some_and(|(n, _)| b.ops.iter().any(|o| o.0 == n)) {
            edit.lines.push((l.clone(), Vec::new()));
            continue;
        }
        // 作用素で決めた関数 g(x)=D(x^3)
        let Some((left, right)) = l.split_once('=').filter(|_| !rows.iter().any(|r| r.trim() == l)) else { continue };
        let Some(s) = Scan::new(right) else { continue };
        if !b.operates(&s, 0, s.len_tokens()) || right.contains('=') {
            continue;
        }
        if let Ok(Val::Fun(f)) = b.total(&s, 0, s.len_tokens(), false) {
            if f.parts.is_empty() {
                edit.lines.push((l.clone(), vec![format!("{}={}", left.trim(), complex_rows::text(&f.value()))]));
            }
        }
    }
    Ok(edit)
}

/// 式のまま計算できない関数（端の動く積分など）に掛けた $D$ を、ふつうの微分の書き方 `@diff(x)` に
fn derivative_text(b: &Book, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(o) = b.named(s.tok(k)) else { continue };
        // D・D² だけ（a(x)D の形は、直後の項の外まで掛かるので替えない）
        let order = o.len() - 1;
        if order == 0 || !o[order].is_one() || !o[..order].iter().all(Term::is_zero) || matches!(s.tok(k + 1), None | Some(Tok::Plus | Tok::Minus | Tok::RParen | Tok::Caret | Tok::Comma | Tok::Rel(_) | Tok::Var(_))) {
            return None;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&if order == 1 { format!(" @diff({}) ", b.var) } else { format!(" @diff({},{order}) ", b.var) });
        from = s.end(k);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

fn told(b: &Book) -> Told {
    let mut t = Told::default();
    t.uses(b.used.borrow().iter().cloned());
    t
}

/// 作用素を使う行の、直した文
fn row_of(b: &Book, line: &str) -> Result<Option<(String, Told)>, String> {
    let line = &b.opened(line)?;
    if Scan::new(line).is_some_and(|s| !b.operates(&s, 0, s.len_tokens())) {
        return Ok(Some((line.clone(), told(b))));
    }
    let list = pieces(line);
    let main = list.first().ok_or("式がありません")?.clone();
    let rest = &list[1..];
    let s = Scan::new(&main).ok_or("式を読めません")?;
    let n = s.len_tokens();
    // 括弧の外の = と ≠
    let mut cuts = Vec::new();
    let mut k = 0;
    while k < n {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => k = s.close(k).ok_or("括弧が閉じていません")?,
            Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')) => cuts.push(k),
            Some(Tok::Rel(_) | Tok::Sym(_)) => return Ok(None),
            _ => {}
        }
        k += 1;
    }
    let unequal = cuts.iter().any(|c| s.tok(*c) == Some(&Tok::Sym('≠')));
    if unequal && cuts.len() > 1 {
        return Ok(None);
    }
    let mut spans = Vec::new();
    let mut from = 0;
    for c in cuts.iter().copied().chain([n]) {
        if c == from {
            return Ok(None);
        }
        spans.push((from, c));
        from = c + 1;
    }
    // y = D(x^3)・g(x) = D(x^3): 右辺だけを直す
    let left = s.chars(s.start(spans[0].0), s.end(spans[0].1 - 1));
    let plot = matches!(left.trim(), "y" | "z") && left.trim() != b.var;
    let own = || crate::parser::definition_head(&format!("{left}=0")).and_then(|h| b.page.function(&h.0)).is_some_and(|f| f.1 == s.chars(s.start(spans[1].0), s.len()).trim());
    let definition = spans.len() == 2 && !unequal && rest.is_empty() && !b.operates(&s, spans[0].0, spans[0].1) && (plot || own());
    if definition {
        let v = b.total(&s, spans[1].0, spans[1].1, false)?;
        let Val::Fun(f) = v else { return Err("作用素だけでは関数になりません（D(x^2) のように関数に掛けてください）".into()) };
        if f.parts.is_empty() {
            return Ok(Some((format!("{}={}", left.trim(), complex_rows::text(&f.value())), told(b))));
        }
    }
    let mut whole = false;
    for (a, c) in &spans {
        for t in summands(&s, *a, *c)? {
            whole |= b.ends(&s, t.0, t.1);
        }
    }
    let values = spans.iter().map(|(a, c)| b.total(&s, *a, *c, whole)).collect::<Result<Vec<_>, _>>()?;
    let d = match b.ops.iter().find(|o| o.1.len() == 2 && o.1[0].is_zero() && o.1[1].is_one()) {
        Some(o) => shown(&o.0),
        None => format!("d/d{}", b.var),
    };
    if whole {
        if !rest.is_empty() {
            return Ok(None);
        }
        let ops = values.iter().map(|v| b.times(v)).collect::<Result<Vec<_>, _>>()?;
        if let [o] = ops.as_slice() {
            let kind = format!("微分の作用素 {}（係数を左、{d} を右にそろえた形）", if o.len() == 1 && o[0].is_one() { "1（何も変えない作用素）".to_string() } else { normal(o, &d, false) });
            return Ok(Some((answered(kind, normal(o, if d.chars().count() == 1 { &d } else { r"\partial" }, true), None), told(b))));
        }
        for w in ops.windows(2) {
            let gap = plus(&w[0], &minus(&w[1]));
            let mut open = false;
            let mut apart = false;
            for c in &gap {
                match vanish::decide(c, &real(&names_of(b)), &[], b.page.params) {
                    Zero::Always(_) => {}
                    Zero::Never(..) => apart = true,
                    Zero::Unknown => open = true,
                }
            }
            if apart {
                let t = format!("作用素として、{} = {}、{} = {}", side(&s, spans[0]), normal(&w[0], &d, false), side(&s, *spans.last().expect("右辺")), normal(&w[1], &d, false));
                let kind = if unequal { format!("成り立つ（真）。{t}") } else { format!("成り立たない（偽）。{t}{}", example(b, &w[0], &w[1])) };
                return Ok(Some((answered(kind, "", None), told(b))));
            }
            if open {
                return Ok(Some((answered("真か偽か、この方法では決められません（作用素の係数が等しいかを、式のまま示せません）", "", None), told(b))));
            }
        }
        let same = "作用素として等しい（どの関数に掛けても同じ）";
        let kind = if unequal { format!("成り立たない（偽）。{same}") } else { format!("成り立つ（真）。{same}") };
        return Ok(Some((answered(kind, "", None), told(b))));
    }
    let funs: Vec<Lin> = values.into_iter().map(|v| if let Val::Fun(f) = v { Ok(f) } else { Err("作用素と関数が混ざっています".to_string()) }).collect::<Result<_, _>>()?;
    let unknown: Vec<&String> = funs.iter().flat_map(|f| f.parts.keys()).collect();
    if let [f] = funs.as_slice() {
        if !rest.is_empty() {
            return Ok(None);
        }
        if let Some(u) = unknown.first() {
            let o = &f.parts[*u];
            let mut t = normal(o, &d, false);
            if !f.value().is_zero() || f.parts.len() > 1 {
                t = format!("（{t}）");
            }
            return Err(format!("{} が決まっていないので、値は出ません（{} の行を足すか、= を付けて微分方程式にしてください。作用素は {t}）", shown(u), format!("{}({}) = …", shown(u), b.var)));
        }
        let mut told = told(b);
        told.note(format!("{} = {}", side(&s, spans[0]), words(&complex_rows::neat(&f.value()))));
        return Ok(Some((complex_rows::text(&complex_rows::neat(&f.value())), told)));
    }
    if unknown.is_empty() {
        if !rest.is_empty() {
            return Ok(None);
        }
        for w in funs.windows(2) {
            let (p, q) = (w[0].value(), w[1].value());
            match vanish::decide(&sub(p.clone(), q.clone()), &real(&names_of(b)), &[p.clone(), q.clone()], b.page.params) {
                Zero::Always(_) => {}
                Zero::Never(at, _) => {
                    let place = if at.is_empty() { String::new() } else { format!("（{} で違う）", vanish::point_text(&at)) };
                    let t = format!("左辺は {}、右辺は {}{place}", words(&complex_rows::neat(&p)), words(&complex_rows::neat(&q)));
                    return Ok(Some((answered(if unequal { format!("成り立つ（真）。{t}") } else { format!("成り立たない（偽）。{t}") }, "", None), told(b))));
                }
                Zero::Unknown => return Ok(Some((answered("真か偽か、この方法では決められません（両辺が等しいかを、式のまま示せません）", "", None), told(b)))),
            }
        }
        let t = format!("両辺とも {}", words(&complex_rows::neat(&funs[0].value())));
        return Ok(Some((answered(if unequal { format!("成り立たない（偽）。{t}") } else { format!("成り立つ（真）。{t}") }, "", None), told(b))));
    }
    // 決めていない関数の等式: 恒等式か、微分方程式
    if funs.len() != 2 || unequal {
        return Ok(None);
    }
    let gap = funs[0].plus(&Lin { known: Some(neg(funs[1].value())), parts: funs[1].parts.iter().map(|(n, o)| (n.clone(), minus(o))).collect_tree() });
    let names: Vec<&String> = gap.parts.keys().collect();
    if names.is_empty() && vanish::vanishes(&gap.value()) {
        let all: std::collections::BTreeSet<String> = unknown.iter().map(|n| shown(n)).collect();
        return Ok(Some((answered(format!("成り立つ（真）。どの関数 {} でも、両辺は同じ", all.into_iter().collect::<Vec<_>>().join(", ")), "", None), told(b))));
    }
    if b.every {
        return Ok(differs(b, &gap, &unknown).map(|t| (answered(format!("成り立たない（偽）。{t}"), "", None), told(b))));
    }
    // f = 0 のほかの関数では違う
    if let ([y], true) = (names.as_slice(), rest.is_empty() && vanish::vanishes(&gap.value())) {
        if let [c] = gap.parts[*y].as_slice() {
            let t = normal(&vec![c.clone()], "", false);
            let t = if t == "1" { shown(y) } else { format!("({t}){}", shown(y)) };
            return Ok(Some((answered(format!("成り立たない（偽）。両辺の差は {t} で、{} = 0 のほかの関数では違う", shown(y)), "", None), told(b))));
        }
    }
    let [y] = names.as_slice() else { return Err("決めていない関数が 2 つ以上あります（1 つずつの行に分けてください）".into()) };
    let o = &gap.parts[*y];
    if o.len() < 2 {
        return Ok(None);
    }
    let mut text = equation(b, y, o, &tidy(neg(gap.value())));
    for r in rest {
        text.push_str(&format!(", {r}"));
    }
    let mut told = told(b);
    if on_axis(b, y) {
        told.note(format!("横軸 x が {}", shown(&b.var)));
    }
    told.note(format!("{} についての微分方程式 {} = {}", shown(y), prime_words(o, &shown(y)), words(&complex_rows::neat(&tidy(neg(gap.value()))))));
    Ok(Some((text, told)))
}

/// 左右の差が 0 にならない関数の例
fn differs(b: &Book, gap: &Lin, unknown: &[&String]) -> Option<String> {
    let names: std::collections::BTreeSet<String> = unknown.iter().map(|n| shown(n)).collect();
    for k in 0..6 {
        let f = Lin::of(pow(Term::Sym(b.var.clone()), Term::int(k)));
        let mut sum = vec![gap.value()];
        for o in gap.parts.values() {
            sum.push(b.apply(o, &f).ok()?.value());
        }
        let d = tidy(add(sum));
        if !vanish::vanishes(&d) && matches!(vanish::decide(&d, &real(&names_of(b)), &[], b.page.params), Zero::Never(..)) {
            let w = |t: &Term| words(&complex_rows::neat(t));
            return Some(format!("反例: {} = {} のとき、左辺 − 右辺 = {}", names.iter().cloned().collect::<Vec<_>>().join(" = "), w(&f.value()), w(&d)));
        }
    }
    None
}

/// 差分商の極限で書いた微分 $D(f)(x)=\lim_{h\to0}\frac{f(x+h)-f(x)}h$ の行を、$D=\frac d{dx}$ に
pub(super) fn spelled(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    // ほかにも関数を関数に写す行 J(f)(x)=∫… があれば、今までの道（写像どうしの合成）
    let maps = page.lines.iter().filter(|l| l.split_once('=').is_some_and(|(a, _)| a.trim_end().ends_with(')') && a.contains(")("))).count();
    if maps != 1 {
        return Ok(edit);
    }
    for l in page.lines.iter().filter(|l| l.contains("@lim(")) {
        let Some((head, right)) = l.split_once('=') else { continue };
        let Some(s) = Scan::new(head.trim()) else { continue };
        let (Some(Tok::Var(d)), Some(Tok::Var(f)), Some(Tok::Var(x))) = (s.tok(0), s.tok(2), s.tok(5)) else { continue };
        let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let (d, f, x) = (crate::generic::body::written(d), crate::generic::body::written(f), x.clone());
        if tight(head) != format!("{d}({f})({x})") {
            continue;
        }
        let right = tight(right);
        let Some(h) = right.strip_prefix("@lim(").and_then(|r| r.split_once(",0)")).map(|r| r.0.to_string()).filter(|h| h.chars().count() == 1) else { continue };
        let slope = |a: &str, b: &str| format!("@lim({h},0)(({f}({a})-{f}({b}))/({h}))");
        if right != slope(&format!("{x}+{h}"), &x) && right != slope(&x, &format!("{x}-{h}")) {
            continue;
        }
        // D(p)(x)・D(p)(2) と使う行と、決める行そのものは、今までの読みのまま
        let plain = |r: &String| {
            let t = tight(r);
            r.trim() != l && t.contains(&d) && !t.match_indices(&format!("{d}(")).any(|(k, _)| crate::views::set_of_sets::matching(&t[k + d.len()..]).is_some_and(|e| t[k + d.len() + e + 1..].starts_with('(')))
        };
        if rows.iter().all(plain) {
            edit.lines.push((l.clone(), vec![format!("{d}= @diff({x})")]));
        }
    }
    Ok(edit)
}

/// 地の文の $y''-3y'+2y$
fn prime_words(o: &Oper, y: &str) -> String {
    let mut out = String::new();
    for (k, c) in o.iter().enumerate().rev().filter(|x| !x.1.is_zero()) {
        let c = complex_rows::neat(c);
        let mut t = words(&c);
        if matches!(c, Term::Add(_)) {
            t = format!("({t})");
        }
        let negative = t.starts_with('−');
        let size = t.trim_start_matches('−').to_string();
        out.push_str(match (out.is_empty(), negative) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        });
        if size != "1" {
            out.push_str(&size);
        }
        out.push_str(y);
        out.push_str(&if k <= 3 { "′".repeat(k) } else { format!("⁽{}⁾", crate::derivatives::show::raised(&k.to_string()).unwrap_or_else(|| k.to_string())) });
    }
    out
}

/// 行の片側の文
pub(super) fn side(s: &Scan, span: (usize, usize)) -> String {
    let t = s.chars(s.start(span.0), s.end(span.1 - 1));
    let mut out = String::new();
    let cs: Vec<char> = t.trim().chars().collect();
    let mut k = 0;
    while k < cs.len() {
        // ^(2) → ²
        if cs[k] == '^' && cs.get(k + 1) == Some(&'(') {
            if let Some(end) = cs[k..].iter().position(|c| *c == ')') {
                let inner: String = cs[k + 2..k + end].iter().collect();
                match crate::derivatives::show::raised(inner.trim()) {
                    Some(r) => out.push_str(&r),
                    None => out.push_str(&format!("^({inner})")),
                }
                k += end + 1;
                continue;
            }
        }
        out.push(if cs[k] == '-' { '−' } else { cs[k] });
        k += 1;
    }
    let out = out.replace("@diff", "∂").replace(['{', '}'], "");
    let mut names = out;
    for (n, g) in [("theta", "θ"), ("lambda", "λ"), ("pi", "π")] {
        names = names.replace(n, g);
    }
    names.split_whitespace().collect::<Vec<_>>().join(" ").replace("( ", "(").replace(" (", "(")
}

/// 違う作用素の、違いの見える関数 1 つ
fn example(b: &Book, p: &Oper, q: &Oper) -> String {
    for k in 0..6 {
        let f = Lin::of(pow(Term::Sym(b.var.clone()), Term::int(k)));
        let (Ok(l), Ok(r)) = (b.apply(p, &f), b.apply(q, &f)) else { return String::new() };
        if !vanish::vanishes(&sub(l.value(), r.value())) {
            let w = |t: Term| words(&complex_rows::neat(&t));
            return format!("（関数 {} に掛けると {} と {}）", w(f.value()), w(l.value()), w(r.value()));
        }
    }
    String::new()
}
