//! 方程式の解の個数で決めた集合 $\{x\mid\#\{t\in D\mid q(t)=x\}=k\}$。条件 `#{t ∣ q(t)=x} = k` を、同じ意味の x の範囲に直す。
//!
//! | $D$ | 例 |
//! |---|---|
//! | $\mathbb R$・区間（端の開閉のとおり）・区間の和・点の並び・ほかの行で決めたその名前 | $\{t\in[0,2]\mid t^2=x\}$ |
//! | 条件で書いた範囲 $0\le t\le2$・$t>1$・$t\ne0$ | $\{t\in\mathbb R\mid0\le t\le2,\ t^2=x\}$ |
//!
//! 1. 方程式を $q(t)=h(x)$ に分ける。$q'$ の零点と、式の形が変わりうる所（根号・対数の中と分母が 0、絶対値の折れ目。[`crate::exact::spans`]）で $D$ を切る。
//!    どちらも方程式の道で**全部**求め、求めきれなければ読み替えない
//! 2. 切った間では $q$ は単調なので、両端の片側の極限の間の値を、ちょうど 1 回ずつ取る。切った点と閉じた端の値は、その点が 1 回ずつ取る
//! 3. 個数が変わるのは、それらの値（臨界値・端の値）の所だけ。値と、その間の区間ごとに数える（標本では決めない）
//! 4. 限りの無い $D$ の上の周期のある $q$（$\sin t$）は、1 周期の中で取る値を無限回、ほかは 0 回取る
//!
//! 整数の全体を動く $t$ は、2 次以下の多項式だけ、同じ値を取る相手を式で決めて数える（[`whole_steps`]）。
//!
//! 個数が決まらない式では、集合の全体を聞く行は断る（値を 1 つ入れた `0.5∈⦃…⦄` は、その値で数えられるので、今までの道）

use std::cmp::Ordering;

use super::known_names::given;
use super::{Read, Sheet};
use crate::exact::definite::{cmp_points, solutions_inside, sort_exact};
use crate::exact::diff::{diff, subst, subst_checked};
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::num::Rat;
use crate::exact::poly::to_poly;
use crate::exact::spans::{needs_of_expr, Need};
use crate::exact::term::{add, mul, neg, sub, Term};
use crate::exact::{ball, Budget};
use crate::functions::Func;
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{bare, braced, name_of, outside, split};

/// 方程式を解くのに使ってよい仕事の量
const WORK: u64 = 400_000;

/// 個数の比べ 1 つ: 書き直す字の範囲・中の集合・関係・数
struct Count {
    from: usize,
    to: usize,
    set: String,
    /// ≠ は None
    rel: Option<Rel>,
    number: i64,
}

/// `k` 番目の字句から始まる `abs(⦃…⦄) = 3`・`{count}(⦃…⦄) = 3`
fn count(s: &Scan, k: usize) -> Option<Count> {
    let counted = match s.tok(k)? {
        Tok::Func(Func::Abs) => true,
        Tok::Var(n) => n == "count" || n == "abs",
        _ => false,
    };
    if !counted || s.tok(k + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(k + 1)?;
    let rel = match s.tok(end + 1)? {
        Tok::Rel(rel) => Some(*rel),
        Tok::Sym('≠') => None,
        _ => return None,
    };
    // 無限個 = ∞ も
    let v = match s.tok(end + 2)? {
        Tok::Num(v) => *v,
        _ if s.chars(s.start(end + 2), s.end(end + 2)).trim() == "∞" => f64::INFINITY,
        _ => return None,
    };
    // 条件の終わりまでが、数 1 つ
    let last = match s.tok(end + 3) {
        None => true,
        Some(t) => matches!(t, Tok::RParen | Tok::Comma | Tok::Sym('∧' | '∨' | '⦄')),
    };
    (last && (v.fract() == 0.0 && v.abs() < 1e6 || v.is_infinite())).then(|| Count { from: s.start(k), to: s.end(end + 2), set: s.chars(s.end(k + 1), s.start(end)), rel, number: v as i64 })
}

/// 文の文字の読み: 外の文字は x、中の文字は t、スライダーは値（厳密な式は、値の決まっていない a を読まない）
#[derive(Clone, Copy)]
struct Letters<'a> {
    outer: &'a str,
    inner: &'a str,
    sheet: &'a Sheet<'a>,
}

/// ほかの行で決めた 1 変数の関数の呼び出し $f(t)$ を、右辺に開いた文（自分を使う定義などで開ききれなければ None）
fn called(text: &str, sheet: &Sheet) -> Option<String> {
    let mut text = text.to_string();
    for _ in 0..32 {
        let s = Scan::new(&text)?;
        let hit = (0..s.len_tokens()).rev().find_map(|k| {
            let Some(Tok::Var(n)) = s.tok(k) else { return None };
            let (args, body) = sheet.functions().get(n).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
            Some((k, args.clone(), body.clone()))
        });
        let Some((k, args, body)) = hit else { return Some(text) };
        let end = s.close(k + 1)?;
        let [v] = args.as_slice() else { return None };
        let inner = s.chars(s.end(k + 1), s.start(end));
        text = format!("{}({}){}", s.chars(0, s.start(k)), super::index_sets::put(&body, v, &format!("({inner})"))?, s.chars(s.end(end), s.len()));
    }
    None
}

impl Letters<'_> {
    fn text(&self, text: &str) -> Option<String> {
        let text = &called(text, self.sheet)?;
        let s = Scan::new(text)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(n)) = s.tok(k) else { continue };
            let to = if n == self.outer {
                "x".to_string()
            } else if n == self.inner {
                "t".into()
            } else {
                let v = self.sheet.params.get(n).filter(|v| v.im == 0.0 && v.re.is_finite())?;
                format!("({})", v.re)
            };
            out += &s.chars(from, s.start(k));
            out += &to;
            from = s.end(k);
        }
        Some(out + &s.chars(from, s.len()))
    }

    fn term(&self, text: &str) -> Option<Term> {
        crate::exact::convert_source_with(&self.text(text)?, &Default::default(), 200_000).0.ok().map(|c| c.term)
    }

    /// 文字の入らない端の値
    fn end(&self, text: &str) -> Option<Point> {
        match text.trim() {
            "∞" | "+∞" => return Some(Point::PlusInf),
            "-∞" | "−∞" => return Some(Point::MinusInf),
            _ => {}
        }
        let t = self.term(text)?;
        (t.is_number() && ball::value(&t, 64).is_ok_and(|b| b.is_real())).then_some(Point::Finite(t))
    }
}

/// 続いた範囲。端は（値, 入るか）
#[derive(Clone)]
pub(crate) struct Span {
    pub lo: (Point, bool),
    pub hi: (Point, bool),
}

/// 数直線の集合の文の、つながった部分の並び（小さい順。区間・点・その和で書けるものだけ。`lines` は式の一覧）
pub(crate) fn pieces(text: &str, lines: &[String], params: &crate::eval::Params) -> Option<Vec<Span>> {
    let sheet = Sheet::new(params, lines, &[]);
    let l = Letters { outer: "", inner: "", sheet: &sheet };
    let mut v = domain(text, &l, 0)?;
    sorted(&mut v)?;
    Some(v)
}

/// 小さい順に並べ、つながる範囲を 1 つに
pub(crate) fn sorted(v: &mut Vec<Span>) -> Option<()> {
    for i in 1..v.len() {
        let mut k = i;
        while k > 0 && match cmp_points(&v[k - 1].lo.0, &v[k].lo.0)? { Ordering::Greater => true, Ordering::Equal => !v[k - 1].lo.1 && v[k].lo.1, Ordering::Less => false } {
            v.swap(k - 1, k);
            k -= 1;
        }
    }
    let mut out: Vec<Span> = Vec::new();
    for s in v.drain(..) {
        if let Some(last) = out.last_mut() {
            let gap = cmp_points(&last.hi.0, &s.lo.0)?;
            if gap == Ordering::Greater || gap == Ordering::Equal && (last.hi.1 || s.lo.1) {
                match cmp_points(&last.hi.0, &s.hi.0)? {
                    Ordering::Less => last.hi = s.hi,
                    Ordering::Equal => last.hi.1 |= s.hi.1,
                    Ordering::Greater => {}
                }
                continue;
            }
        }
        out.push(s);
    }
    *v = out;
    Some(())
}

impl Span {
    /// 点か、長さのある範囲か（空なら None）
    pub(crate) fn kind(&self) -> Option<Option<bool>> {
        Some(match cmp_points(&self.lo.0, &self.hi.0)? {
            Ordering::Less => Some(true),
            Ordering::Equal if self.lo.1 && self.hi.1 => Some(false),
            _ => None,
        })
    }
}

pub(crate) fn whole() -> Vec<Span> {
    vec![Span { lo: (Point::MinusInf, false), hi: (Point::PlusInf, false) }]
}

/// 2 つの範囲の並びの共通部分
pub(crate) fn meet(a: &[Span], b: &[Span]) -> Option<Vec<Span>> {
    let mut out = Vec::new();
    for p in a {
        for q in b {
            let lo = match cmp_points(&p.lo.0, &q.lo.0)? {
                Ordering::Less => q.lo.clone(),
                Ordering::Greater => p.lo.clone(),
                Ordering::Equal => (p.lo.0.clone(), p.lo.1 && q.lo.1),
            };
            let hi = match cmp_points(&p.hi.0, &q.hi.0)? {
                Ordering::Less => p.hi.clone(),
                Ordering::Greater => q.hi.clone(),
                Ordering::Equal => (p.hi.0.clone(), p.hi.1 && q.hi.1),
            };
            let s = Span { lo, hi };
            if s.kind()?.is_some() {
                out.push(s);
            }
        }
    }
    Some(out)
}

/// 重なりの無い範囲の並びか（重なる和は、同じ解を 2 度数えてしまう）
fn apart(v: &[Span]) -> Option<bool> {
    for (k, a) in v.iter().enumerate() {
        for b in &v[..k] {
            if !meet(std::slice::from_ref(a), std::slice::from_ref(b))?.is_empty() {
                return Some(false);
            }
        }
    }
    Some(true)
}

/// 中の文字の動く集合の文
fn domain(text: &str, l: &Letters, depth: usize) -> Option<Vec<Span>> {
    let t = bare(text);
    if depth > 8 {
        return None;
    }
    if t == "ℝ" {
        return Some(whole());
    }
    let joined = split(t, |c| c == '∪');
    if joined.len() > 1 {
        let mut out = Vec::new();
        for p in joined {
            out.extend(domain(p, l, depth + 1)?);
        }
        return apart(&out)?.then_some(out);
    }
    // 差は左から。∩ と混ざった並びは、順が決まらないので読まない
    let marks = outside(t, |c| c == '∖' || c == '∩');
    if let Some((k, mark)) = marks.last() {
        if marks.iter().any(|m| m.1 != *mark) {
            return None;
        }
        let (a, b) = (domain(&t[..*k], l, depth + 1)?, domain(&t[k + mark.len_utf8()..], l, depth + 1)?);
        return meet(&a, &if *mark == '∩' { b } else { beyond(&b)? });
    }
    // ℝ の中の補集合
    if let Some(own) = t.strip_suffix("^(c)").filter(|_| !l.sheet.params.contains_key("c")).or_else(|| t.strip_suffix('ᶜ')).or_else(|| t.strip_prefix('∁').filter(|r| !r.starts_with('_'))) {
        return beyond(&domain(own, l, depth + 1)?);
    }
    if let Some(inner) = braced(t) {
        if let [(bar, _)] = outside(inner, |c| c == '∣')[..] {
            // 印の付いた区間 ⦃x∣x∈([0,2])⦄
            // 条件 ⦃x∣(x∈ℝ)∧(0≤x≤5)⦄ も
            let (v, cond) = (inner[..bar].trim(), inner[bar + '∣'.len_utf8()..].trim());
            let own = Letters { inner: v, ..*l };
            let mut out = whole();
            for p in split(cond, |c| c == '∧' || c == ',') {
                let p = bare(p);
                let next = match p.strip_prefix(v).map(str::trim_start).and_then(|r| r.strip_prefix('∈')) {
                    Some(set) if outside(set, |c| "∧∨,".contains(c)).is_empty() => domain(set, l, depth + 1)?,
                    Some(_) => return None,
                    None => ranged(p, &own)?,
                };
                out = meet(&out, &next)?;
            }
            return Some(out);
        }
        let mut out: Vec<Span> = Vec::new();
        for p in split(inner, |c| c == ',') {
            let v = l.end(p)?;
            if !out.iter().any(|s| cmp_points(&s.lo.0, &v) == Some(Ordering::Equal)) {
                out.push(Span { lo: (v.clone(), true), hi: (v, true) });
            }
        }
        return Some(out);
    }
    let (first, last) = (t.chars().next()?, t.chars().last()?);
    if matches!(first, '[' | '(' | ']') && matches!(last, ']' | ')' | '[') {
        let [a, b] = split(&t[1..t.len() - 1], |c| c == ',')[..] else { return None };
        let s = Span { lo: (l.end(a)?, first == '['), hi: (l.end(b)?, last == ']') };
        return Some(if s.kind()?.is_some() { vec![s] } else { Vec::new() });
    }
    // ほかの行で決めた集合の名前
    let name = name_of(t).filter(|n| !l.sheet.params.contains_key(n))?;
    let right = l.sheet.others.iter().filter_map(|r| r.split_once('=')).find(|(h, _)| name_of(h).as_deref() == Some(name.as_str()))?.1;
    domain(right, l, depth + 1)
}

/// 範囲の並びの、ℝ の中の補集合
fn beyond(v: &[Span]) -> Option<Vec<Span>> {
    v.iter().try_fold(whole(), |out, s| {
        let mut sides = Vec::new();
        if matches!(s.lo.0, Point::Finite(_)) {
            sides.push(Span { lo: (Point::MinusInf, false), hi: (s.lo.0.clone(), !s.lo.1) });
        }
        if matches!(s.hi.0, Point::Finite(_)) {
            sides.push(Span { lo: (s.hi.0.clone(), !s.hi.1), hi: (Point::PlusInf, false) });
        }
        meet(&out, &sides)
    })
}

/// 範囲から 1 点を除く
fn without(v: &[Span], at: &Term) -> Option<Vec<Span>> {
    let p = || Point::Finite(at.clone());
    let sides = [Span { lo: (Point::MinusInf, false), hi: (p(), false) }, Span { lo: (p(), false), hi: (Point::PlusInf, false) }];
    meet(v, &sides)
}

/// 条件 `0<=t<=2`・`t>1`・`t≠0` の範囲（t だけの辺と、数の辺が並んだもの）
fn ranged(text: &str, l: &Letters) -> Option<Vec<Span>> {
    if let Some((a, b)) = text.split_once('≠') {
        let v = if a.trim() == l.inner { b } else if b.trim() == l.inner { a } else { return None };
        let Point::Finite(v) = l.end(v)? else { return None };
        return without(&whole(), &v);
    }
    let s = Scan::new(text)?;
    let marks: Vec<(usize, Rel)> = (0..s.len_tokens()).filter(|k| s.around(*k).is_empty()).filter_map(|k| if let Some(Tok::Rel(r)) = s.tok(k) { Some((k, *r)) } else { None }).collect();
    if marks.is_empty() || marks.iter().any(|m| m.1 == Rel::Eq) {
        return None;
    }
    let mut parts = Vec::new();
    let mut from = 0;
    for (k, _) in &marks {
        parts.push(s.chars(from, s.start(*k)));
        from = s.end(*k);
    }
    parts.push(s.chars(from, s.len()));
    let own: Vec<bool> = parts.iter().map(|p| bare(p) == l.inner).collect();
    if own.iter().filter(|o| **o).count() != 1 {
        return None;
    }
    let mut out = whole();
    for (k, (_, r)) in marks.iter().enumerate() {
        // どちらかが t でない隣どうし（0 < 1 < t）は、読まない
        let (value, up) = match (own[k], own[k + 1]) {
            (true, false) => (&parts[k + 1], matches!(r, Rel::Gt | Rel::Ge)),
            (false, true) => (&parts[k], matches!(r, Rel::Lt | Rel::Le)),
            _ => return None,
        };
        let v = (l.end(value)?, matches!(r, Rel::Le | Rel::Ge));
        let side = if up { Span { lo: v, hi: (Point::PlusInf, false) } } else { Span { lo: (Point::MinusInf, false), hi: v } };
        out = meet(&out, &[side])?;
    }
    Some(out)
}

/// 方程式の形: 値の式 q(t) と、相手の x の式の文（x だけなら x）
struct Equation {
    q: Term,
    /// 書いた式の、形が変わりうる所（正規化で消えたものも）
    needs: Vec<Need>,
    side: String,
}

/// 書いた式から、形が変わりうる所
fn needs(text: &str) -> Option<Vec<Need>> {
    let e = crate::parser::parse_with(text, &[]).ok()?;
    let mut out = Vec::new();
    let none = Default::default();
    needs_of_expr(&e, "t", &mut |e| crate::exact::term_of(e, &none).ok_or_else(|| crate::exact::Stop::NotFound(String::new())), &mut out).ok()?;
    Some(out)
}

fn equation(left: &str, right: &str, l: &Letters) -> Option<Equation> {
    let uses = |t: &str| Scan::new(t).map(|s| (s.uses(l.outer).next().is_some(), s.uses(l.inner).next().is_some()));
    let (a, b) = (uses(left)?, uses(right)?);
    // x の式と t の式に分かれた等式。x の式は、どの x でも値のある多項式だけ
    let apart = match (a, b) {
        ((true, false), (false, true)) => Some((left, right)),
        ((false, true), (true, false)) => Some((right, left)),
        _ => None,
    };
    if let Some((side, own)) = apart {
        to_poly(&l.term(side)?, "x")?;
        let text = l.text(own)?;
        // スライダーの入った辺は、その文字のまま残す（範囲の式は、値でなく式で書ける）
        return Some(Equation { q: l.term(own)?, needs: needs(&text)?, side: side.trim().to_string() });
    }
    // h = a(t)·x + b(t)
    let h = sub(l.term(left)?, l.term(right)?);
    let (at0, at1) = (subst(&h, "x", &Term::zero()), subst(&h, "x", &Term::one()));
    let slope = to_poly(&sub(at1.clone(), at0.clone()), "t").filter(|p| !p.is_zero())?;
    if !to_poly(&sub(sub(subst(&h, "x", &Term::int(2)), at1), sub(subst(&h, "x", &Term::one()), at0.clone())), "t")?.is_zero() {
        return None;
    }
    let mut all = needs(&l.text(left)?)?;
    all.extend(needs(&l.text(right)?)?);
    let q = if slope.deg() == 0 {
        mul(vec![Term::Num(Rat::from(-1) / slope.lc()), at0])
    } else {
        // t² + xt + 1 = 0 は x = −(t² + 1)/t。割る式が 0 の t は、残りも 0 なら、どの x でも解になる
        let by = crate::exact::poly::from_poly(&slope, "t");
        for r in crate::exact::solve::real_poly_roots(&slope, &Budget::new(WORK)).ok()? {
            if ball::is_zero(&subst(&at0, "t", &r), &mut Vec::new())? {
                return None;
            }
        }
        all.push(Need::NonZero(by.clone()));
        neg(mul(vec![at0, crate::exact::term::pow(by, Term::int(-1))]))
    };
    Some(Equation { q, needs: all, side: l.outer.to_string() })
}

/// 解の並びが決まらない理由
enum Halt {
    /// 限りの無い範囲に、同じ間隔で並ぶ
    Endless(Vec<Term>),
    Unknown,
}

/// どの項にも掛かっている、0 にならない因数（$e^{\dots}$・$t^{-2}$）を落とした式
fn lighter(g: &Term) -> Term {
    let Term::Add(v) = g else { return g.clone() };
    let factors = |t: &Term| match t {
        Term::Mul(v) => v.clone(),
        t => vec![t.clone()],
    };
    // 負の肩の因数も 0 にならない（分母の 0 は、別に切ってある）
    let never = |t: &Term| matches!(t, Term::Pow(b, e) if matches!(**b, Term::Atom(crate::exact::term::Atom::E)) || e.as_rat().is_some_and(|e| *e < Rat::ZERO));
    let mut out: Vec<Vec<Term>> = v.iter().map(factors).collect();
    for f in factors(&v[0]).iter().filter(|f| never(f)) {
        if out.iter().all(|t| t.contains(f)) {
            for t in &mut out {
                let k = t.iter().position(|x| x == f).unwrap_or(0);
                t.remove(k);
            }
        }
    }
    add(out.into_iter().map(mul).collect())
}

/// $\alpha\sin(kt)+\beta\cos(kt)=0$ の解: $kt=\arctan(-\beta/\alpha)+n\pi$（$\alpha,\beta,k$ は 0 でない有理数）。最初の解と間隔
fn waves(g: &Term) -> Option<(Term, Term)> {
    let Term::Add(v) = g else { return None };
    let [p, q] = v.as_slice() else { return None };
    let part = |t: &Term| -> Option<(Rat, Func, Term)> {
        match t {
            Term::Fn(f @ (Func::Sin | Func::Cos), a) => Some((Rat::from(1), *f, a.first()?.clone())),
            Term::Mul(v) => match v.as_slice() {
                [Term::Num(c), Term::Fn(f @ (Func::Sin | Func::Cos), a)] => Some((c.clone(), *f, a.first()?.clone())),
                _ => None,
            },
            _ => None,
        }
    };
    let (p, q) = (part(p)?, part(q)?);
    if p.2 != q.2 || p.1 == q.1 {
        return None;
    }
    let (s, c) = if p.1 == Func::Sin { (p.0, q.0) } else { (q.0, p.0) };
    let k = to_poly(&p.2, "t").filter(|k| k.deg() == 1 && k.eval(&Rat::ZERO) == Rat::ZERO)?.lc();
    let over = Term::Num(Rat::from(1) / k);
    let angle = crate::exact::term::call(Func::Atan, vec![Term::Num(-(c / s))]);
    let pi = Term::Atom(crate::exact::term::Atom::Pi);
    Some((mul(vec![over.clone(), angle]), mul(vec![over, pi])))
}

/// 開いた範囲の中の、g の零点の全部
fn zeros(g: &Term, a: &Point, b: &Point) -> Result<Vec<Term>, Halt> {
    let budget = Budget::new(WORK);
    let g = &lighter(g);
    let found = match to_poly(g, "t") {
        Some(p) if p.is_zero() => return Err(Halt::Unknown),
        Some(p) if p.deg() < 1 => return Ok(Vec::new()),
        Some(p) => crate::exact::solve::Solutions { points: crate::exact::solve::real_poly_roots(&p, &budget).map_err(|_| Halt::Unknown)?, ..Default::default() },
        None => match waves(g) {
            Some((base, step)) => crate::exact::solve::Solutions { families: vec![(base, step, Default::default())], ..Default::default() },
            None => crate::exact::solve::solve(g, &Term::zero(), "t", &budget).map_err(|_| Halt::Unknown)?,
        },
    };
    if found.all || !found.spans.is_empty() {
        return Err(Halt::Unknown);
    }
    if !found.families.is_empty() && !matches!((a, b), (Point::Finite(_), Point::Finite(_))) {
        return Err(Halt::Endless(found.families.into_iter().map(|f| f.1).collect()));
    }
    solutions_inside(&found, a, b).map_err(|_| Halt::Unknown)
}

/// 値の取り方: 開いた値の範囲（ちょうど 1 回ずつ）と、切った点の値（1 回ずつ）
#[derive(Default)]
struct Taken {
    runs: Vec<(Point, Point)>,
    hits: Vec<Term>,
    /// 1 周期の分で、同じ値を無限回取る
    endless: bool,
}

/// 2 点の間の、分数の点
fn between(a: &Point, b: &Point, part: (u32, u32)) -> Term {
    let r = Term::rat(part.0 as i64, part.1 as u64);
    match (a, b) {
        (Point::Finite(p), Point::Finite(q)) => add(vec![p.clone(), mul(vec![r, sub(q.clone(), p.clone())])]),
        // 遠くまで: 1/(1-r) - 1
        (Point::Finite(p), _) => add(vec![p.clone(), Term::rat(part.0 as i64, (part.1 - part.0) as u64)]),
        // 左から右へ並ぶように、遠いほうから
        (_, Point::Finite(q)) => add(vec![q.clone(), neg(Term::rat((part.1 - part.0) as i64, part.0 as u64))]),
        _ => Term::rat(2 * part.0 as i64 - part.1 as i64, part.1 as u64),
    }
}

impl Equation {
    fn defined(&self, at: &Term) -> Option<bool> {
        for n in &self.needs {
            if !n.holds("t", at)? {
                return Some(false);
            }
        }
        Some(true)
    }

    fn value(&self, at: &Term) -> Option<Term> {
        let v = subst_checked(&self.q, "t", at).ok()?;
        (v.is_number() && ball::value(&v, 64).is_ok_and(|b| b.is_real())).then_some(v)
    }

    /// 点 `p` へ、`side`（1 は右から）で近づくときの値
    fn toward(&self, p: &Point, side: i32) -> Option<Point> {
        match limit(&self.q, "t", p, side).ok()? {
            Lim::Value(v) if v.is_number() => Some(Point::Finite(v)),
            Lim::Value(_) => None,
            Lim::PlusInf => Some(Point::PlusInf),
            Lim::MinusInf => Some(Point::MinusInf),
        }
    }

    /// 範囲 1 つの上で取る値を足す
    fn take(&self, s: &Span, out: &mut Taken) -> Result<(), Halt> {
        let known = |v: Option<bool>| v.ok_or(Halt::Unknown);
        // 端の点（入るとき）と、1 点の範囲
        let long = s.kind().flatten().ok_or(Halt::Unknown)?;
        let mut points: Vec<Term> = Vec::new();
        for (p, on) in [&s.lo, &s.hi].into_iter().take(1 + usize::from(long)) {
            if let (Point::Finite(v), true) = (p, on) {
                points.push(v.clone());
            }
        }
        if long {
            let (a, b) = (&s.lo.0, &s.hi.0);
            let slope = diff(&self.q, "t").map_err(|_| Halt::Unknown)?;
            let mut cuts = Vec::new();
            let mut periods = Vec::new();
            for g in std::iter::once(&slope).chain(self.needs.iter().map(Need::term)) {
                match zeros(g, a, b) {
                    Ok(v) => cuts.extend(v),
                    Err(Halt::Endless(p)) => periods.extend(p),
                    Err(e) => return Err(e),
                }
            }
            if !periods.is_empty() {
                return Err(Halt::Endless(periods));
            }
            sort_exact(&mut cuts).map_err(|_| Halt::Unknown)?;
            let mut ends = vec![a.clone()];
            ends.extend(cuts.iter().cloned().map(Point::Finite));
            ends.push(b.clone());
            for w in ends.windows(2) {
                if !known(self.defined(&between(&w[0], &w[1], (1, 2))))? {
                    continue;
                }
                let (Some(p), Some(q)) = (self.toward(&w[0], 1), self.toward(&w[1], -1)) else { return Err(Halt::Unknown) };
                let up = match cmp_points(&p, &q).ok_or(Halt::Unknown)? {
                    Ordering::Less => true,
                    Ordering::Greater => false,
                    // 増えも減りもしない所は、単調でない
                    Ordering::Equal => return Err(Halt::Unknown),
                };
                // 零点の見落としの確かめ: 間の点の値が、同じ向きに並ぶか
                let mut last = p.clone();
                for k in 1..8 {
                    let v = Point::Finite(self.value(&between(&w[0], &w[1], (k, 8))).ok_or(Halt::Unknown)?);
                    let want = if up { Ordering::Less } else { Ordering::Greater };
                    if cmp_points(&last, &v) != Some(want) {
                        return Err(Halt::Unknown);
                    }
                    last = v;
                }
                out.runs.push(if up { (p, q) } else { (q, p) });
            }
            points.extend(cuts);
        }
        for p in points {
            if known(self.defined(&p))? {
                out.hits.push(self.value(&p).ok_or(Halt::Unknown)?);
            }
        }
        Ok(())
    }

    /// 範囲の全部で取る値
    fn taken(&self, spans: &[Span]) -> Option<Taken> {
        let mut out = Taken::default();
        for s in spans {
            match self.take(s, &mut out) {
                Ok(()) => {}
                Err(Halt::Unknown) => return None,
                Err(Halt::Endless(periods)) => {
                    // 1 つの範囲だけなら、1 周期で取る値を無限回
                    if spans.len() != 1 {
                        return None;
                    }
                    let period = self.period(&periods)?;
                    let from = match (&s.lo.0, &s.hi.0) {
                        (Point::Finite(a), _) => a.clone(),
                        (_, Point::Finite(b)) => sub(b.clone(), period.clone()),
                        _ => Term::zero(),
                    };
                    let one = Span { hi: (Point::Finite(add(vec![from.clone(), period])), false), lo: (Point::Finite(from), true) };
                    let mut own = Taken { endless: true, ..Taken::default() };
                    self.take(&one, &mut own).ok()?;
                    return Some(own);
                }
            }
        }
        Some(out)
    }

    /// 零点の間隔から、q の周期（その 1 倍か 2 倍で、式が同じになるもの）
    fn period(&self, steps: &[Term]) -> Option<Term> {
        let same = |p: &Term| {
            let moved = |t: &Term| subst(t, "t", &add(vec![Term::Sym("t".into()), p.clone()]));
            let equal = |t: &Term| crate::exact::simplify::same_value(&moved(t), t, &Default::default());
            equal(&self.q) && self.needs.iter().all(|n| equal(n.term()))
        };
        steps.iter().flat_map(|p| [p.clone(), mul(vec![Term::int(2), p.clone()])]).find(|p| same(p))
    }
}

/// 個数の条件を満たす x の範囲の文
fn spans(c: &Count, x: &str, asked: bool, sheet: &Sheet) -> Result<String, Unread> {
    let inner = braced(bare(c.set.trim())).ok_or(Unread::Other)?;
    let (bar, _) = *outside(inner, |ch| ch == '∣').first().ok_or(Unread::Other)?;
    let (t, cond) = (inner[..bar].trim(), &inner[bar + '∣'.len_utf8()..]);
    if t == x || t.chars().count() != 1 || !t.chars().all(char::is_alphabetic) {
        return Err(Unread::Other);
    }
    let l = Letters { outer: x, inner: t, sheet };
    // 条件は、t の範囲と等式 1 本
    let mut found = None;
    let mut range = whole();
    let mut unread = false;
    let mut integer = false;
    let mut parts = split(cond, |ch| ch == '∧' || ch == ',');
    // (t∈ℝ)∧(0≤t≤2, t²=x) の、括弧の中の並び
    while let Some((k, inside)) = parts.iter().enumerate().find_map(|(k, p)| Some((k, split(unwrapped(p)?, |ch| ch == '∧' || ch == ',')))) {
        parts.splice(k..=k, inside);
    }
    for part in parts {
        let p = bare(part.trim());
        let own = p.strip_prefix(t).map(str::trim_start).and_then(|r| r.strip_prefix('∈'));
        if let Some(set) = own {
            // 整数の全体を動く t（値を 1 つ入れて聞いた行は、その値で数えられるので、今までの道）
            if set.trim() == "ℤ" && !asked && !integer {
                integer = true;
                continue;
            }
            // 整数・有理数だけを動く t は、範囲では数えられない
            if set.contains(['ℤ', 'ℕ', 'ℚ']) || split(set, |ch| "∪∩∖".contains(ch)).iter().any(|s| name_of(s).is_some_and(|n| discrete(&n, sheet, 0))) {
                return Err(Unread::Other);
            }
            match domain(set, &l, 0).and_then(|d| meet(&range, &d)) {
                Some(r) => range = r,
                None => unread = true,
            }
            continue;
        }
        let equal = outside(p, |ch| "=<>≤≥≠∈∉∧∨⇒⇔∣".contains(ch));
        if let ([(k, '=')], false) = (&equal[..], p.contains("<=") || p.contains(">=")) {
            if found.replace((&p[..*k], &p[k + 1..])).is_some() {
                return Err(Unread::Other);
            }
            continue;
        }
        match ranged(p, &l).and_then(|d| meet(&range, &d)) {
            Some(r) => range = r,
            None => unread = true,
        }
    }
    let (left, right) = found.ok_or(Unread::Other)?;
    // 外の文字の無い等式の個数は、x によらない
    if !Scan::new(&format!("({left})+({right})")).is_some_and(|s| s.uses(x).next().is_some()) {
        return Err(Unread::Other);
    }
    if unread {
        return Err(Unread::Unsure);
    }
    if integer {
        // ほかの条件が付けば、対になる相手が範囲の外のことがある
        let alone = range.len() == 1 && matches!((&range[0].lo.0, &range[0].hi.0), (Point::MinusInf, Point::PlusInf));
        return alone.then(|| whole_steps(c, x, &equation(left, right, &l)?, t)).flatten().ok_or(Unread::Other);
    }
    let e = equation(left, right, &l).ok_or(Unread::Unsure)?;
    let taken = e.taken(&range).ok_or(Unread::Unsure)?;
    written(c, x, &e.side, &taken).ok_or(Unread::Unsure)
}

/// 整数の全体を動く t の、2 次以下の多項式 $q(t)=x$ の解の個数の条件。$q$ が 1 次なら、取る値はどれも 1 個。2 次なら、軸 $s$ で
/// 折り返した $t\leftrightarrow2s-t$ だけが同じ値なので、$2s$ が整数でなければどれも 1 個、整数なら $t\ne s$ の値は 2 個、$t=s$ の値は 1 個。
/// 取らない値（0 個）が条件に合う集合は、読み替えない
fn whole_steps(c: &Count, x: &str, e: &Equation, t: &str) -> Option<String> {
    let q = to_poly(&e.q, "t").filter(|q| e.side == x && matches!(q.deg(), 1 | 2))?;
    let good = |n: i64| match c.rel {
        None => n != c.number,
        Some(Rel::Eq) => n == c.number,
        Some(Rel::Lt) => n < c.number,
        Some(Rel::Le) => n <= c.number,
        Some(Rel::Gt) => n > c.number,
        Some(Rel::Ge) => n >= c.number,
    };
    let twice = if q.deg() == 2 { Some(-q.coefficient(1) / q.coefficient(2)).filter(|s| s.denominator().is_one()) } else { None };
    let centre = twice.as_ref().map(|s| s / Rat::from(2)).filter(|s| s.denominator().is_one());
    if good(0) {
        return (good(1) && good(2)).then(|| format!("({x}={x})"));
    }
    let text = |v: &Term| crate::exact::latex::to_engine(v);
    let value = super::index_sets::put(&text(&crate::exact::poly::from_poly(&q, "t")), "t", t)?;
    let taken = |more: &str| format!("(@exists({t}∈ℤ) (({x}={value}){more}))");
    let at = |s: &Rat| text(&Term::Num(s.clone()));
    let mut out = Vec::new();
    match (&twice, &centre) {
        (None, _) if good(1) => out.push(taken("")),
        (Some(_), None) if good(2) => out.push(taken("")),
        (Some(_), Some(s)) => {
            if good(1) && good(2) {
                out.push(taken(""));
            } else if good(2) {
                out.push(taken(&format!("∧({t}>{})", at(s))));
            } else if good(1) {
                out.push(format!("({x}={})", at(&q.eval(s))));
            }
        }
        _ => {}
    }
    Some(if out.is_empty() { format!("({x}<{x})") } else { out.remove(0) })
}

/// 読み替えなかった理由
enum Unread {
    /// この段の形でない（今までの道へ）
    Other,
    /// この段の形だが、個数の変わり方が決まらない
    Unsure,
}

/// 全体をくくる丸括弧の中に、条件が 2 つ以上並ぶなら、その中身
fn unwrapped(text: &str) -> Option<&str> {
    let t = text.trim();
    let end = crate::views::set_of_sets::matching(t).filter(|_| t.starts_with('('))?;
    let inner = &t[1..end];
    (end + 1 == t.len() && split(inner, |ch| ch == '∧' || ch == ',').len() > 1).then_some(inner)
}

/// 整数・有理数の入った集合の名前か
fn discrete(name: &str, sheet: &Sheet, depth: usize) -> bool {
    depth < 8
        && sheet.others.iter().filter_map(|r| r.split_once('=')).filter(|(h, _)| name_of(h).as_deref() == Some(name)).any(|(_, r)| {
            r.contains(['ℤ', 'ℕ', 'ℚ']) || Scan::new(r).is_some_and(|s| s.names().iter().any(|n| n != name && discrete(n, sheet, depth + 1)))
        })
}

/// 値の取り方から、個数の条件を満たす範囲の文
fn written(c: &Count, x: &str, side: &str, taken: &Taken) -> Option<String> {
    let mut levels: Vec<Term> = taken.hits.clone();
    for p in taken.runs.iter().flat_map(|r| [&r.0, &r.1]) {
        if let Point::Finite(v) = p {
            levels.push(v.clone());
        }
    }
    let budget = Budget::new(WORK);
    let simple = |v: &Term| crate::exact::simplify::simplify(v, &Default::default(), crate::exact::simplify::Prefer::default(), &budget);
    let mut levels: Vec<Term> = levels.iter().map(simple).collect();
    sort_exact(&mut levels).ok()?;
    // 高さの番号: 値の所は 2r+1、その間は 2r。±∞ は両端の外
    let top = 2 * levels.len() as i64 + 1;
    let rank = |p: &Point| match p {
        Point::MinusInf => Some(-1),
        Point::PlusInf => Some(top),
        Point::Finite(_) => levels.iter().position(|l| cmp_points(&Point::Finite(l.clone()), p) == Some(Ordering::Equal)).map(|r| 2 * r as i64 + 1),
    };
    let runs: Vec<(i64, i64)> = taken.runs.iter().map(|r| Some((rank(&r.0)?, rank(&r.1)?))).collect::<Option<_>>()?;
    let hits: Vec<i64> = taken.hits.iter().map(|h| rank(&Point::Finite(h.clone()))).collect::<Option<_>>()?;
    let holds = |level: i64| {
        let n = (hits.iter().filter(|h| **h == level).count() + runs.iter().filter(|r| r.0 < level && level < r.1).count()) as i64;
        let n = if taken.endless && n > 0 { i64::MAX } else { n };
        match c.rel {
            None => n != c.number,
            Some(Rel::Eq) => n == c.number,
            Some(Rel::Lt) => n < c.number,
            Some(Rel::Le) => n <= c.number,
            Some(Rel::Gt) => n > c.number,
            Some(Rel::Ge) => n >= c.number,
        }
    };
    let good: Vec<bool> = (0..top).map(holds).collect();
    if good.iter().all(|g| *g) {
        return Some(format!("({x}={x})"));
    }
    let x_side = if side == x { x.to_string() } else { format!("({side})") };
    let texts: Vec<String> = levels.iter().map(|v| format!("({})", crate::exact::latex::to_engine(v))).collect();
    // 続いている所を 1 つの範囲に
    let mut out: Vec<String> = Vec::new();
    let mut k = 0;
    while k < good.len() {
        if !good[k] {
            k += 1;
            continue;
        }
        let from = k;
        while k < good.len() && good[k] {
            k += 1;
        }
        let to = k - 1;
        if from == to && from % 2 == 1 {
            out.push(format!("({x_side}={})", texts[from / 2]));
            continue;
        }
        let mut parts = Vec::new();
        if from > 0 {
            parts.push(if from % 2 == 1 { format!("{x_side}>={}", texts[from / 2]) } else { format!("{x_side}>{}", texts[from / 2 - 1]) });
        }
        if to + 1 < good.len() {
            parts.push(if to % 2 == 1 { format!("{x_side}<={}", texts[to / 2]) } else { format!("{x_side}<{}", texts[to / 2]) });
        }
        out.push(format!("({})", parts.iter().map(|p| if parts.len() > 1 { format!("({p})") } else { p.clone() }).collect::<Vec<_>>().join("∧")));
    }
    if out.is_empty() {
        return Some(format!("({x}<{x})"));
    }
    Some(if out.len() == 1 { out.remove(0) } else { format!("({})", out.join("∨")) })
}

/// 集合の条件の全体の `@unique(u,0,pi) sin u=c`・`@unique(u∈I) …` を、`{count} (⦃u∣(u∈[0,pi])∧(sin u=c)⦄) =1` に（関数の入った等式 1 つだけ）
fn single(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|&k| k > 0 && matches!(s.tok(k), Some(Tok::Op(n)) if n == "unique"))?;
    let open = (k..s.len_tokens()).find(|&j| s.tok(j) == Some(&Tok::LParen))?;
    let close = s.close(open)?;
    // 条件の全体か、∧ でつないだ括弧の 1 つ
    let around = s.around(k);
    let outer = *around.first()?;
    let set = |j: usize| s.tok(j) == Some(&Tok::Sym('⦃'));
    let whole = set(outer) && s.tok(k - 1) == Some(&Tok::Sym('∣'));
    let part = outer + 1 == k && s.tok(outer) == Some(&Tok::LParen) && matches!(s.tok(outer - 1), Some(Tok::Sym('∧' | '∣'))) && around.get(1).is_some_and(|j| set(*j));
    if !(whole || part) {
        return None;
    }
    let end = s.close(outer)?;
    let has = |f: &dyn Fn(&Tok) -> bool| (close + 1..end).any(|j| s.tok(j).is_some_and(f));
    if !has(&|t| matches!(t, Tok::Func(_) | Tok::Const(_))) || has(&|t| matches!(t, Tok::Op(_) | Tok::Sym(_))) {
        return None;
    }
    let head = s.chars(s.end(open), s.start(close));
    let range = match split(&head, |c| c == ',')[..] {
        [u, a, b] => (u.to_string(), format!("({u}∈[{a},{b}])")),
        [one] => match one.split_once('∈') {
            Some((u, _)) => (u.trim().to_string(), format!("({one})")),
            None => (one.to_string(), format!("({one}∈ℝ)")),
        },
        _ => return None,
    };
    let body = s.chars(s.end(close), s.start(end));
    Some(format!("{}{{count}} (⦃{}∣{}∧({})⦄) =1{}", s.chars(0, s.start(k)), range.0, range.1, body.trim(), s.chars(s.start(end), s.len())))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // {c ∣ ∃!u∈D, q(u)=c} は、個数が 1 の集合。多項式は、今までの ∃! の道が答える
    if line.contains("@unique(") && line.contains('⦃') {
        if let Some(t) = single(line) {
            if let Ok(Some(t)) = opened(&t, sheet, notes) {
                return Ok(Some(t));
            }
        }
    }
    if !(line.contains("abs(") || line.contains("count")) || line.matches('⦃').count() < 2 {
        return Ok(None);
    }
    opened(line, sheet, notes)
}

fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    let mut used = Vec::new();
    // 外の集合 ⦃x ∣ …⦄ の文字と、その終わりと、値を 1 つ入れて聞いているか
    let mut outer: Option<(String, usize, bool)> = None;
    for k in 0..s.len_tokens() {
        if outer.as_ref().is_some_and(|o| k > o.1) {
            outer = None;
        }
        if let (None, Some(Tok::Sym('⦃')), Some(Tok::Var(x)), Some(Tok::Sym('∣'))) = (&outer, s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            let Some(end) = s.close(k) else { return Ok(None) };
            let asked = k > 0 && matches!(s.tok(k - 1), Some(Tok::Sym('∈' | '∉')));
            outer = Some((x.clone(), end, asked));
            continue;
        }
        let Some((x, _, asked)) = &outer else { continue };
        if s.start(k) < from {
            continue;
        }
        let Some(c) = count(&s, k) else { continue };
        // 中の文字がほかの行の名前なら、その値で決まる
        let names = Scan::new(&c.set).map(|s| s.names()).unwrap_or_default();
        let known = |n: &String| range_name(n, sheet) || sheet.functions().contains_key(n);
        if names.iter().any(|n| n != x && !sheet.params.contains_key(n) && given(sheet, n) && !known(n)) {
            continue;
        }
        let new = match spans(&c, x, *asked, sheet) {
            Ok(new) => new,
            Err(Unread::Unsure) if !asked => return Err(format!("解の個数が、{x} の値でどう変わるかを決められません（臨界値と端の値を、式で全部は求められませんでした）")),
            Err(_) => continue,
        };
        used.extend(names.into_iter().filter(|n| n != x && (sheet.params.contains_key(n) || known(n))));
        out += &s.chars(from, c.from);
        out += &new;
        from = c.to;
        let note = "解の個数が変わるのは臨界値の所だけなので、臨界値で区切って数えました".to_string();
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    if from == 0 {
        return Ok(None);
    }
    let text = out + &s.chars(from, s.len());
    if !used.is_empty() {
        super::depends(&text, used);
    }
    Ok(Some(text))
}

/// 名前が、集合を決めた行か（数の行 `a=2` は、今までの道が値を入れる）
fn range_name(n: &str, sheet: &Sheet) -> bool {
    sheet.others.iter().filter_map(|r| r.split_once('=')).any(|(h, r)| name_of(h).as_deref() == Some(n) && (r.contains(['⦃', '[', '∪', '∖']) || r.trim_end().ends_with(']')))
}
