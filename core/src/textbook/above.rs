//! 上の行を条件にした主張: $\vec a\cdot\vec b=0$ の下の $\lvert\vec a+\vec b\rvert^2=\lvert\vec a\rvert^2+\lvert\vec b\rvert^2$、
//! $a\equiv2\pmod3$ の下の $a^2\equiv1\pmod3$、$a>0,\ b>0,\ ab=4$ の下の $a+b\ge4$。
//!
//! 値を決めていない文字でつながる上の行を「かつ」で結び、「上の行 ⇒ この行」の文にして、いつもの判定に渡す。
//! - ベクトル・整数・実数の文字は、省いた ∀ の読み（`judge/unsaid.rs`）のまま
//! - 行列の文字の行は、先に [`super::matrix_rules`] が読む
//! - 四則だけの等式・三角関数は、先に [`super::given_equations`]・[`super::angle_equations`] が読む
//!
//! 片側が数だけの等式 $a\equiv2\pmod3$ と、名前を決める形の $r=\theta$・$c=a+b$ は、次の行の条件や定義のつもりかもしれないので、反例があるだけでは偽と言わない（[`super::roles`]）。$a>0$ のような 1 文字の範囲は読まない

use super::given_equations::applied;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

const GREEK: [&str; 13] = ["alpha", "beta", "gamma", "delta", "lambda", "theta", "phi", "mu", "nu", "rho", "sigma", "tau", "omega"];

fn vector(n: &str) -> bool {
    n.len() == 5 && n.starts_with("vec_") && n.ends_with(|c: char| c.is_ascii_lowercase())
}

fn number(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "z" | "w" | "e" | "i") || GREEK.contains(&n)
}

fn matrix(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())
}

/// 直交 $\vec a\perp\vec b$ は内積 0。底が同じ数の $\log_2a=\log_2b$ は $\ln a=\ln b$
fn upright(row: &str) -> String {
    if let Some((l, r)) = row.split_once('=') {
        let side = |t: &str| t.trim().strip_prefix("@logbase(").and_then(|r| r.split_once(')')).and_then(|(b, x)| Some((b.trim().parse::<f64>().ok().filter(|b| *b > 1.0)?, x.trim().to_string()))).filter(|(_, x)| !x.contains(['@', '+', '-', '=']));
        if let (Some((a, x)), Some((b, y))) = (side(l), side(r)) {
            if a == b {
                return format!(" ln ({x})= ln ({y})");
            }
        }
    }
    match row.split_once('⟂') {
        Some((l, r)) if row.contains("vec_") && !r.contains('⟂') => format!("({})*({})=0", l.trim(), r.trim()),
        _ => row.to_string(),
    }
}

/// 読んでよい主張の行なら、その決めていない文字
fn claim(row: &str, sheet: &Sheet) -> Option<Vec<String>> {
    // 番号の付いた $\vec e_1,\vec e_2$ を、同じ $\vec e$ と読まない（vector_rules.rs が読む）
    if row.contains("}_") && row.contains("{vec_") {
        return None;
    }
    let plain = ["@norm(", "@tr ", "@tr(", "@det ", "@det(", "@rank "].iter().fold(row.to_string(), |t, w| t.replace(w, "("));
    // 番号の付いた A_(n)・J_(u) と u_(xx)・∂ は、ほかの道で読む
    if plain.contains("_(") || plain.contains('∂') {
        return None;
    }
    let words = ["gcd", "lcm", "mod("].iter().any(|w| plain.contains(w));
    if plain.contains(['@', '⦃', '⟦', '[', ';', '∈', '∉', '…', '\'', 'ʹ', '⇒', '⇔', '∨', '¬', '∪', '∩', '∅', '⊂', '⊆']) || !words && (plain.contains(',') || applied(&plain)) {
        return None;
    }
    // 自分で決めた演算 a⊛b などの記号のある行は読まない
    if plain.chars().any(|c| !(c.is_ascii_alphanumeric() || " {}_()^+-*/.=<>≤≥≠∣⟂×·,".contains(c))) {
        return None;
    }
    let s = Scan::new(&plain)?;
    // dρ=3t²dt・dρ/dλ の d は、数の文字でなく微分
    if (0..s.len_tokens()).any(|k| matches!((s.tok(k), s.tok(k + 1)), (Some(Tok::Var(d)), Some(Tok::Var(_))) if d == "d")) {
        return None;
    }
    let signs = s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('∣')));
    if !signs && !plain.contains('≠') && !plain.contains("mod(") {
        return None;
    }
    let turned = plain.contains("^(T)");
    let mut free: Vec<String> = s.names().into_iter().filter(|n| !(turned && n == "T") && !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !super::letter_rows::has_row(n)).collect();
    free.sort();
    free.dedup();
    free.iter().all(|n| vector(n) || number(n) || matrix(n)).then_some(free)
}

/// $a>0$・$a\ne1$・$a=2$ のような、1 文字と数だけの行か
fn range(row: &str) -> bool {
    let Some(s) = Scan::new(row) else { return false };
    let sides = crate::views::set_of_sets::split(row, |c| "=≠<>≤≥".contains(c));
    s.names().len() == 1 && {
        let one = |t: &str, letters: usize| Scan::new(t.trim_start_matches('=')).is_some_and(|s| s.names().len() == letters && (letters == 0 || s.len_tokens() == 1));
        sides.iter().any(|t| one(t, 1)) && sides.iter().any(|t| one(t, 0))
    } && !row.contains("mod(")
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 合同式の a′・b′ は、どの行でも同じ、別の文字に
    let mut all: Vec<String> = std::iter::once(line.trim().to_string()).chain(sheet.lines.iter().map(|l| l.trim().to_string())).collect();
    let primes = if line.contains('\'') { super::omitted_all::unprimed(&mut all, sheet.params) } else { Vec::new() };
    let row = all.remove(0);
    let out = told(&upright(&row), &row, &all, sheet, notes);
    if out.is_some() && !primes.is_empty() {
        notes.push(super::omitted_all::primes_note(&primes));
    }
    // α+β=π/4 の下の (1+tan α)(1+tan β)=1 は、angle_equations.rs が条件を使って決める
    Ok(crate::derivatives::elsewhere::settled(out, &[super::angle_equations::read], line, sheet, notes))
}

fn told(t: &str, row: &str, lines: &[String], sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let own = claim(t, sheet).filter(|own| !own.is_empty())?;
    if range(t) {
        return None;
    }
    if super::foreign::foreign(t, &own, sheet) {
        return None;
    }
    // 初めて出る文字を決める行 r=θ
    let fresh = crate::generic::left_name(t).filter(|n| !sheet.lines.iter().any(|l| l.trim() != row && crate::generic::uses(l, n)));
    if fresh.is_some() {
        return None;
    }
    let end = lines.iter().position(|l| l.trim() == row).or_else(|| crate::complex_given::part_of(lines, row)).unwrap_or(lines.len());
    // 宣言のある文字は、宣言の道で読む。$R=FU^{-1}$ と決めた文字の行も（画面の premiseRows.ts の settled と同じ）
    let declared = |n: &str| sheet.lines.iter().any(|l| l.split_once('∈').is_some_and(|(h, _)| !h.contains('@') && h.split(',').any(|m| crate::views::unwritten(m.trim()) == n)) || l.trim() != row && defines(l, n) || arrow(l).is_some_and(|m| m == n));
    if own.iter().any(|n| declared(n)) {
        return None;
    }
    let rows: Vec<(String, Vec<String>)> = lines[..end].iter().map(|l| l.trim()).filter(|l| *l != row).filter_map(|l| {
        let l = upright(l);
        let free = claim(&l, sheet).filter(|free| !free.iter().any(|n| declared(n)))?;
        Some((l, free))
    }).collect();
    // 虚数単位のある行（四元数 p=1+2i+3j の j・k は単位）と、計量 ds²=… の行のある一覧は、そちらの道で読む
    let unit = |l: &str| Scan::new(l).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(crate::parser::Constant::I))));
    // 実部・共役のある文は複素数
    let plane = |l: &str| ["conj(", "Re ", "Re(", "Im ", "Im("].iter().any(|w| l.contains(w));
    if unit(t) || plane(t) || rows.iter().any(|(l, _)| unit(l) || plane(l) || l.starts_with("ds^(")) {
        return None;
    }
    let mut letters = own.clone();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].1.iter().any(|n| letters.contains(n))) {
        used[k] = true;
        letters.extend(rows[k].1.iter().cloned());
    }
    letters.sort();
    letters.dedup();
    // ω³=1・ω̄=ω² は複素数の文（complex_given.rs）。実数の条件と読むと、満たす値が無くて何でも真になる
    let plane = |l: &str| {
        let imaginary = Scan::new(l).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(crate::parser::Constant::I))));
        imaginary || ["conj(", "Re ", "Re(", "Im ", "Im("].iter().any(|w| l.contains(w))
    };
    if letters.iter().any(|n| n == "omega") && rows.iter().zip(&used).any(|(r, u)| *u && r.0.contains('=')) || plane(t) || rows.iter().zip(&used).any(|(r, u)| *u && plane(&r.0)) {
        return None;
    }
    let given: Vec<&str> = rows.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r.0.as_str()).collect();
    if given.is_empty() || given.len() > 6 || letters.len() > 6 || given.iter().all(|g| range(g)) {
        return None;
    }
    // $1+\omega\ne\omega+1$・$\omega\cdot2=\omega+\omega$ の ω は順序数
    if letters == ["omega"] {
        return None;
    }
    // $a\cos\theta=b,\ a\sin\theta=c$ のような三角比の等式は、angle_equations.rs・vector_rules.rs が読む
    if given.iter().any(|g| g.contains('=') && !g.contains(['<', '>', '≠', '≤', '≥']) && ["sin", "cos", "tan"].iter().any(|w| g.contains(w))) {
        return None;
    }
    // 内積・大きさの等式の条件は、inner_products.rs・vector_rules.rs が文字のまま計算する
    if letters.iter().any(|n| vector(n)) && crate::derivatives::elsewhere::decides(&[super::inner_products::read, super::vector_rules::read], row, sheet) {
        return None;
    }
    let count = if given.len() == 1 { "上の行を条件にしました".to_string() } else { format!("上の {} 行を条件にしました", given.len()) };
    let both = format!("{}⇒{t}", given.join("∧"));

    // 大文字の入った文は matrix_rules.rs・vector_rules.rs
    if letters.iter().any(|n| matrix(n)) {
        return None;
    }

    // ベクトルと数
    let both = both.replace("@norm(", "abs(");
    let judged = |text: &str| -> Option<(bool, String, String)> {
        crate::judge::unsaid::read(text, sheet.params).into_iter().find_map(|full| {
            let kind = crate::expand::isolated(|| {
                crate::judge::statement_row(&full.text, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()))
            })?;
            let truth = kind.starts_with("成り立つ（真）");
            (truth || kind.starts_with("成り立たない（偽）")).then_some((truth, kind, full.note))
        })
    };
    // 片側が数だけの等式・合同式と、名前を決める形の行 r=θ・c=a+b は、真のときだけ
    let open = constant(t) || names_a_letter(t);
    // 実数・整数では満たす値の無い条件からは、何でも出てしまう
    let found = judged(&both);
    // 主張の文字も残して聞く: $10^a=2$ の a は実数だが、主張 $10^{a+n}=5$ と並べると整数と読まれ、満たす値が無くなる
    let nothing = |claim: &str| judged(&format!("{}⇒{claim}", given.join("∧")).replace("@norm(", "abs(")).is_some_and(|f| f.0);
    if found.as_ref().is_some_and(|f| f.0) && (nothing("0=1") || nothing(&format!("({t})∧0=1"))) {
        return None;
    }
    // $b^2=ac$ の下の $\frac ba=\frac cb$ の a=b=0 のように、主張に値の無い所は反例でない
    if found.as_ref().is_some_and(|f| !f.0 && valueless(t, &f.1, sheet)) {
        return None;
    }
    // 名前を決める行・片側が数だけの行は、上の行だけから出るか・決して成り立たないか（roles.rs）
    if let Some((false, kind, _)) = found.as_ref().filter(|_| open) {
        return super::roles::role(t, (&given.join("∧"), given.len()), &letters, kind, names_a_letter(t) || given.iter().any(|g| g.contains(['<', '>', '≤', '≥'])), &|text| judged(&text.replace("@norm(", "abs(")).map(|f| (f.0, f.1)));
    }
    match found {
        Some((truth, kind, note)) if truth || !open => {
            notes.push(format!("{count}。{note}"));
            Some(answer(Answer { kind, latex: String::new() }))
        }
        Some(_) => None,
        // 条件を見ない「偽」を出さない
        None => judged(&t.replace("@norm(", "abs(")).filter(|(truth, ..)| !truth && !open).map(|_| {
            notes.push(count);
            answer(Answer { kind: "真か偽か、この方法では決められません".into(), latex: String::new() })
        }),
    }
}

/// 名前を決める行 $a=b$ の、真でない答えだけ
pub(super) fn undecided(t: &str, sheet: &Sheet) -> Option<String> {
    if !names_a_letter(t) {
        return None;
    }
    let lines: Vec<String> = sheet.lines.iter().map(|l| l.trim().to_string()).collect();
    told(t, t, &lines, sheet, &mut Vec::new()).filter(|out| crate::derivatives::answered(out).is_some_and(|a| !a.kind.contains("（真）")))
}

/// 答えの文の反例 `a = 0、b = 1` を入れると、主張 `t` のどれかの辺に値が無いか
fn valueless(t: &str, kind: &str, sheet: &Sheet) -> bool {
    let Some((_, at)) = kind.split_once("反例: ") else { return false };
    let mut params = sheet.params.clone();
    for part in at.split('、') {
        let Some((n, v)) = part.split_once(" = ") else { return false };
        let Ok(v) = v.trim().replace('−', "-").parse::<f64>() else { return false };
        params.insert(crate::views::unwritten(n.trim()), num_complex::Complex64::new(v, 0.0));
    }
    let sides = crate::views::set_of_sets::split(t, |c| "=<>≤≥≠".contains(c));
    sides.iter().map(|s| s.trim_start_matches('=').trim()).filter(|s| s.contains('/')).any(|s| crate::parser::parse(s).is_ok_and(|e| crate::discrete::letters::number(&e, &params).is_none()))
}

/// 写像の行 $D:V\to V,\ p\mapsto p'$（`@arrow D=…`）・$T:V\to W$ の名前。下の $D^3=O$ の D は「どの正方行列でも」でなく、この写像
fn arrow(row: &str) -> Option<String> {
    let row = row.trim();
    let head = row.strip_prefix("@arrow ").and_then(|r| r.split_once('=')).or_else(|| row.split_once(':').filter(|(_, r)| r.contains('→')))?;
    Some(crate::views::unwritten(head.0.trim()))
}

/// 行が名前 `n` を決めるか（`n=…`、右辺に n の無いもの）
fn defines(row: &str, n: &str) -> bool {
    names_a_letter(row) && Scan::new(row).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if v == n))
}

/// 左辺が 1 文字で、右辺にその文字の無い等式か
fn names_a_letter(row: &str) -> bool {
    let Some(s) = Scan::new(row) else { return false };
    let (Some(Tok::Var(v)), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1)) else { return false };
    !(2..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(o)) if o == v))
}

/// 片側が数だけの等式・合同式か
fn constant(row: &str) -> bool {
    if let Some(inner) = row.trim().strip_prefix("mod((").and_then(|r| r.split_once(")-(")) {
        let right = inner.1.split_once("),").map_or("", |r| r.0);
        return [inner.0, right].iter().any(|s| Scan::new(s).is_some_and(|s| s.names().is_empty()));
    }
    let Some(s) = Scan::new(row) else { return true };
    let Some(at) = s.find_outside(|t| matches!(t, Tok::Rel(Rel::Eq))) else { return false };
    let sides = [s.chars(0, s.start(at)), s.chars(s.end(at), s.len())];
    sides.iter().any(|t| Scan::new(t).is_some_and(|s| s.names().is_empty()))
}
