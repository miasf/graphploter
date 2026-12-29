//! 道の反復積分 $S^{ij}=\int_{s<t}dX^i_s\,dX^j_t$（何次でも）。
//!
//! | 書き方 | 計算エンジンの文（`latex.ts` の `iteratedText.ts`・[`super::super::subscripted`] が作る） |
//! |---|---|
//! | $\int_{s<t}dX^1_s\,dX^2_t$ | `@iterint(X,1,X,2)`（早い時刻から、道と成分の番号。番号の無い道は 0） |
//! | $\int_0^1\!\int_0^tdX^1_s\,dX^2_t$・$\int_{0<s<t<1}\cdots$ | `@iterintin(0,1,X,1,X,2)` |
//! | $\operatorname{sig}_{12}(X)$ | `{sig}_(12)(X)`（1 桁ずつが成分の番号） |
//!
//! - 点の並び $X=[(0,0),(1,0),(1,1)]$ は折れ線の道。値は [`fieldnum::path_words`] の規則で、足す・掛ける・割るだけの厳密な計算
//! - 関数 $X(t)=(\dots)$ は、行に書いた範囲（無ければ $0\le t\le1$）の道。$\int_a^tdX^i=X^i(t)-X^i(a)$ から 1 重ずつ積み、今までの積分が計算する
//! - 道のつなぎ $\operatorname{concat}(X,Y)$（$Y$ を平行移動して $X$ の終点から）・逆向き $\operatorname{reverse}(X)$ は、折れ線どうし

use fieldnum::path_words::{along, Numbers, Word};

use super::super::{Row, Shaped};
use super::{even, Show};
use crate::exact::convert::Converter;
use crate::exact::term::{add as sum, mul as product, Term};
use crate::exact::Stop;
use crate::expand::{Expander, Val};
use crate::parser::Expr;
use crate::scene::{Arrow, Follow, Frames, Label, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, P3};

pub(crate) const WHOLE: &str = "iterint";
pub(crate) const BETWEEN: &str = "iterintin";
pub(crate) const SIG: &str = "sig";

pub(crate) fn is_name(op: &str) -> bool {
    matches!(op, WHOLE | BETWEEN | SIG)
}

const NEEDS_PATH: &str = "反復積分の道は、点の並び X = [(0, 0), (1, 0), (1, 1)] か、関数 X(t) = (t, t²) で決めてください";
const NEEDS_WORD: &str = "反復積分には、成分の番号を書いてください（sig₁₂(X) は ∫_{s<t} dX¹ dX²）";
const ASSUMED: &str = "範囲を書いていない関数の道は 0 ≤ t ≤ 1 としました（X(t) = …, 0 ≤ t ≤ 2 のように書けば、その範囲）";
const CORNERS: &str = "折れ線の道は、時刻の決め方（どこをいつ通るか）を書いていないので、道の全体でだけ計算できます（範囲を ∫_{s<t} か 0 から 1 にしてください）";

/// 道
#[derive(Debug, Clone)]
pub(crate) enum Path {
    /// 折れ線の点（成分の式）
    Corners(Vec<Vec<Expr>>),
    /// 関数の成分（文字は [`TIME`]）と両端。`assumed` は、行に範囲が無く $0\le t\le1$ とした道
    Curve { parts: Vec<Expr>, ends: (Expr, Expr), assumed: bool },
}

/// 関数の道の時刻の文字（利用者は書けない）
const TIME: &str = "#0";

impl Path {
    pub(crate) fn dims(&self) -> usize {
        match self {
            Path::Corners(p) => p.first().map_or(0, Vec::len),
            Path::Curve { parts, .. } => parts.len(),
        }
    }
}

fn vector(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Tuple(v) => v.clone(),
        Expr::Matrix { rows, cols, items } if *rows == 1 || *cols == 1 => items.clone(),
        e => vec![e.clone()],
    }
}

/// 関数の定義の行 `X(t)=(…),0<=t<=2`: 文字・右辺の文・範囲の文
fn written_curve(x: &Expander, name: &str) -> Option<(String, String, Option<(String, String)>)> {
    x.defs.views.lines().iter().find_map(|line| {
        let (left, right) = line.split_once('=')?;
        let (head, letter) = left.trim().strip_suffix(')')?.split_once('(')?;
        let letter = letter.trim();
        if super::super::unwritten(head.trim()) != name || letter.is_empty() || !letter.chars().all(char::is_alphabetic) {
            return None;
        }
        let parts = super::super::split_args(right)?;
        let (body, more) = parts.split_first()?;
        let range = more.last().and_then(|p| {
            let ends: Vec<&str> = p.text.split(['<', '≤']).map(|t| t.trim_start_matches('=').trim()).collect();
            match ends.as_slice() {
                [lo, mid, hi] if *mid == letter => Some((lo.to_string(), hi.to_string())),
                _ => None,
            }
        });
        Some((letter.to_string(), body.text.clone(), range))
    })
}

/// 画面は範囲つきの行 `X(t)=(t,t²), 0≤t≤2` を、成分ごとの場合分け `(@cases(t,0<=t<=2),@cases(t^(2),0<=t<=2))` にして渡す。
/// 文字 `letter` の範囲を取り出し、場合が 1 つなら中身だけにする。どの場合にも両端があるときだけ（場合が 2 つ以上なら、始めから終わりまで）
fn ranged(x: &mut Expander, e: &Expr, letter: &str, found: &mut Vec<(f64, f64, Expr, Expr)>) -> Expr {
    match e {
        Expr::Tuple(items) => Expr::Tuple(items.iter().map(|i| ranged(x, i, letter, found)).collect()),
        Expr::Op { op, args } if op == "cases" => {
            let mut bounds = Vec::new();
            for case in args {
                let Expr::Op { args: case, .. } = case else { return e.clone() };
                let [_, Expr::Op { op: rel, args: chain }] = case.as_slice() else { return e.clone() };
                let (Some(rels), [lo, Expr::Var(v), hi]) = (rel.strip_prefix("rel:"), chain.as_slice()) else { return e.clone() };
                let up = rels.chars().all(|c| matches!(c, '<' | '≤'));
                if v != letter || !(up || rels.chars().all(|c| matches!(c, '>' | '≥'))) {
                    return e.clone();
                }
                let (lo, hi) = if up { (lo, hi) } else { (hi, lo) };
                let mut real = |e: &Expr| x.scalar(e).ok().and_then(|v| x.constant_value(&v)).filter(|v| v.im == 0.0).map(|v| v.re);
                let (Some(a), Some(b)) = (real(lo), real(hi)) else { return e.clone() };
                bounds.push((a, b, lo.clone(), hi.clone()));
            }
            let first = bounds.iter().min_by(|p, q| p.0.total_cmp(&q.0)).cloned();
            let last = bounds.iter().max_by(|p, q| p.1.total_cmp(&q.1)).cloned();
            if let (Some(p), Some(q)) = (first, last) {
                found.push((p.0, q.1, p.2, q.3));
            }
            match args.as_slice() {
                [Expr::Op { args: case, .. }] => case[0].clone(),
                _ => e.clone(),
            }
        }
        e => e.clone(),
    }
}

fn unit() -> (Expr, Expr) {
    (Expr::Num(0.0), Expr::Num(1.0))
}

/// 名前だけの X が、行 `X(t)=…` で決めた関数のとき（座標と同じ字の `x(t)=t^2` も、範囲つきの曲線の行も）
fn curve(x: &mut Expander, name: &str) -> Option<Path> {
    let made = written_curve(x, name);
    let read = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).ok();
    let written = match made.as_ref().and_then(|m| m.2.clone()) {
        Some((lo, hi)) => {
            let (lo, hi) = (read(&lo)?, read(&hi)?);
            Some((x.scalar(&lo).ok()?, x.scalar(&hi).ok()?))
        }
        None => None,
    };
    let opened = made.and_then(|(letter, body, _)| {
        let mut found = Vec::new();
        let e = ranged(x, &read(&body)?, &letter, &mut found);
        // 成分ごとに範囲が違えば、共通の範囲
        let low = found.iter().max_by(|p, q| p.0.total_cmp(&q.0)).cloned();
        let high = found.iter().min_by(|p, q| p.1.total_cmp(&q.1)).cloned();
        Some((e.substitute(&|n| (n == letter).then(|| Expr::Var(TIME.into()))), low.zip(high).map(|(p, q)| (p.2, q.3))))
    });
    let own = opened.as_ref().and_then(|o| o.1.clone());
    let assumed = written.is_none() && own.is_none();
    let ends = own.clone().or(written).unwrap_or_else(unit);
    if own.is_none() {
        if let Ok(Val::Fn { arity: 1, body }) = x.val(&Expr::Var(name.into())) {
            return Some(Path::Curve { parts: vector(&body), ends, assumed });
        }
    }
    let Val::S(v) = x.val(&opened?.0).ok()? else { return None };
    crate::expand::note_used(name);
    (!matches!(v, Expr::List(..))).then(|| Path::Curve { parts: vector(&v), ends, assumed })
}

/// 式の道
pub(crate) fn path(x: &mut Expander, e: &Expr) -> Result<Path, String> {
    // 名前だけの X が、関数 X(t) のとき
    if let Expr::Var(name) = e {
        if !x.params.contains_key(name) {
            if let Some(p) = curve(x, name) {
                return Ok(p);
            }
        }
    }
    let list = match x.val(e)? {
        Val::S(Expr::List(items, _)) => items,
        // 行列は、行ごとに 1 つの点
        Val::S(Expr::Matrix { cols, items, .. }) if cols > 1 => items.chunks(cols).map(|r| Expr::Tuple(r.to_vec())).collect(),
        Val::Fn { arity: 1, body } => return Ok(Path::Curve { parts: vector(&body), ends: unit(), assumed: true }),
        _ => return Err(NEEDS_PATH.into()),
    };
    let points: Vec<Vec<Expr>> = list.iter().map(vector).collect();
    let d = points.first().map_or(0, Vec::len);
    if d == 0 || points.iter().any(|p| p.len() != d) {
        return Err("道の点は、どれも成分の数を同じにしてください".into());
    }
    Ok(Path::Corners(points))
}

/// 式の計算（文字の入った点のとき）
struct Letters;

impl Numbers for Letters {
    type N = Expr;
    fn zero(&self) -> Expr {
        Expr::Num(0.0)
    }
    fn one(&self) -> Expr {
        Expr::Num(1.0)
    }
    fn add(&self, a: &Expr, b: &Expr) -> Expr {
        crate::diff::add(a.clone(), b.clone())
    }
    fn mul(&self, a: &Expr, b: &Expr) -> Expr {
        crate::diff::mul(a.clone(), b.clone())
    }
    fn over(&self, a: &Expr, k: u64) -> Expr {
        if k == 1 { a.clone() } else { crate::diff::div(a.clone(), Expr::Num(k as f64)) }
    }
}

/// 厳密値の計算
struct Terms;

impl Numbers for Terms {
    type N = Term;
    fn zero(&self) -> Term {
        Term::zero()
    }
    fn one(&self) -> Term {
        Term::one()
    }
    fn add(&self, a: &Term, b: &Term) -> Term {
        sum(vec![a.clone(), b.clone()])
    }
    fn mul(&self, a: &Term, b: &Term) -> Term {
        crate::exact::commands::expand(&product(vec![a.clone(), b.clone()]))
    }
    fn over(&self, a: &Term, k: u64) -> Term {
        product(vec![Term::rat(1, k), a.clone()])
    }
}

/// 語の 1 文字ごとの、道と成分（0 から）
struct Asked {
    /// 語の文字ごとの、下の並びの番号
    word: Vec<usize>,
    /// 使う成分（全部の道の成分を 1 つの道に並べたもの）
    parts: Vec<(Expr, usize)>,
    between: Option<(Expr, Expr)>,
}

/// 命令の引数
fn asked(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Asked, String> {
    let whole = |x: &mut Expander, e: &Expr| -> Result<usize, String> {
        let v = x.scalar(e)?;
        x.constant_value(&v).filter(|v| v.im == 0.0 && v.re >= 0.0 && v.re.fract() == 0.0 && v.re < 1e9).map(|v| v.re as usize).ok_or_else(|| "反復積分の成分の番号は、1 から始まる整数にしてください".into())
    };
    let (between, pairs): (Option<(Expr, Expr)>, Vec<(Expr, usize)>) = match (op, args) {
        (SIG, [word, path]) => {
            let digits = match word {
                // sig_{1,2}
                Expr::Tuple(v) => v.iter().map(|e| whole(x, e)).collect::<Result<Vec<_>, _>>()?,
                e => whole(x, e)?.to_string().chars().map(|c| c as usize - '0' as usize).collect(),
            };
            if digits.contains(&0) {
                return Err(NEEDS_WORD.into());
            }
            (None, digits.into_iter().map(|k| (path.clone(), k)).collect())
        }
        (SIG, _) => return Err(NEEDS_WORD.into()),
        (BETWEEN, [lo, hi, rest @ ..]) if rest.len() % 2 == 0 => (Some((x.scalar(lo)?, x.scalar(hi)?)), rest.chunks(2).map(|p| Ok((p[0].clone(), whole(x, &p[1])?))).collect::<Result<_, String>>()?),
        (_, rest) if rest.len() % 2 == 0 => (None, rest.chunks(2).map(|p| Ok((p[0].clone(), whole(x, &p[1])?))).collect::<Result<_, String>>()?),
        _ => return Err(NEEDS_WORD.into()),
    };
    let mut parts: Vec<(Expr, usize)> = Vec::new();
    let word = pairs
        .into_iter()
        .map(|p| {
            parts.iter().position(|q| *q == p).unwrap_or_else(|| {
                parts.push(p);
                parts.len() - 1
            })
        })
        .collect::<Vec<_>>();
    if word.is_empty() {
        return Err(NEEDS_WORD.into());
    }
    Ok(Asked { word, parts, between })
}

fn is_number(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(n) if *n == v)
}

/// 使う成分を並べた 1 つの道
fn joined(x: &mut Expander, a: &Asked) -> Result<Path, String> {
    let mut out: Option<Path> = None;
    for (e, k) in &a.parts {
        let p = path(x, e)?;
        let d = p.dims();
        let k = match k {
            // 番号の無い dx_s は、成分が 1 つの道
            0 if d == 1 => 0,
            0 => return Err(NEEDS_WORD.into()),
            k if *k <= d => k - 1,
            k => return Err(format!("道の成分は {d} 個なので、{k} 番目の成分はありません")),
        };
        match (&mut out, p) {
            (None, Path::Corners(p)) => out = Some(Path::Corners(p.into_iter().map(|q| vec![q[k].clone()]).collect())),
            (None, Path::Curve { parts, ends, assumed }) => out = Some(Path::Curve { parts: vec![parts[k].clone()], ends, assumed }),
            (Some(Path::Corners(o)), Path::Corners(p)) if o.len() == p.len() => o.iter_mut().zip(p).for_each(|(o, q)| o.push(q[k].clone())),
            (Some(Path::Curve { parts: o, ends: e, .. }), Path::Curve { parts, ends, .. }) if *e == ends || a.between.is_some() => o.push(parts[k].clone()),
            _ => return Err("2 つの道の時刻の範囲（折れ線なら点の数）が違うので、同じ時刻の順に並べられません".into()),
        }
    }
    let mut out = out.ok_or(NEEDS_WORD)?;
    if let Some((lo, hi)) = &a.between {
        match &mut out {
            Path::Curve { ends, assumed, .. } => {
                *ends = (lo.clone(), hi.clone());
                *assumed = false;
            }
            Path::Corners(_) if is_number(lo, 0.0) && is_number(hi, 1.0) => {}
            Path::Corners(_) => return Err(CORNERS.into()),
        }
    }
    Ok(out)
}

/// 関数の道の値の式: $J_1(t)=X^{i_1}(t)-X^{i_1}(a)$、$J_n(t)=\int_a^tJ_{n-1}(s)\,\frac{dX^{i_n}}{ds}\,ds$
fn nested(parts: &[Expr], (lo, hi): &(Expr, Expr), word: &[usize]) -> Result<Expr, String> {
    let at = |e: &Expr, v: &Expr| e.substitute(&|n| (n == TIME).then(|| v.clone()));
    // k 文字目までの値を、上の端 `end` の式に
    fn made(parts: &[Expr], lo: &Expr, word: &[usize], end: &Expr, at: &dyn Fn(&Expr, &Expr) -> Expr) -> Result<Expr, String> {
        let (last, rest) = word.split_last().ok_or(NEEDS_WORD)?;
        let own = &parts[*last];
        if rest.is_empty() {
            return Ok(crate::diff::sub(at(own, end), at(own, lo)));
        }
        let var = format!("itertime{}", rest.len());
        let slope = crate::diff::diff(&at(own, &Expr::Var(var.clone())), &var)?;
        let inner = made(parts, lo, rest, &Expr::Var(var.clone()), at)?;
        Ok(Expr::Binder { op: "int".into(), var, args: vec![lo.clone(), end.clone()], body: Box::new(crate::diff::mul(inner, slope)) })
    }
    made(parts, lo, word, hi, &at)
}

/// 関数の道が、範囲の中で跳ばないことを確かめる（跳ぶ道では $\int dX$ が $X'$ の積分にならない）
fn unbroken(x: &Expander, parts: &[Expr], ends: &(Expr, Expr)) -> Result<(), String> {
    let real = |e: &Expr| x.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re);
    let Some((a, b)) = real(&ends.0).zip(real(&ends.1)) else { return Ok(()) };
    for p in parts {
        let found = crate::breakpoints::find(p, TIME, x.params, a.min(b), a.max(b));
        let near = 1e-9 * (b - a).abs();
        let spots: Vec<f64> = found.points.iter().filter(|t| **t > a.min(b) + near && **t < a.max(b) - near).copied().collect();
        if spots.is_empty() {
            continue;
        }
        let Ok(prog) = crate::eval::Program::compile_with(p, &[TIME], x.params) else { continue };
        let (before, after): (Vec<f64>, Vec<f64>) = spots.iter().map(|t| (t - near, t + near)).unzip();
        let (mut l, mut r) = (vec![0.0; spots.len()], vec![0.0; spots.len()]);
        prog.eval_batch_real(&[&before], &mut l);
        prog.eval_batch_real(&[&after], &mut r);
        if let Some(k) = (0..spots.len()).find(|&k| !((l[k] - r[k]).abs() <= 1e-4 * (1.0 + l[k].abs()))) {
            return Err(format!("道が t = {} で跳ぶので、反復積分を決められません（つながった道にしてください）", crate::limit::number_text(spots[k])));
        }
    }
    Ok(())
}

/// 式の中の値
fn value(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    let a = asked(x, op, args)?;
    match joined(x, &a)? {
        Path::Corners(points) => {
            let numbers: Option<Vec<Vec<f64>>> = points.iter().map(|p| p.iter().map(|e| x.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re)).collect()).collect();
            if let Some(p) = numbers {
                let v = along(&p, &a.word);
                return Ok(Val::S(if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }));
            }
            let mut w = Word::new(&Letters, &a.word);
            for s in points.windows(2) {
                let step: Vec<Expr> = s[1].iter().zip(&s[0]).map(|(b, a)| crate::diff::sub(b.clone(), a.clone())).collect();
                w.push(&Letters, &step);
            }
            Ok(Val::S(w.value().clone()))
        }
        Path::Curve { parts, ends, assumed } => {
            if assumed {
                crate::expand::add_note(ASSUMED);
            }
            unbroken(x, &parts, &ends)?;
            let e = nested(&parts, &ends, &a.word)?;
            x.val(&e)
        }
    }
}

pub(crate) fn whole(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    value(x, WHOLE, args)
}

pub(crate) fn between(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    value(x, BETWEEN, args)
}

pub(crate) fn sig(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    value(x, SIG, args)
}

/// 厳密値
pub(crate) fn exact(c: &mut Converter, op: &str, args: &[Expr]) -> Result<Term, Stop> {
    let (defs, params) = c.context();
    let mut x = Expander::new(defs, params);
    let a = asked(&mut x, op, args).map_err(Stop::NotFound)?;
    match joined(&mut x, &a).map_err(Stop::NotFound)? {
        Path::Corners(points) => {
            let points = points.iter().map(|p| p.iter().map(|e| c.term(e)).collect::<Result<Vec<_>, _>>()).collect::<Result<Vec<_>, _>>()?;
            let mut w = Word::new(&Terms, &a.word);
            for s in points.windows(2) {
                let step: Vec<Term> = s[1].iter().zip(&s[0]).map(|(b, a)| sum(vec![b.clone(), product(vec![Term::int(-1), a.clone()])])).collect();
                w.push(&Terms, &step);
            }
            Ok(w.value().clone())
        }
        Path::Curve { parts, ends, .. } => {
            unbroken(&x, &parts, &ends).map_err(Stop::NotFound)?;
            let e = nested(&parts, &ends, &a.word).map_err(Stop::NotFound)?;
            c.term(&e)
        }
    }
}

fn corners(x: &mut Expander, e: &Expr, what: &str) -> Result<Vec<Vec<Expr>>, String> {
    match path(x, e)? {
        Path::Corners(p) => Ok(p),
        Path::Curve { .. } => Err(format!("{what} は、点の並びで書いた折れ線の道で使えます（関数の道は、Y(t) = X(1 − t) のように式で書いてください）")),
    }
}

fn listed(points: Vec<Vec<Expr>>) -> Val {
    Val::S(Expr::list(points.into_iter().map(|p| if p.len() == 1 { p[0].clone() } else { Expr::Tuple(p) }).collect()))
}

/// 道のつなぎ
pub(crate) fn concat(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [first, rest @ ..] = args else { return Err("concat(X, Y) には、つなぐ道を書いてください".into()) };
    let mut out = corners(x, first, "concat")?;
    for e in rest {
        let next = corners(x, e, "concat")?;
        if next[0].len() != out[0].len() {
            return Err("つなぐ道は、成分の数を同じにしてください".into());
        }
        let shift: Vec<Expr> = out[out.len() - 1].iter().zip(&next[0]).map(|(a, b)| crate::diff::sub(a.clone(), b.clone())).collect();
        out.extend(next[1..].iter().map(|p| p.iter().zip(&shift).map(|(v, s)| crate::diff::add(v.clone(), s.clone())).collect()));
    }
    Ok(listed(out))
}

/// 逆向きの道
pub(crate) fn reverse(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [e] = args else { return Err("reverse(X) には、道を 1 つ書いてください".into()) };
    let mut p = corners(x, e, "reverse")?;
    p.reverse();
    Ok(listed(p))
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

/// 関数の道を描く点の数
const FINE: usize = 480;

/// 行の全体が反復積分 1 つ・道だけの `sig(X)` なら、その道と、図の見る 2 成分
struct Seen {
    path: Expr,
    /// 語（1 から。`sig(X)` なら無し）
    word: Vec<usize>,
    between: Option<(Expr, Expr)>,
}

fn seen(row: &Row) -> Option<Seen> {
    let text = row.source;
    if !(text.contains("@iterint") || text.contains("{sig}")) || text.contains('=') {
        return None;
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let Expr::Op { op, args } = &e else { return None };
    let whole = |e: &Expr| if let Expr::Num(v) = e { (v.fract() == 0.0 && *v >= 0.0).then_some(*v as usize) } else { None };
    match (op.as_str(), args.as_slice()) {
        (SIG, [path]) => Some(Seen { path: path.clone(), word: Vec::new(), between: None }),
        (SIG, [w, path]) => Some(Seen { path: path.clone(), word: whole(w)?.to_string().bytes().map(|b| (b - b'0') as usize).collect(), between: None }),
        (WHOLE, pairs) | (BETWEEN, [_, _, pairs @ ..]) if pairs.chunks(2).all(|p| p[0] == pairs[0]) => {
            let between = (op == BETWEEN).then(|| (args[0].clone(), args[1].clone()));
            Some(Seen { path: pairs.first()?.clone(), word: pairs.chunks(2).map(|p| whole(p.get(1)?)).collect::<Option<_>>()?, between })
        }
        _ => None,
    }
}

/// 道の点（数）。関数の道は細かい折れ線にする
fn drawn(x: &mut Expander, p: Path, between: &Option<(Expr, Expr)>) -> Result<(Vec<Vec<f64>>, bool), String> {
    match p {
        Path::Corners(p) => {
            let all: Option<Vec<Vec<f64>>> = p.iter().map(|p| p.iter().map(|e| x.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re)).collect()).collect();
            Ok((all.ok_or("道の点の値が決まりません（文字はスライダーにしてください）")?, true))
        }
        Path::Curve { parts, ends, .. } => {
            let (lo, hi) = between.clone().unwrap_or(ends);
            let mut real = |e: &Expr| -> Result<f64, String> {
                let v = x.scalar(e)?;
                x.constant_value(&v).filter(|v| v.im == 0.0).map(|v| v.re).ok_or_else(|| "道の範囲の端が、数に決まりません".into())
            };
            let (a, b) = (real(&lo)?, real(&hi)?);
            let ts: Vec<f64> = (0..=FINE).map(|k| if k == FINE { b } else { a + (b - a) * k as f64 / FINE as f64 }).collect();
            let columns = parts
                .iter()
                .map(|e| {
                    let prog = crate::eval::Program::compile_with(e, &[TIME], x.params)?;
                    crate::expand::note_params(prog.used_params());
                    let mut out = vec![0.0; ts.len()];
                    prog.eval_batch_real(&[&ts], &mut out);
                    Ok(out)
                })
                .collect::<Result<Vec<_>, String>>()?;
            Ok(((0..ts.len()).map(|k| columns.iter().map(|c| c[k]).collect()).collect(), false))
        }
    }
}

fn name(word: &[usize]) -> String {
    let up = |k: &usize| k.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize]).collect::<String>();
    format!("S{}", word.iter().map(up).collect::<String>())
}

/// 反復積分の行
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = seen(row) else { return Ok(Shaped::No) };
    let only = s.word.is_empty();
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let p = path(&mut x, &s.path)?;
    let d = p.dims();
    if d < 2 || s.word.iter().any(|k| *k == 0 || *k > d) {
        return if only { Err("sig(X) の道は、成分を 2 つ以上にしてください".into()) } else { Ok(Shaped::No) };
    }
    super::super::note_sliders(row.source, row.params);
    let mut out = Scene { value_only: true, ..Scene::new(format!("道の反復積分（{d} 成分）")) };
    if !row.draw {
        return Ok(if only { Shaped::Scene(out) } else { Shaped::Over(out) });
    }
    if only && matches!(&p, Path::Curve { assumed: true, .. }) {
        out.note(ASSUMED);
    }
    let (points, broken) = drawn(&mut x, p, &s.between)?;
    if points.iter().flatten().any(|v| !v.is_finite()) {
        return Err("道の途中に、値の決まらない点があります".into());
    }
    // 面積を見る 2 つの成分: 語の、違う 2 つ（無ければ 1・2）
    let first = s.word.first().map_or(0, |k| k - 1);
    let second = s.word.iter().map(|k| k - 1).find(|k| *k != first).unwrap_or(usize::from(first == 0));
    picture(row, &mut out, &points, broken, (first.min(second), first.max(second)), &s.word);
    Ok(if only { Shaped::Scene(out) } else { Shaped::Over(out) })
}

fn picture(row: &Row, out: &mut Scene, points: &[Vec<f64>], broken: bool, (i, j): (usize, usize), word: &[usize]) {
    let show = match row.settings.text("exshow") {
        None => Show::Term,
        _ => Show::of(row),
    };
    let n = super::order(row, 2).clamp(1, 3);
    let about = if broken { "=" } else { "≈" };
    let start = points[0].clone();
    let end = points[points.len() - 1].clone();
    let place = |p: &[f64]| row.place(p);
    let path: Vec<P3> = points.iter().map(|p| place(p)).collect();
    let line = out.line(Layer::new(if show == Show::Whole { Role::Main } else { Role::Aux }, &path).named("道"));
    if broken {
        out.point(Layer::new(Role::Main, &path));
    }
    out.point(Layer::new(Role::Open, &[path[0]]).named("始点"));
    out.point(Layer::new(Role::Closed, &[path[path.len() - 1]]).named("終点"));
    let w = |word: &[usize]| along(points, word);
    let (one, two) = (w(&[i]), w(&[j]));
    let (up, down) = (w(&[i, j]), w(&[j, i]));
    let area = 0.5 * (up - down);
    let (a, b) = (i + 1, j + 1);

    // 同じ 1 次（と 2 次）を持つ、いちばん簡単な道: まっすぐ・三角に折れた道
    let simple = |level: usize| -> Vec<Vec<f64>> {
        let mut v = vec![start.clone(), end.clone()];
        if level >= 2 {
            let long = one.hypot(two);
            let mut top = start.clone();
            if long > 1e-12 {
                // 三角形の符号つきの面積 = 底辺 × 高さ / 2。右へ折れると正
                let high = 2.0 * area / long;
                top[i] = start[i] + one / 2.0 + high * two / long;
                top[j] = start[j] + two / 2.0 - high * one / long;
                v.insert(1, top);
            } else {
                let side = (2.0 * area.abs()).sqrt();
                let mut next = start.clone();
                top[if area >= 0.0 { i } else { j }] += side;
                next[i] += side;
                next[j] += side;
                v.splice(1..1, [top, next]);
            }
        }
        v
    };
    match (show, n) {
        (Show::Whole, _) => {}
        (Show::Term, 1) => out.arrows.push(Arrow { role: Role::Result, tone: 0, from: path[0], to: path[path.len() - 1], tag: format!("({a}, {b}) の増え") }),
        (Show::Term, _) => {
            // 始点から見た三角形を、順に足していく（符号つき。正と負が重なると消し合う）
            let mut fills: Vec<P3> = Vec::new();
            let mut signs: Vec<f32> = Vec::new();
            for s in points.windows(2) {
                let cross = (s[0][i] - start[i]) * (s[1][j] - start[j]) - (s[0][j] - start[j]) * (s[1][i] - start[i]);
                if cross != 0.0 {
                    fills.extend([path[0], place(&s[0]), place(&s[1])]);
                    signs.extend([cross.signum() as f32; 3]);
                }
            }
            if !fills.is_empty() {
                out.fill(Layer { range: Some((-1.0, 1.0)), ..Layer::new(Role::Main, &fills).colored(signs, Palette::Diverging) }.named("囲む面積（左回りが正の赤。青と重なる所は打ち消す）"));
            }
            out.line(Layer::new(Role::Faint, &[path[path.len() - 1], path[0]]).named("終点から始点へ閉じる線"));
        }
        (Show::Sum, k) => {
            let same: Vec<P3> = simple(k.min(2)).iter().map(|p| place(p)).collect();
            out.line(Layer::new(Role::Result, &same).named("足した次数まで同じ値の、簡単な道"));
        }
        (Show::Rest, k) => {
            // 元の道を進んでから、簡単な道を逆に戻る（この輪の反復積分は、足した次数まですべて 0）
            let back: Vec<P3> = simple(k.min(2)).iter().rev().map(|p| place(p)).collect();
            out.line(Layer::new(Role::Result, &back).named("簡単な道を逆に戻る"));
            out.arrows.extend(back.windows(2).map(|s| Arrow { role: Role::Result, tone: 0, from: s[0], to: s[1], tag: String::new() }));
        }
    }
    if points[0].len() == 2 || !row.flat {
        let middle: Vec<f64> = (0..start.len()).map(|k| points.iter().map(|p| p[k]).sum::<f64>() / points.len() as f64).collect();
        if show == Show::Term && n >= 2 {
            out.labels.push(Label { at: place(&middle), text: format!("面積 {}", even(area).trim()), role: Role::Main });
        }
    }

    // 注は、選び方・スライダーで行の数が変わらない
    out.note(format!("1 次: {} {about} {}、{} {about} {}（始点と終点だけで決まる）", name(&[a]), even(one), name(&[b]), even(two)));
    out.note(format!("2 次: {} {about} {}、{} {about} {}（足すと {}{} {about} {}）", name(&[a, b]), even(up), name(&[b, a]), even(down), name(&[a]), name(&[b]), even(one * two)));
    out.note(format!("囲む符号つきの面積 ½({} − {}) {about} {}（通る順で変わる。終点から始点へ、まっすぐ閉じる）", name(&[a, b]), name(&[b, a]), even(area)));
    if n >= 3 || word.len() == 3 {
        let all = [[a, a, b], [a, b, a], [b, a, a], [a, b, b], [b, a, b], [b, b, a]];
        out.note(format!("3 次: {}", all.iter().map(|w3| format!("{} {about} {}", name(w3), even(w(&w3.map(|k| k - 1)).to_owned()))).collect::<Vec<_>>().join("、")));
    }
    if !broken {
        out.note(format!("上の数は、道を {FINE} 本の折れ線にした近似です"));
    }

    // ▶ 道を進む間の、2 次までの値
    let steps: Vec<usize> = if points.len() <= 9 && broken { Vec::new() } else { (0..points.len()).step_by(points.len().div_ceil(60)).chain([points.len() - 1]).collect() };
    let fine: Vec<Vec<f64>> = if steps.is_empty() {
        // 角の少ない折れ線は、1 本を 12 に分けて進む
        points.windows(2).flat_map(|s| (0..12).map(|k| s[0].iter().zip(&s[1]).map(|(a, b)| a + (b - a) * k as f64 / 12.0).collect::<Vec<_>>()).collect::<Vec<_>>()).chain([end.clone()]).collect()
    } else {
        let mut s = steps;
        s.dedup();
        s.iter().map(|k| points[*k].clone()).collect()
    };
    if fine.len() < 2 {
        return;
    }
    let mut walk = [Word::new(&fieldnum::path_words::Plain, &[i, j]), Word::new(&fieldnum::path_words::Plain, &[j, i])];
    let mut values = vec![(0.0, 0.0)];
    for s in fine.windows(2) {
        let step: Vec<f64> = s[1].iter().zip(&s[0]).map(|(b, a)| b - a).collect();
        walk.iter_mut().for_each(|w| w.push(&fieldnum::path_words::Plain, &step));
        values.push((*walk[0].value(), *walk[1].value()));
    }
    let moving = out.line(Layer::new(Role::Main, &fine.iter().map(|p| place(p)).collect::<Vec<_>>()).named("進んだ所まで"));
    let last = fine.len() - 1;
    let times: Vec<f64> = (0..=last).map(|k| k as f64 / last as f64).collect();
    let _ = line;
    out.graphs.push(MiniSeries {
        title: format!("進んだ所までの {}・{}", name(&[a, b]), name(&[b, a])),
        xs: times.clone(),
        series: vec![Series { name: name(&[a, b]), ys: values.iter().map(|v| v.0).collect() }, Series { name: name(&[b, a]), ys: values.iter().map(|v| v.1).collect() }],
        log: [false; 2],
        follow: Follow::Frames,
    });
    out.frames = Some(Frames {
        name: "進んだ割合".into(),
        times,
        at: last,
        tracks: vec![Track { target: Target::Lines(moving), part: Part::Shown, data: (0..=last).flat_map(|k| [0.0, (k + 1) as f64]).collect() }],
        texts: values.iter().map(|(p, q)| format!("{} {}、{} {}", name(&[a, b]), even(*p), name(&[b, a]), even(*q))).collect(),
    });
}
