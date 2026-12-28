//! 行列の部分空間・最小二乗・直交化（文書 30 の DF4）。
//!
//! | 行 | ⚙ の値 `linalg` | 図 |
//! |---|---|---|
//! | 行列（`A=⟦…⟧`・`A`・`A B`） | `four` | 入力側に行空間と核、出力側に像と左の核（[`figure::four`]） |
//! | 行列・点の並び `[(1,2),(3,4)]`・`@gramschmidt(…)` | `qr` | 列（並び）の直交化を 1 段ずつ（[`stages::row`]） |
//! | 行列・`‖A‖`・`σ_max(A)`・`cond(A)`・`sup_{‖v‖=1}‖Av‖` など | `norm` | 単位円と像の楕円、いちばん伸びる・縮む向き（[`stretch::row`]。文書 33 の TS3） |
//! | 行列（`M=uA+vB`） | `mix` | 単位円の像・つぶれる向き・面積の倍率（[`super::tensor_picture::mixing`]） |
//! | 行列 | `cells` | 成分の格子・足す軸の内訳（[`super::tensor_picture::grid`]） |
//! | `Ax=b`・`A{vec_x}={vec_b}` | （いつも） | 像への射影・残差・最小の長さの解と、解の全部（[`figure::fit`]） |
//! | `A⟦x;y⟧=⟦1;2⟧`（座標で書いた方程式） | `fit` | 同じ（入れなければ、今までどおり方程式の図） |
//!
//! 値になる名前 $A^+$・$\sigma_{\min}$・$\operatorname{cond}$・$\rho$ は [`values`]。数の計算の芯は `crate::linalg`（階数・部分空間）と
//! `fieldnum::matrices`（特異値・固有値・直交化の段）。

mod figure;
pub(crate) mod spaces;
mod stages;
mod stretch;
pub(crate) mod values;

/// 列を順に直交化する図（QR 分解の行も使う）
pub(crate) fn stages(row: &Row, m: &Matrix) -> Result<crate::scene::Scene, String> {
    stages::row(row, m)
}

use super::{Row, Shaped};
use crate::equation::matrix_label;
use crate::expand::{expand, matrix_value, note_names};
use crate::linalg::Matrix;
use crate::parser::{BinOp, Expr, Rel};

/// ⚙ の「見せ方」の鍵（`web/src/lib/views/SubspacesSettings.svelte`）
const SHOW: &str = "linalg";

pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(text) = complex_plane(row) {
        crate::expand::add_note("z は x + iy と読みました");
        return Ok(Shaped::Rewrite(text));
    }
    value_kind(row);
    let show = row.settings.text(SHOW).unwrap_or("");
    if matches!(show, "" | "norm") {
        if let Some(shaped) = stretch::row(row, show == "norm") {
            return Ok(shaped);
        }
    }
    let solving = may_solve(row.source);
    if show.is_empty() && !solving {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    if let ([Rel::Eq], [left, right]) = (chain.rels.as_slice(), chain.exprs.as_slice()) {
        if let Some(e) = Equation::read(row, left, right, show == "fit")? {
            return figure::fit(row, &e).map(Shaped::Scene);
        }
    }
    // 定義の行 `A = …` は右辺。名前は、図にしても定義のまま
    let (expr, name) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [Expr::Var(n), _]) if matches!(crate::expand::definition_line(&chain.exprs[0]), Some((_, 0, _))) => (&chain.exprs[0], Some(n.clone())),
        _ => return Ok(Shaped::No),
    };
    let scene = match show {
        "four" => match numbers(row, expr)? {
            Some(m) if m.cols > 1 => Some(figure::four(row, &label(expr), &m)?),
            _ => None,
        },
        "norm" => match numbers(row, expr)? {
            Some(m) if m.cols > 1 => Some(stretch::picture(row, &stretch::Found::matrix(m, label(expr)))),
            _ => None,
        },
        "mix" => match numbers(row, expr)? {
            Some(m) if m.cols > 1 => {
                let items = matrix_value(expr, row.params)?.map(|v| v.2).unwrap_or_default();
                Some(super::tensor_picture::mixing::image(row, &name.as_deref().map_or_else(|| mixed_label(expr), crate::expand::screen_name), &m, &items))
            }
            _ => None,
        },
        "cells" => match matrix_value(expr, row.params)? {
            Some((r, c, items)) if c > 1 && crate::expand::numbers(&items, row.params).is_some() => {
                Some(super::tensor_picture::grid::picture(row, &name.as_deref().map_or_else(|| mixed_label(expr), crate::expand::screen_name), None, &[r, c], &items)?)
            }
            _ => None,
        },
        "qr" => match columns(row, expr)? {
            Some(m) => Some(stages::row(row, &m)?),
            None => None,
        },
        _ => None,
    };
    let Some(scene) = scene else { return Ok(Shaped::No) };
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}

/// `σ_min(M)`・`cond(M)`・`ρ(M)` だけの行: 値を種類の文に出す（図は `det A` の行と同じく、高さがその値の平面）
fn value_kind(row: &Row) {
    if !["sigma}_(m", "{cond}", "rho"].iter().any(|w| row.source.starts_with(w) || row.source.starts_with('{') && row.source[1..].starts_with(w)) {
        return;
    }
    let Ok(e) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return };
    let Expr::Op { op, args } = &e else { return };
    let name = match op.as_str() {
        "sigmamin" => "最小の特異値 σ_min",
        "sigmamax" => "最大の特異値 σ_max",
        "cond" => "条件数 cond",
        "specrad" if args.first() == args.last() => "スペクトル半径 ρ",
        _ => return,
    };
    let Ok(v) = expand(&e, row.params) else { return };
    match crate::expand::numbers(std::slice::from_ref(&v), row.params).as_deref() {
        Some([v]) => crate::expand::set_kind(format!("{name} = {}（高さがこの値の平面）", crate::equation::format_number(*v))),
        _ if v == Expr::Num(f64::INFINITY) => crate::expand::set_kind(format!("{name} = ∞（階数が落ちていて、縦横の少ない方に足りない）")),
        _ => {}
    }
}

/// 式が数の行列なら、その行列。成分に座標が残れば None
fn numbers(row: &Row, e: &Expr) -> Result<Option<Matrix>, String> {
    let Some((rows, cols, items)) = matrix_value(e, row.params)? else { return Ok(None) };
    note_names(&items);
    Ok(Matrix::from_items(rows, cols, &items, row.params))
}

/// 直交化する列の並び: 行列の列か、同じ次元の点の並び・`@gramschmidt(…)`・`@span(…)` の引数
fn columns(row: &Row, e: &Expr) -> Result<Option<Matrix>, String> {
    if let Expr::Op { op, args } = e {
        // 自分で決めた内積での直交化は、段の図にしない（引く射影の長さと角度が、見た目と合わない）
        if crate::views::decompose::values::indexed(args) {
            return Ok(None);
        }
        if matches!(op.as_str(), "gramschmidt" | "span") {
            return match args.as_slice() {
                [one] => match numbers(row, one)? {
                    Some(m) => Ok(Some(m)),
                    None => columns(row, one),
                },
                many => listed(row, many),
            };
        }
    }
    match expand(e, row.params)? {
        Expr::List(items, ..) => listed(row, &items),
        Expr::Tuple(items) if items.iter().all(|i| matches!(i, Expr::Tuple(_))) => listed(row, &items),
        Expr::Matrix { cols, .. } if cols > 1 => numbers(row, e),
        _ => Ok(None),
    }
}

fn listed(row: &Row, items: &[Expr]) -> Result<Option<Matrix>, String> {
    let mut vs: Vec<(usize, Vec<Expr>)> = Vec::new();
    for e in items {
        let Some((r, c, v)) = matrix_value(e, row.params)? else { return Ok(None) };
        if r != 1 && c != 1 {
            return Ok(None);
        }
        note_names(&v);
        vs.push((r.max(c), v));
    }
    let Some(n) = vs.first().map(|v| v.0) else { return Ok(None) };
    if vs.iter().any(|v| v.0 != n) {
        return Err("直交化するベクトルの成分の数がそろっていません".into());
    }
    let all: Vec<Expr> = (0..n).flat_map(|i| vs.iter().map(move |v| v.1[i].clone())).collect();
    Ok(Matrix::from_items(n, vs.len(), &all, row.params))
}

/// 連立 1 次方程式 $M\mathbf x=\mathbf b$
struct Equation {
    /// 書いた行列の名前（「A」）
    label: String,
    m: Matrix,
    b: Matrix,
}

/// 行列の呼び名（$A^+$ は「A⁺」）
fn label(e: &Expr) -> String {
    match e {
        Expr::Op { op, args } if op == "pinv" && args.len() == 1 => format!("{}⁺", matrix_label(&args[0])),
        Expr::Op { op, args } if op == "inv" && args.len() == 1 => format!("{}⁻¹", matrix_label(&args[0])),
        Expr::Bin(BinOp::Mul, a, b) => format!("{}{}", label(a), label(b)),
        e => matrix_label(e),
    }
}

/// 混ぜ方の図の呼び名: 和は括弧に入れる（det (uA + vB)）
fn mixed_label(e: &Expr) -> String {
    let name = label(e);
    if matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) { format!("({name})") } else { name }
}

/// 左辺が、行列と、まだ決めていないベクトル x の積かもしれないか（文字の並びだけで決める）
fn may_solve(text: &str) -> bool {
    let Some((left, right)) = text.split_once('=') else { return false };
    let left = left.trim_end();
    !right.contains('=') && (left.ends_with('x') || left.ends_with("{vec_x}")) && left.chars().any(|c| c.is_ascii_uppercase() || c == '⟦')
}

impl Equation {
    /// `coords`: 座標で書いたベクトル（`⟦x;y⟧`・`(x,y)`）も読むか
    fn read(row: &Row, left: &Expr, right: &Expr, coords: bool) -> Result<Option<Equation>, String> {
        let Expr::Bin(BinOp::Mul, m, v) = left else { return Ok(None) };
        let unknown = match &**v {
            Expr::Var(n) => matches!(n.as_str(), "x" | "vec_x") && !row.params.contains_key(n) && !crate::expand::is_defined(n),
            Expr::Tuple(items) | Expr::Matrix { cols: 1, items, .. } if coords => items.iter().enumerate().all(|(k, e)| matches!(e, Expr::Var(n) if ["x", "y", "z"].get(k) == Some(&n.as_str()))),
            _ => false,
        };
        if !unknown {
            return Ok(None);
        }
        let Ok(Some(a)) = numbers(row, m) else { return Ok(None) };
        if a.cols < 2 {
            return Ok(None);
        }
        let label = label(m);
        let Ok(Some(b)) = numbers(row, right) else {
            if coords {
                return Ok(None);
            }
            return Err(format!("{label}x = b の右辺は、{} 成分の数のベクトルにしてください（b = (…) の行を足すか、右辺に数を並べる）", a.rows));
        };
        if b.cols != 1 || b.rows != a.rows {
            return Err(format!("{label}x = b の右辺は、{} 成分のベクトルにしてください（{label} は {}×{}）", a.rows, a.rows, a.cols));
        }
        if let Expr::Tuple(items) | Expr::Matrix { items, .. } = &**v {
            if items.len() != a.cols {
                return Ok(None);
            }
        }
        Ok(Some(Equation { label, m: a, b }))
    }
}

/// $\sigma_{\min}(zI-A)=\varepsilon$ のように、行列の値の中に決めていない $z$ があり、行のどこにも $x$・$y$ が無いとき、行の $z$ を全部 $x+iy$ に書き直した文。
/// `z = σ_min(…)` のように片側が z（高さ）だけのときは、書き直さない
fn complex_plane(row: &Row) -> Option<String> {
    use crate::parser::Tok;
    let text = row.source;
    if !text.contains('z') || !["_(min)", "_(max)", "rho", "{cond}"].iter().any(|w| text.contains(w)) {
        return None;
    }
    if row.params.contains_key("z") || crate::expand::is_defined("z") || text.contains('∣') {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let toks = crate::parser::tokenize(text).ok()?;
    // 行列の値の名前の後ろの括弧の中か
    let mut inside: Vec<(usize, usize)> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        let next = |j: usize| toks.get(k + j).map(|t| &t.tok);
        let open = match &t.tok {
            Tok::Var(v) if v == "sigma" && next(1) == Some(&Tok::Sub) => k + 5,
            Tok::Var(v) if v == "rho" || v == "cond" => k + 1,
            _ => continue,
        };
        let Some(open) = toks.get(open).filter(|t| t.tok == Tok::LParen) else { continue };
        inside.push((open.pos, super::matching(&chars, open.pos)?));
    }
    if text.split(['=', '<', '>', '≤', '≥']).any(|side| side.trim() == "z") {
        return None;
    }
    let mut spots = Vec::new();
    let mut within = false;
    for t in &toks {
        match &t.tok {
            Tok::Var(v) if v == "x" || v == "y" => return None,
            Tok::Var(v) if v == "z" => {
                within |= inside.iter().any(|(a, b)| (*a..*b).contains(&t.pos));
                spots.push(t.pos);
            }
            _ => {}
        }
    }
    // 定義の行 g(z) = … の z は引数
    if !within || crate::parser::definition_head(text).is_some() {
        return None;
    }
    let mut out = String::new();
    for (k, c) in chars.iter().enumerate() {
        if spots.contains(&k) { out.push_str("(x+i y)") } else { out.push(*c) }
    }
    Some(out)
}
