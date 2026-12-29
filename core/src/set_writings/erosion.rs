//! 平行移動して入る点の集合（エロージョン）$A\ominus B=\{t\mid t+B\subseteq A\}$ と、和 $A\oplus B=A+B$。
//!
//! - 条件 $t+B\subseteq A$ は、定義のとおり $\forall b\in B,\ t+b\in A$ に、$(t+B)\cap A\ne\varnothing$ は $\exists b\in B,\ t+b\in A$ に。
//!   数直線は、この形で今までの道が端の開閉まで厳密に解く
//! - 平面では、$A$ が半平面 $\alpha x+\beta y\le\gamma$ と円板 $\lvert p-c\rvert\le R$（とその外側）の共通部分のとき、条件ごとに $b$ を消す（[`Shape`]）:
//!   半平面は $B$ の支持関数だけ内へ、円板は半径を $R-r$ に。$B$ は点の並び・長方形・円板。どちらかがほかの形なら、$\forall b\in B$ のまま
//! - $B$ が点の並びなら、$A$ がどんな集合でも、条件を点の数だけ並べる
//!
//! $x\ominus y=\dots$ と決めた演算の行があれば、その演算（この段は何もしない）。対称差は $A\triangle B$

use std::cmp::Ordering;

use super::{builder, conditions, factor, factor_before, interval, placed, rational, sets_in, tuple, Page, Told};
use crate::exact::latex::to_engine;
use crate::exact::limit::Point;
use crate::exact::num::Rat;
use crate::exact::term::{add, mul, neg, pow, Term};
use crate::textbook::root_counts::{meet, pieces, sorted, whole, Span};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 平面の条件 1 つ
enum Shape {
    /// a x + b y ≤ c（`strict` なら <）
    Half { a: Rat, b: Rat, c: Rat, strict: bool },
    /// (x − p)² + (y − q)² と r² の比べ。`inside` なら以下、でなければ以上
    Disc { center: (Rat, Rat), square: Rat, inside: bool, strict: bool },
}

/// 動かす集合 B の形
enum Moved {
    /// 端の点（`whole` なら、どれも B に入る）
    Corners { points: Vec<(Rat, Rat)>, whole: bool },
    Disc { center: (Rat, Rat), square: Rat, strict: bool },
}

/// x, y の多項式の次数の上限（多項式でなければ None）
fn degree(t: &Term) -> Option<i64> {
    match t {
        Term::Num(_) => Some(0),
        Term::Sym(s) if s == "x" || s == "y" => Some(1),
        Term::Add(v) => v.iter().map(degree).try_fold(0, |a, d| Some(a.max(d?))),
        Term::Mul(v) => v.iter().map(degree).try_fold(0, |a, d| Some(a + d?)),
        Term::Pow(b, e) => {
            let e = e.as_rat().filter(|e| e.denominator().is_one())?;
            let e = i64::try_from(e.numerator().clone()).ok().filter(|e| (0..=8).contains(e))?;
            Some(degree(b)? * e)
        }
        _ => None,
    }
}

/// 点の文字を x, y にした、2 次以下の式の係数 [x², xy, y², x, y, 1]
fn quadratic(text: &str, letters: &[String; 2], page: &Page) -> Option<[Rat; 6]> {
    let s = crate::generic::Scan::new(text)?;
    if s.names().iter().any(|n| !letters.contains(n) && !page.params.contains_key(n)) {
        return None;
    }
    let own = [letters[0].as_str(), letters[1].as_str()];
    // 同時に x, y へ（名前が入れ替わっていても）
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(crate::parser::Tok::Var(n)) = s.tok(k) else { continue };
        let Some(j) = own.iter().position(|o| o == n) else { continue };
        out += &s.chars(from, s.start(k));
        out += ["x", "y"][j];
        from = s.end(k);
    }
    out += &s.chars(from, s.len());
    let mut params = page.params.clone();
    params.remove("x");
    params.remove("y");
    let t = crate::exact::convert_source_with(&out, &params, 100_000).0.ok()?.term;
    if degree(&t)? > 2 {
        return None;
    }
    let at = |x: i64, y: i64| -> Option<Rat> {
        let v = crate::exact::diff::subst(&crate::exact::diff::subst(&t, "x", &Term::int(x)), "y", &Term::int(y));
        v.as_rat().cloned()
    };
    let half = Rat::from(1) / Rat::from(2);
    let f = at(0, 0)?;
    let (p, m) = (at(1, 0)?, at(-1, 0)?);
    let (q, n) = (at(0, 1)?, at(0, -1)?);
    let a = (&p + &m) * &half - &f;
    let d = (&p - &m) * &half;
    let c = (&q + &n) * &half - &f;
    let e = (&q - &n) * &half;
    let b = at(1, 1)? - &a - &c - &d - &e - &f;
    Some([a, b, c, d, e, f])
}

/// 条件 `式 記号 式` を、平面の条件 1 つに（2 つ以上並んだ 0≤x≤2 は、その数だけ）
fn shapes(cond: &str, letters: &[String; 2], page: &Page) -> Option<Vec<Shape>> {
    let s = crate::generic::Scan::new(cond)?;
    let mut parts = Vec::new();
    let mut marks = Vec::new();
    let mut from = 0;
    for k in (0..s.len_tokens()).filter(|k| s.around(*k).is_empty()) {
        if let Some(crate::parser::Tok::Rel(r)) = s.tok(k) {
            parts.push(s.chars(from, s.start(k)));
            marks.push(*r);
            from = s.end(k);
        }
    }
    parts.push(s.chars(from, s.len()));
    if marks.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for (k, r) in marks.iter().enumerate() {
        use crate::parser::Rel;
        // f ≤ 0 の形に
        let (l, g, strict) = match r {
            Rel::Le | Rel::Lt => (&parts[k], &parts[k + 1], *r == Rel::Lt),
            Rel::Ge | Rel::Gt => (&parts[k + 1], &parts[k], *r == Rel::Gt),
            Rel::Eq => return None,
        };
        let [a, b, c, d, e, f] = quadratic(&format!("({l})-({g})"), letters, page)?;
        if b != Rat::ZERO || a != c {
            return None;
        }
        out.push(if a == Rat::ZERO {
            if d == Rat::ZERO && e == Rat::ZERO {
                return None;
            }
            Shape::Half { a: d, b: e, c: -f, strict }
        } else {
            let two = Rat::from(2);
            let center = (-(&d / (&two * &a)), -(&e / (&two * &a)));
            let square = &center.0 * &center.0 + &center.1 * &center.1 - &f / &a;
            Shape::Disc { center, square, inside: a > Rat::ZERO, strict }
        });
    }
    Some(out)
}

/// 平面の集合の、条件の並び（読めなければ None）
fn plane(text: &str, page: &Page, told: &mut Told) -> Option<Vec<Shape>> {
    let t = page.spelled(text, told);
    let factors = split(t, |c| c == '×');
    if let [p, q] = factors[..] {
        let mut out = Vec::new();
        for (k, f) in [p, q].into_iter().enumerate() {
            let (a, lo, b, hi) = interval(page.spelled(f, told)).or_else(|| marked(page.spelled(f, told)))?;
            for (end, on, low) in [(a, lo, true), (b, hi, false)] {
                if end.trim().trim_start_matches(['-', '−', '+']) == "∞" {
                    continue;
                }
                let v = rational(end, page.params)?;
                let one = if low { Rat::from(-1) } else { Rat::from(1) };
                let (x, y) = if k == 0 { (one, Rat::ZERO) } else { (Rat::ZERO, one) };
                out.push(Shape::Half { a: x, b: y, c: if low { -v } else { v }, strict: !on });
            }
        }
        return Some(out);
    }
    let (head, cond) = builder(t)?;
    let v = tuple(head).filter(|v| v.len() == 2)?;
    let letters = [name_of(v[0])?, name_of(v[1])?];
    let mut out = Vec::new();
    for c in conditions(cond) {
        // (x,y)∈A×B の印
        if let Some((_, set)) = c.split_once('∈').filter(|(l, _)| tuple(l).is_some_and(|l| l == v)) {
            if !matches!(bare(set), "ℝ^(2)" | "[-∞,∞]×[-∞,∞]") {
                out.extend(plane(set, page, told)?);
            }
            continue;
        }
        out.extend(shapes(c, &letters, page)?);
    }
    (!out.is_empty()).then_some(out)
}

/// 印の付いた区間 `⦃x∣x∈([0,2])⦄`
fn marked(text: &str) -> Option<(&str, bool, &str, bool)> {
    let (v, c) = builder(text)?;
    interval(bare(c.strip_prefix(v)?.trim_start().strip_prefix('∈')?))
}

/// 動かす集合の形
fn moved(text: &str, page: &Page, told: &mut Told) -> Option<Moved> {
    let t = page.spelled(text, told);
    if let Some(points) = listed(t, page) {
        return Some(Moved::Corners { points, whole: true });
    }
    let all = plane(text, page, told)?;
    if let [Shape::Disc { center, square, inside: true, strict }] = &all[..] {
        return (*square > Rat::ZERO).then(|| Moved::Disc { center: center.clone(), square: square.clone(), strict: *strict });
    }
    // 軸に平行な長方形
    let mut ends: [[Option<Rat>; 2]; 2] = Default::default();
    let mut whole = true;
    for s in &all {
        let Shape::Half { a, b, c, strict } = s else { return None };
        let (axis, k) = match (*a == Rat::ZERO, *b == Rat::ZERO) {
            (false, true) => (0, a),
            (true, false) => (1, b),
            _ => return None,
        };
        let side = usize::from(*k > Rat::ZERO);
        if ends[axis][side].replace(c / k).is_some() {
            return None;
        }
        whole &= !strict;
    }
    let [[Some(a), Some(b)], [Some(c), Some(d)]] = ends else { return None };
    // 空の集合は、どの t でも入ってしまう
    if a > b || c > d || !whole && (a == b || c == d) {
        return None;
    }
    let points = [(&a, &c), (&a, &d), (&b, &c), (&b, &d)].into_iter().map(|(p, q)| (p.clone(), q.clone())).collect();
    Some(Moved::Corners { points, whole })
}

/// 点の並び `⦃(0,0),(1,0)⦄`
fn listed(text: &str, page: &Page) -> Option<Vec<(Rat, Rat)>> {
    let inner = braced(text)?;
    if !outside(inner, |c| "∣…".contains(c)).is_empty() {
        return None;
    }
    split(inner, |c| c == ',').into_iter().map(|p| tuple(p).filter(|v| v.len() == 2).and_then(|v| Some((rational(v[0], page.params)?, rational(v[1], page.params)?)))).collect()
}

fn num(q: &Rat) -> Term {
    Term::Num(q.clone())
}

/// 有理数の平方根の式
fn root(q: &Rat) -> Term {
    pow(num(q), Term::rat(1, 2))
}

fn simple(t: Term) -> Term {
    crate::exact::simplify::simplify(&t, &Default::default(), Default::default(), &crate::exact::Budget::new(50_000))
}

/// 条件 1 つを、t の点の条件の文に（決まらなければ None。空なら `x<x`）
fn shrunk(s: &Shape, b: &Moved, [x, y]: &[String; 2]) -> Option<String> {
    // (x + u, y + v) の、u を足した文
    let plus = |l: &str, q: &Rat| if *q == Rat::ZERO { l.to_string() } else { format!("({l}+{})", to_engine(&num(q))) };
    let mark = |strict: bool, inside: bool| match (strict, inside) {
        (true, true) => "<",
        (false, true) => "<=",
        (true, false) => ">",
        (false, false) => ">=",
    };
    match (s, b) {
        (Shape::Half { a, b: k, c, strict }, _) => {
            let (top, reached) = match b {
                Moved::Corners { points, whole } => (num(&points.iter().map(|(u, v)| a * u + k * v).max()?), *whole),
                Moved::Disc { center, square, strict } => {
                    (add(vec![num(&(a * &center.0 + k * &center.1)), root(&(square * (a * a + k * k)))]), !strict)
                }
            };
            // 開いた A と、端の点の一部だけが B に入る長方形
            if *strict && !reached && matches!(b, Moved::Corners { .. }) {
                return None;
            }
            let side = |q: &Rat, l: &str| match () {
                _ if *q == Rat::ZERO => None,
                _ if *q == Rat::from(1) => Some(l.to_string()),
                _ => Some(format!("{}*{l}", to_engine(&num(q)))),
            };
            let left: Vec<String> = [side(a, x), side(k, y)].into_iter().flatten().collect();
            let right = simple(add(vec![num(c), neg(top)]));
            Some(format!("{}{}{}", left.join("+"), mark(*strict && reached, true), to_engine(&right)))
        }
        (Shape::Disc { center, square, inside: true, strict }, Moved::Corners { points, whole }) => {
            if *strict && !whole {
                return None;
            }
            let one = |(u, v): &(Rat, Rat)| format!("({}^2+{}^2{}{})", plus(x, &(u - &center.0)), plus(y, &(v - &center.1)), mark(*strict, true), to_engine(&num(square)));
            Some(points.iter().map(one).collect::<Vec<_>>().join("∧"))
        }
        (Shape::Disc { .. }, Moved::Corners { .. }) => None,
        (Shape::Disc { center, square, inside, strict }, Moved::Disc { center: m, square: r, strict: open }) => {
            let (p, q) = (plus(x, &(&m.0 - &center.0)), plus(y, &(&m.1 - &center.1)));
            let strict = *strict && !open;
            if *inside {
                match square.cmp(r) {
                    Ordering::Less => return Some(format!("{x}<{x}")),
                    Ordering::Equal if strict => return Some(format!("{x}<{x}")),
                    // 1 点
                    Ordering::Equal => return Some(format!("({p}=0)∧({q}=0)")),
                    Ordering::Greater => {}
                }
            } else if *square <= Rat::ZERO {
                return None;
            }
            // (R ∓ r)²
            let cross = mul(vec![Term::int(if *inside { -2 } else { 2 }), root(&(square * r))]);
            let bound = simple(add(vec![num(&(square + r)), cross]));
            Some(format!("{p}^2+{q}^2{}{}", mark(strict, *inside), to_engine(&bound)))
        }
    }
}

/// `t+B`・`B+t`・`⦃t⦄+B`・`t-B` の、B と符号（t は点の文字か、文字の組）
fn sum<'a>(text: &'a str, point: &str, page: &Page) -> Option<(&'a str, bool)> {
    let t = bare(text);
    let marks = outside(t, |c| c == '+' || c == '-');
    let [(k, sign)] = marks[..] else { return None };
    let (a, b) = (t[..k].trim(), t[k + 1..].trim());
    let own = |s: &str| {
        // {t}+B の {t} は、小数部分の字でも届く
        let one = crate::textbook::braces::as_set(s);
        let s = bare(one.as_deref().unwrap_or(s));
        let s = braced(s).map_or(s, str::trim);
        s.replace(' ', "") == point.replace(' ', "")
    };
    if own(a) && page.is_set(b) {
        Some((b, sign == '-'))
    } else if sign == '+' && own(b) && page.is_set(a) {
        Some((a, false))
    } else {
        None
    }
}

/// 点 `point` の条件: どの b∈B でも（`some` なら、ある b で）t+b∈A
fn spelled(point: &[String], b: &str, minus: bool, a: &str, some: bool, page: &Page) -> Option<String> {
    let busy = format!("{} {a} {b}", point.join(" "));
    let from: [&[&str]; 3] = [&["b", "u", "p", "r"], &["v", "q", "c", "k"], &["w", "s", "h", "l"]];
    let own: Vec<String> = from.iter().take(point.len()).map(|f| page.letter(&busy, f)).collect::<Option<_>>()?;
    let sign = if minus { '-' } else { '+' };
    let group = |v: &[String]| if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(",")) };
    let at = group(&point.iter().zip(&own).map(|(t, b)| format!("{t}{sign}{b}")).collect::<Vec<_>>());
    Some(format!("@{}({}∈{b}) {at}∈{a}", if some { "exists" } else { "forall" }, group(&own)))
}

/// A と B から、エロージョンの条件（点の文字 `point`）
fn eroded(point: &[String], b: &str, minus: bool, a: &str, page: &Page, told: &mut Told) -> Option<String> {
    if let [t] = point {
        let mut own = Told::default();
        if let Some(v) = on_line(a, b, minus, false, page, &mut own) {
            own.names.iter().for_each(|n| told.uses(n));
            return Some(format!("{t}∈({})", line_text(&v)));
        }
    }
    if let ([x, y], false) = (point, minus) {
        let letters = [x.clone(), y.clone()];
        let mut own = Told::default();
        if let Some(points) = listed(page.spelled(b, &mut own), page).filter(|p| !p.is_empty() && p.len() <= 64) {
            let one = |(u, v): &(Rat, Rat)| format!("(({x}+{},{y}+{})∈{a})", to_engine(&num(u)), to_engine(&num(v)));
            let text = points.iter().map(one).collect::<Vec<_>>().join("∧");
            // 点の並びだけなら、A の条件に直に入れられる
            if plane(a, page, &mut Told::default()).is_none() {
                own.names.iter().for_each(|n| told.uses(n));
                return Some(text);
            }
        }
        if let (Some(shapes), Some(m)) = (plane(a, page, &mut own), moved(b, page, &mut own)) {
            let parts: Option<Vec<String>> = shapes.iter().map(|s| shrunk(s, &m, &letters)).collect();
            if let Some(parts) = parts {
                own.names.iter().for_each(|n| told.uses(n));
                return Some(parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧"));
            }
        }
    }
    spelled(point, b, minus, a, false, page)
}

/// 端の値の和・差（∞ なら ∞）
fn moved_end(a: &Point, b: &Point, minus: bool) -> Option<Point> {
    Some(match (a, b) {
        (Point::Finite(a), Point::Finite(b)) => Point::Finite(simple(add(vec![a.clone(), if minus { neg(b.clone()) } else { b.clone() }]))),
        // 限りの無い B の端は、呼ぶ側で見る
        (a, Point::Finite(_)) => a.clone(),
        _ => return None,
    })
}

/// 数直線の範囲の並びの文
pub(super) fn line_text(v: &[Span]) -> String {
    let end = |p: &Point| match p {
        Point::MinusInf => "-∞".to_string(),
        Point::PlusInf => "∞".into(),
        Point::Finite(t) => to_engine(t),
    };
    if v.is_empty() {
        return "∅".into();
    }
    let one = |s: &Span| match (&s.lo.0, &s.hi.0) {
        // ℝ=… の行は、記号の決め直しと読まれる
        (Point::MinusInf, Point::PlusInf) => "⦃x∣x∈ℝ⦄".to_string(),
        _ if s.kind() == Some(Some(false)) => format!("⦃{}⦄", end(&s.lo.0)),
        _ => format!("{}{},{}{}", if s.lo.1 { '[' } else { '(' }, end(&s.lo.0), end(&s.hi.0), if s.hi.1 { ']' } else { ')' }),
    };
    v.iter().map(one).collect::<Vec<_>>().join("∪")
}

/// 円板 A と円板 B で、ある b∈B で p±b∈A となる p の条件（中心を B の中心だけずらした、半径が和の円板）
fn touched(point: &[String], b: &str, minus: bool, a: &str, page: &Page, told: &mut Told) -> Option<String> {
    let [x, y] = point else { return None };
    let mut own = Told::default();
    let [Shape::Disc { center, square, inside: true, strict }] = &plane(a, page, &mut own)?[..] else { return None };
    let Moved::Disc { center: m, square: r, strict: open } = moved(b, page, &mut own)? else { return None };
    if *square <= Rat::ZERO {
        return None;
    }
    let turn = Rat::from(if minus { 1 } else { -1 });
    let (p, q) = (&center.0 + &turn * &m.0, &center.1 + &turn * &m.1);
    let bound = simple(add(vec![num(&(square + &r)), mul(vec![Term::int(2), root(&(square * &r))])]));
    own.names.iter().for_each(|n| told.uses(n));
    let less = |l: &str, q: &Rat| if *q == Rat::ZERO { l.to_string() } else { format!("({l}-{})", to_engine(&num(q))) };
    Some(format!("{}^2+{}^2{}{}", less(x, &p), less(y, &q), if *strict || open { "<" } else { "<=" }, to_engine(&bound)))
}

/// 数直線の A・B（区間と点の有限個の和）の、つながった部分ごとに計算したエロージョン（`grow` なら和 A+B）。
///
/// つながった $I$ を動かした $t+I$ が $A$ に入るのは、$A$ のつながった部分のどれか 1 つに入るとき。だから
/// $A\ominus B=\bigcap_{I}\bigcup_J(J\ominus I)$ で、$J\ominus I$ は両端の差の区間（$J$ の端が入るか、$I$ の端が入らないときに、端が入る）
fn on_line(a: &str, b: &str, minus: bool, grow: bool, page: &Page, told: &mut Told) -> Option<Vec<Span>> {
    let read = |t: &str, told: &mut Told| {
        let v = pieces(t, &page.lines, page.params)?;
        // 使った名前とスライダー（名前の先の行のものも）
        let mut left = vec![t.to_string()];
        while let Some(t) = left.pop() {
            for n in crate::generic::Scan::new(&t)?.names() {
                if told.names.contains(&n) {
                    continue;
                }
                if page.params.contains_key(&n) {
                    told.uses(&n);
                } else if let Some(r) = page.right(&n) {
                    told.uses(&n);
                    left.push(r.to_string());
                }
            }
        }
        Some(v)
    };
    let (a, mut b) = (read(a, told)?, read(b, told)?);
    if b.is_empty() {
        return Some(if grow { Vec::new() } else { whole() });
    }
    if minus {
        let turn = |p: &Point| match p {
            Point::MinusInf => Point::PlusInf,
            Point::PlusInf => Point::MinusInf,
            Point::Finite(t) => Point::Finite(neg(t.clone())),
        };
        b = b.iter().map(|s| Span { lo: (turn(&s.hi.0), s.hi.1), hi: (turn(&s.lo.0), s.lo.1) }).collect();
    }
    if grow {
        let mut out = Vec::new();
        for p in &a {
            for q in &b {
                let end = |x: &(Point, bool), y: &(Point, bool)| match (&x.0, &y.0) {
                    (Point::Finite(_), Point::Finite(_)) => Some((moved_end(&x.0, &y.0, false)?, x.1 && y.1)),
                    (Point::Finite(_), e) | (e, _) => Some((e.clone(), false)),
                };
                out.push(Span { lo: end(&p.lo, &q.lo)?, hi: end(&p.hi, &q.hi)? });
            }
        }
        sorted(&mut out)?;
        return Some(out);
    }
    let mut all = whole();
    for i in &b {
        let mut some = Vec::new();
        for j in &a {
            // 限りの無い B の部分は、同じ向きに限りの無い A の部分にだけ入る
            let end = |x: &(Point, bool), y: &(Point, bool)| -> Option<Option<(Point, bool)>> {
                match (&x.0, &y.0) {
                    (Point::Finite(_), Point::Finite(_)) => Some(Some((moved_end(&x.0, &y.0, true)?, x.1 || !y.1))),
                    (Point::Finite(_), _) => Some(None),
                    _ => Some(Some((x.0.clone(), false))),
                }
            };
            let (Some(lo), Some(hi)) = (end(&j.lo, &i.lo)?, end(&j.hi, &i.hi)?) else { continue };
            let s = Span { lo, hi };
            if s.kind()?.is_some() {
                some.push(s);
            }
        }
        sorted(&mut some)?;
        all = meet(&all, &some)?;
    }
    sorted(&mut all)?;
    Some(all)
}

/// 定義の式で書いた条件 `@forall(g∈G) p+g∈F`・`@exists(g∈G) p-g∈F`（点は文字 1 つか、文字の組）の、G・符号・F・∃ か。
/// 数直線の集合は、この形のまま今までの道が解く
fn quantified(cond: &str, point: &[String], page: &Page) -> Option<(String, bool, String, bool)> {
    let t = bare(cond);
    let (rest, some) = match t.strip_prefix("@forall") {
        Some(r) => (r, false),
        None => (t.strip_prefix("@exists")?, true),
    };
    let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
    let (g, b) = rest[1..end].split_once('∈')?;
    let (g, b, body) = (g.trim(), b.trim(), bare(&rest[end + 1..]));
    let [(k, mark)] = outside(body, |c| "∈∉=<>≤≥≠⊆∧∨⇒⇔¬".contains(c))[..] else { return None };
    let (at, a) = (body[..k].trim(), body[k + mark.len_utf8()..].trim());
    if mark != '∈' || !page.is_set(b) || !page.is_set(a) || page.size(a, 0).is_none_or(|n| n < 2) {
        return None;
    }
    let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (at, moved) = (plain(at), tuple(g).unwrap_or_else(|| vec![g]));
    let own = |sign: char| {
        let each: Vec<String> = point.iter().zip(&moved).map(|(p, g)| format!("{p}{sign}{g}")).collect();
        moved.len() == point.len() && at == if each.len() == 1 { each[0].clone() } else { format!("({})", each.join(",")) } || at == format!("({}){sign}{}", point.join(","), plain(g))
    };
    let turned = point.len() == 1 && moved.len() == 1 && at == format!("{g}+{}", point[0]);
    let minus = own('-');
    (minus || turned || own('+')).then(|| (b.to_string(), minus, a.to_string(), some))
}

/// 集合 `⦃t∣…⦄` の中の、平行移動の条件を直す
fn within(text: &str, page: &Page, told: &mut Told) -> Option<String> {
    let (head, cond) = builder(text)?;
    let parts = conditions(cond);
    let mut point: Vec<String> = tuple(head).map_or_else(|| vec![head.trim()], |v| v).into_iter().map(name_of).collect::<Option<_>>()?;
    let single = point.len() == 1;
    let mut out = Vec::new();
    let mut changed = false;
    let mut size = 1;
    let related = |p: &str| -> Option<(String, bool, String, bool)> {
        if let Some(q) = quantified(p, &point, page) {
            return Some(q);
        }
        let marks = outside(p, |c| "⊆⊂⊇⊃≠=∈".contains(c));
        let [(k, mark)] = marks[..] else { return None };
        let (l, r) = (p[..k].trim(), p[k + mark.len_utf8()..].trim());
        match mark {
            '⊆' | '⊂' => sum(l, head, page).filter(|_| page.is_set(r)).map(|(b, m)| (b.to_string(), m, r.to_string(), false)),
            '⊇' | '⊃' => sum(r, head, page).filter(|_| page.is_set(l)).map(|(b, m)| (b.to_string(), m, l.to_string(), false)),
            // (t+B)∩A≠∅
            '≠' if r == "∅" => {
                let v = split(bare(l), |c| c == '∩');
                let [p, q] = v[..] else { return None };
                sum(p, head, page).map(|s| (s, q)).or_else(|| sum(q, head, page).map(|s| (s, p))).filter(|(_, a)| page.is_set(a)).map(|((b, m), a)| (b.to_string(), m, a.to_string(), true))
            }
            _ => None,
        }
    };
    let found: Vec<Option<(String, bool, String, bool)>> = parts.iter().map(|p| related(p)).collect();
    if let Some((b, _, a, _)) = found.iter().flatten().next() {
        size = page.size(a, 0).or_else(|| page.size(b, 0))?;
        if single && size > 1 {
            // 点の文字 p を、座標の組に
            let own: Vec<String> = ["x", "y", "z"].into_iter().take(size).map(String::from).collect();
            if own.len() != size || own.iter().any(|l| page.params.contains_key(l)) {
                return None;
            }
            point = own;
        }
    }
    for (p, f) in parts.iter().zip(&found) {
        match f {
            Some((b, minus, a, some)) => {
                let text = if *some { touched(&point, b, *minus, a, page, told).or_else(|| spelled(&point, b, *minus, a, true, page))? } else { eroded(&point, b, *minus, a, page, told)? };
                out.push(format!("({text})"));
                changed = true;
            }
            // p∈ℝ² の範囲
            None if single && size > 1 => {
                let set = p.strip_prefix(head).and_then(|r| r.trim_start().strip_prefix('∈'))?.trim();
                if !matches!(set, "ℝ^(2)" | "ℝ^(3)" | "[-∞,∞]×[-∞,∞]" | "[-∞,∞]×[-∞,∞]×[-∞,∞]") {
                    out.push(format!("(({})∈{set})", point.join(",")));
                }
            }
            None => out.push(format!("({p})")),
        }
    }
    let head = if point.len() == 1 { point[0].clone() } else { format!("({})", point.join(",")) };
    changed.then(|| format!("⦃{head}∣{}⦄", out.join("∧")))
}

/// 点の和と決まった ⊕ の、この段の中だけの字（打てない字。ただの $A\oplus B$ は、前からの対称差のまま）
pub(super) const SUM: char = '⨹';

/// 一覧に $\ominus$ があるとき、集合どうしの ⊕ を点の和に（書き直す前の一覧で見るので、エロージョンの段より先に呼ぶ）
pub(super) fn summed(line: &str, page: &Page) -> Option<String> {
    if !line.contains('⊕') || !page.lines.iter().any(|l| l.contains('⊖')) || declared('⊖', page) || declared('⊕', page) {
        return None;
    }
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    while let Some(k) = out[from..].find('⊕').map(|k| k + from) {
        from = k + '⊕'.len_utf8();
        let (Some(a), Some(len)) = (factor_before(&out[..k]), factor(&out[from..])) else { continue };
        let set = |t: &str| {
            let t = t.trim();
            // (A⊖B)⊕B の、括弧の中の演算も
            let parts = split(bare(t), |c| "⊖⊕⨹".contains(c));
            parts.iter().all(|p| page.is_set(p)) && (parts.len() > 1 || wide(t, page) || page.size(t, 0) == Some(1))
        };
        if set(&out[a..k]) && set(&out[from..from + len]) {
            out.replace_range(k..from, &SUM.to_string());
            from = k + SUM.len_utf8();
            changed = true;
        }
    }
    changed.then_some(out)
}

/// 残った点の和の字を、集合の和 `+` に
pub(super) fn plain(line: &str, _: &Page, _: &mut Told) -> Result<Option<String>, String> {
    Ok(line.contains(SUM).then(|| line.replace(SUM, "+")))
}

/// 演算 ⊖・⊕ を、一覧で決めているか（`x⊖y=…`。左辺が集合の名前なら、等しさの主張）
fn declared(sign: char, page: &Page) -> bool {
    page.lines.iter().any(|l| {
        let Some((h, _)) = l.split_once(['=', '≔']) else { return false };
        h.split_once(sign).is_some_and(|(a, b)| !page.is_set(a) && !page.is_set(b) && name_of(a).is_some())
    })
}

/// 部分空間の直和 U⊕W でない、広がりのある集合か
fn wide(text: &str, page: &Page) -> bool {
    let t = page.spelled(text, &mut Told::default());
    builder(t).is_none_or(|(_, c)| c.contains(['<', '>', '≤', '≥']) || c.contains('['))
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    let mut out = line.to_string();
    let mut changed = false;
    // (A⊕B)⊖B のように重なるので、変わらなくなるまで
    for sign in [SUM, '⊖', SUM, '⊖', SUM] {
        if !out.contains(sign) || declared(sign, page) {
            continue;
        }
        let mut from = 0;
        while let Some(k) = out[from..].find(sign).map(|k| k + from) {
            from = k + sign.len_utf8();
            let (Some(a), Some(len)) = (factor_before(&out[..k]), factor(&out[from..])) else { continue };
            let (left, right) = (out[a..k].trim().to_string(), out[from..from + len].trim().to_string());
            // まだ計算していない C=A⊖B を使う行は、次の回で
            if [&left, &right].iter().any(|t| page.spelled(t, &mut Told::default()).contains(['⊖', SUM]) && (name_of(t).is_some() || t.contains(['⊖', SUM]))) {
                continue;
            }
            // 片方だけ集合と分かるなら、もう片方の読み違い（対称差と読まない）
            if sign == '⊖' && page.is_set(&left) != page.is_set(&right) {
                let other = if page.is_set(&left) { &right } else { &left };
                return Err(format!("A ⊖ B の {} が、集合と分かりません（名前を付けた行 C = … を足すと読めます）", crate::expand::pretty_name(other)));
            }
            // (0,5) と決めた A は、集合の演算の中では開区間
            if !page.is_set(&left) || !page.is_set(&right) {
                continue;
            }
            let mut own = Told::default();
            let line = on_line(&left, &right, false, sign == SUM, page, &mut own);
            if sign == '⊖' {
                told.note("A ⊖ B は、B を平行移動して A に入る点の集合 {t ∣ t + B ⊆ A} です（対称差は A △ B）");
            } else {
                told.note("A ⊕ B は、ここでは点の和の集合 {a + b ∣ a ∈ A, b ∈ B} です（対称差は A △ B）");
            }
            let new = if let Some(v) = line {
                own.names.iter().for_each(|n| told.uses(n));
                let text = line_text(&v);
                // 行の全体の [0,3] は、並びでなく区間
                if a == 0 && out[from + len..].trim().is_empty() { format!("⦃x∣x∈({text})⦄") } else { text }
            } else if sign == SUM {
                format!("{left}+{right}")
            } else {
                let Some(size) = page.size(&left, 0).or_else(|| page.size(&right, 0)).filter(|n| (1..=3).contains(n)) else { continue };
                let busy = format!("{left} {right}");
                let point: Vec<String> = if size == 1 {
                    let Some(t) = page.letter(&busy, &["t", "x", "s", "u"]) else { continue };
                    vec![t]
                } else {
                    ["x", "y", "z"].iter().take(size).map(|l| l.to_string()).collect()
                };
                let Some(cond) = eroded(&point, &right, false, &left, page, told) else { continue };
                format!("⦃{}∣{cond}⦄", if size == 1 { point[0].clone() } else { format!("({})", point.join(",")) })
            };
            let before = out[..a].to_string();
            out = placed(&before, &new, &out[from + len..]);
            from = before.len();
            changed = true;
        }
    }
    if (out.contains(['⊆', '⊂', '⊇', '⊃', '≠']) || out.contains("@forall(") || out.contains("@exists(")) && out.contains(['+', '-']) {
        let mut from = 0;
        while let Some((a, b)) = sets_in(&out, from) {
            match within(&out[a..b], page, told) {
                Some(new) => {
                    out.replace_range(a..b, &new);
                    from = a + new.len();
                    changed = true;
                }
                None => from = a + '⦃'.len_utf8(),
            }
        }
    }
    Ok(changed.then_some(out))
}
