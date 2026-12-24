//! 二次形式の分類の行 `inertia(A)`（文書 37 の LN6）: 正・負・0 の数、形の名前、平方の和に直した式を出し、
//! 図は $x^{\mathsf T}Ax=\pm1$ の曲線・曲面（今までの二次形式の行）を借りる

use fieldnum::decompose as core;

use super::values::{self, Op};
use crate::equation::format_number;
use crate::exact::term::Term;
use crate::linalg::Matrix;
use crate::parser::Expr;
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 正・負・0 の数からの、形の名前
fn class([p, q, z]: [usize; 3]) -> &'static str {
    match (p, q, z) {
        (0, 0, _) => "いつも 0",
        (_, 0, 0) => "正定値: 0 でない x で、いつも正",
        (0, _, 0) => "負定値: 0 でない x で、いつも負",
        (_, 0, _) => "半正定値: いつも 0 以上で、0 でない x でも 0 になる向きがある",
        (0, _, _) => "半負定値: いつも 0 以下で、0 でない x でも 0 になる向きがある",
        _ => "不定: 正になる向きも、負になる向きもある",
    }
}

/// 平方の和 $\sum d_k(\ell_k\cdot x)^2$ の文。$A=\sum d_k\ell_k\ell_k^{\mathsf T}$（$\ell_k$ は $P^{-1}$ の行）
fn squares(a: &Matrix) -> Option<String> {
    let n = a.cols;
    let q: Vec<Term> = a.rationals()?.into_iter().map(|q| Term::Num(q.0)).collect();
    let (p, d) = core::congruence(n, &q).ok()?;
    let back = crate::exact::matrix::inverse(&crate::exact::matrix::EMat { rows: n, cols: n, a: p }).ok()?;
    let name = |j: usize| if n <= 3 { ["x", "y", "z"][j].to_string() } else { format!("x{}", "₁₂₃₄₅₆₇₈₉".chars().nth(j).unwrap_or('?')) };
    let show = |t: &Term| t.as_rat().map(|q| q.to_string().replace('-', "−"));
    let mut out = String::new();
    for k in 0..n {
        let c = d[k].as_rat()?;
        let sign = crate::exact::num::sign(c);
        if sign == 0 {
            continue;
        }
        let size = show(&Term::Num(if sign < 0 { -c.clone() } else { c.clone() }))?;
        let mut line = String::new();
        let mut terms = 0;
        for j in 0..n {
            let l = back.at(k, j).as_rat()?.clone();
            let s = crate::exact::num::sign(&l);
            if s == 0 {
                continue;
            }
            let big = show(&Term::Num(if s < 0 { -l } else { l }))?;
            let big = if big == "1" { String::new() } else if big.contains('/') { format!("({big})") } else { big };
            line.push_str(match (terms, s < 0) {
                (0, false) => "",
                (0, true) => "−",
                (_, false) => " + ",
                (_, true) => " − ",
            });
            line.push_str(&format!("{big}{}", name(j)));
            terms += 1;
        }
        let body = if terms > 1 || line.starts_with(['−', '(']) || line.len() > name(0).len() { format!("({line})²") } else { format!("{line}²") };
        let size = if size == "1" { String::new() } else if size.contains('/') { format!("({size})") } else { size };
        out.push_str(match (out.is_empty(), sign < 0) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        });
        out.push_str(&format!("{size}{body}"));
    }
    Some(if out.is_empty() { "0".into() } else { out })
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let e = crate::parser::parse_with(row.source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = &e else { return Ok(Shaped::No) };
    if op != "inertia" {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let mut x = crate::expand::Expander::new(&defs, row.params);
    let (task, _) = values::read(&mut x, Op::Inertia, args)?;
    let g = values::solve(&mut x, &task)?.remove(0);
    let count = crate::expand::numbers(&g.a, row.params).ok_or("成分が数になりません")?;
    let count = [count[0] as usize, count[1] as usize, count[2] as usize];
    let label = crate::equation::matrix_label(&args[0]);
    let mut out = Scene::new(format!("二次形式 xᵀ{label}x: 正 {}・負 {}・0 が {}（{}）", count[0], count[1], count[2], class(count)));
    let n = task.a.cols;
    let Some(a) = Matrix::from_items(n, n, &task.a.a, row.params) else { return Ok(Shaped::Scene(out)) };
    if let Some(s) = squares(&a) {
        out.note(format!("平方の和にすると {s}"));
    }
    // 図: 2 次は 2D 表示、3 次は 3D 表示で、xᵀAx = 1（負ばかりなら −1）
    let room = if row.flat { 2 } else { 3 };
    if n != room || count[0] + count[1] == 0 || !row.draw {
        if (2..=3).contains(&n) && n != room {
            out.note(format!("{} にすると、図を描けます", if n == 2 { "2D 表示" } else { "3D 表示" }));
        }
        return Ok(Shaped::Scene(out));
    }
    let level = if count[0] > 0 { "1" } else { "0-1" };
    let items: Vec<String> = (0..n * n).map(|k| format!("({})", format!("{:?}", 0.5 * (a.at(k / n, k % n) + a.at(k % n, k / n))))).collect();
    let v = ["x", "y", "z"];
    let sum: Vec<String> = (0..n * n).map(|k| format!("{}*{}*{}", items[k], v[k / n], v[k % n])).collect();
    out.note(format!("図は {} = {}", if n == 2 { "xᵀAx の値" } else { "xᵀAx" }, format_number(if count[0] > 0 { 1.0 } else { -1.0 })));
    let kind = std::mem::take(&mut out.kind);
    out.notes.insert(0, kind);
    Ok(Shaped::Recast(format!("{}={level}", sum.join("+")), out))
}
