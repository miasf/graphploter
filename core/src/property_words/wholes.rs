//! 一覧で決めた関数・数列・集合・群・環の、全体についての言葉（数式キーボードの「論理・定義」の言葉の段から入る文）。
//!
//! | 言葉 | 書き直し先 |
//! |---|---|
//! | $f$ は定数・上に有界・下に有界（数列 $a_n$ も） | $\forall a,b\ f(a)=f(b)$・$\exists t\,\forall a\ f(a)\le t$ |
//! | $f$ は微分可能（実数の全体で） | 式の組み立てから（[`smooth`]）。$\lvert u\rvert$ の折れうる点 $u=0$ は、差の商の左右の極限で 1 つずつ |
//! | $A$ は有限集合・無限集合 | 整数の集合は有界か、多項式の条件で決めた実数の集合は区間を含むか |
//! | $G$ は群・有限群・アーベル群・巡回群（$G=(\mathbb Z/6\mathbb Z,\times)$ など、演算を決めた組） | 結合法則・単位元・逆元（・交換法則）の文 |
//! | $R$ は環・可換環（$\mathbb Z/n\mathbb Z$・$M_n$・$\mathbb N$） | 教科書で決まっているもの |
//!
//! 決めていない名前の文（「$G$ は群」を条件にする行など）は、触らない（ほかの段が、条件として読む）。

use super::*;
use crate::functions::Func;
use crate::parser::BinOp;

/// 決まった真偽。⇒・∀ の中の文なら、いつも真（偽）の式にして、ほかの部分は今までの道が調べる（理由は注に）
fn told(sheet: &mut Sheet, truth: bool, why: &str) -> Text {
    if sheet.whole {
        return sheet.verdict(truth, why).map(Some);
    }
    sheet.note(why);
    Ok(Some(if truth { "0=0" } else { "0=1" }.into()))
}

/// 決められないとき: 1 行がその文だけなら、そう言う。ほかの文とつないだ行は、今までの道に任せる
fn undecided(sheet: &Sheet, why: String) -> Text {
    if sheet.whole { Err(why) } else { Ok(None) }
}

pub(super) fn read(sheet: &mut Sheet, s: &Said) -> Text {
    // 「A は有限集合 ⇒ B は有限集合」を、1 つの文と取り違えない
    if s.subject.contains(['⇒', '⇔', '∧', '∨', '¬', 'は', 'が']) || s.subject.contains("@forall") || s.subject.contains("@exists") {
        return Ok(None);
    }
    for f in [sequences, functions, sizes, groups, rings] {
        if let Some(x) = f(sheet, s)? {
            return Ok(Some(x));
        }
    }
    Ok(None)
}

/// 定数・上に有界・下に有界
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Constant,
    Above,
    Below,
}

fn shape(s: &Said) -> Option<Shape> {
    if is(&s.word, &["定数", "定数関数", "一定", "constant"]) {
        return Some(Shape::Constant);
    }
    [(Shape::Above, ["上に有界", "boundedabove"]), (Shape::Below, ["下に有界", "boundedbelow"])].into_iter().find(|(_, w)| is(&s.word, w)).map(|x| x.0)
}

/// 番号で決めた数列 `a_(n)` の文。番号は 1 から（$a_0$ の行があれば 0 から）
fn sequences(sheet: &mut Sheet, s: &Said) -> Text {
    let Some(kind) = shape(s) else { return Ok(None) };
    let t = tight(unlabelled(s.subject));
    let t = t.strip_prefix("@fracpart(").and_then(|x| x.strip_suffix(')')).unwrap_or(&t);
    let Some((head, n)) = t.strip_suffix(')').and_then(|x| x.rsplit_once("_(")) else { return Ok(None) };
    if name_of(head).is_none() || n.chars().count() != 1 || !n.chars().all(char::is_alphabetic) {
        return Ok(None);
    }
    let heads: Vec<String> = sheet.page.lines.iter().filter_map(|l| l.split_once('=')).map(|(h, _)| tight(h)).collect();
    if !heads.iter().any(|h| h.strip_prefix(head).is_some_and(|r| r.starts_with("_(") && r.ends_with(')') && r.contains(|c: char| c.is_ascii_lowercase()))) {
        return Ok(None);
    }
    let zero = heads.iter().any(|h| *h == format!("{head}_0") || *h == format!("{head}_(0)")) || sheet.page.params.contains_key(&format!("{head}0"));
    let all = format!("@forall({n}∈{}) ", if zero { "ℤ∩[0,∞)" } else { "ℕ" });
    let m = sheet.fresh(&["t", "s", "u", "c"], 1, &[n])?.remove(0);
    let (text, by) = match kind {
        Shape::Constant => (format!("{all}{head}_({n})={head}_({n}+1)"), format!("∀{n} {head}_{n} = {head}_({n}+1)")),
        Shape::Above => (format!("@exists({m}) {all}{head}_({n})<={m}"), format!("∃{m} ∀{n} {head}_{n} ≦ {m}")),
        Shape::Below => (format!("@exists({m}) {all}{head}_({n})>={m}"), format!("∃{m} ∀{n} {head}_{n} ≧ {m}")),
    };
    sheet.by(by);
    Ok(Some(text))
}

/// 決めた関数 `f(x)=…` の文
fn functions(sheet: &mut Sheet, s: &Said) -> Text {
    let t = unlabelled(s.subject);
    let Some(name) = name_of(t.split_once('(').map_or(t, |(f, _)| f)) else { return Ok(None) };
    let Some((args, body)) = sheet.page.function(&name) else { return Ok(None) };
    // 宣言 f: X → Y のある関数は、始域が ℝ とは限らない
    let arrow = |l: &String| l.split_once(':').is_some_and(|(f, r)| r.contains('→') && name_of(f).as_deref() == Some(&name));
    if name.ends_with('_') || sheet.page.lines.iter().any(arrow) {
        return Ok(None);
    }
    let (f, shown) = (crate::views::written(&name), show(&crate::views::written(&name)));
    let expanded = |body: &str| {
        let read = sheet.page.with(body, |t| {
            let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
            crate::expand::expand(&e, sheet.page.params)
        });
        read.ok()
    };
    if let Some(kind) = shape(s) {
        // 1 変数の多項式の上・下の有界は、最高次の項で決まる（3 次の多項式では、∃ の文を今の道が決められない）
        if let (Shape::Above | Shape::Below, [x]) = (kind, args.as_slice()) {
            if let Some(p) = expanded(&body).and_then(|e| polynomial(&e, x)) {
                let degree = p.iter().rposition(|c| *c != 0.0).unwrap_or(0);
                let up = p.get(degree).is_some_and(|c| *c > 0.0);
                let holds = degree == 0 || degree % 2 == 0 && up == (kind == Shape::Below);
                let why = match degree {
                    0 => "値がいつも同じです".to_string(),
                    _ => format!("最高次の項は {degree} 次で、係数は{}です。{x} → ∞ と {x} → −∞ での値の向きから決まります", if up { "正" } else { "負" }),
                };
                return told(sheet, holds, &why);
            }
        }
        let v = sheet.fresh(&["a", "b", "c", "d", "p", "q", "s", "t", "u", "v"], 2 * args.len() + 1, &[])?;
        let (one, rest) = v.split_at(args.len());
        let (two, m) = (&rest[..args.len()], &rest[args.len()]);
        let all = |v: &[String]| v.iter().map(|x| format!("@forall({x}) ")).collect::<String>();
        let at = |v: &[String]| format!("{f}({})", v.join(","));
        let face = |v: &[String]| format!("{shown}({})", v.join(", "));
        let (text, by) = match kind {
            Shape::Constant => (format!("{}{}{}={}", all(one), all(two), at(one), at(two)), format!("∀{}, {} {} = {}", one.join(", "), two.join(", "), face(one), face(two))),
            Shape::Above => (format!("@exists({m}) {}{}<={m}", all(one), at(one)), format!("∃{m} ∀{} {} ≦ {m}", one.join(", "), face(one))),
            Shape::Below => (format!("@exists({m}) {}{}>={m}", all(one), at(one)), format!("∃{m} ∀{} {} ≧ {m}", one.join(", "), face(one))),
        };
        sheet.by(by);
        return Ok(Some(text));
    }
    // 開区間の上の微分可能: 折れうる点のうち、区間に入るものだけを調べる
    let (range, said) = match s.word.split_once("で微分可能") {
        Some((r, "")) => match open_interval(r) {
            Some(ends) => (Some(ends), "微分可能"),
            None => (None, s.word.as_str()),
        },
        _ => (None, s.word.as_str()),
    };
    let word = ["ℝで", "実数全体で", "実数の全体で", "すべての点で", "どの点でも"].iter().find_map(|h| said.strip_prefix(h)).unwrap_or(said);
    let ([x], true) = (args.as_slice(), is(word, &["微分可能", "微分可能な関数", "differentiable"])) else { return Ok(None) };
    let why = format!("{shown} がどの点でも微分可能かは、この式の形ではまだ決められません。1 点で調べるには「{shown} は {x} = 1 で微分可能」のように書いてください");
    let Some(kinks) = expanded(&body).and_then(|e| smooth(&e, x)) else { return undecided(sheet, why) };
    let mut smoothed = Vec::new();
    for (at, c) in kinks {
        if range.is_some_and(|(lo, hi)| at <= lo || at >= hi) {
            continue;
        }
        let Some((truth, why)) = crate::complex_rows::differentiable(&sheet.page, &name, &c) else { return undecided(sheet, why) };
        if !truth {
            return told(sheet, false, &format!("{x} = {c} で微分できません。{why}"));
        }
        smoothed.push(c);
    }
    let why = if smoothed.is_empty() {
        "どの点でも微分できる関数の、和・差・積・合成です".to_string()
    } else {
        format!("折れるかもしれない点 {x} = {} でも微分でき、ほかの点では、微分できる関数の和・差・積・合成です", smoothed.join(", "))
    };
    told(sheet, true, &why)
}

/// 零点の値と、式の中に書く形
type Zero = (f64, String);

/// 端が数か ±∞ の開区間 `(0,1)`・`(-∞,2)`
fn open_interval(t: &str) -> Option<(f64, f64)> {
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    let [lo, hi] = split(inner, |c| c == ',')[..] else { return None };
    let end = |t: &str| match t {
        "∞" => Some(f64::INFINITY),
        "-∞" => Some(f64::NEG_INFINITY),
        t => t.parse::<f64>().ok(),
    };
    let (lo, hi) = (end(lo)?, end(hi)?);
    (lo < hi).then_some((lo, hi))
}

/// 実数の全体で微分できる部品だけでできた式なら、$\lvert u\rvert$ が折れうる点（$u=0$ の解）の並び。決められなければ None
fn smooth(e: &Expr, x: &str) -> Option<Vec<Zero>> {
    let join = |a: Vec<Zero>, b: Vec<Zero>| {
        let mut out = a;
        b.into_iter().for_each(|c| if !out.contains(&c) { out.push(c) });
        out
    };
    if !e.uses_var(x) {
        // x の無い式は、値のある定数のときだけ（文字はスライダーか定数）
        return matches!(e, Expr::Num(_) | Expr::Const(_)).then(Vec::new).or_else(|| match e {
            Expr::Neg(a) => smooth(a, x),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => Some(join(smooth(a, x)?, smooth(b, x)?)),
            Expr::Bin(BinOp::Div, a, b) if matches!(**b, Expr::Num(v) if v != 0.0) => smooth(a, x),
            Expr::Bin(BinOp::Pow, a, b) if matches!((&**a, &**b), (Expr::Num(p), Expr::Num(_)) if *p > 0.0) => Some(Vec::new()),
            _ => None,
        });
    }
    match e {
        Expr::Var(_) => Some(Vec::new()),
        Expr::Neg(a) => smooth(a, x),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => Some(join(smooth(a, x)?, smooth(b, x)?)),
        Expr::Bin(BinOp::Div, a, b) if matches!(**b, Expr::Num(v) if v != 0.0) => smooth(a, x),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (a, Expr::Num(n)) if *n >= 1.0 && n.fract() == 0.0 => smooth(a, x),
            (Expr::Num(p), b) if *p > 0.0 => smooth(b, x),
            (Expr::Const(c), b) if matches!(c, crate::parser::Constant::E | crate::parser::Constant::Pi) => smooth(b, x),
            _ => None,
        },
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, v) => match v.as_slice() {
            [a] => smooth(a, x),
            _ => None,
        },
        Expr::Call(Func::Abs, v) => {
            let [u] = v.as_slice() else { return None };
            Some(join(smooth(u, x)?, zeros(&polynomial(u, x)?)?))
        }
        _ => None,
    }
}

/// x の多項式の係数（低い次数から。小さい整数・2 進の分数だけなので、計算は正確）
fn polynomial(e: &Expr, x: &str) -> Option<Vec<f64>> {
    let sum = |a: Vec<f64>, b: Vec<f64>, k: f64| (0..a.len().max(b.len())).map(|i| a.get(i).unwrap_or(&0.0) + k * b.get(i).unwrap_or(&0.0)).collect::<Vec<f64>>();
    let times = |a: &[f64], b: &[f64]| {
        let mut out = vec![0.0; a.len() + b.len() - 1];
        a.iter().enumerate().for_each(|(i, p)| b.iter().enumerate().for_each(|(j, q)| out[i + j] += p * q));
        out
    };
    let out = match e {
        Expr::Num(v) => vec![*v],
        Expr::Var(v) if v == x => vec![0.0, 1.0],
        Expr::Neg(a) => sum(vec![], polynomial(a, x)?, -1.0),
        Expr::Bin(BinOp::Add, a, b) => sum(polynomial(a, x)?, polynomial(b, x)?, 1.0),
        Expr::Bin(BinOp::Sub, a, b) => sum(polynomial(a, x)?, polynomial(b, x)?, -1.0),
        Expr::Bin(BinOp::Mul, a, b) => times(&polynomial(a, x)?, &polynomial(b, x)?),
        Expr::Bin(BinOp::Pow, a, b) => match **b {
            Expr::Num(n) if (1.0..=4.0).contains(&n) && n.fract() == 0.0 => {
                let p = polynomial(a, x)?;
                (1..n as usize).fold(p.clone(), |q, _| times(&q, &p))
            }
            _ => return None,
        },
        _ => return None,
    };
    // 2 進の分数で書けて、桁の落ちない大きさ
    out.iter().all(|v| (v * 64.0).fract() == 0.0 && v.abs() < 1e6).then_some(out)
}

/// 2 次までの多項式の実数の零点。有理数で書けるものだけ（書けない零点があれば None）
fn zeros(p: &[f64]) -> Option<Vec<Zero>> {
    let at = |i: usize| p.get(i).copied().unwrap_or(0.0);
    if p.iter().skip(3).any(|v| *v != 0.0) {
        return None;
    }
    let (c, b, a) = (at(0), at(1), at(2));
    let fraction = |p: f64, q: f64| -> Option<Zero> {
        // 係数は 64 分の整数なので、分子・分母をそろえて約分する
        let (mut m, mut n) = ((p * 4096.0) as i64, (q * 4096.0) as i64);
        if m as f64 != p * 4096.0 || n as f64 != q * 4096.0 || n == 0 {
            return None;
        }
        let (mut g, mut h) = (m.abs(), n.abs());
        while h != 0 {
            (g, h) = (h, g % h);
        }
        (m, n) = (m / g.max(1) * n.signum(), n.abs() / g.max(1));
        Some((m as f64 / n as f64, if n == 1 { m.to_string() } else { format!("(({m})/({n}))") }))
    };
    if a == 0.0 {
        return if b == 0.0 { (c != 0.0).then(Vec::new) } else { Some(vec![fraction(-c, b)?]) };
    }
    let d = b * b - 4.0 * a * c;
    if d < 0.0 {
        return Some(Vec::new());
    }
    let r = d.sqrt();
    if r * r != d || (r * 64.0).fract() != 0.0 {
        return None;
    }
    let (p, q) = (fraction(-b - r, 2.0 * a)?, fraction(-b + r, 2.0 * a)?);
    Some(if p == q { vec![p] } else { vec![p, q] })
}

/// 条件が、文字 v の多項式（係数は数）の等式・不等式の組み合わせだけか
fn polynomial_condition(cond: &str, v: &str) -> bool {
    let t = tight(cond).replace(&format!("({v}∈ℝ)∧"), "").replace(&format!("{v}∈ℝ,"), "");
    let chars: Vec<char> = t.chars().collect();
    let fits = |k: usize, c: char| match c {
        '^' | '/' => {
            // べきは数、割る数は 0 でない整数だけ
            let rest: String = chars[k + 1..].iter().collect();
            let inner = rest.strip_prefix('(').and_then(|r| r.split_once(')')).map(|x| x.0);
            inner.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && (c == '^' || n.trim_start_matches('0') != ""))
        }
        c if c.is_alphabetic() => v.chars().eq([c]),
        c => c.is_ascii_digit() || "+-*().,=<>≠∧∨¬".contains(c),
    };
    chars.iter().enumerate().all(|(k, c)| fits(k, *c)) && t.contains(['=', '<', '>', '≠'])
}

/// 有限集合・無限集合
fn sizes(sheet: &mut Sheet, s: &Said) -> Text {
    let finite = if is(&s.word, &["有限集合", "有限", "finite"]) {
        true
    } else if is(&s.word, &["無限集合", "無限", "infinite"]) {
        false
    } else {
        return Ok(None);
    };
    let subject = unlabelled(s.subject);
    // ℕ・ℝ のような決まった集合は、行が無くても
    let Some(value) = (match name_of(subject).filter(|_| !matches!(subject, "∅" | "ℕ" | "ℤ" | "ℚ" | "ℝ" | "ℂ")) {
        Some(n) => sheet.row(&n),
        None => Some(bare(subject).to_string()),
    }) else {
        return Ok(None);
    };
    let set = name_of(subject).map_or_else(|| value.clone(), |n| crate::views::written(&n));
    let t = tight(&value);
    let known = |truth: bool, why: &str, sheet: &mut Sheet| told(sheet, truth == finite, why);
    match t.as_str() {
        "∅" => return known(true, "元が 1 つも無い集合です", sheet),
        "ℕ" | "ℤ" | "ℚ" | "ℝ" | "ℂ" => return known(false, "どの自然数 n についても、違う元が n 個より多くあります", sheet),
        _ => {}
    }
    if let Some((point, cond)) = crate::views::set_of_sets::braced(&t).and_then(|i| i.split_once('∣')) {
        let parts: Vec<&str> = split(cond, |c| c == '∧').into_iter().map(bare).collect();
        if crate::views::unbounded::cardinals::primes(point.trim(), &parts) {
            return known(false, "素数は無限個あります（有限個なら、全部の積に 1 を足した数の素因数が、新しい素数になります）", sheet);
        }
    }
    let why = format!("{} が有限集合かは、この書き方ではまだ決められません（整数の集合・区間・多項式の条件で決めた実数の集合なら答えます）", show(subject));
    let interval = |t: &str| -> Option<(String, String)> {
        let inner = t.strip_prefix(['[', '('])?.strip_suffix([']', ')'])?;
        let v = split(inner, |c| c == ',');
        (v.len() == 2).then(|| (v[0].to_string(), v[1].to_string()))
    };
    // 端の順で決まる（[2,2] は 1 点・(3,1) は空）
    let between = |(lo, hi): (String, String), sheet: &mut Sheet| {
        if lo.contains('∞') || hi.contains('∞') {
            return told(sheet, !finite, "限りなく続く区間です");
        }
        sheet.by("長さのある区間は無限集合、端が同じ区間は 1 点か空");
        let text = format!("({hi})<=({lo})");
        Ok(Some(if finite { text } else { format!("¬({text})") }))
    };
    if let Some(ends) = interval(&t).filter(|_| !t.contains('⦃')) {
        return between(ends, sheet);
    }
    let contains = |sheet: &mut Sheet, avoid: &[&str]| -> Result<String, String> {
        let l = sheet.fresh(&["a", "b", "c", "s", "t", "u"], 3, avoid)?;
        let (a, b, m) = (&l[0], &l[1], &l[2]);
        let text = format!("@exists({a}) @exists({b}) ({a}<{b}∧(@forall({m}) ({a}<{m}∧{m}<{b}⇒{m}∈{set})))");
        Ok(if finite { format!("¬({text})") } else { text })
    };
    // 区間と、元を並べた集合の合併
    let pieces = split(&t, |c| c == '∪');
    if pieces.len() > 1 {
        let plain = |p: &str| interval(p).is_some_and(|(lo, hi)| !lo.contains('⦃') && !hi.contains('⦃')) || braced(p).is_some_and(|i| !i.contains(['∣', '…', '⋯']));
        if !pieces.iter().all(|p| plain(p)) {
            return undecided(sheet, why);
        }
        sheet.by("区間と有限個の点の合併は、長さのある区間を含むとき無限集合");
        return contains(sheet, &[]).map(Some);
    }
    let Some(inner) = braced(&value).map(str::trim) else { return if t.contains(['⦃', '∩', '∖']) { undecided(sheet, why) } else { Ok(None) } };
    // 四元数・複素数の集合は、ほかの段（textbook/hypercomplex/logic.rs など）が答える
    if ["ℍ", "{vec_H}", "ℂ"].iter().any(|w| inner.contains(w)) {
        return Ok(None);
    }
    let Some((head, cond)) = inner.split_once('∣') else {
        return if inner.contains(['…', '⋯']) { Ok(None) } else { known(true, "元を並べた集合です", sheet) };
    };
    let Some(v) = name_of(head) else {
        // 整数で番号を付けた像 ⦃2n∣n∈ℕ⦄: 元を数える
        let indexed = tight(cond);
        if !["∈ℕ", "∈ℤ"].iter().any(|w| indexed.ends_with(w)) || indexed.contains(['∧', ',']) {
            return undecided(sheet, why);
        }
        sheet.by("違う元の個数が有限か");
        return Ok(Some(format!("abs({set}){}∞", if finite { "<" } else { "=" })));
    };
    let c = tight(cond);
    if let Some(ends) = c.strip_prefix(&format!("{v}∈(")).and_then(|r| r.strip_suffix(')')).and_then(|r| interval(r)) {
        return between(ends, sheet);
    }
    let whole = [format!("({v}∈ℤ)∧"), format!("({v}∈ℕ)∧"), format!("{v}∈ℤ,"), format!("{v}∈ℕ,")].iter().any(|h| c.starts_with(h));
    if whole {
        let l = sheet.fresh(&["t", "s", "u", "a", "b"], 2, &[&v])?;
        sheet.by(format!("整数の集合は、∃{0} ∀{1} ∈ {2} |{1}| ≦ {0} のとき有限", l[0], l[1], show(subject)));
        let text = format!("@exists({0}) @forall({1}∈{set}) abs({1})<={0}", l[0], l[1]);
        return Ok(Some(if finite { text } else { format!("¬({text})") }));
    }
    if !polynomial_condition(cond, &v) {
        return undecided(sheet, why);
    }
    sheet.by("多項式の条件で決まる数の集合は、長さのある区間を含むとき無限集合、含まないとき有限個の点");
    contains(sheet, &[&v]).map(Some)
}

/// 余りの環 `ℤ/nℤ` の n
fn residues(t: &str) -> Option<u64> {
    t.strip_prefix("ℤ/")?.strip_suffix('ℤ')?.trim_matches(['(', ')']).parse().ok().filter(|n| *n > 0)
}

/// 有限の群の名前（$S_n$・$A_n$・$D_n$・$Q_8$・$\mathbb Z/n\mathbb Z$ と、その直積）か
fn finite_group(t: &str) -> bool {
    let one = |t: &str| {
        let numbered = |h: &str| t.strip_prefix(h).is_some_and(|n| n.trim_matches(['(', ')']).parse::<u64>().is_ok_and(|n| n > 0));
        residues(t).is_some() || ["S_", "A_", "D_"].iter().any(|h| numbered(h)) || t == "Q_8"
    };
    split(t, |c| c == '×').iter().all(|p| one(p.trim()))
}

fn groups(sheet: &mut Sheet, s: &Said) -> Text {
    let commutative = is(&s.word, &["アーベル群", "可換群", "有限アーベル群"]);
    let cyclic = is(&s.word, &["巡回群", "有限巡回群"]);
    let finite = s.word.starts_with("有限");
    if !(commutative || cyclic || is(&s.word, &["群", "有限群"])) {
        return Ok(None);
    }
    let subject = unlabelled(s.subject);
    let Some(value) = (match name_of(subject) {
        Some(n) if sheet.row(&n).is_some() => sheet.row(&n),
        _ => Some(subject.to_string()),
    }) else {
        return Ok(None);
    };
    let t = tight(&value);
    if finite_group(&t) {
        // 交換法則と生成元は、群の行の段（groups.rs）が調べる
        return if commutative || cyclic { Ok(None) } else { told(sheet, true, "有限の群です") };
    }
    // 組 (台, 演算)。sheet.row は外側の括弧を外すので、名前の行はカンマの並びで届く
    let inner = t.strip_prefix('(').and_then(|x| x.strip_suffix(')')).unwrap_or(&t);
    let [set, sign] = split(inner, |c| c == ',')[..] else { return Ok(None) };
    let (set, sign) = (set.trim(), sign.trim());
    let product = matches!(sign, "×" | "*" | "·");
    let say = |truth: bool, why: String, sheet: &mut Sheet| told(sheet, truth, &why);
    if let (Some(n), true) = (residues(set), sign == "+") {
        return say(true, format!("{n} で割った余りの足し算は群で、1 が生成します（交換法則も成り立ちます）"), sheet);
    }
    if let (Some(n), true) = (residues(set), product) {
        return if n == 1 { say(true, "元が 1 つだけの群です".into(), sheet) } else { say(false, "0 に何を掛けても 1 にならないので、0 に逆元がありません".into(), sheet) };
    }
    if ["ℕ", "ℤ", "ℚ", "ℝ", "ℂ"].contains(&set) && (product || sign == "+") {
        return match (set, product) {
            ("ℕ", false) => say(false, "1 に足して単位元になる元がありません".into(), sheet),
            ("ℕ" | "ℤ", true) => say(false, "2 に掛けて 1 になる元がありません".into(), sheet),
            (_, true) => say(false, "0 に掛けて 1 になる元がありません".into(), sheet),
            _ if finite => say(false, "元が限りなくあります".into(), sheet),
            ("ℤ", _) => say(true, "足し算の群です（0 が単位元、−a が a の逆元。1 が生成します）".into(), sheet),
            _ if cyclic => say(false, "1 つの元の整数倍では、その半分の元を作れません".into(), sheet),
            _ => say(true, "足し算の群です（0 が単位元、−a が a の逆元。交換法則も成り立ちます）".into(), sheet),
        };
    }
    // 元を並べた台と、自分で決めた演算: 法則の文に
    let Some(g) = name_of(subject).filter(|_| set.starts_with('⦃') && !set.contains(['∣', '…', '⋯']) && !cyclic) else { return Ok(None) };
    let l = sheet.fresh(&["a", "b", "c", "u", "v", "w"], 4, &[&value])?;
    let (a, b, c, u) = (&l[0], &l[1], &l[2], &l[3]);
    let g = crate::views::written(&g);
    let op = format!("⋆_({g})");
    let all = |v: &str| format!("@forall({v}∈{g}) ");
    let mut laws = vec![
        format!("{}{}{}({a}{op}{b}){op}{c}={a}{op}({b}{op}{c})", all(a), all(b), all(c)),
        format!("@exists({u}∈{g}) {}@exists({b}∈{g}) ({u}{op}{a}={a}∧{a}{op}{u}={a}∧{a}{op}{b}={u}∧{b}{op}{a}={u})", all(a)),
    ];
    if commutative {
        laws.push(format!("{}{}{a}{op}{b}={b}{op}{a}", all(a), all(b)));
    }
    sheet.by(format!("結合法則・単位元と逆元{}", if commutative { "・交換法則" } else { "" }));
    Ok(Some(laws.iter().map(|l| format!("({l})")).collect::<Vec<_>>().join("∧")))
}

fn rings(sheet: &mut Sheet, s: &Said) -> Text {
    let commutative = is(&s.word, &["可換環"]);
    if !(commutative || is(&s.word, &["環", "単位的環"])) {
        return Ok(None);
    }
    let subject = unlabelled(s.subject);
    let value = name_of(subject).and_then(|n| sheet.row(&n)).unwrap_or_else(|| subject.to_string());
    let t = tight(&value);
    let inner = t.strip_prefix('(').and_then(|x| x.strip_suffix(')')).unwrap_or(&t);
    let parts = split(inner, |c| c == ',');
    let set = match parts[..] {
        [set] => set,
        [set, "+", "×" | "*" | "·"] => set,
        _ => return Ok(None),
    };
    if residues(set).is_some() {
        return told(sheet, true, "余りの和と積は、環の決まりと積の交換法則を満たします");
    }
    if set == "ℕ" {
        return told(sheet, false, "1 に足して 0 になる元がありません");
    }
    let size = set.strip_prefix("M_").and_then(|r| r.split_once('(')).and_then(|(n, k)| Some((n.parse::<u32>().ok()?, k.strip_suffix(')')?)));
    match size {
        Some((n, "ℝ" | "ℂ" | "ℚ" | "ℤ")) if n > 0 => {
            if commutative && n > 1 {
                return told(sheet, false, "E₁₂E₂₁ = E₁₁ と E₂₁E₁₂ = E₂₂ が違います");
            }
            told(sheet, true, "行列の和と積は、環の決まりを満たします")
        }
        _ => Ok(None),
    }
}

/// 文の中の、点 $A$・$B$ からできたベクトル $\overrightarrow{AB}$ を $B-A$ に（$\overrightarrow{AB}$ を自分で決めていれば、そちら）
pub(super) fn joined(sheet: &Sheet, line: &str) -> Option<String> {
    // 平行・垂直の文は、formulas.rs が読む
    if !line.contains("{vec_") || !line.contains(['=', '<', '>', '≠']) || line.contains(['∥', '⟂']) {
        return None;
    }
    let (mut out, mut rest, mut changed) = (String::new(), line, false);
    while let Some(k) = rest.find("{vec_") {
        let end = k + rest[k..].find('}')? + 1;
        let name = &rest[k..end];
        out += &rest[..k];
        // 行の初めの {vec_AB}=… は、決める行かもしれない
        let head = out.trim().is_empty() && rest[end..].trim_start().starts_with('=');
        let placed = sheet.placed(name);
        if head || placed == name.trim() {
            out += name;
        } else {
            out += &placed;
            changed = true;
        }
        rest = &rest[end..];
    }
    // 垂直は、内積の等式に（`textbook/figures.rs` の段は、もう通り過ぎている）
    changed.then(|| out + rest).map(|t| if t.contains('⟂') { crate::textbook::figures::signs(t) } else { t })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeros_of_small_polynomials() {
        assert_eq!(zeros(&[-3.0, 2.0]), Some(vec![(1.5, "((3)/(2))".into())]));
        assert_eq!(zeros(&[-4.0, 0.0, 1.0]), Some(vec![(-2.0, "-2".into()), (2.0, "2".into())]));
        assert_eq!(zeros(&[1.0, 2.0, 1.0]), Some(vec![(-1.0, "-1".into())]));
        assert_eq!(zeros(&[1.0, 0.0, 1.0]), Some(vec![]));
        // √2 は有理数で書けない
        assert_eq!(zeros(&[-2.0, 0.0, 1.0]), None);
        assert_eq!(zeros(&[0.0, 1.0, 0.0, 1.0]), None);
    }

    #[test]
    fn open_intervals_with_numbers() {
        assert_eq!(open_interval("(0,1.5)"), Some((0.0, 1.5)));
        assert_eq!(open_interval("(-∞,2)"), Some((f64::NEG_INFINITY, 2.0)));
        for t in ["[0,1]", "(1,0)", "(a,1)", "(0,1]", "x=1"] {
            assert_eq!(open_interval(t), None, "{t}");
        }
    }

    #[test]
    fn conditions_with_polynomials_only() {
        assert!(polynomial_condition("(x∈ℝ)∧(x^(2)<10)", "x"));
        assert!(polynomial_condition("x^(3)-((1)/(2))x>=1", "x"));
        for t in ["sin x=0", "x^(x)<2", "((1)/(x))<2", "x<a", "x∈ℚ"] {
            assert!(!polynomial_condition(t, "x"), "{t}");
        }
    }

    #[test]
    fn names_of_finite_groups() {
        assert!(finite_group("S_3") && finite_group("ℤ/2ℤ×ℤ/2ℤ") && finite_group("D_(4)"));
        assert!(!finite_group("ℤ") && !finite_group("S_n") && !finite_group("(ℤ/6ℤ,×)"));
    }
}
