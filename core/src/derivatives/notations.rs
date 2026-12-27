//! 同じ計算の、別の書き方を、もう読める書き方にそろえる段（文字の書き換えだけ）。
//!
//! | 書き方 | 直した形 |
//! |---|---|
//! | 余微分の別の記号 $d^*\omega$・$d^\dagger\omega$ | $\delta\omega$ |
//! | 括弧でくくった演算子 $(d\delta+\delta d)f$・$(d+\delta)^2f$ | $d\delta f+\delta df$ |
//! | $d^2f=0$（$f$ は決めた関数・形式） | $ddf$ |
//! | 積分する箱を直に書いた形式の積分 $\int_{[-1,1]\times[-1,1]}\omega$ | 点の範囲 $(x,y)\in[-1,1]\times[-1,1]$ |
//! | 積分の中の $\langle da,\beta\rangle$・$a\,\delta\beta$（形式から作る数） | その係数の式 |
//! | 円 $x^2+y^2=R^2$ のまわりの $\oint P\,dx$・$\oint Q\,dy$ で、$R$ に極限の文字があるもの | 角 $\theta$ の積分（反時計回り） |
//! | ほとんど至る所の等式の中の導関数 $f'=g$ a.e.・$C'(x)=0$ a.e. | 点を書いた式の微分。カントール関数は、ほとんど至る所で傾き 0 |

use super::{function, taken};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::{unwritten, written};

fn var(s: &Scan, k: usize) -> Option<&str> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now: Option<String> = None;
    for step in [operators, boxes, circles, scalars, almost] {
        if let Some(t) = step(now.as_deref().unwrap_or(line), sheet, notes) {
            now = Some(t);
        }
    }
    Ok(now)
}

/// `k` から始まる、演算子の掛かる 1 つのもの（名前・呼び出し・括弧）の終わりの字句
fn operand(s: &Scan, k: usize) -> Option<usize> {
    match s.tok(k)? {
        Tok::LParen => s.close(k),
        Tok::Var(_) if s.tok(k + 1) == Some(&Tok::LParen) => s.close(k + 1),
        Tok::Var(_) => Some(k),
        _ => None,
    }
}

fn operators(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Option<String> {
    let adjoint = line.contains("d^(∗)") || line.contains("d^(†)");
    let sum = line.contains("{delta}") && line.contains("(d");
    let twice = line.contains("d^(2)");
    let zero = line.contains("dirac");
    if !(adjoint || sum || twice || zero) || sheet.params.contains_key("d") || taken(sheet, "d") || taken(sheet, "delta") || line.contains("@int") {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).filter(|l| l.trim() != line.trim()).collect();
    let book = crate::forms::Book::new(lines, sheet.params);
    let many = |v: &str| function(sheet, v).is_some_and(|(a, r)| a.len() > 1 && !r.trim_start().starts_with('('));
    let form = |v: &str| book.is_form(&written(v));
    // 掛かる相手が、形式か、2 変数以上の関数
    let acts = |k: usize| operand(&s, k).is_some_and(|e| (k..=e).any(|j| var(&s, j).is_some_and(|v| form(v) || many(v))) || book.is_form(&s.chars(s.start(k), s.end(e))));
    let is = |k: usize, v: &str| var(&s, k) == Some(v);
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < n {
        // d^∗
        let star = || (is(k, "d") && s.tok(k + 1) == Some(&Tok::Caret) && s.close(k + 2) == Some(k + 4) && (is(k + 3, "∗") || is(k + 3, "†")) && acts(k + 5)).then(|| ("{delta} ".to_string(), k + 4));
        // d^2 f
        let square = || (is(k, "d") && s.tok(k + 1) == Some(&Tok::Caret) && s.close(k + 2) == Some(k + 4) && matches!(s.tok(k + 3), Some(Tok::Num(2.0))) && s.tok(k + 6) != Some(&Tok::LParen) && !(0..n).any(|j| j != k && is(j, "d")) && acts(k + 5)).then(|| {
            // d(df)
            (format!("d(d{})", s.chars(s.start(k + 5), s.end(k + 5))), k + 5)
        });
        // (dδ+δd)ω・(d+δ)^2ω
        let both = || -> Option<(String, usize)> {
            (s.tok(k) == Some(&Tok::LParen)).then_some(())?;
            let e = s.close(k)?;
            let words: Vec<&Tok> = (k + 1..e).filter_map(|j| s.tok(j)).collect();
            let name = |t: &Tok, v: &str| matches!(t, Tok::Var(w) if w == v);
            let laplace = matches!(&words[..], [a, b, Tok::Plus, c, d] if name(a, "d") && name(b, "delta") && name(c, "delta") && name(d, "d") || name(a, "delta") && name(b, "d") && name(c, "d") && name(d, "delta"));
            let dirac = matches!(&words[..], [a, Tok::Plus, b] if name(a, "d") && name(b, "delta") || name(a, "delta") && name(b, "d")) && s.tok(e + 1) == Some(&Tok::Caret) && s.close(e + 2) == Some(e + 4) && matches!(s.tok(e + 3), Some(Tok::Num(2.0)));
            let at = if laplace { e + 1 } else if dirac { e + 5 } else { return None };
            let to = operand(&s, at).filter(|_| acts(at))?;
            let x = s.chars(s.start(at), s.end(to));
            // 和のまま、前後の係数・符号と混ざらないときだけ
            let alone = matches!(k.checked_sub(1).and_then(|j| s.tok(j)), None | Some(Tok::Rel(_) | Tok::Plus)) && matches!(s.tok(to + 1), None | Some(Tok::Rel(_) | Tok::Plus | Tok::Minus));
            alone.then(|| (format!("d {{delta}} {x}+ {{delta}} d{x}"), to))
        };
        // δ(f)・δ(x^2 dx)（ディラックの δ と同じ字で届く）
        let plain = || (s.tok(k) == Some(&Tok::Func(Func::Dirac)) && s.close(k + 1) == Some(k + 3) && var(&s, k + 2).is_some_and(many)).then(|| (format!("{{delta}} {}", s.chars(s.start(k + 2), s.end(k + 2))), k + 3));
        let Some((text, to)) = star().or_else(square).or_else(both).or_else(plain) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(to);
        k = to + 1;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// `@intset([a,b]×[c,d]; {form})` を、点の範囲を書いた形に
fn boxes(line: &str, _: &Sheet, _: &mut Vec<String>) -> Option<String> {
    let at = line.find("@intset([")?;
    let from = at + "@intset(".len();
    let (set, rest) = line[from..].split_once(';')?;
    if !rest.trim_start().starts_with("{form}") {
        return None;
    }
    let s = Scan::new(set)?;
    let mut sides = Vec::new();
    let mut k = 0;
    loop {
        let e = s.close(k).filter(|_| s.tok(k) == Some(&Tok::LBracket))?;
        let ends = s.arguments(k, e);
        let v = ["x", "y", "z"].get(sides.len())?;
        (ends.len() == 2).then(|| sides.push(format!("{}<={v}<={}", ends[0], ends[1])))?;
        match s.tok(e + 1) {
            None => break,
            Some(Tok::Cross) => k = e + 2,
            _ => return None,
        }
    }
    let point = match sides.len() {
        2 => "(x,y)",
        3 => "(x,y,z)",
        _ => return None,
    };
    Some(format!("{}{point},{};{rest}", &line[..from], sides.join(", ")))
}

/// 積分の中の、形式から作る数 $\langle da,\beta\rangle$・$a\,\delta\beta$ を、係数の式に
fn scalars(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains("@int") || !(line.contains("@dot(") || line.contains("{delta}")) || line.contains("{form}") {
        return None;
    }
    let s = Scan::new(line)?;
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).filter(|l| l.trim() != line.trim()).collect();
    let book = crate::forms::Book::new(lines, sheet.params);
    let done = super::with_definitions(sheet, || {
        let (mut out, mut from, mut k) = (String::new(), 0, 0);
        while k < s.len_tokens() {
            let found = || -> Option<(usize, usize, String)> {
                matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "int" | "intset")).then_some(())?;
                let e = s.close(k + 1)?;
                let to = s.close(e + 1).filter(|_| s.tok(e + 1) == Some(&Tok::LParen))?;
                let body = s.chars(s.end(e + 1), s.start(to));
                // 形式の名前か d の掛かる相手が、⟨ , ⟩ か δ の中にある
                let marked = (e + 2..to).any(|j| match s.tok(j) {
                    Some(Tok::Op(o)) if o == "dot" => s.close(j + 1).is_some_and(|c| s.arguments(j + 1, c).iter().all(|a| book.is_form(a))),
                    Some(Tok::Var(v)) if v == "delta" => var(&s, j + 1).is_some_and(|f| book.is_form(&written(f))),
                    _ => false,
                });
                (marked && !body.contains("@int")).then_some(())?;
                let f = book.read(&body).ok().filter(|f| f.degree == 0 && !f.mixed && !f.tensor)?;
                Some((e + 1, to, f.terms.values().next().cloned().unwrap_or_else(|| "0".into())))
            };
            let Some((a, b, text)) = found() else {
                k += 1;
                continue;
            };
            out.push_str(&s.chars(from, s.start(a)));
            out.push_str(&format!("({text})"));
            from = s.end(b);
            k = b + 1;
        }
        (from > 0).then(|| out + &s.chars(from, s.len()))
    })?;
    for t in book.said() {
        if !notes.contains(&t) {
            notes.push(t);
        }
    }
    let names = s.names().into_iter().filter(|n| taken(sheet, n)).collect();
    crate::textbook::depends(&done, super::reached(names, sheet));
    Some(done)
}

/// 円のまわりの線積分のうち、極限の中で半径の動くもの
fn circles(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains("@lim(") {
        return None;
    }
    let at = line.find("@intset((x,y),x^(2)+y^(2)=")?;
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| s.start(*k) == line[..at].chars().count())?;
    let e = s.close(k + 1)?;
    let eq = (k..e).find(|j| s.tok(*j) == Some(&Tok::Rel(Rel::Eq)))?;
    let semi = (eq..e).find(|j| s.tok(*j) == Some(&Tok::Semi))?;
    // 半径は R^(2) と書いてあるもの
    let r = s.chars(s.end(eq), s.start(semi));
    let r = r.trim().strip_suffix("^(2)")?.trim().to_string();
    let limit = (0..k).find(|j| s.tok(*j) == Some(&Tok::Op("lim".into())))?;
    let v = var(&s, limit + 2)?;
    crate::generic::uses(&r, v).then_some(())?;
    let speed = match s.chars(s.end(semi), s.start(e)).trim() {
        "{d_x}" => format!("(-({r})*sin(theta))"),
        "{d_y}" => format!("(({r})*cos(theta))"),
        _ => return None,
    };
    let to = s.close(e + 1).filter(|_| s.tok(e + 1) == Some(&Tok::LParen))?;
    if taken(sheet, "theta") || sheet.params.contains_key("theta") {
        return None;
    }
    // 中の x・y に、円の上の点を入れる
    let (mut body, mut from) = (String::new(), s.start(e + 1));
    for j in e + 1..to {
        let new = match var(&s, j) {
            Some("x") => format!("(({r})*cos(theta))"),
            Some("y") => format!("(({r})*sin(theta))"),
            Some(f) if function(sheet, f).is_some() && s.tok(j + 1) != Some(&Tok::LParen) => return None,
            _ => continue,
        };
        body.push_str(&s.chars(from, s.start(j)));
        body.push_str(&new);
        from = s.end(j);
    }
    body.push_str(&s.chars(from, s.end(to)));
    notes.push(format!("円のまわりの積分は、反時計回りの角 θ（x = {0} cos θ、y = {0} sin θ）で計算しました", unwritten(&r)));
    Some(format!("{}@int(theta,0,2pi)({body}*{speed}){}", s.chars(0, s.start(k)), s.chars(s.end(to), s.len())))
}

/// a.e. の行の導関数。点を書かない $f'$ と、カントール関数の入った関数の $f'(x)$、文字 $t$ の行
fn almost(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let at = ["a.e.", "ほとんど至る所", "almost everywhere"].iter().find_map(|m| line.find(m))?;
    let (claim, mark) = line.split_at(at);
    if !claim.contains('\'') || claim.contains('→') || claim.contains("@tends") {
        return None;
    }
    let (body, tail) = claim.strip_suffix('(').map_or((claim, ""), |c| (c, "("));
    let s = Scan::new(body)?;
    let one = |v: &str| function(sheet, v).filter(|f| f.0.len() == 1 && !f.1.trim_start().starts_with('(') || f.0.len() == 1 && Scan::new(&f.1).is_some_and(|s| s.close(0) != Some(s.len_tokens().saturating_sub(1)) || s.arguments(0, s.len_tokens() - 1).len() == 1));
    // 動く文字は x にそろえる
    let time = crate::generic::uses(body, "t") && !crate::generic::uses(body, "x") && !sheet.params.contains_key("t") && !taken(sheet, "t");
    let (mut out, mut from, mut changed) = (String::new(), 0, false);
    let mut k = 0;
    while k < s.len_tokens() {
        let Some(v) = var(&s, k) else {
            k += 1;
            continue;
        };
        if v == "t" && time {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(" x ");
            from = s.end(k);
            changed = true;
            k += 1;
            continue;
        }
        let Some((args, right)) = one(v) else {
            k += 1;
            continue;
        };
        let next = s.after_primes(k);
        let primes = next - k - 1;
        let call = (s.tok(next) == Some(&Tok::LParen)).then(|| s.close(next)).flatten();
        let (inner, to) = match call {
            Some(e) => (s.chars(s.end(next), s.start(e)), e),
            None => ("x".to_string(), next - 1),
        };
        let inner = if time && inner.trim() == "t" { "x".to_string() } else { inner };
        let singular = primes == 1 && right.contains("cantor") && inner.trim() == "x";
        if call.is_some() && !singular {
            k += 1;
            continue;
        }
        let text = if singular {
            let Some(t) = flat(&right, &unwritten(&args[0]), notes) else {
                k += 1;
                continue;
            };
            t
        } else {
            format!("{}{}({inner})", written(v), "'".repeat(primes))
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(to);
        changed = true;
        k = to + 1;
    }
    changed.then(|| format!("{}{}{tail}{mark}", out, s.chars(from, s.len())))
}

/// カントール関数の入った式の、ほとんど至る所での導関数: `cantor(…)` を定数と見て微分する
/// （増える所は長さ 0 の集合なので、中身がなめらかな式なら、ほとんど至る所で傾き 0）
fn flat(right: &str, letter: &str, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(right)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Func(Func::Cantor))) {
            let e = s.close(k + 1)?;
            let inner = s.chars(s.end(k + 1), s.start(e));
            // 中身は、文字そのものか、その 1 次式
            Scan::new(&inner)?.names().iter().all(|n| n == letter).then_some(())?;
            (!inner.contains(['^', '@', '/']) && !["abs", "sin", "cos"].iter().any(|f| inner.contains(f))).then_some(())?;
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!(" cantor({})", rename(&inner, letter, "x")?));
            from = s.end(e);
            k = e + 1;
            continue;
        }
        if var(&s, k) == Some(letter) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(" {moving} ");
            from = s.end(k);
        }
        k += 1;
    }
    out.push_str(&s.chars(from, s.len()));
    notes.push("カントール関数は、長さ 0 の集合を除いて傾き 0 です".into());
    if !out.contains("{moving}") {
        return Some("0".into());
    }
    Some(format!("(@at(@diff({{moving}}) ({out}),{{moving}},x))"))
}

fn rename(text: &str, from: &str, to: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut at) = (String::new(), 0);
    for k in s.uses(from).collect::<Vec<_>>() {
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&format!(" {to} "));
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}
