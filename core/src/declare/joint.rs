//! 行に分けて書いた媒介変数の曲線・曲面 $z=2e^{it}$ ; $w=z^2$ を、1 つの組にする（docs/plan-complex-nd.md の CN6）。
//!
//! どの行を合わせるかは画面が決めて（web/src/lib/jointRows.ts）、描く行の文を `@joint(z,2,右辺;w,2,右辺)` で渡す:
//! 座標の並びの順に、文字・実の座標の数（複素数 2・実数 1）・右辺。ここでは、ほかの文字を使う右辺に、その文字の値を入れて、
//! 実部と虚部の組 $(\operatorname{Re}z,\operatorname{Im}z,\operatorname{Re}w,\operatorname{Im}w)$ の文に書き直す。後は、1 行で書いた組と同じ道が描く

use super::parts::{Pair, Splitter};
use super::{face, letter, split_at, Reading, What, READING};
use crate::eval::{Params, Program};
use crate::numbered::shown;
use crate::parser::Expr;

const HEAD: &str = "@joint(";
/// 媒介変数の名前（画面が付け替える）
const PARAMETERS: [&str; 3] = ["t", "u", "v"];

/// 行の中の `@joint(…)` を、座標の組に。誤りになるのは 1 つ目の行（描く行）だけ
pub(crate) fn rewrite(rows: &mut [String], params: &Params) -> Result<(), String> {
    for (k, row) in rows.iter_mut().enumerate() {
        let Some(at) = row.find(HEAD) else { continue };
        let from = at + HEAD.len();
        let Some(end) = closing(&row[from..]).map(|e| from + e) else { continue };
        match tuple(&row[from..end], params) {
            Ok((text, what)) => {
                *row = format!("{}{text}{}", &row[..at], &row[end + 1..]);
                READING.with(|r| r.borrow_mut().push(Reading { text: row.clone(), what }));
            }
            Err(e) if k == 0 => return Err(e),
            Err(_) => {}
        }
    }
    Ok(())
}

/// 開いた括弧の中の文の、閉じる括弧の位置
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    text.char_indices().find_map(|(k, c)| {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(k),
            ')' => depth -= 1,
            _ => {}
        }
        None
    })
}

struct Letter<'a> {
    name: String,
    size: usize,
    /// 右辺の文と、定義を開いた式
    text: &'a str,
    value: Expr,
}

fn tuple(inner: &str, params: &Params) -> Result<(String, What), String> {
    let names = crate::expand::names();
    let mut letters = Vec::new();
    for part in split_at(inner, ';') {
        let mut fields = part.splitn(3, ',');
        let (Some(name), Some(size), Some(text)) = (fields.next(), fields.next().and_then(|n| n.trim().parse().ok()), fields.next()) else {
            return Err("合わせる行が読めません".into());
        };
        let value = crate::expand::expand(&crate::parser::parse_with(text, &names).map_err(|e| e.to_string())?, params)?;
        let name = letter(name.trim()).ok_or("合わせる行の文字が読めません")?;
        letters.push(Letter { name, size, text, value });
    }

    // ほかの文字を使わない行から、値を入れていく
    let mut split = Splitter::default();
    split.complex = params.iter().filter(|(n, c)| c.im != 0.0 || crate::eval::is_complex_param(n)).map(|(n, _)| n.clone()).collect();
    let mut values: Vec<Option<(Pair, String)>> = letters.iter().map(|_| None).collect();
    while values.iter().any(Option::is_none) {
        let ready = letters.iter().enumerate().find(|(k, l)| values[*k].is_none() && letters.iter().enumerate().all(|(j, m)| values[j].is_some() || !uses(&l.value, &m.name)));
        let Some((k, l)) = ready else {
            let left: Vec<String> = letters.iter().zip(&values).filter(|(_, v)| v.is_none()).map(|(l, _)| face(&l.name)).collect();
            return Err(format!("{} の値が、互いを使っているので決まりません", left.join(" と ")));
        };
        // Σ・∫・場合分けなど、式の上で分けられないものは、値を入れた式の実部・虚部のまま
        let mut whole = l.text.to_string();
        for (m, v) in letters.iter().zip(&values) {
            if let (true, Some((_, text))) = (uses(&l.value, &m.name), v) {
                whole = format!("@at({whole},{},({text}))", super::written(&m.name));
            }
        }
        let pair = match split.split(&l.value) {
            Ok(p) => p,
            Err(_) => split.opaque(&whole, &[]),
        };
        split.letters.insert(l.name.clone(), pair.clone());
        values[k] = Some((pair, whole));
    }

    let (mut items, mut axes) = (Vec::new(), Vec::new());
    for (l, v) in letters.iter().zip(&values) {
        let Some(((re, im), _)) = v else { continue };
        let at = items.len();
        items.push(split.text(re));
        if l.size == 2 {
            items.push(split.text(im));
            axes.push(format!("{} = Re {}, {} = Im {}", shown(at), face(&l.name), shown(at + 1), face(&l.name)));
        } else {
            if !im.is_zero() && !vanishes(&split.text(im), params) {
                return Err(format!("{} は実数と宣言した文字ですが、値が実数になりません", face(&l.name)));
            }
            axes.push(format!("{} = {}", shown(at), face(&l.name)));
        }
    }
    let dims = items.len();
    // x = x, y = y は書かない
    let plain = letters.iter().enumerate().all(|(k, l)| l.size == 1 && face(&l.name) == shown(k));
    let axes = axes.join(", ");
    let small = format!("{} を合わせた図は、{dims} つの実の座標（{axes}）の中にあります。次元を {dims} 以上にしてください", letters.iter().map(|l| face(&l.name)).collect::<Vec<_>>().join(", "));
    Ok((format!("({})", items.join(",")), What::Drawn { dims, small, notes: if plain { Vec::new() } else { vec![axes] }, always: false }))
}

fn uses(e: &Expr, name: &str) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| v == name)
}

/// 媒介変数の散らした値の、決まる所のどれでも 0 か
fn vanishes(text: &str, params: &Params) -> bool {
    const POINTS: usize = 32;
    let Some(f) = crate::parser::parse(text).ok().and_then(|e| Program::compile_with(&e, &PARAMETERS, params).ok()) else { return false };
    let at = |k: usize, j: usize| ((j + 1) as f64 * ((k + 2) as f64 * 1.618_033_988_749_895).sqrt()).fract() * 8.0 - 2.0;
    let columns: Vec<Vec<f64>> = (0..PARAMETERS.len()).map(|k| (0..POINTS).map(|j| at(k, j)).collect()).collect();
    let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); POINTS];
    f.eval_batch(&inputs, &mut out);
    let known: Vec<_> = out.iter().filter(|v| v.re.is_finite() && v.im.is_finite()).collect();
    known.len() >= POINTS / 4 && known.iter().all(|v| v.norm() < 1e-9)
}
