//! ◇P・□P の、関係の矢印の図。矢印・輪・曲げ方は状態の図（`views/transitions/draw.rs`）と同じ部品、段の並べ方は `diagram.rs`。
//!
//! - ● は答えの集合に入る点、○ は入らない点（色だけで分けない）。名前の後ろの字が、その点の入る集まり
//! - 押した点（⚙ `modalat`）から出る矢印が「入る・入らない」の理由。目立つ色の線を重ね、行き先を文で言う
//! - ⚙ `modalshow` = `refl`・`trans`・`sym`: 性質と式の対応を全部の P で調べ、壊す P を図に出す

use fieldnum::kripke::{Checked, Frame, Property, PROPERTIES};

use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use crate::views::transitions::draw::{lines, zoom, Edge};
use crate::views::Row;

/// 図 1 つ分: 点の名前・矢印・見せる集まり
pub(super) struct Figure<'a> {
    pub names: Vec<String>,
    pub frame: Frame,
    /// P（名前の字と、入る点）
    pub given: (String, Vec<bool>),
    /// 答えの集まり（名前の字と、入る点）
    pub answer: (String, Vec<bool>),
    /// □ か（偽なら ◇）
    pub all: bool,
    /// 関係の名前
    pub relation: &'a str,
}

/// 点のそばに名前を書く、いちばん多い数
const NAMED: usize = 64;
/// 文に並べる点の数
const LISTED: usize = 12;

/// 点の置き場所: 輪の無い関係は矢印が上向きの段、輪があれば円
pub(super) fn places(row: &Row, f: &Frame) -> Vec<P3> {
    let n = f.len();
    let at: Vec<[f64; 2]> = match f.reduced().levels().filter(|l| n > 1 && l.iter().any(|v| *v > 0)) {
        Some(levels) => {
            let covers: Vec<(usize, usize)> = f.reduced().to.iter().enumerate().flat_map(|(x, to)| to.iter().map(move |y| (x, *y))).collect();
            let tiers = levels.iter().max().map_or(1, |l| l + 1);
            let widest = (0..tiers).map(|l| levels.iter().filter(|x| **x == l).count()).max().unwrap_or(1);
            // 図の枠は、中の 0.72 倍・0.6 倍を使う（`diagram::hasse_frame`）
            let (w, h) = ((widest.max(2) - 1) as f64 * 1.3 / 0.72, (tiers - 1) as f64 / 0.6);
            crate::diagram::hasse_places_by(n, &covers, &levels, [-w / 2.0, w / 2.0, -h / 2.0, h / 2.0], if n > 200 { 0 } else { 4 })
        }
        None => {
            let r = if n < 2 { 0.0 } else { (0.55 / (std::f64::consts::PI / n as f64).sin()).max(1.0) };
            (0..n)
                .map(|k| {
                    // 左上から時計回り
                    let t = std::f64::consts::PI * (0.75 - 2.0 * k as f64 / n as f64);
                    [r * t.cos(), r * t.sin()]
                })
                .collect()
        }
    };
    at.into_iter().map(|p| if row.flat { row.place(&[p[0], p[1], 0.0]) } else { row.place(&[p[0], 0.0, p[1]]) }).collect()
}

fn list(names: &[String], on: &[bool]) -> String {
    let v: Vec<&str> = names.iter().zip(on).filter(|(_, b)| **b).map(|(n, _)| n.as_str()).collect();
    if v.is_empty() {
        "∅".into()
    } else if v.len() > LISTED {
        format!("{{{}, …}}（{} 個）", v[..LISTED].join(", "), v.len())
    } else {
        format!("{{{}}}", v.join(", "))
    }
}

/// 名前を書く所。字は、この点の右上に左そろえで描かれる。図の左側の点では、矢印の出入りする内側を避けて、点の左上に右そろえで置く
fn name_place(row: &Row, p: P3, middle: f64, text: &str) -> P3 {
    let px = crate::views::numbers::pixel(row);
    if !row.flat || p[0] > middle - 24.0 * px {
        return p;
    }
    let wide: f64 = text.chars().map(|c| if c.is_ascii() { 8.0 } else { 14.0 }).sum();
    [p[0] - (wide + 14.0) * px, p[1] + 14.0 * px, p[2]]
}

/// 点を ●・○ で置く。`marks` は名前の後ろの字
pub(super) fn dots(row: &Row, s: &mut Scene, at: &[P3], names: &[String], filled: &[bool], marks: &[String], tags: Vec<String>, pick: bool) {
    for (on, tone) in [(true, 1), (false, 0)] {
        // どの層もすべての点を持つ（押した点の番号が、点の番号になる）
        let points: Vec<P3> = at.iter().zip(filled).map(|(p, f)| if *f == on { *p } else { BREAK }).collect();
        let mut layer = Layer::new(if on { Role::Closed } else { Role::Open }, &points).tone(tone);
        layer.pieces = (0..at.len() as u32).collect();
        layer.tags = tags.clone();
        if pick {
            layer.pick = "modalat".into();
        }
        s.point(layer);
    }
    if at.len() <= NAMED {
        let middle = at.iter().map(|p| p[0]).sum::<f64>() / at.len().max(1) as f64;
        s.labels.extend(at.iter().zip(names).zip(marks).map(|((p, n), m)| {
            let text = if m.is_empty() { n.clone() } else { format!("{n}（{m}）") };
            Label { at: name_place(row, *p, middle, &text), text, role: Role::Main }
        }));
    }
}

/// 矢印の全部。`lit` の矢印は、● と同じ目立つ色で、下に太い線を敷く
pub(super) fn arrows(row: &Row, s: &mut Scene, at: &[P3], f: &Frame, lit: &[(usize, usize)]) {
    let edges: Vec<Edge> = f.to.iter().enumerate().flat_map(|(from, to)| to.iter().map(move |t| Edge { from, to: *t, text: String::new() })).collect();
    let ways = lines(row, s, at, &edges, &vec![true; at.len()], &|e| u8::from(lit.contains(&(e.from, e.to))));
    for way in lit.iter().filter_map(|e| ways.get(e)) {
        s.line(Layer::new(Role::Result, way));
    }
}

pub(super) fn figure(row: &Row, f: &Figure) -> Scene {
    let n = f.names.len();
    let (p, answer) = (&f.given, &f.answer);
    let mut s = Scene::new(format!("矢印の図の上の {}（点 {n} 個のうち {} 個: {}）", answer.0, answer.1.iter().filter(|b| **b).count(), list(&f.names, &answer.1)));
    if !row.draw {
        return s;
    }
    let at = places(row, &f.frame);
    let property = match row.settings.text("modalshow") {
        Some("refl") => Some(Property::Reflexive),
        Some("trans") => Some(Property::Transitive),
        Some("sym") => Some(Property::Symmetric),
        _ => None,
    };
    if let Some(q) = property {
        broken(row, f, q, &mut s, &at);
        zoom(row, &mut s, &at, &vec![true; n]);
        return s;
    }
    s.note(if f.all {
        format!("● は、矢印の先がすべて {} に入る点（矢印の出ていない点も入る）", p.0)
    } else {
        format!("● は、矢印の先のどれかが {} に入る点（矢印の出ていない点は入らない）", p.0)
    });
    let why = |x: usize| {
        let to = &f.frame.to[x];
        let (name, sign) = (&f.names[x], if answer.1[x] { "入る" } else { "入らない" });
        let (yes, no): (Vec<usize>, Vec<usize>) = to.iter().partition(|y| p.1[**y]);
        let names = |v: &[usize]| v.iter().take(LISTED).map(|y| f.names[*y].as_str()).collect::<Vec<_>>().join(", ");
        match (to.is_empty(), f.all) {
            (true, true) => format!("{name} からは矢印が出ていないので、{} に入る", answer.0),
            (true, false) => format!("{name} からは矢印が出ていないので、{} に入らない", answer.0),
            (_, true) if no.is_empty() => format!("{name} からの矢印の先 {} はすべて {} に入るので、{} に{sign}", names(to), p.0, answer.0),
            (_, true) => format!("{name} からの矢印の先 {} が {} に入らないので、{} に{sign}", names(&no), p.0, answer.0),
            (_, false) if yes.is_empty() => format!("{name} からの矢印の先 {} はどれも {} に入らないので、{} に{sign}", names(to), p.0, answer.0),
            (_, false) => format!("{name} からの矢印の先 {} が {} に入るので、{} に{sign}", names(&yes), p.0, answer.0),
        }
    };
    let chosen = row.settings.text("modalat").and_then(|v| v.trim().parse::<usize>().ok()).filter(|x| *x < n);
    let mut lit = Vec::new();
    if let Some(x) = chosen {
        // 理由の矢印: ◇ で入るなら P に入る行き先、□ で入らないなら P に入らない行き先、ほかは全部
        let part = |y: &usize| match (f.all, answer.1[x]) {
            (false, true) => p.1[*y],
            (true, false) => !p.1[*y],
            _ => true,
        };
        lit = f.frame.to[x].iter().filter(|y| part(y)).map(|y| (x, *y)).collect();
        s.note(format!("選んだ点: {}", why(x)));
    } else {
        s.note("点を押すと、入る・入らない理由の矢印が出ます");
    }
    arrows(row, &mut s, &at, &f.frame, &lit);
    let marks: Vec<String> = p.1.iter().map(|b| if *b { p.0.clone() } else { String::new() }).collect();
    dots(row, &mut s, &at, &f.names, &answer.1, &marks, (0..n).map(why).collect(), true);
    let have: Vec<String> = PROPERTIES.iter().map(|q| format!("{} {}", if f.frame.lacks(*q).is_none() { "○" } else { "×" }, name(*q).0)).collect();
    s.note(format!("{} の性質: {}（⚙ で、同じことを言う式と、壊す集まりが見られる）", f.relation, have.join("・")));
    zoom(row, &mut s, &at, &vec![true; n]);
    s
}

/// 上に閉じた集合の値の図（種類の文は呼ぶ側）
pub(super) fn states(row: &Row, s: &mut Scene, names: &[String], frame: &Frame, filled: &[bool], marks: &[String]) {
    let shown = frame.reduced();
    let at = places(row, &shown);
    arrows(row, s, &at, &shown, &[]);
    let out: Vec<bool> = filled.iter().map(|b| !b).collect();
    s.note(if out.contains(&true) { format!("● は値に入る点、○ は入らない点: {}（ここでは成り立たない）", list(names, &out)) } else { "● は値に入る点（すべての点で成り立つ）".into() });
    s.note("矢印は、前の点の入る元には、いつも先の点も入ること（間の点を通るものは省く）");
    dots(row, s, &at, names, filled, marks, names.to_vec(), false);
    zoom(row, s, &at, &vec![true; names.len()]);
}

/// 性質の名前・式・左辺と右辺の字
fn name(q: Property) -> (&'static str, &'static str, &'static str, &'static str) {
    match q {
        Property::Reflexive => ("反射的", "□P ⊆ P", "□P", "P"),
        Property::Transitive => ("推移的", "□P ⊆ □□P", "□P", "□□P"),
        Property::Symmetric => ("対称的", "P ⊆ □◇P", "P", "□◇P"),
    }
}

/// 性質と式の対応。壊れるなら、壊す P を図に
fn broken(row: &Row, f: &Figure, q: Property, s: &mut Scene, at: &[P3]) {
    let n = f.names.len();
    let (word, law, left, right) = name(q);
    let r = f.relation;
    let job = crate::timing::job();
    // 2ⁿ 個の全部を調べ終わらないときは、図の性質からの証拠を出し、全部を調べたとは言わない
    let checked: Option<Checked> = f.frame.check(q, &mut || !job.out_of_time());
    let lacks = f.frame.lacks(q);
    let t = |k: usize| f.names[k].as_str();
    let why = lacks.as_ref().map(|v| match (&v[..], q) {
        ([x], _) => format!("{} から自分への矢印が無い", t(*x)),
        ([x, y, z], _) => format!("{0} → {1} → {2} なのに {0} → {2} が無い", t(*x), t(*y), t(*z)),
        ([x, y], _) => format!("{0} → {1} なのに {1} → {0} が無い", t(*x), t(*y)),
        _ => String::new(),
    });
    let count = checked.as_ref().map(|c| crate::timing::count_text(c.sets as f64));
    match &why {
        None => {
            s.note(format!("{r} は{word}（すべての矢印で確かめた）"));
            s.note(match &count {
                Some(c) => format!("{law} は、どの P でも成り立つ（{c} 個の P のすべてで確かめた）"),
                None => format!("{law} の P は 2 の {n} 乗個あるので、全部は調べていません（{word}なら、いつも成り立つ式です）"),
            });
            arrows(row, s, at, &f.frame, &[]);
            dots(row, s, at, &f.names, &vec![false; n], &vec![String::new(); n], f.names.clone(), false);
        }
        Some(why) => {
            s.note(format!("{r} は{word}でない: {why}"));
            // 全部を調べ終わらなければ、性質を壊す点から作る P
            let from = lacks.unwrap_or_default();
            let (p, x) = match checked.as_ref().and_then(|c| c.example.clone()) {
                Some(e) => e,
                None if q == Property::Symmetric => ((0..n).map(|k| k == from[0]).collect(), from[0]),
                None => ((0..n).map(|k| f.frame.has(from[0], k)).collect(), from[0]),
            };
            let (l, rs) = f.frame.sides(q, &p);
            s.note(format!("P = {} で {law} が壊れる: {} は {left} に入るが {right} に入らない", list(&f.names, &p), t(x)));
            if let (Some(c), Some(all)) = (&checked, &count) {
                s.note(format!("{all} 個の P をすべて調べて、壊すのは {} 個（図は、点の数が最小のもの）", crate::timing::count_text(c.broken as f64)));
            }
            s.note(format!("● は P の点。名前の後ろの字は、その点が入る {left}・{right}（× は、式が壊れる点）"));
            arrows(row, s, at, &f.frame, &f.frame.to[x].iter().map(|y| (x, *y)).collect::<Vec<_>>());
            let marks: Vec<String> = (0..n)
                .map(|k| {
                    let mut v = Vec::new();
                    if l[k] && left != "P" {
                        v.push(left);
                    }
                    if rs[k] && right != "P" {
                        v.push(right);
                    }
                    if k == x {
                        v.push("×");
                    }
                    v.join("・")
                })
                .collect();
            dots(row, s, at, &f.names, &p, &marks, f.names.clone(), false);
        }
    }
}
