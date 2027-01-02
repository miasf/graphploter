//! 値を決めていない文字の残る式で決めた関数・量を、使う行の中で開く。
//!
//! $f(x)=px^3+qx^2+rx+s$ の下の $\int_{-1}^1f(x)\,dx=f(-\frac1{\sqrt3})+f(\frac1{\sqrt3})$、$k_1=\lambda y,\ k_2=\dots$ の下の
//! $y+\frac h6(k_1+2k_2+2k_3+k_4)=\dots$、$y_0,y_1,y_2$ の補間多項式 $L(x)=\dots$ の下の $L(x_1)=y_1$。
//! 値の無い文字のある定義は、そのままでは「変数 'p' はここでは使えません」になる。右辺を式に入れて両辺を比べ、真か偽と決まったときだけ答える。
//!
//! 定義の文字だけの等式 $f(1)=3$ は、文字を決める条件なので、真のときだけ答える

use std::collections::BTreeSet;

use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{Expr, Tok};
use crate::views::set_of_sets::{name_of, outside};

/// 2 つの式が、どの値でも等しいか
pub(super) enum Verdict {
    True,
    /// 反例
    False(String),
}

/// 行の答えが「真」か。どの関数・文字でも成り立つ公式の行は、下の行の条件にならない
pub(super) fn formula(out: Option<String>) -> bool {
    out.is_some_and(|t| crate::derivatives::answered(&t).is_some_and(|a| a.kind.contains("（真）")))
}

/// 読んでいない条件の行が残るときに、反例の「偽」を出さない（反例が、その条件を満たすとは限らない）。
/// `known` は、その段が条件として使った行か。関数・量を決める行と、$x\in\mathbb R$ だけの宣言は条件ではない
pub(super) fn guarded(out: Option<String>, t: &str, sheet: &Sheet, known: &dyn Fn(&str) -> bool) -> Option<String> {
    let text = out?;
    if !crate::derivatives::answered(&text).is_some_and(|a| a.kind.contains("（偽）")) {
        return Some(text);
    }
    // 向き `@toward(h,0)` の後ろの式の名前。読めなければ、どの条件も関わるとみる
    let body = t.strip_prefix("@toward").and_then(|r| Some(r[crate::views::set_of_sets::matching(r)? + 1..].trim())).unwrap_or(t);
    let names = Scan::new(body).map(|s| s.names());
    let plain = |a: &str| {
        let a = a.trim();
        name_of(a).is_some() && (a.starts_with('{') || a.trim_start_matches(|c: char| c.is_alphabetic()).len() + 1 >= a.len())
    };
    let condition = |l: &str| {
        if l == t || outside(l, |c| "=<>≤≥≠∈⟂∣".contains(c)).is_empty() || l.starts_with("@arrow") {
            return false;
        }
        if l.split_once('∈').is_some_and(|(_, r)| matches!(r.trim(), "ℝ" | "ℕ" | "ℤ" | "ℂ")) {
            return false;
        }
        if let Some((a, b)) = l.split_once('=') {
            // $f(x)=\dots$・$c=a+b$ は定義。$X=Y$ は条件
            // $f'(x)=0$ は条件
            let function = !a.contains(['\'', 'ʹ']) && crate::parser::definition_head(&format!("{a}=0")).is_some_and(|(n, args)| !args.is_empty() && crate::parser::definition_head(l).is_some_and(|d| d.0 == n));
            // $AB=0$ は名前 1 つの定義ではない
            if function || plain(a) && !plain(b) {
                return false;
            }
        }
        names.as_ref().is_none_or(|names| Scan::new(l).is_none_or(|s| s.names().iter().any(|n| names.contains(n))))
    };
    if !sheet.others.iter().map(|l| l.trim()).any(|l| condition(l) && !known(l)) {
        return Some(text);
    }
    Some(answer(Answer { kind: "真か偽か、この方法では決められません（ほかの行の条件を、この式の判定に使えないため）".into(), latex: String::new() }))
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
        // 数値の積分を通った値は、誤差が大きい
        if (p - q).norm() > 1e-4 * (1.0 + p.norm() + q.norm()) {
            let with: Vec<String> = free.iter().zip(at).map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect();
            broken.push(format!("{} のとき、左辺 {}・右辺 {}", with.join("、"), crate::discrete::complex_letters::complex_text(p), crate::discrete::complex_letters::complex_text(q)));
        }
    }
    if broken.len() >= 2 {
        return Some(Verdict::False(broken.swap_remove(0)));
    }
    let held = || crate::discrete::letters::proved(a, b, &free, &[], sheet.params) || crate::discrete::letters::proved_by_primitives(a, b, &free, &[], sheet.params);
    (broken.is_empty() && held()).then_some(Verdict::True)
}

/// 名前を付けた量 $k_1=\lambda y$ に右辺を入れた式。使った名前を `used` に足す
fn settled_values(e: &Expr, values: &[(String, Expr)], used: &std::cell::RefCell<BTreeSet<String>>, deep: usize) -> Option<Expr> {
    (deep < 12).then_some(())?;
    let bad = std::cell::Cell::new(false);
    let out = e.substitute(&|n| {
        let (_, by) = values.iter().find(|v| v.0 == n)?;
        used.borrow_mut().insert(n.to_string());
        settled_values(by, values, used, deep + 1).or_else(|| {
            bad.set(true);
            None
        })
    });
    (!bad.get()).then_some(out)
}

/// 文字 `open` が、決めていない数でなく、ほかの行や書き方で意味の決まったものか:
/// 微分形式の $d$・余微分の $d^*$、基底 $e_1$、引数のベクトルの成分 $u_1$、四元数の単位 $j$・$k$、集合の元、数でない集合の元
fn foreign(t: &str, sheet: &Sheet, open: &[String]) -> bool {
    let rows = || sheet.others.iter().map(|l| l.trim()).chain([t]);
    if t.contains(['∗', '†', '♭', '♯', '⋆']) || open.iter().any(|n| n == "d") && rows().any(|l| ["dx", "dy", "dz", "dt"].iter().any(|d| l.contains(d))) {
        return true;
    }
    // $B=P^{-1}AP$ の大文字は行列。積の順は変えられない
    let inverse = |l: &str| l.match_indices("^(-1)").any(|(k, _)| l[..k].ends_with(|c: char| c.is_ascii_uppercase()));
    if rows().any(inverse) {
        return true;
    }
    let functions = sheet.functions();
    // 中身が $u$ そのものを使わない引数だけ（$L(x)=y_0\frac{x-x_1}{x_0-x_1}+\dots$ の $x_1$ は、x の成分でない）
    let arguments: BTreeSet<&String> = functions.values().flat_map(|(args, body)| args.iter().filter(|a| !Scan::new(body).is_some_and(|s| s.names().contains(a)))).collect();
    let part = |n: &String| {
        let head = n.trim_end_matches(|c: char| c.is_ascii_digit());
        head.len() < n.len() && { let head = head.trim_end_matches('_'); head == "e" || arguments.iter().any(|a| *a == head) }
    };
    if open.iter().any(part) {
        return true;
    }
    // 四元数の単位。i は定数の字句で届く
    let unit = |l: &str| Scan::new(l).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Const(crate::parser::Constant::I)))));
    if open.iter().any(|n| matches!(n.as_str(), "j" | "k")) && rows().any(unit) {
        return true;
    }
    rows().any(|l| {
        let inside = |x: &str| Scan::new(x).is_none_or(|s| s.names().iter().any(|n| open.contains(n)));
        if let Some((a, b)) = l.split_once('∈') {
            let b = b.trim();
            return !(matches!(b, "ℝ" | "ℕ" | "ℤ" | "ℂ") || b.starts_with(['[', '('])) && inside(a);
        }
        // 元を並べた集合 $D=\{p,q,s\}$
        l.split_once('=').is_some_and(|(_, b)| b.trim_start().starts_with(['⦃', '(']) && b.contains('⦃') && !b.contains('∣') && inside(b))
    })
}

/// 点ごとに決めた写像 $h(p)=q,\ h(q)=s$
fn by_points(t: &str, sheet: &Sheet, name: &str) -> bool {
    sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t).filter(|l| l.split_once('=').is_some_and(|(a, _)| a.trim().strip_prefix(name).is_some_and(|r| r.trim_start().starts_with('(')) && a.trim().ends_with(')'))).count() > 1
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    crate::letter_kinds::real_only(line, read_as_real(line, sheet, notes))
}

fn read_as_real(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let named = |l: &str| l.split_once('=').is_some_and(|(a, _)| name_of(a).is_some());
    let out = guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &named);
    // $r=\sqrt{a^2+b^2}$ と角の条件の下の $a\sin x+b\cos x=r\cos(x-\beta)$ は、角の条件を使う段が決める
    Ok(crate::derivatives::elsewhere::settled(out, &[super::angle_equations::read], line, sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let relations = outside(t, |c| "=<>≤≥".contains(c));
    if t.contains('∘') || relations.is_empty() || t.contains(['⦃', '⟦', ';', '∈', '⇒', '⇔', '…', '∧', '∨']) && !t.starts_with("@int") || t.starts_with(['@']) && !t.starts_with("@int") {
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
        return again(t, sheet, notes);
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
        // 四則と初等関数の式だけ: 命令・プライム・組・終わりの無い並び・番号の式のある定義は読まない
        if body.replace("@logbase(", "").contains(['@', '\'', 'ʹ', '…', ',', '⟦', '⦃', '[', ';', '∘']) || body.contains("_(") {
            return None;
        }
        let s = Scan::new(&body)?;
        for n in s.names().into_iter().filter(|n| !args.contains(n) && !settled(n)) {
            if !functions.contains_key(&n) && !values.iter().any(|v| v.0 == n) {
                open.insert(n.clone());
            }
            todo.push(n);
        }
    }
    let plain = |n: &String| {
        // 番号を外した名前が、1 字かギリシャ文字
        let head = n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
        head.len() == 1 && head.bytes().all(|b| b.is_ascii_lowercase()) || head.len() > 1 && crate::views::choice::greek(head) != head
    };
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
    let list: Vec<String> = open.iter().cloned().collect();
    if foreign(t, sheet, &list) || seen.iter().any(|n| functions.contains_key(n) && by_points(t, sheet, n)) {
        return None;
    }
    // 今までの道で読める行は、そのまま
    let read = crate::derivatives::with_definitions(sheet, || crate::views::look(t, sheet.params, &crate::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true").is_ok());
    if read {
        return None;
    }
    // 定義の文字だけの等式は、文字を決める条件
    // $f(a)=f(b)$ も、関数を決める条件
    let calls = { let parts: Vec<&str> = crate::views::set_of_sets::split(t, |c| c == '='); parts.len() == 2 && parts.iter().all(|p| Scan::new(p).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if functions.contains_key(v)) && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1))) };
    let free = !calls && words.iter().any(|w| !matches!(w.as_str(), "e" | "i" | "pi") && !sheet.params.contains_key(w) && !functions.contains_key(w)) || t.contains('@');
    let note = || format!("値を決めていない {} は、どの値でもと読みました", open.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"));
    // 右辺は、文でなく式のまま入れる（$\cos\omega t$ の t に 0 を文で入れると $\cos\omega\cdot0$ になる）
    let [(at, '=')] = relations.as_slice() else { return None };
    let names: Vec<String> = functions.keys().cloned().collect();
    let parse = |x: &str| crate::parser::parse_with(x, &names).ok();
    let kept: Vec<(String, Expr)> = values.iter().filter_map(|(n, b)| Some((n.clone(), inlined(&parse(b)?, sheet, None)?))).collect();
    let used = std::cell::RefCell::new(words.iter().filter(|w| functions.contains_key(*w)).cloned().collect::<BTreeSet<String>>());
    let side = |x: &str| settled_values(&inlined(&parse(x)?, sheet, None)?, &kept, &used, 0);
    let (l, r) = (side(t[..*at].trim())?, side(t[at + 1..].trim())?);
    let used: Vec<String> = used.into_inner().into_iter().collect();
    let done = |kind: String| {
        let out = answer(Answer { kind, latex: String::new() });
        depends(&out, used.clone());
        Some(out)
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    l.collect_vars(&mut a);
    r.collect_vars(&mut b);
    let same = a.iter().all(|n| b.contains(n)) || b.iter().all(|n| a.contains(n)) && !b.is_empty();
    match compared(&l, &r, sheet)? {
        Verdict::True => {
            notes.push(note());
            done("成り立つ（真）。両辺が決まるどの値でも（定義を入れると、両辺が同じ式）".into())
        }
        Verdict::False(why) if free && same => {
            notes.push(note());
            done(format!("成り立たない（偽）。反例: {why}"))
        }
        Verdict::False(_) => None,
    }
}

/// 上の行で決めた量の、2 つ目の式: $S=\frac{2M+T}3$・$M=hf(\frac h2)$・$T=\frac h2(f(0)+f(h))$ の下の
/// $S=\frac h6(f(0)+4f(\frac h2)+f(h))$。決めていない関数の値は、引数ごとの文字とみる。文字の残らない量は、今までの道で
fn again(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (left, right) = t.split_once('=')?;
    let name = name_of(left)?;
    let end = sheet.others.iter().position(|l| l.trim() == t).unwrap_or(sheet.others.len());
    let rows: Vec<(String, &str)> = sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t).filter_map(|l| {
        let (a, b) = l.split_once('=')?;
        let n = name_of(a).filter(|n| !sheet.params.contains_key(n) && crate::equation::coord_index(n).is_none())?;
        let plain = !b.replace("@logbase(", "").contains(['@', '\'', '…', ',', '⟦', '⦃', '[', ';', '∘', '=', '<', '>', '∈', '∼', '⇒', '⇔']) && !b.contains("_(");
        plain.then_some((n, b.trim()))
    }).collect();
    let first = sheet.others[..end].iter().find_map(|l| l.split_once('=').filter(|(a, _)| name_of(a).as_deref() == Some(name.as_str())))?.1.trim();
    (rows.iter().any(|r| r.0 == name && r.1 == first) && !right.contains(['@', '⟦', '⦃', '[', '…', ',', '=', '<', '>', '∈', '∼'])).then_some(())?;
    // 決めていない関数 f・g・u
    let mut names: Vec<String> = sheet.functions().keys().cloned().collect();
    let undecided: Vec<String> = ["f", "g", "u", "F", "G"].iter().map(|s| (*s).to_string()).filter(|n| !names.contains(n) && !crate::derivatives::taken(sheet, n)).collect();
    names.extend(undecided.iter().cloned());
    let calls = std::cell::RefCell::new(Vec::<Expr>::new());
    let held = |e: &Expr| {
        e.rewrite(&|x| match x {
            Expr::Apply { name, primes: 0, args } if undecided.contains(name) && args.len() == 1 => {
                let mut c = calls.borrow_mut();
                let k = c.iter().position(|y| y == x).unwrap_or_else(|| {
                    c.push(x.clone());
                    c.len() - 1
                });
                Some(Expr::Var(format!("{name}{}", 90 + k)))
            }
            _ => None,
        })
    };
    let but: Vec<(String, Expr)> = rows.iter().filter(|r| r.0 != name).filter_map(|(n, b)| Some((n.clone(), held(&crate::parser::parse_with(b, &names).ok()?)))).collect();
    let used = std::cell::RefCell::new(BTreeSet::from([name.clone()]));
    let side = |x: &str| settled_values(&held(&crate::parser::parse_with(x, &names).ok()?), &but, &used, 0);
    let (l, r) = (side(first)?, side(right.trim())?);
    let mut open = Vec::new();
    l.collect_vars(&mut open);
    r.collect_vars(&mut open);
    open.retain(|n| !sheet.params.contains_key(n));
    let bad = |e: &Expr| { let hit = std::cell::Cell::new(false); let _ = e.rewrite(&|x| { hit.set(hit.get() || matches!(x, Expr::Apply { .. } | Expr::Prime { .. } | Expr::Index { .. })); None }); hit.get() };
    // ほかの行で決めたベクトルなど、代入しなかった名前が残れば、今までの道で
    if open.iter().any(|n| crate::derivatives::taken(sheet, n)) || foreign(t, sheet, &open) {
        return None;
    }
    // 座標の入った y=… は図の行
    (!open.is_empty() && !open.iter().any(|n| crate::equation::coord_index(n).is_some()) && !bad(&l) && !bad(&r)).then_some(())?;
    let (mut a, mut b) = (Vec::new(), Vec::new());
    l.collect_vars(&mut a);
    r.collect_vars(&mut b);
    (a.iter().all(|n| b.contains(n)) || b.iter().all(|n| a.contains(n)) && !b.is_empty()).then_some(())?;
    let kind = match compared(&l, &r, sheet)? {
        Verdict::True => "成り立つ（真）。上の行の定義を入れると、両辺が同じ式です".to_string(),
        // $v=at$ の下の $v=at+b$ は、b を決める条件かもしれない。文字がそろっているときだけ
        Verdict::False(_) if a.len() == b.len() => "成り立たない（偽）。上の行の定義を入れた式と、右辺が違います".into(),
        Verdict::False(_) => return None,
    };
    if !calls.borrow().is_empty() {
        notes.push("決めていない関数の値は、引数ごとの文字とみて比べました".into());
    }
    let out = answer(Answer { kind, latex: String::new() });
    depends(&out, used.into_inner().into_iter().collect());
    Some(out)
}
