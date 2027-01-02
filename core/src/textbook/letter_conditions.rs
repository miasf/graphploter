//! 文字の範囲だけの行 $a>0$・$n\in\mathbb N$・$m\ne n$・$0<\theta<\pi$・$|r|<1$ を、下の行の条件にする。
//!
//! 1. [`read`]: 積分・和・極限・関数のある主張を「∀ 文字, 条件 ⇒ 主張」の文にして、いつもの判定に渡す（四則だけの主張は [`super::above`]）。
//!    決められなければ何もしない（今までの道へ）
//! 2. [`allows`]: 今までの道（[`crate::discrete::letters`] など）が数を入れて反例を探すとき、条件に合わない値を反例にしない。
//!    $n\in\mathbb N$ の下の $\int_0^{2\pi}\sin^2nx\,dx=\pi$ に、$n=0$ を例外と言わない
//!
//! 条件は、行より上の行だけ。等式の行は条件にしない（定義・方程式の行と区別できない。四則の等式は [`super::given_equations`]）

use std::cell::RefCell;

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::eval::Params;
use crate::generic::{body::written, Scan};
use crate::parser::{Expr, Rel, Tok};

const GREEK: [&str; 15] = ["alpha", "beta", "gamma", "delta", "epsilon", "lambda", "theta", "phi", "mu", "nu", "rho", "sigma", "tau", "omega", "kappa"];

/// 1 つの条件
#[derive(Clone, Debug)]
enum What {
    /// 大小の鎖 $0<a<b$
    Order(Vec<Expr>, Vec<Rel>),
    /// $a\ne b$
    Apart(Expr, Expr),
    /// 1 文字の、数の集合
    In(char),
}

#[derive(Clone, Debug)]
struct Condition {
    what: What,
    text: String,
    names: Vec<String>,
}

thread_local! {
    static GIVEN: RefCell<Vec<Condition>> = const { RefCell::new(Vec::new()) };
    /// 等式の行 $\omega^3=1$ に出る文字。この段は等式を条件にしないので、この文字に数を入れた反例は言わない
    static EQUAL: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic()) && !matches!(n, "e" | "i") || GREEK.contains(&n)
}

fn names(list: &[&Expr]) -> Vec<String> {
    let mut out = Vec::new();
    list.iter().for_each(|e| e.collect_vars(&mut out));
    out.sort();
    out.dedup();
    out
}

/// 行が文字の範囲だけなら、その条件
fn conditions(line: &str) -> Option<Vec<Condition>> {
    let line = line.trim();
    if line.contains(['@', '⦃', '⟦', '[', ';', '⇒', '⇔', '∧', '∨', '¬', '∣', '…', '\'', '⊂', '⊆']) || !line.contains(['<', '>', '≤', '≥', '≠', '∈']) {
        return None;
    }
    // Re s>1 は複素数の条件で、そちらの道（high_rows）が読む
    if ["Re ", "Re(", "Im ", "Im(", "conj", "arg"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let expr = |t: &str| crate::parser::parse(t.trim()).ok();
    let mut out: Vec<Condition> = Vec::new();
    // 関係の付いていない名前 m, n∈ℕ・a, b>0
    let mut waiting: Vec<&str> = Vec::new();
    for part in crate::views::set_of_sets::split(line, |c| c == ',') {
        let part = part.trim();
        if !part.contains(['<', '>', '≤', '≥', '≠', '∈', '=']) {
            waiting.push(part);
            continue;
        }
        if let Some((head, set)) = part.split_once('∈') {
            let set = match set.trim() {
                "ℕ" => 'ℕ',
                "ℕ₀" | "ℕ_0" | "ℕ_(0)" => '₀',
                "ℤ" => 'ℤ',
                "ℚ" => 'ℚ',
                "ℝ" => 'ℝ',
                _ => return None,
            };
            for n in waiting.drain(..).chain([head]) {
                let Expr::Var(v) = expr(n)? else { return None };
                out.push(Condition { what: What::In(set), text: String::new(), names: vec![v] });
            }
            continue;
        }
        let heads: Vec<&str> = waiting.drain(..).collect();
        if let Some((a, b)) = part.split_once('≠') {
            if !heads.is_empty() || b.contains(['≠', '<', '>', '=']) || a.contains(['<', '>', '=']) {
                return None;
            }
            let (a, b) = (expr(a)?, expr(b)?);
            out.push(Condition { names: names(&[&a, &b]), what: What::Apart(a, b), text: format!("({part})") });
            continue;
        }
        // a, b, c>0 は、先頭の式だけを入れ替えた鎖
        let chains = crate::parser::parse_system_with(part, &[]).ok()?;
        let [chain] = chains.as_slice() else { return None };
        if chain.rels.is_empty() || chain.rels.contains(&Rel::Eq) {
            return None;
        }
        let tail = part.find(['<', '>', '≤', '≥']).map(|k| &part[k..])?;
        for h in heads {
            let mut exprs = chain.exprs.clone();
            exprs[0] = expr(h)?;
            out.push(Condition { names: names(&exprs.iter().collect::<Vec<_>>()), what: What::Order(exprs, chain.rels.clone()), text: format!("({h}{tail})") });
        }
        out.push(Condition { names: names(&chain.exprs.iter().collect::<Vec<_>>()), what: What::Order(chain.exprs.clone(), chain.rels.clone()), text: format!("({part})") });
    }
    (waiting.is_empty() && !out.is_empty() && out.iter().all(|c| !c.names.is_empty() && c.names.iter().all(|n| letter(n)))).then_some(out)
}

/// 終わりの無い、1 ずつ増える整数の並びの行 $n=1,2,3,\dots$（`n=[1,2,3,…]`）の、文字と初めの数
fn endless(l: &str) -> Option<(String, i64)> {
    let t: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    let (n, list) = t.split_once("=[")?;
    let first: Vec<i64> = list.strip_suffix(",…]")?.split(',').map(|v| v.parse().ok()).collect::<Option<_>>()?;
    (letter(n) && first.len() > 1 && first.windows(2).all(|w| w[0].checked_add(1) == Some(w[1]))).then(|| (n.to_string(), first[0]))
}

/// 終わりの無い並びの行 $n=1,2,3,\dots$ は、その文字を使う行の条件 $n\in\mathbb N$（並びとしては、ほかの式の中で使えない）。変わった一覧
pub(crate) fn counted(src: &str, rows: &[String]) -> Option<String> {
    if !src.contains("…]") {
        return None;
    }
    let own = rows.first()?.trim();
    let used = |n: &str| Scan::new(own).is_some_and(|s| s.names().iter().any(|m| m == n));
    let read = |l: &str| {
        let (n, from) = endless(l).filter(|(n, _)| l.trim() != own && used(n))?;
        Some(if from == 1 { format!("{n}∈ℕ") } else { format!("{n}∈ℤ, {n}>={from}") })
    };
    let mut changed = false;
    let lines: Vec<String> = src.lines().map(|l| read(l).inspect(|_| changed = true).unwrap_or_else(|| l.to_string())).collect();
    changed.then(|| lines.join("\n"))
}

/// 読む行 `own` より上の、文字の範囲の行を覚える
pub(crate) fn note(src: &str, own: &str) {
    let own = own.trim();
    let found = src.lines().map(str::trim).take_while(|l| *l != own).filter_map(conditions).flatten().collect();
    GIVEN.with(|g| *g.borrow_mut() = found);
    let tied = src.lines().map(str::trim).take_while(|l| *l != own).filter(|l| equal(l) && crate::generic::left_name(l).is_none() && crate::parser::definition_head(l).is_none() && !l.contains(['⇒', '⇔', '⦃', '⟦'])).filter_map(Scan::new).flat_map(|s| s.names()).collect();
    EQUAL.with(|g| *g.borrow_mut() = tied);
}

/// 等号のある行か（`<=`・`>=` は等号に数えない）
fn equal(l: &str) -> bool {
    l.char_indices().any(|(k, c)| c == '=' && !l[..k].ends_with(['<', '>']))
}

/// 等式の行に出る文字があるか
fn tied(free: &[String]) -> bool {
    EQUAL.with(|g| g.borrow().iter().any(|n| free.contains(n)))
}

fn holds(c: &Condition, at: &Params) -> Option<bool> {
    let value = |e: &Expr| crate::discrete::letters::number(e, at).map(|v| v.0);
    Some(match &c.what {
        What::In(set) => {
            let v = at.get(&c.names[0])?;
            let whole = v.im == 0.0 && v.re.fract() == 0.0;
            match set {
                'ℕ' => whole && v.re >= 1.0,
                '₀' => whole && v.re >= 0.0,
                'ℤ' => whole,
                // 実数の宣言 w∈ℝ は、複素数を入れて比べる道（discrete/complex_points.rs）が自分で見る
                _ => return None,
            }
        }
        What::Apart(a, b) => (value(a)? - value(b)?).abs() > 1e-12,
        What::Order(exprs, rels) => {
            let v = exprs.iter().map(value).collect::<Option<Vec<_>>>()?;
            v.windows(2).zip(rels).all(|(w, r)| match r {
                Rel::Lt => w[0] < w[1],
                Rel::Le => w[0] <= w[1],
                Rel::Gt => w[0] > w[1],
                Rel::Ge => w[0] >= w[1],
                Rel::Eq => false,
            })
        }
    })
}

/// 文字の値 `at` が、上の行の条件に合うか（値の無い文字のある条件は見ない）
pub(crate) fn allows(at: &Params) -> bool {
    GIVEN.with(|g| g.borrow().clone()).iter().all(|c| !c.names.iter().all(|n| at.contains_key(n)) || holds(c, at) != Some(false))
}

/// これらの文字に、上の行の条件があるか
pub(crate) fn about(free: &[String]) -> bool {
    !tied(free) && GIVEN.with(|g| g.borrow().iter().any(|c| c.names.iter().any(|n| free.contains(n))))
}

/// 上の行で整数と決めた文字か
pub(crate) fn whole(name: &str) -> bool {
    GIVEN.with(|g| g.borrow().iter().any(|c| matches!(c.what, What::In('ℕ' | '₀' | 'ℤ')) && c.names[0] == name))
}

/// 条件に合う文字の値を、`most` 組まで。文字 `fixed` の値は動かさない
pub(crate) fn points(free: &[String], integers: &[String], fixed: &[(&String, f64)], params: &Params, most: usize) -> Vec<Vec<(String, f64)>> {
    const REAL: [f64; 14] = [0.7, 1.3, 2.1, 0.4, 3.2, 1.9, 0.15, 0.55, -0.6, -1.7, -2.3, 5.5, 0.85, -0.35];
    const WHOLE: [f64; 11] = [2.0, 1.0, 3.0, 5.0, 4.0, 7.0, 0.0, 6.0, -1.0, -2.0, 9.0];
    let mut out: Vec<Vec<(String, f64)>> = Vec::new();
    for k in 0..2000_usize {
        let at: Vec<(String, f64)> = free.iter().enumerate().map(|(j, n)| {
            let fixed = fixed.iter().find(|f| f.0 == n).map(|f| f.1);
            // 文字ごとに違う歩幅で回すので、どの値の組もいつかは出る
            let step = |len: usize| (k / len.pow(j.min(2) as u32) + k * j + j) % len;
            (n.clone(), fixed.unwrap_or_else(|| if integers.contains(n) || whole(n) { WHOLE[step(WHOLE.len())] } else { REAL[step(REAL.len())] }))
        }).collect();
        if out.contains(&at) {
            continue;
        }
        let mut p = params.clone();
        p.extend(at.iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(*v, 0.0))));
        if allows(&p) {
            out.push(at);
            if out.len() >= most {
                break;
            }
        }
    }
    out
}

/// 条件のある文字を使った答えの終わりに足す文
pub(crate) const SAID: &str = "（上の行を条件にしました）";

/// 1 文字の範囲の条件なら、区間の両端（文と、端を含むか）
type End = Option<(String, bool)>;
fn bounds(c: &Condition) -> Option<(End, End)> {
    let What::Order(exprs, rels) = &c.what else { return None };
    let inner = c.text.strip_prefix('(')?.strip_suffix(')')?;
    let sides: Vec<&str> = crate::views::set_of_sets::split(inner, |c| "<>≤≥=".contains(c)).into_iter().map(|s| s.trim_start_matches('=').trim()).filter(|s| !s.is_empty()).collect();
    if sides.len() != exprs.len() || exprs.len() > 3 {
        return None;
    }
    let constant = |e: &Expr| names(&[e]).is_empty();
    let at = exprs.iter().position(|e| !constant(e))?;
    if exprs.iter().filter(|e| !constant(e)).count() != 1 {
        return None;
    }
    let (mut lo, mut hi): (End, End) = (None, None);
    for (k, r) in rels.iter().enumerate() {
        let up = matches!(r, Rel::Lt | Rel::Le);
        let closed = matches!(r, Rel::Le | Rel::Ge);
        // 文字の左の数は、< なら下の端
        let (other, below) = if k < at { (k, up) } else { (k + 1, !up) };
        let end = Some((sides[other].to_string(), closed));
        if k + 1 < at || k > at {
            return None;
        }
        if below { lo = end } else { hi = end }
    }
    match &exprs[at] {
        Expr::Var(_) => Some((lo, hi)),
        // |a| < c
        Expr::Call(crate::functions::Func::Abs, args) if matches!(args.as_slice(), [Expr::Var(_)]) && lo.is_none() => {
            let (c, closed) = hi?;
            Some((Some((format!("-({c})"), closed)), Some((c, closed))))
        }
        _ => None,
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some((n, from)) = endless(line) {
        let kind = format!("{} は {from} 以上の整数（{from}, {}, {}, …）。下の公式の条件に使います", crate::expand::screen_name(&n), from.saturating_add(1), from.saturating_add(2));
        return Ok(Some(answer(Answer { kind, latex: String::new() })));
    }
    Ok(told(line.trim(), sheet, notes))
}

/// 条件に合う文字の値を入れて、両辺を比べた答え
fn tried(sides: &[Expr], letters: &[String], params: &Params) -> Option<(bool, String)> {
    let integers: Vec<String> = letters.iter().filter(|n| matches!(n.as_str(), "j" | "k" | "l" | "m" | "n")).cloned().collect();
    let mut good = 0;
    for at in points(letters, &integers, &[], params, 12) {
        let mut own = params.clone();
        own.extend(at.iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(*v, 0.0))));
        let Some(values) = sides.iter().map(|e| crate::discrete::letters::number(e, &own)).collect::<Option<Vec<_>>>() else { continue };
        for w in values.windows(2) {
            let room = if w[0].1 || w[1].1 { 1e-4 } else { 1e-7 };
            if (w[0].0 - w[1].0).abs() > room * w[0].0.abs().max(w[1].0.abs()).max(1.0) {
                let shown = crate::discrete::shown;
                let when = at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(*v))).collect::<Vec<_>>().join("、");
                return Some((false, format!("成り立たない（偽）。反例: {when} のとき、左辺 {}・右辺 {}", shown(w[0].0), shown(w[1].0))));
            }
        }
        good += 1;
    }
    (good > 2).then(|| (true, format!("調べた {good} 組の値では成り立つ（すべてで成り立つかは決められません）")))
}

/// 四則だけでは読めない主張か（四則だけの主張は above.rs）
fn deep(s: &Scan) -> bool {
    (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Func(_))))
}

/// 上の行で決めた名前 $Q=a^2+1$ を、式に置き替えた文。この段は定義を入れる前に読むので、名前のままだと、$a$ によらない数になる。
/// 置き替えられない形の行で決めた名前があれば None
fn opened(t: &str, sheet: &Sheet) -> Option<String> {
    let mut text = t.to_string();
    for _ in 0..6 {
        let used = Scan::new(&text)?.names();
        let Some((name, line)) = sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t).find_map(|l| crate::generic::left_name(l).filter(|n| used.contains(n)).map(|n| (n, l))) else { return Some(text) };
        if sheet.params.contains_key(&name) {
            return Some(text);
        }
        let body = line.split_once('=').filter(|(h, r)| Scan::new(h).is_some_and(|s| s.len_tokens() == 1) && !r.contains(['=', '<', '>', '≤', '≥', ';', ',', '⟦', '⦃', '[', '…', '\''])).map(|(_, r)| r.trim())?;
        if Scan::new(body)?.names().contains(&name) {
            return None;
        }
        text = crate::complex_given::gamma::renamed(&text, &name, &format!("({body})"))?;
    }
    None
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let given = GIVEN.with(|g| g.borrow().clone());
    // c(k)=… は、c を決める行
    if crate::parser::definition_head(t).is_some() {
        return None;
    }
    // Γ・ζ の公式は、上の行が無くても（ほかの道は、真と示せないと「変数 s は使えません」の誤りになる）
    let special = ["gamma", "zeta", "beta"].iter().any(|w| t.contains(w)) && !t.contains('@');
    if given.is_empty() && !special || t.contains(['⇒', '⇔', '⦃', '⟦', '∈', '∉', ';', '∧', '∨', '¬', '∣', '≠', '\'', '∪', '∩', '…']) || t.contains("@forall") || t.contains("@exists") || ["conj(", "Re ", "Re(", "Im ", "Im("].iter().any(|w| t.contains(w)) || conditions(t).is_some() {
        return None;
    }
    // $\Gamma(s+1)=s\Gamma(s)$ のように、公式で決まる等式（数を入れて調べるより先に）
    if special && crate::derivatives::elsewhere::decides(&[super::special_rules::read], t, sheet) {
        return None;
    }
    let calculus = ["@int(", "@sum(", "@prod(", "@lim(", "@diff("].iter().any(|w| t.contains(w));
    // 微分・積分の中に、上の行で決めた名前があれば、式に開いてから読む
    let wide = if calculus { opened(t, sheet)? } else { t.to_string() };
    let t = wide.as_str();
    let s = Scan::new(t)?;
    if !calculus && (t.contains('@') || !deep(&s)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(t, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    if chain.rels.is_empty() {
        return None;
    }
    let moving: Vec<String> = chain.exprs.iter().flat_map(crate::discrete::moving::letters).collect();
    let known = |n: &String| sheet.params.contains_key(n) || crate::expand::is_defined(n) || super::letter_rows::has_row(n) || sheet.others.iter().any(|l| l.trim() != t && crate::generic::left_name(l).as_ref() == Some(n));
    let mut free = names(&chain.exprs.iter().collect::<Vec<_>>());
    free.retain(|n| !moving.contains(n) && !known(n));
    // 決めていない関数 f(x)・座標の文字は、ほかの道で
    let called = |n: &String| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::LParen)) && (n.starts_with(|c: char| c.is_ascii_uppercase()) || matches!(n.as_str(), "f" | "g" | "h" | "u" | "v"));
    if free.is_empty() || free.len() > 4 || !free.iter().all(|n| letter(n) && !matches!(n.as_str(), "x" | "y" | "z" | "w") && !called(n)) {
        return None;
    }
    // 文字でつながる条件
    let mut letters = free.clone();
    let mut used = vec![false; given.len()];
    while let Some(k) = (0..given.len()).find(|&k| !used[k] && given[k].names.iter().any(|n| letters.contains(n))) {
        used[k] = true;
        for n in &given[k].names {
            if !letters.contains(n) && !known(n) {
                letters.push(n.clone());
            }
        }
    }
    let conds: Vec<&Condition> = given.iter().zip(&used).filter(|(_, u)| **u).map(|(c, _)| c).collect();
    // 条件が無いときは、どの文字も両辺にある等式だけ（$\Gamma(s)=2$ は s の方程式）
    let bare = conds.is_empty();
    if bare && (!special || !chain.exprs.iter().all(|e| letters.iter().all(|n| e.uses_var(n))) || chain.exprs.iter().any(|e| matches!(e, Expr::Var(_)))) || letters.len() > 4 {
        return None;
    }
    // 条件に合う値が見つからないとき、何でも真になる文を作らない
    if points(&letters, &[], &[], sheet.params, 1).is_empty() {
        return None;
    }
    // 番号の名前（j・k・l・m・n）で、集合の決まっていない文字。`wide` なら範囲 $n>-1$ のある文字も、整数と読む
    let index = |n: &String| matches!(n.as_str(), "j" | "k" | "l" | "m" | "n") && !whole(n);
    let own = |n: &String| conds.iter().any(|c| c.names.len() == 1 && c.names[0] == *n);
    let judged = |wide: bool| -> Option<(bool, String)> {
        let mut heads = String::new();
        let mut rest: Vec<&str> = Vec::new();
        for n in &letters {
            let of = |c: &&&Condition| c.names.len() == 1 && c.names[0] == *n;
            let set = conds.iter().filter(of).find_map(|c| if let What::In(s) = c.what { Some(s) } else { None });
            // 和の端の n は 1 から（空の和・逆順の和を反例にしない）
            let counted = if t.contains("@sum(") || t.contains("@prod(") { 'ℕ' } else { 'ℤ' };
            let set = set.or((calculus && index(n) && (wide || !own(n))).then_some(counted)).filter(|s| *s != 'ℝ');
            let (mut lo, mut hi): (End, End) = (None, None);
            for c in conds.iter().filter(of).filter(|c| !matches!(c.what, What::In(_))) {
                match bounds(c).filter(|b| set.is_none() && (b.0.is_none() || lo.is_none()) && (b.1.is_none() || hi.is_none())) {
                    Some((a, b)) => (lo, hi) = (a.or(lo), b.or(hi)),
                    None => rest.push(&c.text),
                }
            }
            let range = match set {
                Some('₀') => "ℕ₀".to_string(),
                Some(s) => s.to_string(),
                None if lo.is_none() && hi.is_none() => "ℝ".into(),
                None => {
                    let open = |e: &End, sign: char| e.as_ref().is_none_or(|e| !e.1).then_some(if sign == '(' { '(' } else { ')' });
                    let (a, b) = (open(&lo, '(').unwrap_or('['), open(&hi, ')').unwrap_or(']'));
                    let end = |e: End, far: &str| e.map_or(far.to_string(), |e| e.0);
                    format!("{a}{},{}{b}", end(lo, "-∞"), end(hi, "∞"))
                }
            };
            heads += &format!("@forall({}∈{range}) ", written(n));
        }
        rest.extend(conds.iter().filter(|c| c.names.len() > 1).map(|c| c.text.as_str()));
        let full = if rest.is_empty() { format!("{heads}{t}") } else { format!("{heads}({}⇒{t})", rest.join("∧")) };
        let kind = crate::expand::isolated(|| crate::judge::statement_row(&full, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
        let truth = kind.starts_with("成り立つ（真）");
        (truth || kind.starts_with("成り立たない（偽）")).then_some((truth, kind))
    };
    let first = judged(false);
    // 実数の n で真でなければ、整数と読んで真かを見る。偽の例外 m = −n は、後の道（discrete/letters.rs）が詳しく言う
    let loose = calculus && letters.iter().any(index);
    let ranged = letters.iter().any(|n| index(n) && own(n));
    let found = match first {
        Some((true, k)) => Some((true, k)),
        _ if loose => ranged.then(|| judged(true)).flatten().filter(|j| j.0),
        other => other,
    };
    // 関数だけの等式は、真と示せなければ、条件に合う値を入れて比べる（積分・和のあるものは、後の道が同じことをする）。
    // 両辺とも値の無い点（$\Gamma(s)\Gamma(1-s)=\frac\pi{\sin\pi s}$ の $s=0$）を反例と言わない
    let found = match found {
        Some((false, _)) | None if !calculus && chain.rels.iter().all(|r| *r == Rel::Eq) => tried(&chain.exprs, &letters, sheet.params),
        other => other,
    };
    let (truth, kind) = found?;
    // 等式の行 $\omega^3=1$ にある文字は、その等式に合わない値で調べているので、真と示せたときだけ
    if tied(&letters) && !kind.contains("（真）") {
        return None;
    }
    // 片側が数だけの等式・大小の文は、次の条件や方程式のつもりかもしれないので、真のときだけ
    let constant = chain.exprs.iter().any(|e| names(&[e]).is_empty()) && !calculus;
    if !truth && (constant || chain.rels.iter().any(|r| *r != Rel::Eq)) {
        return None;
    }
    if !bare {
        notes.push("上の行を条件にしました".into());
    }
    Some(answer(Answer { kind, latex: String::new() }))
}
