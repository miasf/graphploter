//! 和の記号を省いた、判定の行と値の行（縮約の約束）: 1 つの項に 2 回出る番号は足す。
//!
//! | 書いた行 | 直した文 |
//! |---|---|
//! | `A_(ij)A_(ij)=30`・`{varepsilon}_(ijk){varepsilon}_(ijk)=6` | `@sumset(j; ⊤) (@sumset(i; ⊤) (A_(ij)A_(ij)))=30` |
//! | `{varepsilon}_(ijk){varepsilon}_(ilm)=@cdiff(jl)@cdiff(km)-@cdiff(jm)@cdiff(kl)` | i だけを足し、残りの番号は全部の組で |
//! | `u_(i)v_(i)`・`s=u_(i)v_(i)` | 内積 |
//! | `@cdiff(ij)@cdiff(jk)=@cdiff(ik)`（大きさの分かるものが無い） | 番号は 1 から 3（注に書く） |
//!
//! - 1 つの項に 1 回だけ出る番号は、式の全部で「どの番号でも」の番号。だから $C_{ij}=A_{ij}B_{ij}$ は成分ごとの積のまま
//! - 成分 1 つと数の等式 $A_{ii}=1$ は「対角がどれも 1」とも読むので足さず、注に書く。値の行の $T_{ijj}$ も同じ（`tensors.rs`）
//! - 番号の付いた名前がどれも、組・行列・テンソル（と ε・δ）と分かる行だけ。数列 $a_nb_n$ と、大きさの文字 $B_{m,n}B_{n,m}$ は足さない。番号の付いた名前を決める行
//!   $t_i=\sigma_{ij}n_j$ は [`super::entries`]、計量のある一覧は `derivatives/covariant.rs`
//!
//! テストは `core/tests/repeated_indices.rs`

use std::collections::BTreeSet;

use super::entries::{letter, repeated_sums};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 名前 `name` が、成分の並び（組・行列・テンソル）と分かるか
fn table(name: &str, lines: &[&str], depth: usize) -> bool {
    lines.iter().any(|l| {
        let Some(s) = Scan::new(l).filter(|s| letter(s.tok(0)).as_deref() == Some(name)) else { return false };
        match s.tok(1) {
            Some(Tok::Rel(Rel::Eq)) => true,
            Some(Tok::Sub) if s.tok(2) == Some(&Tok::LParen) => {
                let Some(e) = s.close(2).filter(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))) else { return false };
                let Some(at) = super::entries::plain_indices(&s, 3, e) else { return false };
                if sized(name, lines, 2) {
                    return false;
                }
                // 番号 1 つで決めた並びは、右辺が表の成分でできているときだけ（数列は足さない）
                at.len() > 1 || depth > 0 && names(&s, e + 2).is_some_and(|n| !n.is_empty() && n.iter().all(|n| n != name && (sign(n) || table(n, lines, depth - 1))))
            }
            _ => false,
        }
    })
}

/// 添字が番号でなく、大きさの文字 `B_(m,n)=@matrixof(i,1,m;j,1,n)(…)`・`J_(m,n)=(1)_(1≤i≤m,1≤j≤n)`（右辺が行列）か。その行列で作った
/// `C_(m,n)=2B_(m,n)` も
fn sized(name: &str, lines: &[&str], depth: usize) -> bool {
    lines.iter().any(|l| {
        let Some(s) = Scan::new(l).filter(|s| letter(s.tok(0)).as_deref() == Some(name) && s.tok(1) == Some(&Tok::Sub)) else { return false };
        let Some(e) = s.close(2).filter(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))) else { return false };
        let whole = (e + 2..s.len_tokens()).any(|k| match s.tok(k) {
            Some(Tok::Op(o)) => o == "matrixof",
            // 成分 (…) の後ろの範囲 _(1≤i≤m,1≤j≤n)
            Some(Tok::Sub) => s.close(k + 1).is_some_and(|c| (k + 2..c).any(|q| matches!(s.tok(q), Some(Tok::Rel(_))))),
            _ => false,
        });
        whole || depth > 0 && (e + 2..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sub)).filter_map(|k| letter(s.tok(k - 1))).any(|n| n != name && sized(&n, lines, depth - 1))
    })
}

/// 符号の記号 ε
fn sign(name: &str) -> bool {
    matches!(name, "varepsilon" | "epsilon")
}

/// 字句 `from` から後の、番号の括弧が付いた名前（名前でないものに付いていれば None）
fn names(s: &Scan, from: usize) -> Option<BTreeSet<String>> {
    (from..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sub)).map(|k| if k > from { letter(s.tok(k - 1)) } else { None }).collect()
}

/// 測度の部分 `{nu}_(pp)(集合)`・`{nu}_(pp)([0,3])` の行か
fn measure_part(line: &str) -> bool {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    t.match_indices("_(pp)(").any(|(k, m)| {
        let (head, set) = (&t[..k], &t[k + m.len()..]);
        ["mu", "nu", "{mu}", "{nu}", "{lambda}"].iter().any(|n| head.ends_with(n)) || set.starts_with(['[', '⦃'])
    })
}

/// 番号をずらした項 `c_(n-1,k)` のある行か
fn shifted(line: &str) -> bool {
    line.match_indices("_(").any(|(k, _)| crate::views::set_of_sets::matching(&line[k + 1..]).is_some_and(|e| line[k + 1..k + 1 + e].contains("-1") || line[k + 1..k + 1 + e].contains("+1")))
}

/// 行の文と、注
struct Change {
    text: String,
    note: String,
}

fn change(line: &str, lines: &[&str], params: &Params) -> Option<Change> {
    // a_1b_1+…+a_nb_n の n は、項の数
    if !line.contains("_(") && !line.contains("@cdiff(") || line.contains(['…', '⋯']) {
        return None;
    }
    // ルベーグ分解の部分の名前 ν_pp([0,3]) の pp は、2 回出る番号 p ではない
    if measure_part(line) {
        return None;
    }
    let s = Scan::new(line)?;
    let plain = (0..s.len_tokens()).all(|k| match s.tok(k) {
        Some(Tok::Op(o)) => matches!(o.as_str(), "cdiff" | "tr" | "det" | "norm" | "fracpart"),
        Some(Tok::Sym(c)) => matches!(c, '·' | '⋅'),
        Some(Tok::Comma) => !s.around(k).is_empty(),
        Some(Tok::Semi) => false,
        // 命令 {network}(…)・{einsum}(…)
        Some(Tok::Var(v)) if v.len() > 2 && s.tok(k + 1) == Some(&Tok::LParen) => crate::generic::body::written(v) != format!("{{{v}}}") || crate::expand::pretty_name(v) != *v,
        _ => true,
    });
    if !plain {
        return None;
    }
    let ends: Vec<usize> = (0..s.len_tokens()).filter(|&k| matches!(s.tok(k), Some(Tok::Rel(_))) && s.around(k).is_empty()).collect();
    // 番号の付いた名前を決める行は、entries.rs が読む
    let head = s.tok(1) == Some(&Tok::Sub) && s.close(2).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)));
    let diagonal = head && {
        let e = s.close(2)?;
        let at = super::entries::plain_indices(&s, 3, e)?;
        at.len() == 2 && at[0] == at[1] && at[0].chars().all(char::is_alphabetic) && !params.contains_key(&at[0]) && ends.len() == 1
    };
    if head && !diagonal {
        return None;
    }
    let used = names(&s, 0)?;
    if !used.iter().all(|n| sign(n) || table(n, lines, 2)) {
        return None;
    }
    if diagonal && s.names().iter().all(|n| used.contains(n) || n.chars().count() == 1 && line.matches(&format!("({n}{n})")).count() > 0) && !s.from(ends[0] + 1).contains(['@', '_']) {
        let v = letter(s.tok(3))?;
        return Some(Change { text: line.into(), note: format!("番号 {v} は 2 回出ますが、足さずに対角の成分 1 つずつで比べます（和なら Σ か tr を付けて書いてください）") });
    }
    let sides: Vec<String> = std::iter::once(0).chain(ends.iter().map(|e| e + 1)).zip(ends.iter().copied().chain([s.len_tokens()])).map(|(a, z)| s.chars(s.start(a), if z < s.len_tokens() { s.start(z) } else { s.len() })).collect();
    let (sums, letters, free) = repeated_sums(&sides, params)?;
    // 値の行の成分 1 つ T_{ijj}・A_{ii} は、足さずに並べる（tensors.rs・contracted.rs が、そう注に書く）
    let within = |v: &String| (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sub)).any(|k| s.close(k + 1).and_then(|e| super::entries::plain_indices(&s, k + 2, e)).is_some_and(|at| at.iter().filter(|a| *a == v).count() > 1));
    if ends.is_empty() && !used.is_empty() && letters.iter().all(within) {
        return None;
    }
    let rels: Vec<String> = ends.iter().map(|&e| s.chars(s.start(e), s.end(e))).collect();
    let mut text = sums[0].clone();
    for (r, side) in rels.iter().zip(&sums[1..]) {
        text += r;
        text += side;
    }
    let mut note = format!("2 回出る番号 {} について足しました", letters.join("・"));
    // δ だけの行は、大きさが決まらないので 3 次元
    if used.is_empty() {
        for v in &letters {
            text = text.replace(&format!("@sumset({v}; ⊤)"), &format!("@sum({v},1,3)"));
        }
        if !ends.is_empty() {
            text = free.iter().map(|v| format!("@forall({v}∈⦃1,2,3⦄) ")).collect::<String>() + &text;
        }
        note += "（番号は 1 から 3 まで）";
    }
    Some(Change { text, note })
}

/// 式の一覧の行 `src` と、これから読む行 `rows` を直す。2 つ目は `rows` の注（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<(String, Vec<String>)> {
    if !src.contains("_(") && !rows.iter().any(|r| r.contains("_(") || r.contains("@cdiff(")) {
        return None;
    }
    let lines: Vec<&str> = src.lines().map(str::trim).collect();
    if lines.iter().any(|l| crate::views::tensor_uses::metric(l)) {
        return None;
    }
    let mut hit = false;
    // 2 つの番号の漸化式 c_{n,k}=c_{n-1,k-1}+c_{n-1,k} の c_{n,n}=1 は、対角の始めの値で、和ではない
    let returning = std::cell::OnceCell::new();
    let change = |l: &str, lines: &[&str], params: &Params| {
        let c = change(l, lines, params)?;
        let found: &BTreeSet<String> = returning.get_or_init(|| crate::self_calls::names(&lines.iter().filter(|l| shifted(l)).map(|l| l.to_string()).collect::<Vec<_>>()));
        (!Scan::new(l)?.names().iter().any(|n| found.contains(n))).then_some(c)
    };
    let out: Vec<String> = lines.iter().map(|l| change(l, &lines, params).inspect(|_| hit = true).map_or_else(|| l.to_string(), |c| c.text)).collect();
    let mut notes = Vec::new();
    for r in rows.iter_mut() {
        if let Some(c) = change(r.trim(), &lines, params) {
            *r = c.text;
            hit = true;
            if !notes.contains(&c.note) {
                notes.push(c.note);
            }
        }
    }
    hit.then(|| (out.join("\n"), notes))
}
