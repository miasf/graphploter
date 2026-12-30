//! 数列のノルム $\lVert a\rVert_p$・$\lVert a\rVert_\infty$ と、空間 $\ell^p$・$c_0$・$c_{00}$ への所属。
//!
//! 級数の収束は、有限個の項の和からでなく、一般項の式から決める:
//! 1. $\sum\rho^nR(n)$ の形なら、公比と次数の差
//! 2. ほかは厳密な極限で、隣の項との比・ラーベの判定・$n\ln n$ との比べ
//!
//! 値は閉じた形があれば式のまま、無ければ級数の文にして今までの道（[`crate::exact::infinite_sum`]・無限和の値）に渡す

use crate::exact::commands;
use crate::exact::infinite_sum::infinite_sum;
use crate::exact::latex::to_engine;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::num::{self, Int, Rat};
use crate::exact::term::{add, call, mul, pow, sub, Term};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::split_outside;

use super::coef::{Coef, Growth};
use super::read::{said, Kind, Scope, Val, World};
use super::seq::{absolute, Banded, Seq, Verdict};
use super::{number_same, say, Out, Picture, Shown};

/// ノルムの指数
#[derive(Debug, Clone, PartialEq)]
enum Power {
    /// 0 より大きい分数
    Of(Rat),
    Sup,
}

/// 指数の文（整数なら上付き）
fn raised(p: &Rat) -> String {
    super::coef::small(p).map_or_else(|| format!("^({})", super::fun::fraction(p)), super::fun::raised)
}

/// ノルムの値
enum Size {
    /// 閉じた形
    Exact(Term),
    Infinite,
    /// 有限と分かっているが、閉じた形が無い（計算する文）
    Written(String),
}

fn n() -> Term {
    Term::Sym("n".into())
}

fn far(t: &Term) -> Option<Lim> {
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 2, || limit(t, "n", &Point::PlusInf, 0)).0.ok()
}

fn sign_at(l: &Lim, c: i64) -> Option<i32> {
    match l {
        Lim::PlusInf => Some(1),
        Lim::MinusInf => Some(-1),
        Lim::Value(v) => {
            let d = commands::expand(&sub(v.clone(), Term::int(c)));
            if d.is_zero() {
                return Some(0);
            }
            say::number(&d).filter(|v| v.abs() > 1e-12).map(|v| if v > 0.0 { 1 } else { -1 })
        }
    }
}

/// 絶対値の、上からの押さえ（振動する因子 sin・cos を 1 に）
fn above(t: &Term, from: i64) -> Option<Term> {
    match t {
        Term::Mul(v) => v.iter().map(|x| above(x, from)).collect::<Option<Vec<_>>>().map(mul),
        Term::Fn(Func::Sin | Func::Cos, _) => Some(Term::one()),
        Term::Pow(b, e) if matches!(&**b, Term::Fn(Func::Sin | Func::Cos, _)) && e.as_rat().is_some_and(|r| num::sign(r) > 0) => Some(Term::one()),
        t => absolute(t, from),
    }
}

/// $\sum t(n)^p$ が収束するか（t は 0 以上）
fn summable(t: &Term, p: &Rat) -> Option<bool> {
    if t.is_zero() {
        return Some(true);
    }
    if let Some(b) = Coef::read(t, "n").and_then(|c| c.summable(p)) {
        return Some(b);
    }
    let own = pow(t.clone(), Term::Num(p.clone()));
    let next = crate::exact::diff::subst_checked(&own, "n", &add(vec![n(), Term::int(1)])).ok()?;
    let ratio = mul(vec![next, pow(own.clone(), Term::int(-1))]);
    match sign_at(&far(&ratio)?, 1)? {
        1 => return Some(false),
        -1 => return Some(true),
        _ => {}
    }
    // ラーベ: n(1 − a_{n+1}/a_n) の極限が 1 より大きければ収束、小さければ発散
    let raabe = mul(vec![n(), sub(Term::one(), ratio)]);
    match far(&raabe).and_then(|l| sign_at(&l, 1)) {
        Some(1) => return Some(true),
        Some(-1) => return Some(false),
        _ => {}
    }
    // 1/n・1/(n ln n)・1/(n (ln n)^{3/2}) と比べる
    let ln = call(Func::Ln, vec![n()]);
    let against = |k: Term| far(&mul(vec![own.clone(), n(), pow(ln.clone(), k)]));
    if against(Term::zero()).and_then(|l| sign_at(&l, 0)) == Some(1) || against(Term::one()).and_then(|l| sign_at(&l, 0)) == Some(1) {
        return Some(false);
    }
    matches!(against(Term::rat(3, 2))?, Lim::Value(_)).then_some(true)
}

/// 数列が $\ell^p$ に入るか
fn member(s: &Seq, p: &Power) -> Option<bool> {
    match p {
        Power::Of(p) => {
            if let Some(t) = absolute(&s.tail, s.from()) {
                return summable(&t, p);
            }
            if let Some(b) = Coef::read(&s.tail, "n").and_then(|c| c.summable(p)) {
                return Some(b);
            }
            (summable(&above(&s.tail, s.from())?, p) == Some(true)).then_some(true)
        }
        Power::Sup => {
            if let Some(g) = Coef::read(&s.tail, "n").and_then(|c| c.growth()) {
                return Some(g != Growth::Unbounded);
            }
            match absolute(&s.tail, s.from()).and_then(|t| far(&t)) {
                Some(Lim::Value(_)) => return Some(true),
                Some(_) => return Some(false),
                None => {}
            }
            matches!(far(&above(&s.tail, s.from())?)?, Lim::Value(_)).then_some(true)
        }
    }
}

/// 0 に近づくか
fn vanishing(s: &Seq) -> Option<bool> {
    if let Some(g) = Coef::read(&s.tail, "n").and_then(|c| c.growth()) {
        return Some(g == Growth::Vanishes);
    }
    let zero = |l: Lim| sign_at(&l, 0).map(|s| s == 0);
    if let Some(b) = absolute(&s.tail, s.from()).and_then(|t| far(&t)).and_then(zero) {
        return Some(b);
    }
    (zero(far(&above(&s.tail, s.from())?)?) == Some(true)).then_some(true)
}

/// 有限個の項だけが 0 でないか
fn finite(s: &Seq) -> Option<bool> {
    if s.tail.is_zero() {
        return Some(true);
    }
    match Coef::read(&s.tail, "n") {
        Some(c) if c.is_zero() => Some(true),
        // 1 つおきに 0 でも、0 でない項は終わりなくある
        Some(_) => Some(false),
        None => absolute(&s.tail, s.from()).and_then(|t| far(&t)).and_then(|l| sign_at(&l, 0)).filter(|s| *s != 0).map(|_| false),
    }
}

/// $\sup_{n\ge from}t(n)$（t は 0 以上で、有界と分かっているもの）: ある番号から先でずっと増える・減ることを示し、その前は 1 つずつ
fn supremum(t: &Term, from: i64) -> Option<Term> {
    let step = crate::exact::diff::subst_checked(t, "n", &add(vec![n(), Term::int(1)])).ok()?;
    let step = Coef::read(&sub(step, t.clone()), "n")?;
    let at = |k: i64| crate::exact::diff::subst_checked(t, "n", &Term::int(k)).ok();
    if step.is_zero() {
        return at(from);
    }
    let (turn, sign) = (from..from + 60).find_map(|k| step.steady_sign(k).map(|s| (k, s)))?;
    let mut best: Vec<Term> = (from..=turn).map(at).collect::<Option<_>>()?;
    if sign > 0 {
        match far(t)? {
            Lim::Value(v) => best.push(v),
            _ => return None,
        }
    }
    let mut out = best.pop()?;
    for b in best {
        if say::number(&b)? > say::number(&out)? {
            out = b;
        }
    }
    Some(out)
}

/// $\sum_{n\ge from}c\,n^{-s}$（s は 1 より大きい分数）
fn zeta(t: &Term, from: i64) -> Option<Term> {
    let (c, rest) = crate::exact::term::split_coeff(t);
    let Term::Pow(b, e) = &rest else { return None };
    let s = -e.as_rat()?.clone();
    if **b != n() || s <= Rat::ONE || from < 1 || from > 50 {
        return None;
    }
    let first = (1..from).map(|k| mul(vec![Term::int(-1), pow(Term::int(k), Term::Num(-s.clone()))]));
    Some(mul(vec![Term::Num(c), add(first.chain([call(Func::Zeta, vec![Term::Num(s.clone())])]).collect())]))
}

fn size(s: &Seq, p: &Power) -> Result<Size, String> {
    const OPEN: &str = "級数が収束するか、この式では決められません";
    match member(s, p) {
        None => return Err(OPEN.into()),
        Some(false) => return Ok(Size::Infinite),
        Some(true) => {}
    }
    let from = s.from();
    let whole = |t: &Term| -> Result<Term, String> {
        match say::number(t) {
            Some(v) if v < 0.0 => Ok(mul(vec![Term::int(-1), t.clone()])),
            Some(_) => Ok(t.clone()),
            None => Err("項の値が決まりません".into()),
        }
    };
    let heads: Vec<Term> = s.head.iter().map(whole).collect::<Result<_, _>>()?;
    match p {
        Power::Sup => {
            if let Some(v) = absolute(&s.tail, from).and_then(|t| supremum(&t, from)) {
                let mut best = v;
                for h in &heads {
                    if say::number(h).zip(say::number(&best)).is_some_and(|(a, b)| a > b) {
                        best = h.clone();
                    }
                }
                return Ok(Size::Exact(best));
            }
            // ほかの形は、上限の道（文書 33）で
            let tail = if s.tail.is_zero() { "0".to_string() } else { format!("@sup(n∈ℤ∩[{from},∞)) abs({})", to_engine(&s.tail)) };
            if heads.is_empty() {
                return Ok(Size::Written(format!("({tail})")));
            }
            let texts: Vec<String> = heads.iter().map(to_engine).chain([tail]).collect();
            Ok(Size::Written(format!("max({})", texts.join(","))))
        }
        Power::Of(p) => {
            let e = Term::Num(p.clone());
            // 偶数乗なら、符号は関係ない
            let even = num::as_int(p).is_some_and(|k| (k % Int::from(2)).is_zero());
            let t = if even { Some(pow(s.tail.clone(), e.clone())) } else { absolute(&s.tail, from).map(|t| pow(t, e.clone())) };
            let first = add(heads.iter().map(|t| pow(t.clone(), e.clone())).collect());
            let root = Term::Num(Rat::ONE / p.clone());
            if let Some(t) = t {
                let t = crate::exact::assume::refine(&commands::expand(&t), &super::seq::index());
                if let Some(v) = zeta(&t, from) {
                    return Ok(Size::Exact(pow(commands::expand(&add(vec![first, v])), root)));
                }
                if let Ok(v) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || infinite_sum(&t, "n", &Int::from(from))).0 {
                    return Ok(Size::Exact(pow(commands::expand(&add(vec![first, v])), root)));
                }
            }
            Ok(Size::Written(format!("({}+@sum(n,{from},∞) (abs({})^({})))^({})", to_engine(&first), to_engine(&s.tail), to_engine(&e), to_engine(&root))))
        }
    }
}

impl World<'_> {
    /// ノルム・所属の行
    pub(super) fn norm_row(&self, line: &str) -> Result<Option<Out>, String> {
        if let Some(out) = self.member_row(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.operator_norm(line)? {
            return Ok(Some(out));
        }
        if !line.contains("@lpnorm(") {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let mut found: Vec<(usize, usize, Seq, Power, String)> = Vec::new();
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "lpnorm") {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, end);
            let [e, p] = args.as_slice() else { return Ok(None) };
            // 数列の式でなければ、今までの道（関数の L^p）
            if !self.sequence_like(e) {
                return Ok(None);
            }
            let v = match self.expr(e, &[]).map(|x| self.value(&x, &Scope::new(Kind::Seq))) {
                Some(Ok(Val::Seq(v))) => v,
                Some(Err(h)) => return Err(said(h)),
                _ => return Ok(None),
            };
            let Some(p) = self.power(p) else { return Err("ℓᵖ の p は、0 より大きい数か ∞ にしてください".into()) };
            found.push((s.start(k), s.end(end), v, p, e.clone()));
        }
        if found.is_empty() {
            return Ok(None);
        }
        if found.iter().any(|f| !f.2.names().is_empty()) {
            return self.lengths(line, &found).map(Some);
        }
        let name = |p: &Power| match p {
            Power::Sup => "ℓ^∞".to_string(),
            Power::Of(p) => format!("ℓ{}", raised(p)),
        };
        let only = found.len() == 1 && s.chars(0, found[0].0).trim().is_empty() && s.chars(found[0].1, s.len()).trim().is_empty();
        let sizes = found.iter().map(|f| size(&f.2, &f.3)).collect::<Result<Vec<_>, _>>()?;
        let mut notes: Vec<String> = Vec::new();
        for f in &found {
            let t = match &f.3 {
                Power::Sup => "数列のノルム ‖a‖_∞ = sup |aₙ|".to_string(),
                Power::Of(p) if *p == Rat::ONE => "数列のノルム ‖a‖₁ = Σ |aₙ|".into(),
                Power::Of(p) => format!("数列のノルム ‖a‖_p = (Σ |aₙ|^p)^(1/p)、p = {}", super::fun::fraction(p)),
            };
            let t = format!("{t}（n は {} から）", self.start);
            if !notes.contains(&t) {
                notes.push(t);
            }
        }
        if let Some(k) = sizes.iter().position(|z| matches!(z, Size::Infinite)) {
            let f = &found[k];
            let own = say::tidy(&f.4);
            let why = format!("{own} の級数が発散するので、{own} は {} に入りません", name(&f.3));
            let why = if f.3 == Power::Sup { format!("{own} の項がいくらでも大きくなるので、{own} は {} に入りません", name(&f.3)) } else { why };
            if only {
                return Ok(Some(Out::Shown(Shown { kind: format!("ノルムは ∞（{why}）"), notes, ..Shown::default() })));
            }
            // ‖a‖ = 数・‖a‖ < ∞
            let rest = format!("{}{}", s.chars(0, f.0), s.chars(f.1, s.len()));
            let rest = rest.trim();
            if found.len() == 1 && (rest.starts_with('=') || rest.starts_with('<')) && !rest.contains("=∞") {
                return Ok(Some(Out::Shown(Shown { kind: format!("成り立たない（偽）。左辺は ∞（{why}）"), notes, ..Shown::default() })));
            }
            return Err(format!("ノルムが ∞ です（{why}）"));
        }
        let finite = |rest: &str| rest.replace(' ', "") == "<∞";
        if found.len() == 1 && finite(&format!("{}{}", s.chars(0, found[0].0), s.chars(found[0].1, s.len()))) {
            return Ok(Some(Out::Shown(Shown { kind: "成り立つ（真）。級数が収束する".into(), notes, ..Shown::default() })));
        }
        let (mut out, mut at) = (String::new(), 0);
        for (f, z) in found.iter().zip(&sizes) {
            out.push_str(&s.chars(at, f.0));
            out.push_str(&match z {
                Size::Exact(t) => format!("({})", to_engine(t)),
                Size::Written(t) => t.clone(),
                Size::Infinite => String::new(),
            });
            at = f.1;
        }
        out.push_str(&s.chars(at, s.len()));
        // 全部が閉じた形の等式は、近い値でなく、式のまま比べる
        if sizes.iter().all(|z| matches!(z, Size::Exact(_))) {
            if let Some((e, rels)) = self.chain(&out, &[]) {
                if let ([l, r], [crate::parser::Rel::Eq]) = (e.as_slice(), rels.as_slice()) {
                    if let (Ok(Val::Num(l)), Ok(Val::Num(r))) = (self.value(l, &Scope::new(Kind::Seq)), self.value(r, &Scope::new(Kind::Seq))) {
                        let show = |t: &Term| crate::exact::plain::text(t).unwrap_or_else(|| say::number(t).map_or_else(|| "式".into(), |v| format!("{v:.6}…")));
                        if let Some(same) = number_same(&l, &r) {
                            let kind = if same { format!("成り立つ（真）。左右とも {}", show(&l)) } else { format!("成り立たない（偽）。左 {}・右 {}", show(&l), show(&r)) };
                            return Ok(Some(Out::Shown(Shown { kind, notes, ..Shown::default() })));
                        }
                    }
                }
            }
        }
        Ok(Some(Out::Text(out, notes)))
    }

    /// 作用素のノルム $\\lVert S\\rVert$（$\\ell^2$ の上。帯が 1 本のときは、係数の大きさの上限）
    fn operator_norm(&self, line: &str) -> Result<Option<Out>, String> {
        if !line.contains("@norm(") || !self.operators(line).contains(&Kind::Seq) {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm") || s.start(k) < from {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let inner = s.chars(s.end(k + 1), s.start(end));
            let Some(e) = self.expr(&inner, &[]) else { return Ok(None) };
            let v = self.value(&e, &Scope::new(Kind::Seq)).map_err(said)?;
            let text = match v {
                // 数列の長さは、ふつうの長さ（ℓ²）
                Val::Seq(_) => format!("@lpnorm({inner},2)"),
                Val::Op(o) => {
                    let Val::Seq(m) = self.shape(&o, Kind::Seq).map_err(said)? else { return Ok(None) };
                    let b = m.banded("a").ok_or("この作用素のノルムは、式で決められません")?;
                    if b.bounded() == Some(false) {
                        return Ok(Some(Out::Shown(Shown { kind: "ノルムは ∞（ℓ² で有界でない）".into(), ..Shown::default() })));
                    }
                    let size = b.single().and_then(|(_, c)| supremum(&absolute(&c.term("n"), b.from())?, b.from()));
                    to_engine(&size.ok_or("作用素のノルムは、1 本の斜めの帯の作用素（ずらし・対角）だけ計算できます")?)
                }
                _ => return Ok(None),
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&text);
            from = s.end(end);
        }
        out.push_str(&s.chars(from, s.len()));
        if from == 0 {
            return Ok(None);
        }
        if out.contains("@lpnorm(") {
            return self.norm_row(&out);
        }
        Ok(Some(Out::Text(out, vec!["作用素のノルム: ℓ² の長さ 1 の数列の像の、長さの上限".into()])))
    }

    /// 決まった数列どうしの内積 $\langle a,b\rangle=\sum a_nb_n$ を、値か級数の文に
    pub(super) fn product_row(&self, line: &str) -> Result<Option<Out>, String> {
        if !line.contains("@dot(") {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "dot") || s.start(k) < from {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, end);
            let mut both = Vec::new();
            for a in &args {
                if !self.sequence_like(a) {
                    return Ok(None);
                }
                match self.expr(a, &[]).map(|x| self.value(&x, &Scope::new(Kind::Seq))) {
                    Some(Ok(Val::Seq(v))) if v.names().is_empty() => both.push(v),
                    _ => return Ok(None),
                }
            }
            let [a, b] = both.as_slice() else { return Ok(None) };
            self.plain_sum()?;
            let v = a.zip(b, &|x, y| mul(vec![x, y]))?;
            let first = add(v.head.clone());
            let sum = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || infinite_sum(&crate::exact::assume::refine(&v.tail, &super::seq::index()), "n", &Int::from(v.from()))).0;
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&match sum {
                Ok(t) => format!("({})", to_engine(&commands::expand(&add(vec![first, t])))),
                Err(crate::exact::Stop::NotExist(_)) => return Err("内積の級数 Σ aₙbₙ が発散します".into()),
                Err(_) => format!("({}+@sum(n,{},∞) ({}))", to_engine(&first), v.from(), to_engine(&v.tail)),
            });
            from = s.end(end);
        }
        if from == 0 {
            return Ok(None);
        }
        out.push_str(&s.chars(from, s.len()));
        Ok(Some(Out::Text(out, vec![format!("数列の内積 ⟨a, b⟩ = Σ aₙbₙ（n は {} から）", self.start)])))
    }

    /// 数列の名前・数列の作用素を使う式か
    fn sequence_like(&self, text: &str) -> bool {
        let names = Scan::new(text).map(|s| s.names()).unwrap_or_default();
        names.iter().any(|n| self.seqs.contains_key(n)) || self.operators(text).contains(&Kind::Seq) || names.len() == 1 && names[0].chars().count() == 1 && !self.knows(&names[0]) && self.rules.values().any(|r| r.kind == Kind::Seq)
    }

    fn power(&self, text: &str) -> Option<Power> {
        let t = text.trim();
        let t = t.strip_prefix("{ell}").map_or(t, str::trim).trim_start_matches('^').trim();
        if t.trim_matches(|c| c == '(' || c == ')') == "∞" {
            return Some(Power::Sup);
        }
        let Val::Num(p) = self.value(&self.expr(t, &[])?, &Scope::new(Kind::Seq)).ok()? else { return None };
        let p = p.as_rat()?.clone();
        (num::sign(&p) > 0).then_some(Power::Of(p))
    }

    /// `a∈ℓ²`・`a∈c₀`
    fn member_row(&self, line: &str) -> Result<Option<Out>, String> {
        let (sign, positive) = if line.contains('∈') { ('∈', true) } else { ('∉', false) };
        let Some(v) = split_outside(line, sign).filter(|v| v.len() == 2) else { return Ok(None) };
        let (left, right) = (v[0].text.trim(), v[1].text.trim());
        let space = right.strip_suffix("(ℕ)").unwrap_or(right).trim();
        enum Room {
            Ell(Power),
            Zero,
            Few,
        }
        let room = if space.starts_with("{ell}") && !self.knows("ell") && !self.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == "{ell}")) {
            match self.power(space) {
                _ if space.contains(['∩', '∪', '∖']) => return Err("数列の空間は、1 行に 1 つずつ書いてください（a ∈ ℓ² と a ∈ c₀ の 2 行に）".into()),
                Some(p) => Room::Ell(p),
                None => return Err("ℓᵖ の p は、0 より大きい数か ∞ にしてください".into()),
            }
        } else {
            match space.replace(['(', ')'], "").as_str() {
                "c_0" if !self.knows("c0") => Room::Zero,
                "c_00" if !self.knows("c00") => Room::Few,
                _ => return Ok(None),
            }
        };
        if left.starts_with('@') {
            return Ok(None);
        }
        let Some(e) = self.expr(left, &[]) else { return Ok(None) };
        let general = !self.params.contains_key("n") && crate::generic::uses(left, "n");
        let s = match if general { self.row_sequence(&e).map(Val::Seq) } else { self.value(&e, &Scope::new(Kind::Seq)) }.map_err(said)? {
            Val::Seq(s) => s,
            _ => return Err("左辺が、終わりの無い数列ではありません".into()),
        };
        if let Some(n) = s.names().first() {
            let shown = crate::expand::screen_name(n);
            return Err(if self.recursive(n) { format!("漸化式で決めた数列は、まだ調べられません（一般項の行 {shown}_n = … があれば決まります）") } else { format!("数列 {shown} が決まっていません（{shown}_n = … の行を足してください）") });
        }
        let own = say::tidy(left);
        let (answer, name, why) = match &room {
            Room::Ell(p) => {
                let why = match p {
                    Power::Sup => ["項の大きさに上限がある", "項の大きさに上限が無い"],
                    Power::Of(_) => ["Σ |項|^p が収束する", "Σ |項|^p が発散する"],
                };
                let text = match p {
                    Power::Sup => "ℓ^∞ ".into(),
                    Power::Of(p) => format!("ℓ{} ", raised(p)),
                };
                let why = why.map(|w| if let Power::Of(p) = p { w.replace("^p", &if *p == Rat::ONE { String::new() } else { raised(p) }) } else { w.into() });
                (member(&s, p), text, why)
            }
            Room::Zero => (vanishing(&s), "c₀（0 に近づく数列の空間）".into(), ["項が 0 に近づく".to_string(), "項が 0 に近づかない".into()]),
            Room::Few => (finite(&s), "c₀₀（有限個の項だけが 0 でない数列の空間）".into(), ["ある番号から先がすべて 0".to_string(), "0 でない項が、終わりなくある".into()]),
        };
        let kind = match answer {
            None => "真か偽か、この方法では決められません".to_string(),
            Some(b) => {
                let verdict = if b == positive { "成り立つ（真）" } else { "成り立たない（偽）" };
                format!("{verdict}。{own} は {name}に{}（{}）", if b { "入る" } else { "入らない" }, why[usize::from(!b)])
            }
        };
        // ℓᵖ なら、足し合わせる |項|ᵖ の棒
        let picture = say::values(&s).map(|v| {
            let (own, v) = match &room {
                Room::Ell(Power::Of(p)) => {
                    let e = p.to_f64().value();
                    (format!("足し合わせる |項|{}", if *p == Rat::ONE { String::new() } else { raised(p) }), v.iter().map(|x| x.abs().powf(e)).collect())
                }
                _ => (own, v),
            };
            Picture::Terms { start: s.start, series: vec![(own, v)] }
        });
        Ok(Some(Out::Shown(Shown { kind, notes: say::general(&s).into_iter().collect(), picture, ..Shown::default() })))
    }

    /// 決まっていない数列の長さの等式 $\lVert S(a)\rVert_2=\lVert a\rVert_2$
    fn lengths(&self, line: &str, found: &[(usize, usize, Seq, Power, String)]) -> Result<Out, String> {
        const SHAPE: &str = "決まっていない数列のノルムは、‖T(a)‖ = ‖a‖ の形の等式だけ読めます（値を出すなら、a_n = … の行を足してください）";
        let [a, b] = found else { return Err(SHAPE.into()) };
        let bare: String = {
            let cs: Vec<char> = line.chars().collect();
            cs[..a.0].iter().chain(&cs[a.1..b.0]).chain(&cs[b.1..]).filter(|c| **c != ' ').collect()
        };
        if bare != "=" || a.3 != b.3 {
            return Err(SHAPE.into());
        }
        let names: Vec<String> = a.2.names().union(&b.2.names()).cloned().collect();
        let [name] = names.as_slice() else { return Err(SHAPE.into()) };
        let shown = crate::expand::screen_name(name);
        let truth = |t: bool, why: String| Out::Shown(Shown { kind: format!("{}。{why}", if t { "成り立つ（真）" } else { "成り立たない（偽）" }), ..Shown::default() });
        let (Some(p), Some(q)) = (a.2.banded(name), b.2.banded(name)) else { return Err("この作用素の長さは、式で比べられません".into()) };
        // e_k の長さが違えば偽
        for k in self.start..self.start + 8 {
            let column = |m: &Banded| -> Option<Term> {
                let low = m.tail.keys().next().copied().unwrap_or(0);
                let v: Vec<Term> = (m.start..=m.from().max(k - low) + 1).map(|n| m.entry(n, k).map(|r| Term::Num(if num::sign(&r) < 0 { -r } else { r }))).collect::<Option<_>>()?;
                Some(match &a.3 {
                    Power::Sup => v.into_iter().max_by(|x, y| x.as_rat().cmp(&y.as_rat()))?,
                    Power::Of(p) => add(v.into_iter().filter(|t| !t.is_zero()).map(|t| pow(t, Term::Num(p.clone()))).collect()),
                })
            };
            if let (Some(x), Some(y)) = (column(&p), column(&q)) {
                if number_same(&x, &y) == Some(false) {
                    return Ok(truth(false, format!("反例: {shown} が、{k} 番目の項だけ 1 の数列のとき、長さが違う")));
                }
            }
        }
        // 番号をずらすだけの作用素どうし（項の大きさの並びが、0 を除いて同じ）
        let moves = |m: &Banded| m.steady() == Some(Rat::ONE) && m.single().is_some_and(|(j, _)| m.from() + j == m.start);
        if moves(&p) && moves(&q) {
            return Ok(truth(true, format!("どの {shown} でも、0 でない項の並びが同じ")));
        }
        if a.3 == Power::Of(super::coef::whole(2)) {
            // ‖Aa‖² = ⟨a, AᵀA a⟩
            let gram = |m: &Banded, s: &Seq| -> Option<Seq> { m.transpose()?.put("b", s).ok() };
            if let (Some(x), Some(y)) = (gram(&p, &a.2), gram(&q, &b.2)) {
                if x.same(&y)? == Verdict::True {
                    return Ok(truth(true, format!("長さの 2 乗が、どの {shown} でも同じ式になる")));
                }
            }
            // AᵀA は対称なので、違えば、2 つの項までの数列で違いが出る
            let entry = |m: &Banded, i: i64, j: i64| -> Option<Rat> {
                let low = m.tail.keys().next().copied().unwrap_or(0);
                (m.start..=m.from().max(i.max(j) - low) + 1).try_fold(Rat::ZERO, |s, n| Some(s + m.entry(n, i)? * m.entry(n, j)?))
            };
            for i in self.start..self.start + 8 {
                for j in i + 1..i + 6 {
                    if entry(&p, i, j).zip(entry(&q, i, j)).is_some_and(|(x, y)| x != y) {
                        return Ok(truth(false, format!("反例: {shown} が、{i} 番目と {j} 番目の項だけ 1 の数列のとき、長さが違う")));
                    }
                }
            }
        }
        Ok(Out::Shown(Shown { kind: "真か偽か、この方法では決められません".into(), ..Shown::default() }))
    }
}

