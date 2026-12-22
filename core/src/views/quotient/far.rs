//! 平らな距離と最短の道（文書 27 の NQ4）: `d([p]_X,[q]_X)` の行。
//!
//! - $d([p],[q]) = \min_{\lambda\in\Lambda}|q - p - \lambda|$。代表の差の丸めでは斜めの格子で外れるので、基底を**厳密値のまま**縮めてから、
//!   近くの格子点を全部比べる。長さが同じか（最短の道が何本か）も、画面の近さでなく元の値で決める
//! - 最短の道は、割る前の平面のまっすぐな線分。基本の領域では辺で切れ、貼った形では面に沿って曲がる

use fieldnum::lattice::{self, V2};

use super::super::table::number_text;
use super::super::{split_args, Row};
use super::moves::{followed, handles};
use super::{class_head, combine, coords, cut, decimal, fine, float, floor, group_of, negative, rough_note, term_text, translates, whole_term, zero, Drawing, Quot, Quotient, View, MOVING};
use crate::exact::algebraic::of_term;
use crate::exact::num::Nat;
use crate::exact::term::{add, mul, neg, pow, split_coeff, sub, Term};
use crate::scene::{Layer, Role, Scene};

/// `d(` 類 `,` 類 `)` の行の、2 つの類の文と商。名前つきの商の類は `@class(a,T)` で届く
pub(super) fn read(text: &str, named: &dyn Fn(&str) -> Option<Quotient>) -> Option<Vec<(String, Quotient)>> {
    let inner = text.strip_prefix("d(")?.strip_suffix(')')?;
    if !inner.contains("]_(") && !inner.contains("@class(") {
        return None;
    }
    let parts = split_args(inner)?;
    let [p, q] = parts.as_slice() else { return None };
    let class = |t: &str| {
        if let Some((a, name)) = t.strip_prefix("@class(").and_then(|t| t.strip_suffix(')')).and_then(|t| t.rsplit_once(',')) {
            return Some((a.trim().to_string(), named(name.trim())?));
        }
        class_head(t).and_then(|(a, space, rest)| rest.is_empty().then_some((a, space)))
    };
    Some(vec![class(&p.text)?, class(&q.text)?])
}

/// d をこの図で定義している（関数・数・スライダー）なら、今までの読みのまま
pub(super) fn taken(row: &Row) -> bool {
    let defs = crate::expand::current_defs();
    row.params.contains_key("d") || defs.get("d").is_some() || defs.views.get("d").is_some() || crate::expand::is_set_name("d")
}

/// p から q への最短の道（進む向きのベクトルの全部）と、その長さ
pub(super) struct Shortest {
    pub ways: Vec<Vec<Term>>,
    pub length: Term,
}

/// いちばん近い整数
fn round(t: &Term) -> Term {
    floor(&add(vec![t.clone(), Term::rat(1, 2)]))
}

pub(super) fn shortest(g: &Quot, p: &[Term], q: &[Term]) -> Shortest {
    let near = |v: &[Term]| -> V2 { [float(&v[0]), v.get(1).map_or(0.0, float)] };
    let mut basis = g.basis.clone();
    if let [_, _] = basis.as_slice() {
        // 小数で縮めた係数から基底を作り直し、係数が変わらなくなるまで（細長い格子でも、丸めの誤差が残らない）
        for _ in 0..64 {
            let u = lattice::reduction(near(&basis[0]), near(&basis[1])).1;
            if u == [[1.0, 0.0], [0.0, 1.0]] {
                break;
            }
            basis = u.map(|[m, n]| combine(&[(whole_term(m), &basis[0]), (whole_term(n), &basis[1])])).to_vec();
        }
    }
    let d: Vec<Term> = p.iter().zip(q).map(|(p, q)| sub(q.clone(), p.clone())).collect();
    let mut rest: Vec<(Term, &[Term])> = vec![(Term::one(), &d)];
    rest.extend(coords(&basis, &d).0.iter().zip(&basis).map(|(c, b)| (neg(round(c)), b.as_slice())));
    let d = combine(&rest);
    let list: Vec<Vec<Term>> = match basis.as_slice() {
        [a, b] => {
            let step = |[i, j]: [i64; 2]| combine(&[(Term::one(), &d), (Term::int(-i), a), (Term::int(-j), b)]);
            lattice::candidates(near(a), near(b), near(&d)).into_iter().map(step).collect()
        }
        [a] => [-1, 0, 1].map(|i| combine(&[(Term::one(), &d), (Term::int(-i), a)])).to_vec(),
        _ => vec![d],
    };
    let square = |v: &[Term]| add(v.iter().map(|x| mul(vec![x.clone(), x.clone()])).collect());
    let mut least: Option<Term> = None;
    let mut ways: Vec<Vec<Term>> = Vec::new();
    for v in list {
        let s = square(&v);
        let gap = least.as_ref().map(|l| sub(s.clone(), l.clone()));
        match gap {
            Some(gap) if zero(&gap) => ways.push(v),
            Some(gap) if !negative(&gap) => {}
            _ => (least, ways) = (Some(s), vec![v]),
        }
    }
    // 成分が 1 つだけなら、根号を通さない（π/2 が √(π²/4) にならない）
    let parts: Vec<&Term> = ways[0].iter().filter(|x| !zero(x)).collect();
    let length = match parts.as_slice() {
        [] => Term::zero(),
        [x] => if negative(x) { neg((*x).clone()) } else { (*x).clone() },
        _ => pow(least.unwrap_or_else(Term::zero), Term::rat(1, 2)),
    };
    Shortest { ways, length }
}

/// 長さの文: `3/8`・`√2/2 ≈ 0.7071`・`π/2 ≈ 1.571`。長い式は小数だけ
pub(super) fn length_text(t: &Term, decimal: bool) -> String {
    if t.as_rat().is_some() {
        return term_text(t, decimal);
    }
    let near = number_text(float(t));
    let exact = of_term(t).map(|q| q.to_term()).unwrap_or_else(|| t.clone());
    let (c, rest) = split_coeff(&exact);
    let root = match &rest {
        Term::Pow(b, e) if **e == Term::rat(1, 2) => b.as_rat().filter(|b| *b.denominator() == Nat::ONE).map(|b| format!("√{}", b.numerator())),
        Term::Pow(..) | Term::Add(_) | Term::Mul(_) | Term::Fn(..) => None,
        rest => Some(term_text(rest, false)),
    };
    let text = match root {
        Some(root) => {
            let (n, d) = (c.numerator().to_string(), c.denominator().to_string());
            let top = if n == "1" { root } else { format!("{n}{root}") };
            if d == "1" { top } else { format!("{top}/{d}") }
        }
        None => term_text(t, false),
    };
    if text.chars().count() > 24 { format!("約 {near}") } else { format!("{text} ≈ {near}") }
}

/// 同じ商か（書き方・基底が違っても、軸と格子が同じなら同じ）
fn agree(g: &Quot, h: &Quot) -> bool {
    let inside = |g: &Quot, h: &Quot| h.basis.iter().all(|b| g.same(b, &vec![Term::zero(); b.len()]));
    g.axes == h.axes && g.basis.len() == h.basis.len() && inside(g, h) && inside(h, g)
}

pub(super) fn far_row(row: &Row, list: &[(String, Quotient)]) -> Result<Scene, String> {
    let [(pt, ps), (qt, qs)] = list else { return Err("内部エラー: 距離の類の数".into()) };
    let g = Quot::new(row, &group_of(row, ps)?)?;
    let h = Quot::new(row, &group_of(row, qs)?)?;
    if !agree(&g, &h) {
        return Err(format!("違う商の類どうし（{} と {}）の距離はありません。2 つの下付きを同じ商にしてください", g.label, h.label));
    }
    let ((p, r1), (q, r2)) = (g.point(row, pt)?, h.point(row, qt)?);
    let rough = rough_note(g.rough || h.rough || r1 || r2);
    let dec = decimal(row, pt) || decimal(row, qt);
    let name = |p: &[Term]| format!("[{}]", g.text(p, dec));
    let same = g.same(&p, &q);
    let short = shortest(&g, &p, &q);
    let n = short.ways.len();
    let head = format!("d({}, {})", name(&p), name(&q));
    let mut s = if same {
        Scene::new(format!("{head} = 0（{} の同じ類）{rough}", g.label))
    } else {
        Scene::new(format!("{head} = {}（{} の平らな距離。最短の道は {n} 本）{rough}", length_text(&short.length, dec), g.label))
    };
    if !row.draw {
        return Ok(s);
    }
    let views = followed(row, &g);
    if !same {
        let ways: Vec<String> = short.ways.iter().map(|v| g.text(v, dec)).collect();
        s.note(format!("{} から {} へ {} だけ進む{}", name(&p), name(&q), ways.join("・"), if n > 1 { format!("、同じ長さの道が {n} 本") } else { "のがいちばん短い道".into() }));
        if g.axes.len() == 2 && views.contains(&View::Glued) && g.torus() {
            s.note("長さは、平らな平行四辺形で測ります（トーラスの絵の上の長さとは違います）");
        }
    }
    let mut d = Drawing::new(row, &g);
    let near = |v: &[Term]| -> V2 { [float(&v[0]), v.get(1).map_or(0.0, float)] };
    // 道の始まりは、桁の大きい値でも絵がずれないよう、代表から
    let (own, base) = (near(&p), near(&g.representative(&p)));
    for v in views.iter().filter(|_| !same) {
        let mut main = Vec::new();
        for way in short.ways.iter().map(|w| near(w)) {
            let ends = |p: V2| (g.spot(p), g.spot([p[0] + way[0], p[1] + way[1]]));
            if *v == View::Cover {
                let (a, b) = ends(own);
                main.extend([Some(a), Some(b), None]);
                continue;
            }
            let (a, b) = ends(base);
            for piece in cut(a, b, !g.torus()) {
                fine(&mut main, piece, *v, g.tube());
            }
        }
        if *v == View::Cover {
            // どの写しからも、同じ形の道が出る
            let all = translates(row, &g, own).filter(|a| a.len() * n <= MOVING).unwrap_or_default();
            let copies = all.into_iter().filter(|c| (c[0] - own[0]).hypot(c[1] - own[1]) > 1e-9);
            let at = copies.flat_map(|c| short.ways.iter().map(|w| near(w)).flat_map(move |w| [Some(c), Some([c[0] + w[0], c[1] + w[1]]), None])).map(|a| a.map(|a| g.spot(a))).collect();
            d.line(*v, Layer { role: Role::Aux, ..Default::default() }, at);
        }
        d.line(*v, Layer { role: Role::Result, name: "最短の道".into(), ..Default::default() }, main);
    }
    for (k, (p, text)) in [(&p, pt), (&q, qt)].into_iter().enumerate().take(if same { 1 } else { 2 }) {
        let look = Layer { role: if k == 0 { Role::Closed } else { Role::Aux }, tone: k as u8, name: name(p), ..Default::default() };
        if !super::mark(&mut d, &views, p, &look) {
            s.note("類の点の間隔が画面より細かいので、点は描いていません（拡大すると出ます）");
        }
        let held = handles(&d, &views, text, p);
        s.handles.extend(held);
    }
    d.finish(&mut s, &|_| String::new());
    if let Some(f) = &mut s.frames {
        f.texts.clear();
    }
    Ok(s)
}
