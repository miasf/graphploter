//! 番号で書いた曲線の速さ $\dot x^i$・$\frac{dx^i}{dt}$・$\ddot x^k$・$\frac{d^2x^k}{dt^2}$ と、測地線の方程式。
//!
//! 曲線の行 `c(t)=(…)` があれば、その曲線の上で確かめる（$\Gamma$・$g$ には曲線の点を入れる）。行が無ければ、曲線は決まっていないので、
//! 真偽は言わず、成分ごとの微分方程式に書き下す

use super::{function, has_metric, label, taken, var, vector_function, Eval, Val, R};
use crate::derivatives::{answer, show, Answer};
use crate::exact::term::{add, mul, neg, Term};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;
use crate::views::unwritten;

/// 曲線の時刻の文字（計量の座標の t と混ざらない名前）
pub(super) const TIME: &str = "#time";

/// 番号の付いた速さ・加速度
pub(super) struct Speed {
    pub curve: String,
    pub primes: usize,
    pub label: String,
    /// 次の字句
    pub end: usize,
}

/// 行の中の曲線
pub(super) enum Curve {
    /// 行 `c(t)=(…)` のある曲線
    Known(String),
    /// 決めていない曲線
    Free(String),
}

/// 1 つだけの番号 `^(i)` と、次の字句
fn above(s: &Scan, k: usize) -> Option<(String, usize)> {
    (s.tok(k) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(k + 3)).then_some(())?;
    Some((label(s, k + 2)?, k + 4))
}

/// 字句 `k` からの $\dot x^i$・$\frac{dx^i}{dt}$・$\frac{d^2x^i}{dt^2}$
pub(super) fn speed(s: &Scan, k: usize) -> Option<Speed> {
    if let Some(v) = var(s, k) {
        let after = s.after_primes(k);
        let primes = after - k - 1;
        let (label, end) = above(s, after).filter(|_| primes > 0)?;
        return Some(Speed { curve: v.into(), primes, label, end });
    }
    (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
    let whole = |k: usize| above(s, k).and_then(|(l, e)| l.parse::<usize>().ok().map(|n| (n, e)));
    // dc・dn は楕円関数の名前と同じ字なので、1 つの字句で届く
    let joined = matches!(s.tok(k + 2), Some(Tok::Func(_))).then(|| s.chars(s.start(k + 2), s.end(k + 2))).filter(|t| t.len() == 2 && t.starts_with('d'));
    (joined.is_some() || var(s, k + 2) == Some("d")).then_some(())?;
    let (primes, at) = if joined.is_some() { (1, k + 2) } else { whole(k + 3).unwrap_or((1, k + 3)) };
    let curve = joined.map_or_else(|| var(s, at).map(String::from), |t| Some(t[1..].to_string()))?;
    let (label, end) = above(s, at + 1)?;
    (s.tok(end) == Some(&Tok::RParen) && s.tok(end + 1) == Some(&Tok::Slash) && s.tok(end + 2) == Some(&Tok::LParen) && var(s, end + 3) == Some("d")).then_some(())?;
    var(s, end + 4)?;
    let (below, close) = whole(end + 5).unwrap_or((1, end + 5));
    (below == primes && s.tok(close) == Some(&Tok::RParen) && s.tok(close + 1) == Some(&Tok::RParen)).then_some(Speed { curve, primes, label, end: close + 2 })
}

/// 分数で書いた速さ $\frac{dx^i}{dt}$・$\frac{d^2x^k}{dt^2}$ を `x'^(i)`・`x''^(k)` に（計量の行がある一覧の行だけ。微分や形式の段が読む前に）
pub(in crate::derivatives) fn primed(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("((d") || !has_metric(sheet) {
        return None;
    }
    let s = Scan::new(line)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let Some(v) = speed(&s, k).filter(|_| s.tok(k) == Some(&Tok::LParen)) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!(" {}{}^({})", crate::views::written(&v.curve), "'".repeat(v.primes), crate::views::written(&v.label)));
        from = s.end(v.end - 1);
        k = v.end;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 座標 `n` 個の曲線の行のある名前か
fn is_curve(sheet: &Sheet, name: &str, n: usize) -> bool {
    vector_function(sheet, name).is_some_and(|f| f.0.len() == 1 && f.1 == n)
}

/// 計量の行があって、決めていない曲線の `∇_(γ')γ'`・`(D/dt)γ'` の、γ' の字句か
pub(super) fn undecided(s: &Scan, k: usize, sheet: &Sheet) -> bool {
    has_metric(sheet) && s.tok(k + 1) == Some(&Tok::Prime) && s.after_primes(k) == k + 2 && var(s, k).is_some_and(|v| !taken(sheet, v) && function(sheet, v).is_none())
}

/// 行の中の曲線（番号の付いた速さが無ければ None）
pub(super) fn found(s: &Scan, sheet: &Sheet, n: usize) -> R<Option<Curve>> {
    let mut out: Option<String> = None;
    for k in 0..s.len_tokens() {
        let name = match speed(s, k) {
            Some(v) => v.curve,
            // ∇_(γ')γ'
            None if undecided(s, k, sheet) && matches!(k.checked_sub(2).and_then(|j| s.tok(j)), Some(Tok::Op(o)) if o == "bdiff") => var(s, k).unwrap_or_default().to_string(),
            None => continue,
        };
        if out.as_ref().is_some_and(|o| *o != name) {
            return Err(format!("1 つの行に、2 つの曲線 {}・{} があります", screen_name(out.as_deref().unwrap_or_default()), screen_name(&name)));
        }
        out = Some(name);
    }
    let Some(name) = out else { return Ok(None) };
    if is_curve(sheet, &name, n) {
        return Ok(Some(Curve::Known(name)));
    }
    if function(sheet, &name).is_some() || sheet.params.contains_key(&name) {
        return Err(format!("{0} は、計量の座標 {n} つの曲線 {0}(t) = (…) ではありません", screen_name(&name)));
    }
    Ok(Some(Curve::Free(name)))
}

/// 決めていない曲線の、`primes` 階の微分の成分の文字
fn symbol(k: usize, primes: usize) -> Term {
    Term::Sym(format!("#d{primes}x{k}"))
}

impl Eval<'_> {
    /// $\dot c$・$\ddot c$ の成分
    pub(super) fn velocity(&self, name: &str, primes: usize) -> R<Val> {
        match &self.curve {
            Some(Curve::Known(c)) if c == name => Ok(Val::vector(self.applied(name, &[Term::Sym(TIME.into())], primes)?)),
            Some(Curve::Free(_)) if primes <= 2 => Ok(Val::vector((0..self.chart.n()).map(|k| symbol(k, primes)).collect())),
            _ => Err(format!("{} の微分を計算できません", screen_name(name))),
        }
    }

    /// 決めていない曲線の $\nabla_{\dot\gamma}\dot\gamma$
    pub(super) fn acceleration(&self) -> R<Val> {
        let (gamma, n) = (self.gamma()?, self.chart.n());
        Ok(Val::vector((0..n).map(|k| {
            let mut parts = vec![symbol(k, 2)];
            for i in 0..n {
                for j in 0..n {
                    parts.push(mul(vec![gamma[k][i][j].clone(), symbol(i, 1), symbol(j, 1)]));
                }
            }
            self.fit(&add(parts))
        }).collect()))
    }

    /// 決めていない曲線の点 `γ(t)` か（$\Gamma$・$g$ の後ろの点。座標そのものと同じ）
    pub(super) fn free_point(&self, text: &str) -> bool {
        let Some(Curve::Free(c)) = &self.curve else { return false };
        Scan::new(text).is_some_and(|s| var(&s, 0) == Some(c) && (s.len_tokens() == 1 || s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1)))
    }

    /// 曲線の行のある式の辺の値: 座標に曲線の点を入れて、時刻の文字を行のものに
    pub(super) fn on_curve(&self, v: Val) -> R<Val> {
        let Some(Curve::Known(c)) = &self.curve else { return Ok(v) };
        let at = self.applied(c, &[Term::Sym(TIME.into())], 0)?;
        let t = vector_function(self.sheet, c).map(|f| unwritten(&f.0[0])).unwrap_or_else(|| "t".into());
        self.put(&v, &at)?.map(|x| self.calc.put(x, TIME, &Term::Sym(t.clone())))
    }

    /// 決めていない曲線の行の答え: 成分ごとの式（右辺を移したもの）
    pub(super) fn equations(&self, sides: &[Vec<Val>]) -> R<String> {
        let Some(Curve::Free(name)) = &self.curve else { return Err("曲線がありません".into()) };
        let shown = screen_name(name);
        let mut rows: Vec<(String, String)> = Vec::new();
        for side in sides {
            let [l, rest @ ..] = &side[..] else { continue };
            for r in rest.iter().map(Some).chain(rest.is_empty().then_some(None)) {
                for (k, a) in l.c.iter().enumerate() {
                    let other = r.map_or_else(Term::zero, |r| if r.is_scalar() { r.c[0].clone() } else { r.c.get(k).cloned().unwrap_or_else(Term::zero) });
                    let t = crate::exact::commands::expand(&self.fit(&add(vec![a.clone(), neg(other)])));
                    if r.is_some() && t.is_zero() {
                        continue;
                    }
                    let (dots, primes) = self.spelled_curve(&t);
                    let tail = if r.is_some() { ("=0", " = 0") } else { ("", "") };
                    rows.push((format!("{dots}{}", tail.0), format!("{}{}", primes.unwrap_or_else(|| "右下の式".into()), tail.1)));
                }
            }
        }
        if rows.is_empty() {
            return Ok(answer(Answer { kind: format!("どの曲線 {shown} でも成り立つ（真）"), latex: String::new() }));
        }
        let latex = if let [one] = &rows[..] { one.0.clone() } else { format!(r"\begin{{cases}}{}\end{{cases}}", rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>().join(r"\\")) };
        let text = rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>().join("、");
        let whole = sides.iter().all(|s| s.len() > 1);
        // 座標と同じ字の x は、曲線の行の名前にできない
        let more = if crate::equation::coord_index(name).is_some() { format!("曲線の行 c(t) = (…) と、{shown} を c に替えた行") } else { format!("曲線の行 {shown}(t) = (…) ") };
        let kind = if whole { format!("曲線 {shown} の満たす方程式: {text}（′ は曲線の時刻での微分。{more}を足すと、真偽を確かめます）") } else { format!("曲線 {shown} の成分で書くと {text}") };
        Ok(answer(Answer { kind, latex }))
    }

    /// 速さの文字の入った式の、LaTeX（$\dot r$）と地の文（r′）
    fn spelled_curve(&self, t: &Term) -> (String, Option<String>) {
        let spelled = |mark: &dyn Fn(&str, usize) -> String| {
            let mut out = t.clone();
            for (k, n) in self.chart.names.iter().enumerate() {
                let n = crate::exact::boolean::name_latex(n);
                for primes in 1..=2 {
                    out = crate::exact::diff::subst(&out, &format!("#d{primes}x{k}"), &Term::Sym(mark(&n, primes)));
                }
            }
            self.calc.latex(&out)
        };
        (spelled(&|n, p| format!("{{\\{}{{{n}}}}}", ["dot", "ddot"][p - 1])), show::words(&spelled(&|n, p| format!("{{{n}{}}}", "'".repeat(p)))))
    }
}
