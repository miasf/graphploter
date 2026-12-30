//! べき級数の係数 $[x^n]f(x)$（母関数の記法。`@coef(x, n) f`。文書 44）。
//!
//! $f$ を $x=0$ のまわりで $x^{n+1}$ まで厳密に展開し、$x^n$ の係数を取り出す。和・積の記号は 1 項ずつ級数にして足す・掛けるので、
//! $\prod_{k=1}^\infty\frac1{1-q^k}$（分割数）・$\bigl(\sum_{k=-\infty}^\infty q^{k^2}\bigr)^2$（2 つの平方数の和の表し方の数）も読める。
//!
//! 端が ∞ の和・積は、番号の入った指数（$q^{k^2}$ の $k^2$）が $n$ を越える所までで足りる。越える番号は指数の多項式の根の上界から決め、
//! その先の 3 項が $x^{n+1}$ まで 0（積なら 1）であることも確かめる。決まらなければ答えない。

use super::convert::Converter;
use super::num::{self, Rat};
use super::series::{self, Map, Ser};
use super::term::Term;
use super::Stop;
use crate::expand::Def;
use crate::parser::{BinOp, Expr, Formula, SetE};

/// 取り出せる番号の上限と、和・積の項の数の上限
const MAX_DEGREE: i64 = 400;
const MAX_TERMS: i64 = 4000;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.into())
}

fn r(n: i64) -> Rat {
    Rat::from(num::Int::from(n))
}

/// `@coef(var, n) body`
pub(crate) fn handler(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let [n] = args else { return Err(nf("係数は [x^n] f(x) の形で書いてください")) };
    let n = whole(&c.term(n)?).ok_or_else(|| nf("係数の番号 n が整数になりません"))?;
    if n > MAX_DEGREE {
        return Err(nf("係数の番号が大きすぎます（400 まで）"));
    }
    if let Some(v) = rational(c, var, body, n) {
        return Ok(Term::Num(v));
    }
    // 割る式の先頭が x^3 などなら、その分だけ先まで展開する
    let mut tried = Err(nf("この番号までの展開が求められません"));
    for more in [0, 8, 32] {
        let top = n.max(0) + more;
        tried = Work { var, cap: r(top + 1), n: top }.ser(c, body).and_then(|s| if s.order <= r(n) { Err(nf("この番号までの展開が求められません")) } else { Ok(s) });
        match &tried {
            Ok(_) | Err(Stop::TimeUp) => break,
            Err(_) => {}
        }
    }
    let s = tried?;
    if s.terms.iter().any(|(_, k)| super::circle::uses(k, series::LOG_H)) || s.terms.iter().any(|(e, _)| num::as_int(e).is_none()) {
        return Err(nf("0 のまわりで整数のべきの級数に展開できません"));
    }
    Ok(s.terms.iter().find(|(e, _)| *e == r(n)).map_or_else(Term::zero, |(_, k)| super::commands::expand(k)))
}

/// 分数式 $\frac{P(x)}{Q(x)}$（$Q(0)\ne0$）の係数。分母を払った $Q\sum a_nx^n=P$ の漸化式で
fn rational(c: &mut Converter, var: &str, body: &Expr, n: i64) -> Option<Rat> {
    // 和・積の記号・関数の入った式は、級数の道へ
    fn plain(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Var(_) => true,
            Expr::Neg(a) => plain(a),
            Expr::Bin(_, a, b) => plain(a) && plain(b),
            _ => false,
        }
    }
    if !plain(body) || !body.uses_var(var) {
        return None;
    }
    let t = c.term_with(vec![(var.to_string(), Term::Sym(var.to_string()))], body).ok()?;
    let (p, q) = super::poly::to_rational(&t, var)?;
    let lead = q.0.first().filter(|q| !q.is_zero())?.clone();
    if n < 0 {
        return Some(Rat::ZERO);
    }
    let mut known: Vec<Rat> = Vec::new();
    for k in 0..=usize::try_from(n).ok()? {
        let mut v = p.0.get(k).cloned().unwrap_or(Rat::ZERO);
        for (j, q) in q.0.iter().enumerate().skip(1).take(k) {
            v -= q * &known[k - j];
        }
        known.push(v / &lead);
    }
    known.pop()
}

fn whole(t: &Term) -> Option<i64> {
    num::as_int(t.as_rat()?).and_then(|k| i64::try_from(&k).ok())
}

struct Work<'a> {
    var: &'a str,
    /// 指数がこれ以上の項は捨てる（n + 1）
    cap: Rat,
    n: i64,
}

impl Work<'_> {
    fn one(&self) -> Ser {
        Ser::constant(Term::one(), &self.cap)
    }

    fn ser(&self, c: &mut Converter, e: &Expr) -> Result<Ser, Stop> {
        if super::exhausted() {
            return Err(Stop::TimeUp);
        }
        let cap = &self.cap;
        // 定義した関数 θ(q) は、中の和・積が見えるよう、本体に引数を入れる
        if let Expr::Apply { name, primes: 0, args } = e {
            if let Some(Def::Function { args: names, body }) = c.context().0.get(name) {
                if names.len() == args.len() {
                    let body = body.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| args[k].clone()));
                    return self.ser(c, &body);
                }
            }
        }
        if !e.uses_var(self.var) {
            return Ok(Ser::constant(c.term(e)?, cap));
        }
        match e {
            Expr::Neg(a) => Ok(series::s_neg(&self.ser(c, a)?)),
            Expr::Bin(BinOp::Add, a, b) => Ok(series::s_add(&self.ser(c, a)?, &self.ser(c, b)?)),
            Expr::Bin(BinOp::Sub, a, b) => Ok(series::s_add(&self.ser(c, a)?, &series::s_neg(&self.ser(c, b)?))),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.ser(c, a)?, self.ser(c, b)?);
                Ok(series::s_mul(&a, &b, cap))
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.ser(c, a)?, self.ser(c, b)?);
                Ok(series::s_mul(&a, &series::s_recip(&b, cap)?, cap))
            }
            Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(self.var) => {
                let k = c.term(k)?;
                let s = self.ser(c, a)?;
                match whole(&k) {
                    Some(k) if k.abs() <= 100_000 => self.power(&s, k),
                    _ => match k.as_rat() {
                        Some(q) => series::s_pow_rat(&s, &q, cap),
                        None => self.plain(c, e),
                    },
                }
            }
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 => self.repeated(c, op == "sum", var, args, body),
            // Σ_{n∈ℤ}・Π_{n∈ℕ}
            Expr::Op { op, args } if matches!(op.as_str(), "sumset" | "prodset") && args.len() == 3 => {
                let (Expr::Var(k), Expr::Cond(cond)) = (&args[0], &args[1]) else { return self.plain(c, e) };
                let from = match &**cond {
                    Formula::In(Expr::Var(v), SetE::Numbers('ℤ')) if v == k => Expr::Num(f64::NEG_INFINITY),
                    _ => return self.plain(c, e),
                };
                self.repeated(c, op == "sumset", k, &[from, Expr::Num(f64::INFINITY)], &args[2])
            }
            _ => self.plain(c, e),
        }
    }

    /// 和・積の記号の無い部分: 厳密な式にしてから展開する
    fn plain(&self, c: &mut Converter, e: &Expr) -> Result<Ser, Stop> {
        let t = c.integrand(self.var, e)?;
        series::expand(&t, self.var, &Map::Finite(Term::zero(), 1), &self.cap)
    }

    fn power(&self, s: &Ser, k: i64) -> Result<Ser, Stop> {
        let mut base = if k < 0 { series::s_recip(s, &self.cap)? } else { s.clone() };
        let (mut left, mut out) = (k.unsigned_abs(), self.one());
        while left > 0 {
            if left & 1 == 1 {
                out = series::s_mul(&out, &base, &self.cap);
            }
            left >>= 1;
            if left > 0 {
                base = series::s_mul(&base, &base, &self.cap);
            }
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
        }
        Ok(out)
    }

    /// $\sum_{k=a}^b$・$\prod_{k=a}^b$（端は ±∞ でもよい）
    fn repeated(&self, c: &mut Converter, sum: bool, k: &str, args: &[Expr], body: &Expr) -> Result<Ser, Stop> {
        let end = |c: &mut Converter, e: &Expr| -> Result<i64, Stop> { whole(&c.term(e)?).ok_or_else(|| nf("和・積の端が整数になりません")) };
        let (down, up) = (args[0].infinity_sign() == Some(-1), args[1].infinity_sign() == Some(1));
        // 番号がこの大きさを越えると、x^{n+1} まで効かない
        let far = if down || up { Some(self.reach(c, k, body)?) } else { None };
        let lo = if down { None } else { Some(end(c, &args[0])?) };
        let hi = if up { None } else { Some(end(c, &args[1])?) };
        let from = lo.unwrap_or_else(|| -far.unwrap_or(0).max(hi.map_or(0, |h| -h)));
        let to = hi.unwrap_or_else(|| far.unwrap_or(0).max(lo.unwrap_or(0)));
        if to - from > MAX_TERMS {
            return Err(nf("和・積の項が多すぎます"));
        }
        let item = |c: &mut Converter, i: i64| -> Result<Ser, Stop> { self.ser(c, &body.substitute(&|v: &str| (v == k).then(|| Expr::Num(i as f64)))) };
        let mut out = if sum { Ser::constant(Term::zero(), &self.cap) } else { self.one() };
        for i in from..=to {
            let s = item(c, i)?;
            out = if sum { series::s_add(&out, &s) } else { series::s_mul(&out, &s, &self.cap) };
        }
        // 越えた先の 3 項が効かないことを確かめる
        let mut beyond = Vec::new();
        if down {
            beyond.extend((1..=3).map(|j| from - j));
        }
        if up {
            beyond.extend((1..=3).map(|j| to + j));
        }
        for i in beyond {
            let s = item(c, i)?;
            let rest = if sum { s } else { series::s_add(&s, &series::s_neg(&self.one())) };
            if rest.lead().is_some() || rest.order < self.cap {
                return Err(nf("端が ∞ の和・積が、この番号までの係数で有限個の項に決まりません"));
            }
            out.order = out.order.min(self.cap.clone());
        }
        Ok(out)
    }

    /// 番号 k の絶対値がこれを越えると、k の入ったどの x のべきも指数が n を越える、という数
    fn reach(&self, c: &mut Converter, k: &str, body: &Expr) -> Result<i64, Stop> {
        let mut found = Vec::new();
        self.exponents(c, k, body, &mut found)?;
        if found.is_empty() {
            return Err(nf("端が ∞ の和・積で、番号の入った x のべきが見つかりません"));
        }
        let mut far = 0i64;
        for (e, v) in found {
            let t = c.integrand(k, &e)?;
            let p = super::poly::to_poly(&t, k).ok_or_else(|| nf("番号の入った指数が、多項式になりません"))?;
            let d = usize::try_from(p.deg()).unwrap_or(0);
            let lead = p.coefficient(d).to_f64().value();
            if d == 0 || lead == 0.0 {
                return Err(nf("番号の入った指数が、番号とともに大きくなりません"));
            }
            // v·e(k) = n の根の大きさの上界（コーシーの評価）
            let most = (0..d).map(|j| (p.coefficient(j).to_f64().value() - if j == 0 { self.n as f64 / v } else { 0.0 }).abs() / lead.abs()).fold(0.0f64, f64::max);
            // 高い次数では、根の大きさは係数の (d − j) 乗根の 2 倍以下（藤原の評価）のほうが小さい
            let tight = (0..d)
                .map(|j| 2.0 * ((p.coefficient(j).to_f64().value() - if j == 0 { self.n as f64 / v } else { 0.0 }).abs() / lead.abs()).powf(1.0 / (d - j) as f64))
                .fold(0.0f64, f64::max);
            let bound = (1.0 + most).min(tight + 1.0).ceil();
            if !(bound < MAX_TERMS as f64) {
                return Err(nf("和・積の項が多すぎます"));
            }
            far = far.max(bound as i64);
        }
        Ok(far)
    }

    /// 底に x が入り、指数に k が入ったべきの、指数と底の先頭の次数
    fn exponents(&self, c: &mut Converter, k: &str, e: &Expr, out: &mut Vec<(Expr, f64)>) -> Result<(), Stop> {
        if !e.uses_var(self.var) || !e.uses_var(k) {
            return Ok(());
        }
        match e {
            Expr::Bin(BinOp::Pow, a, p) if p.uses_var(k) && !a.uses_var(k) => {
                let v = self.ser(c, a)?.lead().map_or(0.0, |(e, _)| e.to_f64().value());
                if !(v > 0.0) {
                    return Err(nf("番号を指数にしたべきの底が、x → 0 で 0 に近づきません"));
                }
                out.push(((**p).clone(), v));
                Ok(())
            }
            Expr::Neg(a) => self.exponents(c, k, a, out),
            Expr::Bin(_, a, b) => {
                self.exponents(c, k, a, out)?;
                self.exponents(c, k, b, out)
            }
            Expr::Call(_, args) | Expr::Apply { args, .. } => args.iter().try_for_each(|a| self.exponents(c, k, a, out)),
            Expr::Binder { args, body, .. } => {
                args.iter().try_for_each(|a| self.exponents(c, k, a, out))?;
                self.exponents(c, k, body, out)
            }
            _ => Ok(()),
        }
    }
}

/// 数値の道・グラフのための値: 係数を式に戻す。中身に残る座標・文字は、文字のまま
pub(crate) fn expression(defs: &crate::expand::Defs, params: &crate::eval::Params, var: &str, n: &Expr, body: &Expr) -> Result<Expr, String> {
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    free.retain(|v| v != var && !params.contains_key(v) && defs.get(v).is_none());
    free.sort();
    free.dedup();
    let whole = Expr::Binder { op: "coef".into(), var: var.into(), args: vec![n.clone()], body: Box::new(body.clone()) };
    let (t, _) = super::with_work_limit(super::DEFAULT_WORK, || Converter::new(defs, params).with_letters(&free, &[], &whole));
    let t = t.map_err(|e| match e {
        Stop::NotFound(m) => format!("係数 [{var}^n] を取り出せません: {m}"),
        Stop::TimeUp => format!("係数 [{var}^n] の計算が大きすぎます（番号を小さくしてください）"),
        #[allow(unreachable_patterns)]
        _ => format!("係数 [{var}^n] を取り出せません"),
    })?;
    if let Some(q) = t.as_rat() {
        return Ok(Expr::Num(q.to_f64().value()));
    }
    let text = super::latex::to_engine(&t);
    crate::parser::parse(&text).map_err(|e| format!("内部エラー: 係数の式 {text} を読めません（{e}）"))
}



