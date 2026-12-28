//! 行列・ベクトル・写像・曲線について、教科書の言葉で書いた文を、定義の式に直す。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $A$ は対称行列・交代行列・直交行列・べき等行列 | $A^{\mathsf T}=A$・$A^{\mathsf T}=-A$・$A^{\mathsf T}A=I$・$A^2=A$ |
//! | $A$ は正定値・半正定値・負定値 | $A\succ0$・$A\succeq0$・$A\prec0$ |
//! | $A$ は対角化可能（$\mathbb R$・$\mathbb C$ 上で） | `{diagonalizable}(A)`（[`crate::views::diagonalizable`]） |
//! | $\lambda$ は $A$ の固有値 | $\det(A-\lambda I)=0$ |
//! | $v$ は $A$ の固有ベクトル | $v\ne0$ で、$Av$ と $v$ が 1 次従属 |
//! | $a,b,c$ は一次独立・一次従属 | $\dim\operatorname{span}\{a,b,c\}=3$・$<3$ |
//! | $T$ は単射・全射・全単射（引数が 2 つ以上の写像） | $\forall p,q\ (T(p)=T(q)\Rightarrow p=q)$・$\forall q\,\exists p\ T(p)=q$ |
//! | $a\parallel b$（成分が数のベクトル） | $\operatorname{rank}(a\ b)\le1$ |
//! | $\frac{\partial(x,y)}{\partial(u,v)}$（$x(u,v)=\dots$ の行） | 分子の $x$・$y$ を、その式に |
//! | $S_u\times S_v$（$S(u,v)=\dots$ の行） | $\frac{\partial S}{\partial u}\times\frac{\partial S}{\partial v}$ |
//! | $d(A,B)$（$d$ を決めていない、成分が数の 2 点） | $\lVert A-B\rVert$ |
//! | $\exists P\in GL_n(\mathbb R),\ P^{-1}AP=B$ | `{similar}(A,B)`（同じファイル） |
//! | $\kappa(t)$・$\tau(t)$（曲線の行が 1 つ） | $\frac{\lVert r'\times r''\rVert}{\lVert r'\rVert^3}$・$\frac{(r'\times r'')\cdot r'''}{\lVert r'\times r''\rVert^2}$ |
//! | $[T]_B^C$（$T$ は写像、$B$・$C$ は基底） | $[T]_{C\leftarrow B}$ |
//! | $f^{-1}(p)$（$f$ は 1 次の写像） | $J^{-1}(p-f(0))$ |
//!
//! 「でない」「ではない」「できない」は否定。$\iff$・$\Rightarrow$・$\land$ でつないだ文は、つないだ所ごとに直す。
//! 名前を行で決めていないもの（$A$ が行列の行でない・$\kappa$ をほかで決めた）は、今までどおり

use super::{Read, Sheet};
use crate::diff;
use crate::generic::body::Scan;
use crate::parser::{Expr, Tok};
use crate::views::written;

const JOINS: &[char] = &['⇔', '⇒', '∧', '∨'];

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains('は') || line.contains('が') {
        if let Some(new) = sentences(line, sheet)? {
            return Ok(Some(new));
        }
    }
    if let Some(new) = (line.starts_with('{') && line.contains('=')).then(|| own_name(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    if let Some(new) = line.contains('∥').then(|| parallel(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    if let Some(new) = line.contains("^(-1)").then(|| conjugate(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    if line.contains("kappa") || line.contains("tau") {
        return bends(line, sheet, notes);
    }
    if let Some(new) = line.contains("@evaldiff(").then(|| between(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    if let Some(new) = (line.contains("@jacobianof((") && line.contains('=')).then(|| coordinates(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    // 分割の幅 Δu_i と並べた S_u は、代表点での値（リーマン和の行の読み）
    if let Some(new) = (line.contains("_(") && !line.contains("@lap")).then(|| subscripts(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    if let Some(new) = line.contains("d(").then(|| apart(line, sheet)).flatten() {
        return Ok(Some(new));
    }
    if line.contains("^(-1)(") {
        return Ok(inverses(line, sheet, notes));
    }
    Ok(None)
}

// ---------------------------------------------------------------------------
// 行から分かること
// ---------------------------------------------------------------------------

/// 名前 `n` を `n=…` で決めた行の右辺
fn value<'a>(sheet: &'a Sheet, n: &str) -> Option<&'a str> {
    sheet.others.iter().chain(&sheet.lines).find_map(|l| {
        let (h, r) = l.split_once('=')?;
        (h.trim() == written(n) || h.trim() == n).then(|| r.trim())
    })
}

/// 行列の名前か（右辺が `⟦…⟧` か、行列の名前を使う式）
fn is_matrix(sheet: &Sheet, n: &str, depth: usize) -> bool {
    let Some(r) = value(sheet, n) else { return false };
    if r.contains(['⦃', '∣', '⇔', '→']) || depth > 6 {
        return false;
    }
    r.contains('⟦') || Scan::new(r).is_some_and(|s| s.names().iter().any(|m| m != n && is_matrix(sheet, m, depth + 1)))
}

/// 行列の式か（中の名前のどれかが行列で、集合・関係の記号が無い）
fn matrix_text(sheet: &Sheet, t: &str) -> bool {
    !t.contains(['=', '<', '>', '∈', '⦃', '∣', ',']) && (t.starts_with('⟦') || Scan::new(t).is_some_and(|s| s.names().iter().any(|m| is_matrix(sheet, m, 0))))
}

/// 組 `(1,2,3)`・縦ベクトル `⟦1;2;3⟧` の成分
fn tuple(text: &str) -> Option<Vec<String>> {
    let t = text.trim();
    if let Some(inner) = t.strip_prefix('⟦').and_then(|t| t.strip_suffix('⟧')) {
        return (!inner.contains([',', '⟦'])).then(|| inner.split(';').map(|c| c.trim().to_string()).collect());
    }
    let s = Scan::new(t)?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0)? + 1 == s.len_tokens()).then(|| s.arguments(0, s.len_tokens() - 1)).filter(|v| v.len() >= 2)
}

/// ベクトルの名前か組の成分（成分が全部、名前の無い数の式のとき）
fn numbers(sheet: &Sheet, text: &str) -> Option<Vec<String>> {
    let t = text.trim();
    let v = tuple(t).or_else(|| tuple(value(sheet, t.trim_matches(['{', '}']))?))?;
    v.iter().all(|c| Scan::new(c).is_some_and(|s| s.names().is_empty())).then_some(v)
}

/// 写像の行 `T(x,y)=(…)` の、引数と値の成分
fn map<'a>(sheet: &'a Sheet, n: &str) -> Option<(&'a [String], Vec<String>)> {
    let (args, body) = sheet.functions().get(n)?;
    Some((args, tuple(body).unwrap_or_else(|| vec![body.clone()])))
}

fn all(n: usize) -> String {
    vec!["[-∞,∞]"; n].join("×")
}

// ---------------------------------------------------------------------------
// 「〜は〜である」
// ---------------------------------------------------------------------------

/// つなぐ記号の所で切って、文ごとに直す
fn sentences(line: &str, sheet: &Sheet) -> Read {
    let (mut out, mut from, mut depth, mut changed) = (String::new(), 0, 0i32, false);
    let mut parts = Vec::new();
    for (k, c) in line.char_indices() {
        match c {
            '(' | '[' | '⟦' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⟧' | '⦄' | '}' => depth -= 1,
            c if depth == 0 && JOINS.contains(&c) => {
                parts.push((&line[from..k], Some(c)));
                from = k + c.len_utf8();
            }
            _ => {}
        }
    }
    parts.push((&line[from..], None));
    let alone = parts.len() == 1;
    for (text, join) in parts {
        match sentence(text.trim(), sheet, alone)? {
            Some(t) => {
                changed = true;
                out += &if alone { t } else { format!("({t})") };
            }
            None => out += text,
        }
        out.extend(join);
    }
    Ok(changed.then_some(out))
}

/// 言葉の終わり（「である」「でない」など）を取った形と、否定か
fn ending(word: &str) -> (String, bool) {
    let w: String = word.chars().filter(|c| !c.is_whitespace()).collect();
    for (tail, no) in [("ではない", true), ("でない", true), ("である", false), ("です", false), ("だ", false)] {
        if let Some(t) = w.strip_suffix(tail) {
            return (t.into(), no);
        }
    }
    (w, false)
}

fn sentence(text: &str, sheet: &Sheet, alone: bool) -> Read {
    let Some((left, right)) = text.split_once('は').or_else(|| text.split_once('が')) else { return Ok(None) };
    let (subject, (word, mut no)) = (left.trim(), ending(right));
    if subject.is_empty() {
        return Ok(None);
    }
    let signed = |t: String, no: bool| Some(if no { format!("¬({t})") } else { t });
    // λ は A の固有値・v は A の固有ベクトル
    if let Some((of, what)) = word.split_once('の').filter(|w| matches!(w.1, "固有値" | "固有ベクトル")) {
        if !matrix_text(sheet, of) {
            return Ok(None);
        }
        if what == "固有値" {
            return Ok(Some(format!("@det(({of})-({subject})I){}0", if no { "≠" } else { "=" })));
        }
        return Ok(signed(format!("({subject}≠0)∧(@rank(⟦({of}){subject},{subject}⟧)<=1)"), no));
    }
    // 対角化できる（数の範囲を書いてもよい）
    let mut over = "";
    let mut bare = word.as_str();
    for (mark, name) in [("ℝ上で", "real"), ("ℂ上で", "complex"), ("[-∞,∞]上で", "real"), ("実数の範囲で", "real"), ("複素数の範囲で", "complex")] {
        if let Some(t) = bare.strip_prefix(mark) {
            (bare, over) = (t, name);
        }
    }
    if let "対角化可能" | "対角化できる" | "対角化できない" | "対角化不可能" = bare {
        if !matrix_text(sheet, subject) {
            return Ok(None);
        }
        no ^= matches!(bare, "対角化できない" | "対角化不可能");
        if alone {
            let word = format!("{}{over}", if no { "no" } else { "" });
            return Ok(Some(if word.is_empty() { format!("{{diagonalizable}}({subject})") } else { format!("{{diagonalizable}}({subject},{word})") }));
        }
        return Ok(part_of_statement(subject, over, sheet)?.and_then(|t| signed(t, no)));
    }
    let named = word.ends_with("行列");
    let kind = word.strip_suffix("行列").unwrap_or(&word);
    let formula = match kind {
        "対称" => format!("({subject})^(T)={subject}"),
        "交代" | "反対称" | "歪対称" => format!("({subject})^(T)=-({subject})"),
        "直交" => format!("(({subject})^(T)({subject})=I)∧(({subject})({subject})^(T)=I)"),
        "べき等" | "冪等" | "巾等" => format!("({subject})^(2)={subject}"),
        "正定値" | "正定値対称" => format!("{subject}≻0"),
        "半正定値" | "非負定値" => format!("{subject}≽0"),
        "負定値" => format!("{subject}≺0"),
        _ => String::new(),
    };
    if !formula.is_empty() {
        // 「R は対称」は、関係のことかもしれない
        return Ok(if matrix_text(sheet, subject) && (named || !kind.ends_with("対称") || !sheet.functions().contains_key(subject)) { signed(formula, no) } else { None });
    }
    match word.as_str() {
        "一次独立" | "線形独立" | "線型独立" | "1次独立" | "一次従属" | "線形従属" | "線型従属" | "1次従属" => {
            let inner = subject.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).unwrap_or(subject);
            let items = match Scan::new(&format!("({inner})")) {
                Some(s) if s.close(0) == Some(s.len_tokens() - 1) => s.arguments(0, s.len_tokens() - 1),
                _ => return Ok(None),
            };
            let sizes: Vec<Option<usize>> = items.iter().map(|i| tuple(i).or_else(|| tuple(value(sheet, i.trim())?)).map(|v| v.len())).collect();
            if sizes.iter().any(|n| n.is_none() || *n != sizes[0]) {
                return Ok(None);
            }
            let free = !word.ends_with("従属");
            Ok(signed(format!("@dim(@span({})){}{}", items.join(","), if free { "=" } else { "<" }, items.len()), no))
        }
        "単射" | "全射" | "全単射" => {
            let Some((args, value)) = map(sheet, subject).filter(|m| m.0.len() >= 2) else { return Ok(None) };
            let (from, to) = (all(args.len()), all(value.len()));
            let one = format!("@forall(p∈{from}) @forall(q∈{from}) {subject}(p)={subject}(q)⇒p=q");
            let onto = format!("@forall(q∈{to}) @exists(p∈{from}) {subject}(p)=q");
            // 1 次の写像の全単射は、値の成分の数が同じなら単射と同じこと
            let text = match word.as_str() {
                "単射" => one,
                "全射" => onto,
                _ if args.len() == value.len() && affine(args, &value).is_some() => one,
                _ => return Ok(None),
            };
            Ok(signed(text, no))
        }
        _ => Ok(None),
    }
}

/// つないだ文の一部の「A は対角化可能」: その真偽を、A の行を使う文で
fn part_of_statement(subject: &str, over: &str, sheet: &Sheet) -> Read {
    let e = match crate::parser::parse(subject) {
        Ok(e) => e,
        Err(_) => return Ok(None),
    };
    let found = crate::expand::isolated(|| {
        let _defs = crate::expand::install(crate::expand::Defs::parse(&sheet.others.join("\n"), sheet.params));
        crate::views::diagonalizable::of(&e, sheet.params)
    })?;
    match found.and_then(|a| a.holds(over)) {
        Some(true) => Ok(Some(format!("@rank({subject})>=0"))),
        Some(false) => Ok(Some(format!("@rank({subject})<0"))),
        None => Err(format!("{subject} が対角化できるかを決められません（実数でない固有値があれば、ℝ 上・ℂ 上のどちらかを書いてください）")),
    }
}

// ---------------------------------------------------------------------------
// 記号
// ---------------------------------------------------------------------------

/// $\exists P\in GL_n(\mathbb R),\ P^{-1}AP=B$（$B=P^{-1}AP$ も）だけの行は、相似かどうか。中の P を 1 つずつ探さずに決まる
fn conjugate(line: &str, sheet: &Sheet) -> Option<String> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = t.strip_prefix("@exists(")?;
    let (head, rest) = rest.split_at(crate::views::set_of_sets::matching(&format!("({rest}"))? - 1);
    let (p, space) = head.split_once('∈')?;
    let field = space.strip_prefix("M_")?.split_once('(')?.1;
    let body = rest.strip_prefix(')')?.strip_prefix(&format!("(@det{p}≠0)∧")).or_else(|| rest.strip_prefix(')')?.strip_prefix(&format!("(@det({p})≠0)∧")))?;
    let body = if body.starts_with('(') && crate::views::set_of_sets::matching(body) == Some(body.len() - 1) { &body[1..body.len() - 1] } else { body };
    if !matches!(field, "ℝ)" | "ℂ)") || body.contains(['∧', '∨', '⇒', '⇔', '∈']) {
        return None;
    }
    let (l, r) = body.split_once('=')?;
    let inner = |s: &str| s.strip_prefix(&format!("{p}^(-1)"))?.strip_suffix(p).map(str::to_string);
    let (a, b) = inner(l).map(|a| (a, r.to_string())).or_else(|| Some((inner(r)?, l.to_string())))?;
    let free = |s: &str| matrix_text(sheet, s) && Scan::new(s).is_some_and(|x| !x.names().iter().any(|n| n == p));
    (free(&a) && (b.starts_with('⟦') || free(&b)) && !b.contains('=')).then(|| format!("{{similar}}({a},{b})"))
}

/// 成分が数のベクトルの平行
fn parallel(line: &str, sheet: &Sheet) -> Option<String> {
    let (a, b) = line.split_once('∥')?;
    let (a, b) = (a.trim(), b.trim());
    let same = numbers(sheet, a)?.len() == numbers(sheet, b)?.len();
    same.then(|| format!("@rank(⟦{a},{b}⟧)<=1"))
}

/// 曲線の曲率 $\kappa(t)$ と捩率 $\tau(t)$
fn bends(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let functions = sheet.functions();
    let own = |n: &str| functions.contains_key(n) || sheet.params.contains_key(n) || value(sheet, n).is_some();
    let calls: Vec<(usize, usize, bool)> = (0..s.len_tokens())
        .filter_map(|k| {
            let Some(Tok::Var(n)) = s.tok(k) else { return None };
            let twist = match n.as_str() {
                "kappa" => false,
                "tau" => true,
                _ => return None,
            };
            (s.tok(k + 1) == Some(&Tok::LParen) && !own(n)).then_some(())?;
            Some((k, s.close(k + 1)?, twist))
        })
        .collect();
    if calls.is_empty() {
        return Ok(None);
    }
    let mut curves: Vec<(&String, usize)> = functions.iter().filter(|(_, (a, _))| a.len() == 1).filter_map(|(n, (_, b))| Some((n, tuple(b)?.len()))).filter(|c| (2..=3).contains(&c.1)).collect();
    curves.sort();
    let (name, dims) = match curves.as_slice() {
        [] => return Ok(None),
        [one] => *one,
        _ => return Err(format!("どの曲線の曲率・捩率かが決まりません（{}）。曲線の行を 1 つにするか、定義の式で書いてください", curves.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join("・"))),
    };
    let r = written(name);
    let (mut out, mut from) = (String::new(), 0);
    for (k, end, twist) in calls {
        // κ(A) は、行列の条件数
        if matrix_text(sheet, &s.chars(s.end(k + 1), s.start(end))) {
            continue;
        }
        // κ(τ(t)) のような入れ子は、外だけ
        if s.start(k) < from {
            continue;
        }
        let at = s.chars(s.end(k + 1), s.start(end));
        let turn = format!("{r}'({at})×{r}''({at})");
        let new = match (twist, dims) {
            (true, 2) => return Err("捩率 τ は、空間の曲線（3 成分）で使います".into()),
            (true, _) => format!("((({turn})·({r}'''({at})))/((@norm({turn}))^(2)))"),
            (false, 2) => format!("((abs(@det({r}'({at}),{r}''({at}))))/((@norm({r}'({at})))^(3)))"),
            (false, _) => format!("((@norm({turn}))/((@norm({r}'({at})))^(3)))"),
        };
        let said = if twist { format!("τ は、曲線 {r} の捩率 (r′×r″)·r‴/‖r′×r″‖² と読みました") } else { format!("κ は、曲線 {r} の曲率 ‖r′×r″‖/‖r′‖³ と読みました") };
        if !notes.contains(&said) {
            notes.push(said);
        }
        out += &s.chars(from, s.start(k));
        out += &new;
        from = s.end(end);
    }
    Ok(Some(out + &s.chars(from, s.len())))
}

/// $\frac{\partial(x,y)}{\partial(u,v)}$ の、座標の名前の関数 $x(u,v)=\dots$ を、その式に（$x$・$y$ が座標の文字のままだと、右辺の u・v を座標の式と比べてしまう）
fn coordinates(line: &str, sheet: &Sheet) -> Option<String> {
    let at = line.find("@jacobianof((")? + "@jacobianof(".len();
    let end = at + crate::views::set_of_sets::matching(&line[at..])?;
    let after = &line[end + 1..];
    let by: Vec<&str> = after.strip_prefix(',')?.split(')').next()?.split(',').map(str::trim).collect();
    let s = Scan::new(&line[at..=end])?;
    let parts: Vec<String> = s.arguments(0, s.len_tokens() - 1).iter().map(|c| {
        let c = c.trim();
        let (args, body) = sheet.functions().get(c).filter(|_| matches!(c, "x" | "y" | "z"))?;
        (args.len() == by.len() && args.iter().zip(&by).all(|(a, b)| written(a) == *b || a == b)).then(|| format!("({body})"))
    }).collect::<Option<_>>()?;
    Some(format!("{}({}){after}", &line[..at], parts.join(",")))
}

/// 命令の値の主張 `{adj}(A)=⟦…⟧`（$A$ はほかの行で決めた）は、adj の定義ではない。画面は読む行も一覧に入れて渡すので、そのままだと
/// 自分の右辺を adj の値と読んで、どんな行列でも「真」になる。左辺を括弧でくくって、定義の形でなくする
fn own_name(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let Some(Tok::Var(name)) = s.tok(0) else { return None };
    if s.tok(1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(1).filter(|e| s.tok(e + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq)))?;
    let args = s.arguments(1, end);
    let known = |a: &String| Scan::new(a.trim()).is_some_and(|t| t.len_tokens() == 1) && value(sheet, a.trim()).is_some();
    let command = crate::views::has(name) && args.iter().all(known);
    // λ({conv}(A,B,C))=6 の λ は長さ・面積
    let area = name == "lambda" && line[..line.find('=')?].contains("{conv}");
    (command || area).then(|| format!("({}){}", s.chars(0, s.end(end)), s.chars(s.end(end), s.len())))
}

/// 媒介変数の面 $S(u,v)$ の、引数を略した $S_u$・$S_{uv}$ を $\frac{\partial S}{\partial u}$ に（座標の $f_x$ と、点での値 $S_u(1,0)$ は、今までの道）
fn subscripts(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(n)), Some(Tok::Sub)) = (s.tok(k), s.tok(k + 1)) else { continue };
        let Some((args, _)) = sheet.functions().get(n).filter(|f| f.0.len() >= 2) else { continue };
        let Some(end) = s.close(k + 2) else { continue };
        let by: String = s.chars(s.end(k + 2), s.start(end)).chars().filter(|c| !c.is_whitespace()).collect();
        let own = !by.is_empty() && by.chars().all(|c| !matches!(c, 'x' | 'y' | 'z') && args.iter().any(|a| *a == c.to_string()));
        if !own || matches!(s.tok(end + 1), Some(Tok::LParen | Tok::Prime)) {
            continue;
        }
        out += &s.chars(from, s.start(k));
        out += &format!("({}{}({}))", by.chars().map(|c| format!("@diff({c}) ")).collect::<String>(), written(n), args.join(","));
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 決めていない $d(A,B)$ で、$A$・$B$ が成分が数の点なら、2 点の距離
fn apart(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(n)) if n == "d") || s.tok(k + 1) != Some(&Tok::LParen) || value(sheet, "d").is_some() {
            continue;
        }
        let end = s.close(k + 1)?;
        let parts = s.arguments(k + 1, end);
        // 引数が決めた点でない行 d(p,q)=…・d((a,b),(c,e))=… は、d の定義（d(A,B)=5 は違う）
        let set = |t: &str| value(sheet, t.trim()).is_some_and(|r| r.starts_with('⦃'));
        let defines = |l: &String| Scan::new(l).is_some_and(|t| {
            let call = matches!(t.tok(0), Some(Tok::Var(n)) if n == "d") && t.tok(1) == Some(&Tok::LParen);
            call && t.close(1).is_some_and(|e| t.tok(e + 1).is_some() && t.arguments(1, e).iter().any(|a| numbers(sheet, a).is_none() && !set(a)))
        });
        if sheet.lines.iter().any(defines) {
            continue;
        }
        let [a, b] = parts.as_slice() else { continue };
        // 集合までの距離 d(p,H)（この行 d(p,H)=3 も一覧にあるので、d の定義と読まれないように）
        if set(b) && (set(a) || numbers(sheet, a).is_some()) {
            out += &s.chars(from, s.start(k));
            out += &format!("@dist({},{})", a.trim(), b.trim());
            from = s.end(end);
            continue;
        }
        if numbers(sheet, a).zip(numbers(sheet, b)).is_none_or(|(p, q)| p.len() != q.len()) {
            continue;
        }
        out += &s.chars(from, s.start(k));
        out += &format!("@norm(({})-({}))", a.trim(), b.trim());
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 基底を並べた行 `B=((1,1),(0,1))` か
fn is_basis(sheet: &Sheet, n: &str) -> bool {
    value(sheet, n.trim()).and_then(tuple).is_some_and(|v| v.iter().all(|c| tuple(c).is_some()))
}

/// $[T]_B^C$（字の形は $[F]_a^b=F(b)-F(a)$ と同じ）
fn between(line: &str, sheet: &Sheet) -> Option<String> {
    let at = line.find("@evaldiff(")?;
    let open = at + "@evaldiff".len();
    let end = open + crate::views::set_of_sets::matching(&line[open..])?;
    let s = Scan::new(&line[open..=end])?;
    let parts = s.arguments(0, s.len_tokens() - 1);
    let [t, b, c] = parts.as_slice() else { return None };
    let t = t.trim();
    if !is_basis(sheet, b) || !is_basis(sheet, c) {
        return None;
    }
    // [I]_B^C は、基底の変換 C⁻¹B
    if t == "I" && value(sheet, "I").is_none() {
        let side = |n: &str| value(sheet, n.trim()).and_then(tuple).map(|v| format!("⟦{}⟧", v.join(",")));
        return Some(format!("{}(({})^(-1){}){}", &line[..at], side(c)?, side(b)?, &line[end + 1..]));
    }
    // 列 T(b_j) を、C の座標で
    map(sheet, t)?;
    let side = |n: &str| value(sheet, n.trim()).and_then(tuple);
    let images: Vec<String> = side(b)?.iter().map(|v| tuple(v).map(|c| format!("{t}({})", c.join(",")))).collect::<Option<_>>()?;
    Some(format!("{}((⟦{}⟧)^(-1)⟦{}⟧){}", &line[..at], side(c)?.join(","), images.join(","), &line[end + 1..]))
}

/// 引数の 1 次式だけの写像か。そうなら、成分の式
fn affine(args: &[String], value: &[String]) -> Option<Vec<Expr>> {
    let parts: Vec<Expr> = value.iter().map(|c| crate::parser::parse(c).ok()).collect::<Option<_>>()?;
    let flat = parts.iter().all(|e| {
        args.iter().all(|v| diff::diff(e, v).ok().is_some_and(|d| args.iter().all(|w| diff::diff(&d, w).ok() == Some(Expr::Num(0.0)))))
    });
    flat.then_some(parts)
}

/// 1 次の写像の逆写像の値 $f^{-1}(p)$
fn inverses(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let mut found = || -> Option<(usize, String)> {
            let Some(Tok::Var(n)) = s.tok(k) else { return None };
            if s.tok(k + 1) != Some(&Tok::Caret) || s.close(k + 2)? != k + 5 || s.chars(s.start(k + 2), s.end(k + 5)) != "(-1)" || s.tok(k + 6) != Some(&Tok::LParen) {
                return None;
            }
            let (args, value) = map(sheet, n).filter(|m| m.0.len() >= 2 && m.0.len() == m.1.len())?;
            affine(args, &value)?;
            let end = s.close(k + 6)?;
            let given = s.arguments(k + 6, end);
            let point = if given.len() == args.len() { format!("({})", given.join(",")) } else if let [p] = given.as_slice() { format!("({p})") } else { return None };
            let f = written(n);
            let unit = |j: Option<usize>| (0..args.len()).map(|i| if j == Some(i) { "1" } else { "0" }).collect::<Vec<_>>().join(",");
            let columns = (0..args.len()).map(|j| format!("{f}({})-{f}({})", unit(Some(j)), unit(None))).collect::<Vec<_>>().join(",");
            notes_once(notes, format!("{f} は 1 次の写像なので、{f}⁻¹(p) は {f}(q) = p の解 q"));
            Some((end + 1, format!("((⟦{columns}⟧)^(-1)({point}-{f}({})))", unit(None))))
        };
        let Some((end, text)) = found() else {
            k += 1;
            continue;
        };
        out += &s.chars(from, s.start(k));
        out += &text;
        from = s.end(end - 1);
        k = end;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

fn notes_once(notes: &mut Vec<String>, text: String) {
    if !notes.contains(&text) {
        notes.push(text);
    }
}
