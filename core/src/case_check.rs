//! 「真」「偽」の答えの、後からの確かめ（判定の段が答えた後に、どの段の答えにも掛ける）。
//!
//! ## 反例が、上の行の条件を満たすか
//!
//! 反例を探す段はいくつもあり、条件の行を読めなかった段が、条件に合わない値を反例と言うことがあった
//! （$n\ge2$ の下で $n=1$、$|x|<1$ の下で $x=\frac32$）。反例の文「反例: a = 1、b = 2 のとき」の値を、上の行の大小・等式に入れ、
//! 1 つでも破れていれば、その反例だけでは偽と言えないので「決められません」に替える。
//! 値の書いていない文字のある行・数の式でない行は見ない
//!
//! $\sum_{n\ge0}a^n\ge\frac1{1-a}$ のように、反例の点で左右が等しい $\le$・$\ge$ の文も同じ（途中で切った和との差を、反例と言わない）。
//!
//! ## 決めていない関数を、数と読んでいないか
//!
//! $f(-x)\le f(x)$ の下の $\int_{-a}^af(x)\,dx=0$ を、ふつうの式として読むと $f(x)$ は数 $f$ と $x$ の積になり、「真」になる。
//! 関数の段（答えを `@derived(番号)` で渡す）が答えなかった行で、決めていない $f,g,h,F,G$ を数と読んだ答えなら、真とも偽とも言わない

use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::circle::real;
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use num_complex::Complex64;
use std::cell::RefCell;

/// 読んでいる行より上の行と、書き直した後の文
#[derive(Clone)]
struct Given {
    above: Vec<String>,
    /// この行と、この行の使う名前を決めた上の行
    used: Vec<String>,
    /// この行の文字を選んだ上の行 $n\in\mathbb N$
    chosen: Vec<String>,
    /// 上の行で、実数・整数と決めた文字
    real: Vec<String>,
    /// 上の行で決めた関数・写像の名前
    known: Vec<String>,
    read: String,
}

thread_local! {
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
}

/// 一覧を入れた後に、上の行を覚える（[`crate::generic::install`]）
pub(crate) fn remember(src: &str, row: Option<&String>, read: Option<&String>) {
    let given = row.zip(read).and_then(|(row, read)| {
        let above: Vec<String> = src.lines().map(str::trim).take_while(|l| *l != row.trim()).filter(|l| condition(l) || apart(l)).map(String::from).collect();
        let used = reached(src, row);
        let own = Scan::new(row).map(|s| s.names()).unwrap_or_default();
        let chosen: Vec<String> = src.lines().map(str::trim).take_while(|l| *l != row.trim()).filter(|l| l.split_once('∈').is_some_and(|(n, set)| own.iter().any(|o| o == n.trim()) && !set.contains(['∈', ';', '⇒']))).map(String::from).collect();
        let real: Vec<String> = src.lines().map(str::trim).take_while(|l| *l != row.trim()).filter_map(|l| l.split_once('∈')).filter(|(_, set)| matches!(set.trim(), "ℝ" | "ℚ" | "ℤ" | "ℕ")).flat_map(|(n, _)| n.split(',').map(|n| n.trim().trim_matches(['{', '}']).to_string())).collect();
        let known: Vec<String> = src.lines().map(str::trim).filter(|l| *l != row.trim()).flat_map(decided).collect();
        (!above.is_empty() || !chosen.is_empty() || !real.is_empty() || used.iter().any(|l| l.contains(['f', 'g', 'h', 'F', 'G']))).then(|| Given { above, used, chosen, real, known, read: read.clone() })
    });
    GIVEN.with(|g| *g.borrow_mut() = given);
}

/// $n\in\mathbb N$ の行の下の $\forall n\in\mathbb N\ P(n)$ の n は、上で選んだ n ではない。n を使う行がほかに無ければ、選んだ行を空にした一覧
pub(crate) fn unbound(src: &str, rows: &[String]) -> Option<String> {
    let [row] = rows else { return None };
    let mut rest = row.trim();
    let mut bound: Vec<&str> = Vec::new();
    while let Some(r) = rest.strip_prefix("@forall").filter(|r| r.starts_with('(')) {
        let end = crate::views::set_of_sets::round(r)?;
        bound.push(r[1..end].split('∈').next()?.trim());
        rest = r[end + 1..].trim_start();
    }
    let picks = |l: &str| l.split_once('∈').is_some_and(|(n, set)| bound.contains(&n.trim()) && !set.contains(['∈', ';', '⇒']));
    if bound.is_empty() || !src.lines().any(|l| picks(l.trim())) {
        return None;
    }
    let uses = |l: &str, n: &str| Scan::new(l).is_none_or(|s| s.names().iter().any(|m| m == n));
    let alone = |l: &str| {
        let n = l.split('∈').next().unwrap_or("").trim();
        src.lines().map(str::trim).filter(|m| *m != l && *m != row.trim() && !m.is_empty()).all(|m| !uses(m, n))
    };
    let out: Vec<&str> = src.lines().map(|l| if picks(l.trim()) && alone(l.trim()) { "" } else { l }).collect();
    Some(out.join("\n"))
}

/// 行 `row` と、その行の名前を決めた上の行（たどった先も）
fn reached(src: &str, row: &str) -> Vec<String> {
    let mut left: Vec<&str> = src.lines().map(str::trim).take_while(|l| *l != row.trim()).collect();
    let mut out = vec![row.trim().to_string()];
    let mut k = 0;
    while k < out.len() {
        let names = Scan::new(&out[k]).map(|s| s.names()).unwrap_or_default();
        let (hit, rest): (Vec<&str>, Vec<&str>) = left.into_iter().partition(|l| head(l).is_some_and(|n| names.contains(&n)));
        out.extend(hit.into_iter().map(String::from));
        left = rest;
        k += 1;
    }
    out
}

/// 行 `z=…`・`F(x)=…` が決める名前
fn head(l: &str) -> Option<String> {
    crate::generic::left_name(l).or_else(|| match Scan::new(l)?.tok(0) {
        Some(Tok::Var(n)) if crate::parser::definition_head(l).is_some() => Some(n.clone()),
        _ => None,
    })
}

/// 行 $F(x)=[0,x]$・$g([x])=x^2$・写像の行 `@quotmap(f;…)` が決める名前（$g(-x)=g(x)$ は、g の性質で、決める行ではない）
fn decided(l: &str) -> Vec<String> {
    if let Some((_, rest)) = l.split_once("map(").filter(|(w, _)| w.starts_with('@') && w[1..].chars().all(|c| c.is_ascii_lowercase())) {
        return rest.split(';').next().map(|n| n.trim().trim_matches(['{', '}']).to_string()).into_iter().collect();
    }
    let Some(s) = Scan::new(l) else { return Vec::new() };
    let Some(n) = crate::generic::left_name(l) else { return Vec::new() };
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1).unwrap_or(1) } else { 1 };
    let plain = (2..end).all(|k| !matches!(s.tok(k), Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Caret)));
    let itself = s.uses(&n).any(|k| k > 0);
    if plain && !itself { vec![n] } else { Vec::new() }
}

/// 決めていない関数 $f,g,h,F,G$ の呼び出し $f(x)$・$F(x+y)$（かっこの中に文字がある）。$f(a+b)=fa+fb$ のように、呼び出しでない $f$ もあれば数
fn unknown(l: &str, truth: bool, known: &[String], params: &Params) -> Option<String> {
    if l.contains(['∪', '∩', '⊂', '⊆', '∖', '∅', '⦃']) {
        return None;
    }
    let s = Scan::new(l)?;
    let field = ["@grad", "@div", "@rot", "@lap"].iter().any(|w| l.contains(w));
    let called = |k: usize| matches!(s.tok(s.after_primes(k)), Some(Tok::LParen | Tok::RParen));
    (0..s.len_tokens()).find_map(|k| match s.tok(k) {
        Some(Tok::Var(n)) if matches!(n.as_str(), "f" | "g" | "h" | "F" | "G") && s.tok(k + 1) == Some(&Tok::LParen) && !params.contains_key(n) && !known.contains(n) && !crate::expand::is_defined(n) && s.uses(n).all(called) => {
            let end = s.close(k + 1)?;
            let several = (k + 2..end).any(|j| matches!(s.tok(j), Some(Tok::Comma)));
            ((k + 2..end).any(|j| matches!(s.tok(j), Some(Tok::Var(_)))) && (!several || field)).then(|| n.clone())
        }
        // Δ(fg)・∇f の f は、引数を書かなくても関数（h は、極限のベクトルのことがある）
        Some(Tok::Var(n)) if truth && matches!(n.as_str(), "f" | "g") && field && !params.contains_key(n) && !known.contains(n) && !crate::expand::is_defined(n) => Some(n.clone()),
        _ => None,
    })
}

/// 答えの文 `kind` が、関数 `f` を数の文字と読んだものか（関数の段の答えは「どの関数 f でも」のように言う）
fn as_number(kind: &str, f: &str) -> bool {
    if kind.contains("関数") || kind.contains("写像") || kind.contains('′') || kind.contains("何回でも") || kind.contains(" ‖ ") {
        return false;
    }
    if let Some(rest) = kind.strip_prefix("成り立つ（真）") {
        // 何も言わない真・「どの f、x でも」
        return rest.is_empty() || rest.split("どの ").skip(1).any(|t| t.split(" でも").next().is_some_and(|l| l.split(['、', '・']).any(|n| n.trim() == f)));
    }
    kind.split_once("反例: ").is_some_and(|(_, at)| at.split('、').any(|p| p.split_once(" = ").is_some_and(|(n, v)| n.trim() == f && v.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '−')))))
}

/// 段が答えを入れた行 `@derived(3)`・`@vectorode(1)` か
fn told(read: &str) -> bool {
    read.trim().strip_prefix('@').and_then(|t| t.split_once('(')).is_some_and(|(n, r)| n.chars().all(|c| c.is_ascii_alphabetic()) && r.strip_suffix(')').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())))
}

/// 数の大小・等式だけの行か
fn condition(l: &str) -> bool {
    // 自分で決めた演算 $a⊛b=a-b$ の行は、数の条件でない
    l.contains(['=', '<', '>', '≤', '≥']) && !l.contains("_(") && l.chars().all(|c| c.is_ascii() || matches!(c, '≤' | '≥')) && !l.contains(['@', '⦃', '⟦', '[', ';', '⇒', '⇔', '∨', '¬', '∣', '…', '\'', '⊂', '⊆', '∈', '≠', '∼', '∀'])
}

/// 数の条件 $s-t\in\mathbb Z$・$j\ne k$ の行か
fn apart(l: &str) -> bool {
    let whole = l.split_once('∈').is_some_and(|(_, set)| matches!(set.trim(), "ℤ" | "ℕ"));
    (whole || l.matches('≠').count() == 1) && !l.replacen(['∈', '≠'], "", 1).contains(['=', '<', '>', '≤', '≥', '@', '⦃', '⟦', '[', ';', ',', '⇒', '⇔', '∨', '∧', '¬', '∣', '…', '\'', '⊂', '⊆', '∈', '≠', '∼', '∀'])
}

/// これから読む行の控え（読む間に、ほかの行の読み込みで消えるので、先に取っておく）
pub(crate) struct Kept(Option<Given>);

pub(crate) fn kept(source: &str) -> Kept {
    Kept(GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source)))
}

/// 画面の名前（ω_0・σ）を、文の中の名前に
fn inner(name: &str) -> Option<String> {
    let n = name.trim();
    let (head, rest) = n.split_at(n.find(['_', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9']).unwrap_or(n.len()));
    const GREEK: [&str; 21] = ["alpha", "beta", "gamma", "delta", "varepsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "rho", "sigma", "tau", "phi", "chi", "psi", "omega"];
    let known = GREEK.into_iter().find(|g| crate::expand::screen_name(g) == head);
    let head = known.unwrap_or(head);
    let digits = rest.trim_start_matches('_');
    (!head.is_empty() && head.chars().all(|c| c.is_ascii_alphabetic()) && (head.len() == 1 || known.is_some()) && digits.chars().all(|c| c.is_ascii_digit())).then(|| format!("{head}{digits}"))
}

/// 文の中の反例の値。1 つでも数と読めないものがあれば None
fn values(kind: &str) -> Option<Vec<(String, f64)>> {
    let at = kind.find("反例")?;
    let text = kind[at..].split_once(": ")?.1;
    let end = [" のとき", "（", "。"].iter().filter_map(|w| text.find(w)).min().unwrap_or(text.len());
    let mut out = Vec::new();
    for part in text[..end].split('、') {
        let (n, v) = part.split_once(" = ").or_else(|| part.split_once(" ≈ "))?;
        let v = v.trim().replace('−', "-");
        let v = match v.split_once('/') {
            Some((a, b)) => a.trim_matches(['(', ')']).parse::<f64>().ok()? / b.trim_matches(['(', ')']).parse::<f64>().ok()?,
            None => v.parse::<f64>().ok()?,
        };
        // sin θ = 0.6 のような式の値は、使わない
        if let Some(n) = inner(n) {
            out.push((n, v));
        } else if !n.contains(' ') {
            return None;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// 条件の行が、値 `at` で破れているか（値の無い文字があれば見ない）。値は画面に出す桁に丸めてあるので、その幅は見逃す
fn broken(row: &str, at: &Params) -> bool {
    if apart(row) {
        let value = |t: &str| -> Option<f64> {
            let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            names.iter().all(|n| at.contains_key(n)).then(|| crate::discrete::letters::number(&e, at).map(|v| v.0))?
        };
        return match row.split_once('≠') {
            Some((l, r)) => value(l).zip(value(r)).is_some_and(|(l, r)| l == r),
            None => row.split_once('∈').and_then(|p| value(p.0)).is_some_and(|v| (v - v.round()).abs() > 1e-2),
        };
    }
    let Ok(chains) = crate::parser::parse_system_with(row, &crate::expand::names()) else { return false };
    chains.iter().any(|c| {
        let mut names = Vec::new();
        c.exprs.iter().for_each(|e| e.collect_vars(&mut names));
        if names.is_empty() || !names.iter().all(|n| at.contains_key(n)) {
            return false;
        }
        // $y=x^2$・$x+2y=2$ は、条件でなく図の行（$|z|=1$ は条件）
        if c.rels.contains(&Rel::Eq) && !row.contains("abs(") && names.iter().any(|n| matches!(n.as_str(), "x" | "y")) {
            return false;
        }
        let Some(v) = c.exprs.iter().map(|e| crate::discrete::letters::number(e, at).map(|v| v.0)).collect::<Option<Vec<_>>>() else { return false };
        v.windows(2).zip(&c.rels).any(|(w, r)| {
            let room = 1e-3 * w[0].abs().max(w[1].abs()).max(1.0);
            match r {
                Rel::Lt | Rel::Le => w[0] > w[1] + room || *r == Rel::Lt && w[0] == w[1],
                Rel::Gt | Rel::Ge => w[0] + room < w[1] || *r == Rel::Gt && w[0] == w[1],
                Rel::Eq => (w[0] - w[1]).abs() > room,
            }
        })
    })
}

/// 後ろに書いた条件 $n!<n^n,\ n\ge2$ の $n\ge2$（文字 1 つと数の大小）
fn tail(row: &str) -> Vec<String> {
    let parts = crate::views::set_of_sets::split(row, |c| c == ',');
    if parts.len() < 2 || !condition(parts[0]) {
        return Vec::new();
    }
    let bound = |p: &str| condition(p) && ["<=", ">=", "<", ">", "≤", "≥"].iter().find_map(|w| p.split_once(w)).is_some_and(|(l, r)| Scan::new(l).is_some_and(|s| s.len_tokens() == 1 && s.names().len() == 1) && r.trim().parse::<f64>().is_ok());
    parts[1..].iter().filter(|p| bound(p)).map(|p| p.trim().to_string()).collect()
}

/// 結論が $\le$・$\ge$ の文で、反例の点でも左右が等しく、崩れていないか（途中で切った無限和は、等しい 2 つの値の小さい方になる）
fn stands(row: &str, at: &Params) -> bool {
    let mut claim = row.trim();
    while let Some(rest) = claim.strip_prefix("@forall").filter(|r| r.starts_with('(')) {
        let Some(end) = crate::views::set_of_sets::round(rest) else { return false };
        claim = rest[end + 1..].trim_start();
    }
    let claim = claim.rsplit('⇒').next().unwrap_or(claim).trim();
    if claim.contains(['⇔', '∧', '∨', '¬', '⦃', '⟦', ';']) || claim.contains("@forall") || claim.contains("@exists") {
        return false;
    }
    let Ok(chains) = crate::parser::parse_system_with(claim, &crate::expand::names()) else { return false };
    let [c] = chains.as_slice() else { return false };
    if !claim.contains('∞') || !c.rels.iter().all(|r| matches!(r, Rel::Le | Rel::Ge)) || c.rels.is_empty() {
        return false;
    }
    let Some(v) = c.exprs.iter().map(|e| crate::discrete::letters::number(e, at).map(|v| v.0)).collect::<Option<Vec<_>>>() else { return false };
    v.windows(2).all(|w| (w[0] - w[1]).abs() <= 1e-13 * w[0].abs().max(w[1].abs()).max(1.0))
}

/// 差 `gap` が 0 でない点 `point`（名前は、画面の名前を `shown` で）が条件の行を破っているとき、条件に出る文字を 1〜5 の整数で動かして、
/// 条件を満たし、差が 0 でない点を探す。破っていなければ、元の点のまま
pub(crate) fn within(rows: &[String], point: Vec<(String, Term)>, gap: f64, term: &Term, shown: &dyn Fn(&str) -> String) -> (Vec<(String, Term)>, f64) {
    let named: Option<Vec<String>> = point.iter().map(|(n, _)| inner(&shown(n))).collect();
    let (Some(named), rows) = (named, rows.iter().filter(|r| condition(r)).collect::<Vec<_>>()) else { return (point, gap) };
    let params = |point: &[(String, Term)]| -> Params { named.iter().zip(point).map(|(n, (_, v))| (n.clone(), Complex64::new(real(v).unwrap_or(f64::NAN), 0.0))).collect() };
    let fine = |at: &Params| crate::expand::isolated(|| !rows.iter().any(|r| broken(r, at)));
    if fine(&params(&point)) {
        return (point, gap);
    }
    let moved: Vec<usize> = (0..point.len()).filter(|&k| rows.iter().any(|r| Scan::new(r).is_some_and(|s| s.names().contains(&named[k])))).collect();
    if moved.len() > 4 {
        return (point, gap);
    }
    for k in 0..5usize.pow(moved.len() as u32) {
        let mut at = point.clone();
        moved.iter().enumerate().for_each(|(i, &j)| at[j].1 = Term::int((k / 5usize.pow(i as u32) % 5) as i64 + 1));
        if !fine(&params(&at)) {
            continue;
        }
        let value = at.iter().try_fold(term.clone(), |t, (n, v)| crate::exact::diff::subst_checked(&t, n, v).ok()).and_then(|t| real(&t));
        if let Some(d) = value.filter(|d| d.is_finite() && d.abs() > 1e-9) {
            return (at, d);
        }
    }
    (point, gap)
}

/// $n\in\mathbb N$ の n を、選んだ 1 つの値で確かめた「真」が、ほかの値では偽なら、その答え（$\sum_{k=1}^n\frac1{k(k+1)}=\frac1{n+1}$ は $n=1$ だけ）
fn elsewhere(given: &Given, params: &Params) -> Option<String> {
    let row = given.used[0].as_str();
    // 区間の元は、調べるのに時間がかかることがある
    let whole = |l: &String| l.split_once('∈').is_some_and(|(_, set)| matches!(set.trim(), "ℕ" | "ℤ"));
    if given.chosen.is_empty() || !given.chosen.iter().all(whole) || crate::views::set_of_sets::split(row, |c| matches!(c, ';' | ',')).len() > 1 {
        return None;
    }
    let own = Scan::new(row)?.names();
    let rows: Vec<String> = given.above.iter().filter(|l| Scan::new(l).is_some_and(|s| s.names().iter().any(|n| own.contains(n)))).filter(|l| !given.chosen.contains(l)).map(|l| format!("({l})")).collect();
    let heads: String = given.chosen.iter().map(|l| format!("@forall({l}) ")).collect();
    let mut text = if rows.is_empty() { format!("{heads}({row})") } else { format!("{heads}({}⇒({row}))", rows.join("∧")) };
    // 選んだ元の名前のままだと、∀ の中でも今の値になるので、ほかの文字に替えて読む
    let all = Scan::new(&text)?.names();
    let mut spare = ["m", "l", "j", "q", "p", "u"].into_iter().filter(|n| !all.iter().any(|a| a == n) && !params.contains_key(*n) && !crate::expand::is_defined(n));
    let mut turned: Vec<(String, &str)> = Vec::new();
    for l in &given.chosen {
        let (old, new) = (l.split('∈').next()?.trim().to_string(), spare.next()?);
        text = crate::basis::replaced(&text, &old, new)?;
        turned.push((old, new));
    }
    crate::expand::isolated(|| {
        let plot = crate::equation::compile_with(&text, params, &crate::equation::Space::standard()).ok()?;
        Some(crate::expand::kind_label().unwrap_or_else(|| plot.kind_label())).filter(|k| k.starts_with("成り立たない（偽）。反例: ")).map(|k| turned.iter().fold(k, |k, (old, new)| k.replace(&format!("{new} = "), &format!("{} = ", crate::expand::screen_name(old)))))
    })
}

/// 反例の値が上の行の条件を破っていれば、「偽」を「決められません」に替える
pub(crate) fn settled(read: Result<Plot, String>, kept: Kept, params: &Params) -> Result<Plot, String> {
    let (Some(given), Ok(plot)) = (kept.0, &read) else { return read };
    // 名前を決める行・図のある行は、そのまま
    if crate::expand::def_line_label().is_some() {
        return read;
    }
    let kind = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
    // 「F は決めていないので、どの値でもと読みました」の注も見る
    let read_as = |f: &str| as_number(&kind, f) || crate::expand::noted(&|n| n.contains("どの値でもと読みました") && n.split([' ', '・']).any(|w| w == f));
    // 関数のまま調べた答え（late/letters.rs）
    let whole = crate::expand::noted(&|n| n.contains("どの関数の値でもと読みました"));
    let sure = !whole && ["成り立つ（真）", "成り立たない（偽）"].iter().any(|w| kind.starts_with(w));
    if let Some(f) = (sure && !told(&given.read)).then(|| given.used.iter().find_map(|l| unknown(l, kind.starts_with("成り立つ"), &given.known, params))).flatten().filter(|f| read_as(f)) {
        crate::expand::clear_notes();
        crate::expand::set_kind(format!("真か偽か、この方法では決められません（{f} は、決めていない関数です）"));
        return Ok(Plot::Multi(Vec::new()));
    }
    if kind.starts_with("成り立つ（真）") && crate::expand::noted(&|n| n.contains("選んだ元の今の値で調べました")) {
        if let Some(other) = elsewhere(&given, params) {
            crate::expand::clear_notes();
            crate::expand::set_kind(other);
            crate::expand::add_note("∀ が省かれていると読みました");
            return Ok(Plot::Multi(Vec::new()));
        }
        return read;
    }
    if !["成り立たない（偽）", "一般には成り立たない（偽）", "いつでも成り立つ式ではありません（偽）"].iter().any(|w| kind.starts_with(w)) || !kind.contains("反例") {
        return read;
    }
    // 実数・整数と決めた文字が、虚数の反例
    let imaginary = kind.split_once("反例: ").is_some_and(|(_, at)| at.split(['、', '（', '。']).any(|p| p.split(" のとき").next().and_then(|p| p.split_once(" = ")).is_some_and(|(n, v)| v.ends_with('i') && inner(n).is_some_and(|n| given.real.contains(&n)))));
    if imaginary {
        crate::expand::clear_notes();
        crate::expand::set_kind("真か偽か、この方法では決められません（上の行の条件を満たす反例が見つかりませんでした）".into());
        return Ok(Plot::Multi(Vec::new()));
    }
    let Some(mut case) = values(&kind) else { return read };
    // 述語 `Lip(h,5)` の中で束縛した x は、この一覧の x でない
    case.retain(|(n, _)| given.used.iter().chain(&given.above).any(|l| Scan::new(l).is_some_and(|s| s.names().contains(n))) && !given.used[0].starts_with('{'));
    let mut at = params.clone();
    at.extend(case.iter().map(|(n, v)| (n.clone(), Complex64::new(*v, 0.0))));
    if !crate::expand::isolated(|| given.above.iter().any(|l| broken(l, &at)) || tail(&given.used[0]).iter().any(|l| broken(l, &at)) || stands(&given.used[0], &at)) {
        return read;
    }
    crate::expand::clear_notes();
    crate::expand::set_kind("真か偽か、この方法では決められません（上の行の条件を満たす反例が見つかりませんでした）".into());
    Ok(Plot::Multi(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_function_read_as_a_number() {
        assert!(as_number("成り立つ（真）", "f"));
        assert!(as_number("成り立つ（真）。上の行を満たし、両辺が決まるどの f、x でも（両辺を計算した式が同じ）", "f"));
        assert!(as_number("成り立たない（偽）。上の行を満たす反例: a = 1、f = −1、x = 0", "f"));
        assert!(!as_number("成り立つ（真）。どの関数 f でも、右辺を x で微分すると、被積分関数と同じ", "f"));
        assert!(!as_number("成り立たない（偽） ‖ 反例: 始域と終域が {1, 2}、f(1) = 1", "f"));
        assert!(!as_number("成り立たない（偽）。反例: f = 1、f′ = 2 となる点で、左辺 2・右辺 4", "f"));
        assert_eq!((decided("F(x)=[0,x]"), decided("g(-x)=g(x)"), decided("f(0)=1")), (vec!["F".to_string()], Vec::new(), Vec::new()));
        assert_eq!(decided("@quotmap(f;ℤ/6ℤ;ℤ/6ℤ;x;2x)"), ["f"]);
        let p = Params::new();
        assert_eq!(unknown("f(-x)<=f(x)", false, &[], &p).as_deref(), Some("f"));
        assert_eq!((unknown("f(a+b)=fa+fb", true, &[], &p), unknown("f(A)⊂B", true, &[], &p), unknown("f(2)=3", true, &[], &p)), (None, None, None));
    }

    #[test]
    fn the_written_values() {
        let of = |t: &str| values(t).unwrap();
        assert_eq!(of("成り立たない（偽）。反例: n = 1 のとき、左辺 1・右辺 0"), [("n".to_string(), 1.0)]);
        assert_eq!(of("成り立たない（偽）。反例: ω_0 = −1/2、a = 3（上の行）"), [("omega0".to_string(), -0.5), ("a".to_string(), 3.0)]);
        assert_eq!(of("成り立たない（偽）。上の行を条件にすると、反例があります: cos β = 0.8、a = 1"), [("a".to_string(), 1.0)]);
        assert_eq!(values("成り立たない（偽）。反例: A = [[0, 1], [0, 0]]"), None);
    }

    #[test]
    fn a_case_outside_the_condition() {
        let at = |v: f64| Params::from([("n".to_string(), Complex64::new(v, 0.0))]);
        assert!(broken("n>=2", &at(1.0)) && !broken("n>=2", &at(2.0)) && broken("n>2", &at(2.0)));
        assert!(broken("n/2∈ℤ", &at(1.0)) && !broken("n/2∈ℤ", &at(4.0)) && broken("n≠1", &at(1.0)) && !broken("n≠1", &at(2.0)));
        assert_eq!((tail("n!<n^(n),n>=2"), tail("a<b,c<d")), (vec!["n>=2".to_string()], Vec::new()));
        assert!(broken("n^(2)=4", &at(3.0)) && !broken("n^(2)=4", &at(-2.0)) && !broken("n+k=4", &at(3.0)));
    }
}
