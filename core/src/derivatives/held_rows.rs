//! 決めていない関数の条件の行を読む（[`super::any_function`] が使う）: $f(-x)=-f(x)$・$f(x+p)=f(x)$・$f(0)=1$・$f(a)=f(b)=0$・$f(x)>0$・
//! $\forall x\ f(-x)=f(x)$。逆関数の書き方 $f^{-1}(x)$ を、1 つの関数の名前に直す所と、条件を満たす反例の関数もここに置く。

use super::Answer;
use crate::antiderivatives::{Held, Turn, GENERAL};
use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};

/// 動かす文字（点の名前 a, b, c, p でないもの）
const MOVING: [&str; 8] = ["x", "y", "z", "t", "s", "u", "theta", "w"];

/// 一覧の行から、定義の行を除いた条件
#[derive(Debug, Default, Clone)]
pub(super) struct Facts {
    /// 等式の両辺
    pub equal: Vec<(String, String)>,
    /// いつも正（負なら true）と書いた左辺
    pub signs: Vec<(String, bool)>,
    /// 読めなかった行
    pub others: Vec<String>,
}

const LOGIC: &str = "⇔⇒∧∨¬∈⦃∣≠;⟦[";

/// 文 `t` が、関数 `n` の値 1 つ $\pm n(\dots)$ か
fn single(t: &str, n: &str) -> bool {
    let Some(s) = Scan::new(t) else { return false };
    let k = usize::from(s.tok(0) == Some(&Tok::Minus));
    matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| e + 1 == s.len_tokens())
}

/// 点の名前に使う文字
pub(super) fn point_letter(a: &str) -> bool {
    matches!(a, "a" | "b" | "c" | "d" | "p" | "q") || a.contains('_')
}

/// 引数を 1 つも書かない行 `h'=f'g+fg'` と、その下の `h=fg`・`f'=g` に、引数 (x) を補った文と一覧
pub(super) fn with_arguments(own: &str, sheet: &crate::textbook::Sheet) -> Option<(String, Vec<String>)> {
    let letter = |v: &str| GENERAL.contains(&v) && !sheet.params.contains_key(v);
    // 関数の文字が全部、括弧なしの行
    let bare = |t: &str| -> Option<Vec<String>> {
        if t.contains(|c| LOGIC.contains(c) || "<>≤≥,".contains(c)) || t.contains('@') || t.contains(")'") {
            return None;
        }
        let s = Scan::new(t)?;
        let mut out = Vec::new();
        for k in 0..s.len_tokens() {
            match s.tok(k) {
                Some(Tok::Var(v)) if letter(v) => {
                    if matches!(s.tok(s.after_primes(k)), Some(Tok::LParen | Tok::Sub)) {
                        return None;
                    }
                    out.push(v.clone());
                }
                Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y" | "z" | "t") && s.tok(k + 1) == Some(&Tok::Prime) => return None,
                _ => {}
            }
        }
        (!out.is_empty()).then_some(out)
    };
    let names = bare(own).filter(|_| own.contains('\''))?;
    let put = |t: &str| -> Option<String> {
        let s = Scan::new(t)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if matches!(s.tok(k), Some(Tok::Var(v)) if letter(v)) {
                let end = s.end(s.after_primes(k) - 1);
                out += &format!("{}(x)", s.chars(from, end));
                from = end;
            }
        }
        Some(out + &s.chars(from, s.len()))
    };
    let mut related = false;
    let lines: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != own.trim()).map(|l| {
        let Some(used) = bare(l).filter(|_| l.contains('=')) else { return l.clone() };
        // 定数を決める行 g=9.8 は、そのまま
        if used.len() < 2 {
            return l.clone();
        }
        related |= used.iter().any(|n| names.contains(n));
        put(l).unwrap_or_else(|| l.clone())
    }).collect();
    if !related {
        return None;
    }
    Some((put(own)?, lines))
}

/// 定義の行の形でも、条件の行と読む等式: $f(x)=-f(-x)$・$f(a)=f(b)$ と、読む行 `own` にある点の文字での値 $f(a)=0$
fn relation(parts: &[&str], own: &str) -> bool {
    let Some((name, args)) = crate::parser::definition_head(&format!("{}=0", parts[0])) else { return false };
    let [arg] = args.as_slice() else { return false };
    if parts[1..].iter().any(|p| single(p, &name)) {
        return true;
    }
    let has = |t: &str| Scan::new(t).is_some_and(|s| s.names().contains(arg));
    point_letter(arg) && has(own) && !parts[1..].iter().any(|p| has(p))
}

/// 両辺が同じ関数の値 1 つずつの等式 $f(x)=-f(-x)$・$f(a)=f(b)$ か
pub(super) fn relates(sides: &[&str]) -> bool {
    relation(sides, "")
}

/// 一覧の行 `lines` を、定義などのふつうの行と、条件に分ける。`own` は読む行
pub(super) fn split(lines: &[String], own: &str) -> (Vec<String>, Facts) {
    let (mut kept, mut out) = (Vec::new(), Facts::default());
    for line in lines {
        if line.trim() == own.trim() {
            kept.push(line.clone());
            continue;
        }
        match pieces(line, own) {
            None => kept.push(line.clone()),
            Some((lines, facts)) => {
                kept.extend(lines);
                out.equal.extend(facts.equal);
                out.signs.extend(facts.signs);
                out.others.extend(facts.others);
            }
        }
    }
    (kept, out)
}

/// ∀ の頭 `x`・`x∈ℝ` でない、範囲のある頭 `x∈[0,1]`・`x,0,1` か
fn ranged(head: &str) -> bool {
    head.contains(',') || head.split_once('∈').is_some_and(|(_, set)| set.trim() != "ℝ")
}

/// 1 行を分ける。今までどおりの読みでよければ None
fn pieces(line: &str, own: &str) -> Option<(Vec<String>, Facts)> {
    let mut rest = line.trim();
    // 宣言 f:ℝ→ℝ・関数の値の無い行は、関係ない
    if rest.contains('→') || crate::antiderivatives::general_names(rest).is_empty() {
        return None;
    }
    let other = || Some((Vec::new(), Facts { others: vec![line.to_string()], ..Facts::default() }));
    let mut everywhere = false;
    while let Some(r) = rest.strip_prefix("@forall(") {
        let Some(end) = crate::views::set_of_sets::matching(&rest["@forall".len()..]) else { return other() };
        // 範囲つきの ∀x∈[0,1]（画面は `@forall(x,0,1)` と書く）は、どの点でもの条件ではない
        if ranged(&r[..end - 1]) {
            return other();
        }
        rest = r[end..].trim_start();
        everywhere = true;
    }
    let compares = |t: &str| t.contains(['<', '>', '≤', '≥']);
    let parts: Vec<String> = crate::views::split_args(rest)?.iter().map(|p| p.text.trim().to_string()).collect();
    if !everywhere && parts.len() == 1 && !compares(rest) {
        let sides: Vec<&str> = rest.split('=').map(str::trim).collect();
        // 1 つだけの等式は、定義か、今までどおりの条件
        if rest.contains(|c| LOGIC.contains(c)) {
            let defines = crate::parser::definition_head(rest).is_some();
            return if defines || !rest.contains(['=', '⇒', '⇔', '≠']) { None } else { other() };
        }
        if sides.len() < 2 || sides.len() == 2 && !relation(&sides, own) {
            return None;
        }
    }
    let (mut lines, mut facts) = (Vec::new(), Facts::default());
    for p in &parts {
        if p.contains(|c| LOGIC.contains(c)) || p.contains("@forall") || p.contains("@exists") {
            // f(x)=x² (0≤x≤1) のような定義の行は、そのまま
            return if crate::parser::definition_head(rest).is_some() { None } else { other() };
        }
        if compares(p) {
            let text = p.replace("<=", "<").replace(">=", ">").replace('≤', "<").replace('≥', ">");
            let sign = match text.split_once(['<', '>']) {
                Some((a, b)) if b.trim() == "0" => Some((a.trim().to_string(), text.contains('<'))),
                Some((a, b)) if a.trim() == "0" => Some((b.trim().to_string(), text.contains('>'))),
                _ => None,
            };
            match sign {
                Some(s) if crate::parser::definition_head(&format!("{}=0", s.0)).is_some() => facts.signs.push(s),
                _ => return if crate::parser::definition_head(rest).is_some() { None } else { other() },
            }
            continue;
        }
        let sides: Vec<&str> = p.split('=').map(str::trim).collect();
        if sides.len() < 2 {
            return None;
        }
        if sides.len() == 2 && !relation(&sides, own) {
            lines.push(p.clone());
            continue;
        }
        let last = sides[sides.len() - 1];
        facts.equal.extend(sides[..sides.len() - 1].iter().map(|a| (a.to_string(), last.to_string())));
    }
    Some((lines, facts))
}

fn is_zero(e: &Expr) -> bool {
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    vanish::expr_with(e, &Params::new(), &free).is_ok_and(|(t, asm)| t.is_zero() || matches!(vanish::decide(&t, &asm, &[], &Params::new()), Zero::Always(_)))
}

fn vars(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.sort();
    v.dedup();
    v
}

/// 条件 $f(\pm x+p)=\pm f(\pm x+q)$ なら、関数の名前と、折り返し・平行移動
pub(super) fn turn(l: &Expr, r: &Expr) -> Option<(String, Turn)> {
    let mut list = Vec::new();
    super::any_function::terms(l, false, &mut list);
    super::any_function::terms(r, true, &mut list);
    list.retain(|t| !matches!(t.1, Expr::Num(v) if v == 0.0));
    let [(m, Expr::Apply { name, primes: 0, args: a }), (n, Expr::Apply { name: other, primes: 0, args: b })] = list.as_slice() else { return None };
    let ([a], [b]) = (a.as_slice(), b.as_slice()) else { return None };
    let (va, vb) = (vars(a), vars(b));
    let moving: Vec<&String> = va.iter().filter(|v| MOVING.contains(&v.as_str())).collect();
    let [x] = moving.as_slice() else { return None };
    if name != other || !vb.contains(x) || vb.iter().any(|v| v != *x && MOVING.contains(&v.as_str())) {
        return None;
    }
    use crate::diff::{add, sub};
    let line = |e: &Expr| -> Option<(bool, Expr)> {
        let p = crate::bound::put(e, x, &Expr::Num(0.0));
        let rest = sub(e.clone(), p.clone());
        let own = Expr::Var((*x).clone());
        if is_zero(&sub(rest.clone(), own.clone())) {
            Some((false, p))
        } else {
            is_zero(&add(rest, own)).then_some((true, p))
        }
    };
    let ((back_a, p), (back_b, q)) = (line(a)?, line(b)?);
    let minus = m == n;
    if back_a != back_b {
        let center = add(p, q);
        return Some((name.clone(), Turn::Mirror { center: if is_zero(&center) { Expr::Num(0.0) } else { center }, minus }));
    }
    let period = sub(p, q);
    (!is_zero(&period)).then(|| (name.clone(), Turn::Shift { period, minus }))
}

/// 点での値の等式か（動く文字が無い）
pub(super) fn at_point(l: &Expr, r: &Expr) -> bool {
    let binder = std::cell::Cell::new(false);
    for e in [l, r] {
        e.rewrite(&|x| {
            binder.set(binder.get() || matches!(x, Expr::Binder { .. } | Expr::Prime { .. } | Expr::Index { .. }));
            None
        });
    }
    // f(AB)=f(BA)・f(I_2)=2 の行列の文字は、点ではない
    let matrix = |v: &String| v.starts_with(|c: char| c.is_ascii_uppercase()) || v.starts_with("vec_");
    !binder.get() && !vars(l).iter().chain(&vars(r)).any(matrix) && vars(l).iter().chain(&vars(r)).all(|v| !MOVING.contains(&v.as_str()) && !matches!(v.as_str(), "n" | "k"))
}

/// 対称・周期の条件の行 $f(-x)=-f(x)$ 自身の答え（f を決める行が無いとき）
pub(super) fn symmetry(line: &str, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut rest = line.trim();
    while let Some(r) = rest.strip_prefix("@forall(") {
        let end = crate::views::set_of_sets::matching(&rest["@forall".len()..])?;
        if ranged(&r[..end - 1]) {
            return None;
        }
        rest = r[end..].trim_start();
    }
    if rest.matches('=').count() != 1 {
        return None;
    }
    let names = crate::antiderivatives::general_names(rest);
    let [name] = names.as_slice() else { return None };
    if taken(name) || rest.contains(|c| LOGIC.contains(c) || "<>≤≥,'@".contains(c)) {
        return None;
    }
    let (l, r) = rest.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let read = |t: &str| crate::parser::parse_with(t, &names).ok();
    let (_, turn) = turn(&read(l)?, &read(r)?)?;
    let text = |e: &Expr| {
        let t = vanish::expr_with(e, &Params::new(), &vars(e)).ok()?.0;
        super::show::term_text(&crate::exact::commands::expand(&t))
    };
    let half = |c: &Expr| text(&crate::diff::div(c.clone(), Expr::Num(2.0)));
    let zero = |c: &Expr| matches!(c, Expr::Num(v) if *v == 0.0);
    let f = crate::expand::screen_name(name);
    let what = match &turn {
        Turn::Mirror { center, minus: false } if zero(center) => format!("{f} は偶関数"),
        Turn::Mirror { center, minus: true } if zero(center) => format!("{f} は奇関数"),
        Turn::Mirror { center, minus: false } => format!("{f} のグラフは直線 x = {} について対称", half(center)?),
        Turn::Mirror { center, minus: true } => format!("{f} のグラフは点 ({}, 0) について対称", half(center)?),
        Turn::Shift { period, minus: false } => format!("{f} は周期 {} の周期関数", text(period)?),
        Turn::Shift { period, minus: true } => format!("{f} は、変数を {} 増やすと符号だけが変わる関数", text(period)?),
    };
    Some(super::answer(Answer { kind: format!("条件: {what}。{f} を使うほかの行の真偽は、この条件の下で答えます"), latex: String::new() }))
}

/// 逆関数の名前（`inv_f`）
fn inverse_name(f: &str) -> String {
    format!("inv_{f}")
}

/// もとの関数の名前（逆関数の名前でなければ None）
pub(super) fn original(name: &str) -> Option<&str> {
    name.strip_prefix("inv_")
}

/// 決めていない関数の $f^{-1}(x)$・$(f^{-1})'(x)$ を、1 つの関数の値に。直した文と、（逆関数の名前, もとの名前）
pub(super) fn inverted(text: &str, free: &dyn Fn(&str) -> bool) -> Option<(String, Vec<(String, String)>)> {
    let s = Scan::new(text)?;
    let mut found: Vec<(String, String)> = Vec::new();
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        // f ^ ( - 1 )
        let bracket = usize::from(s.tok(k) == Some(&Tok::LParen));
        let head = k + bracket;
        k += 1;
        let Some(Tok::Var(f)) = s.tok(head) else { continue };
        let minus_one = s.tok(head + 1) == Some(&Tok::Caret) && s.tok(head + 2) == Some(&Tok::LParen) && s.tok(head + 3) == Some(&Tok::Minus) && matches!(s.tok(head + 4), Some(Tok::Num(v)) if *v == 1.0) && s.tok(head + 5) == Some(&Tok::RParen);
        if !minus_one || !GENERAL.contains(&f.as_str()) || !free(f) {
            continue;
        }
        let end = head + 5 + bracket;
        // (f⁻¹) の括弧・値の括弧
        if bracket == 1 && s.tok(end) != Some(&Tok::RParen) || s.tok(s.after_primes(end)) != Some(&Tok::LParen) {
            // 括弧つきで読めなくても、中の f^(-1)(…) は次の回で見る
            continue;
        }
        let name = inverse_name(f);
        out += &s.chars(from, s.start(head - bracket));
        out += &crate::views::written(&name);
        from = s.end(end);
        k = end + 1;
        if !found.iter().any(|x| x.0 == name) {
            found.push((name, f.clone()));
        }
    }
    (!found.is_empty()).then(|| (out + &s.chars(from, s.len()), found))
}

/// 条件を満たす、反例に入れる `k` 番目の関数: 原始関数（文字 `s′` の式）と書き方
pub(super) fn sample(name: &str, k: usize, held: &Held) -> Option<(Expr, String)> {
    let s = || Expr::Var("s′".into());
    let num = |v: f64| Expr::Num(v);
    let call = |f: Func, u: Expr| Expr::Call(f, vec![u]);
    use crate::diff::{add, div, mul, neg, pow, sub};
    // 逆関数の組 f・f⁻¹
    if let Some((_, f)) = held.inverses.iter().find(|x| x.0 == name || x.1 == name) {
        let back = f != name;
        // e^s と ln s、2s+1 と (s−1)/2
        let (own, inverse) = if k % 2 == 0 {
            ((call(Func::Exp, s()), "e^s"), (sub(mul(s(), call(Func::Ln, s())), s()), "ln s"))
        } else {
            ((div(pow(s(), num(4.0)), num(4.0)), "s³"), (mul(num(0.75), pow(s(), div(num(4.0), num(3.0)))), "∛s"))
        };
        let (e, text) = if back { inverse } else { own };
        return Some((e, text.into()));
    }
    let sign = held.signs.iter().find(|x| x.0 == name).map(|x| x.1);
    let (mirror, shift) = (held.mirror(name), held.shift(name));
    if let Some(minus) = sign {
        if mirror.is_some() || shift.is_some() {
            return None;
        }
        let (e, text) = match k % 3 {
            0 => (add(div(pow(s(), num(3.0)), num(3.0)), s()), "s² + 1"),
            1 => (call(Func::Exp, s()), "e^s"),
            _ => (add(div(pow(s(), num(5.0)), num(5.0)), mul(num(2.0), s())), "s⁴ + 2"),
        };
        return Some(if minus { (neg(e), format!("−({text})")) } else { (e, text.into()) });
    }
    if mirror.is_none() && shift.is_none() {
        let power = |k: f64| div(pow(s(), num(k + 1.0)), num(k + 1.0));
        return Some(match k % 4 {
            0 => (power(2.0), "s²".into()),
            1 => (power(3.0), "s³".into()),
            2 => (call(Func::Exp, s()), "e^s".into()),
            _ => (neg(call(Func::Cos, s())), "sin s".into()),
        });
    }
    let shown = |e: &Expr| {
        let t = vanish::expr_with(e, &Params::new(), &vars(e)).ok()?.0;
        super::show::term_text(&crate::exact::commands::expand(&t))
    };
    // 対称の中心からの距離
    let (w, letter) = match mirror {
        Some((c, _)) if !matches!(c, Expr::Num(v) if *v == 0.0) => {
            let half = div(c.clone(), num(2.0));
            (sub(s(), half.clone()), format!("(s − ({}))", shown(&half)?))
        }
        _ => (s(), "s".to_string()),
    };
    let odd = mirror.map(|m| m.1);
    let Some((p, minus)) = shift else {
        let power = |k: f64| div(pow(w.clone(), num(k + 1.0)), num(k + 1.0));
        return Some(match (odd?, k % 3) {
            (false, 0) => (power(2.0), format!("{letter}²")),
            (false, 1) => (add(power(4.0), s()), format!("{letter}⁴ + 1")),
            (false, _) => (call(Func::Sin, w.clone()), format!("cos {letter}")),
            (true, 0) => (power(1.0), letter),
            (true, 1) => (power(3.0), format!("{letter}³")),
            (true, _) => (neg(call(Func::Cos, w.clone())), format!("sin {letter}")),
        });
    };
    // 周期 p なら 2πs/p の倍角、f(x+p)=−f(x) なら πs/p の奇数倍
    let times = if minus { [1.0, 3.0, 1.0][k % 3] } else { [2.0, 4.0, 2.0][k % 3] };
    let rate = div(mul(num(times), Expr::Const(crate::parser::Constant::Pi)), p.clone());
    let angle = mul(rate.clone(), w);
    let text = shown(&rate)?;
    let sine = (div(neg(call(Func::Cos, angle.clone())), rate.clone()), format!("sin({text}·{letter})"));
    let cosine = (div(call(Func::Sin, angle), rate), format!("cos({text}·{letter})"));
    let raised = |(e, t): (Expr, String)| if minus { (e, t) } else { (add(e, s()), format!("1 + {t}")) };
    Some(match odd {
        Some(true) => sine,
        Some(false) => raised(cosine),
        None => {
            let (a, b) = (sine, cosine);
            // sin と cos の重みが同じだと、∫f(x)cos x dx = ∫f(x)sin x dx の反例にならない
            if k % 3 == 2 { raised((add(a.0, mul(num(2.0), b.0)), format!("{} + 2{}", a.1, b.1))) } else { raised((add(a.0, b.0), format!("{} + {}", a.1, b.1))) }
        }
    })
}

/// 文に書く関数の名前（逆関数は、もとの関数の名前で）
pub(super) fn shown(names: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for n in names {
        let n = crate::expand::screen_name(original(n).unwrap_or(n)).to_string();
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out.join("・")
}

/// 公式でなく、関数を決める条件と読む等式の答え
pub(super) fn demand(names: &[String]) -> String {
    let shown = shown(names);
    super::answer(Answer { kind: format!("{shown} への条件です。どんな {shown} でも成り立つ等式ではなく、この等式を満たす {shown} だけで成り立ちます"), latex: String::new() })
}

/// 行列の値の関数でも成り立つかもしれない名前（$A(t)$・$X(t)$）の、積の順を保って比べた両辺。スカラーの公式だけのときは false。
/// 読めない式は None
pub(super) fn keeps_order(l: &Expr, r: &Expr, names: &[String]) -> Option<bool> {
    type Sum = std::collections::BTreeMap<Vec<(String, u8)>, f64>;
    fn plus(a: &mut Sum, b: Sum, times: f64) {
        for (k, v) in b {
            *a.entry(k).or_insert(0.0) += times * v;
        }
    }
    fn times(a: &Sum, b: &Sum) -> Sum {
        let mut out = Sum::new();
        for (p, u) in a {
            for (q, v) in b {
                *out.entry([p.as_slice(), q.as_slice()].concat()).or_insert(0.0) += u * v;
            }
        }
        out
    }
    fn read(e: &Expr, names: &[String]) -> Option<Sum> {
        Some(match e {
            Expr::Num(v) => Sum::from([(Vec::new(), *v)]),
            Expr::Apply { name, primes, args } if names.contains(name) && matches!(args.as_slice(), [Expr::Var(_)]) => Sum::from([(vec![(name.clone(), *primes)], 1.0)]),
            Expr::Neg(a) => times(&Sum::from([(Vec::new(), -1.0)]), &read(a, names)?),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                let mut out = read(a, names)?;
                plus(&mut out, read(b, names)?, if matches!(e, Expr::Bin(BinOp::Add, ..)) { 1.0 } else { -1.0 });
                out
            }
            Expr::Bin(BinOp::Mul, a, b) => times(&read(a, names)?, &read(b, names)?),
            Expr::Bin(BinOp::Pow, a, k) => match &**k {
                Expr::Num(k) if (1.0..=6.0).contains(k) && k.fract() == 0.0 => {
                    let a = read(a, names)?;
                    (1..*k as usize).fold(a.clone(), |p, _| times(&p, &a))
                }
                _ => return None,
            },
            Expr::Binder { op, args, body, .. } if op == "diff" => {
                let n = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if (1.0..=6.0).contains(k) => *k as usize,
                    _ => return None,
                };
                (0..n).fold(read(body, names)?, |t, _| {
                    let mut out = Sum::new();
                    for (word, v) in &t {
                        for k in 0..word.len() {
                            let mut w = word.clone();
                            w[k].1 += 1;
                            *out.entry(w).or_insert(0.0) += v;
                        }
                    }
                    out
                })
            }
            _ => return None,
        })
    }
    let mut gap = read(l, names)?;
    plus(&mut gap, read(r, names)?, -1.0);
    Some(gap.values().all(|v| *v == 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_functions_become_names() {
        let read = |t: &str| inverted(t, &|_| true).map(|x| x.0);
        assert_eq!(read("@diff(x) f^(-1)(x)=((1)/(f'(f^(-1)(x))))").as_deref(), Some("@diff(x) {inv_f}(x)=((1)/(f'({inv_f}(x))))"));
        assert_eq!(read("(g^(-1))'(y)=1").as_deref(), Some("{inv_g}'(y)=1"));
        // 値の括弧の無い f⁻¹ は、1/f かもしれない
        assert_eq!(read("f^(-1)=1/f"), None);
        assert_eq!(read("f(x)^(-1)=1/f(x)"), None);
    }

    #[test]
    fn conditions_are_split_from_definitions() {
        let own = "@int(x,-a,a)(f(x)) =0";
        let lines: Vec<String> = ["@forall(x∈ℝ) f(-x)=-f(x)", "g(x)=f(x)^(2)", "f(a)=0", "f(0)=f(1)=0", "f(x)>0", "f(x)=-f(-x)", "f:ℝ→ℝ"].map(String::from).to_vec();
        let (kept, facts) = split(&lines, own);
        assert_eq!(kept, ["f(-x)=-f(x)", "g(x)=f(x)^(2)", "f:ℝ→ℝ"]);
        assert_eq!(facts.equal.len(), 4);
        assert_eq!(facts.signs, [("f(x)".to_string(), false)]);
        assert!(facts.others.is_empty());
    }
}
