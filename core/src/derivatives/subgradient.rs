//! 劣微分 $\partial f(a)=\{s\mid f(x)\ge f(a)+s(x-a)\ (\forall x)\}$ と、クラークの劣微分 $\partial_Cf(a)$。値は数直線の集合。
//!
//! **劣微分**: $s$ が元 ⇔ $\sup_{x<a}q(x)\le s\le\inf_{x>a}q(x)$（$q(x)=\frac{f(x)-f(a)}{x-a}$）。両端は次の順で決める
//! 1. $q$ の極限（$x\to a$ と $x\to\pm\infty$）は端の候補。その値で「全部の $x$ で支える」と文の判定（[`crate::judge`]）が示せば、ちょうど端
//! 2. 示せなければ、上限・下限を式の計算で求める（[`crate::judge::bounds`]）
//!
//! どちらでも決まらなければ断る。見本の点だけで決めない。2 変数の関数は [`super::planes`]（平面の集合）
//!
//! **クラークの劣微分**: $a$ のそばでリプシッツ連続な $f$ の、導関数の極限の全部を含むいちばん小さい区間。左右それぞれの
//! $f'$ の極限（振動していれば上極限と下極限。[`crate::exact::limit::swing`]）の、いちばん小さい値からいちばん大きい値まで

use super::{function, letter, planes, limit_of, number, with_definitions, Edge};
use crate::exact::latex::to_engine;
use crate::exact::term::Term;
use crate::exact::values::real_sign;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};
use std::cell::RefCell;

/// 行の全体が $\partial f(a)$ のとき、書き直した集合の行に重ねる図（[`crate::views::support`]）の材料
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Support {
    /// 関数の名前（文の書き方）
    pub name: String,
    /// 点の座標
    pub at: Vec<f64>,
    pub slopes: Supports,
}

/// 支える傾きの集合（数で）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Supports {
    Empty,
    /// 1 変数: 下の端と上の端（無ければ ±∞）
    Between(f64, f64),
    /// 2 変数: 頂点（左回り）
    Hull(Vec<[f64; 2]>),
    /// 2 変数: 中心と、行列 $Q$ の成分 11, 12, 22
    Oval([f64; 2], [f64; 3]),
}

thread_local! {
    /// 書き直した行の文と、図の材料
    static SUPPORTS: RefCell<Vec<(String, Support)>> = const { RefCell::new(Vec::new()) };
}

/// 書き直した行の、図の材料
pub(crate) fn picture_of(source: &str) -> Option<Support> {
    SUPPORTS.with(|s| s.borrow().iter().rev().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 前の頼みの分を忘れる
pub(crate) fn forget() {
    SUPPORTS.with(|s| s.borrow_mut().clear());
}

/// 数直線の区間。空・端の無い側は None
pub(super) enum Slopes {
    Empty,
    Between(Option<Term>, Option<Term>),
}

impl Slopes {
    /// 符号を替えた傾きの集合
    pub(super) fn reversed(self) -> Slopes {
        use crate::exact::term::neg;
        match self {
            Slopes::Empty => Slopes::Empty,
            Slopes::Between(l, h) => Slopes::Between(h.map(neg), l.map(neg)),
        }
    }
}

/// 直積の因子に書く形
pub(super) fn interval(s: &Slopes) -> String {
    match s {
        Slopes::Empty => "∅".into(),
        Slopes::Between(Some(l), Some(h)) if l == h => format!("⦃{}⦄", to_engine(l)),
        Slopes::Between(l, h) => format!("{},{}", l.as_ref().map_or("(-∞".into(), |l| format!("[{}", to_engine(l))), h.as_ref().map_or("∞)".into(), |h| format!("{}]", to_engine(h)))),
    }
}

pub(super) fn not_above(a: &Term, b: &Term) -> Option<bool> {
    let d = crate::exact::term::sub(b.clone(), a.clone());
    if d.is_zero() || crate::exact::ball::is_zero(&d, &mut Vec::new()) == Some(true) {
        return Some(true);
    }
    real_sign(&d).map(|s| s >= 0)
}

/// 文が真か（全部の x で）
pub(super) fn always(text: &str, sheet: &Sheet) -> Option<bool> {
    let f = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
    crate::expand::isolated(|| crate::judge::truth(&f, sheet.params))
}

/// 差の商 q(x) の、a の片側（`right`: x > a）での下限・左側での上限。Err は「式では決まらない」
fn extreme(f: &str, a: &str, right: bool, sheet: &Sheet) -> Option<Edge> {
    use crate::judge::bounds::{exact, Nowhere};
    let names = crate::expand::names();
    let q = crate::parser::parse_with(&format!("(({f}(x)-{f}({a}))/(x-({a})))"), &names).ok()?;
    let q = crate::expand::isolated(|| crate::expand::expand(&q, sheet.params)).ok()?;
    let cond = crate::parser::parse_formula(&format!("x{}{a}", if right { ">" } else { "<" }), &names).ok()?;
    let found = crate::expand::isolated(|| exact(&q, &cond, vec!["x".into()], !right, false, sheet.params))?;
    Some(match found {
        // 場合分けの無い、数 1 つの答えだけ
        Ok(b) if b.endless.is_none() && b.empty.is_none() => {
            let t = crate::exact::term_of(&b.value, sheet.params)?;
            if !t.is_number() {
                return None;
            }
            Edge::At(t)
        }
        Err(Nowhere::Endless) => if right { Edge::Down } else { Edge::Up },
        // そちら側に f の定義されている点が無い
        Err(Nowhere::Empty) => Edge::Missing,
        _ => return None,
    })
}

/// a の片側での、商 q(x) の下限（右）・上限（左）。
///
/// q の極限（x → a と x → ±∞）は、下限（上限）の候補: 下限はどの極限の値よりも大きくない。その値で支えられることを示せれば、下限はちょうどその値。
/// 示し方は 2 つ: 不等式そのものか、なめらかな f の $f''\ge0$（凸なら q は増えるので、下限は x → a の値）
fn support(f: &str, a: &str, right: bool, sheet: &Sheet) -> Option<Edge> {
    let quotient = format!("(({f}(x)-{f}({a}))/(x-({a})))");
    let side = if right { 1 } else { -1 };
    let close = limit_of(&quotient, a, side, sheet);
    if close == Edge::Missing {
        return Some(close);
    }
    // 右は、値が限りなく小さくなれば下限は −∞
    let far = limit_of(&quotient, if right { "∞" } else { "-∞" }, 0, sheet);
    let (none, all) = if right { (Edge::Down, Edge::Up) } else { (Edge::Up, Edge::Down) };
    if close == none || far == none {
        return Some(none);
    }
    let mut best: Option<Term> = None;
    for e in [&close, &far] {
        match e {
            Edge::At(t) => {
                best = Some(match best {
                    Some(b) if not_above(&b, t)? == right => b,
                    _ => t.clone(),
                });
            }
            e if *e == all => {}
            Edge::Swing(l, h) => best = Some(match best {
                Some(b) => if right { if not_above(&b, l)? { b } else { l.clone() } } else if not_above(h, &b)? { b } else { h.clone() },
                None => if right { l.clone() } else { h.clone() },
            }),
            _ => {}
        }
    }
    let range = format!("x{}{a}", if right { ">" } else { "<" });
    if let Some(s) = &best {
        if always(&format!("@forall(x) ({range}⇒{f}(x)>={f}({a})+({})(x-({a})))", to_engine(s)), sheet) == Some(true) {
            return Some(Edge::At(s.clone()));
        }
    }
    if let Edge::At(s) = &close {
        let body = crate::exact::vanish::term(&format!("{f}(x)"), sheet.params).ok()?.0;
        if super::distribution::entire(&body) && always(&format!("@forall(x) ({range}⇒{f}''(x)>=0)"), sheet) == Some(true) {
            return Some(Edge::At(s.clone()));
        }
    }
    None
}

/// 定義のとおりの劣微分
pub(super) fn slopes(f: &str, a: &str, sheet: &Sheet) -> Result<Slopes, String> {
    everywhere(f, a, sheet).or_else(|e| super::supports::inside(f, a, sheet).ok_or(e))
}

/// 全部の点で値のある関数の劣微分
fn everywhere(f: &str, a: &str, sheet: &Sheet) -> Result<Slopes, String> {
    let quotient = format!("(({f}(x)-{f}({a}))/(x-({a})))");
    if let (Edge::At(l), Edge::At(r)) = (limit_of(&quotient, a, -1, sheet), limit_of(&quotient, a, 1, sheet)) {
        if not_above(&l, &r) == Some(false) {
            // 左の傾きが右の傾きより大きい（上にとがった点）
            return Ok(Slopes::Empty);
        }
        // 元かもしれないのは 1 つだけで、それが元でない
        if l == r && always(&format!("@forall(x) {f}(x)>={f}({a})+({})(x-({a}))", to_engine(&l)), sheet) == Some(false) {
            return Ok(Slopes::Empty);
        }
    }
    if super::supports::steps(f, a, sheet) {
        return Ok(Slopes::Empty);
    }
    let end = |right: bool| support(f, a, right, sheet).or_else(|| extreme(f, a, right, sheet));
    let (Some(low), Some(high)) = (end(false), end(true)) else {
        return Err("全部の x で f(x) ≥ f(a) + s(x − a) となる s の範囲を、式の計算では決められませんでした（多項式・絶対値・max・指数関数で書いた f なら計算できます）".into());
    };
    Ok(match (low, high) {
        (Edge::Up, _) | (_, Edge::Down) => Slopes::Empty,
        (Edge::Missing, Edge::Missing) => Slopes::Between(None, None),
        (Edge::At(l), Edge::Missing) => Slopes::Between(Some(l), None),
        (Edge::Missing, Edge::At(h)) => Slopes::Between(None, Some(h)),
        (Edge::At(l), Edge::At(h)) => match not_above(&l, &h) {
            Some(true) => Slopes::Between(Some(l), Some(h)),
            Some(false) => Slopes::Empty,
            None => return Err("劣微分の両端の大小を決められませんでした".into()),
        },
        _ => return Err("劣微分の両端を決められませんでした".into()),
    })
}

/// max・min を絶対値の式に直してから微分した、導関数の片側の極限
fn slope_with_corners(f: &str, a: &str, side: i32, sheet: &Sheet) -> Option<Edge> {
    use crate::exact::{diff, limit};
    let t = limit::plain_max(&crate::exact::vanish::term(&format!("{f}(x)"), sheet.params).ok()?.0);
    let d = diff::diff(&t, "x").ok()?;
    match limit::limit(&d, "x", &limit::Point::Finite(number(a, sheet)?), side).ok()? {
        limit::Lim::Value(v) if v.is_number() => Some(Edge::At(v)),
        limit::Lim::Value(_) => None,
        limit::Lim::PlusInf => Some(Edge::Up),
        limit::Lim::MinusInf => Some(Edge::Down),
    }
}

/// クラークの劣微分
fn clarke(f: &str, a: &str, sheet: &Sheet) -> Result<Slopes, String> {
    let not_lipschitz = |why: &str| Err(format!("クラークの劣微分は、{a} のそばでリプシッツ連続な関数で決まります（{why}）"));
    let at = number(&format!("{f}({a})"), sheet).ok_or_else(|| format!("{f}({a}) の値が決まりません"))?;
    let mut ends: Vec<Term> = Vec::new();
    for side in [-1, 1] {
        let word = if side > 0 { "右" } else { "左" };
        match limit_of(&format!("{f}(x)"), a, side, sheet) {
            Edge::At(v) if not_above(&v, &at) == Some(true) && not_above(&at, &v) == Some(true) => {}
            Edge::Open(w) => return Err(format!("{f} の{word}からの極限を決められませんでした（{w}）")),
            _ => return not_lipschitz(&format!("この点で{word}からつながっていません")),
        }
        let slope = match limit_of(&format!("{f}'(x)"), a, side, sheet) {
            Edge::Open(w) => slope_with_corners(f, a, side, sheet).unwrap_or(Edge::Open(w)),
            e => e,
        };
        match slope {
            Edge::At(v) => ends.push(v),
            Edge::Swing(l, h) => ends.extend([l, h]),
            Edge::Up | Edge::Down => return not_lipschitz(&format!("{word}から近づくと、傾きに限りがありません")),
            Edge::Missing => return not_lipschitz(&format!("{word}側で定義されていません")),
            Edge::Open(w) => return Err(format!("{f}′ の{word}からの極限を決められませんでした（{w}）")),
        }
    }
    let mut out = (ends[0].clone(), ends[0].clone());
    for e in &ends[1..] {
        let order = |a: &Term, b: &Term| not_above(a, b).ok_or("クラークの劣微分の両端の大小を決められませんでした");
        if order(e, &out.0)? {
            out.0 = e.clone();
        }
        if order(&out.1, e)? {
            out.1 = e.clone();
        }
    }
    Ok(Slopes::Between(Some(out.0), Some(out.1)))
}

pub(super) fn text(s: &Slopes, v: &str) -> String {
    match s {
        Slopes::Empty => "∅".into(),
        Slopes::Between(None, None) => "ℝ".into(),
        Slopes::Between(Some(l), Some(h)) if l == h => format!("⦃{}⦄", to_engine(l)),
        // 新しく打った区間の行と同じ文
        Slopes::Between(l, h) => {
            let (a, b) = (l.as_ref().map_or("(-∞".into(), |l| format!("[{}", to_engine(l))), h.as_ref().map_or("∞)".into(), |h| format!("{}]", to_engine(h))));
            format!("⦃{v}∣{v}∈({a},{b})⦄")
        }
    }
}

/// 注に書く区間「[−1, 2]」
pub(super) fn shown(s: &Slopes) -> String {
    let n = |t: &Option<Term>, inf: &str| t.as_ref().map_or(inf.into(), |t| crate::exact::plain::text(t).unwrap_or_else(|| to_engine(t)));
    match s {
        Slopes::Empty => "∅（空）".into(),
        Slopes::Between(Some(l), Some(h)) if l == h => format!("{{{}}}", n(&Some(l.clone()), "")),
        Slopes::Between(l, h) => format!(
            "{}{}, {}{}",
            if l.is_some() { '[' } else { '(' },
            n(l, "−∞"),
            n(h, "∞"),
            if h.is_some() { ']' } else { ')' }
        ),
    }
}

/// 書き方 1 つ: 関数の名前・引数の文・始まりと終わりの字句・クラークか
struct Found {
    name: String,
    at: String,
    from: usize,
    to: usize,
    clarke: bool,
}

/// 字句 `k` からの `∂f(a)`・`∂^(°)f(a)`・`@diff(C) f(a)`・`∂_(C)f(a)`。`f` は 1 変数の関数の名前か
fn found(s: &Scan, k: usize, own_c: bool, f: &dyn Fn(&str) -> bool) -> Option<Found> {
    let (next, clarke) = match s.tok(k)? {
        Tok::Sym('∂') => match (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(_), Some(Tok::RParen)) if s.chars(s.start(k), s.end(k + 4)).contains('°') => (k + 5, true),
            (Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Var(c)), Some(Tok::RParen)) if c == "C" && !own_c => (k + 5, true),
            _ => (k + 1, false),
        },
        Tok::Op(o) if o == "diff" && !own_c && matches!(s.tok(k + 2), Some(Tok::Var(c)) if c == "C") && s.tok(k + 3) == Some(&Tok::RParen) => (k + 4, true),
        _ => return None,
    };
    let Tok::Var(name) = s.tok(next)? else { return None };
    if s.tok(next + 1) != Some(&Tok::LParen) || !f(name) {
        return None;
    }
    let to = s.close(next + 1)?;
    let args = s.arguments(next + 1, to);
    Some(Found { name: name.clone(), at: args.join(","), from: k, to, clarke })
}

fn keep(text: &str, p: Support) {
    SUPPORTS.with(|s| s.borrow_mut().push((text.into(), p)));
}

fn supports(s: &planes::Shape) -> Supports {
    let n = |t: &Term| planes::float(t).unwrap_or(f64::NAN);
    match s {
        planes::Shape::Empty => Supports::Empty,
        planes::Shape::Hull(v) => Supports::Hull(v.iter().map(|p| [n(&p[0]), n(&p[1])]).collect()),
        planes::Shape::Oval { c, q } => Supports::Oval([n(&c[0]), n(&c[1])], [n(&q[0]), n(&q[1]), n(&q[2])]),
    }
}

/// 2 変数の関数 `g` の、点 `at`（`0,0`・点の名前 `p`）での劣微分・点の文・点の数
fn in_plane(g: &str, at: &str, sheet: &Sheet) -> Result<(planes::Shape, String, Option<Vec<f64>>), String> {
    let shown = crate::expand::screen_name(g.trim_matches(['{', '}']));
    let wrong = || format!("劣微分 ∂{shown}({at}) の点は、数かスライダーの組 (a, b) で書いてください");
    let Some(Term::Tuple(p)) = crate::exact::evaluate_term(&format!("({at})"), sheet.params).ok().map(|t| t.0) else { return Err(wrong()) };
    let [a, b] = p.as_slice() else { return Err(wrong()) };
    if ![a, b].iter().all(|t| super::real(t) && !t.has_division_by_zero()) {
        return Err(wrong());
    }
    let set = planes::slopes(g, [a.clone(), b.clone()], sheet)?;
    let text = match at.split(',').collect::<Vec<_>>().as_slice() {
        [a, b] => format!("{}, {}", super::point_text(a, sheet), super::point_text(b, sheet)),
        _ => super::point_text(at, sheet),
    };
    Ok((set, text, planes::float(a).zip(planes::float(b)).map(|(a, b)| vec![a, b])))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('∂') && !line.contains("@diff(C)") || line.contains("/(∂") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 値が数の関数だけ（f(x) = {…} は集合の族で、∂ は境界）
    let numeric = |n: &str| function(sheet, n).is_some_and(|(_, r)| !r.contains(['⦃', '⦄', '∪', '∩', '∅', 'ℝ', 'ℤ', '×', '∈']) && !r.contains("@big"));
    let own_c = super::taken(sheet, "C");
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let Some(f) = found(&s, k, own_c, &numeric) else {
            k += 1;
            continue;
        };
        let (args, _) = function(sheet, &f.name).unwrap_or_default();
        let name = crate::expand::screen_name(&f.name);
        let what = if f.clarke { "クラークの劣微分" } else { "劣微分" };
        let g = crate::views::written(&f.name);
        let whole = from == 0 && f.from == 0 && f.to + 1 == s.len_tokens();
        if args.len() == 2 && !f.clarke {
            let (set, at, numbers) = with_definitions(sheet, || in_plane(&g, &f.at, sheet))?;
            notes.push(format!("∂{name}({at}) = {}（劣微分。支える平面の傾き）", planes::shown(&set)));
            let t = planes::text(&set);
            if let (true, Some(at)) = (whole, numbers) {
                keep(&t, Support { name: g, at, slopes: supports(&set) });
            }
            let mut names = vec![f.name.clone()];
            names.extend(super::slope::names(&f.at, sheet));
            out.push_str(&s.chars(from, s.start(f.from)));
            out.push_str(&t);
            from = s.end(f.to);
            k = f.to + 1;
            super::remember(names);
            continue;
        }
        if args.len() > 2 && !f.clarke {
            let at = super::direction::components(&f.at.split(',').map(String::from).collect::<Vec<_>>(), args.len(), sheet).ok_or_else(|| format!("劣微分 ∂{name}({}) の点は、{} つの成分で書いてください", f.at, args.len()))?;
            let (t, said) = with_definitions(sheet, || super::supports::separable(&g, &args, &at, sheet))?;
            notes.push(format!("∂{name}({}) = {said}（劣微分。変数ごとの劣微分の直積）", at.join(", ")));
            let mut names = vec![f.name.clone()];
            names.extend(super::slope::names(&f.at, sheet));
            out.push_str(&s.chars(from, s.start(f.from)));
            out.push_str(&t);
            from = s.end(f.to);
            k = f.to + 1;
            super::remember(names);
            continue;
        }
        if args.len() != 1 {
            return Err(format!("{what}は、1 変数の関数で計算できます（{name} は {} 変数です）", args.len()));
        }
        let (set, at, place) = with_definitions(sheet, || {
            let Some(place) = number(&f.at, sheet) else {
                return Err(format!("{what} ∂{name}({}) の点は、数かスライダーで書いてください", f.at));
            };
            let set = if f.clarke { clarke(&g, &f.at, sheet) } else { slopes(&g, &f.at, sheet) }?;
            Ok((set, super::point_text(&f.at, sheet), planes::float(&place)))
        })?;
        notes.push(format!("∂{}{name}({}) = {}（{what}）", if f.clarke { "°" } else { "" }, at, shown(&set)));
        // 値を式に入れてしまうので、使った名前を覚えておく
        let mut names = vec![f.name.clone()];
        names.extend(super::slope::names(&f.at, sheet));
        let v = if crate::generic::uses(line, "x") { letter(sheet, &[line]) } else { "x".into() };
        out.push_str(&s.chars(from, s.start(f.from)));
        let t = text(&set, &v);
        if let (true, false, Some(a)) = (whole, f.clarke, place) {
            let end = |t: &Option<Term>, far: f64| t.as_ref().map_or(Some(far), planes::float);
            let slopes = match &set {
                Slopes::Empty => Some(Supports::Empty),
                Slopes::Between(l, h) => end(l, f64::NEG_INFINITY).zip(end(h, f64::INFINITY)).map(|(l, h)| Supports::Between(l, h)),
            };
            if let Some(slopes) = slopes {
                keep(&t, Support { name: g, at: vec![a], slopes });
            }
        }
        out.push_str(&t);
        from = s.end(f.to);
        k = f.to + 1;
        super::remember(names);
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}
