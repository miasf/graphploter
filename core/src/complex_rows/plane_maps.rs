//! 平面の写像 $F(u,v)=(\dots)$・$f(z)=\dots$ の、教科書の書き方の行（図の検査 [`crate::views::map_checks`] と同じ量を、式で）。
//!
//! | 書き方 | 直し方 |
//! |---|---|
//! | $\frac12(\partial_x+i\partial_y)f$（$f(z)=\dots$） | $\partial_x=\partial_z+\partial_{\bar z}$・$\partial_y=i(\partial_z-\partial_{\bar z})$ を掛けて計算する |
//! | $f_{\bar z}$・$F_z$・$\lvert F_{\bar z}/F_z\rvert$ | 定義の式 $\frac12(\partial_x\pm i\partial_y)F$。値が組の $F=(U,V)$ は $U+iV$。分母が 0 なら、∞ と「決まらない」を分ける |
//! | $F^{-1}(\{p\})$・$\lvert F^{-1}(\{p\})\rvert$・$\lvert\{q\mid F(q)=p\}\rvert$・$p\in F(D)$ | 集合 $\{(u,v)\mid F(u,v)=p\}$ と、その要素の全部 |
//! | $\iint_D\lvert\det DF\rvert\,du\,dv$ | $D$ の点の成分の順に、$du\,dv$ の文字を合わせる |
//! | $\operatorname{Area}(F(D))$・$\lambda(F(D))$・$\iint_{F(D)}g\,dA$ | 像を集合として（重なりは 1 回だけ）。折り返す写像では数値の近似で、近似と書く |
//! | $F(D)=S$・$\partial F(D)=F(\partial D)$ | 集合の等式。縁の等式は数値で反例を探す |

use super::*;
use crate::derivatives::wirtinger::{split, BAR, Z};
use crate::exact::term::{add, mul, neg, pow};
use crate::exact::{commands, diff, vanish};
use crate::functions::Func;
use crate::views::map_checks::measures;

/// ∂_x・∂_y の代わりの文字
const DX: &str = "Dxop";
const DY: &str = "Dyop";
/// 微分の演算子の次数の上限（これより高い式は、今までの道）
const ORDER: usize = 6;

/// 平面の写像
pub(super) struct Map {
    pub(super) name: String,
    pub(super) args: Vec<String>,
    body: String,
}

impl Map {
    /// 複素数 1 つの引数か
    pub(super) fn complex(&self) -> bool {
        self.args.len() == 1
    }
}

pub(super) fn map_of(page: &Page, name: &str) -> Option<Map> {
    let (args, body) = page.function(name)?;
    let plane = match args.len() {
        1 => matches!(args[0].as_str(), "z" | "w" | "zeta"),
        2 => tuple(&body).is_some_and(|c| c.len() == 2) || body.contains('i') && tuple(&body).is_none(),
        _ => false,
    };
    plane.then(|| Map { name: name.into(), args, body })
}

/// 括弧 1 組の、カンマで分けた成分（2 つ以上）
fn tuple(t: &str) -> Option<Vec<String>> {
    let s = Scan::new(t.trim())?;
    let n = s.len_tokens();
    if n < 3 || s.tok(0) != Some(&Tok::LParen) || s.close(0) != Some(n - 1) {
        return None;
    }
    let parts = s.arguments(0, n - 1);
    match &parts[..] {
        [one] => tuple(one),
        _ => Some(parts),
    }
}

/// 要素を 1 つ書いた集合 `⦃p⦄` の要素
fn single(t: &str) -> Option<&str> {
    let inside = t.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    (!inside.contains(['∣', '⦃', '⦄', '…']) && crate::views::set_of_sets::split(inside, |c| c == ',').len() == 1).then_some(inside)
}

/// 外側の余分な括弧と、中かっこ `@fracpart(…)`（$\{p\}$）を外した文
fn bare(t: &str) -> String {
    let t = t.trim();
    // 新しく打った行の {p}（要素が 1 つの集合）
    if let Some(one) = single(t) {
        return bare(one);
    }
    let Some(s) = Scan::new(t) else { return t.into() };
    let n = s.len_tokens();
    let braces = matches!(s.tok(0), Some(Tok::Op(o)) if o == "fracpart") && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(n - 1);
    if braces {
        return bare(&s.chars(s.end(1), s.start(n - 1)));
    }
    if n > 2 && s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(n - 1) {
        let inside = s.arguments(0, n - 1);
        if let [one] = &inside[..] {
            return bare(one);
        }
        return format!("({})", inside.join(","));
    }
    t.into()
}

fn z_bar_words(t: &Term) -> String {
    let l = latex(t).replace(BAR, r"\bar{z}").replace(Z, "z");
    crate::derivatives::show::words(&l.replace(r"\bar{z}", "z̄")).unwrap_or_else(|| "右下の式".into())
}

fn z_bar_latex(t: &Term) -> String {
    latex(t).replace(BAR, r"\bar{z}").replace(Z, "z")
}

/// $z,\bar z$ を $x+iy,x-iy$ に
pub(super) fn real_form(t: &Term) -> Term {
    let (x, y) = (sym("x"), sym("y"));
    let turn = mul(vec![i(), y]);
    commands::expand(&diff::subst(&diff::subst(t, Z, &add(vec![x.clone(), turn.clone()])), BAR, &add(vec![x, neg(turn)])))
}

const LETTERS: [&str; 2] = ["x", "y"];

/// 式の文を、z は複素数・x, y は実数として読む
pub(super) fn read_term(page: &Page, t: &str) -> Result<Term, String> {
    let z = |n: &'static str| (n, sym(Z), Props::NONE);
    let mut letters = vec![("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL)];
    if !page.taken("z") {
        letters.push(z("z"));
    }
    split(&page.term(t, &letters)?, false)
}

/// 両辺の式が、どの点でも等しいか
pub(super) fn verdict(page: &Page, left: &Term, right: &Term, about: &str) -> Result<String, String> {
    let real = crate::exact::assume::Assumptions::new().with("x", Props::REAL).with("y", Props::REAL);
    let d = commands::expand(&add(vec![real_form(left), neg(real_form(right))]));
    page.with("0", |_| {
        let shown = format!("（左辺を計算すると {}）{about}", z_bar_words(left));
        Ok(said(
            match vanish::decide(&d, &real, &[], page.params) {
                vanish::Zero::Always(_) => format!("成り立つ（真）。どの点でも等しい{shown}"),
                vanish::Zero::Never(p, _) if p.is_empty() => format!("成り立たない（偽）{shown}"),
                vanish::Zero::Never(p, _) => format!("成り立たない（偽）。{} で左右が違います{shown}", vanish::point_text(&p)),
                // 差が虚数なら、点を入れて 0 でないことを確かめる
                vanish::Zero::Unknown => match apart(&d) {
                    Some((x, y)) => format!("成り立たない（偽）。x = {x}、y = {y} で左右が違います{shown}").replace('-', "−"),
                    None => format!("真偽を決められません{shown}"),
                },
            },
            String::new(),
        ))
    })
}

/// 両辺の差 `d`（実数の x, y の式）が、確かに 0 でない点
fn apart(d: &Term) -> Option<(i64, i64)> {
    [(1, 0), (0, 1), (1, 1), (2, -1), (1, 2), (-1, 3)].into_iter().find(|(a, b)| {
        let Ok(t) = diff::subst_checked(d, "x", &Term::int(*a)).and_then(|t| diff::subst_checked(&t, "y", &Term::int(*b))) else { return false };
        t.is_number() && !t.has_division_by_zero() && crate::exact::ball::eval(&t, 160).is_ok_and(|v| !v.contains_zero())
    })
}

/// 計算した式だけの行
pub(super) fn value_row(t: &Term) -> String {
    match t.is_number() {
        true => text(t),
        false => said(format!("式のまま計算すると: {}", z_bar_words(t)), z_bar_latex(t)),
    }
}

// ---- 微分の演算子 ----

/// `(… @diff(x) … @diff(y) …) f` の 1 つ: 演算子の括弧の始まり・f の字句・f の名前
fn operated(s: &Scan, page: &Page) -> Option<(usize, usize, Map)> {
    (0..s.len_tokens()).find_map(|k| {
        if s.tok(k) != Some(&Tok::LParen) {
            return None;
        }
        let e = s.close(k)?;
        let Some(Tok::Var(f)) = s.tok(e + 1) else { return None };
        // f(z) と書いてもよい
        let whole = |m: &Map| match s.tok(e + 2) {
            Some(Tok::LParen) => s.close(e + 2).filter(|c| s.arguments(e + 2, *c) == m.args),
            _ => Some(e + 1),
        };
        let mut found = false;
        for j in k + 1..e {
            if matches!(s.tok(j), Some(Tok::Op(o)) if o == "diff") {
                // どの微分にも、括弧の中に相手が無い
                let c = s.close(j + 1)?;
                let real = matches!(s.tok(j + 2), Some(Tok::Var(v)) if LETTERS.contains(&v.as_str()));
                let free = c + 1 == e || matches!(s.tok(c + 1), Some(Tok::Plus | Tok::Minus | Tok::RParen)) || matches!(s.tok(c + 1), Some(Tok::Op(o)) if o == "diff");
                if !real || !free {
                    return None;
                }
                found = true;
            }
        }
        let m = map_of(page, f).filter(|m| found && m.complex())?;
        let end = whole(&m)?;
        Some((k, end, m))
    })
}

/// 演算子の文の `@diff(x)`・`@diff(x,2)` を文字にする
fn as_letters(s: &Scan, a: usize, b: usize) -> Option<String> {
    let mut out = String::new();
    let mut k = a;
    while k <= b {
        if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") {
            let c = s.close(k + 1)?;
            let v = if s.tok(k + 2) == Some(&Tok::Var("x".into())) { DX } else { DY };
            let n: usize = if c == k + 3 { 1 } else { s.chars(s.start(k + 4), s.end(c - 1)).trim().parse().ok()? };
            out.push_str(&format!("(({{{v}}})^({n}))"));
            k = c + 1;
        } else {
            out.push_str(&s.chars(s.start(k), s.end(k)));
            out.push(' ');
            k += 1;
        }
    }
    Some(out)
}

/// 多項式の演算子 `op` を、$z,\bar z$ の式 `f` に掛ける（係数は左）
fn apply(op: &Term, f: &Term) -> Result<Option<Term>, String> {
    let zero = Term::int(0);
    let at = |t: &Term| diff::subst(&diff::subst(t, DX, &zero), DY, &zero);
    let by = |t: &Term, v: &str| diff::diff(t, v).map_err(|_| "この式の微分は、まだ計算できません".to_string());
    let along_x = |t: &Term| -> Result<Term, String> { Ok(add(vec![by(t, Z)?, by(t, BAR)?])) };
    let along_y = |t: &Term| -> Result<Term, String> { Ok(mul(vec![i(), add(vec![by(t, Z)?, neg(by(t, BAR)?)])])) };
    let op = commands::expand(op);
    let (mut out, mut seen) = (Vec::new(), Vec::new());
    let (mut row, mut fx) = (op.clone(), f.clone());
    let mut size = 1u64;
    for a in 0..=ORDER {
        let (mut cell, mut fxy) = (row.clone(), fx.clone());
        let mut each = size;
        for b in 0..=ORDER - a {
            let c = neat(&mul(vec![Term::rat(1, each), at(&cell)]));
            if !vanish::vanishes(&c) {
                out.push(mul(vec![c.clone(), fxy.clone()]));
                seen.push(mul(vec![c, pow(sym(DX), Term::int(a as i64)), pow(sym(DY), Term::int(b as i64))]));
            }
            cell = by(&cell, DY)?;
            if b < ORDER - a {
                fxy = along_y(&fxy)?;
            }
            each *= b as u64 + 1;
        }
        row = by(&row, DX)?;
        if a < ORDER {
            fx = along_x(&fx)?;
        }
        size *= a as u64 + 1;
    }
    let rest = commands::expand(&add(vec![op, neg(add(seen))]));
    Ok(vanish::vanishes(&rest).then(|| neat(&commands::expand(&add(out)))))
}

/// 相手が $f(z)$ の、$\partial_x,\partial_y$ の演算子の行
fn operators(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    if !line.contains("@diff(x") && !line.contains("@diff(y") || line.contains("{form}") || page.taken("x") || page.taken("y") {
        return Ok(None);
    }
    // 演算子の付いた f の 1 つずつを、計算した式の文に替える
    let swap = |side: &str| -> Result<Option<String>, String> {
        let mut now = side.to_string();
        let mut any = false;
        while let Some(s) = Scan::new(&now) {
            let Some((a, b, m)) = operated(&s, page) else { break };
            let close = s.close(a).ok_or("括弧が閉じていません")?;
            let Some(letters) = as_letters(&s, a, close) else { return Ok(None) };
            let op = page.term(&letters, &[(DX, sym(DX), Props::NONE), (DY, sym(DY), Props::NONE)])?;
            let f = function_term(page, &m)?;
            let Some(t) = apply(&op, &f)? else { return Ok(None) };
            now = format!("{}{}{}", s.until(a), engine(&t), s.from(b + 1));
            any = true;
        }
        Ok(any.then_some(now))
    };
    let new = match sides(line) {
        Some((a, b)) => {
            let (p, q) = (swap(a)?, swap(b)?);
            if p.is_none() && q.is_none() {
                return Ok(None);
            }
            let (a, b) = (p.unwrap_or(a.into()), q.unwrap_or(b.into()));
            verdict(page, &neat(&read_term(page, &a)?), &read_term(page, &b)?, "")?
        }
        None if !line.contains(['=', '<', '>', '≠', '∈']) => match swap(line)? {
            Some(t) => value_row(&neat(&commands::expand(&read_term(page, &t)?))),
            None => return Ok(None),
        },
        None => return Ok(None),
    };
    let note = "z = x + iy と読み、∂_x = ∂_z + ∂_z̄、∂_y = i(∂_z − ∂_z̄) で計算しました";
    Ok(Some((new, Told { names: names(line), notes: vec![note.into()] })))
}

/// 計算エンジンの文（z, z̄ のまま）
pub(super) fn engine(t: &Term) -> String {
    text(t).replace(BAR, "conj(z)").replace(Z, "z")
}

/// 写像の値の式（$f(z)$ は $z,\bar z$、組は実数の $x,y$ の $U+iV$）
fn function_term(page: &Page, m: &Map) -> Result<Term, String> {
    let call = |args: &str| format!("{}({args})", crate::views::written(&m.name));
    if m.complex() {
        return split(&page.term(&call(&m.args[0]), &[(&m.args[0], sym(Z), Props::NONE)])?, false);
    }
    let letters = [(m.args[0].as_str(), sym("x"), Props::REAL), (m.args[1].as_str(), sym("y"), Props::REAL)];
    match tuple(&m.body) {
        Some(parts) => Ok(add(vec![page.term(&parts[0], &letters)?, mul(vec![i(), page.term(&parts[1], &letters)?])])),
        None => page.term(&m.body, &letters),
    }
}

// ---- F_z と F_z̄ ----

/// $F_z$（`bar` なら $F_{\bar z}$）の式
pub(super) fn slope(page: &Page, m: &Map, bar: bool) -> Result<Term, String> {
    let f = function_term(page, m)?;
    let by = |v: &str| diff::diff(&f, v).map_err(|_| "この式の微分は、まだ計算できません".to_string());
    let t = if m.complex() {
        by(if bar { BAR } else { Z })?
    } else {
        // ½(∂_x ± i∂_y)
        let turn = mul(vec![i(), by("y")?]);
        mul(vec![Term::rat(1, 2), add(vec![by("x")?, if bar { turn } else { neg(turn) }])])
    };
    Ok(neat(&commands::expand(&t)))
}

/// 字句 k から始まる $F_z$・$F_{\bar z}$・$\partial F/\partial z$・$\partial F/\partial\bar z$ の、名前・z̄ か・終わりの字句・添字の書き方か
pub(super) fn named_slope(s: &Scan, k: usize) -> Option<(String, bool, usize, bool)> {
    let same = |a: usize, b: usize, want: &str| tight(&s.chars(s.start(a), s.end(b))) == want;
    let bar_of = |a: usize, b: usize| [("z", false), ("conj(z)", true)].iter().find(|w| same(a, b, w.0)).map(|w| w.1);
    match s.tok(k)? {
        // F_(conj(z))
        Tok::Var(f) if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) => {
            let e = s.close(k + 2)?;
            (e > k + 3).then(|| bar_of(k + 3, e - 1)).flatten().map(|b| (f.clone(), b, e, true))
        }
        // (@diff({bar_z}) F)・@diff(z) F
        Tok::Op(o) if o == "diff" => {
            let bar = match s.tok(k + 2)? {
                Tok::Var(v) if v == "bar_z" => true,
                Tok::Var(v) if v == "z" => false,
                _ => return None,
            };
            match (s.tok(k + 3)?, s.tok(k + 4)?) {
                (Tok::RParen, Tok::Var(f)) => Some((f.clone(), bar, k + 4, false)),
                _ => None,
            }
        }
        // ∂F/∂z・∂F/∂ conj(z)
        Tok::Sym('∂') => {
            let Some(Tok::Var(f)) = s.tok(k + 1) else { return None };
            if s.tok(k + 2) != Some(&Tok::Slash) || s.tok(k + 3) != Some(&Tok::Sym('∂')) {
                return None;
            }
            let e = if s.tok(k + 5) == Some(&Tok::LParen) { s.close(k + 5)? } else { k + 4 };
            bar_of(k + 4, e).map(|b| (f.clone(), b, e, false))
        }
        _ => None,
    }
}

/// 文の全部が $F_{\bar z}/F_z$ か、その絶対値か（分子・分母の名前と、絶対値か）
fn quotient(t: &str) -> Option<[(String, bool); 2]> {
    let mut t = bare(t);
    let mut s = Scan::new(&t)?;
    if matches!(s.tok(0), Some(Tok::Func(Func::Abs))) && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1) {
        t = bare(&s.chars(s.end(1), s.start(s.len_tokens() - 1)));
        s = Scan::new(&t)?;
    }
    let cut = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Slash) && s.around(*k).is_empty());
    let whole = |p: &str| {
        let p = bare(p);
        let s = Scan::new(&p)?;
        named_slope(&s, 0).filter(|n| n.2 + 1 == s.len_tokens()).map(|n| (n.0, n.1))
    };
    cut.into_iter().find_map(|k| Some([whole(&s.until(k))?, whole(&s.from(k + 1))?]))
}

const RATIO: &str = "F_z = 0 の点では、F_z̄ ≠ 0 なら ∞、F_z̄ = 0 なら決まりません";

/// $F_z,F_{\bar z}$ のある行
fn slopes(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let marks = ["_(conj(z))", "_(z)", "bar_z", "∂", "@diff(z)"];
    let packed = tight(line);
    if !marks.iter().any(|m| packed.contains(m)) || line.contains("{form}") || line.contains(['⦃', '⇔', '⇒', '∀', '∃']) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // dz・dz̄・∂̄f のある行は、微分形式
    if packed.contains("@cl(") || s.names().iter().any(|n| matches!(n.as_str(), "d" | "dz" | "dx" | "dy" | "dw")) {
        return Ok(None);
    }
    let mut spots = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        let found = named_slope(&s, k).and_then(|(f, bar, e, sub)| Some((map_of(page, &f).filter(|m| m.args[0] != "w" && m.args[0] != "zeta")?, bar, e, sub)));
        match found {
            Some(f) => {
                let e = f.2;
                spots.push((k, f));
                k = e + 1;
            }
            None => k += 1,
        }
    }
    if spots.is_empty() {
        return Ok(None);
    }
    let both = sides(line);
    let ratio = quotient(both.map_or(line, |b| b.0));
    let subscript = spots.iter().any(|(_, f)| f.3);
    let bar = spots.iter().any(|(_, f)| f.1);
    let inline = spots.iter().any(|(k, _)| s.tok(*k) == Some(&Tok::Sym('∂')));
    let pair = spots.iter().any(|(_, f)| !f.0.complex());
    // 添字の書き方・∂f/∂z̄ の 1 行の書き方・値が組の写像の比だけ。ほかは今までの道が読む。f_z だけの行（z̄ が無い）は、今までの偏微分
    if !(subscript && (bar || pair) || inline && bar || ratio.is_some() || pair && !bar && !subscript) {
        return Ok(None);
    }
    let mut told = Told { names: names(line), notes: vec!["F_z = ½(∂_x − i∂_y)F、F_z̄ = ½(∂_x + i∂_y)F で計算しました".into()] };
    if pair {
        told.notes.push("F = (U, V) を、複素数 U + iV と読みました".into());
    }
    if let Some([top, below]) = &ratio {
        let value = |n: &(String, bool)| slope(page, &map_of(page, &n.0).ok_or("関数が決まっていません")?, n.1);
        let (n, d) = (value(top)?, value(below)?);
        if vanish::vanishes(&d) {
            let undecided = vanish::vanishes(&n);
            let what = if undecided { "決まりません: 分子も分母も、どこでも 0 です（0/0）" } else { "∞: 分母はどこでも 0 で、分子は 0 ではありません" };
            let infinite = both.map(|b| matches!(tight(b.1).as_str(), "∞" | "inf" | "infinity" | "(∞)"));
            let kind = match (undecided, infinite) {
                (_, None) => what.to_string(),
                (false, Some(true)) => "成り立つ（真）。分母はどこでも 0 で、分子は 0 ではないので ∞".into(),
                (false, Some(false)) => "成り立たない（偽）。左辺は ∞（分母はどこでも 0 で、分子は 0 でない）".into(),
                (true, _) => "真偽を決められません。左辺が 0/0 で、値がありません".into(),
            };
            return Ok(Some((said(kind, String::new()), told)));
        }
        if !d.is_number() {
            told.notes.push(RATIO.into());
        }
    }
    // 1 つずつ、式の文に。後ろの括弧の点 F_z(1,2) は代入する
    let (mut out, mut from) = (String::new(), 0);
    for (k, (m, bar, e, _)) in &spots {
        let mut t = slope(page, m, *bar)?;
        let mut end = *e;
        if s.tok(e + 1) == Some(&Tok::LParen) {
            let c = s.close(e + 1).ok_or("括弧が閉じていません")?;
            let at = s.arguments(e + 1, c);
            if at.len() == m.args.len() && (at.len() == 2 || tight(&at[0]) != "z") {
                let at = at.iter().map(|a| read_term(page, a)).collect::<Result<Vec<_>, _>>()?;
                t = if m.complex() {
                    diff::subst(&diff::subst(&t, BAR, &split(&at[0], true)?), Z, &at[0])
                } else {
                    // 2 つを同時に入れる
                    diff::subst(&diff::subst(&diff::subst(&t, "y", &sym(DY)), "x", &at[0]), DY, &at[1])
                };
                end = c;
            } else if at.len() == 1 && m.complex() {
                end = c;
            }
        }
        out.push_str(&s.chars(from, s.start(*k)));
        out.push_str(&engine(&neat(&t)));
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    let clean = |t: &str| -> Result<Term, String> { Ok(neat(&read_term(page, t)?)) };
    let new = match sides(&out) {
        Some((a, b)) => verdict(page, &clean(a)?, &clean(b)?, "")?,
        None if out.contains(['=', '<', '>', '≠', '≤', '≥']) => out,
        None => value_row(&clean(&out)?),
    };
    Ok(Some((new, told)))
}

// ---- 戻る点 ----

/// `F^(-1)(…)` の 1 つ: 始まり・終わりの字句・集合の文
pub(super) fn fibre(s: &Scan, page: &Page, k: usize, counted: bool) -> Option<(usize, String)> {
    // # の後では (F)^(-1)(1,0) と届く
    let (name, k) = match (s.tok(k)?, s.tok(k + 1)?) {
        (Tok::Var(f), Tok::Caret) => (f, k + 1),
        (Tok::LParen, Tok::Var(f)) if s.tok(k + 2) == Some(&Tok::RParen) && s.tok(k + 3) == Some(&Tok::Caret) => (f, k + 3),
        _ => return None,
    };
    if s.tok(k + 1) != Some(&Tok::LParen) || tight(&s.chars(s.start(k + 1), s.end(s.close(k + 1)?))) != "(-1)" {
        return None;
    }
    let open = s.close(k + 1)? + 1;
    if s.tok(open) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(open)?;
    let inside = s.chars(s.end(open), s.start(end));
    let set = single(&inside).is_some();
    // 要素が 2 つ以上の集合の逆像は、ここでは読まない
    if inside.trim_start().starts_with('⦃') && !set {
        return None;
    }
    let braced = set || inside.contains("@fracpart") || Scan::new(inside.trim()).is_some_and(|i| i.tok(0) == Some(&Tok::LParen) && i.close(0) == Some(i.len_tokens() - 1));
    let (args, body) = page.function(name)?;
    let one = args.len() == 1;
    // 値の表・宣言 f:X→Y・有限の位相で決めた写像と、1 変数の逆像の集合は、それぞれの機能が読む
    let head = format!("{}(", tight(&crate::views::written(name)));
    let lines: Vec<String> = page.lines.iter().map(|l| tight(l)).collect();
    let real = one && !matches!(args[0].as_str(), "z" | "w" | "zeta");
    // 有限の群の写像 @groupmap(f;ℤ/6ℤ;ℤ/16ℤ) の逆像は、群の行（groups.rs）が読む
    let grouped = lines.iter().any(|l| l.starts_with(&format!("@groupmap({};", head.trim_end_matches('('))) || l.starts_with(&format!("@groupmap({name};")));
    if grouped || one && !counted || lines.iter().filter(|l| l.starts_with(&head)).count() > 1 || real && lines.iter().any(|l| l.contains('→') || l.starts_with('(') && !l.contains('=')) {
        return None;
    }
    // f⁻¹(1) は逆関数の値。{1} と書いたときか、個数を数えるときだけ、戻る点の集合
    if !(braced && (set || inside.contains("@fracpart") || !one)) && !counted {
        return None;
    }
    let point = bare(&inside);
    let point = if !one && !point.starts_with('(') && s.arguments(open, end).len() > 1 { format!("({})", s.arguments(open, end).join(",")) } else { point };
    let f = crate::views::written(name);
    let set = match (&args[..], &body) {
        ([z], _) if matches!(z.as_str(), "z" | "w" | "zeta") => format!("⦃{z}∣({z}∈ℂ)∧({f}({z})=({point}))⦄"),
        ([x], _) => format!("⦃{x}∣{f}({x})=({point})⦄"),
        (many, _) => format!("⦃({0})∣{f}({0})={point}⦄", many.join(",")),
    };
    Some((end, set))
}

/// 集合の文が、値が組の写像の等式で決めた点の集合か
fn solved_set(set: &str, page: &Page) -> bool {
    let packed = tight(set);
    let Some((point, cond)) = packed.strip_prefix('⦃').and_then(|t| t.split_once('∣')) else { return false };
    point.starts_with('(') && cond.contains('=') && names(cond).iter().any(|n| map_of(page, n).is_some_and(|m| !m.complex()))
}

/// 平面の写像に戻る点の個数の式か（$\lvert\{(u,v)\mid F(u,v)=\dots\}\rvert$・$\lvert F^{-1}(\dots)\rvert$・$\#F^{-1}(\dots)$）。
/// 整数の条件などの個数 $c(n)=\lvert\{k\mid\dots\}\rvert$ は、今までの関数の定義のまま
fn counting(page: &Page, body: &str) -> bool {
    let packed = tight(body);
    let Some(inside) = packed.strip_suffix(')') else { return false };
    if let Some(set) = inside.strip_prefix("abs(").filter(|t| t.starts_with('⦃')) {
        return solved_set(set, page);
    }
    (inside.starts_with("abs(") || inside.starts_with("{count}")) && inside.contains("^(-1)(") && names(inside).iter().any(|n| map_of(page, n).is_some())
}

/// `N(x,y) = |{(u,v) ∣ F(u,v) = (x,y)}|` の形の関数を、呼んだ所に開く
fn opened(page: &Page, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    (0..s.len_tokens()).find_map(|k| {
        let (Tok::Var(n), Some(Tok::LParen)) = (s.tok(k)?, s.tok(k + 1)) else { return None };
        let (args, body) = page.function(n)?;
        if !counting(page, &body) {
            return None;
        }
        let e = s.close(k + 1)?;
        let at = s.arguments(k + 1, e);
        let put: Vec<(String, String)> = match (args.len(), at.len()) {
            (a, b) if a == b => args.iter().cloned().zip(at.iter().map(|v| format!("({v})"))).collect(),
            (1, _) => vec![(args[0].clone(), format!("({})", at.join(",")))],
            _ => return None,
        };
        // 定義の行そのもの
        if k == 0 && at == args && sides(line).is_some() {
            return None;
        }
        let b = Scan::new(&body)?;
        let (mut out, mut from) = (String::new(), 0);
        for j in 0..b.len_tokens() {
            if let Some(Tok::Var(v)) = b.tok(j) {
                if let Some((_, t)) = put.iter().find(|p| p.0 == *v) {
                    out.push_str(&b.chars(from, b.start(j)));
                    out.push_str(t);
                    from = b.end(j);
                }
            }
        }
        out.push_str(&b.chars(from, b.len()));
        Some(format!("{}{out}{}", s.until(k), s.from(e + 1)))
    })
}

/// 個数の行・集合の行
fn fibres(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let told = |notes: Vec<String>| Told { names: names(line), notes };
    let now = opened(page, line).unwrap_or_else(|| line.to_string());
    if !now.contains('^') && !now.contains("abs") {
        return Ok(None);
    }
    let Some(s) = Scan::new(&now) else { return Ok(None) };
    let last = s.len_tokens().saturating_sub(1);
    // 個数の関数を決める行そのもの
    if let Some((n, args)) = crate::parser::definition_head(line).filter(|(n, a)| page.function(n).is_some_and(|f| f.0 == *a && counting(page, &f.1))) {
        let kind = format!("{0}({1}) の定義（戻る点の個数）。{0} に点を入れた行で、異なる点を数えます", crate::expand::screen_name(&n), args.join(", "));
        return Ok(Some((said(kind, String::new()), told(Vec::new()))));
    }
    // 集合だけの行 F⁻¹({p})
    if let Some((_, set)) = fibre(&s, page, 0, false).filter(|f| f.0 == last) {
        return Ok(Some((set, told(Vec::new()))));
    }
    // 個数 |F⁻¹({p})|・#F⁻¹(p)・|{q ∣ F(q) = p}|
    let mut out = String::new();
    let (mut from, mut k) = (0, 0);
    let mut notes = Vec::new();
    let mut counted = false;
    while k < s.len_tokens() {
        let bars = matches!(s.tok(k), Some(Tok::Func(Func::Abs))) && s.tok(k + 1) == Some(&Tok::LParen);
        let sharp = matches!(s.tok(k), Some(Tok::Var(v)) if v == "count");
        let found = if bars {
            let e = s.close(k + 1).ok_or("括弧が閉じていません")?;
            match fibre(&s, page, k + 2, true) {
                Some((end, set)) if end + 1 == e => Some((e, set)),
                _ => {
                    let inside = s.chars(s.end(k + 1), s.start(e));
                    let inside = inside.trim();
                    (inside.starts_with('⦃') && inside.ends_with('⦄') && solved_set(inside, page)).then(|| (e, inside.to_string()))
                }
            }
        } else if sharp {
            fibre(&s, page, k + 1, true)
        } else {
            None
        };
        let Some((end, set)) = found else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        if solved_set(&set, page) {
            let items = page.with(&set, |t| {
                crate::views::set_size::finite(t, page.params).ok_or_else(|| "この点に写る点をすべて並べられないので、個数を決められません（無限個あるか、解けない式です）".to_string())
            })?;
            let list: Vec<String> = items.iter().take(8).map(|p| crate::views::point_words(p)).collect();
            notes.push(match items.len() {
                0 => "戻る点はありません".to_string(),
                n => format!("戻る点（異なる点）は {n} 個: {}{}", list.join(", "), if n > 8 { ", …" } else { "" }),
            });
            out.push_str(&format!("({})", items.len()));
        } else {
            out.push_str(&format!("abs({set})"));
        }
        counted = true;
        from = s.end(end);
        k = end + 1;
    }
    if !counted {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    if notes.is_empty() {
        return Ok(Some((out, told(notes))));
    }
    let new = match compared(&out) {
        Some((a, op, b)) => {
            let (x, y) = (plain_number(page, a)?, plain_number(page, b)?);
            let holds = holds(x, op, y, 1e-9);
            said(format!("{}（左 {}、右 {}）", if holds { "成り立つ（真）" } else { "成り立たない（偽）" }, short(x.into()), short(y.into())), String::new())
        }
        None => out,
    };
    Ok(Some((new, told(notes))))
}

/// $p\in F(D)$・$p\notin F(D)$
fn member(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let Some((left, right, no)) = line.split_once('∈').map(|(a, b)| (a, b, false)).or_else(|| line.split_once('∉').map(|(a, b)| (a, b, true))) else { return Ok(None) };
    let (Some(p), Some((m, set))) = (tuple(left).filter(|p| p.len() == 2), image_of(page, right)) else { return Ok(None) };
    if m.complex() || line.contains(['⦃', '∧', '∨', '⇒', '⇔', '∀', '∃', '¬']) {
        return Ok(None);
    }
    let q = m.args.join(",");
    let all = format!("⦃({q})∣(({q})∈{set})∧({}({q})=({}))⦄", crate::views::written(&m.name), p.join(","));
    let found = page.with(&all, |t| Ok(crate::views::set_size::finite(t, page.params)))?;
    let Some(items) = found else { return Err("この点にこの点に写る点をすべて並べられないので、入るかを決められません".into()) };
    let list: Vec<String> = items.iter().take(4).map(|p| crate::views::point_words(p)).collect();
    let why = if items.is_empty() { "戻る点はありません".to_string() } else { format!("{} が戻る点", list.join(", ")) };
    let kind = if items.is_empty() == no { "成り立つ（真）" } else { "成り立たない（偽）" };
    Ok(Some((said(format!("{kind}。{why}"), String::new()), Told { names: names(line), notes: Vec::new() })))
}

// ---- 領域の上の積分 ----

/// $\iint_D\dots du\,dv$ の、範囲の点の文字 $(x,y)$ を $u,v$ と合わせる。`@det DF` には点を付ける
fn letters_of_d(page: &Page, line: &str) -> Option<String> {
    let mut now = line.to_string();
    let mut changed = false;
    if now.contains("@det") {
        while let Some(t) = pointed(page, &now) {
            now = t;
            changed = true;
        }
    }
    let mut at = 0;
    while let Some(s) = Scan::new(&now) {
        let k = (at..s.len_tokens()).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "intset"));
        let Some(k) = k else { break };
        at = k + 1;
        let (Some(e), Some(b)) = (s.close(k + 1), s.close(k + 1).filter(|e| s.tok(e + 1) == Some(&Tok::LParen)).and_then(|e| s.close(e + 1))) else { continue };
        let head = s.chars(s.end(k + 1), s.start(e));
        let Some((range, by)) = head.split_once(';') else { continue };
        let by: Option<Vec<String>> = by.split(',').map(|d| Some(d.trim().strip_prefix("{d_")?.strip_suffix('}')?.to_string())).collect();
        // dz dw は、複素数の座標
        let Some(by) = by.filter(|b| b.len() >= 2 && !b.iter().any(|v| v == "z" || v.starts_with("bar_"))) else { continue };
        let own: Vec<&str> = ["x", "y", "z"][..by.len().min(3)].to_vec();
        let point = format!("({0}),({0})∈", own.join(","));
        let Some(set) = tight(range).strip_prefix(&point).map(str::to_string) else { continue };
        if by.len() > 3 || by.iter().any(|v| own.contains(&v.as_str()) || matches!(v.as_str(), "A" | "V" | "S" | "s" | "r")) && !by.iter().all(|v| !own.contains(&v.as_str()) && !matches!(v.as_str(), "A" | "V" | "S" | "s")) {
            continue;
        }
        let body = s.chars(s.start(e + 1), s.end(b));
        // 中身に x, y があれば、別の文字
        let used = names(&body);
        if own.iter().any(|v| used.contains(&v.to_string())) {
            continue;
        }
        // 点の成分の順: D を決めた行の文字、無ければ被積分関数の写像の引数、無ければ書いた順
        let sorted = |v: &[String]| {
            let mut v = v.to_vec();
            v.sort();
            v
        };
        let of_set = page.value(&set).and_then(|r| Some(tuple(tight(&r).strip_prefix('⦃')?.split_once('∣')?.0)?.to_vec()));
        let of_map = used.iter().filter_map(|n| page.function(n)).map(|f| f.0).find(|a| sorted(a) == sorted(&by));
        let order = of_set.filter(|v| sorted(v) == sorted(&by)).or(of_map).unwrap_or_else(|| by.clone());
        let inner = Scan::new(&body)?;
        let (mut new, mut from) = (String::new(), 0);
        for j in 0..inner.len_tokens() {
            if let Some(Tok::Var(v)) = inner.tok(j) {
                if let Some(c) = order.iter().position(|o| o == v) {
                    new.push_str(&inner.chars(from, inner.start(j)));
                    new.push_str(own[c]);
                    from = inner.end(j);
                }
            }
        }
        new.push_str(&inner.chars(from, inner.len()));
        let ds: Vec<String> = own.iter().map(|v| format!("{{d_{v}}}")).collect();
        now = format!("{} @intset({point}{set}; {}){new}{}", s.until(k), ds.join(","), s.from(b + 1));
        changed = true;
    }
    changed.then_some(now)
}

/// 自分の文字の点での行列式 $\det DF(u,v)$ を、式のまま計算した文
fn jacobian_text(page: &Page, f: &str, args: &[String]) -> Option<String> {
    let letters: Vec<(&str, Term, Props)> = args.iter().map(|a| (a.as_str(), sym(a), Props::REAL)).collect();
    let t = page.term(&format!("@det J_({f})({})", args.join(",")), &letters).ok()?;
    Some(text(&neat(&commands::expand(&t))))
}

/// 点の無い `@det DF`・`@det J_(F)` に、F の引数の文字を付ける（積分の中）
fn pointed(page: &Page, t: &str) -> Option<String> {
    let s = Scan::new(t)?;
    (0..s.len_tokens()).find_map(|k| {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "det") || !(0..k).any(|j| matches!(s.tok(j), Some(Tok::Op(o)) if o == "intset")) {
            return None;
        }
        let (Some(Tok::Var(d)), Some(next)) = (s.tok(k + 1), s.tok(k + 2)) else { return None };
        // 行列 J_(F)(u,v)
        if let ("J", Tok::Sub, Some(Tok::Var(f)), Some(Tok::RParen), Some(Tok::LParen)) = (d.as_str(), next, s.tok(k + 4), s.tok(k + 5), s.tok(k + 6)) {
            let (args, _) = page.function(f).filter(|f| f.0.len() >= 2)?;
            let end = s.close(k + 6)?;
            let t = (s.arguments(k + 6, end) == args).then(|| jacobian_text(page, f, &args)).flatten()?;
            return Some(format!("{}{t}{}", s.until(k), s.from(end + 1)));
        }
        let Tok::Var(f) = next else { return None };
        if d != "D" || page.function("D").is_some() || page.params.contains_key("D") {
            return None;
        }
        let (args, _) = page.function(f)?;
        let called = s.tok(k + 3) == Some(&Tok::LParen);
        // 領域の名前も D なら、行列 J_F と書く（D を集合と読まない）
        let named = page.value("D").is_some_and(|v| v.contains(['⦃', '×', '∪', '∩', '∖']));
        if let ([z], true) = (&args[..], named) {
            // f(z): |f_z|² − |f_z̄|² を x, y の式で
            if !matches!(z.as_str(), "z" | "w" | "zeta") {
                return None;
            }
            let end = if called { s.close(k + 3)? + 1 } else { k + 3 };
            let t = super::jacobian::determinant(page, f).ok()?;
            return Some(format!("{}{}{}", s.until(k), text(&neat(&real_form(&t))), s.from(end)));
        }
        if args.len() < 2 || called && !named {
            return None;
        }
        // 自分の文字の点なら、式のまま計算した行列式に（積分の等式を、正確に比べられる）
        let end = if called { s.close(k + 3)? } else { k + 2 };
        if !called || s.arguments(k + 3, end) == args {
            if let Some(t) = jacobian_text(page, f, &args) {
                return Some(format!("{}{t}{}", s.until(k), s.from(end + 1)));
            }
        }
        let point = if called { String::new() } else { format!("({})", args.join(",")) };
        let head = if named { format!("{} @det J_({f})", s.until(k)) } else { s.until(k + 3) };
        Some(format!("{head}{point}{}", s.from(k + 3)))
    })
}

// ---- 像の面積と縁 ----

/// 文が $F(D)$ か（`E=F(D)` の名前でもよい）
pub(super) fn image_of(page: &Page, t: &str) -> Option<(Map, String)> {
    let mut t = bare(t);
    for _ in 0..4 {
        match crate::views::set_of_sets::name_of(&t).and_then(|n| page.value(&n)) {
            Some(r) => t = bare(&r),
            None => break,
        }
    }
    let s = Scan::new(&t)?;
    let Some(Tok::Var(f)) = s.tok(0) else { return None };
    if s.tok(1) != Some(&Tok::LParen) || s.close(1)? + 1 != s.len_tokens() {
        return None;
    }
    let set = s.chars(s.end(1), s.start(s.len_tokens() - 1)).trim().to_string();
    let m = map_of(page, f)?;
    // 引数が集合: 名前の行が集合か、集合の書き方
    let known = |t: &str| t.contains(['⦃', '×', '∪', '∩', '∖']);
    let is_set = known(&set) || crate::views::set_of_sets::name_of(&set).and_then(|n| page.value(&n)).is_some_and(|r| known(&r));
    is_set.then_some((m, set))
}

/// 大小か等号 1 つの、両辺
pub(super) fn compared(line: &str) -> Option<(&str, &'static str, &str)> {
    let s = Scan::new(line)?;
    let k: Vec<usize> = (0..s.len_tokens()).filter(|&k| matches!(s.tok(k), Some(Tok::Rel(_))) && s.around(k).is_empty()).collect();
    let [k] = k[..] else { return None };
    let sign = tight(&s.chars(s.start(k), s.end(k)));
    let op = ["<=", ">=", "=", "<", ">", "≠"].into_iter().find(|o| *o == sign || matches!((*o, sign.as_str()), ("<=", "≤") | (">=", "≥") | ("≠", "!=")))?;
    let byte = |c: usize| line.char_indices().nth(c).map_or(line.len(), |x| x.0);
    Some((&line[..byte(s.start(k))], op, &line[byte(s.end(k))..]))
}

fn holds(x: f64, op: &str, y: f64, tol: f64) -> bool {
    let same = (x - y).abs() <= tol * x.abs().max(y.abs()).max(1.0);
    match op {
        "=" => same,
        "≠" => !same,
        "<=" => same || x < y,
        ">=" => same || x > y,
        "<" => !same && x < y,
        _ => !same && x > y,
    }
}

/// 数だけの文の値
pub(super) fn plain_number(page: &Page, t: &str) -> Result<f64, String> {
    page.with(t, |t| crate::equation::eval_constant_with(t, page.params).map(|v| v.0))
}

/// 利用者が決めた名前か（主張の行 $\operatorname{Area}(F(D))=1$ は、名前の定義ではない）
fn defined(page: &Page, v: &str) -> bool {
    page.params.contains_key(v) || page.function(v).is_some() || page.value(v).is_some()
}

/// 面積の名前（`{Area}(…)`・`{area}(…)`・`{lambda}(…)`）か
fn area_word(page: &Page, v: &str) -> bool {
    matches!(v, "Area" | "area" | "lambda") && !defined(page, v)
}

/// 面積を頼む所: 始まり・終わりの字句・写像・領域・被積分関数
fn wanted(page: &Page, s: &Scan) -> Vec<(usize, usize, Map, String, String)> {
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        let found = match s.tok(k) {
            Some(Tok::Var(v)) if area_word(page, v) && s.tok(k + 1) == Some(&Tok::LParen) => s.close(k + 1).and_then(|e| {
                let (m, d) = image_of(page, &s.chars(s.end(k + 1), s.start(e)))?;
                Some((k, e, m, d, "1".to_string()))
            }),
            Some(Tok::Op(o)) if o == "intset" => s.close(k + 1).filter(|e| s.tok(e + 1) == Some(&Tok::LParen)).and_then(|e| {
                let b = s.close(e + 1)?;
                let head = tight(&s.chars(s.end(k + 1), s.start(e)));
                let set = head.strip_prefix("(x,y),(x,y)∈")?.strip_suffix(";{d_A}")?;
                let (m, d) = image_of(page, set)?;
                Some((k, b, m, d, s.chars(s.start(e + 1), s.end(b))))
            }),
            _ => None,
        };
        out.extend(found);
    }
    out
}

/// $\operatorname{Area}(F(D))$・$\iint_{F(D)}g\,dA$ のある行
fn areas(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let spots = wanted(page, &s);
    if spots.is_empty() {
        // 決めていない Area は area と同じ
        let mut text = String::new();
        let mut from = 0;
        for k in 0..s.len_tokens() {
            if s.tok(k) == Some(&Tok::Var("Area".into())) && s.tok(k + 1) == Some(&Tok::LParen) && !defined(page, "Area") {
                let inside = s.chars(s.end(k + 1), s.start(s.close(k + 1).unwrap_or(k + 1)));
                let set = inside.contains(['⦃', '×', '∪', '∩', '∖']) || crate::views::set_of_sets::name_of(&inside).is_some_and(|n| page.value(&n).is_some_and(|r| r.contains(['⦃', '×', '∪', '∩', '∖'])));
                if set {
                    text.push_str(&s.chars(from, s.start(k)));
                    text.push_str("{area}");
                    from = s.end(k);
                }
            }
        }
        if from == 0 {
            return Ok(None);
        }
        text.push_str(&s.chars(from, s.len()));
        return Ok(Some((text, Told::default())));
    }
    let mut values = Vec::new();
    for (_, _, m, set, g) in &spots {
        let source = format!("{}({})={}", crate::views::written(&m.name), m.args.join(","), m.body);
        values.push(page.with("0", |_| measures::image(&source, set, g, page.params))?);
    }
    // 重ならず、向きも保つ写像は、今までの積分（正確な値）が同じ答え
    // 1 次の写像は |det| × D の面積（今までの area の道が、正確に計算する）
    if spots.iter().zip(&values).all(|(p, v)| v.affine && (matches!(s.tok(p.0), Some(Tok::Var(_))) || bare(&p.4) == "1")) {
        let (mut out, mut from) = (String::new(), 0);
        for p in &spots {
            out.push_str(&s.chars(from, s.start(p.0)));
            // 正則でない 1 次の複素関数 az+bz̄+c は、行列式の大きさ × D の面積
            if p.2.complex() && !vanish::vanishes(&slope(page, &p.2, true)?) {
                let det = neat(&commands::expand(&super::jacobian::determinant(page, &p.2.name)?));
                if !det.is_number() {
                    return Ok(None);
                }
                out.push_str(&format!("(abs({})*{{area}} ({}))", text(&det), p.3));
                from = s.end(p.1);
                continue;
            }
            let args = if p.2.complex() || crate::views::set_of_sets::name_of(&p.3).is_some() { p.3.clone() } else { format!("⦃(x,y)∣(x,y)∈{}⦄", p.3) };
            let args = if p.3.contains('⦃') { p.3.clone() } else { args };
            out.push_str(&format!("{{area}} ({}({args}))", crate::views::written(&p.2.name)));
            from = s.end(p.1);
        }
        out.push_str(&s.chars(from, s.len()));
        return Ok((tight(&out) != tight(line)).then(|| (out, Told { names: names(line), notes: Vec::new() })));
    }
    let exact = spots.iter().all(|p| matches!(s.tok(p.0), Some(Tok::Op(_)))) && values.iter().all(|v| v.simple);
    if exact {
        return Ok(None);
    }
    // 面積の所に、近似の値を入れて計算する。誤差は、値を誤差の分だけ動かした差
    let put = |shift: f64| -> String {
        let (mut out, mut from) = (String::new(), 0);
        for (p, v) in spots.iter().zip(&values) {
            out.push_str(&s.chars(from, s.start(p.0)));
            out.push_str(&format!("({:.15})", v.value + shift * v.error));
            from = s.end(p.1);
        }
        out.push_str(&s.chars(from, s.len()));
        letters_of_d(page, &out).unwrap_or(out)
    };
    let told = Told { names: names(line), notes: vec!["像 F(D) を集合と見て、重なりは 1 回だけ数えた面積です。数値の近似です".into()] };
    let three = |v: f64| short(num_complex::Complex64::new((v * 1e4).round() / 1e4, 0.0));
    let (mid, up) = (put(0.0), put(1.0));
    let new = match (compared(&mid), compared(&up)) {
        (Some((a, op, b)), Some((c, _, d))) => {
            let v = [a, b, c, d].map(|t| plain_number(page, t)).into_iter().collect::<Result<Vec<_>, _>>()?;
            let error = (v[2] - v[0]).abs() + (v[3] - v[1]).abs() + 1e-9 * v[0].abs().max(v[1].abs());
            let gap = v[0] - v[1];
            let shown = format!("左 ≈ {}、右 ≈ {}", three(v[0]), three(v[1]));
            let clear = gap.abs() > 10.0 * error;
            let kind = match (op, clear) {
                ("=", false) => format!("近似では一致します（{shown}）。数値の計算なので、ちょうど等しいことの証明ではありません"),
                ("=", true) => format!("成り立たない（偽）。差が、計算の誤差よりずっと大きい（{shown}）"),
                ("≠", true) => format!("成り立つ（真）。差が、計算の誤差よりずっと大きい（{shown}）"),
                (_, true) if holds(v[0], op, v[1], 0.0) => format!("成り立つ（真）。差が、計算の誤差よりずっと大きい（{shown}）"),
                (_, true) => format!("成り立たない（偽）。差が、計算の誤差よりずっと大きい（{shown}）"),
                _ => format!("数値では決められません。差が、計算の誤差より小さい（{shown}）"),
            };
            said(kind, String::new())
        }
        _ if mid.contains(['=', '<', '>', '≠']) => return Ok(None),
        _ => said(format!("≈ {}（近似）", three(plain_number(page, &mid)?)), String::new()),
    };
    Ok(Some((new, told)))
}

/// $F(D)=S$ は、関数の定義でなく集合の等式。$\partial F(D)=F(\partial D)$ は、数値で反例を探す
fn images(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let packed = tight(line);
    let Some((a, b)) = sides(&packed) else { return Ok(None) };
    let rim = |t: &str| t.strip_prefix('∂').and_then(|r| image_of(page, r));
    let moved = |t: &str| {
        let s = Scan::new(t)?;
        let Some(Tok::Var(f)) = s.tok(0) else { return None };
        let inside = t.strip_prefix(&s.chars(0, s.end(0)))?.strip_prefix("(∂")?.strip_suffix(')')?;
        image_of(page, &format!("{}({})", crate::views::written(f), bare(inside)))
    };
    let pair = rim(a).zip(moved(b)).or_else(|| rim(b).zip(moved(a)));
    if let Some(((f, d), (g, e))) = pair {
        if f.name != g.name || tight(&d) != tight(&e) {
            return Ok(None);
        }
        let source = format!("{}({})={}", crate::views::written(&f.name), f.args.join(","), f.body);
        let kind = page.with("0", |_| measures::rims(&source, &d, page.params))?;
        return Ok(Some((said(kind, String::new()), Told { names: names(line), notes: Vec::new() })));
    }
    // 左が F(D) だけの等式: 左右を入れ替えると、今までの集合の等式の道が読む
    if image_of(page, a).is_some() && crate::views::set_of_sets::name_of(a).is_none() && b.contains(['⦃', '×', '∪', '∩', '∖']) && page.lines.iter().filter(|l| tight(l) == packed).count() <= 1 {
        return Ok(Some((format!("{b}={a}"), Told::default())));
    }
    Ok(None)
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let whole = page;
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        // 写像を使う行だけ: 名前のどれかが、平面の写像か、個数の関数
        let has = |w: &str| line.contains(w);
        let near = has("@diff(") || has("∂") || has("_(") || has("^(-1)") || has("abs") || has("{count}") || has("@intset") || has("rea") || has("lambda") || has("∈") || has("∉") || has("=") || has("(");
        let defines = |line: &str| crate::parser::definition_head(line).is_some_and(|(n, a)| page.function(&n).is_some_and(|f| f.0 == a && !counting(page, &f.1)));
        if !near || line.is_empty() || defines(line) && image_name(page, line).is_none() {
            continue;
        }
        let uses = names(line);
        if !uses.iter().any(|n| page.function(n).is_some()) && !has("{Area}") && !has("@intset") && !uses.iter().any(|n| page.value(n).is_some_and(|v| v.contains('('))) {
            continue;
        }
        let rest;
        let page = if crate::parser::definition_head(line).is_some_and(|(n, a)| page.function(&n).is_some_and(|f| f.0 == a)) {
            page
        } else {
            rest = Page { lines: page.lines.iter().filter(|l| l.as_str() != line).cloned().collect(), params: page.params };
            &rest
        };
        let mut found = operators(page, line)?;
        for step in [slopes, fibres, member, areas, images] {
            if found.is_some() {
                break;
            }
            found = step(page, line)?;
        }
        if found.is_none() {
            found = letters_of_d(page, line).map(|t| (t, Told::default()));
        }
        if let Some((t, told)) = found.filter(|f| f.0.trim() != line) {
            if image_name(page, line).is_some() {
                // 一覧の側の同じ行も、関数の定義と読まない
                edit.lines.extend(whole.lines.iter().position(|l| l == line).map(|k| (k, String::new())));
            }
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}

/// 行が、定義済みの写像 F と集合 D の $F(D)=\dots$ なら、写像の名前
fn image_name(page: &Page, line: &str) -> Option<String> {
    let (a, _) = line.split_once('=')?;
    image_of(page, a).filter(|_| crate::views::set_of_sets::name_of(a).is_none()).map(|m| m.0.name)
}

/// 像だけの行 $F(D)$・$E=F(D)$・$\{f(z)\mid z\in D\}$・$\{w\mid\exists z\in D,\ f(z)=w\}$ の、写像の行の文と領域の文（写し方の図 [`crate::views::complex_map`]）
pub(crate) fn image_row(line: &str, params: &crate::eval::Params) -> Option<(String, String)> {
    image_in(&Page { lines: crate::expand::current_defs().views.lines().iter().map(|l| l.trim().to_string()).collect(), params }, line)
}

/// [`image_row`] を、一覧 `page` の中で
pub(super) fn image_in(page: &Page, line: &str) -> Option<(String, String)> {
    let line = line.trim();
    // E=F(D) の E は、集合の名前だけ
    let body = match line.split_once('=') {
        Some((l, r)) if crate::views::set_of_sets::name_of(l).is_some() => r.trim(),
        _ => line,
    };
    let page = Page { lines: page.lines.iter().filter(|l| l.as_str() != line).cloned().collect(), params: page.params };
    if let Some((m, set)) = image_of(&page, body) {
        return Some((format!("{}({})={}", crate::views::written(&m.name), m.args.join(","), m.body), set));
    }
    let inside = body.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (left, cond) = inside.split_once('∣')?;
    let (left, cond) = (left.trim(), bare(cond));
    if cond.contains('∣') && !cond.contains('⦃') {
        return None;
    }
    match crate::views::set_of_sets::name_of(left) {
        // {w ∣ (w∈ℂ) ∧ ∃z∈D f(z)=w}
        Some(w) => {
            let s = Scan::new(&cond)?;
            let k = (0..s.len_tokens()).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "exists"))?;
            let e = s.close(k + 1)?;
            // 前に書けるのは w∈ℂ だけ
            let before = tight(&s.until(k)).replace(['(', ')', '∧', ','], "");
            if !before.is_empty() && before != format!("{w}∈ℂ") {
                return None;
            }
            let range = s.chars(s.end(k + 1), s.start(e));
            let (z, set) = range.split_once('∈')?;
            let end = if before.is_empty() && s.tok(0) != Some(&Tok::LParen) { s.len() } else { s.chars(0, s.len()).trim_end().chars().count() };
            let rest = s.chars(s.end(e), end);
            let mut rest = rest.trim().to_string();
            // 外側の (… ∧ (∃… f(z)=w)) の閉じ括弧
            while rest.ends_with(')') && Scan::new(&rest).is_none_or(|r| (0..r.len_tokens()).filter(|&k| r.tok(k) == Some(&Tok::RParen)).count() > (0..r.len_tokens()).filter(|&k| r.tok(k) == Some(&Tok::LParen)).count()) {
                rest.pop();
            }
            let (a, b) = sides(&rest)?;
            let value = if tight(b) == w { a } else if tight(a) == w { b } else { return None };
            unnamed(z.trim(), value, set.trim().to_string())
        }
        // {f(z) ∣ z∈D}・{z^2 ∣ z∈ℂ, |z|≤1}
        None => {
            let flat = tight(&cond);
            let z = ["z", "w", "zeta"].into_iter().find(|z| flat.trim_start_matches('(').starts_with(&format!("{z}∈")))?;
            let set = match flat.strip_prefix(&format!("{z}∈")).filter(|n| crate::views::set_of_sets::name_of(n).is_some()) {
                Some(name) => name.to_string(),
                None => format!("⦃{z}∣{cond}⦄"),
            };
            unnamed(z, left, set)
        }
    }
}

/// 名前の無い写像 $z\mapsto$ `value` の行の文（変数は z に直す）
fn unnamed(z: &str, value: &str, set: String) -> Option<(String, String)> {
    let s = Scan::new(value)?;
    let mut out = String::new();
    let mut from = 0;
    let mut any = false;
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::Var(z.into())) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push('z');
            from = s.end(k);
            any = true;
        }
    }
    out.push_str(&s.chars(from, s.len()));
    any.then(|| (format!("@conformal({})", out.trim()), set))
}
