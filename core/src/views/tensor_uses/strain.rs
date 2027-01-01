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
    /// 組で書いた値の、成分の式
    items: Vec<String>,
}

/// 行の字句の並びに、関数 `lines` の成分 `u_(i)`・`u1` か `@grad u` と読めるものがあるか。無ければ、どの関数の値の大きさも要らない
/// （式で書いた値の大きさは、一覧の定義を全部読み直して求めるので、先にこれで見分ける）
fn mentioned(s: &Scan, lines: &[String]) -> bool {
    let heads: Vec<String> = lines.iter().filter_map(|l| crate::parser::definition_head(&format!("{}=0", l.split_once('=')?.0))).filter(|h| (2..=3).contains(&h.1.len())).map(|h| h.0).collect();
    (0..s.len_tokens()).any(|k| {
        let Some(name) = letter(s.tok(k)) else { return false };
        let used = s.tok(k + 1) == Some(&Tok::Sub) || k > 0 && matches!(s.tok(k - 1), Some(Tok::Op(o)) if o == "grad");
        heads.iter().any(|h| *h == name && used || name.strip_prefix(h.as_str()).is_some_and(|d| d.len() == 1 && d.bytes().all(|b| b.is_ascii_digit())))
    })
}

/// 一覧の、値がベクトルの関数（1 回だけ調べて、一覧の全部の行で使う）
#[derive(Default)]
pub(super) struct Fields(std::cell::OnceCell<Vec<Field>>);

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
        let items = if whole { s.arguments(0, s.len_tokens() - 1) } else { Vec::new() };
        let parts = if items.len() > 1 { items.len() } else { size(lines, &name, &args, params).unwrap_or(1) };
        if parts > 1 {
            let items = if items.len() > 1 { items } else { Vec::new() };
            out.push(Field { name, args, parts, items });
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
        let point = s.close(to + 2).filter(|e| closed && s.tok(to + 2) == Some(&Tok::LParen) && s.arguments(to + 2, *e).len() == f.args.len());
        if let Some(e) = point {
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

/// 行 1 つを直す。変わらなければ None。`known` は、同じ `lines`・`params` の呼び出しで使い回す
pub(super) fn change(line: &str, lines: &[String], params: &Params, known: &Fields) -> Option<Changed> {
    if !line.contains("@grad ") && !line.contains('∂') && !line.contains("@diff(") {
        return None;
    }
    let s = Scan::new(line)?;
    if !mentioned(&s, lines) {
        return None;
    }
    let all = known.0.get_or_init(|| fields(lines, params));
    if all.is_empty() {
        return None;
    }
    let end = s.len_tokens();
    let from = s.find_outside(|t| *t == Tok::Rel(Rel::Eq)).map_or(0, |k| k + 1);
    // ∇u だけの右辺（A=∇u・∇u(1,2)・(∇u)(1,2)）は、今までの道が読む
    let inner = if s.tok(from) == Some(&Tok::LParen) { from + 1 } else { from };
    let alone = gradient(&s, inner, all).is_some_and(|(_, _, to)| {
        let to = if inner > from && s.tok(to) == Some(&Tok::RParen) { to + 1 } else { to };
        to == end || s.tok(to) == Some(&Tok::LParen) && s.close(to) == Some(end - 1)
    });
    let mut out = String::new();
    let mut k = 0;
    let (mut hit, mut field, mut plain) = (false, None, true);
    while k < end {
        if let Some((text, to)) = partial(&s, k, all, lines) {
            out += &text;
            k = to;
            hit = true;
            continue;
        }
        let open = s.tok(k) == Some(&Tok::LParen);
        if let Some((f, at, to)) = gradient(&s, if open { k + 1 } else { k }, all).filter(|_| !alone && k >= from) {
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
    // div u・Δu と並べた等式は、座標の式どうしで比べる。Σ_i∂u_i/∂x_i は、項を並べる
    if ["@div ", "@div(", "@lap ", "@lap(", "@sum"].iter().any(|w| out.contains(w)) {
        out = spelled(&out, all).unwrap_or(out);
    }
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

/// `@slope(u,i,j,…)` の引数の文と、その終わりの次の字句
fn slope_at(s: &Scan, k: usize) -> Option<(Vec<String>, usize)> {
    if !matches!(s.tok(k), Some(Tok::Op(o)) if o == SLOPE) {
        return None;
    }
    let e = s.close(k + 1)?;
    Some((s.arguments(k + 1, e).iter().map(|t| t.trim().to_string()).collect(), e + 1))
}

/// 行の中の $\partial u_i/\partial x_j$ を、成分の式の微分 `@diff(x) (x^(2))` に。$\sum_i\partial u_i/\partial x_i$ は、項を並べる
fn spelled(line: &str, all: &[Field]) -> Option<String> {
    let s = Scan::new(line)?;
    let one = |a: &[String], put: Option<(&str, usize)>| {
        let f = all.iter().find(|f| crate::views::written(&f.name) == a[0])?;
        let at = |t: &String| match put {
            Some((v, k)) if v == t => Some(k),
            _ => t.parse::<usize>().ok(),
        };
        let (i, j) = (at(a.get(1)?)?, at(a.get(2)?)?);
        (a.len() == 5).then_some(())?;
        Some(format!("@diff({}) ({})", f.args.get(j.checked_sub(1)?)?, f.items.get(i.checked_sub(1)?)?.trim()))
    };
    let mut out = String::new();
    let mut k = 0;
    while k < s.len_tokens() {
        if let Some((a, to)) = slope_at(&s, k) {
            out += &format!(" ({}) ", one(&a, None)?);
            k = to;
            continue;
        }
        // Σ_i の後ろが、偏微分 1 つだけ
        let sum = matches!(s.tok(k), Some(Tok::Op(o)) if o == "sum" || o == "sumset") && s.tok(k + 1) == Some(&Tok::LParen);
        if let Some((e, (a, to))) = s.close(k + 1).filter(|_| sum).and_then(|e| Some((e, slope_at(&s, e + 1)?))) {
            let v = letter(s.tok(k + 2))?;
            let n = slope_extent(&v, &s, e + 1, to)?;
            let ends = s.chars(s.start(k + 3), s.start(e)).split_whitespace().collect::<String>();
            if ends != ";⊤" && ends != format!(",1,{n}") {
                return None;
            }
            out += &format!(" ({}) ", (1..=n).map(|k| one(&a, Some((&v, k)))).collect::<Option<Vec<_>>>()?.join("+"));
            k = to;
            continue;
        }
        out += &s.chars(s.start(k), if k + 1 < s.len_tokens() { s.start(k + 1) } else { s.len() });
        k += 1;
    }
    Some(out.trim().to_string())
}

/// 番号の式 $\varepsilon_{ij}=\frac12(\partial u_i/\partial x_j+\dots)$ で決めた行列の、点での値 $\varepsilon(1,2)$ に使う関数の行と、その名前
/// （`{E_at}(x,y)=⟦…⟧`）。行がその形でなければ None
pub(super) fn at_points(line: &str, lines: &[String], params: &Params) -> Option<(String, String)> {
    let (head, right) = line.split_once('=').filter(|x| !x.1.contains(['∣', '⦃']) && lines.iter().any(|l| l.contains("@slope(") || l.contains("J_(")) && !x.1.contains('⟦'))?;
    let h = Scan::new(head)?;
    // 点を入れて使う行があるときだけ
    let own = letter(h.tok(0))?;
    let called = |l: &String| *l != line && Scan::new(l).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k + 1) == Some(&Tok::LParen) && letter(s.tok(k)).as_ref() == Some(&own)));
    if !lines.iter().any(called) {
        return None;
    }
    // E=½(J_u+J_u^T): J_u に点を付ける
    if h.len_tokens() == 1 {
        let name = letter(h.tok(0))?;
        return fields(lines, params).into_iter().find_map(|f| {
            let point = format!("({})", f.args.join(","));
            let right = through(right, &name, &format!("J_({})", crate::views::written(&f.name)), &point, lines, 0)?;
            Some((format!("{{{name}_at}}{point}={right}"), name.clone()))
        });
    }
    let name = letter(h.tok(0)).filter(|_| h.tok(1) == Some(&Tok::Sub))?;
    let end = h.close(2).filter(|e| e + 1 == h.len_tokens())?;
    let letters = crate::textbook::entries::plain_indices(&h, 3, end).filter(|v| v.len() == 2 && right.contains("@slope("))?;
    let s = Scan::new(right)?;
    let sizes: Vec<usize> = letters.iter().map(|v| slope_extent(v, &s, 0, s.len_tokens())).collect::<Option<_>>()?;
    let of = (0..s.len_tokens()).find_map(|k| slope_at(&s, k))?.0;
    let f = fields(lines, params).into_iter().find(|f| crate::views::written(&f.name) == of[0])?;
    let mut rows = Vec::new();
    for i in 1..=sizes[0] {
        let row = (1..=sizes[1]).map(|j| crate::textbook::entries::placed(right, &[(&letters[0], i.to_string()), (&letters[1], j.to_string())])).collect::<Option<Vec<_>>>()?;
        rows.push(row.join(","));
    }
    Some((format!("{{{name}_at}}({})=⟦{}⟧", f.args.join(","), rows.join(";")), name))
}

/// 行の中の $\varepsilon(1,2)$ を、[`at_points`] の関数の値に
pub(super) fn called_at(line: &str, name: &str, count: usize) -> Option<String> {
    let s = Scan::new(line)?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        if letter(s.tok(k)).as_deref() != Some(name) || s.tok(k + 1) != Some(&Tok::LParen) || s.close(k + 1).is_none_or(|e| s.arguments(k + 1, e).len() != count) {
            continue;
        }
        out += &s.chars(at, s.start(k));
        out += &format!("{{{name}_at}}");
        at = s.end(k);
    }
    (at > 0).then(|| out + &s.chars(at, s.len()))
}

/// 式 `text` の `J_(u)` に点を付けた文。$F=I+J_u$・$E=\frac12(F^{\mathsf T}F-I)$ のように、ほかの行の名前を通して使っていれば、その式を入れる。
/// `J_(u)` を使っていなければ None
fn through(text: &str, own: &str, jacobian: &str, point: &str, lines: &[String], depth: usize) -> Option<String> {
    if text.contains(&format!("{jacobian}(")) || text.contains(&format!("{jacobian} (")) || depth > 8 {
        return None;
    }
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    let mut hit = false;
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if v == own || s.tok(k + 1) == Some(&Tok::Sub) || k > 0 && s.around(k).last().is_some_and(|&o| o > 0 && s.tok(o - 1) == Some(&Tok::Sub)) {
            continue;
        }
        let inner = lines.iter().find_map(|l| {
            let o = Scan::new(l)?;
            let head = matches!(o.tok(0), Some(Tok::Var(n)) if n == v) && o.tok(1) == Some(&Tok::Rel(Rel::Eq));
            head.then(|| through(&o.from(2), v, jacobian, point, lines, depth + 1)).flatten()
        });
        if let Some(t) = inner {
            out += &s.chars(at, s.start(k));
            out += &format!("({t})");
            at = s.end(k);
            hit = true;
        }
    }
    out += &s.chars(at, s.len());
    let direct = text.contains(jacobian);
    // 入れた式の J は、もう点が付いている
    let marked = out.replace(&format!("{jacobian}{point}"), "\u{1}").replace(jacobian, &format!("{jacobian}{point}")).replace('\u{1}', &format!("{jacobian}{point}"));
    (hit || direct).then_some(marked)
}
