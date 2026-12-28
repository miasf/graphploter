//! 変位の場 $u(x,y)=\dots$ の成分の偏微分と、その行列。小さいひずみ $\frac12(\nabla u+\nabla u^{\mathsf T})$・
//! $\varepsilon_{ij}=\frac12\left(\frac{\partial u_i}{\partial x_j}+\frac{\partial u_j}{\partial x_i}\right)$・変形勾配 $F=I+J_u$ を、定義の式のまま読む
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | `((∂u_(i))/(∂x_(j)))`・`((∂u_1)/(∂y))`・`@diff(i) u_(j)`・`@diff(y) u_1` | `@slope(u,i,j,成分の数,引数の数)`（$\partial u_i/\partial x_j$） |
//! | 式の中の `@grad u`・`@grad u^(T)`・`( @grad u)^(T)` | `J_(u)^(T)`・`J_(u)` |
//!
//! $\nabla u$ の (i, j) 成分は、今までの $\nabla u(1,2)$ と同じく $\partial_iu_j$（$J_u$ の転置）。$x$ で変わる行列に名前だけの左辺 `{varepsilon}=…`
//! が付いていれば、`{varepsilon}(x,y)=…` に直す（$\varepsilon(1,2)$ が点での値になる）

use crate::eval::Params;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::generic::Scan;
use crate::parser::{Constant, Expr, Rel, Tok};

/// $\partial u_i/\partial x_j$ の命令
pub(crate) const SLOPE: &str = "slope";

/// 引数から、番号（1 始まり）
fn index(x: &mut Expander, e: &Expr) -> Result<usize, String> {
    match x.scalar(e)? {
        Expr::Num(v) if v >= 1.0 && v.fract() == 0.0 => Ok(v as usize),
        _ => Err("偏微分 ∂uᵢ/∂xⱼ の番号 i, j は、1 以上の整数にしてください".into()),
    }
}

/// `@slope(u,i,j,…)`: ヤコビ行列 $J_u$ の (i, j) 成分
pub(crate) fn slope(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [f, i, j, ..] = args else { return Err("偏微分 ∂uᵢ/∂xⱼ の書き方が違います".into()) };
    let (i, j) = (index(x, i)?, index(x, j)?);
    let Val::S(m) = crate::views::jacobian::jacobian(x, &whole(f, args))? else { return Err("偏微分 ∂uᵢ/∂xⱼ の u は、値がベクトルの関数にしてください".into()) };
    let m = Mat::of(&m).ok_or("偏微分 ∂uᵢ/∂xⱼ の u は、値がベクトルの関数にしてください")?;
    if i > m.rows || j > m.cols {
        return Err(format!("∂uᵢ/∂xⱼ の番号は、i が 1 から {}、j が 1 から {} までです（({i}, {j}) です）", m.rows, m.cols));
    }
    Ok(Val::S(m.at(i - 1, j - 1).clone()))
}

/// ヤコビ行列の引数 [u, 点の成分…]（6 つ目からが点。無ければ u の引数の文字のまま）
pub(crate) fn whole(f: &Expr, args: &[Expr]) -> Vec<Expr> {
    std::iter::once(f).chain(args.iter().skip(5)).cloned().collect()
}

pub(super) fn letter(t: Option<&Tok>) -> Option<String> {
    match t? {
        Tok::Var(v) => Some(v.clone()),
        // ψ の字句は、関数の名前
        Tok::Func(crate::functions::Func::Digamma) => Some("psi".into()),
        Tok::Const(Constant::I) => Some("i".into()),
        _ => None,
    }
}

/// 番号の文字 `v` が `@slope(u,v,…)` の番号なら、その個数
pub(crate) fn slope_extent(v: &str, s: &Scan, a: usize, b: usize) -> Option<usize> {
    (a..b).filter(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == SLOPE)).find_map(|k| {
        let list = s.arguments(k + 1, s.close(k + 1)?);
        let at = [1, 2].into_iter().find(|i| list.get(*i).is_some_and(|t| t.trim() == v))?;
        list.get(at + 2)?.trim().parse().ok()
    })
}

/// 値がベクトルの関数の行 1 つ
struct Field {
    name: String,
    args: Vec<String>,
    /// 成分の数
    parts: usize,
}

fn fields(lines: &[String], params: &Params) -> Vec<Field> {
    let mut out: Vec<Field> = Vec::new();
    for l in lines {
        let Some((head, right)) = l.split_once('=') else { continue };
        let Some((name, args)) = crate::parser::definition_head(&format!("{head}=0")).filter(|h| (2..=3).contains(&h.1.len())) else { continue };
        if params.contains_key(&name) || out.iter().any(|f| f.name == name) {
            continue;
        }
        let Some(s) = Scan::new(right) else { continue };
        // 組で書いた値は、そのまま数える。式で書いた値 (F-I)(x,y) は、大きさを求める
        let whole = s.tok(0) == Some(&Tok::LParen) && s.close(0) == s.len_tokens().checked_sub(1);
        let listed = if whole { s.arguments(0, s.len_tokens() - 1).len() } else { 1 };
        let parts = if listed > 1 { listed } else { size(lines, &name, &args, params).unwrap_or(1) };
        if parts > 1 {
            out.push(Field { name, args, parts });
        }
    }
    out
}

/// 行の下での、式 `name(args)` の成分の数
fn size(lines: &[String], name: &str, args: &[String], params: &Params) -> Option<usize> {
    value(lines, &format!("{}({})", crate::views::written(name), args.join(",")), params).filter(|m| m.cols == 1).map(|m| m.rows)
}

fn value(lines: &[String], text: &str, params: &Params) -> Option<Mat> {
    crate::expand::isolated(|| {
        let _defs = crate::expand::install(crate::expand::Defs::parse(&lines.join("\n"), params));
        let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
        crate::expand::matrix_value(&e, params).ok()?.map(|(rows, cols, items)| Mat { rows, cols, items })
    })
}

/// 字句 `k` から始まる `u_(i)`・`u_1`（値がベクトルの関数 u の成分）の、関数・番号の文・次の字句
fn part<'a>(s: &Scan, k: usize, all: &'a [Field], lines: &[String]) -> Option<(&'a Field, String, usize)> {
    let name = letter(s.tok(k))?;
    if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
        let e = s.close(k + 2).filter(|e| *e == k + 4)?;
        let f = all.iter().find(|f| f.name == name)?;
        return Some((f, letter(s.tok(k + 3)).or_else(|| Some(s.chars(s.start(k + 3), s.end(k + 3))))?, e + 1));
    }
    // u1（u_1）を別の行で決めていれば、その名前
    let digit = name.chars().last().filter(char::is_ascii_digit)?;
    let f = all.iter().find(|f| format!("{}{digit}", f.name) == name)?;
    let own = format!("{}_{digit}", crate::views::written(&f.name));
    (!lines.iter().any(|l| l.trim_start().starts_with(&own))).then(|| (f, digit.to_string(), k + 1))
}

/// 微分する変数 `x_(j)`・`x_2`・`y` が、f の何番目の引数か（番号の文字はそのまま）・次の字句
fn variable(s: &Scan, k: usize, f: &Field) -> Option<(String, usize)> {
    let name = letter(s.tok(k))?;
    if let Some(at) = f.args.iter().position(|a| *a == name) {
        if s.tok(k + 1) != Some(&Tok::Sub) {
            return Some(((at + 1).to_string(), k + 1));
        }
    }
    if name == "x" && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.close(k + 2) == Some(k + 4) {
        return Some((letter(s.tok(k + 3))?, k + 5));
    }
    let d = name.strip_prefix('x').filter(|d| d.len() == 1 && d.bytes().all(|b| b.is_ascii_digit()))?;
    Some((d.into(), k + 1))
}

fn called(f: &Field, i: &str, j: &str, point: &str) -> String {
    format!(" @{SLOPE}({},{i},{j},{},{}{point}) ", crate::views::written(&f.name), f.parts, f.args.len())
}

/// 字句 `k` から始まる偏微分の、直した文と次の字句
fn partial(s: &Scan, k: usize, all: &[Field], lines: &[String]) -> Option<(String, usize)> {
    // ((∂u_(i))/(∂x_(j)))
    if s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::Sym('∂')) {
        let (f, i, at) = part(s, k + 3, all, lines)?;
        let bar = s.tok(at) == Some(&Tok::RParen) && s.tok(at + 1) == Some(&Tok::Slash) && s.tok(at + 2) == Some(&Tok::LParen) && s.tok(at + 3) == Some(&Tok::Sym('∂'));
        let (j, to) = variable(s, at + 4, f).filter(|_| bar)?;
        let closed = s.tok(to) == Some(&Tok::RParen) && s.tok(to + 1) == Some(&Tok::RParen);
        // 後ろに点が続く書き方 ∂u_1/∂y(1,2)
        if s.tok(to + 2) == Some(&Tok::LParen) {
            let e = s.close(to + 2).filter(|e| closed && s.arguments(to + 2, *e).len() == f.args.len())?;
            return Some((called(f, &i, &j, &format!(",{}", s.arguments(to + 2, e).join(","))), e + 1));
        }
        return closed.then(|| (called(f, &i, &j, ""), to + 2));
    }
    // @argat(@diff(y) u_1,1,2)
    if matches!(s.tok(k), Some(Tok::Op(o)) if o == "argat") && s.tok(k + 1) == Some(&Tok::LParen) {
        let e = s.close(k + 1)?;
        let (inner, to) = partial(s, k + 2, all, lines).filter(|p| s.tok(p.1) == Some(&Tok::Comma))?;
        let point = s.chars(s.start(to), s.start(e));
        return Some((format!("{}{point}) ", inner.trim_end().strip_suffix(')')?), e + 1));
    }
    // @diff(i) u_(j)
    if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.tok(k + 1) == Some(&Tok::LParen) {
        let e = s.close(k + 1)?;
        let (f, i, to) = part(s, e + 1, all, lines)?;
        if s.tok(to) == Some(&Tok::LParen) {
            return None;
        }
        // ∂_y・∂/∂x_2・∂_i・∂_2
        let j = match variable(s, k + 2, f).filter(|v| v.1 == e) {
            Some(v) => v.0,
            None if e != k + 3 => return None,
            None => match s.tok(k + 2) {
                Some(Tok::Num(_)) => s.chars(s.start(k + 2), s.end(k + 2)).trim().to_string(),
                t => letter(t).filter(|v| v.chars().count() == 1)?,
            },
        };
        return Some((called(f, &i, &j, ""), to));
    }
    None
}

/// `^(T)` か `^T`（転置）が字句 `k` から始まれば、次の字句
fn turned(s: &Scan, k: usize) -> Option<usize> {
    if s.tok(k) != Some(&Tok::Caret) {
        return None;
    }
    let is_t = |k: usize| s.tok(k).is_some() && s.chars(s.start(k), s.end(k)).trim() == "T";
    if s.tok(k + 1) == Some(&Tok::LParen) && is_t(k + 2) && s.close(k + 1) == Some(k + 3) { Some(k + 4) } else { is_t(k + 1).then_some(k + 2) }
}

/// 字句 `k` から始まる `@grad u` の、関数と次の字句（点が続けば、その点の文も）
fn gradient<'a>(s: &Scan, k: usize, all: &'a [Field]) -> Option<(&'a Field, String, usize)> {
    if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "grad") {
        return None;
    }
    let name = letter(s.tok(k + 1))?;
    let f = all.iter().find(|f| f.name == name)?;
    if s.tok(k + 2) == Some(&Tok::Sub) {
        return None;
    }
    match (s.tok(k + 2) == Some(&Tok::LParen)).then(|| s.close(k + 2)).flatten() {
        Some(e) if s.arguments(k + 2, e).len() == f.args.len() => Some((f, s.chars(s.start(k + 2), s.end(e)), e + 1)),
        _ => Some((f, String::new(), k + 2)),
    }
}

/// 直した行と、読み方の注
pub(super) struct Changed {
    pub text: String,
    pub note: Option<String>,
}

/// 行 1 つを直す。変わらなければ None
pub(super) fn change(line: &str, lines: &[String], params: &Params) -> Option<Changed> {
    if !line.contains("@grad ") && !line.contains('∂') && !line.contains("@diff(") {
        return None;
    }
    let all = fields(lines, params);
    if all.is_empty() {
        return None;
    }
    let s = Scan::new(line)?;
    let end = s.len_tokens();
    let from = s.find_outside(|t| *t == Tok::Rel(Rel::Eq)).map_or(0, |k| k + 1);
    // ∇u だけの右辺（A=∇u・∇u(1,2)・(∇u)(1,2)）は、今までの道が読む
    let inner = if s.tok(from) == Some(&Tok::LParen) { from + 1 } else { from };
    let alone = gradient(&s, inner, &all).is_some_and(|(_, _, to)| {
        let to = if inner > from && s.tok(to) == Some(&Tok::RParen) { to + 1 } else { to };
        to == end || s.tok(to) == Some(&Tok::LParen) && s.close(to) == Some(end - 1)
    });
    let mut out = String::new();
    let mut k = 0;
    let (mut hit, mut field, mut plain) = (false, None, true);
    while k < end {
        if let Some((text, to)) = partial(&s, k, &all, lines) {
            out += &text;
            k = to;
            hit = true;
            continue;
        }
        let open = s.tok(k) == Some(&Tok::LParen);
        if let Some((f, at, to)) = gradient(&s, if open { k + 1 } else { k }, &all).filter(|_| !alone && k >= from) {
            let to = if !open { Some(to) } else { (s.tok(to) == Some(&Tok::RParen)).then_some(to + 1) };
            if let Some(to) = to {
                plain &= at.is_empty();
                let j = |t: &str| format!(" J_({}){at}{t} ", crate::views::written(&f.name));
                field = Some(f);
                hit = true;
                k = match turned(&s, to) {
                    Some(next) => {
                        out += &j("");
                        next
                    }
                    None => {
                        out += &format!("({})", j("^(T)"));
                        to
                    }
                };
                continue;
            }
        }
        out += &s.chars(s.start(k), if k + 1 < end { s.start(k + 1) } else { s.len() });
        k += 1;
    }
    if !hit {
        return None;
    }
    let mut out = out.trim().to_string();
    let Some(f) = field else { return Some(Changed { text: out, note: None }) };
    let note = format!("∇{0} の (i, j) 成分は ∂ᵢ{0}ⱼ（J_{0} の転置）と読みました", crate::expand::screen_name(&f.name));
    // 点で変わる行列の名前には、点を付ける
    let named = matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::Rel(Rel::Eq));
    if named && plain {
        let j = value(lines, &format!("J_({})", crate::views::written(&f.name)), params)?;
        let mut free = Vec::new();
        j.items.iter().for_each(|e| e.collect_vars(&mut free));
        if f.args.iter().any(|a| free.contains(a)) {
            let point = format!("({})", f.args.join(","));
            let own = format!("J_({})", crate::views::written(&f.name));
            let (head, right) = out.split_once('=')?;
            out = format!("{}{point}={}", head.trim_end(), right.replace(&own, &format!("{own}{point}")));
        }
    }
    Some(Changed { text: out, note: Some(note) })
}
