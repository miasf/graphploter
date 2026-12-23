//! ⚙「段に分けて見せる」（文書 26 の SN15）: $A\cup(B\setminus C)$ の $A$・$B$・$C$・途中の $B\setminus C$ を、結果の線の上に 1 段ずつ並べる。
//!
//! 結果はいつもの場所（軸の上）のままにして、段を足すだけにする（切り替えても、結果の線が動かない）

use super::{describe, line_scene, opened_tree, Row, Tree};
use crate::parser::SetE;
use crate::scene::{Label, Layer, Role, Scene, P3};

/// 段の数の上限はない（1 段の高さが縮む）。色の番号はこの数で一巡する
const TONES: usize = 6;

/// 段に並べる集合: 出てくる名前（出てくる順。同じ名前は 1 つ）と、途中の計算（内側から）。名前が無いか、段が 1 つだけなら空
pub(super) fn parts(set: &SetE) -> Vec<SetE> {
    let (mut names, mut middle) = (Vec::new(), Vec::new());
    collect(set, true, &mut names, &mut middle);
    if !names.iter().any(|s| matches!(s, SetE::Named(_))) || names.len() + middle.len() < 2 {
        return Vec::new();
    }
    names.extend(middle);
    names
}

fn collect(s: &SetE, root: bool, leaves: &mut Vec<SetE>, middle: &mut Vec<SetE>) {
    let put = |v: &mut Vec<SetE>| {
        if !v.contains(s) {
            v.push(s.clone());
        }
    };
    match s {
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            collect(a, false, leaves, middle);
            collect(b, false, leaves, middle);
        }
        SetE::Complement(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Boundary(a) | SetE::Exterior(a) => collect(a, false, leaves, middle),
        _ => {
            put(leaves);
            return;
        }
    }
    if !root {
        put(middle);
    }
}

/// 段の札の文
fn text(row: &Row, s: &SetE) -> String {
    let inner = |s: &SetE| match s {
        SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..) => format!("({})", text(row, s)),
        s => text(row, s),
    };
    let two = |a: &SetE, sign: &str, b: &SetE| format!("{}{sign}{}", inner(a), inner(b));
    let head = |name: &str, a: &SetE| format!("{name}({})", text(row, a));
    match s {
        SetE::Named(n) => crate::views::written(n),
        SetE::Union(a, b) => two(a, "∪", b),
        SetE::Inter(a, b) => two(a, "∩", b),
        SetE::Diff(a, b) => two(a, "∖", b),
        SetE::SymDiff(a, b) => two(a, "△", b),
        SetE::Complement(a) => format!("{}ᶜ", inner(a)),
        SetE::Closure(a) => head("cl", a),
        SetE::Interior(a) => head("int", a),
        SetE::Boundary(a) => format!("∂{}", inner(a)),
        SetE::Exterior(a) => head("ext", a),
        SetE::Numbers(c) => c.to_string(),
        s => opened_tree(row, s).map_or("…".into(), |(t, _)| {
            let kind = describe(&t);
            kind.strip_prefix("数直線の集合 ").map(String::from).unwrap_or(kind)
        }),
    }
}

/// 結果 `tree`（集合 `set`。`written` は書いた形）の図。⚙ が入っていて名前が 2 つ以上なら、段も
pub(super) fn scene(row: &Row, written: &SetE, tree: Tree, set: &SetE) -> Result<Scene, String> {
    let mut s = line_scene(row, &[tree], set)?;
    if !row.settings.on("stages", false) || !row.draw {
        return Ok(s);
    }
    let parts = parts(written);
    if parts.is_empty() {
        return Ok(s);
    }
    // 結果より上へ 1 段ずつ（2D は縦の軸、3D は上の軸）。計算する範囲は、画面の 1.5 倍
    let up = if row.flat { 1 } else { 2 };
    let screen = if row.flat { 3.0 } else { 2.0 };
    let v = &row.view;
    let step = (v[2 * up + 1] - v[2 * up]) / screen / (parts.len() + 1) as f64;
    let mut lost = Vec::new();
    let mut names: Vec<(usize, String)> = vec![(0, text(row, written))];
    let mut left = f64::INFINITY;
    let mut see = |layers: &[Layer]| {
        for x in layers.iter().flat_map(|l| l.points.iter().step_by(3)).filter(|x| x.is_finite()) {
            left = left.min(*x);
        }
    };
    see(&s.lines);
    see(&s.points);
    for (k, part) in parts.iter().enumerate() {
        let level = parts.len() - k;
        let Some((tree, _)) = opened_tree(row, part) else {
            lost.push(text(row, part));
            continue;
        };
        let one = line_scene(row, &[tree], part)?;
        see(&one.lines);
        see(&one.points);
        let lift = |mut l: Layer| {
            l.points.iter_mut().skip(up).step_by(3).for_each(|y| *y += level as f64 * step);
            l.tone = (1 + k % TONES) as u8;
            l
        };
        s.lines.extend(one.lines.into_iter().map(lift));
        s.points.extend(one.points.into_iter().map(lift));
        names.push((level, text(row, part)));
    }
    // 札は、いちばん左の端のすぐ左に、画面からはみ出さないように
    let (middle, wide) = (0.5 * (v[0] + v[1]), (v[1] - v[0]) / screen);
    let x = (left - 0.04 * wide).clamp(middle - 0.9 * wide, middle + 0.5 * wide);
    for (level, text) in names {
        let mut at: P3 = row.place(&[0.0, 0.0, 0.0]);
        at[0] = x;
        at[up] += (level as f64 + 0.3) * step;
        s.labels.push(Label { at, text, role: Role::Main });
    }
    if !lost.is_empty() {
        s.note(format!("段に出せない集合: {}", lost.join("・")));
    }
    Ok(s)
}
