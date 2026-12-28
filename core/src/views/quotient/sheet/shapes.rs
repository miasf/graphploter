//! 商の行そのもの: 平面を 1 つの動きで割った商・$\mathbb Z[\frac12]/\mathbb Z$・射影空間 $\mathbb{CP}^n$ と、2 つの商が同じ形か $\mathbb{CP}^1\cong S^2$。
//!
//! 同じ形か（同相か）は、できる図形の名前（円・トーラス・球面など。どの 2 つも同相でない）を比べる。名前を決められない商は、決められないと言う

use std::rc::Rc;

use super::super::{pretty, term_text, Axis};
use super::map::terms;
use super::space::{peel, raised, tidy, Flat, Kind, Space};
use super::{picture, plane, quietly, torsion, Answer, Page};
use crate::exact::term::{div, re_im, Term};
use crate::scene::Scene;
use crate::views::set_of_sets::{name_of, outside, split};
use crate::views::Row;

/// 行の全体が空間か、名前を付けた空間
fn space_line<'a>(line: &'a str, page: &Page) -> Option<(Option<&'a str>, Space)> {
    let whole = |t: &str| Space::read(t).or_else(|| super::by_relation(t, page));
    if let Some((h, r)) = line.split_once('=') {
        name_of(h).filter(|n| !page.params.contains_key(n) && !h.contains(['ℂ', 'ℝ', 'ℤ', 'ℚ', 'ℕ']))?;
        return whole(r).map(|s| (Some(h.trim()), s));
    }
    whole(line).map(|s| (None, s))
}

/// ここで答える空間か（群で割った商・実数直線の折り返しは、今までの道）
fn ours(s: &Space, line: &str) -> bool {
    match &s.kind {
        Kind::Local(_) | Kind::Proj(_) => true,
        Kind::Plane(p) => !p.real() || tidy(line).contains("^(×)") || tidy(line).contains("∖"),
        _ => false,
    }
}

/// 行が決める名前
pub(super) fn defines(line: &str, page: &Page) -> Option<String> {
    space_line(line, page).and_then(|(n, _)| n).map(crate::expand::set_def_name)
}

/// ほかの機能の定義に渡さない行
pub(super) fn own(line: &str, page: &Page) -> bool {
    (line.contains(['/', 'P']) && line.contains(['ℂ', 'ℝ', 'ℤ'])) && space_line(line, page).is_some_and(|(_, s)| ours(&s, line))
}

pub(super) fn read(line: &str, page: &Page) -> Result<Option<Answer>, String> {
    if let Some(a) = alike(line, page) {
        return a.map(Some);
    }
    if let Some(a) = homogeneous(line, page) {
        return a.map(Some);
    }
    if !line.contains(['/', 'P']) {
        return Ok(None);
    }
    // ℂP¹ = (ℂ²∖{0})/ℂ^×
    if let Some((l, r)) = line.split_once('=') {
        if let (Some(a), Some(b)) = (Space::read(l), Space::read(r)) {
            if let (Kind::Proj(n), Kind::Proj(m)) = (&a.kind, &b.kind) {
                let (n, m) = (*n, *m);
                return Ok(Some(Answer::Own(Rc::new(move |row| {
                    let mut s = projective(row, n);
                    s.kind = if n == m { format!("成り立つ（真）: {}", s.kind) } else { format!("成り立たない（偽）: 左は ℂP{}、右は ℂP{}", raised(n), raised(m)) };
                    Ok(s)
                }))));
            }
        }
    }
    let Some((name, s)) = space_line(line, page) else { return Ok(None) };
    let head = name.map_or(String::new(), |n| format!("{n}="));
    match s.kind.clone() {
        Kind::Proj(n) => Ok(Some(Answer::Own(Rc::new(move |row| Ok(projective(row, n)))))),
        Kind::Local(_) => Ok(Some(Answer::Own(Rc::new(move |row| torsion::local_row(row, &s))))),
        // 関係の行から群で割った商になったもの（∼ が z − w ∈ ℤ + iℤ）
        Kind::Group(_) if !tidy(line).contains(&tidy(&s.text)) => Ok(Some(Answer::Text(format!("{head}{}", s.text), vec![format!("割る関係は、{} で割ることと同じです", s.label().rsplit_once('/').map_or("", |p| p.1))]))),
        Kind::Plane(p) => {
            if let Some(t) = quietly(page, line, |row| Ok(p.translations(row)))? {
                return Ok(Some(Answer::Text(format!("{head}{t}"), vec!["ずらす同一視は、ずらす量の生成する群で割ることと同じです".into()])));
            }
            if p.real() && !ours(&s, line) {
                // ℝ/{±1}
                return Ok(tidy(line).contains("±1").then(|| Answer::Text(format!("{head}ℝ/(x∼-x)"), vec!["{±1} の掛け算で割ることは、x ∼ −x と同じです".into()])));
            }
            Ok(Some(Answer::Own(Rc::new(move |row| Ok(plane::Plane::new(row, &p)?.row(row))))))
        }
        _ => Ok(None),
    }
}

// ---------------------------------------------------------------------------
// 射影空間
// ---------------------------------------------------------------------------

fn projective(row: &Row, n: usize) -> Scene {
    let mut s = Scene::new(match n {
        1 => "ℂP¹ = (ℂ²∖{0})/ℂ^×（球面と同じ形。[z : w] ↦ z/w で、平面に無限の遠くの 1 点 [1 : 0] を足したもの）".into(),
        n => format!("ℂP{} = (ℂ{}∖{{0}})/ℂ^×（実 {} 次元。オイラー標数 {}・縁なし・向き付け可能）", raised(n), raised(n + 1), 2 * n, n + 1),
    });
    if n == 1 {
        s.note("点 [z : w] は、z/w = u + iv なら球面の (2u, 2v, u² + v² − 1)/(u² + v² + 1)、w = 0 なら北極です");
        if row.draw {
            picture::sphere(row, &mut s, &[("[1 : 0]".into(), None), ("[0 : 1]".into(), Some([0.0, 0.0])), ("[1 : 1]".into(), Some([1.0, 0.0]))]);
        }
    }
    s
}

/// 斉次座標 `[a:b:c]` の成分
fn coordinates(t: &str) -> Option<Vec<String>> {
    let inner = t.trim().strip_prefix('[')?.strip_suffix(']')?;
    let v = split(inner, |c| c == ':');
    (v.len() > 1 && !inner.contains(['=', '[', ']', '∈'])).then(|| v.iter().map(|x| x.trim().to_string()).collect())
}

/// 斉次座標の点だけの行 `[1:i]` と、`[1:i]∈ℂP^(1)`
fn homogeneous(line: &str, page: &Page) -> Option<Result<Answer, String>> {
    let cuts = outside(line, |c| "∈∉".contains(c));
    let (point, not, space) = match cuts.as_slice() {
        [] => (line.trim(), false, None),
        [(k, c)] => (line[..*k].trim(), *c == '∉', Some(page.space(&line[k + c.len_utf8()..])?)),
        _ => return None,
    };
    let v = coordinates(point)?;
    let dim = match &space {
        None => None,
        Some(Space { kind: Kind::Proj(n), .. }) => Some(*n),
        Some(_) => return None,
    };
    // 群の指数 [G : H] など、数でない名前の比は、ほかの行が読む
    if dim.is_none() && !v.iter().all(|t| torsion::known(t, page)) {
        return None;
    }
    page.reads(point);
    Some(Ok(Answer::Own(Rc::new(move |row| {
        let p: Vec<Term> = v.iter().map(|t| terms(row, t, &[], false, false).and_then(|v| <[Term; 1]>::try_from(v).map(|[t]| t).map_err(|_| "斉次座標の成分は、数にしてください".to_string()))).collect::<Result<_, _>>()?;
        if p.iter().any(|t| !t.is_number()) {
            return Err("斉次座標の成分は、数にしてください".into());
        }
        let shown = format!("[{}]", v.iter().map(|t| pretty(t)).collect::<Vec<_>>().join(" : "));
        let none = p.iter().all(super::change::vanishes);
        if let Some(n) = dim {
            let inside = !none && p.len() == n + 1;
            let why = if none { "全部の成分が 0 の点はありません".to_string() } else if inside { "0 でない成分があります".into() } else { format!("ℂP{} の点の斉次座標は {} 個です", raised(n), n + 1) };
            let mut s = Scene::new(format!("{}: {shown} は、ℂP{} の点{}（{why}）", if inside != not { "成り立つ（真）" } else { "成り立たない（偽）" }, raised(n), if inside { "です" } else { "ではありません" }));
            if inside && n == 1 && row.draw {
                on_sphere(row, &mut s, &p, &shown);
            }
            return Ok(s);
        }
        if none {
            return Err("斉次座標の成分は、少なくとも 1 つを 0 でない数にしてください".into());
        }
        if p.len() != 2 {
            return Ok(Scene::new(format!("射影空間の点 {shown}（{} の点。0 でない数を全部の成分に掛けても同じ点）", format_args!("ℂP{}", raised(p.len() - 1)))));
        }
        let mut s = Scene::new(format!("射影直線 ℂP¹ の点 {shown}（球面の点 {}）", spot(&p)));
        if row.draw {
            on_sphere(row, &mut s, &p, &shown);
        }
        Ok(s)
    }))))
}

/// 球面の点の文（厳密に）
fn spot(p: &[Term]) -> String {
    use crate::exact::term::{add, mul, sub};
    if super::change::vanishes(&p[1]) {
        return "(0, 0, 1)".into();
    }
    let Some((u, v)) = re_im(&div(p[0].clone(), p[1].clone())) else { return "決められません".into() };
    let l = add(vec![mul(vec![u.clone(), u.clone()]), mul(vec![v.clone(), v.clone()])]);
    let d = add(vec![l.clone(), Term::one()]);
    let two = |x: Term| div(mul(vec![Term::int(2), x]), d.clone());
    let all = [two(u), two(v), div(sub(l, Term::one()), d.clone())];
    format!("({})", all.iter().map(|t| term_text(t, false)).collect::<Vec<_>>().join(", "))
}

fn on_sphere(row: &Row, s: &mut Scene, p: &[Term], shown: &str) {
    let at = if super::change::vanishes(&p[1]) {
        None
    } else {
        let Some((u, v)) = re_im(&div(p[0].clone(), p[1].clone())) else { return };
        Some([super::super::float(&u), super::super::float(&v)])
    };
    picture::sphere(row, s, &[(shown.to_string(), at)]);
}

// ---------------------------------------------------------------------------
// 同じ形か
// ---------------------------------------------------------------------------

/// 図形の名前（どの 2 つの名前も、同相でない）
fn figure(row: &Row, text: &str, page_space: Option<&Space>) -> Result<Option<String>, String> {
    let t = tidy(text);
    let t = peel(&t);
    let known = match t {
        "S^(1)" | "S^(1)/(x∼-x)" | "S^(1)/(p∼-p)" | "S^(1)/⦃±1⦄" => Some("円"),
        "S^(2)" | "ℂ∪⦃∞⦄" | "D^(2)/∂D^(2)" => Some("球面"),
        "S^(1)×S^(1)" | "(S^(1))^(2)" => Some("トーラス"),
        "S^(1)×ℝ" | "ℝ×S^(1)" | "ℂ^(×)" | "ℂ∖⦃0⦄" | "ℝ^(2)∖⦃(0,0)⦄" => Some("円柱"),
        "S^(2)/(x∼-x)" | "S^(2)/(p∼-p)" | "S^(2)/⦃±1⦄" => Some("射影平面"),
        "[0,∞)" => Some("半直線"),
        "(0,∞)" | "(-1,1)" | "(0,1)" => Some("直線"),
        _ => None,
    };
    if let Some(k) = known {
        return Ok(Some(k.into()));
    }
    if let Some(n) = t.strip_prefix("S^(").and_then(|t| t.strip_suffix(')')).and_then(|n| n.parse::<usize>().ok()).filter(|n| *n >= 3) {
        return Ok(Some(format!("{n} 次元の球面")));
    }
    let Some(s) = page_space else { return Ok(None) };
    Ok(match &s.kind {
        Kind::Plane(p) => plane::Plane::new(row, p)?.shape().map(String::from),
        Kind::Proj(1) => Some("球面".into()),
        Kind::Proj(n) => Some(format!("ℂP{}", raised(*n))),
        Kind::Circle => Some("円".into()),
        Kind::Group(_) => {
            let Some(f) = Flat::new(row, s)? else { return Ok(None) };
            let Some(q) = f.quot.as_ref().filter(|_| f.axes.iter().all(|a| *a == Axis::Real)) else { return Ok(None) };
            Some(match (f.axes.len(), q.basis.len()) { (1, _) => "円", (_, 2) => "トーラス", _ => "円柱" }.into())
        }
        Kind::Plain(l) if l.iter().all(|c| "ℝℂ".contains(*c)) => {
            let n: usize = l.iter().map(|c| if *c == 'ℂ' { 2 } else { 1 }).sum();
            Some(match n { 1 => "直線".into(), 2 => "平面".into(), n => format!("ℝ{}", raised(n)) })
        }
        _ => None,
    })
}

/// `A≅B`
fn alike(line: &str, page: &Page) -> Option<Result<Answer, String>> {
    let cuts = outside(line, |c| "≅≇".contains(c));
    let [(k, sign)] = cuts.as_slice() else { return None };
    let (l, r) = (line[..*k].trim().to_string(), line[k + sign.len_utf8()..].trim().to_string());
    if !(l.contains(['ℝ', 'ℂ', 'S', 'D']) || r.contains(['ℝ', 'ℂ', 'S', 'D'])) {
        return None;
    }
    let (a, b) = (page.space(&l), page.space(&r));
    let of = |t: &str, s: &Option<Space>| quietly(page, t, |row| figure(row, t, s.as_ref()));
    let (x, y) = match (of(&l, &a), of(&r, &b)) {
        (Ok(Some(x)), Ok(Some(y))) => (x, y),
        (Err(e), _) | (_, Err(e)) => return Some(Err(e)),
        _ => return None,
    };
    let same = x == y;
    let verdict = if same == (*sign == '≅') { "成り立つ（真）" } else { "成り立たない（偽）" };
    let kind = if same { format!("{verdict}: どちらも{x}（連続な全単射で、逆も連続なものがある）") } else { format!("{verdict}: 左は「{x}」、右は「{y}」で、同じ形（同相）ではありません") };
    Some(Ok(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))))
}
