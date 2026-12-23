//! 漸化式の段の絵（文書 26 の SN17）: 段 1 つだけの行 $C_3$・$C_k$ と、終わりの無い $\bigcap_n C_n$・$\bigcup_n C_n$ の行。
//!
//! 数直線は、画素より細かい区間をまとめて 1 本の線の層に、平面は、多角形を 1 つずつ正確に塗る（部品が少ない・重なる段は、領域を描く
//! 今までの道に任せる）

use std::rc::Rc;

use super::{known, level, term, tokens, total, Level, Num, Pieces, Recursion, Seg};
use crate::parser::{Tok, Token};
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::views::numbers::{pixel, reaches, Reach};
use crate::views::setmath::convex::Body;
use crate::views::table::number_text;
use crate::views::{Row, Shaped};

/// 今までの道に任せる、平面の部品の数
const FEW: usize = 8;
/// 種類の文に並べる区間の数
const SHOWN: usize = 6;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(toks) = tokens(row.source) else { return Ok(Shaped::No) };
    if let Some((r, index, _)) = term(&toks, 0).filter(|t| t.2 == toks.len()) {
        let Some(k) = super::index_value(&index) else { return Ok(Shaped::No) };
        let k = k?;
        return match level(&r, k) {
            Ok(l) => scene(row, &r, k, &l, None),
            // 時間で区切った・多すぎる段は、計算できた所まで
            Err(e) => match last_known(&r, k) {
                Some((j, l)) if super::is_paused(&e) || e.contains("多すぎる") => scene(row, &r, j, &l, Some(format!("{e}。図は {}", r.shown(j)))),
                _ => Err(e),
            },
        };
    }
    match endless(row, &toks)? {
        Shaped::No => combined(row, &toks),
        s => Ok(s),
    }
}

/// 今までの道に任せる、数直線の区間の数（条件で書くと「または」の数になる。多すぎると読めない）
const SPANS: usize = 32;

/// 段を使う集合の行 `C_8∪[2,3]`・`D=C_8∖[0,1/2]`・`⦃x∣x∈C_8⦄`・`C_5×C_5` のうち、部品の多いもの（少なければ今までの道）
fn combined(row: &Row, toks: &[Token]) -> Result<Shaped, String> {
    if !(0..toks.len()).any(|k| term(toks, k).is_some()) || crate::views::measure::value_row(row.source) {
        return Ok(Shaped::No);
    }
    let Some((name, body)) = crate::views::lines::sides(row.source) else { return Ok(Shaped::No) };
    let Ok(set) = crate::parser::parse_set(body, &crate::expand::names()) else { return Ok(Shaped::No) };
    let drawn = match crate::logic::arity(&set, &crate::expand::set_def) {
        Ok(1) => match super::spans(&set, 0).map(crate::views::setmath::shape::merged) {
            Some(v) if v.len() > SPANS => line(row, &v),
            _ => None,
        },
        Ok(2) if row.flat => match super::bodies(&set, 0) {
            Some(v) if v.len() > SPANS => plane(row, &v),
            _ => None,
        },
        _ => None,
    };
    Ok(drawn.map_or(Shaped::No, |s| Shaped::Scene(crate::views::lines::finish(name, s))))
}

/// 計算してある、`k` より前のいちばん後ろの段
fn last_known(r: &Recursion, k: i64) -> Option<(i64, Rc<Level>)> {
    let from = super::first(r);
    (from..k).rev().find_map(|j| known(&r.name, j).map(|l| (j, l)))
}

/// 段 1 つの絵
fn scene(row: &Row, r: &Recursion, k: i64, l: &Level, note: Option<String>) -> Result<Shaped, String> {
    let drawn = match &l.pieces {
        Pieces::Line(v) => line(row, v),
        Pieces::Plane(v) if row.flat && (v.len() > FEW || note.is_some()) => plane(row, v),
        _ => None,
    };
    let Some(mut s) = drawn else {
        return match note {
            Some(e) => Err(e),
            // 領域を描く今までの道で
            None => {
                let point = ["x", "x", "(x,y)", "(x,y,z)"].get(crate::logic::arity(&l.set, &crate::expand::set_def)?).ok_or("4 次元以上の集合は描けません")?;
                Ok(Shaped::Rewrite(format!("⦃{point}∣{point}∈({})⦄", row.source)))
            }
        };
    };
    s.kind = format!("{}: {}", r.shown(k), s.kind);
    s.notes.splice(0..0, note);
    Ok(Shaped::Scene(s))
}

fn text(n: &Num) -> String {
    let q = n.q.as_ref().map(|q| (q.0.numerator().to_string(), q.0.denominator().to_string()));
    match q {
        Some((a, b)) if b != "1" && b.len() <= 12 => format!("{}/{b}", a.replace('-', "−")),
        _ => number_text(n.v),
    }
}

/// 区間の並びの、種類の文
fn describe(v: &[Seg]) -> String {
    if v.is_empty() {
        return "空集合".into();
    }
    let points = v.iter().filter(|s| s.as_point().is_some()).count();
    let one = |s: &Seg| match s.as_point() {
        Some(p) => format!("{{{}}}", text(p)),
        None => {
            let (lo, hi) = (s.lo.as_ref(), s.hi.as_ref());
            format!(
                "{}{}, {}{}",
                if lo.is_some_and(|e| !e.1) { '[' } else { '(' },
                lo.map_or("−∞".into(), |e| text(&e.0)),
                hi.map_or("∞".into(), |e| text(&e.0)),
                if hi.is_some_and(|e| !e.1) { ']' } else { ')' }
            )
        }
    };
    let list: Vec<String> = v.iter().take(SHOWN).map(one).collect();
    let more = if v.len() > SHOWN { " ∪ …" } else { "" };
    let count = match (v.len() - points, points) {
        (0, p) => format!("点 {p} 個"),
        (n, 0) => format!("区間 {n} 個"),
        (n, p) => format!("区間 {n} 個と点 {p} 個"),
    };
    format!("{count}の集合 {}{more}", list.join(" ∪ "))
}

/// 数直線の段。画素より狭いすき間は、続きの線にまとめる
fn line(row: &Row, v: &[Seg]) -> Option<Scene> {
    let mut s = Scene::new(describe(v));
    if let Some(t) = total(&Pieces::Line(Rc::new(v.to_vec()))).filter(|t| t.v > 0.0) {
        s.note(format!("長さの合計 {}", text(&t)));
    }
    if !row.draw {
        return Some(s);
    }
    let axes = reaches(row);
    let Reach::Range(lo, hi) = axes[0] else { return None };
    if axes[1..].iter().any(|a| matches!(a, Reach::Slice(v) if *v != 0.0)) {
        return None;
    }
    let px = pixel(row);
    let at = |x: f64| row.place(&[x, 0.0, 0.0]);
    // 線（左端・右端）・点・○
    let (mut runs, mut points, mut holes): (Vec<[f64; 2]>, Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new(), Vec::new());
    let mut merged = false;
    for g in v {
        let end = |e: &Option<(Num, bool)>, far: f64| e.as_ref().map_or(far, |e| e.0.v);
        let (a, b) = (end(&g.lo, f64::NEG_INFINITY), end(&g.hi, f64::INFINITY));
        if b < lo || a > hi {
            continue;
        }
        if g.as_point().is_some() {
            points.push(at(a));
            continue;
        }
        // ○ は、区間が印より広いときだけ（狭ければ、印どうしが重なって何も分からない）
        if b - a > 6.0 * px {
            holes.extend(g.lo.iter().chain(&g.hi).filter(|e| e.1 && (lo..=hi).contains(&e.0.v)).map(|e| at(e.0.v)));
        }
        let (mut a, mut b) = (a.max(lo), b.min(hi));
        if b - a < px {
            (a, b) = (0.5 * (a + b - px), 0.5 * (a + b + px));
            merged = true;
        }
        match runs.last_mut() {
            Some(r) if a - r[1] < 0.5 * px && r[1] - r[0] + b - a < 1e3 * px && (merged || a <= r[1]) => {
                merged |= a > r[1];
                r[1] = r[1].max(b);
            }
            _ => runs.push([a, b]),
        }
    }
    if v.is_empty() {
        return Some(s);
    }
    if runs.is_empty() && points.is_empty() {
        s.note("表示範囲には、この集合の点がありません");
        return Some(s);
    }
    if merged {
        s.note("画面の 1 画素より細かい所は、まとめて描いています（拡大すると分かれます）");
    }
    if !runs.is_empty() {
        let strokes: Vec<P3> = runs.iter().flat_map(|r| [at(r[0]), at(r[1]), BREAK]).collect();
        s.line(Layer::new(Role::Main, &strokes));
    }
    if !points.is_empty() {
        s.point(Layer::new(Role::Main, &points));
    }
    if !holes.is_empty() {
        s.point(Layer::new(Role::Open, &holes));
    }
    Some(s)
}

/// 形の輪郭（反時計回り。閉じない）と、点ごとの次の点までの縁が入るか
fn outline(b: &Body) -> (Vec<[f64; 2]>, Vec<bool>) {
    let n = b.v.len();
    let p: Vec<[f64; 2]> = b.v.iter().map(|p| [p[0].v, p[1].v]).collect();
    let r = b.r.v;
    if r <= 0.0 {
        return (p, b.ein.clone());
    }
    const TURN: f64 = std::f64::consts::TAU;
    // 頂点 k の角の円弧: 前の辺と次の辺の外向きの法線の間
    let normal = |k: usize| {
        let (a, c) = (p[k % n], p[(k + 1) % n]);
        (a[0] - c[0]).atan2(c[1] - a[1])
    };
    let mut out = Vec::new();
    for k in 0..n {
        let (from, sweep) = if n == 1 { (0.0, TURN) } else { (normal(k + n - 1), (normal(k) - normal(k + n - 1)).rem_euclid(TURN)) };
        let steps = ((sweep / TURN * 72.0).ceil() as usize).max(1);
        let last = if n == 1 { steps } else { steps + 1 };
        out.extend((0..last).map(|i| {
            let t = from + sweep * i as f64 / steps as f64;
            [p[k][0] + r * t.cos(), p[k][1] + r * t.sin()]
        }));
    }
    let rim = vec![b.rim; out.len()];
    (out, rim)
}

/// 2 つの凸な形の、中どうしが重なるか（辺の向きの影で分けられなければ重なる）
fn overlap(a: &[[f64; 2]], b: &[[f64; 2]], slack: f64) -> bool {
    let apart = |p: &[[f64; 2]], q: &[[f64; 2]]| {
        (0..p.len()).any(|k| {
            let (u, v) = (p[k], p[(k + 1) % p.len()]);
            let n = [v[1] - u[1], u[0] - v[0]];
            let len = n[0].hypot(n[1]);
            // 外向きの法線の側に、相手の全部がある
            len > 0.0 && q.iter().all(|w| (w[0] - u[0]) * n[0] + (w[1] - u[1]) * n[1] >= -slack * len)
        })
    };
    !apart(a, b) && !apart(b, a)
}

/// どれか 2 つの形の中が重なるか（左の端の順に並べて、横の影が重なるものだけを比べる）
fn overlapping(shapes: &[Vec<[f64; 2]>], slack: f64) -> bool {
    let side = |s: &[[f64; 2]], k: usize| s.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |m, p| [m[0].min(p[k]), m[1].max(p[k])]);
    let mut boxes: Vec<([f64; 2], [f64; 2], usize)> = shapes.iter().enumerate().map(|(k, s)| (side(s, 0), side(s, 1), k)).collect();
    boxes.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    (0..boxes.len()).any(|i| {
        let (x, y, a) = boxes[i];
        boxes[i + 1..].iter().take_while(|b| b.0[0] < x[1] - slack).any(|(_, w, b)| w[0] < y[1] - slack && y[0] < w[1] - slack && overlap(&shapes[a], &shapes[*b], slack))
    })
}

/// 平面の段。塗りの重なる段は None（領域を描く今までの道が、中の縁を消して描く）
fn plane(row: &Row, v: &[Body]) -> Option<Scene> {
    let flat = |b: &Body| b.r.is_zero() && b.v.len() == 2;
    let wide: Vec<&Body> = v.iter().filter(|b| !b.is_point() && !flat(b)).collect();
    let (lines, points) = (v.iter().filter(|b| flat(b)).count(), v.iter().filter(|b| b.is_point()).count());
    let counts = [(wide.len(), "図形"), (lines, "線分"), (points, "点")];
    let list: Vec<String> = counts.iter().filter(|c| c.0 > 0).map(|(n, what)| format!("{what} {n} 個")).collect();
    let mut s = Scene::new(format!("{}の集合", list.join("と")));
    if !row.draw {
        return Some(s);
    }
    let px = pixel(row);
    let shapes: Vec<(Vec<[f64; 2]>, Vec<bool>)> = wide.iter().map(|b| outline(b)).collect();
    let only: Vec<Vec<[f64; 2]>> = shapes.iter().map(|s| s.0.clone()).collect();
    let largest = v.iter().flat_map(|b| &b.v).fold(0.0f64, |m, p| m.max(p[0].v.abs()).max(p[1].v.abs()));
    if overlapping(&only, 1e-9 * (1.0 + largest)) {
        return None;
    }
    let at = |p: [f64; 2]| row.place(&[p[0], p[1], 0.0]);
    let (mut fills, mut solid, mut dashed) = (Vec::new(), Vec::new(), Vec::new());
    let mut open = false;
    for (p, rim) in &shapes {
        fills.extend((1..p.len() - 1).flat_map(|k| [at(p[0]), at(p[k]), at(p[k + 1])]));
        let reach = p.iter().fold(0.0f64, |m, q| m.max((q[0] - p[0][0]).hypot(q[1] - p[0][1])));
        open |= rim.contains(&false);
        // 縁の線は、線の太さより大きい形だけ
        if reach < 5.0 * px {
            continue;
        }
        for (k, inside) in rim.iter().enumerate() {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            if *inside {
                solid.extend([at(a), at(b), BREAK]);
                continue;
            }
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            let n = (len / (14.0 * px)).ceil().clamp(1.0, 1e4);
            let on = |t: f64| at([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            dashed.extend((0..n as usize).flat_map(|i| [on(i as f64 / n), on((i as f64 + 0.6) / n), BREAK]));
        }
    }
    for b in v.iter().filter(|b| flat(b)) {
        solid.extend([at([b.v[0][0].v, b.v[0][1].v]), at([b.v[1][0].v, b.v[1][1].v]), BREAK]);
    }
    let dots: Vec<P3> = v.iter().filter(|b| b.is_point()).map(|b| at([b.v[0][0].v, b.v[0][1].v])).collect();
    if open {
        s.note("破線の縁は、集合に入りません");
    }
    if !fills.is_empty() {
        s.fill(Layer::new(Role::Main, &fills));
    }
    for lines in [solid, dashed] {
        if !lines.is_empty() {
            s.line(Layer::new(Role::Main, &lines));
        }
    }
    if !dots.is_empty() {
        s.point(Layer::new(Role::Main, &dots));
    }
    Some(s)
}

// ---------------------------------------------------------------------------
// 終わりの無い ⋂・⋃
// ---------------------------------------------------------------------------

/// `@bigcap(n; 1<=n<=∞) C_(n)`・`@bigcap(n; n∈ℕ) C_(n)` だけの行: 画面で見分けられる細かさの段まで
fn endless(row: &Row, toks: &[Token]) -> Result<Shaped, String> {
    let Some(or) = (match toks.first().map(|t| &t.tok) {
        Some(Tok::Op(n)) if n == "bigcap" => Some(false),
        Some(Tok::Op(n)) if n == "bigcup" => Some(true),
        _ => None,
    }) else {
        return Ok(Shaped::No);
    };
    let chars: Vec<char> = row.source.chars().collect();
    let Some(open) = chars.iter().position(|c| *c == '(') else { return Ok(Shaped::No) };
    let Some(close) = crate::views::matching(&chars, open) else { return Ok(Shaped::No) };
    let head: String = chars[open + 1..close].iter().collect();
    let body = toks.iter().position(|t| t.pos > close).unwrap_or(toks.len());
    let Some((n, cond)) = head.split_once(';') else { return Ok(Shaped::No) };
    let Some((r, index, end)) = term(toks, body) else { return Ok(Shaped::No) };
    let cond = if cond.contains("∞") || cond.contains(['ℕ', 'ℤ']) { crate::parser::parse_formula(cond, &[]).ok() } else { None };
    let Some((from, step)) = cond.and_then(|c| crate::views::measure::tail::endless_count(n.trim(), &c, row.params)) else { return Ok(Shaped::No) };
    if end != toks.len() || index != crate::parser::Expr::Var(n.trim().into()) || step != 1 {
        return Ok(Shaped::No);
    }
    let sign = if or { "⋃" } else { "⋂" };
    let px = pixel(row);
    let mut before: Option<(i64, Rc<Level>)> = None;
    let mut why = String::new();
    for k in from.. {
        let l = match level(&r, k) {
            Ok(l) => l,
            Err(e) if before.is_some() => {
                why = e;
                break;
            }
            Err(e) => return Err(e),
        };
        if let Some((j, b)) = &before {
            // 列が縮んでいく（⋂）・広がっていく（⋃）ことを、1 段ずつ確かめる
            let nested = match (&b.pieces, &l.pieces) {
                (Pieces::Line(p), Pieces::Line(q)) => {
                    let (big, small) = if or { (q, p) } else { (p, q) };
                    crate::views::setmath::shape::within(small, big)
                }
                _ => return Err(format!("{sign} の行に描けるのは、数直線の集合の漸化式だけです（平面では、番号をスライダーにして {} を描いてください）", r.shown(*j))),
            };
            if !nested {
                let way = if or { "広がって" } else { "縮んで" };
                return Err(format!("{} から {} で集合が{way}いないので、{sign} がどこまでかは段を並べても決まりません", r.shown(*j), r.shown(k)));
            }
            if let (Pieces::Line(p), Pieces::Line(q)) = (&b.pieces, &l.pieces) {
                if p.len() == q.len() && crate::views::setmath::shape::within(p, q) && crate::views::setmath::shape::within(q, p) {
                    break;
                }
            }
        }
        // どの区間も 1 画素より短ければ、次の段は同じ絵
        let fine = matches!(&l.pieces, Pieces::Line(v) if v.iter().all(|s| s.lo.as_ref().zip(s.hi.as_ref()).is_some_and(|(a, b)| b.0.v - a.0.v < px)));
        before = Some((k, l));
        if fine {
            break;
        }
    }
    let Some((k, l)) = before else { return Ok(Shaped::No) };
    let Pieces::Line(v) = &l.pieces else { return Ok(Shaped::No) };
    let Some(mut s) = line(row, v) else { return Ok(Shaped::No) };
    s.kind = format!("{sign} {}（{} まで調べた図）", r.head_of(), r.shown(k));
    let size = std::mem::take(&mut s.notes);
    let side = if or { "この集合は、図の集合を含みます" } else { "この集合は、図の集合に含まれます" };
    s.note(format!("{} から {} までは{}。{side}", r.shown(from), r.shown(k), if or { "段ごとに広がります" } else { "段ごとに縮みます" }));
    s.notes.extend(size.into_iter().map(|t| t.replace("長さの合計", &format!("{} の長さの合計", r.shown(k)))));
    if super::is_paused(&why) {
        s.note(why);
    }
    Ok(Shaped::Scene(s))
}

impl Recursion {
    /// 説明に出す名前 $C_n$
    fn head_of(&self) -> String {
        format!("{}_{}", crate::expand::pretty_name(&self.name), self.letter)
    }
}
