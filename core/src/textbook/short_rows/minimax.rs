//! 2 段の最小・最大 $\min_{x\in A}\max_{y\in B}f(x,y)$（ラグランジュの双対 $\max_{\lambda\ge0}\min_xL(x,\lambda)$ も）の、厳密な値と取る点。
//!
//! 中の文字 $y$ について 2 次までの多項式なら、中の最大は「範囲の端の値」と「頂点の値（頂点が範囲に入る $x$ だけ）」の大きい方。どれも $x$ の式なので、
//! 外の最小は、式の入れ替わる所・頂点が範囲の端に着く所・それぞれの式の停留点・範囲の端のどれかで取る（間では 1 つの式が単調）。
//! 候補の点は代数の数のまま比べる。$x$ の範囲が無限なら、いちばん外の候補の先で、値が戻ってこないことも確かめる。
//!
//! - 中が $+\infty$（$-\infty$）になる $x$ は、外の最小（最大）には使わない（$x\ge1$ の条件が、双対では $\max_{\lambda\ge0}$ から出る）
//! - 順を替えた値も同じやり方で計算し、大小を注に書く
//! - この形でないもの・決められないものは何も直さず、今までの道に任せる
//! - `argmin` の下に範囲を書かない $\operatorname{argmin}_xf(x)$ は、実数全体

use super::{shown, Edit};
use crate::complex_rows::{self, Page, Told};
use crate::exact::poly::to_poly;
use crate::exact::term::{add, div, mul, neg, sub, Term};
use crate::exact::{commands, diff, solve, vanish, Budget};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 有限集合の元の数の限り
const ITEMS: usize = 200;

/// 範囲の端（None は無限）
#[derive(Debug, Clone, PartialEq)]
struct Range {
    lo: Option<Term>,
    hi: Option<Term>,
    lo_open: bool,
    hi_open: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Dom {
    Finite(Vec<Term>),
    Span(Range),
}

/// 最小・最大 1 つの頭
#[derive(Debug, Clone)]
struct Head {
    max: bool,
    /// 上限・下限（取られなくてもよい）
    bound: bool,
    var: String,
    dom: Dom,
}

/// 値と、取る点
#[derive(Debug, Clone)]
struct Best {
    value: Term,
    /// 外の文字の、点と区間（端の組）
    points: Vec<Term>,
    spans: Vec<(Term, Term)>,
}

fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() {
        return Some(0);
    }
    crate::exact::values::real_sign(t).or_else(|| {
        if vanish::vanishes(t) {
            return Some(0);
        }
        complex_rows::number(t).filter(|v| v.re.abs() > 1e-12 && v.im.abs() < 1e-15).map(|v| if v.re > 0.0 { 1 } else { -1 })
    })
}

fn order(a: &Term, b: &Term) -> Option<i32> {
    sign(&commands::expand(&sub(a.clone(), b.clone())))
}

fn at(t: &Term, x: &str, v: &Term) -> Option<Term> {
    let out = commands::expand(&diff::subst_checked(t, x, v).ok()?);
    (out.is_number() && !out.has_division_by_zero()).then_some(out)
}

/// 頭 `@min(x,0,1)`・`@max(y∈ℝ)`・`@choicemin(x∈A)` を、字句 k から。本体の始まりの字句も
fn head(s: &Scan, k: usize, page: &Page) -> Option<(Head, usize)> {
    let Some(Tok::Op(o)) = s.tok(k) else { return None };
    let (max, bound) = match o.as_str() {
        "min" | "choicemin" => (false, false),
        "max" | "choicemax" => (true, false),
        "inf" => (false, true),
        "sup" => (true, true),
        _ => return None,
    };
    let end = s.close(k + 1)?;
    let args = s.arguments(k + 1, end);
    let number = |t: &str| -> Option<Option<Term>> {
        match t.replace(' ', "").as_str() {
            "∞" | "+∞" | "-∞" => Some(None),
            _ => page.term(t, &[]).ok().filter(|t| t.is_number()).map(Some),
        }
    };
    let (var, dom) = match args.as_slice() {
        [v, a, b] => (v.trim().to_string(), Dom::Span(Range { lo: number(a)?, hi: number(b)?, lo_open: false, hi_open: false })),
        [one] => match one.split_once('∈') {
            None => (one.trim().to_string(), Dom::Span(Range { lo: None, hi: None, lo_open: true, hi_open: true })),
            Some((v, d)) => (v.trim().to_string(), domain(d, page, 0)?),
        },
        // [a,b] の中のカンマで分かれたもの
        _ => {
            let whole = s.chars(s.end(k + 1), s.start(end));
            let (v, d) = whole.split_once('∈')?;
            (v.trim().to_string(), domain(d, page, 0)?)
        }
    };
    let var = crate::views::set_of_sets::name_of(&var)?;
    Some((Head { max, bound, var, dom }, end + 1))
}

/// 集合の文の範囲（名前はその行の右辺）
fn domain(text: &str, page: &Page, depth: usize) -> Option<Dom> {
    use crate::views::set_of_sets::{bare, braced, name_of, split};
    let t = text.trim();
    let whole = || Some(Dom::Span(Range { lo: None, hi: None, lo_open: true, hi_open: true }));
    if t == "ℝ" {
        return whole();
    }
    if depth > 8 {
        return None;
    }
    let ends = |t: &str| -> Option<Dom> {
        let (a, b) = (t.chars().next()?, t.chars().last()?);
        if !matches!(a, '[' | '(') || !matches!(b, ']' | ')') {
            return None;
        }
        let v = split(&t[1..t.len() - 1], |c| c == ',');
        let [lo, hi] = v.as_slice() else { return None };
        let one = |t: &str| match t.replace(' ', "").as_str() {
            "∞" | "+∞" | "-∞" => Some(None),
            _ => page.term(t, &[]).ok().filter(|t| t.is_number()).map(Some),
        };
        Some(Dom::Span(Range { lo: one(lo)?, hi: one(hi)?, lo_open: a == '(', hi_open: b == ')' }))
    };
    if let Some(d) = ends(t).or_else(|| ends(bare(t))) {
        return Some(d);
    }
    if let Some(inner) = braced(bare(t)) {
        return match split(inner, |c| c == '∣')[..] {
            // {x ∣ x ∈ ([0,1])}
            [v, cond] => {
                let (w, d) = cond.split_once('∈')?;
                (v.trim() == w.trim()).then(|| domain(bare(d), page, depth + 1))?
            }
            [items] => {
                let v: Option<Vec<Term>> = split(items, |c| c == ',').iter().map(|t| page.term(t, &[]).ok().filter(|t| t.is_number() && sign(t).is_some())).collect();
                v.filter(|v| !v.is_empty() && v.len() <= ITEMS).map(Dom::Finite)
            }
            _ => None,
        };
    }
    let n = name_of(t)?;
    domain(&page.value(&n)?, page, depth + 1)
}

/// 中の最大・最小の候補: $x$ の式と、使える所の条件（どれも ≥ 0）
struct Piece {
    value: Term,
    needs: Vec<Term>,
    /// 頂点なら、その $y$
    at: Term,
}

/// $x$ を決めたときの、中の値（無限なら None）と取る $y$
struct Inner {
    pieces: Vec<Piece>,
    /// 無限の端の向きの式: 値が無限へ行くのは、これが正のとき。(1 次の係数, 2 次の係数)
    far: Vec<(Term, Term)>,
    max: bool,
}

impl Inner {
    fn new(f: &Term, h: &Head) -> Option<Inner> {
        let mut out = Inner { pieces: Vec::new(), far: Vec::new(), max: h.max };
        let put = |v: &Term| diff::subst_checked(f, &h.var, v).ok().map(|t| commands::expand(&t));
        let r = match &h.dom {
            Dom::Finite(v) => {
                for y in v {
                    out.pieces.push(Piece { value: put(y)?, needs: Vec::new(), at: y.clone() });
                }
                return Some(out);
            }
            Dom::Span(r) => r,
        };
        // 開いた端は、取られるかが変わるので受けない（無限の端は別）
        if r.lo.is_some() && r.lo_open || r.hi.is_some() && r.hi_open {
            return None;
        }
        let c = solve::poly_in(f, &h.var).filter(|c| c.len() <= 3)?;
        let get = |k: usize| c.get(k).cloned().unwrap_or_else(Term::zero);
        let (a, b) = (commands::expand(&get(2)), commands::expand(&get(1)));
        for e in [&r.lo, &r.hi].into_iter().flatten() {
            out.pieces.push(Piece { value: put(e)?, needs: Vec::new(), at: e.clone() });
        }
        let up = |t: &Term| if h.max { t.clone() } else { neg(t.clone()) };
        if r.hi.is_none() {
            out.far.push((up(&b), up(&a)));
        }
        if r.lo.is_none() {
            out.far.push((neg(up(&b)), up(&a)));
        }
        if !a.is_zero() {
            // 頂点。2 次の係数は、動かない数だけ（符号が決まるように）
            sign(&a).filter(|_| a.is_number())?;
            let y = commands::expand(&div(neg(b), mul(vec![Term::int(2), a.clone()])));
            let mut needs = Vec::new();
            if let Some(l) = &r.lo {
                needs.push(commands::expand(&sub(y.clone(), l.clone())));
            }
            if let Some(u) = &r.hi {
                needs.push(commands::expand(&sub(u.clone(), y.clone())));
            }
            let value = commands::expand(&diff::subst_checked(f, &h.var, &y).ok()?);
            out.pieces.push(Piece { value, needs, at: y });
        } else if r.lo.is_none() && r.hi.is_none() {
            // 1 次式で範囲が全部: 係数が 0 の所だけ有限
            out.pieces.push(Piece { value: put(&Term::zero())?, needs: Vec::new(), at: Term::zero() });
        }
        Some(out)
    }

    /// 点 `v` での値（無限なら Ok(None)）。決められなければ None
    fn value(&self, x: &str, v: &Term) -> Option<Option<Term>> {
        for (b, a) in &self.far {
            let (a, b) = (sign(&at(a, x, v)?)?, sign(&at(b, x, v)?)?);
            if a > 0 || a == 0 && b > 0 {
                return Some(None);
            }
        }
        let mut best: Option<Term> = None;
        for p in &self.pieces {
            let mut ok = true;
            for n in &p.needs {
                ok &= sign(&at(n, x, v)?)? >= 0;
            }
            if !ok {
                continue;
            }
            let w = at(&p.value, x, v)?;
            best = Some(match best {
                None => w,
                Some(b) => if (order(&w, &b)? > 0) == self.max && order(&w, &b)? != 0 { w } else { b },
            });
        }
        best.map(Some)
    }

    /// 点 `v` で、値 `best` を取る $y$
    fn places(&self, x: &str, v: &Term, best: &Term) -> Vec<Term> {
        let mut out: Vec<Term> = Vec::new();
        for p in &self.pieces {
            let holds = p.needs.iter().all(|n| at(n, x, v).and_then(|t| sign(&t)).is_some_and(|s| s >= 0));
            if holds && at(&p.value, x, v).and_then(|w| order(&w, best)) == Some(0) {
                if let Some(y) = at(&p.at, x, v) {
                    if !out.iter().any(|o| order(o, &y) == Some(0)) {
                        out.push(y);
                    }
                }
            }
        }
        out.sort_by(|a, b| order(a, b).unwrap_or(0).cmp(&0));
        out
    }

    /// 式が入れ替わりうる $x$ の全部
    fn turns(&self, x: &str) -> Option<Vec<Term>> {
        let mut zeros: Vec<Term> = Vec::new();
        let mut roots = |t: &Term| -> Option<()> {
            let t = commands::expand(t);
            if !solve::contains(&t, x) {
                return Some(());
            }
            let p = to_poly(&t, x)?;
            for r in solve::real_poly_roots(&p, &Budget::new(100_000)).ok()? {
                if !zeros.iter().any(|z| order(z, &r) == Some(0)) {
                    zeros.push(r);
                }
            }
            Some(())
        };
        for (k, p) in self.pieces.iter().enumerate() {
            roots(&diff::diff(&p.value, x).ok()?)?;
            for q in &self.pieces[k + 1..] {
                roots(&sub(p.value.clone(), q.value.clone()))?;
            }
            for n in &p.needs {
                roots(n)?;
            }
        }
        for (b, a) in &self.far {
            roots(b)?;
            roots(a)?;
        }
        Some(zeros)
    }
}

/// $\operatorname{ext}_x\operatorname{ext}_yf$ の値と点。決められなければ None
fn solved(f: &Term, outer: &Head, inner: Option<&Head>) -> Option<(Best, Inner)> {
    let one = match inner {
        Some(h) => Inner::new(f, h)?,
        None => Inner { pieces: vec![Piece { value: f.clone(), needs: Vec::new(), at: Term::zero() }], far: Vec::new(), max: true },
    };
    let x = outer.var.as_str();
    let mut places: Vec<Term>;
    let mut ends: Option<[bool; 2]> = None;
    match &outer.dom {
        Dom::Finite(v) => places = v.clone(),
        Dom::Span(r) => {
            if r.lo.is_some() && r.lo_open || r.hi.is_some() && r.hi_open {
                return None;
            }
            places = one.turns(x)?;
            places.retain(|p| r.lo.as_ref().is_none_or(|l| order(p, l) == Some(1)) && r.hi.as_ref().is_none_or(|h| order(p, h) == Some(-1)));
            places.extend(r.lo.iter().chain(&r.hi).cloned());
            if places.is_empty() {
                places.push(Term::zero());
            }
            ends = Some([r.lo.is_none(), r.hi.is_none()]);
        }
    }
    // 並べる（比べられないものがあれば、答えない）
    for i in 0..places.len() {
        for j in 0..i {
            order(&places[i], &places[j])?;
        }
    }
    places.sort_by(|a, b| order(a, b).unwrap_or(0).cmp(&0));
    places.dedup_by(|a, b| order(a, b) == Some(0));
    // 間の点でも見る: 端の外と、となりどうしの中点
    let mut probes: Vec<(Term, Option<(usize, usize)>)> = Vec::new();
    if let Some([left, right]) = ends {
        for (k, w) in places.windows(2).enumerate() {
            probes.push((mul(vec![Term::rat(1, 2), add(vec![w[0].clone(), w[1].clone()])]), Some((k, k + 1))));
        }
        for (there, p, s) in [(left, places.first(), -1), (right, places.last(), 1)] {
            if there {
                for d in [1, 2, 1000] {
                    probes.push((add(vec![p?.clone(), Term::int(s * d)]), None));
                }
            }
        }
    }
    let mut best: Option<Term> = None;
    let mut values = Vec::new();
    for p in &places {
        let v = one.value(x, p)?;
        if let Some(v) = &v {
            best = Some(match best {
                None => v.clone(),
                Some(b) => if (order(v, &b)? > 0) == outer.max && order(v, &b)? != 0 { v.clone() } else { b },
            });
        }
        values.push(v);
    }
    let best = best?;
    let mut spans = Vec::new();
    let mut inside = vec![false; places.len()];
    for (p, gap) in &probes {
        let Some(v) = one.value(x, p)? else { continue };
        let d = order(&v, &best)?;
        // 候補の外で、もっとよい値（下がり続ける・取られない）なら、答えない
        if d != 0 && (d > 0) == outer.max {
            return None;
        }
        if d == 0 {
            let Some((a, b)) = gap else { return None };
            let same = |k: usize| values[k].as_ref().is_some_and(|v| order(v, &best) == Some(0));
            if !same(*a) || !same(*b) {
                return None;
            }
            inside[*a] = true;
            inside[*b] = true;
            match spans.last_mut() {
                Some((_, hi)) if *hi == places[*a] => *hi = places[*b].clone(),
                _ => spans.push((places[*a].clone(), places[*b].clone())),
            }
        }
    }
    let points = places.iter().enumerate().filter(|(k, _)| !inside[*k] && values[*k].as_ref().is_some_and(|v| order(v, &best) == Some(0))).map(|(_, p)| p.clone()).collect();
    Some((Best { value: complex_rows::neat(&best), points, spans }, one))
}

/// 1 つの最小・最大の書き方
struct Found {
    /// 文の始まりと終わり（字の番号）
    from: usize,
    to: usize,
    outer: Head,
    inner: Option<Head>,
    body: String,
    names: Vec<String>,
}

/// 決めた関数 `g(λ)` の右辺が最小・最大なら、その右辺
fn opened(body: &str, page: &Page) -> Option<(String, String)> {
    let s = Scan::new(body.trim())?;
    let Tok::Var(g) = s.tok(0)? else { return None };
    (s.tok(1) == Some(&Tok::LParen) && s.close(1)? + 1 == s.len_tokens()).then_some(())?;
    let (args, right) = page.function(g)?;
    let given = s.arguments(1, s.len_tokens() - 1);
    let same = args.len() == given.len() && args.iter().zip(&given).all(|(a, b)| crate::views::unwritten(b) == *a);
    let r = right.trim_start();
    (same && ["@min(", "@max(", "@inf(", "@sup(", "@choicemin(", "@choicemax("].iter().any(|w| r.starts_with(w))).then(|| (r.to_string(), g.clone()))
}

/// 本体の終わり: 直後の項。残りの和に束縛した文字があれば、関係の記号まで
fn extent(s: &Scan, from: usize, vars: &[&str]) -> Option<usize> {
    let n = s.len_tokens();
    let mut term = None;
    let mut k = from;
    let mut start = true;
    while k < n {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket | Tok::LMat => k = s.close(k)?,
            Tok::Plus | Tok::Minus if start => {}
            Tok::Plus | Tok::Minus => {
                term.get_or_insert(k);
            }
            Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Semi | Tok::Sym(_) => break,
            _ => {}
        }
        start = false;
        k += 1;
    }
    let term = term.unwrap_or(k);
    let uses = (term..k).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if vars.contains(&v.as_str())));
    Some(if uses { k } else { term })
}

fn find(line: &str, page: &Page) -> Vec<Found> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    let mut out: Vec<Found> = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        let made = (|| {
            let (outer, next) = head(&s, k, page)?;
            let second = head(&s, next, page);
            let start = second.as_ref().map_or(next, |h| h.1);
            let vars: Vec<&str> = std::iter::once(outer.var.as_str()).chain(second.iter().map(|h| h.0.var.as_str())).collect();
            let end = extent(&s, start, &vars).filter(|e| *e > start)?;
            let mut body = s.chars(s.start(start), s.end(end - 1));
            let mut inner = second.map(|h| h.0);
            let mut names = Vec::new();
            if inner.is_none() {
                if let Some((right, g)) = opened(&body, page) {
                    let t = Scan::new(&right)?;
                    let (h, at) = head(&t, 0, page)?;
                    let end = extent(&t, at, &[h.var.as_str(), outer.var.as_str()])?;
                    if end != t.len_tokens() || h.var == outer.var {
                        return None;
                    }
                    body = t.chars(t.start(at), t.len());
                    inner = Some(h);
                    names.push(g);
                }
            }
            Some((Found { from: s.start(k), to: s.end(end - 1), outer, inner, body, names }, end))
        })();
        match made {
            Some((f, end)) => {
                out.push(f);
                k = end;
            }
            None => k += 1,
        }
    }
    out
}

fn point_words(b: &Best, x: &str) -> String {
    let w = |t: &Term| complex_rows::words(&complex_rows::neat(t));
    let x = shown(x);
    let mut out: Vec<String> = Vec::new();
    if !b.points.is_empty() {
        out.push(format!("{x} = {}", b.points.iter().map(w).collect::<Vec<_>>().join(", ")));
    }
    out.extend(b.spans.iter().map(|(a, c)| format!("{} ≤ {x} ≤ {} のどれでも", w(a), w(c))));
    out.join("、")
}

fn word(h: &Head) -> &'static str {
    match (h.max, h.bound) {
        (true, false) => "max",
        (false, false) => "min",
        (true, true) => "sup",
        (false, true) => "inf",
    }
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let mut line = row.trim().to_string();
        let mut told = Told::default();
        let arg = line.starts_with("{argmin}") || line.starts_with("{argmax}");
        if arg {
            if let Some(t) = argument(&line, page, &mut told) {
                line = t;
                edit.rows.push((r, line, told));
            }
            continue;
        }
        if !["@min(", "@max(", "@inf(", "@sup(", "@choicemin(", "@choicemax("].iter().any(|w| line.contains(w)) || line.contains(['⦃', '∣', '⇒', '⇔', ';', '∧', '∨']) && !line.contains("@choice") || line.contains("@forall") || line.contains("@exists") {
            continue;
        }
        // 関数の定義の行は、そのまま
        if crate::parser::definition_head(&line).is_some_and(|h| page.function(&h.0).is_some()) {
            continue;
        }
        let found = find(&line, page);
        if !found.iter().any(|f| f.inner.is_some()) {
            continue;
        }
        let mut out = String::new();
        let mut from = 0;
        let chars: Vec<char> = line.chars().collect();
        let mut good = true;
        let related = Scan::new(&line).is_some_and(|s| s.outside(|t| matches!(t, Tok::Rel(Rel::Eq | Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge))));
        for f in &found {
            let letters: Vec<(&str, Term, crate::exact::assume::Props)> = std::iter::once(&f.outer).chain(&f.inner).map(|h| (h.var.as_str(), Term::Sym(h.var.clone()), crate::exact::assume::Props::REAL)).collect();
            // 2 つとも最小の積分 min_a min_b ∫(x²−a−bx)² は、射影（関数の空間の道）
            if f.inner.as_ref().is_some_and(|h| h.max == f.outer.max) && f.body.contains("@int(") {
                good = false;
                break;
            }
            let Ok(body) = page.term(&f.body, &letters) else {
                good = false;
                break;
            };
            let mut syms = Vec::new();
            solve::collect_syms(&body, &mut syms);
            if syms.iter().any(|s| !letters.iter().any(|l| l.0 == s)) {
                good = false;
                break;
            }
            let Some((best, one)) = solved(&body, &f.outer, f.inner.as_ref()) else {
                good = false;
                break;
            };
            out.extend(&chars[from..f.from]);
            out.push_str(&complex_rows::text(&best.value));
            from = f.to;
            told.uses(f.names.iter().cloned());
            told.uses(Scan::new(&chars[f.from..f.to].iter().collect::<String>()).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| page.taken(n) && !letters.iter().any(|l| l.0 == n)));
            let Some(h) = &f.inner else { continue };
            let (x, y) = (&f.outer.var, &h.var);
            let name = format!("{}_{} {}_{}", word(&f.outer), shown(x), word(h), shown(y));
            let mut text = format!("{name} は {}", complex_rows::words(&best.value));
            text.push_str(&format!("。{}", point_words(&best, x).trim_end_matches(" のどれでも")));
            if let ([p], []) = (best.points.as_slice(), best.spans.as_slice()) {
                let ys = one.places(x, p, &best.value);
                if !ys.is_empty() {
                    text.push_str(&format!("、{} = {}", shown(y), ys.iter().map(|t| complex_rows::words(&complex_rows::neat(t))).collect::<Vec<_>>().join(", ")));
                }
            }
            text.push_str(if best.spans.is_empty() { " で取る" } else { " のどれでも取る" });
            told.note(text);
            if !related {
                let other = solved(&body, h, Some(&f.outer));
                let back = format!("{}_{} {}_{}", word(h), shown(y), word(&f.outer), shown(x));
                if h.max != f.outer.max {
                    told.note(match other {
                        Some((o, _)) => {
                            let w = complex_rows::words(&o.value);
                            match order(&o.value, &best.value) {
                                Some(0) => format!("順を替えた {back} も {w}（等しい）"),
                                Some(s) if s > 0 => format!("順を替えた {back} は {w}（{name} ＜ {back}）"),
                                Some(_) => format!("順を替えた {back} は {w}（{back} ＜ {name}）"),
                                None => format!("順を替えた {back} は {w}"),
                            }
                        }
                        None => format!("順を替えた {back} は、この方法では決められません"),
                    });
                }
            }
        }
        if !good {
            continue;
        }
        out.extend(&chars[from..]);
        edit.rows.push((r, out, told));
    }
    Ok(edit)
}

/// `{argmin}_(x)f(x)`・`{argmin}_(x∈A)@max(y,0,1)f(x,y)`・`{argmin}_(x∈A)f(x)=1`
fn argument(line: &str, page: &Page, told: &mut Told) -> Option<String> {
    let s = Scan::new(line)?;
    if s.tok(1) != Some(&Tok::Sub) {
        return None;
    }
    let end = s.close(2)?;
    let inside = s.chars(s.end(2), s.start(end));
    let mut now = line.to_string();
    let mut hit = false;
    if crate::views::set_of_sets::name_of(&inside).is_some() {
        let x = crate::views::set_of_sets::name_of(&inside)?;
        told.note(format!("{} は実数全体を動くと読みました", shown(&x)));
        let mut rest = s.chars(s.end(end), s.len());
        // 直後の和も、x の式なら中身
        if !rest.trim_start().starts_with('(') && extent(&s, end + 1, &[&x]) == Some(s.len_tokens()) {
            rest = format!("({rest})");
        }
        now = format!("{}_({}∈ℝ){rest}", s.chars(0, s.end(0)), inside.trim());
        hit = true;
    }
    let s = Scan::new(&now)?;
    let end = s.close(2)?;
    // 中が最小・最大なら、点を正確に
    let max = matches!(s.tok(0), Some(Tok::Var(v)) if v == "argmax");
    let inside = s.chars(s.end(2), s.start(end));
    let (v, d) = inside.split_once('∈')?;
    let var = crate::views::set_of_sets::name_of(v)?;
    let whole = s.chars(s.end(end), s.len());
    let t = Scan::new(whole.trim())?;
    let cut = t.find_outside(|t| matches!(t, Tok::Rel(Rel::Eq)));
    let stop = cut.map_or(t.len(), |c| t.start(c));
    let mut left = format!("{}{}", s.chars(0, s.end(end)), t.chars(0, stop));
    if let Some((h, at)) = head(&t, 0, page).filter(|h| h.0.max != max) {
        let last = cut.unwrap_or(t.len_tokens());
        let body = t.chars(t.start(at), t.end(last - 1));
        let outer = Head { max, bound: false, var: var.clone(), dom: domain(d, page, 0)? };
        let letters = [(var.as_str(), Term::Sym(var.clone()), crate::exact::assume::Props::REAL), (h.var.as_str(), Term::Sym(h.var.clone()), crate::exact::assume::Props::REAL)];
        if let Some((best, _)) = page.term(&body, &letters).ok().and_then(|f| solved(&f, &outer, Some(&h))) {
            told.uses(Scan::new(&now).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| page.taken(n) && *n != var && *n != h.var));
            told.note(format!("取る点は {}", point_words(&best, &var)));
            left = match (best.points.as_slice(), best.spans.as_slice()) {
                // 取る点だけの上の定数の argmin（図・文は、今までの argmin の行と同じ道）
                (p, []) => format!("{}_({}∈⦃{}⦄)(0)", s.chars(0, s.end(0)), v.trim(), p.iter().map(complex_rows::text).collect::<Vec<_>>().join(",")),
                ([], [(a, b)]) => format!("{}_({}∈[{},{}])(0)", s.chars(0, s.end(0)), v.trim(), complex_rows::text(a), complex_rows::text(b)),
                _ => return hit.then_some(now),
            };
            hit = true;
        }
    }
    let Some(c) = cut else { return hit.then_some(left) };
    // argmin f = 1 は、取る点が 1 つだけで、それが 1
    let right = t.chars(t.end(c), t.len());
    // 取る点の集合との等号なので、\{2\} は小数部分でなく集合
    if let Some(set) = crate::textbook::braces::as_set(&right) {
        return Some(format!("{left}=({set})"));
    }
    let single = page.term(&right, &[]).is_ok_and(|v| v.is_number());
    if single {
        told.note("右辺の数は、取る点がその 1 つだけ、と読みました".to_string());
        return Some(format!("{left}=(⦃{}⦄)", right.trim()));
    }
    hit.then(|| format!("{left}={right}"))
}
