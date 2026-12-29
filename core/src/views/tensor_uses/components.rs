//! 図の命令に渡した状態 $\psi$ の、形と成分（行優先）
//!
//! - 行列 $\psi_{ij}$（名前・式）は、そのまま形 (行の数, 列の数)
//! - 単位ベクトルの積の和 $\frac1{\sqrt2}(e_1\otimes e_1+e_2\otimes e_2)$・$\frac1{\sqrt3}(e_{112}+e_{121}+e_{211})$ は、積ごとの係数を読む。
//!   軸の長さはどれも、出てくる番号の最大（2 より小さければ 2）。[`open`] が `{schmidt}([2,2,2],[成分, …],…)` に直す

use super::Read;
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::views::Row;

/// 状態 1 つ
pub(super) struct State {
    pub shape: Vec<usize>,
    pub terms: Vec<Term>,
    /// スライダーを使っているか（説明の数を小数で書く）
    pub slides: bool,
}

pub(super) fn read(row: &Row, text: &str) -> Result<State, String> {
    if let Some((shape, parts)) = listed(text) {
        let mut slides = false;
        let mut terms = Vec::with_capacity(parts.len());
        for p in &parts {
            if p == "0" {
                terms.push(Term::zero());
                continue;
            }
            let r = Read::of(row, p, "状態の成分")?;
            slides |= r.slides;
            terms.push(r.all.and_then(|t| t.into_iter().next()).ok_or("状態の成分を、数として読めません")?);
        }
        return Ok(State { shape, terms, slides });
    }
    // 番号の付いた式で決めた ψ_{ij}=…・ψ_{ijk}=…（crate::tensors）。[`open`] が、引用符の中に入れて渡す
    let text = text.trim().trim_matches('"');
    let made = crate::tensors::read(text).filter(|f| !f.as_ref().is_ok_and(|t| t.shape().len() < 2));
    let ready = match &made {
        Some(Ok(t)) => Some(tensor(t, row)?),
        _ => None,
    };
    if let Some(s) = ready {
        return Ok(s);
    }
    let r = Read::of(row, text, "状態").map_err(|e| if let Some(Err(h)) = made { h.text() } else { e })?;
    if r.cols < 2 || r.rows < 2 {
        return Err("状態の番号の分け方が決まりません。行列 ψ_{ij} か、e_1 ⊗ e_2 の和の形で書いてください".into());
    }
    Ok(State { shape: vec![r.rows, r.cols], terms: r.all.ok_or("状態の成分を、数として読めません")?, slides: r.slides })
}

/// 式に残っている文字
fn letters(t: &Term, out: &mut Vec<String>) {
    match t {
        Term::Sym(v) => out.push(v.clone()),
        Term::Add(a) | Term::Mul(a) | Term::Fn(_, a) | Term::Tuple(a) | Term::List(a) | Term::Matrix(_, _, a) => a.iter().for_each(|t| letters(t, out)),
        Term::Pow(a, b) => {
            letters(a, out);
            letters(b, out);
        }
        Term::Num(_) | Term::Atom(_) => {}
    }
}

/// テンソルの値を、スライダーの今の値での成分に
fn tensor(t: &crate::tensors::Tensor, row: &Row) -> Result<State, String> {
    let mut slides = false;
    let mut terms = Vec::new();
    for c in t.cells().map_err(|h| h.text())? {
        let now = crate::exact::vanish::at_sliders(&c, row.params).ok_or("スライダーの今の値を、式に入れられません")?;
        // まだ届いていないスライダーは、名前を言って待つ
        let mut left = Vec::new();
        letters(&now, &mut left);
        if !left.is_empty() {
            let items: Vec<Expr> = left.into_iter().map(Expr::Var).collect();
            return Err(crate::eval::only_numbers(&items, row.params, || "状態は、数とスライダーだけで書いてください".into()));
        }
        slides |= now != c;
        terms.push(now);
    }
    Ok(State { shape: t.shape().to_vec(), terms, slides })
}

/// `[2,2],[c_1,…]`（[`open`] が作った 1 つの引数 `[[2,2],[c_1,…]]`）
fn listed(text: &str) -> Option<(Vec<usize>, Vec<String>)> {
    let s = Scan::new(text.trim())?;
    let last = s.len_tokens().checked_sub(1)?;
    if s.tok(0) != Some(&Tok::LBracket) || s.close(0) != Some(last) || s.tok(1) != Some(&Tok::LBracket) {
        return None;
    }
    let first = s.close(1)?;
    let second = first + 2;
    if s.tok(first + 1) != Some(&Tok::Comma) || s.tok(second) != Some(&Tok::LBracket) || s.close(second) != Some(last - 1) {
        return None;
    }
    let shape: Vec<usize> = s.arguments(1, first).iter().map(|t| t.trim().parse().ok()).collect::<Option<_>>()?;
    let parts: Vec<String> = s.arguments(second, last - 1).iter().map(|t| t.trim().to_string()).collect();
    (shape.iter().product::<usize>() == parts.len()).then_some((shape, parts))
}

/// 名前 `e12`（$e_{12}$）・`e1` の番号
fn unit(t: Option<&Tok>) -> Option<Vec<usize>> {
    let Tok::Var(v) = t? else { return None };
    let d = v.strip_prefix('e')?;
    (!d.is_empty() && d.bytes().all(|b| (b'1'..=b'9').contains(&b))).then(|| d.bytes().map(|b| usize::from(b - b'0')).collect())
}

/// 単位ベクトルの積の和の文を、形と成分の文に。単位ベクトルの積が無い・番号の数がそろわないなら None
fn components(text: &str) -> Option<(Vec<usize>, Vec<String>)> {
    let s = Scan::new(text)?;
    let end = s.len_tokens();
    // (始まりの字句, 終わりの次, 番号)
    let mut found: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    let mut k = 0;
    while k < end {
        let Some(mut index) = unit(s.tok(k)) else {
            k += 1;
            continue;
        };
        let from = k;
        k += 1;
        while s.tok(k) == Some(&Tok::Sym('⊗')) {
            index.extend(unit(s.tok(k + 1))?);
            k += 2;
        }
        found.push((from, k, index));
    }
    let n = found.first()?.2.len();
    if n < 2 || found.iter().any(|f| f.2.len() != n) || (0..end).any(|k| s.tok(k) == Some(&Tok::Sym('⊗')) && !found.iter().any(|f| f.0 < k && k < f.1)) {
        return None;
    }
    let size = found.iter().flat_map(|f| &f.2).copied().max()?.max(2);
    // 成分の文: その番号の積を 1、ほかの積を 0 にしたもの
    let put = |index: &[usize]| {
        let mut out = String::new();
        let mut at = 0;
        for (a, b, own) in &found {
            out += &s.chars(at, s.start(*a));
            out += if own == index { " (1) " } else { " (0) " };
            at = if *b < end { s.start(*b) } else { s.len() };
        }
        out + &s.chars(at, s.len())
    };
    let total = size.checked_pow(n as u32).filter(|t| *t <= 1 << 16)?;
    let parts = (0..total)
        .map(|at| {
            let index: Vec<usize> = (0..n).rev().map(|k| at / size.pow(k as u32) % size + 1).collect();
            if found.iter().any(|f| f.2 == index) { put(&index).trim().to_string() } else { "0".into() }
        })
        .collect();
    Some((vec![size; n], parts))
}

/// `{schmidt}(ψ)` の ψ が単位ベクトルの積の和（名前なら、その行の右辺）なら、成分を並べた形に
pub(super) fn open(row: &str, lines: &[String]) -> Option<String> {
    let rest = row.strip_prefix("{schmidt}")?.trim_start();
    let s = Scan::new(rest)?;
    let last = s.close(0).filter(|k| k + 1 == s.len_tokens())?;
    let args = s.arguments(0, last);
    let first = args.first()?.trim().to_string();
    let named = lines.iter().find_map(|l| {
        let o = Scan::new(l)?;
        let head = o.find_outside(|t| *t == Tok::Rel(Rel::Eq)).filter(|k| *k == 1)?;
        (o.until(head).trim() == first).then(|| o.from(head + 1))
    });
    let Some((shape, parts)) = components(named.as_deref().unwrap_or(&first)) else {
        // ほかの段が値や別の名前に書き換えないように、文のまま渡す
        let quiet = first.contains('"') || first.starts_with('[');
        return (!quiet).then(|| format!("{{schmidt}}(\"{first}\"{})", args[1..].iter().map(|a| format!(",{}", a.trim())).collect::<String>()));
    };
    let shape = shape.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
    let others: String = args[1..].iter().map(|a| format!(",{}", a.trim())).collect();
    Some(format!("{{schmidt}}([[{shape}],[{}]]{others})", parts.join(",")))
}

/// 行列にだけ使う書き方（行列式・転置・固有値など）
const MATRIX_WORDS: [&str; 12] = ["@det", "@tr", "@rank", "{svd}", "{rank}", "{eig}", "^(∗)", "^(T)", "^(-1)", "^(†)", "{polar}", "{entropy}"];

/// 単位ベクトル 2 つの積の和で決めた名前を、行列として使う行があるとき、その名前の行を行列 `A=⟦…⟧` に直した一覧。
/// これから読む行が、その名前を決める行なら、そのまま（元の形で見せる）
pub(super) fn as_matrices(lines: &[String], own: &[String]) -> Option<Vec<String>> {
    let mut out = lines.to_vec();
    let mut hit = false;
    for (at, l) in lines.iter().enumerate().filter(|(_, l)| l.contains('⊗') && !own.contains(l)) {
        let Some(s) = Scan::new(l) else { continue };
        if s.tok(1) != Some(&Tok::Rel(Rel::Eq)) {
            continue;
        }
        let Some(name) = super::strain::letter(s.tok(0)) else { continue };
        let Some((shape, parts)) = components(&s.from(2)).filter(|c| c.0.len() == 2) else { continue };
        let used = |o: &String| {
            let Some(t) = Scan::new(o) else { return false };
            let bare = (0..t.len_tokens()).any(|k| super::strain::letter(t.tok(k)).as_ref() == Some(&name) && t.tok(k + 1) != Some(&Tok::Sub));
            bare && !o.contains(['⊗', '∧']) && MATRIX_WORDS.iter().any(|w| o.contains(w))
        };
        if !lines.iter().chain(own).any(|o| o != l && used(o)) {
            continue;
        }
        let rows: Vec<String> = parts.chunks(shape[1]).map(|r| r.join(",")).collect();
        out[at] = format!("{}=⟦{}⟧", crate::views::written(&name), rows.join(";"));
        hit = true;
    }
    hit.then_some(out)
}
