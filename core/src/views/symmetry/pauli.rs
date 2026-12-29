//! $2^n\times2^n$ の行列を、$I,X,Y,Z$ のテンソル積の和 $A=\sum_Pc_PP$ で書く。
//!
//! $\operatorname{tr}(P^*Q)$ は $P=Q$ なら $2^n$、違えば 0 なので、$4^n$ 個の $P$ は行列全体の基底で、係数は $c_P=2^{-n}\operatorname{tr}(P^*A)$ の 1 通りだけ。
//! $P$ の 0 でない成分は、各行に 1 つ（列は、行の番号の $X,Y$ の所の桁を裏返したもの）なので、跡は $2^n$ 項の和

use super::{exact, joined, now, tidy, Answer, Board};
use crate::eval::Params;
use crate::exact::matrix::EMat;
use crate::exact::term::{add, has_i, mul, pow, re_im, Atom, Term};
use crate::exact::vanish;

/// 教科書の行 `A=@sumset(P; …) {c_P} P, {c_P}=係数 @tr(P^(∗)A)` を、命令 `{pauli}(A,係数)` に
pub(crate) fn open(line: &str) -> Option<String> {
    // 括弧の無い `{parts} ⟦…⟧`・`{pauli} ⟦…⟧`
    if let Some(t) = ["{parts}", "{pauli}"].iter().find_map(|w| line.trim().strip_prefix(w).map(|r| (w, r.trim()))).filter(|(_, r)| r.starts_with('⟦') && r.ends_with('⟧') && r.matches('⟦').count() == 1) {
        return Some(format!("{}({})", t.0, t.1));
    }
    if !line.contains("@tr") || !line.contains("@sumset(") {
        return None;
    }
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let (name, rest) = t.split_once("=@sumset(")?;
    let one = |s: &str| s.chars().count() == 1 && s.chars().all(|c| c.is_ascii_uppercase());
    let p = rest.get(..1).filter(|p| one(p) && one(name) && *p != name)?;
    let end = crate::views::set_of_sets::matching(&format!("({rest}"))?;
    let set = rest[1..end - 1].strip_prefix(';')?;
    let letters = "⦃I,X,Y,Z⦄";
    if set != "⊤" && !set.strip_prefix(&format!("{p}∈{letters}")).is_some_and(|s| s.is_empty() || s.starts_with("^(")) {
        return None;
    }
    let c = format!("{{c_{p}}}");
    let after = rest[end..].strip_prefix(&format!("{c}{p},{c}="))?;
    let factor = ["∗", "†", "*"].iter().find_map(|s| after.strip_suffix(&format!("@tr({p}^({s}){name})")))?;
    let factor = if factor.is_empty() { "1" } else { factor.trim_end_matches('*') };
    Some(format!("{{pauli}}({name},{factor})"))
}

/// $P$ の行 `i` の 0 でない成分の列と値（値は $i$ の何乗か）。`word` は桁ごとの 0〜3（$I,X,Y,Z$。左の因子が上の桁）
fn entry(word: usize, n: usize, i: usize) -> (usize, u32) {
    let (mut j, mut turn) = (i, 0);
    for k in 0..n {
        let bit = (i >> k) & 1;
        match (word >> (2 * k)) & 3 {
            1 => j ^= 1 << k,
            2 => {
                // Y の (0,1) 成分は −i、(1,0) 成分は i
                j ^= 1 << k;
                turn += if bit == 0 { 3 } else { 1 };
            }
            3 => turn += 2 * bit as u32,
            _ => {}
        }
    }
    (j, turn % 4)
}

fn name(word: usize, n: usize, latex: bool) -> String {
    let one = |k: usize| ["I", "X", "Y", "Z"][(word >> (2 * k)) & 3];
    (0..n).rev().map(one).collect::<Vec<_>>().join(if latex { "\\otimes " } else { "⊗" })
}

/// 係数の全部（`word` の順）
fn coefficients(m: &EMat, n: usize) -> Result<Vec<Term>, String> {
    let job = crate::timing::job();
    let units = [Term::one(), Term::Atom(Atom::I), Term::int(-1), mul(vec![Term::int(-1), Term::Atom(Atom::I)])];
    (0..1usize << (2 * n))
        .map(|w| {
            if job.out_of_time() {
                return Err("時間の中で係数を計算し終わりませんでした".into());
            }
            // tr(PA) = Σ_i P_ij A_ji（P* = P）
            let sum = (0..1 << n)
                .map(|i| {
                    let (j, turn) = entry(w, n, i);
                    mul(vec![units[turn as usize].clone(), m.at(j, i).clone()])
                })
                .collect();
            Ok(tidy(mul(vec![Term::rat(1, 1 << n), tidy(add(sum))])))
        })
        .collect()
}

pub(super) fn answer(text: &str, factor: Option<&str>, params: &Params) -> Result<Answer, String> {
    let t = exact(text, params)?;
    let Term::Matrix(rows, cols, _) = t else { return Err("pauli(A) の A は、2×2・4×4・8×8 … の行列です".into()) };
    if rows != cols || !rows.is_power_of_two() {
        return Err(format!("I, X, Y, Z のテンソル積で書けるのは、大きさが 2 の累乗の正方行列です（{rows}×{cols} です）"));
    }
    let Some(m) = EMat::of_term(&t) else { return Err("行列を読めません".into()) };
    let n = rows.trailing_zeros() as usize;
    if let Some(f) = factor {
        let f = exact(f, params)?;
        let want = pow(Term::int(2), Term::int(-(n as i64)));
        if !vanish::vanishes(&crate::exact::term::sub(f, want)) {
            return Ok(Answer {
                kind: format!("成り立たない（偽）。{rows}×{rows} の行列では、係数は 1/{rows} · tr(P*A)"),
                notes: vec![format!("tr(P*P) = {rows} なので、{rows} で割らないと、A = P のときも係数が 1 になりません")],
                ..Default::default()
            });
        }
    }
    let c = coefficients(&m, n)?;
    let list = |latex: bool| -> Vec<(Term, String)> { c.iter().enumerate().filter(|x| !x.1.is_zero()).map(|(w, c)| (c.clone(), name(w, n, latex))).collect() };
    let found = list(false);
    let head = if factor.is_some() { "成り立つ（真）。" } else { "" };
    let title = if text.chars().count() == 1 { format!("{text} = ") } else { String::new() };
    let mut out = Answer {
        kind: if found.len() <= 16 { format!("{head}{title}{}", joined(&found, false)) } else { format!("{head}{title}I, X, Y, Z のテンソル積 {} 個の和", found.len()) },
        latex: Some(joined(&list(true), true)),
        ..Default::default()
    };
    out.notes.push("X = (0 1; 1 0)、Y = (0 −i; i 0)、Z = (1 0; 0 −1)、I は単位行列".into());
    out.notes.push(format!("{} 個のうち、係数が 0 でないのは {} 個。係数は 1/{rows} · tr(P*A) の 1 通りに決まる", c.len(), found.len()));
    // 係数がすべて実数 ⇔ エルミート（P* = P で、P は 1 次独立）
    let imaginary = c.iter().any(|c| has_i(c) && !re_im(c).is_some_and(|(_, b)| vanish::vanishes(&b)));
    let unsure = c.iter().any(|c| has_i(c) && re_im(c).is_none());
    out.notes.push(if unsure { "係数がすべて実数かは、文字の値で変わります".into() } else if imaginary { "実数でない係数があるので、A はエルミートでない（A* ≠ A）".into() } else { "係数がすべて実数なので、A はエルミート（A* = A）".to_string() });
    match n {
        1 if !imaginary => {
            let v: Option<Vec<f64>> = c[1..].iter().map(|c| now(c, params)).collect();
            out.arrow = v.and_then(|v| v.try_into().ok());
        }
        2 => {
            // 行が左の因子、列が右の因子
            out.boards.push(Board { title: "左の因子（行 I, X, Y, Z）⊗ 右の因子（列 I, X, Y, Z）の係数".into(), rows: 4, cols: 4, cells: c.iter().cloned().map(Some).collect(), at: (0, 0) });
        }
        _ => {}
    }
    Ok(out)
}
