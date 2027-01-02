//! 図を描く行に添える、「どの点でも成り立つか」の答え。図と種類の文は変えず、注だけを足す。
//!
//! | 行 | 図 | 注 |
//! |---|---|---|
//! | `x>2⇒x^(2)>4`（∀ を書かない ⇒・⇔） | 文が成り立つ点の領域 | どの x でも成り立つ（真） |
//! | `x^(2)>4⇒x>2` | 同じ | いつでも成り立つ文ではない（偽）。反例: x = -17 |
//!
//! 答えは、∀ を付けた文 [`crate::judge::statement_row`] を今までの道で読んだもの。決められないときは、何も足さない。微分方程式の行の「ほかの行の y は、この方程式の解です」は `generic/dependent.rs`

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;

/// ∀ を付けた文の答え（種類の文）。行の注と種類の文は、元のまま
fn asked(text: &str, params: &Params) -> Option<String> {
    let before = crate::expand::kind_label();
    let mut out = None;
    crate::expand::trial(|| {
        crate::expand::clear_kind();
        if let Some(Ok(_)) = crate::judge::statement_row(text, params) {
            out = crate::expand::kind_label();
        }
        None::<()>
    });
    match before {
        Some(k) => crate::expand::set_kind(k),
        None => crate::expand::clear_kind(),
    }
    out
}

/// 使っている座標（スライダーと、ほかの行で決めた名前のほか）
fn coordinates(s: &Scan, params: &Params) -> Option<Vec<String>> {
    let names = s.names();
    // ∃n∈ℤ の n は、文の中だけの文字
    let bound = |n: &str| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "exists") && matches!(s.tok(k + 2), Some(Tok::Var(v)) if v == n));
    let free: Vec<String> = names.into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n) && !bound(n)).collect();
    let mut out: Vec<String> = free.iter().filter(|n| matches!(n.as_str(), "x" | "y" | "z")).cloned().collect();
    out.sort();
    (out.len() == free.len() && !out.is_empty()).then_some(out)
}

/// 括弧の外のカンマで分けた部分
fn outer(source: &str) -> Vec<&str> {
    let mut depth = 0i32;
    source
        .split(|c: char| {
            depth += i32::from(matches!(c, '(' | '[' | '⟦')) - i32::from(matches!(c, ')' | ']' | '⟧'));
            c == ',' && depth == 0
        })
        .collect()
}

/// ∀ を書かない含意・同値
fn implication(source: &str, params: &Params) -> Option<String> {
    // 対数の底と、一般解の番号 ∃n∈ℤ は読む
    let plain = source.replace("@logbase(", "(").replace("@exists(n∈ℤ)", "").replace("@exists(k∈ℤ)", "").replace("@exists(m∈ℤ)", "");
    if !source.contains(['⇒', '⇔']) || plain.contains(['@', '⦃', ';', '∈']) || crate::judge::endless_iffs(source) {
        return None;
    }
    // 関係を決める行 $x\mathrel Ry\Leftrightarrow x\le y$ は、文ではない（2 度目なら、決める道が誤りを言う）
    if crate::parser::relation_head(source).is_some_and(|h| crate::expand::definable(&h.0)) {
        return None;
    }
    let s = Scan::new(source)?;
    s.find_outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')))?;
    // カンマは、解の並び x = 1, 2 のものだけ（x = 1, y = 2 は、行の条件の並び）
    if s.outside(|t| *t == Tok::Comma) && outer(source).iter().skip(1).any(|p| p.split(['⇒', '⇔', '∧', '∨']).next().is_some_and(|v| v.contains(['=', '<', '>', '≤', '≥', '≠', '∣']))) {
        return None;
    }
    let at = coordinates(&s, params)?;
    // ほかの行が複素数と決めた文字の文は、その行の条件も使う段（complex_given.rs）が答える
    if at.iter().any(|v| crate::letter_kinds::is_complex(v)) {
        return None;
    }
    // Im z・i のある文の z は複素数。実数と読むと、$\operatorname{Im}z>0$ を満たす z が無く、どんな文も「真」になる
    let complex = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Const(crate::parser::Constant::I)))) || ["Im ", "Im(", "Re ", "Re(", "conj(", "{Arg}"].iter().any(|w| source.contains(w));
    // シートのほかの行が決めた種類（letter_kinds.rs）が先
    let plane = |v: &str| match crate::letter_kinds::of(v) {
        Some(k) => k == crate::letter_kinds::Kind::Complex,
        None => complex && v == "z",
    };
    let complex = at.iter().any(|v| plane(v));
    let heads: String = at.iter().map(|v| format!("@forall({v}∈{}) ", if plane(v) { "ℂ" } else { "ℝ" })).collect();
    let decided = |k: &String| k.starts_with("成り立つ（真）") || k.starts_with("成り立たない（偽）");
    let kind = asked(&format!("{heads}({source})"), params).filter(decided).or_else(|| as_sets(source, &at, params))?;
    if kind.starts_with("成り立つ（真）") {
        // 複素数の文の「真」は、理由も書く道（complex_given.rs）が答える
        return (!complex || at != ["z"]).then(|| format!("どの {} でも成り立つ（真）", at.join(", ")));
    }
    kind.strip_prefix("成り立たない（偽）").map(|rest| format!("いつでも成り立つ文ではない（偽）{rest}"))
}

/// 座標の無い、文字だけの含意・同値に、省いた ∀ を補った文と、その注。i〜n は整数、ほかは実数
pub(super) fn letters_only(source: &str, params: &Params) -> Option<(String, String)> {
    if !source.contains(['⇒', '⇔']) || source.contains(['@', '⦃', ';', '∈']) {
        return None;
    }
    let s = Scan::new(source)?;
    s.find_outside(|t| matches!(t, Tok::Sym('⇒' | '⇔')))?;
    if s.outside(|t| *t == Tok::Comma) {
        return None;
    }
    let mut free: Vec<String> = s.names().into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n)).collect();
    free.sort();
    free.dedup();
    // 約数・合同式の文は整数の文として読む（judge/unsaid.rs）。括弧の前の f・φ は決めていない関数
    let called = |n: &String| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::LParen));
    if source.contains('∣') || ["gcd", "lcm", "mod(", "%%"].iter().any(|w| source.contains(w)) || free.iter().any(|n| !matches!(n.as_str(), "a" | "b" | "c" | "k" | "m" | "n") && called(n)) {
        return None;
    }
    // 座標・時刻・点の名前（大文字）があれば、図の行か、ほかの読み
    let letter = |n: &String| n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n.as_str(), "x" | "y" | "z" | "t" | "r" | "e" | "d") && !n.contains('_');
    if free.is_empty() || free.len() > 6 || !free.iter().all(letter) || free.iter().any(|n| crate::letter_kinds::is_complex(n)) {
        return None;
    }
    let whole = |n: &String| crate::letter_kinds::whole_or(n, matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n"));
    // ギリシャ文字は {alpha} と書く
    let written = |n: &String| if n.len() > 1 && !n.starts_with('{') && n.bytes().all(|b| b.is_ascii_alphabetic()) { format!("{{{n}}}") } else { n.clone() };
    // $\varepsilon$ は正の数
    let small = |n: &String| matches!(n.as_str(), "varepsilon" | "epsilon");
    let heads: String = free.iter().map(|n| format!("@forall({}∈{}) ", written(n), if whole(n) { "ℤ" } else if small(n) { "(0,∞)" } else { "ℝ" })).collect();
    let said = |of: &dyn Fn(&&String) -> bool| free.iter().filter(of).map(|n| crate::views::choice::greek(n)).collect::<Vec<_>>().join("、");
    let (real, integer) = (said(&|n| !whole(n) && !small(n)), said(&|n| whole(n)));
    let what = [(real, "実数"), (said(&|n| small(n)), "正の数"), (integer, "整数")].into_iter().filter(|(n, _)| !n.is_empty()).map(|(n, k)| format!("どの{k} {n} でも")).collect::<Vec<_>>().join("、");
    Some((format!("{heads}({source})"), format!("∀ が省かれていると読みました（{what}）")))
}

/// 図を描けない含意・同値の、真偽だけ
pub(super) fn verdict(source: &str, params: &Params) -> Option<String> {
    implication(source, params)
}

/// $\sqrt{x+2}>x\Leftrightarrow-2\le x<2$ のように、両側の解の集合を比べる
fn as_sets(source: &str, at: &[String], params: &Params) -> Option<String> {
    let parts = crate::views::set_of_sets::split(source, |c| c == '⇔');
    let ([x], [a, b]) = (at, parts.as_slice()) else { return None };
    if x != "x" || source.contains(['⇒', '@']) {
        return None;
    }
    let before = crate::expand::kind_label();
    let mut out = None;
    crate::expand::trial(|| {
        crate::expand::clear_kind();
        if crate::equation::compile_one(&format!("⦃x∣(x∈ℝ)∧({a})⦄=⦃x∣(x∈ℝ)∧({b})⦄"), params, &crate::equation::Space::standard()).is_ok() {
            out = crate::expand::kind_label();
        }
        None::<()>
    });
    match before {
        Some(k) => crate::expand::set_kind(k),
        None => crate::expand::clear_kind(),
    }
    out.filter(|k| k.starts_with("成り立つ（真）") || k.starts_with("成り立たない（偽）"))
}

/// 図のある行の答えに、注を足す
pub(super) fn note(source: &str, params: &Params) {
    crate::angle_products::note();
    crate::generic::edges::note();
    if let Some(n) = implication(source, params) {
        crate::expand::add_note(&n);
    }
}
