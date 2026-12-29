//! 添字の付いた、利用者の決めた量: ベクトル場 $V^i$・決まったベクトル・1 次と 2 次の形式 $w_j$・$F_{\mu\nu}$・行列の場 $T_{ij}$、
//! クロネッカーの $\delta^i_j$、関数の $\nabla_if$、$[\nabla_i,\nabla_j]$。
//!
//! 組 $(V^1,V^2)$ で決めた量はいつも上付き、微分形式は下付き。行列の成分の位置は、決めた行だけでは決まらないので、式の一覧での使い方
//! （[`Eval::used_as`]）で決めて、行の下に書く

use super::{constant_vector, function, has_metric, is_field, is_op, is_scalar_function, label, number_letter, slots, split, var, Eval, Val, R};
use crate::derivatives::taken;
use crate::exact::term::{add, neg, Term};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;
use crate::views::written;

/// 行列の行 `T=⟦…⟧`・`T(x,y)=⟦…⟧` の、引数と成分の文
pub(super) fn matrix(sheet: &Sheet, name: &str) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let (args, right) = function(sheet, name).or_else(|| {
        sheet.lines.iter().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            (crate::views::unwritten(h.trim()) == name).then(|| (Vec::new(), r.trim().to_string()))
        })
    })?;
    let rows = cells(&right)?;
    let n = rows.len();
    (n > 1 && rows.iter().all(|r| r.len() == n)).then_some((args, rows))
}

/// 行列の字 `⟦a,b;c,d⟧` だけの文の、成分の文
pub(super) fn cells(text: &str) -> Option<Vec<Vec<String>>> {
    let s = Scan::new(text)?;
    let last = s.len_tokens().checked_sub(1)?;
    (s.tok(0) == Some(&Tok::LMat) && s.close(0) == Some(last)).then_some(())?;
    let mut rows = vec![Vec::new()];
    let (mut from, mut depth) = (1, 0i32);
    for k in 1..=last {
        match s.tok(k) {
            Some(Tok::Comma | Tok::Semi) if depth == 0 => {}
            Some(Tok::RMat) if k == last => {}
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => {
                depth += 1;
                continue;
            }
            Some(Tok::RParen | Tok::RBracket | Tok::RMat) => {
                depth -= 1;
                continue;
            }
            _ => continue,
        }
        if from >= k {
            return None;
        }
        rows.last_mut()?.push(s.chars(s.start(from), s.end(k - 1)));
        if s.tok(k) == Some(&Tok::Semi) {
            rows.push(Vec::new());
        }
        from = k + 1;
    }
    Some(rows)
}

/// 名前 `v`（番号つき `V2` も）が、計量の行のある一覧で添字を付けられる、決めた量か
pub(super) fn known(sheet: &Sheet, v: &str) -> bool {
    let (base, digits) = split(v);
    has_metric(sheet) && !sheet.params.contains_key(v) && (digits.is_empty() || !taken(sheet, v))
        && !matches!(base, "g" | "R" | "Gamma") && (is_field(sheet, base) || constant_vector(sheet, base).is_some() || matrix(sheet, base).is_some())
}

/// 名前が 1 つの形式の行で決まっているか（字の並びの目安。[`Eval::tensor`] が確かめる）
pub(super) fn formal(sheet: &Sheet, base: &str) -> bool {
    has_metric(sheet) && base != "g" && sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| {
        crate::views::unwritten(h.trim()) == base && !super::metric_line(l) && Scan::new(r).is_some_and(|s| (0..s.len_tokens()).any(|k| var(&s, k) == Some("d") && var(&s, k + 1).is_some()))
    }))
}

/// クロネッカーの δ `@cdiff(ij)`・`@cdiff(i,j)` の 2 つの番号と、次の字句
pub(super) fn kronecker(s: &Scan, k: usize) -> Option<([String; 2], usize)> {
    let e = is_op(s, k, "cdiff").then(|| s.close(k + 1))??;
    let names: Vec<String> = (k + 2..e).filter(|j| !matches!(s.tok(*j), Some(Tok::Comma | Tok::Star))).map(|j| label(s, j)).collect::<Option<_>>()?;
    let [a, b] = <[String; 2]>::try_from(names).ok()?;
    Some(([a, b], e + 1))
}

/// `∇_i f`・`∇_i ∇_j f` の f（計量の座標の関数）か
pub(super) fn slope_of(s: &Scan, mut k: usize, sheet: &Sheet) -> bool {
    let mut some = false;
    while is_op(s, k, "bdiff") && s.close(k + 1) == Some(k + 3) && label(s, k + 2).is_some_and(|l| number_letter(&l) && !matches!(l.as_str(), "g" | "h") && !taken(sheet, &l)) {
        some = true;
        k += 4;
    }
    some && has_metric(sheet) && var(s, k).is_some_and(|f| is_scalar_function(sheet, f) && f != "g" && function(sheet, f).is_some_and(|x| x.0.len() > 1))
}

impl Eval<'_> {
    /// 名前 `base` の、式の一覧での添字の付け方（上付きかの並び）
    fn used_as(&self, base: &str) -> Vec<Vec<bool>> {
        let mut out: Vec<Vec<bool>> = Vec::new();
        for l in &self.sheet.lines {
            let Some(s) = Scan::new(l) else { continue };
            for k in 0..s.len_tokens() {
                let Some((b, digits)) = var(&s, k).map(split).filter(|x| x.0 == base) else { continue };
                let found: Vec<(String, bool)> = slots(&s, k + 1, digits);
                debug_assert!(b == base);
                // V^2 は 2 乗のこともあるので、番号の文字か座標の名前が 1 つはあるものだけ
                let whole = |l: &String| number_letter(l) || self.chart.names.contains(l);
                if found.is_empty() || !found.iter().any(|x| whole(&x.0)) && found.iter().any(|x| x.1) {
                    continue;
                }
                let mut p: Vec<bool> = found.iter().map(|x| x.1).collect();
                p.sort_by(|a, b| b.cmp(a));
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
        out
    }

    /// 決めた量 `base` の成分の表（無ければ None）
    pub(super) fn tensor(&self, base: &str) -> R<Option<Val>> {
        if let Some(v) = self.kept.borrow().get(base) {
            return Ok(Some(v.clone()));
        }
        let shown = screen_name(base);
        let v = if formal(self.sheet, base) && self.book.is_form(&written(base)) {
            let s = Scan::new(&written(base)).ok_or("名前を読めません")?;
            self.used.borrow_mut().insert(base.into());
            self.form(&s, 0, s.len_tokens())?
        } else if is_field(self.sheet, base) || constant_vector(self.sheet, base).is_some() {
            let v = if is_field(self.sheet, base) { self.field(base)? } else { self.constant(base)? };
            // 組で決めた量は、いつもベクトル V^i（ほかの行の書き方で意味を変えない）。下付きだけで使っていれば、下げたことを言う
            let used = self.used_as(base);
            if has_metric(self.sheet) && !self.flat() && !used.is_empty() && used.iter().all(|p| p == &[false]) {
                self.book.say_line(&format!("{shown} の行の成分は {shown}^i で、{shown}_i は計量で下げたものです（{shown}_i を決めるなら、1 次の微分形式 {shown} = … dx + … dy の行に）"));
            }
            Some(v)
        } else if let Some((args, cells)) = matrix(self.sheet, base) {
            if cells.len() != self.chart.n() {
                return Err(format!("{shown} の行と列の数が、座標 ({}) の数 {} と違います", self.chart.listed(), self.chart.n()));
            }
            self.used.borrow_mut().insert(base.into());
            let args: Vec<String> = args.iter().map(|a| crate::views::unwritten(a)).collect();
            if !args.is_empty() && !args.iter().all(|a| self.chart.names.contains(a)) {
                return Err(format!("{shown}({}) の引数が、座標 ({}) と違います（同じ座標で書いてください）", args.iter().map(|a| screen_name(a)).collect::<Vec<_>>().join(", "), self.chart.listed()));
            }
            let c = cells.iter().flatten().map(|t| self.text(t)).collect::<R<Vec<_>>>()?;
            let used = self.used_as(base);
            let up = match &used[..] {
                [one] if one.len() == 2 => one.clone(),
                _ if used.is_empty() || used.iter().any(|p| p == &[false, false]) => vec![false, false],
                _ if used.iter().any(|p| p == &[true, true]) => vec![true, true],
                _ => vec![true, false],
            };
            let spell = |up: &[bool]| match up {
                [true, true] => format!("{shown}^{{ij}}"),
                [true, false] => format!("{shown}^i_j"),
                _ => format!("{shown}_{{ij}}"),
            };
            if !self.flat() {
                let rest = if used.len() > 1 { "、ほかの位置の添字は計量で上げ下げしました" } else { "" };
                self.book.say_line(&format!("{shown} の行の成分は {} と読み{}", spell(&up), if rest.is_empty() { "ました" } else { rest }));
            }
            Some(Val { up, c })
        } else {
            None
        };
        if let Some(v) = &v {
            self.kept.borrow_mut().insert(base.into(), v.clone());
        }
        Ok(v)
    }

    fn constant(&self, name: &str) -> R<Val> {
        self.used.borrow_mut().insert(name.into());
        let v = Val::vector(constant_vector(self.sheet, name).unwrap_or_default().iter().map(|t| self.text(t)).collect::<R<_>>()?);
        self.sized(&v)?;
        Ok(v)
    }

    /// 番号の付く、決めた量か（添字の数も合う）
    pub(super) fn named_tensor(&self, s: &Scan, k: usize) -> bool {
        let Some((base, digits)) = var(s, k).map(split) else { return false };
        if !(known(self.sheet, var(s, k).unwrap_or_default()) || formal(self.sheet, base) && (digits.is_empty() || !taken(self.sheet, var(s, k).unwrap_or_default()))) {
            return false;
        }
        let found = slots(s, k + 1, digits);
        // V^2 は 2 乗
        let power = found.iter().any(|x| x.1) && found.iter().all(|x| x.0.bytes().all(|b| b.is_ascii_digit())) && !is_field(self.sheet, base);
        !power && !found.is_empty() && self.tensor(base).ok().flatten().is_some_and(|v| v.up.len() == found.len())
    }

    /// $\delta^i_j$ の値
    pub(super) fn kronecker_at(&self, names: &[String; 2]) -> R<Val> {
        Ok(Val::scalar(if self.number(&names[0])? == self.number(&names[1])? { Term::one() } else { Term::zero() }))
    }

    /// 関数 f の値（`∇_i f` の、添字の無い相手）
    pub(super) fn plain_function(&self, s: &Scan, k: usize) -> R<Option<(Val, usize)>> {
        let Some(f) = var(s, k).filter(|f| is_scalar_function(self.sheet, f) && function(self.sheet, f).is_some_and(|x| x.0.len() == self.chart.n()) && s.tok(k + 1) != Some(&Tok::LParen)) else { return Ok(None) };
        self.fits(f)?;
        Ok(Some((Val::scalar(self.applied(f, &self.symbols(), 0)?[0].clone()), k + 1)))
    }

    /// $[\nabla_i,\nabla_j]$: `∇∇T` の表の、初めの 2 つの添字についての差
    pub(super) fn swapped(&self, v: &Val) -> R<Val> {
        let twice = self.nabla(&self.nabla(v)?)?;
        let c = self.all(twice.up.len()).iter().map(|at| {
            let mut other = at.clone();
            other.swap(0, 1);
            self.fit(&add(vec![twice.c[self.offset(at)].clone(), neg(twice.c[self.offset(&other)].clone())]))
        }).collect();
        Ok(Val { up: twice.up, c })
    }

    /// 計量のラプラシアン $\Delta f=g^{ij}\nabla_i\nabla_jf$
    pub(super) fn laplacian(&self, v: &Val) -> R<Val> {
        self.measured()?;
        let t = self.nabla(&self.nabla(v)?)?;
        let n = self.chart.n();
        let size = v.c.len();
        self.book.say_line("Δ は、計量のラプラシアン g^{ij}∇_i∇_j です");
        let c = (0..size).map(|k| self.fit(&add((0..n * n).map(|m| crate::exact::term::mul(vec![self.chart.inverse[m / n][m % n].clone(), t.c[m * size + k].clone()])).collect()))).collect();
        Ok(Val { up: v.up.clone(), c })
    }
}
