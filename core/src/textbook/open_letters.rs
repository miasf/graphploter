//! 値を決めていない文字の残る式で決めた関数・量を、使う行の中で開く。
//!
//! $f(x)=px^3+qx^2+rx+s$ の下の $\int_{-1}^1f(x)\,dx=f(-\frac1{\sqrt3})+f(\frac1{\sqrt3})$、$k_1=\lambda y,\ k_2=\dots$ の下の
//! $y+\frac h6(k_1+2k_2+2k_3+k_4)=\dots$、$y_0,y_1,y_2$ の補間多項式 $L(x)=\dots$ の下の $L(x_1)=y_1$。
//! 値の無い文字のある定義は、そのままでは「変数 'p' はここでは使えません」になる。右辺を入れた文をいつもの判定に聞き、真か偽と決まったときだけ答える。
//!
//! 定義の文字だけの等式 $f(1)=3$ は、文字を決める条件なので、真のときだけ答える

use std::collections::BTreeSet;

use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::{written, Scan};
use crate::parser::{Expr, Tok};
use crate::views::set_of_sets::{name_of, outside};

/// 2 つの式が、どの値でも等しいか
pub(super) enum Verdict {
    True,
    /// 反例
    False(String),
}

/// 一覧の関数の呼び出し $f(u)$・$f'(u)$ に、右辺を入れた式（`but` の名前はそのまま）
pub(super) fn inlined(e: &Expr, sheet: &Sheet, but: Option<&str>) -> Option<Expr> {
    fn go(e: &Expr, sheet: &Sheet, but: Option<&str>, names: &[String], deep: usize, bad: &std::cell::Cell<bool>) -> Expr {
        if deep > 8 {
            bad.set(true);
            return e.clone();
        }
        e.rewrite(&|x| {
            let Expr::Apply { name, primes, args } = x else { return None };
            if Some(name.as_str()) == but {
                return None;
            }
            let body = (|| {
                let (params, body) = sheet.functions().get(name)?;
                (params.len() == args.len()).then_some(())?;
                let mut body = go(&crate::parser::parse_with(body, names).ok()?, sheet, but, names, deep + 1, bad);
                if *primes > 0 {
                    let [x] = params.as_slice() else { return None };
                    body = crate::diff::diff_n(&body, x, usize::from(*primes)).ok()?;
                }
                let args: Vec<Expr> = args.iter().map(|a| go(a, sheet, but, names, deep + 1, bad)).collect();
                Some(body.substitute(&|n| params.iter().position(|p| p == n).map(|k| args[k].clone())))
            })();
            if body.is_none() {
                bad.set(true);
            }
            body
        })
    }
    let names: Vec<String> = sheet.functions().keys().cloned().collect();
    let bad = std::cell::Cell::new(false);
    let out = go(e, sheet, but, &names, 0, &bad);
    (!bad.get()).then_some(out)
}

/// 数を入れる値（正の数。0・1・整数を避ける）
const SAMPLES: [[f64; 8]; 5] = [
    [0.8, 1.7, 2.3, 0.6, 1.4, 3.1, 0.9, 2.6],
    [1.9, 0.7, 1.2, 2.8, 0.4, 1.6, 2.2, 0.5],
    [2.4, 3.3, 0.6, 1.1, 2.9, 0.7, 1.8, 1.3],
    [0.3, 1.1, 3.4, 2.2, 0.8, 1.9, 0.6, 2.7],
    [3.6, 2.1, 1.5, 0.4, 2.5, 1.2, 3.2, 0.7],
];

/// どの値でも等しいか。式のまま等しければ真、数を入れて（2 組以上で）違えば偽
pub(super) fn compared(a: &Expr, b: &Expr, sheet: &Sheet) -> Option<Verdict> {
    let mut free = Vec::new();
    a.collect_vars(&mut free);
    b.collect_vars(&mut free);
    free.retain(|n| !sheet.params.contains_key(n));
    if free.len() > 8 {
        return None;
    }
    let value = |e: &Expr, at: &[f64]| {
        let mut params = sheet.params.clone();
        params.extend(free.iter().zip(at).map(|(n, v)| (n.clone(), num_complex::Complex64::new(*v, 0.0))));
        crate::discrete::complex_letters::value(e, &params).map(|v| v.0)
    };
    let mut broken: Vec<String> = Vec::new();
    for at in &SAMPLES {
        let (Some(p), Some(q)) = (value(a, at), value(b, at)) else { continue };
        if (p - q).norm() > 1e-6 * (1.0 + p.norm() + q.norm()) {
            let with: Vec<String> = free.iter().zip(at).map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect();
            broken.push(format!("{} のとき、左辺 {}・右辺 {}", with.join("、"), crate::discrete::complex_letters::complex_text(p), crate::discrete::complex_letters::complex_text(q)));
        }
    }
    if broken.len() >= 2 {
        return Some(Verdict::False(broken.swap_remove(0)));
    }
    (broken.is_empty() && crate::discrete::letters::proved(a, b, &free, &[], sheet.params)).then_some(Verdict::True)
}

/// 右辺を、括弧つきの文のまま入れる。使った名前も返す
struct Filler<'a> {
    sheet: &'a Sheet<'a>,
    /// 量の名前と右辺
    values: Vec<(String, String)>,
    used: BTreeSet<String>,
    deep: usize,
}

/// 括弧の無い $\cos\omega t$ を `cos(ωt)` に（t に `(0)` を入れた `cos ω (0)` は、$\cos\omega\cdot0$ になる）
fn bracketed(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut last) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Func(_))) || s.start(k) < last {
            continue;
        }
        // べき cos^2 の後ろから
        let group = |k: usize| if s.tok(k) == Some(&Tok::LParen) { s.close(k) } else { Some(k) };
        let from = if s.tok(k + 1) == Some(&Tok::Caret) { group(k + 2)? + 1 } else { k + 1 };
        let mut end = from;
        while end < s.len_tokens() {
            end = match s.tok(end) {
                Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_)) => end + 1,
                Some(Tok::Caret | Tok::Sub) if end > from => group(end + 1)? + 1,
                _ => break,
            };
        }
        // 1 つの字だけ・続きのある sin x/2・sin k(x+1) は、そのまま
        if end < from + 2 || matches!(s.tok(end), Some(Tok::Slash | Tok::LParen | Tok::Prime)) {
            continue;
        }
        out += &format!("{}({})", s.chars(last, s.start(from)), s.chars(s.start(from), s.end(end - 1)));
        last = s.end(end - 1);
    }
    Some(out + &s.chars(last, s.len()))
}

impl Filler<'_> {
    fn fill(&mut self, text: &str) -> Option<String> {
        self.deep += 1;
        (self.deep < 40).then_some(())?;
        let text = &bracketed(text)?;
        let s = Scan::new(text)?;
        let (mut out, mut k, mut last) = (String::new(), 0, 0);
        while k < s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else {
                k += 1;
                continue;
            };
            let v = v.clone();
            let piece = if let (Some((args, body)), Some(Tok::LParen)) = (self.sheet.functions().get(&v).cloned(), s.tok(s.after_primes(k))) {
                let open = s.after_primes(k);
                let close = s.close(open)?;
                let given: Vec<String> = s.arguments(open, close).iter().map(|a| self.fill(a)).collect::<Option<_>>()?;
                (given.len() == args.len()).then_some(())?;
                self.used.insert(v.clone());
                let body = self.fill(&body)?;
                let primes = open - k - 1;
                let body = match (primes, args.as_slice()) {
                    (0, _) => put(&body, &args, &given)?,
                    // 微分してから代入
                    (n, [x]) => {
                        let x = written(x);
                        let d = (0..n).fold(format!("({body})"), |t, _| format!("(@diff({x}) {t})"));
                        format!("@at({d},{x},{})", given[0])
                    }
                    _ => return None,
                };
                Some((format!("({body})"), close + 1))
            } else if let Some((_, by)) = self.values.iter().find(|x| x.0 == v).cloned() {
                self.used.insert(v.clone());
                Some((format!("({})", self.fill(&by)?), k + 1))
            } else {
                None
            };
            match piece {
                Some((t, next)) => {
                    out += &s.chars(last, s.start(k));
                    out.push(' ');
                    out += &t;
                    out.push(' ');
                    last = s.end(next - 1);
                    k = next;
                }
                None => k += 1,
            }
        }
        out += &s.chars(last, s.len());
        self.deep -= 1;
        Some(out)
    }
}

/// 文の中の文字 `args` を、括弧つきの `given` に
fn put(body: &str, args: &[String], given: &[String]) -> Option<String> {
    let s = Scan::new(body)?;
    // 束縛する文字と、入れる式の文字がぶつかるもの・引数を束縛するものは読まない
    if (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o != "logbase" && o != "norm")) && args.iter().zip(given).any(|(a, g)| written(a) != g.trim()) {
        return None;
    }
    let (mut out, mut last) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if let Some(j) = args.iter().position(|a| a == v) {
            out += &s.chars(last, s.start(k));
            out += &format!(" ({}) ", given[j]);
            last = s.end(k);
        }
    }
    Some(out + &s.chars(last, s.len()))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let relations = outside(t, |c| "=<>≤≥".contains(c));
    if relations.is_empty() || t.contains(['⦃', '⟦', ';', '∈', '⇒', '⇔', '…', '∧', '∨']) && !t.starts_with("@int") || t.starts_with(['@']) && !t.starts_with("@int") {
        return None;
    }
    let own = Scan::new(t)?;
    let words = own.names();
    // 行が使う名前の定義。値の無い文字が残るものがあるときだけ
    let others: Vec<&str> = sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t).collect();
    let values: Vec<(String, String)> = others
        .iter()
        .filter_map(|l| {
            let (a, b) = l.split_once('=')?;
            let n = name_of(a).filter(|n| !sheet.params.contains_key(n) && crate::equation::coord_index(n).is_none())?;
            (outside(b, |c| "=<>≤≥≠∈∉∣∧∨⇒⇔∼,;⦃⟦[".contains(c)).is_empty() && !b.contains(['⟦', '⦃', '['])).then(|| (n, b.trim().to_string()))
        })
        .collect();
    let functions = sheet.functions();
    // 行そのものが、その関数・量を決める行なら読まない
    if crate::parser::definition_head(t).is_some_and(|(n, args)| functions.get(&n).is_some_and(|f| f.0 == args)) || t.split_once('=').is_some_and(|(a, _)| name_of(a).is_some()) {
        return None;
    }
    if !words.iter().any(|w| functions.contains_key(w) || values.iter().any(|v| v.0 == *w)) {
        return None;
    }
    let settled = |n: &str| sheet.params.contains_key(n) || crate::equation::coord_index(n).is_some() || matches!(n, "e" | "i" | "pi");
    let mut open: BTreeSet<String> = BTreeSet::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut todo: Vec<String> = words.clone();
    while let Some(w) = todo.pop() {
        if !seen.insert(w.clone()) {
            continue;
        }
        let (args, body) = match (functions.get(&w), values.iter().find(|v| v.0 == w)) {
            (Some((a, b)), _) => (a.clone(), b.clone()),
            (None, Some((_, b))) => (Vec::new(), b.clone()),
            _ => continue,
        };
        // 写像の宣言・分布・番号の付いた定義のある名前は読まない
        let s = Scan::new(&body)?;
        for n in s.names().into_iter().filter(|n| !args.contains(n) && !settled(n)) {
            if !functions.contains_key(&n) && !values.iter().any(|v| v.0 == n) {
                open.insert(n.clone());
            }
            todo.push(n);
        }
    }
    let plain = |n: &String| n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_lowercase()) || n.len() == 2 && n.as_bytes()[0].is_ascii_lowercase() && n.as_bytes()[1].is_ascii_digit() || crate::views::choice::greek(n) != *n;
    if open.is_empty() || open.len() > 8 || !open.iter().all(plain) || others.iter().any(|l| l.starts_with("@arrow") || l.contains('∼')) {
        return None;
    }
    // 決めていない関数の値 $f(t)$・$x(0)$・$f'$ と、引数を書かない関数 $T\circ S$・$f^{(m)}(0)$ は、数の文字として読まない
    let bodies = seen.iter().filter_map(|w| functions.get(w).map(|f| f.1.as_str()).or_else(|| values.iter().find(|v| v.0 == *w).map(|v| v.1.as_str())));
    let called = |l: &str| Scan::new(l).is_none_or(|s| (0..s.len_tokens()).any(|k| {
        let Some(Tok::Var(n)) = s.tok(k) else { return false };
        let at = s.after_primes(k);
        let call = s.tok(at) == Some(&Tok::LParen);
        if functions.contains_key(n) {
            return !call;
        }
        let single = call && s.close(at) == Some(at + 2) && matches!(s.tok(at + 1), Some(Tok::Var(_) | Tok::Num(_)));
        at > k + 1 || single || call && matches!(n.as_str(), "f" | "g" | "F" | "G" | "H" | "phi" | "psi")
    }));
    if std::iter::once(t).chain(bodies).any(called) || open.iter().any(|n| n.starts_with("ord")) {
        return None;
    }
    // $p=1+2i+3j,\ q=2-k$ の j・k は四元数の単位
    let unit = |l: &str| Scan::new(l).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(crate::parser::Constant::I))));
    if open.iter().any(|n| n == "j" || n == "k") && (unit(t) || others.iter().any(|l| unit(l))) {
        return None;
    }
    let mut filler = Filler { sheet, values, used: BTreeSet::new(), deep: 0 };
    let full = filler.fill(t)?;
    let used: Vec<String> = filler.used.into_iter().collect();
    // 今までの道で読める行は、そのまま
    let look = |text: &str, lines: bool| -> Option<Result<String, String>> {
        let run = || crate::views::look(text, sheet.params, &crate::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true").map(|l| l.kind);
        let empty = Sheet::new(sheet.params, &[], &[]);
        Some(crate::derivatives::with_definitions(if lines { sheet } else { &empty }, run))
    };
    if look(t, true)?.is_ok() {
        return None;
    }
    // 定義の文字だけの等式は、文字を決める条件
    // $f(a)=f(b)$ も、関数を決める条件
    let calls = { let parts: Vec<&str> = crate::views::set_of_sets::split(t, |c| c == '='); parts.len() == 2 && parts.iter().all(|p| Scan::new(p).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if functions.contains_key(v)) && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1))) };
    let free = !calls && words.iter().any(|w| !matches!(w.as_str(), "e" | "i" | "pi") && !sheet.params.contains_key(w) && !functions.contains_key(w)) || t.contains('@');
    let note = || format!("値を決めていない {} は、どの値でもと読みました", open.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"));
    let done = |kind: String| {
        let out = answer(Answer { kind, latex: String::new() });
        depends(&out, used.clone());
        Some(out)
    };
    // 定義でない行 $0\le r<d$・$P^2=P$ が同じ文字を使っていれば、その条件を見ていない反例は言わない
    let tied = others.iter().any(|l| {
        let defines = crate::parser::definition_head(l).is_some() || l.split_once('=').is_some_and(|(a, _)| name_of(a).is_some());
        !defines && Scan::new(l).is_some_and(|s| s.names().iter().any(|n| open.contains(n)))
    });
    if let Some(Ok(kind)) = look(&full, false) {
        let truth = kind.starts_with("成り立つ（真）");
        if truth || kind.starts_with("成り立たない（偽）") && free && !tied {
            notes.push(note());
            return done(kind);
        }
    }
    // 座標の文字もまざる等式 $L(x_1)=y_1$・$y+\frac h6(\dots)=(\dots)y$
    let [(at, '=')] = relations.as_slice() else { return None };
    let cut = { let full_cuts = outside(&full, |c| c == '='); let [(k, _)] = full_cuts.as_slice() else { return None }; *k };
    let _ = at;
    let (l, r) = (crate::parser::parse(&full[..cut]).ok()?, crate::parser::parse(&full[cut + 1..]).ok()?);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    l.collect_vars(&mut a);
    r.collect_vars(&mut b);
    let same = a.iter().all(|n| b.contains(n)) || b.iter().all(|n| a.contains(n)) && !b.is_empty();
    match compared(&l, &r, sheet)? {
        Verdict::True => {
            notes.push(note());
            done("成り立つ（真）。両辺が決まるどの値でも（定義を入れると、両辺が同じ式）".into())
        }
        Verdict::False(why) if free && same && !tied => {
            notes.push(note());
            done(format!("成り立たない（偽）。反例: {why}"))
        }
        Verdict::False(_) => None,
    }
}
