//! べき級数を読む（文書 33 の TS4）: 行の中の $\sum_{k}^{\infty}$ を 1 つ見つけ、番号・変数・中心・収束円に分ける。
//! 係数を別の行の数列 $a_k$ で書いた級数は、式で決まる数列なら右辺に開き、漸化式なら比か一般項（どちらも無ければ項の並び）から決める。

use std::cell::RefCell;

use num_complex::Complex64 as C;

use crate::eval::Program;
use crate::exact::circle::{self, Circle, Part, Shape, Split};
use crate::exact::diff::subst;
use crate::exact::term::{pow, sub, Term};
use crate::exact::{ball, convert::Converter};
use crate::expand::{Def, Expander};
use crate::parser::{BinOp, Constant, Expr};

/// 漸化式の数列の項 $a_{k+s}$ の仮の名前の頭（`#term:a:1`）
const HELD: &str = "#term:";
/// 変数の実部・虚部の仮の名前
const RE: &str = "#re";
const IM: &str = "#im";
/// 行の式の中の級数の所
pub(super) const TOTAL: &str = "#total";
/// 数の並びから見積もるときの、項の数（式で書ける係数と、漸化式の係数）
const FAR: i64 = 4096;
const FAR_TERMS: i64 = 512;
/// 厳密値の計算の仕事の限り（[`crate::exact::power_series::of_body`] と同じ）
const WORK: u64 = 400_000;

/// 読んだべき級数
pub(crate) struct Series {
    /// 番号の始まり
    pub from: i64,
    /// 変数の文字
    pub letter: String,
    pub split: Split,
    pub circle: Option<Circle>,
    /// 式に $i$ か、実数でない中心があるか
    pub complex: bool,
    /// $\lvert z\rvert$ の級数か（条件では使う。絵は描かない）
    pub absolute: bool,
    /// スライダーで変わるか
    pub moving: bool,
    /// 項の式（番号は `var`、変数は `letter`）
    body: Expr,
    var: String,
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

/// 番号 `k` が動く、式で決まる数列の項 $a_k$ を、右辺の式にした中身（使っていなければ None）。漸化式の数列の項は残す
pub(crate) fn open_terms(body: &Expr, k: &str) -> Option<Expr> {
    let found = std::cell::Cell::new(false);
    let mut out = body.clone();
    for _ in 0..8 {
        found.set(false);
        let next = out.rewrite(&|e| {
            let Expr::Index { name, index } = e else { return None };
            if !index.uses_var(k) {
                return None;
            }
            let t = crate::expand::explicit_term(name, index)?;
            found.set(true);
            Some(t)
        });
        if !found.get() {
            break;
        }
        out = next;
    }
    (out != *body).then_some(out)
}

/// 番号 `k` が動く漸化式の数列の項を、仮の名前にした中身
fn hold_terms(x: &Expander, body: &Expr, k: &str) -> Expr {
    body.rewrite(&|e| match e {
        Expr::Index { name, index } if x.defs.seq(name).is_some() => match crate::expand::sequence_index(index, k) {
            Some((1, shift)) => Some(var(&format!("{HELD}{name}:{shift}"))),
            _ => None,
        },
        _ => None,
    })
}

/// 仮の名前の（数列の名前, 番号のずれ）
fn held(name: &str) -> Option<(&str, i64)> {
    let (name, shift) = name.strip_prefix(HELD)?.rsplit_once(':')?;
    Some((name, shift.parse().ok()?))
}

/// ∞ までの和の（番号の文字, 下の端, 中身）。部分和の極限 $\lim_{N\to\infty}\sum_{k=0}^{N}$ と書いたものも
pub(crate) fn endless(e: &Expr) -> Option<(&str, &Expr, &Expr)> {
    let sum = |e: &'_ Expr| -> bool { matches!(e, Expr::Binder { op, args, .. } if op == "sum" && args.len() == 2) };
    match e {
        Expr::Binder { var, args, body, .. } if sum(e) && args[1].infinity_sign() == Some(1) => Some((var, &args[0], body)),
        Expr::Binder { op, var: n, args, body } if matches!(op.as_str(), "lim" | "seqlim") && args.first().and_then(Expr::infinity_sign) == Some(1) => match &**body {
            Expr::Binder { var, args, body: inner, .. } if sum(body) && matches!(&args[1], Expr::Var(v) if v == n) && !inner.uses_var(n) => Some((var, &args[0], inner)),
            _ => None,
        },
        _ => None,
    }
}

/// 関数の呼び出し・名前だけの定義を開いた式（中に ∞ までの和があるものだけ）
fn opened(x: &Expander, e: &Expr, depth: usize) -> Expr {
    if depth == 0 {
        return e.clone();
    }
    let next = e.rewrite(&|e| {
        let (name, args): (&String, &[Expr]) = match e {
            Expr::Apply { name, primes: 0, args } => (name, args),
            Expr::Var(name) => (name, &[]),
            _ => return None,
        };
        let body = match x.defs.get(name)? {
            Def::Function { args: letters, body } if letters.len() == args.len() && !args.is_empty() && !x.defs.returns(name) => body.substitute(&|v| letters.iter().position(|l| l == v).map(|i| args[i].clone())),
            Def::Value(body) if args.is_empty() && !x.params.contains_key(name) => body.clone(),
            _ => return None,
        };
        let body = opened(x, &body, depth - 1);
        if sums(&body).is_empty() {
            return None;
        }
        crate::expand::note_used(name);
        Some(body)
    });
    next
}

/// 式の中の ∞ までの和（同じものは 1 つ）
fn sums(e: &Expr) -> Vec<Expr> {
    let out = RefCell::new(Vec::new());
    e.rewrite(&|e| {
        endless(e)?;
        let mut out = out.borrow_mut();
        if !out.contains(e) {
            out.push(e.clone());
        }
        // 中は見ない
        Some(e.clone())
    });
    out.into_inner()
}

/// 式の中のべき級数と、級数の所を [`TOTAL`] にした式
pub(crate) fn find(x: &mut Expander, e: &Expr, pictured: bool) -> Result<(Series, Expr), String> {
    let e = opened(x, e, 8);
    let all = sums(&e);
    let [one] = all.as_slice() else {
        return Err(if all.is_empty() { "∞ までの和 Σ のある行で使えます".into() } else { "∞ までの和が 2 つ以上あります。1 つずつ別の行に書いてください".to_string() });
    };
    let series = Series::of(x, one)?;
    if series.absolute && pictured {
        return Err("大きさ |…| の級数は、係数と z のべきに分けられません。中の級数 Σ a_n zⁿ の行で使ってください".into());
    }
    let outer = e.rewrite(&|e| (e == one).then(|| var(TOTAL)));
    Ok((series, outer))
}

/// 漸化式の数列 `name` の部分（番号の文字は `#k`）。`shift` は番号のずれ
fn recursive(x: &Expander, name: &str, shift: i64) -> Option<Vec<Part>> {
    let shifted = |p: Part| {
        // (k+s)! ≈ k! k^s
        let more = &p.s * crate::exact::num::Rat::from(crate::exact::num::Int::from(shift));
        Part { p: &p.p + more, ..p }
    };
    let (n, step, rule) = x.defs.seq(name)?.single_step()?;
    // a_{n+step} = ρ(n) a_{n+step−1}
    let before = RefCell::new(true);
    let body = rule.rewrite(&|e| match e {
        Expr::Index { name: m, index } => {
            if m != name || crate::expand::sequence_index(index, n) != Some((1, step - 1)) {
                before.replace(false);
            }
            Some(var("#a"))
        }
        _ => None,
    });
    let mut c = Converter::new(x.defs, x.params);
    if before.into_inner() && body.uses_var("#a") {
        // #k = n + step
        let at = sub(Term::Sym("#k".into()), Term::int(step));
        let t = c.term_with(vec![(n.to_string(), at), ("#a".into(), Term::Sym("#a".into()))], &body).ok()?;
        let ratio = crate::exact::diff::diff(&t, "#a").ok()?;
        if subst(&t, "#a", &Term::zero()).is_zero() && !crate::exact::circle::uses(&ratio, "#a") {
            if let Some(p) = circle::of_ratio(&ratio, "#k") {
                return Some(vec![shifted(p)]);
            }
        }
    }
    // 定数係数の線形の漸化式: 一般項
    let line = x.defs.views.lines().into_iter().find(|l| l.trim_start().starts_with(&format!("{}_(", super::super::written(name))))?.to_string();
    let found = crate::exact::recurrence::report(&line, x.params, WORK)?;
    let crate::exact::Outcome::Found(t) = found.outcome else { return None };
    Some(circle::parts(&subst(&t, n, &Term::Sym("#k".into())), "#k", &|_| None)?.into_iter().map(shifted).collect())
}

impl Series {
    /// ∞ までの和 `e` をべき級数として読む
    pub fn of(x: &mut Expander, e: &Expr) -> Result<Series, String> {
        let (k, lo, body) = endless(e).ok_or("∞ までの和 Σ のある行で使えます")?;
        let from = x.integer(lo, "Σ の範囲")?;
        let body = open_terms(body, k).unwrap_or_else(|| body.clone());
        let body = hold_terms(x, &body, k);
        let g = x.scalar(&body)?;
        let mut names = Vec::new();
        g.collect_vars(&mut names);
        let used: Vec<String> = names.iter().filter(|n| x.params.contains_key(*n)).cloned().collect();
        crate::expand::note_params(&used);
        names.retain(|n| n != k && !x.params.contains_key(n) && held(n).is_none());
        names.sort();
        names.dedup();
        let has_i = crate::parser::uses_i(&g);
        // x + iy だけを使う項は、1 つの文字 z の式
        let (g, letter) = match names.as_slice() {
            [one] => (g.clone(), one.clone()),
            [a, b] if a == "x" && b == "y" && has_i => {
                let z = Expr::Bin(BinOp::Sub, Box::new(var("z")), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(var("y")))));
                (g.substitute(&|v| (v == "x").then(|| z.clone())), "z".into())
            }
            [] => return Err("Σ の項に、変数（x・z など）がありません".into()),
            _ => return Err(format!("Σ の項に、変数が 2 つ以上あります（{}）", names.join("・"))),
        };
        let mut absolute = false;
        let shape = || format!("項を {letter} のべき a_{k}({letter} − c)^{k} の形に分けられません");
        let (read, _) = crate::exact::with_work_limit(WORK, || -> Option<(Split, Option<Circle>)> {
            let mut c = Converter::new(x.defs, x.params);
            let mut vars: Vec<(String, Term)> = [k, letter.as_str()].map(|v| (v.to_string(), Term::Sym(v.to_string()))).to_vec();
            let mut all = Vec::new();
            g.collect_vars(&mut all);
            vars.extend(all.into_iter().filter(|n| held(n).is_some() || n == "y" && letter == "z").map(|n| (n.clone(), Term::Sym(n))));
            let t = c.term_with(vars, &g).ok()?;
            if letter == "z" && has_i && names.len() == 2 && circle::uses(&t, "y") {
                return None;
            }
            let (t, sizes) = circle::without_abs(&t, &letter);
            absolute = sizes;
            circle::circle(&t, k, &letter, &|t| match t {
                Term::Sym(n) => held(n).and_then(|(n, s)| recursive(x, n, s)),
                _ => None,
            })
        });
        let (split, circle) = read.ok_or_else(shape)?;
        let circle = if absolute { circle.and_then(Circle::absolute) } else { circle };
        // 値の無い項（Σ_{n=0} xⁿ/n の n = 0）があれば、どの点でも和は無い
        if let Some(j) = (from..from.saturating_add(64)).find(|j| subst(&split.coefficient, "#k", &Term::int(*j)).has_division_by_zero()) {
            return Err(format!("{k} = {j} の項に値がありません（分母が 0）。始まりの番号を変えてください"));
        }
        let center = circle::complex(&split.center).ok_or_else(shape)?;
        let g = if names.len() == 2 { g.substitute(&|v| (v == "y").then_some(Expr::Num(0.0))) } else { g };
        let mut out = Series { from, letter, split, circle, complex: has_i || center.im != 0.0, absolute, moving: !used.is_empty(), body: g, var: k.to_string() };
        if out.circle.is_none() && !absolute {
            out.circle = Circle::seen(&out.split, &out.logs(x));
        }
        Ok(out)
    }

    /// 番号の文字
    pub fn index(&self) -> &str {
        &self.var
    }

    /// 中心
    pub fn center(&self) -> C {
        circle::complex(&self.split.center).unwrap_or_default()
    }

    /// 半径（分からなければ None）
    pub fn radius(&self) -> Option<f64> {
        self.circle.as_ref().map(Circle::value)
    }

    /// 番号 `n` の項の指数
    fn exponent(&self, n: i64) -> Option<i64> {
        match &self.split.shape {
            Shape::Steps { m, j } => m.checked_mul(n)?.checked_add(*j),
            Shape::Gaps(e) => {
                let v = circle::real(&subst(e, "#k", &Term::int(n)))?;
                (v.abs() < 1e12).then_some(v.round() as i64)
            }
        }
    }

    /// 仮の名前（漸化式の数列の項）の、番号ごとの値
    fn held_values(&self, x: &mut Expander, ks: &[f64]) -> (Vec<String>, Vec<Vec<f64>>) {
        let mut names = Vec::new();
        self.body.collect_vars(&mut names);
        names.retain(|n| held(n).is_some());
        let rows = names
            .iter()
            .map(|n| {
                let (name, shift) = held(n).unwrap_or_default();
                ks.iter()
                    .map(|k| {
                        let e = Expr::Index { name: name.into(), index: Box::new(Expr::Num(k + shift as f64)) };
                        crate::expand::isolated(|| x.scalar(&e)).ok().and_then(|v| x.constant_value(&v)).map_or(f64::NAN, |v| if v.im == 0.0 { v.re } else { f64::NAN })
                    })
                    .collect()
            })
            .collect();
        (names, rows)
    }

    /// 項の値 $t_k(z)$（番号ごと）
    fn terms_at(&self, x: &mut Expander, z: C, ks: &[f64]) -> Vec<C> {
        let (names, rows) = self.held_values(x, ks);
        let at = Expr::Bin(BinOp::Add, Box::new(var(RE)), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(var(IM)))));
        let body = self.body.substitute(&|v| (v == self.letter).then(|| if z.im == 0.0 { var(RE) } else { at.clone() }));
        let mut vars = vec![self.var.as_str(), RE, IM];
        vars.extend(names.iter().map(String::as_str));
        let bad = vec![C::new(f64::NAN, 0.0); ks.len()];
        let Ok(p) = Program::compile_with(&body, &vars, x.params) else { return bad };
        let (re, im) = (vec![z.re; ks.len()], vec![z.im; ks.len()]);
        let mut inputs: Vec<&[f64]> = vec![ks, &re, &im];
        inputs.extend(rows.iter().map(Vec::as_slice));
        let mut out = bad;
        p.eval_batch(&inputs, &mut out);
        out
    }

    /// 係数の大きさの対数の並び（0・値の無い項は除く）
    fn logs(&self, x: &mut Expander) -> Vec<(f64, f64)> {
        let mut names = Vec::new();
        self.body.collect_vars(&mut names);
        let far = if names.iter().any(|n| held(n).is_some()) { FAR_TERMS } else { FAR };
        let ks: Vec<f64> = (self.from.max(1)..=self.from.max(1) + far).map(|k| k as f64).collect();
        self.terms_at(x, self.center() + 1.0, &ks).into_iter().zip(ks).filter(|(v, _)| v.norm().is_finite() && v.norm() > 1e-290).map(|(v, k)| (k, v.norm().ln())).collect()
    }

    /// 変数を数 `v` にした、∞ までの和の式
    pub fn at(&self, v: f64) -> Expr {
        let body = self.body.substitute(&|n| (n == self.letter).then(|| Expr::Num(v)));
        Expr::Binder { op: "sum".into(), var: self.var.clone(), args: vec![Expr::Num(self.from as f64), Expr::Num(f64::INFINITY)], body: Box::new(body) }
    }

    /// はじめの `count` 項の（指数, 係数 × `scale`^指数）。$S_N=\sum u_kw^{e_k}$、$w=(z-a)/\text{scale}$
    pub fn units(&self, x: &mut Expander, count: usize, scale: f64) -> Vec<(i64, C)> {
        let ks: Vec<f64> = (self.from..self.from + count as i64).map(|k| k as f64).collect();
        let values = self.terms_at(x, self.center() + scale, &ks);
        values
            .into_iter()
            .zip(&ks)
            .map(|(v, k)| {
                let e = self.exponent(*k as i64).unwrap_or(0);
                // 途中であふれる項（n!/nⁿ の n > 170）は、桁数の限りの無い計算で
                let v = if v.re.is_finite() && v.im.is_finite() { v } else { self.long_value(*k as i64, e, scale).unwrap_or(v) };
                (e, v)
            })
            .collect()
    }

    fn long_value(&self, k: i64, e: i64, scale: f64) -> Option<C> {
        let (r, _) = crate::exact::with_work_limit(WORK, || {
            let unit = pow(Term::Num(crate::exact::num::rat_of_literal(scale)?), Term::int(e));
            let shape = match self.split.shape {
                Shape::Gaps(_) => pow(self.split.scale.clone(), Term::int(e)),
                Shape::Steps { .. } => Term::one(),
            };
            let c = subst(&self.split.coefficient, "#k", &Term::int(k));
            let v = [c, shape, unit].iter().try_fold(None::<ball::Ball>, |out, t| {
                let v = ball::value(t, 64).ok()?;
                Some(Some(out.map_or(v.clone(), |o| ball::mul(&o, &v))))
            })??;
            let (re, im) = v.to_f64();
            Some(C::new(re, im))
        });
        r.filter(|v| v.re.is_finite() && v.im.is_finite())
    }
}

/// 式に、番号 `k` が動く漸化式の数列の項があるか
fn has_recursive(x: &Expander, body: &Expr, k: &str) -> bool {
    let found = std::cell::Cell::new(false);
    body.rewrite(&|e| {
        if let Expr::Index { name, index } = e {
            found.set(found.get() || index.uses_var(k) && x.defs.seq(name).is_some());
        }
        None
    });
    found.get()
}

/// 係数が漸化式の数列のべき級数 $\sum a_nx^n$ を、はじめの項の和の式にする（収束する範囲の外は描かない）。その形でなければ None
pub(crate) fn recursive_sum(x: &mut Expander, k: &str, from: i64, body: &Expr) -> Result<Option<Expr>, String> {
    const TERMS: usize = 400;
    if !has_recursive(x, body, k) {
        return Ok(None);
    }
    let e = Expr::Binder { op: "sum".into(), var: k.into(), args: vec![Expr::Num(from as f64), Expr::Num(f64::INFINITY)], body: Box::new(body.clone()) };
    let Ok(series) = Series::of(x, &e) else { return Ok(None) };
    let Some(circle) = series.circle.as_ref().filter(|_| !series.complex && !series.absolute) else { return Ok(None) };
    let a = series.center().re;
    let r = circle.value();
    let finite = r.is_finite() && r > 0.0;
    let scale = if finite { r } else { 1.0 };
    let letter = if series.letter.starts_with('#') { "引数" } else { &series.letter };
    let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let moved = if a == 0.0 { var(&series.letter) } else { bin(BinOp::Sub, var(&series.letter), Expr::Num(a)) };
    let w = if scale == 1.0 { moved } else { bin(BinOp::Div, moved, Expr::Num(scale)) };
    let mut terms = Vec::new();
    for (e, u) in series.units(x, TERMS, scale) {
        if !(u.re.is_finite() && u.im == 0.0) {
            // 初項が無いなど: 今までの道の誤りに任せる
            if terms.is_empty() {
                return Ok(None);
            }
            break;
        }
        terms.push(bin(BinOp::Mul, Expr::Num(u.re), bin(BinOp::Pow, w.clone(), Expr::Num(e as f64))));
    }
    let count = terms.len();
    let says = format!("Σ の収束する範囲は {}{}", super::interval(letter, a, circle), if circle.proven { "" } else { "（係数の並びから数値で見たもの）" });
    crate::expand::add_note(&format!("{says}。{count} 項の和で描き、それで足りない端の近くは描いていません"));
    let guard = |e: Expr, m: Expr| Expr::Call(crate::functions::Func::Guard, vec![e, m]);
    let size = Expr::Call(crate::functions::Func::Abs, vec![w]);
    if !finite {
        let sum = crate::expand::balanced(terms, BinOp::Add);
        return Ok(Some(if r == 0.0 { guard(sum, Expr::Neg(Box::new(size))) } else { sum }));
    }
    let samples: Vec<f64> = (1..256).map(|i| a + r * (i as f64 / 128.0 - 1.0)).collect();
    let names = [series.letter.as_str()];
    let sum = Expander::divergence_guard(terms, k, from + count as i64 - 1, &names, &[samples], x.params, false);
    let edge = if circle.judge(0.0).0 == circle::Verdict::Converges { 1.0 + 1e-15 } else { 1.0 - 1e-15 };
    Ok(Some(guard(sum, bin(BinOp::Sub, Expr::Num(edge), size))))
}

/// 変数の無い級数が収束するか（証明できるときだけ）
pub(crate) fn settles(x: &mut Expander, e: &Expr) -> Option<bool> {
    let (k, lo, body) = endless(e)?;
    let from = x.integer(lo, "Σ の範囲").ok()?;
    let body = open_terms(body, k).unwrap_or_else(|| body.clone());
    let g = x.scalar(&hold_terms(x, &body, k)).ok()?;
    let mut names = Vec::new();
    g.collect_vars(&mut names);
    if names.iter().any(|n| n != k && !x.params.contains_key(n) && held(n).is_none()) {
        return None;
    }
    crate::expand::note_params(&names.iter().filter(|n| x.params.contains_key(*n)).cloned().collect::<Vec<_>>());
    // 値の無い項（1/0）があれば、和は無い
    let series = |c: &mut Converter| -> Option<Vec<Part>> {
        let mut vars = vec![(k.to_string(), Term::Sym("#k".into()))];
        vars.extend(names.iter().filter(|n| held(n).is_some()).map(|n| (n.clone(), Term::Sym(n.clone()))));
        let t = c.term_with(vars, &g).ok()?;
        let whole = (from..from + 64).all(|j| !subst(&t, "#k", &Term::int(j)).has_division_by_zero());
        whole.then(|| circle::parts(&t, "#k", &|t| if let Term::Sym(n) = t { held(n).and_then(|(n, s)| recursive(x, n, s)) } else { None }))?
    };
    let (parts, _) = crate::exact::with_work_limit(WORK, || series(&mut Converter::new(x.defs, x.params)));
    // (−1)ᵏ が分母にも入る項は、k の偶奇で分けて（検算 q11）
    let halves = || {
        let t = Converter::new(x.defs, x.params).term_with(vec![(k.to_string(), Term::Sym("#k".into()))], &g).ok()?;
        let whole = (from..from + 64).all(|j| !subst(&t, "#k", &Term::int(j)).has_division_by_zero());
        whole.then(|| crate::exact::growth_parts::paired(&t, "#k"))?
    };
    parts.and_then(|p| circle::settles(&p)).or_else(|| crate::exact::with_work_limit(WORK, halves).0)
}

/// 番号 `k` の式を、数列の項を開いて約分した式（変わらなければ None）
pub(crate) fn reduced(x: &Expander, body: &Expr, k: &str) -> Option<Expr> {
    let e = open_terms(body, k).unwrap_or_else(|| body.clone());
    let (t, _) = crate::exact::with_work_limit(WORK, || Converter::new(x.defs, x.params).term_with(vec![(k.into(), Term::Sym("n".into()))], &e).ok());
    let out = crate::parser::parse(&crate::exact::latex::to_engine(&t?)).ok()?;
    let out = out.substitute(&|v| (v == "n").then(|| var(k)));
    (out != *body && !has_recursive(x, &e, k)).then_some(out)
}

/// 番号の式の、∞ での極限（約分した式が、有理関数か、決まった速さの部分 1 つのとき）
pub(crate) fn tail_value(x: &Expander, k: &str, args: &[Expr], body: &Expr) -> Option<f64> {
    if args.len() != 1 || args[0].infinity_sign() != Some(1) {
        return None;
    }
    let e = open_terms(body, k).unwrap_or_else(|| body.clone());
    // √[k]{|c_k|} の値は上極限。0 の項が続いて現れる列（|sin(kπ/2)|^{1/k}）では、極限ではない
    if let Some(v) = root_value(x, &e, k) {
        let at = |j: u32| {
            let e = crate::expand::isolated(|| Expander::new(x.defs, x.params).scalar(&body.substitute(&|n| (n == k).then(|| Expr::Num(j.into())))).ok())?;
            crate::expand::numbers(&[e], x.params)?.first().copied()
        };
// sin(11π) のような丸めの 0 は、根を取ると 0.2 ほどになるので、根を取る前の大きさで見る
        let vanishes = |j: u32| at(j).is_none_or(|w| (w.abs() / v.abs()).powi(j as i32) < 1e-13);
        return (v == 0.0 || !(4..=64).any(vanishes)).then_some(v);
    }
    let (t, _) = crate::exact::with_work_limit(WORK, || Converter::new(x.defs, x.params).term_with(vec![(k.into(), Term::Sym("#k".into()))], &e).ok());
    settled_limit(&t?)
}

/// 番号 `#k` → ∞ の有限の極限。有理関数・数と、その絶対値・決まったべき・積だけ
fn settled_limit(t: &Term) -> Option<f64> {
    if !circle::uses(t, "#k") {
        return circle::real(t);
    }
    if let Some((n, d)) = crate::exact::poly::to_rational(t, "#k") {
        return match n.deg().cmp(&d.deg()) {
            std::cmp::Ordering::Less => Some(0.0),
            std::cmp::Ordering::Equal => Some((n.0.last()?.clone() / d.0.last()?).to_f64().value()),
            std::cmp::Ordering::Greater => None,
        };
    }
    let v = match t {
        // |c·R(k)|（c は複素数でもよい）
        Term::Fn(crate::functions::Func::Abs, v) if v.len() == 1 => match &v[0] {
            Term::Mul(fs) => {
                let (fixed, moving): (Vec<Term>, Vec<Term>) = fs.iter().cloned().partition(|f| !circle::uses(f, "#k"));
                circle::complex(&crate::exact::term::mul(fixed))?.norm() * settled_limit(&crate::exact::term::mul(moving))?.abs()
            }
            f => settled_limit(f)?.abs(),
        },
        Term::Mul(v) => v.iter().map(settled_limit).product::<Option<f64>>()?,
        // 底の極限が正なら、べきは連続
        Term::Pow(b, e) if !circle::uses(e, "#k") => settled_limit(b).filter(|b| *b > 0.0)?.powf(circle::real(e)?),
        _ => return None,
    };
    v.is_finite().then_some(v)
}

/// $\limsup\lvert c_k\rvert^{1/k}$ の中身 `body`（$k$ 乗根・$1/k$ 乗）の値。$c_k$ を部分に分けられるときだけ
pub(crate) fn root_value(x: &Expander, body: &Expr, k: &str) -> Option<f64> {
    use crate::functions::Func;
    let own = |e: &Expr| matches!(e, Expr::Var(v) if v == k);
    let inner = match body {
        Expr::Call(Func::Surd, v) if v.len() == 2 && own(&v[1]) => &v[0],
        Expr::Bin(BinOp::Pow, c, e) if matches!(&**e, Expr::Bin(BinOp::Div, a, b) if **a == Expr::Num(1.0) && own(b)) => &**c,
        _ => return None,
    };
    let inner = if let Expr::Call(Func::Abs, v) = inner { &v[0] } else { inner };
    let e = hold_terms(x, &open_terms(inner, k).unwrap_or_else(|| inner.clone()), k);
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let (parts, _) = crate::exact::with_work_limit(WORK, || {
        let mut vars = vec![(k.to_string(), Term::Sym("#k".into()))];
        vars.extend(names.iter().filter(|n| held(n).is_some()).map(|n| (n.clone(), Term::Sym(n.clone()))));
        let t = Converter::new(x.defs, x.params).term_with(vars, &e).ok()?;
        circle::parts(&t, "#k", &|t| if let Term::Sym(n) = t { held(n).and_then(|(n, s)| recursive(x, n, s)) } else { None })
    });
    circle::root(&parts?)
}
