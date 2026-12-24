//! 図の点をつかんで、ほかの行の数・スライダーを動かす（文書 41 の CG7）。
//!
//! 増分の測度の段・時間尺度の点は、描く行ではなく、定義の行（`F(x)=x+h⌊x⌋`・`𝕋={0,1/2,1}`）の数かスライダーで決まる。どの数が点を動かすかは、
//! 式の形で見分けず、**数を少し変えて読み直し、点の動きを見て**決める（どんな書き方の定義でも同じ）。動きの逆を [`Write::Slide`] の傾きにする。
//!
//! 書き込む先の名前（画面の `moveSceneHandle` が読む）: スライダーは `param:h`、行の中の数は `number:F:2`（名前 F を決める行の 2 番目の数。
//! 0 から。名前が空なら描いている行）

use super::Row;
use crate::eval::Params;
use crate::expand::Defs;
use crate::parser::Tok;
use crate::scene::{Write, P3};

/// つかめるかもしれない点 1 つ
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mark {
    /// 図の中の場所
    pub at: [f64; 2],
    /// 段・柱の場所と重み。これが動く数だけを、つかむ相手にする（曲線の形だけを変える数は使わない）
    pub own: [f64; 2],
}

/// 試す数の数の目安（スライダーが先。これより多い行では、残りはつかめない）
const TRIED: usize = 12;

/// 変えてみる数 1 つ
struct Knob {
    key: String,
    value: f64,
    /// 点ごとの、場所の変化・自分の量の変化（点の数が変わったら空）
    moves: Vec<[[f64; 2]; 2]>,
}

fn names_in(text: &str) -> Vec<String> {
    let toks = crate::parser::tokenize(text).unwrap_or_default();
    toks.into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect()
}

/// 行の文から、定義をたどって行き着く名前と、その行（名前, 行の文）
fn reached(row: &Row, lines: &[String]) -> (Vec<String>, Vec<(String, String)>) {
    // 行の左辺のいちばん初めの名前（F(x)=…・d mu=…・{vec_T}=…）
    let head = |l: &str| {
        let left = l.split_once('=')?.0;
        names_in(left.strip_prefix("d ").unwrap_or(left)).into_iter().next()
    };
    let heads: Vec<Option<String>> = lines.iter().map(|l| head(l)).collect();
    let mut seen: Vec<String> = Vec::new();
    let mut found = Vec::new();
    // ∫ f dF の dF は、名前 1 つ（dF・d_F・mu_F・by_mu）で届く
    let own = |n: &str| ["d_", "by_", "mu_", "d"].iter().find_map(|p| n.strip_prefix(p)).filter(|o| !o.is_empty()).map(String::from);
    let mut todo: Vec<String> = Vec::new();
    for n in names_in(row.source) {
        todo.extend(own(&n));
        todo.push(n);
    }
    // 時間尺度の行は、名前を書かずに使う
    if row.source.contains("@tsint") {
        todo.push("vec_T".into());
    }
    while let Some(n) = todo.pop() {
        if seen.contains(&n) {
            continue;
        }
        for (l, _) in lines.iter().zip(&heads).filter(|(l, h)| h.as_deref() == Some(&n) && l.trim() != row.source) {
            for m in names_in(l) {
                todo.extend(own(&m));
                todo.push(m);
            }
            found.push((n.clone(), l.clone()));
        }
        seen.push(n);
    }
    (seen, found)
}

/// 文の k 番目の数を、値 `v` に替えた文
fn put_number(text: &str, k: usize, v: f64) -> Option<String> {
    let toks = crate::parser::tokenize(text).ok()?;
    let at = toks.iter().filter(|t| matches!(t.tok, Tok::Num(_))).nth(k)?.pos;
    let chars: Vec<char> = text.chars().collect();
    let len = chars[at..].iter().take_while(|c| c.is_ascii_digit() || **c == '.').count();
    Some(format!("{}{v:.12}{}", chars[..at].iter().collect::<String>(), chars[at + len..].iter().collect::<String>()))
}

fn numbers(text: &str) -> Vec<f64> {
    crate::parser::tokenize(text).unwrap_or_default().into_iter().filter_map(|t| if let Tok::Num(v) = t.tok { Some(v) } else { None }).collect()
}

/// 点ごとの書き込む先。`read` は、数を変えた行から、同じ並びの点を読み直す
pub(crate) fn grips(row: &Row, now: &[Mark], read: &dyn Fn(&Row) -> Option<Vec<Mark>>) -> Vec<Option<[Write; 3]>> {
    if now.is_empty() || !row.draw {
        return vec![None; now.len()];
    }
    let all: Vec<String> = crate::expand::current_defs().views.lines().iter().map(|l| l.to_string()).collect();
    let (names, lines) = reached(row, &all);
    let step = |v: f64| 1e-4 * (1.0 + v.abs());
    let moved = |next: Option<Vec<Mark>>, d: f64| -> Vec<[[f64; 2]; 2]> {
        let Some(next) = next.filter(|n| n.len() == now.len()) else { return Vec::new() };
        // 丸めの残りは 0
        let rate = |a: [f64; 2], b: [f64; 2]| [0, 1].map(|k| Some((b[k] - a[k]) / d).filter(|r| r.abs() > 1e-6 && r.is_finite()).unwrap_or(0.0));
        now.iter().zip(&next).map(|(a, b)| [rate(a.at, b.at), rate(a.own, b.own)]).collect()
    };
    let mut knobs: Vec<Knob> = Vec::new();
    for n in &names {
        let Some(v) = row.params.get(n).filter(|v| v.im == 0.0 && knobs.len() < TRIED) else { continue };
        let mut params: Params = row.params.clone();
        params.insert(n.clone(), num_complex::Complex64::new(v.re + step(v.re), 0.0));
        let other = Row { params: &params, ..same(row) };
        let next = crate::expand::isolated(|| read(&other));
        knobs.push(Knob { key: format!("param:{n}"), value: v.re, moves: moved(next, step(v.re)) });
    }
    // 定義の行（と、この行）の中の数
    let own = (String::new(), row.source.to_string());
    for (name, line) in lines.iter().chain(std::iter::once(&own)) {
        for (k, v) in numbers(line).into_iter().enumerate() {
            if knobs.len() >= TRIED {
                break;
            }
            let Some(text) = put_number(line, k, v + step(v)) else { continue };
            let next = crate::expand::isolated(|| {
                if name.is_empty() {
                    return read(&Row { source: &text, ..same(row) });
                }
                let changed: Vec<&str> = all.iter().map(|l| if l == line { text.as_str() } else { l.as_str() }).collect();
                changed_defs(&changed, &all, row.params, || read(row))
            });
            knobs.push(Knob { key: format!("number:{name}:{k}"), value: v, moves: moved(next, step(v)) });
        }
    }
    (0..now.len()).map(|j| write(&knobs, now, j)).collect()
}

/// 数を変えた定義の表の中で計算する。使った名前の記録は、試した分を残さずに元へ戻す
fn changed_defs<T>(lines: &[&str], before: &[String], params: &Params, f: impl FnOnce() -> T) -> T {
    let (used, sliders) = (crate::expand::used(), crate::expand::used_params());
    let text = lines.join("\n");
    crate::discrete::note_rows(&text, params);
    let out = {
        let _defs = crate::expand::install(Defs::parse(&text, params));
        f()
    };
    crate::discrete::note_rows(&before.join("\n"), params);
    used.iter().for_each(|n| crate::expand::note_used(n));
    crate::expand::note_params(&sliders);
    out
}

fn same<'a>(row: &Row<'a>) -> Row<'a> {
    Row { source: row.source, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings }
}

/// 点 j の書き込む先: 縦は重みだけを変える数、横は場所を変える数
fn write(knobs: &[Knob], now: &[Mark], j: usize) -> Option<[Write; 3]> {
    let find = |f: &dyn Fn([[f64; 2]; 2]) -> bool| knobs.iter().find_map(|k| k.moves.get(j).filter(|m| f(**m)).map(|m| (k, *m)));
    let up = find(&|m| m[1][1] != 0.0 && m[1][0] == 0.0 && m[0][1] != 0.0);
    let along = find(&|m| m[1][0] != 0.0 && m[0][0] != 0.0);
    let slide = |k: &Knob, slope: P3, range: (f64, f64)| Write::Slide { key: k.key.clone(), value: k.value, slope, range, around: false };
    let far = |k: &Knob| 1e4 * (1.0 + k.value.abs());
    let free = |k: &Knob| (k.value - far(k), k.value + far(k));
    // 重みが 0 になる手前まで（0 になると段が消えて、つかみ直せない）
    let keep = |k: &Knob, m: [[f64; 2]; 2]| {
        let zero = k.value - now[j].own[1] / m[1][1];
        let edge = zero + 0.02 * (k.value - zero);
        if k.value > zero { (edge, k.value + far(k)) } else { (k.value - far(k), edge) }
    };
    match (along, up) {
        (Some((c, p)), Some((h, q))) => {
            // 点の動き (dx, dy) = dc·p + dh·q（q の横は 0）を解く
            let (dc, dh) = ([1.0 / p[0][0], 0.0, 0.0], [-p[0][1] / (p[0][0] * q[0][1]), 1.0 / q[0][1], 0.0]);
            Some([slide(c, dc, free(c)), slide(h, dh, keep(h, q)), Write::None])
        }
        (Some((c, p)), None) => Some([slide(c, [1.0 / p[0][0], 0.0, 0.0], free(c)), Write::None, Write::None]),
        (None, Some((h, q))) => Some([Write::None, slide(h, [0.0, 1.0 / q[0][1], 0.0], keep(h, q)), Write::None]),
        (None, None) => None,
    }
}
