//! 番号で書いた座標 $x_1,\dots,x_n$。教科書の $\sum_{j=1}^nx_j^2=1$・$\lvert x\rvert=1$（$x\in\mathbb R^n$）を、座標 x, y, z, w, w₂, … の式として読む。
//!
//! - 割り当ては座標の 1 番目から順（x₁ = x, x₂ = y, x₃ = z, x₄ = w, x₅ = w₂, …）。どう読んだかは注に書く
//! - $x\in\mathbb R^n$・$(x_1,\dots,x_n)\in\mathbb R^n$ の行（か、行の後ろの条件）があれば、x は n 個の成分のベクトル。$\lvert x\rvert$・$\lVert x\rVert_\infty$・$\max_j\lvert x_j\rvert$ も読める。
//!   無ければ、番号の付いた x だけが出る行の $x_k$ だけを読む（$\lvert x\rvert$ の成分の数は決められない）
//! - x が数列・ベクトル・スライダーなどの名前なら、何もしない。y, z, w と混ざった行も読まない（x₂ と y が別の量かもしれない）
//! - 宣言の無い行は、**今までの道で誤りになった行だけ**を読む（[`settle`]）。前に読めていた行の意味は変わらない
//!
//! x は、隠した名前 [`HIDDEN`] のベクトル (x, y, z, w, …) に替えて今までの道に渡す。成分・和・ノルム・行列との積は、名前のベクトルと同じ道が読む

use crate::equation::{coord_index, coord_name, Plot, Space};
use crate::eval::Params;
use crate::generic::body::Scan;
use crate::parser::{Expr, Tok};

/// 座標のベクトルの隠した名前（利用者の書けない長さの名前。誤りの文では x に戻す）
const HIDDEN: &str = "coordsx";
/// 次元の上限（画面の `MAX_DIMS` と同じ）
pub(crate) const MAX_DIMS: usize = 10;

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 番号の付いた x の名前 `x3` の番号
fn numbered(name: &str) -> Option<usize> {
    name.strip_prefix('x').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).and_then(|d| d.parse().ok())
}

/// 数か、整数の値のスライダー
fn whole(text: &str, params: &Params) -> Option<usize> {
    let t = text.trim_start_matches('(').trim_end_matches(')');
    let v = t.parse::<f64>().ok().or_else(|| params.get(t).filter(|c| c.im == 0.0).map(|c| c.re))?;
    (v.fract() == 0.0 && (1.0..1e6).contains(&v)).then_some(v as usize)
}

/// 宣言 `x∈ℝ^(5)`・`(x_1,…,x_5)∈ℝ^(5)` の成分の数。宣言の形でなければ None、数が合わなければ誤り
fn declaration(line: &str, params: &Params) -> Option<Result<usize, String>> {
    let t = squeezed(line);
    let (left, right) = t.split_once('∈')?;
    // 画面は ℝ^2・ℝ^3 を [-∞,∞] の直積で送る
    let product = right.split('×').all(|f| f == "[-∞,∞]").then(|| right.split('×').count()).filter(|n| *n > 1).map(|n| format!("({n})"));
    let power = product.as_deref().or_else(|| right.strip_prefix("ℝ^"))?;
    let listed = left.strip_prefix('(').and_then(|l| l.strip_suffix(')'));
    if left != "x" && listed.is_none_or(|l| !l.starts_with("x_1,")) || !power.trim_matches(['(', ')']).chars().all(char::is_alphanumeric) {
        return None;
    }
    let n = match whole(power, params) {
        Some(n) => n,
        None => return Some(Err(format!("変数 '{}' はここでは使えません（パラメータとして定義してください）", power.trim_matches(['(', ')'])))),
    };
    if let Some(l) = listed {
        let items: Vec<&str> = l.split(',').collect();
        let last = whole(items.last()?.strip_prefix("x_")?, params)?;
        let dots = items.iter().position(|i| *i == "…");
        let number = |k: usize, i: &str| i == format!("x_{}", k + 1);
        let plain = match dots {
            Some(d) => d + 2 == items.len() && items[..d].iter().enumerate().all(|(k, i)| number(k, i)) && last > d,
            None => items.iter().enumerate().all(|(k, i)| number(k, i)),
        };
        if !plain {
            return None;
        }
        if last != n {
            return Some(Err(format!("成分が {last} 個の組と、ℝ^{n} の次元が合いません")));
        }
    }
    if n > MAX_DIMS {
        return Some(Err(format!("ℝ^{n} は描けません（次元は {MAX_DIMS} まで）")));
    }
    Some(Ok(n))
}

/// 式の一覧で、x（か x₁ など）がほかの物の名前になっているか: 数列・ベクトル・データ・スライダー
fn taken(source: &str, lines: &[&str], params: &Params) -> bool {
    if params.keys().any(|k| k == "x" || numbered(k).is_some()) {
        return true;
    }
    // x ∈ ℝ^n と宣言した一覧の x_1 = 2 は、x₁ の値でなく、座標の条件（超平面）
    let declared = lines.iter().any(|l| declaration(l, params).is_some());
    let defines = |line: &&str| -> bool {
        let Some(s) = Scan::new(line) else { return false };
        let Some(Tok::Var(v)) = s.tok(0) else { return false };
        let head = match s.tok(1) {
            _ if v == "x" && s.tok(1) == Some(&Tok::Sub) => s.close(2).map_or(1, |e| e + 1),
            _ if v == "x" || numbered(v).is_some() && !declared => 1,
            _ => return false,
        };
        // x_1=x_2 は、右に番号の付いた x がまだ残っているので、x₁ の値を決めていない
        matches!(s.tok(head), Some(Tok::Rel(crate::parser::Rel::Eq) | Tok::Sym('∼')))
            && Scan::new(&s.from(head + 1)).is_some_and(|r| !r.names().iter().any(|n| numbered(n).is_some()) || head > 1)
    };
    let own = squeezed(source);
    lines.iter().filter(|l| squeezed(l) != own).any(|l| defines(l)) || Scan::new(source).is_some_and(|s| s.tok(0) == Some(&Tok::Var("x".into())) && s.tok(1) == Some(&Tok::Sub) && defines(&source))
}

/// 行の後ろの条件に書いた宣言 `…,x∈ℝ^(5)` を外した文と、成分の数
fn trailing(source: &str, params: &Params) -> Option<(String, Result<usize, String>)> {
    let parts = crate::views::split_args(source).filter(|p| p.len() > 1)?;
    let at = parts.iter().position(|p| declaration(&p.text, params).is_some())?;
    let n = declaration(&parts[at].text, params)?;
    let rest: Vec<&str> = parts.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, p)| p.text.as_str()).collect();
    Some((rest.join(","), n))
}

/// 1 行の、x の使い方
struct Uses {
    /// $x_k$・$x_{j+1}$ がある
    numbered: bool,
    /// 番号の無い x がある
    bare: bool,
    /// 番号の無い x が、大きさ・内積・所属の位置にある（ベクトルとしての使い方）
    vector: bool,
}

/// 値がベクトル・行列の名前か
fn vector_name(v: &str) -> bool {
    use crate::expand::Def;
    matches!(crate::expand::current_defs().get(v), Some(Def::Value(Expr::Tuple(_) | Expr::Matrix { .. })))
}

/// 字句 `k` の x に、ベクトル・行列が掛かっているか: $x\cdot(1,1,1,1)$・$x\cdot x$・$a\cdot x$・$Ax$・$x^Tx$
fn multiplied(s: &Scan, k: usize) -> bool {
    let tuple = |open: usize| s.tok(open) == Some(&Tok::LParen) && s.close(open).is_some_and(|e| s.arguments(open, e).len() > 1);
    let after = |j: usize| match s.tok(j) {
        Some(Tok::Var(v)) => v == "x" || vector_name(v),
        Some(Tok::LMat) => true,
        _ => tuple(j),
    };
    let before = |j: usize| match s.tok(j) {
        Some(Tok::Var(v)) => v == "x" || vector_name(v),
        Some(Tok::RMat) => true,
        Some(Tok::RParen) => (0..j).any(|o| s.close(o) == Some(j) && tuple(o)),
        _ => false,
    };
    let star = |t: Option<&Tok>| matches!(t, Some(Tok::Star | Tok::Ast));
    let transposed = s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && matches!(s.tok(k + 3), Some(Tok::Var(t)) if t == "T");
    let next = if star(s.tok(k + 1)) { k + 2 } else { k + 1 };
    let last = k.checked_sub(1).map(|j| if star(s.tok(j)) { j.checked_sub(1) } else { Some(j) });
    transposed || after(next) || last.flatten().is_some_and(before)
}

/// x だけの行か（ほかの座標・x を束縛する命令・x の関数の定義があれば None）
fn uses(s: &Scan) -> Option<Uses> {
    let mut out = Uses { numbered: false, bare: false, vector: false };
    let bound = s.bound(&|_| false);
    if bound.iter().any(|b| b == "x" || numbered(b).is_some()) {
        return None;
    }
    for k in 0..s.len_tokens() {
        // 微分方程式 x_1'=x_2・微分形式 dx_1∧dx_2 の x₁ は、座標でない
        if s.tok(k) == Some(&Tok::Prime) {
            return None;
        }
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if (v == "x" || numbered(v).is_some()) && k > 0 && s.tok(k - 1) == Some(&Tok::Var("d".into())) {
            return None;
        }
        if v == "x" {
            if s.tok(k + 1) == Some(&Tok::Sub) {
                out.numbered = true;
                continue;
            }
            out.bare = true;
            let normed = s.around(k).first().is_some_and(|&o| s.norm(o) || o > 0 && matches!(s.tok(o - 1), Some(Tok::Op(p)) if p == "lpnorm"));
            out.vector |= normed || matches!(s.tok(k + 1), Some(Tok::Sym('∈' | '∉'))) || multiplied(s, k);
        } else if let Some(j) = numbered(v) {
            // x₀ は、座標でなく「1 つの点」の書き方
            if j == 0 {
                return None;
            }
            out.numbered = true;
        } else if coord_index(v).is_some() || v == "dx" {
            return None;
        }
    }
    // 関数の定義の頭 f(x_1,x_2)=…（ほかの行で決めた f なら、方程式 f(x_1,x_2)=1）
    if let (Some(Tok::Var(f)), Some(Tok::LParen)) = (s.tok(0), s.tok(1)) {
        let end = s.close(1)?;
        if !crate::expand::is_defined(f) && s.tok(end + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq)) && (2..end).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == "x" || numbered(v).is_some())) {
            return None;
        }
    }
    (out.numbered || out.bare).then_some(out)
}

/// 項の切れ目（足し引き・関係・区切り・括弧・論理の記号）
pub(crate) fn cuts(t: Option<&Tok>) -> bool {
    match t {
        None | Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Ellipsis | Tok::Eof) => true,
        Some(Tok::Sym(c)) => matches!(c, '∧' | '∨' | '⇒' | '⇔' | '⦄' | '∣' | '≠' | '∈'),
        _ => false,
    }
}

/// 番号の書き換え: 文 `text` の、番号の付いた字句（`x_3` の 3・`e_3` の 3）を `f` で替えた文と、番号の並び
fn renumbered(text: &str, letters: &[&str], f: &dyn Fn(usize, usize) -> usize) -> Option<(String, Vec<usize>)> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut found) = (String::new(), 0, Vec::new());
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some((l, d)) = letters.iter().find_map(|l| v.strip_prefix(l).filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).map(|d| (l, d))) else { continue };
        let j: usize = d.parse().ok()?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{l}_{} ", f(found.len(), j)));
        found.push(j);
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some((out, found))
}

/// 番号の付いた字の並びの …（`x_1^(2)+x_2^(2)+…+x_5^(2)`・`max(abs(x_1),…,abs(x_5))`・`⦃±e_1,…,±e_4⦄`・`x_1x_2+x_2x_3+…+x_4x_5`）を、間の項を書いた文に。
/// 前の項と終わりの項が番号のほかは同じで、番号がどれも同じだけ進むときだけ
pub(crate) fn filled(text: &str, letters: &[&str]) -> Option<String> {
    let s = Scan::new(text)?;
    let at = (0..s.len_tokens()).find(|&k| s.tok(k) == Some(&Tok::Ellipsis))?;
    let joint = s.tok(at.checked_sub(1)?)?.clone();
    if !matches!(joint, Tok::Plus | Tok::Comma | Tok::Star) || s.tok(at + 1) != Some(&joint) {
        return None;
    }
    let level = s.around(at).len();
    let ends = |t: Option<&Tok>| cuts(t) || joint == Tok::Star && t == Some(&Tok::Star);
    let opening = |k: usize| s.around(k).len() < level || s.tok(k).is_some_and(|t| *t == Tok::Sym('⦃') || matches!(t, Tok::LParen | Tok::LBracket)) && s.around(k + 1).len() == level && s.around(k).len() < level;
    let mut a = at - 1;
    while a > 0 && !opening(a - 1) && !(s.around(a - 1).len() == level && ends(s.tok(a - 1))) {
        a -= 1;
    }
    let mut b = at + 2;
    while b < s.len_tokens() && !(s.around(b).len() <= level && ends(s.tok(b))) {
        b += 1;
    }
    let first = s.chars(s.start(a), s.end(at - 2));
    let last = s.chars(s.start(at + 2), s.end(b - 1));
    let (shape, from) = renumbered(&first, letters, &|_, _| 0)?;
    let (other, to) = renumbered(&last, letters, &|_, _| 0)?;
    let step = to.first()?.checked_sub(*from.first()?)?;
    if step == 0 || squeezed(&shape) != squeezed(&other) || from.iter().zip(&to).any(|(p, q)| q.checked_sub(*p) != Some(step)) {
        return None;
    }
    if step > 4096 {
        return None;
    }
    let sign = match joint {
        Tok::Plus => "+",
        Tok::Comma => ",",
        _ => "*",
    };
    let between: Vec<String> = (1..step).filter_map(|d| renumbered(&first, letters, &|_, j| j + d).map(|r| r.0)).collect();
    let mut out = s.chars(0, s.end(at - 2));
    for t in between {
        out.push_str(sign);
        out.push_str(&t);
    }
    out.push_str(sign);
    out.push_str(&s.from(at + 2));
    // もう 1 つ … があれば、続けて
    Some(filled(&out, letters).unwrap_or(out))
}

/// 番号 `head` の動く範囲（`j`・`j∈ℤ∩[1,4]`・`j∈⦃1,2,3⦄`・`j; j=1,…,4`）と、番号の名前。範囲を書いていなければ 1〜n
fn indices(head: &str, n: Option<usize>, params: &Params) -> Option<(String, Vec<usize>)> {
    let t = squeezed(head);
    let name = |v: &str| (v.chars().count() == 1 && v.chars().all(char::is_alphabetic)).then(|| v.to_string());
    let span = |a: &str, b: &str| Some((whole(a, params)?..=whole(b, params)?).collect::<Vec<_>>()).filter(|v| v.len() <= 4096);
    let Some((v, range)) = t.split_once(['∈', ';']) else { return Some((name(&t)?, (1..=n?).collect())) };
    let v = name(v)?;
    if range == "⊤" {
        return Some((v, (1..=n?).collect()));
    }
    let list = |l: &str| -> Option<Vec<usize>> {
        match l.split(',').collect::<Vec<_>>().as_slice() {
            [first @ .., "…", last] => {
                let first: Vec<usize> = first.iter().map(|i| whole(i, params)).collect::<Option<_>>()?;
                first.windows(2).all(|w| w[1] == w[0] + 1).then_some(())?;
                Some((*first.first()?..=whole(last, params)?).collect())
            }
            items => items.iter().map(|i| whole(i, params)).collect(),
        }
    };
    let out = if let Some(r) = range.strip_prefix("ℤ∩[").and_then(|r| r.strip_suffix(']')) {
        let (a, b) = r.split_once(',')?;
        span(a, b)?
    } else if let Some(r) = range.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')) {
        list(r)?
    } else {
        list(range.strip_prefix(&format!("{v}="))?)?
    };
    (!out.is_empty()).then_some((v, out))
}

/// 有限の番号の $\max_j$・$\min_j$ を、`max (…, …)` に開いた文。番号の範囲を書いていない $\sum_j$・$\prod_j$ には 1〜n を書く。
/// 替える所が無ければ None
fn opened(text: &str, n: Option<usize>, params: &Params) -> Option<String> {
    let s = Scan::new(text)?;
    for k in 0..s.len_tokens() {
        let Some(Tok::Op(op)) = s.tok(k) else { continue };
        let kind = match op.as_str() {
            "max" | "choicemax" | "choicesup" => "max",
            "min" | "choicemin" | "choiceinf" => "min",
            "sumset" => "sum",
            "prodset" => "prod",
            _ => continue,
        };
        if s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let end = s.close(k + 1)?;
        let head = s.chars(s.end(k + 1), s.start(end));
        if matches!(kind, "sum" | "prod") {
            let top = n.filter(|_| squeezed(&head).ends_with(";⊤"));
            let Some(top) = top else { continue };
            let v = head.split(';').next()?.trim();
            let out = format!("{}@{kind}({v},1,{top}){}", s.until(k), s.chars(s.end(end), s.len()));
            return Some(opened(&out, n, params).unwrap_or(out));
        }
        let Some((v, range)) = indices(&head, n, params) else { continue };
        // 中身は、同じ深さの足し引き・関係・区切りの前まで
        let level = s.around(k).len();
        let stop = (end + 1..s.len_tokens()).find(|&j| j > end + 1 && s.around(j).len() <= level && cuts(s.tok(j))).unwrap_or(s.len_tokens());
        if stop <= end + 1 {
            continue;
        }
        let body = s.chars(s.start(end + 1), s.end(stop - 1));
        let items: Vec<String> = range.iter().map(|j| crate::basis::put(&body, &v, *j)).collect::<Option<_>>()?;
        let tail = if stop < s.len_tokens() { s.from(stop) } else { String::new() };
        let out = if items.len() == 1 { format!("{}({}){tail}", s.until(k), items[0]) } else { format!("{}{kind} ({}){tail}", s.until(k), items.join(",")) };
        return Some(opened(&out, n, params).unwrap_or(out));
    }
    None
}

/// x を隠した名前に替えた文
fn hidden(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let by = if v == "x" { format!("{{{HIDDEN}}}") } else if let Some(j) = numbered(v) { format!("{{{HIDDEN}}}_({j})") } else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&by);
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

pub(crate) fn subscript(n: usize) -> String {
    n.to_string().chars().map(|c| char::from_u32('₀' as u32 + c as u32 - '0' as u32).unwrap_or(c)).collect()
}

/// 座標の名前（w₂ は添字で）
pub(crate) fn shown(k: usize) -> String {
    if k < 4 { coord_name(k) } else { format!("w{}", subscript(k - 2)) }
}

/// 割り当ての文「x₁ = x, x₂ = y, x₃ = z, x₄ = w」
fn assignment(n: usize) -> String {
    let one = |k: usize| format!("x{} = {}", subscript(k + 1), shown(k));
    if n <= 6 { (0..n).map(one).collect::<Vec<_>>().join(", ") } else { format!("{}, …, {}", (0..5).map(one).collect::<Vec<_>>().join(", "), one(n - 1)) }
}

/// 読み替えた文 `text` を、座標のベクトルを入れて読む
fn compiled(text: &str, n: Option<usize>, params: &Params, read: &dyn Fn(&str) -> Result<Plot, String>) -> Result<Plot, String> {
    let filled = filled(text, &["x"]).unwrap_or_else(|| text.to_string());
    let opened = opened(&filled, n, params).unwrap_or(filled);
    let replaced = hidden(&opened).ok_or("内部エラー: 番号の座標")?;
    let vector: Vec<Expr> = (0..n.unwrap_or(MAX_DIMS)).map(|k| Expr::Var(coord_name(k))).collect();
    let _held = crate::expand::with_value(HIDDEN, Expr::Tuple(vector));
    crate::expand::note_used("x");
    read(&replaced).map_err(|e| {
        // 「w2 を使うには、次元を 5 以上に…」は、書いた番号で
        let named = e.split_once(" を使うには").and_then(|(v, _)| coord_index(v)).filter(|k| *k >= 3);
        let e = match named {
            Some(k) => e.replacen(&format!("{} ", coord_name(k)), &format!("x{}（座標 {}）", subscript(k + 1), shown(k)), 1),
            None => e,
        };
        e.replace(&format!("{{{HIDDEN}}}"), "x").replace(HIDDEN, "x")
    })
}

/// 使った番号のいちばん大きいもの（注に書く割り当ての長さ）
fn reach(plot: &Plot, text: &str, params: &Params) -> usize {
    let s = Scan::new(&filled(text, &["x"]).unwrap_or_else(|| text.into()));
    let mut most = s.iter().flat_map(|s| s.names()).filter_map(|v| numbered(&v)).max().unwrap_or(0);
    // Σ_{j=1}^5 の上の端
    if let Some(s) = &s {
        for k in 0..s.len_tokens() {
            if let (Some(Tok::Op(op)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) {
                let Some(end) = s.close(k + 1) else { continue };
                let top = match op.as_str() {
                    "sum" | "prod" => s.arguments(k + 1, end).get(2).and_then(|t| whole(&squeezed(t), params)),
                    _ => indices(&s.chars(s.end(k + 1), s.start(end)), None, params).and_then(|r| r.1.last().copied()),
                };
                most = most.max(top.unwrap_or(0));
            }
        }
    }
    // Σ_{i<j≤4} x_i x_j・x_{j+1} など: 式に残った、表示していない座標
    let hidden = plot.used_params().iter().filter_map(|v| coord_index(v)).max().map_or(0, |k| k + 1);
    most.max(hidden).clamp(1, MAX_DIMS)
}

fn explain(n: usize) {
    crate::expand::add_note(&format!("座標を番号で読みました: {}", assignment(n)));
}

/// 宣言のある行の、今までの道より先の読み（$\lvert x\rvert=1$ を x = ±1 と読まない）。宣言が無いか、x だけの行でなければ None
pub(crate) fn declared(source: &str, params: &Params, read: &dyn Fn(&str) -> Result<Plot, String>) -> Option<Result<Plot, String>> {
    if !source.contains('x') || source.contains(HIDDEN) || declaration(source, params).is_some() {
        return None;
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let written = trailing(source, params);
    let (text, n) = match written {
        Some((rest, n)) => (rest, n),
        None => (source.to_string(), lines.iter().find_map(|l| declaration(l, params))?),
    };
    let s = Scan::new(&text)?;
    uses(&s).filter(|u| u.numbered || u.vector)?;
    if taken(source, &lines, params) {
        return None;
    }
    let n = match n {
        Ok(n) => n,
        Err(e) => return Some(Err(e)),
    };
    for (name, _) in params.iter().filter(|(k, _)| lines.iter().any(|l| declaration(l, params).is_some() && squeezed(l).ends_with(&format!("^({k})")))) {
        crate::expand::note_params(&[name.clone()]);
    }
    Some(compiled(&text, Some(n), params, read).inspect(|_| explain(n)))
}

/// 1 つの文字 x で書いた点の集合 `⦃x∣…⦄` を、読める形に: 宣言 $x\in\mathbb R^n$ のある一覧では、条件に $x\in\mathbb R^n$ を足し
/// （足さないと、x は数直線の数）、$x\in\mathbb R^n$ のある集合では、番号の範囲を書いていない $\max_j$・$\sum_j$ と有限の番号の $\max$ を開く。
/// 定義の行にも効くように、一覧を読む前に書き直す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let set = |l: &str| squeezed(l).contains("⦃x∣");
    if !src.lines().chain(rows.iter().map(String::as_str)).any(set) {
        return None;
    }
    let lines: Vec<&str> = src.lines().chain(rows.iter().map(String::as_str)).collect();
    let given = lines.iter().find_map(|l| declaration(l, params)).and_then(Result::ok).filter(|_| !taken("", &lines, params));
    let put = |l: &str| if set(l) { gathered(l, given, params) } else { l.to_string() };
    let out: Vec<String> = src.lines().map(put).collect();
    let own: Vec<String> = rows.iter().map(|r| put(r)).collect();
    let same = out.iter().zip(src.lines()).all(|(a, b)| a == b) && own.iter().zip(rows.iter()).all(|(a, b)| a == b);
    if same {
        return None;
    }
    rows.clone_from_slice(&own);
    Some(out.join("\n"))
}

/// 1 行の [`open`]
fn gathered(line: &str, given: Option<usize>, params: &Params) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    let head = |k: usize| s.tok(k) == Some(&Tok::Sym('⦃')) && s.tok(k + 1) == Some(&Tok::Var("x".into())) && s.tok(k + 2) == Some(&Tok::Sym('∣'));
    let Some((open, close)) = (0..s.len_tokens()).filter(|&k| head(k)).find_map(|k| s.close(k).map(|c| (k, c))) else { return line.into() };
    let cond = s.chars(s.end(open + 2), s.start(close));
    let member = (open + 3..close).any(|k| s.tok(k) == Some(&Tok::Var("x".into())) && s.tok(k + 1) == Some(&Tok::Sym('∈')));
    // 条件の中の x∈ℝ^(n) が決める成分の数
    let own = crate::views::split_outside(&cond, '∧').and_then(|p| {
        p.iter().find_map(|p| {
            let t = p.text.trim();
            let bare = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t);
            declaration(bare, params)?.ok()
        })
    });
    let (n, cond) = match (own, given) {
        (Some(n), _) => (n, cond),
        (None, Some(n)) if !member => (n, format!("(x∈ℝ^({n}))∧({cond})")),
        _ => return line.into(),
    };
    let cond = opened(&cond, Some(n), params).unwrap_or(cond);
    format!("{}⦃x∣{cond}⦄{}", s.until(open), gathered(&s.chars(s.end(close), s.len()), given, params))
}

/// 一覧の宣言 $x\in\mathbb R^n$ のために、行 `source` の x をベクトルと読むか（宣言の行そのものも）
pub(crate) fn reads(source: &str, params: &Params) -> bool {
    if !source.contains('x') {
        return false;
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if declaration(source, params).is_some() {
        return !taken(source, &lines, params);
    }
    let own = trailing(source, params);
    let text = own.as_ref().map_or(source, |t| &t.0);
    (own.is_some() || lines.iter().any(|l| declaration(l, params).is_some()))
        && Scan::new(text).and_then(|s| uses(&s)).is_some_and(|u| u.numbered || u.vector)
        && !taken(source, &lines, params)
}

/// 今までの道で誤りになった行 `source`（誤りの文は `err`）が、番号の座標の行・宣言の行なら読む。ほかは元の誤りのまま
pub(crate) fn settle(source: &str, params: &Params, space: &Space, err: String, read: &dyn Fn(&str) -> Result<Plot, String>) -> Result<Plot, String> {
    if !source.contains('x') || source.contains(HIDDEN) {
        return Err(err);
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if let Some(n) = declaration(source, params) {
        if taken(source, &lines, params) {
            return Err(err);
        }
        let n = n?;
        crate::expand::mark_def_line("x", None);
        let more = if n > space.dims { format!("。次元を {n} 以上にしてください") } else { String::new() };
        crate::expand::set_kind(format!("座標のベクトル x ∈ ℝ^{n}（{}{more}）", assignment(n)));
        if let Some(name) = Scan::new(source).and_then(|s| s.names().into_iter().find(|v| params.contains_key(v))) {
            crate::expand::note_params(&[name]);
        }
        return Ok(Plot::Multi(Vec::new()));
    }
    let Some(u) = Scan::new(source).and_then(|s| uses(&s)).filter(|u| u.numbered) else { return Err(err) };
    if taken(source, &lines, params) {
        return Err(err);
    }
    if u.vector {
        return Err("x の成分の数が決まっていません（x ∈ ℝ^4 のような行を足してください）".into());
    }
    if u.bare {
        return Err(err);
    }
    // 番号の範囲を書いていない max_j・Σ_j は、成分の数が要る
    let plain = opened(source, None, params).unwrap_or_else(|| source.into());
    if Scan::new(&plain).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "choicemax" | "choicemin" | "choicesup" | "choiceinf")) || matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "sumset" | "prodset")) && s.tok(k + 4) == Some(&Tok::Sym('⊤')))) {
        return Err("番号の動く範囲が決まっていません（x ∈ ℝ^4 のような行を足すか、1 ≤ j ≤ 4 のように書いてください）".into());
    }
    // 読み替えた文の誤りが、書き方の誤り・番号 0 の成分なら、書いた行の誤りの方が正しい（文字の位置もずれない）
    let plot = compiled(source, None, params, read).map_err(|e| {
        let index = e.split_once(" 番目の成分").and_then(|(l, _)| l.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse::<usize>().ok());
        if let Some(k) = index.filter(|k| *k > MAX_DIMS) {
            return format!("x{} まで使う式は描けません（次元は {MAX_DIMS} まで）", subscript(k));
        }
        if e.contains("文字目") || e.contains("成分のベクトルなので") { err } else { e }
    })?;
    explain(reach(&plot, source, params));
    Ok(plot)
}
