//! 番号の列の $N$（文書 30 の DF3）: どの $n\ge N$ でも $|a_n-L|<\varepsilon$ となる、いちばん小さい番号。
//!
//! 番号を並べて外れる項を探し、番号の式で決まる列なら、その先の全部を $n=\frac1t$ の区間演算で確かめる。

use super::delta::{covered, Band, State};
use super::range::{Range, Way};
use super::{draw_band, how, Aim};
use crate::expand::{Expander, LimitLine, SequenceHead};
use crate::limit::number_text;
use crate::parser::Expr;
use crate::scene::{Label, Layer, Role, Scene, P3};
use crate::views::Row;

/// 1 つずつ見る番号の数: 番号の式で決まる列と、前の項から決める列（項を 1 つずつ計算する）
const DENSE: usize = 1 << 14;
const SLOW: usize = 1500;
/// 番号の式で決まる列で、飛び飛びに見るいちばん遠い番号
const FAR: f64 = 7e13;

/// 番号の列
pub(in crate::views) enum Terms<'a> {
    /// 番号の式
    Closed { plain: Box<Range>, tail: Box<Range> },
    /// 1 つずつ計算する式（漸化式の項・部分和など）
    Each { row: &'a Row<'a>, var: String, body: Expr },
}

impl<'a> Terms<'a> {
    /// 番号 `var` の式 `body` の列
    pub fn of_body(row: &'a Row<'a>, var: &str, body: &Expr) -> Result<Terms<'a>, String> {
        // a_(n) だけの中身は、番号の式で決まる列なら、その式に
        let explicit = match body {
            Expr::Index { name, index } if matches!(&**index, Expr::Var(v) if v == var) => crate::expand::seq_def(name).and_then(|s| {
                let (n, e) = s.explicit()?;
                let n = n.to_string();
                Some(e.substitute(&|v| (v == n).then(|| Expr::Var(var.into()))))
            }),
            _ => None,
        };
        let written = explicit.as_ref().unwrap_or(body);
        if let Ok(e) = crate::expand::isolated(|| row.expanded(written)) {
            if let [e] = e.as_slice() {
                if row.compile(e, &[var]).is_ok() {
                    if let (Ok(plain), Ok(tail)) = (Range::plain(e, &[var], row.params), Range::toward(e, var, Way::Far(1.0), row.params)) {
                        return Ok(Terms::Closed { plain: Box::new(plain), tail: Box::new(tail) });
                    }
                }
            }
        }
        Ok(Terms::Each { row, var: var.into(), body: body.clone() })
    }

    /// 番号ごとの値（定義されなければ NaN）
    pub fn values(&self, ns: &[f64]) -> Result<Vec<f64>, String> {
        match self {
            Terms::Closed { plain, .. } => {
                let mut out = vec![0.0; ns.len()];
                plain.value.eval_batch_real(&[ns], &mut out);
                out.iter_mut().for_each(|v| *v = if v.is_finite() { *v } else { f64::NAN });
                Ok(out)
            }
            Terms::Each { row, var, body } => crate::expand::isolated(|| {
                let defs = crate::expand::current_defs();
                let mut x = Expander::new(&defs, row.params);
                let mut out = Vec::with_capacity(ns.len());
                for &n in ns {
                    let e = x.scalar(&body.substitute(&|v| (v == var).then_some(Expr::Num(n))))?;
                    let v = super::value_of(&row.compile(&e, &[])?);
                    out.push(if v.is_finite() { v } else { f64::NAN });
                }
                Ok(out)
            }),
        }
    }
}

/// 使える N の答え
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Least {
    /// `n` から先は全部、帯の中
    From { n: f64, proven: bool },
    /// どこまで行っても外れる項がある（調べたいちばん遠い、外れる番号）
    Never { last: f64 },
}

/// いちばん小さい N
pub(super) fn least(terms: &Terms, band: &Band, start: f64) -> Result<Least, String> {
    let closed = matches!(terms, Terms::Closed { .. });
    let dense = if closed { DENSE } else { SLOW };
    let mut ns: Vec<f64> = (0..dense).map(|k| start + k as f64).collect();
    if closed {
        // 2 倍ごとに 8 か所、続く 8 つずつ
        let mut at = start + dense as f64;
        while at < FAR {
            ns.extend((0..8).map(|k| at.floor() + f64::from(k)));
            at *= 1.090_7;
        }
    }
    let values = terms.values(&ns)?;
    let out = |v: f64| !v.is_nan() && !band.has(v);
    let Some(k) = values.iter().rposition(|v| out(*v)) else {
        return Ok(Least::From { n: start, proven: proven(terms, band, start, start + dense as f64)? });
    };
    // 終わりの近くでも外れていれば、N は無いとみる
    if closed && ns[k] > FAR / 64.0 || !closed && k as f64 > 0.75 * dense as f64 {
        return Ok(Least::Never { last: ns[k] });
    }
    // 飛び飛びに見た所なら、間を 2 分法で（その先は外れないとみて）
    let (mut bad, mut good) = (ns[k], ns.get(k + 1).copied().unwrap_or(ns[k] + 1.0));
    while good - bad > 1.0 {
        let mid = (0.5 * (good + bad)).floor();
        if out(terms.values(&[mid])?[0]) { bad = mid } else { good = mid }
    }
    let n = bad + 1.0;
    Ok(Least::From { n, proven: proven(terms, band, n, start + dense as f64)? })
}

/// n から先の全部が帯の中と、区間演算で言えるか
fn proven(terms: &Terms, band: &Band, n: f64, dense: f64) -> Result<bool, String> {
    let Terms::Closed { plain, tail } = terms else { return Ok(false) };
    if tail.blind {
        return Ok(false);
    }
    if n > 0.0 && covered(tail, band, 1.0 / n) {
        return Ok(true);
    }
    // 1 つずつの確かめ（項ごとに符号の変わる (−1)ⁿ などは、倍精度の値が帯の端から離れていればよい）と、その先
    let from = dense.max(n);
    if !covered(tail, band, 1.0 / from) {
        return Ok(false);
    }
    let ns: Vec<f64> = (0..(from - n) as usize).map(|k| n + k as f64).collect();
    let values = terms.values(&ns)?;
    Ok(ns.iter().zip(&values).all(|(&n, &v)| {
        let edge = 1e-11 * (1.0 + v.abs());
        matches!(band.judge(plain.at(n)), State::In | State::Undefined) || band.has(v - edge) && band.has(v + edge)
    }))
}

/// ∀・∃ の文から読んだ N のこと（`views/evidence.rs`）
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::views) struct Asked {
    /// $n>N$ と書いてあるか（使える最小の N は、帯に入り続ける番号の 1 つ前）
    pub after: bool,
    /// 自分で選んだ N（無ければ、使える最小）
    pub from: Option<f64>,
}

/// 絵: 帯・N の先・外れる項
pub(in crate::views) fn draw(row: &Row, s: &mut Scene, terms: &Terms, start: f64, l: f64, exists: bool, aim: &Aim, asked: Asked) -> Result<(), String> {
    let band = aim.band(l);
    let v = row.view;
    let answer = least(terms, &band, start)?;
    let name = aim.index_name.as_str();
    let back = f64::from(u8::from(asked.after));
    // 自分で選んだ N なら、そこから先
    let shown = match (&answer, asked.from) {
        (_, Some(n)) => Some(n + back),
        (Least::From { n, .. }, None) => Some(*n),
        _ => None,
    };
    draw_band(row, s, &band, l, shown.unwrap_or(0.5 * (v[0] + v[1])), aim);
    let head = aim.chosen(l);
    let (a, b) = (v[0].ceil().max(start), v[1].floor());
    let step = ((b - a) / 2000.0).ceil().max(1.0);
    let ns: Vec<f64> = if a <= b { (0..=((b - a) / step) as usize).map(|k| a + k as f64 * step).collect() } else { Vec::new() };
    let seen: Vec<(f64, f64)> = ns.iter().copied().zip(terms.values(&ns)?).filter(|p| !p.1.is_nan()).collect();
    let at = |p: &(f64, f64)| row.place(&[p.0, p.1, 0.0]);
    let bad: Vec<P3> = seen.iter().filter(|p| !band.has(p.1)).map(at).collect();
    if let Some(n) = shown {
        super::draw_reach(row, s, n, f64::INFINITY, &format!("{name} から先"));
        let good: Vec<P3> = seen.iter().filter(|p| p.0 >= n && band.has(p.1)).map(at).collect();
        if !good.is_empty() {
            s.point(Layer::new(Role::Result, &good).named(&if asked.from.is_some() { format!("{name} から先の、帯の中の項") } else { format!("{name} から先の項（全部、帯の中）") }));
        }
        let mark = n - back;
        if v[0] <= mark && mark <= v[1] {
            s.labels.push(Label { at: row.place(&[mark, 0f64.clamp(v[2], v[3]), 0.0]), text: name.into(), role: Role::Aux });
        }
    }
    if let Some(from) = asked.from {
        // 選んだ N の先で外れる項: 近い番号から
        let head = format!("{head}、{name} = {} のとき", whole(from));
        let first = from + back;
        let ends = if let Least::From { n, .. } = answer { n } else { f64::INFINITY };
        let ns: Vec<f64> = (0..SLOW).map(|k| first + k as f64).take_while(|n| *n < ends).collect();
        let values = terms.values(&ns)?;
        match ns.iter().zip(&values).find(|(_, v)| !v.is_nan() && !band.has(**v)) {
            Some((n, y)) => s.note(format!("{head}、外れる項があります: n = {} で値は {}、{} から {} 離れます", whole(*n), number_text(*y), number_text(l), number_text((y - l).abs()))),
            None if first < ends => s.note(format!("{head}、外れる項があります")),
            None => s.note(format!("{head}、その先の項は全部、帯の中")),
        }
    }
    match answer {
        Least::From { n, proven } => {
            let what = format!("使える最小の {name} = {}（{}）", whole(n - back), how(proven));
            s.note(if asked.from.is_some() { what } else { format!("{head} のとき、{what}") });
        }
        Least::Never { last } => {
            let more = if exists { "" } else { "。極限が無いことと合っています" };
            s.note(format!("{head} のとき、どんな {name} でも外れる項が残ります（n = {} まで調べました{more}）", whole(last)));
        }
    }
    if !bad.is_empty() {
        s.point(Layer::new(Role::Warn, &bad).named("帯から外れる項"));
    }
    Ok(())
}

/// 番号の文（大きければ桁で）
pub(super) fn whole(n: f64) -> String {
    if n < 1e9 { format!("{n}") } else { format!("約 {}", crate::sci2(n)) }
}

/// 極限の値（無ければ、試す L と偽）
fn limit_of(row: &Row, var: &str, body: &Expr) -> Result<(f64, bool), String> {
    let own = row.settings.text("nbval").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| !v.is_nan());
    if let Some(v) = own {
        return Ok((v, true));
    }
    let line = crate::expand::isolated(|| crate::expand::limit_line("lim", var, &[Expr::Num(f64::INFINITY)], body, row.params))?;
    match line {
        LimitLine::Panel(_, r) => Ok(super::candidate(&r)),
        _ => Err("数とスライダーだけで決まる列で使えます".into()),
    }
}

/// 番号の列の点の行 a_n = …
pub(super) fn terms(row: &Row, head: &SequenceHead) -> Result<Scene, String> {
    let mut s = Scene::default();
    let body = Expr::Index { name: head.name.clone(), index: Box::new(Expr::Var("n".into())) };
    crate::expand::note_used(&head.name);
    crate::expand::without_param("n", || {
        let (l, exists) = limit_of(row, "n", &body)?;
        let terms = Terms::of_body(row, "n", &body)?;
        draw(row, &mut s, &terms, crate::expand::sequence_start(head, row.params) as f64, l, exists, &Aim::of(row), Asked::default())?;
        s.note(if exists { format!("L = {}", number_text(l)) } else { format!("極限が無いので、L = {} で試しています（⚙ で変えられます）", number_text(l)) });
        Ok(s)
    })
}

/// 数列の収束の主張 a_n → a
pub(super) fn claim(row: &Row) -> Result<Scene, String> {
    let inner = row.source.strip_prefix("@tends(").and_then(|t| t.strip_suffix(')')).ok_or("関数の列か数列の、1 つの主張で使えます")?;
    let args = crate::views::split_outside(inner, ',').ok_or("主張の形が読めません")?;
    let [from, to] = args.as_slice() else { return Err("数列の主張 a_n → a で使えます".into()) };
    let body = crate::parser::parse_with(&from.text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let l = row.number(&to.text, "近づく先")?;
    let mut s = Scene::default();
    crate::expand::without_param("n", || {
        let terms = Terms::of_body(row, "n", &body)?;
        // 主張の行は、今までの道が点を描かない
        let v = row.view;
        let ns: Vec<f64> = (0..2000).map(|k| 1.0 + f64::from(k)).filter(|n| v[0] <= *n && *n <= v[1]).collect();
        let all: Vec<P3> = ns.iter().zip(terms.values(&ns)?).filter(|p| !p.1.is_nan()).map(|(n, y)| row.place(&[*n, y, 0.0])).collect();
        if !all.is_empty() {
            s.point(Layer::new(Role::Main, &all));
        }
        draw(row, &mut s, &terms, 1.0, l, true, &Aim::of(row), Asked::default())?;
        Ok(s)
    })
}
