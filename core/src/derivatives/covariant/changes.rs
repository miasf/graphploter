//! 座標の変換: 古い座標を新しい座標で書いた写像の行 $F(r,\theta)=(r\cos\theta,r\sin\theta)$ があるときの、変換した量 $\tilde g_{ij}$・$\tilde\Gamma^k_{ij}$・
//! $\tilde V^i$ と、偏微分の表 $\frac{\partial x^a}{\partial\tilde x^i}$・$\frac{\partial\tilde x^k}{\partial x^a}$・$\frac{\partial^2x^a}{\partial\tilde x^i\partial\tilde x^j}$。
//!
//! - $\tilde g=J^\top gJ$ は計量の行 `{tilde_g}=…` があれば、その行。$\tilde\Gamma$・$\tilde R$ は $\tilde g$ から定義の式で計算するので、変換の法則は**確かめる相手**になる
//!   （$\tilde\Gamma$ を $\Gamma$ だけから作ると、2 階の微分の項の分だけ違う: 接続はテンソルとして変わらない）
//! - 途中の式は古い座標と新しい座標の文字の両方を持ち、微分は合成関数の規則で。最後に、古い座標へ $F$ を入れる（[`Eval::in_new`]）
//! - $\frac{\partial g_{jl}}{\partial x^i}$・$\frac{\partial}{\partial x^i}$ のように分数で書いた番号の微分も、ここで読む

use super::{function, label, var, vector_function, Chart, Eval, Val, R};
use crate::exact::term::{add, div, mul, neg, Term};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;
use crate::views::unwritten;

/// 新しい座標の量の印
const MARKS: [&str; 3] = ["tilde_", "bar_", "hat_"];

/// 印を外した名前
pub(super) fn plain_name(v: &str) -> Option<&str> {
    MARKS.iter().find_map(|m| v.strip_prefix(m)).filter(|n| !n.is_empty())
}

pub(super) struct Change<'a> {
    /// 新しい座標での、古い座標の値
    at: Vec<Term>,
    /// $\partial x^a/\partial\tilde x^i$ と、その逆
    jac: Vec<Vec<Term>>,
    inv: Vec<Vec<Term>>,
    /// 新しい座標の計量での計算
    other: Box<Eval<'a>>,
}

/// 分数で書いた番号の微分
pub(super) struct Partial {
    /// 上の量 `x^(a)`: 新しい座標か・番号
    pub top: Option<(bool, String)>,
    /// 上が座標でないときの、式の範囲（空なら、後ろの因子に掛かる）
    pub inner: Option<(usize, usize)>,
    /// 下の番号
    pub by: Vec<(bool, String)>,
    pub end: usize,
}

fn above(s: &Scan, k: usize) -> Option<(String, usize)> {
    (s.tok(k) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(k + 3)).then_some(())?;
    Some((label(s, k + 2)?, k + 4))
}

/// 字句 `k` からの `((∂x^(a))/(∂{tilde_x}^(i)))`・`((∂g_(jl))/(∂x^(i)))`・`((∂)/(∂x^(i)))`
pub(super) fn partial(s: &Scan, k: usize) -> Option<Partial> {
    let del = |k: usize| s.tok(k) == Some(&Tok::Sym('∂'));
    (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen) && del(k + 2)).then_some(())?;
    let (last, top_end) = (s.close(k)?, s.close(k + 1)?);
    (s.tok(top_end + 1) == Some(&Tok::Slash) && s.tok(top_end + 2) == Some(&Tok::LParen) && s.close(top_end + 2) == Some(last - 1)).then_some(())?;
    let mut by = Vec::new();
    let mut base: Option<String> = None;
    let mut j = top_end + 3;
    while j < last - 1 {
        if !del(j) {
            return None;
        }
        let v = var(s, j + 1)?;
        let own = plain_name(v).unwrap_or(v).to_string();
        if base.get_or_insert(own.clone()) != &own {
            return None;
        }
        let (l, e) = above(s, j + 2)?;
        by.push((plain_name(v).is_some(), l));
        j = e;
    }
    let base = base?;
    // 回数 ∂^(2)
    let order = above(s, k + 3).filter(|(l, _)| l.parse::<usize>().is_ok());
    let from = order.as_ref().map_or(k + 3, |o| o.1);
    let times = order.and_then(|o| o.0.parse().ok()).unwrap_or(1usize);
    if times != by.len() {
        return None;
    }
    let top = var(s, from).filter(|v| plain_name(v).unwrap_or(v) == base).and_then(|v| above(s, from + 1).filter(|x| x.1 == top_end).map(|(l, _)| (plain_name(v).is_some(), l)));
    let inner = (top.is_none()).then_some((from, top_end));
    Some(Partial { top, inner, by, end: last + 1 })
}

/// 行に、新しい座標の量があるか
pub(super) fn wanted(s: &Scan) -> bool {
    (0..s.len_tokens()).any(|k| var(s, k).is_some_and(|v| marked(v)) || partial(s, k).is_some_and(|p| p.top.as_ref().is_some_and(|t| t.0) || p.by.iter().any(|b| b.0)))
}

/// 新しい座標の計量・接続・曲率の名前
fn marked(v: &str) -> bool {
    plain_name(v).is_some_and(|n| matches!(super::split(n).0, "g" | "Gamma" | "R" | "Ric" | "Riem"))
}

/// 座標の変換の写像の行: 引数の数と成分の数が `names` と同じで、引数が `names` と別のもの
fn maps(sheet: &Sheet, names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = sheet.lines.iter().filter_map(|l| Some(var(&Scan::new(l.split_once('=')?.0)?, 0)?.to_string())).filter(|v| {
        vector_function(sheet, v).is_some_and(|(a, n)| n == names.len() && a.len() == n && a.iter().all(|a| !names.contains(&unwritten(a))))
    }).collect();
    out.sort();
    out.dedup();
    out
}

impl<'a> Eval<'a> {
    /// 行に新しい座標の量があれば、変換を用意する
    pub(super) fn prepare_change(&mut self, s: &Scan) -> R<()> {
        if !wanted(s) {
            return Ok(());
        }
        let found = maps(self.sheet, &self.chart.names);
        let [map] = &found[..] else {
            let old = self.chart.listed();
            return Err(if found.is_empty() { format!("座標の変換が決まっていません。計量の座標 ({old}) を新しい座標で書いた写像の行（F(r, θ) = (r cos θ, r sin θ) の形）を足してください") } else { format!("座標 ({old}) への写像の行が {} つあるので、どの変換か決まりません（{}）", found.len(), found.join("・")) });
        };
        let args: Vec<String> = vector_function(self.sheet, map).map(|f| f.0.iter().map(|a| unwritten(a)).collect()).unwrap_or_default();
        let at = self.applied(map, &args.iter().map(|a| Term::Sym(a.clone())).collect::<Vec<_>>(), 0)?;
        let n = args.len();
        let jac: Vec<Vec<Term>> = at.iter().map(|t| args.iter().map(|a| self.calc.diff(t, a)).collect::<R<_>>()).collect::<R<_>>()?;
        let inv = self.inverted(&jac).ok_or_else(|| format!("{} のヤコビ行列式がいつも 0 なので、座標の変換になりません", screen_name(map)))?;
        // 新しい計量: 行があればその行、無ければ JᵀgJ
        self.measured()?;
        // 行 `{tilde_g}=…`（番号の付いた {tilde_g}_(ij)=… は、主張）
        let row = |name: &str| self.sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| unwritten(h.trim().split('(').next().unwrap_or_default().trim()) == name && !h.contains('_') | h.trim().starts_with('{') && !h.contains("}_")));
        let own = MARKS.iter().map(|m| format!("{m}g")).find(|n| row(n));
        let (metric, label) = match own {
            Some(name) => {
                let m = self.book.named_metric(&name).ok_or_else(|| format!("{} の行を計量として読めません", screen_name(&name)))?;
                let place: Option<Vec<usize>> = args.iter().map(|a| m.names.iter().position(|c| c.name() == *a)).collect();
                let place = place.filter(|p| p.len() == m.names.len()).ok_or_else(|| format!("{} の座標 {} が、写像 {} の引数 ({}) と違います", screen_name(&name), m.order(), screen_name(map), args.iter().map(|a| screen_name(a)).collect::<Vec<_>>().join(", ")))?;
                self.used.borrow_mut().insert(name.clone());
                (place.iter().map(|i| place.iter().map(|j| m.rows[*i][*j].clone()).collect()).collect(), m.label().to_string())
            }
            None => {
                let g: Vec<Vec<Term>> = self.chart.metric.iter().map(|r| r.iter().map(|t| self.replaced(t, &at)).collect::<R<_>>()).collect::<R<_>>()?;
                let cell = |i: usize, j: usize| self.fit(&add((0..n * n).map(|m| mul(vec![jac[m / n][i].clone(), g[m / n][m % n].clone(), jac[m % n][j].clone()])).collect()));
                ((0..n).map(|i| (0..n).map(|j| cell(i, j)).collect()).collect::<Vec<Vec<Term>>>(), String::new())
            }
        };
        let inverse = self.inverted(&metric).ok_or("新しい座標の計量が退化しています（行列式が 0）")?;
        let lines: Vec<&str> = self.sheet.lines.iter().map(String::as_str).collect();
        let chart = Chart { names: args.clone(), metric, inverse, label, root: None, gamma: Default::default(), riemann: Default::default() };
        let other = Eval { sheet: self.sheet, calc: super::Calc::new(self.sheet.params, Default::default()), book: crate::forms::Book::new(lines, self.sheet.params), chart, index: Default::default(), used: Default::default(), kept: Default::default(), curve: None, change: None };
        self.used.borrow_mut().insert(map.clone());
        self.book.say_line(&format!("印（~）の付いた量は、写像 {} の引数 ({}) を座標にしたもの。g̃ = Jᵀ g J（J は {} のヤコビ行列）、Γ̃ は g̃ から定義の式で計算しました", screen_name(map), args.iter().map(|a| screen_name(a)).collect::<Vec<_>>().join(", "), screen_name(map)));
        self.change = Some(Change { at, jac, inv, other: Box::new(other) });
        Ok(())
    }

    /// 逆行列（行列式が 0 なら None）
    fn inverted(&self, m: &[Vec<Term>]) -> Option<Vec<Vec<Term>>> {
        let n = m.len();
        let det = self.fit(&super::determinant(m));
        if det.is_zero() {
            return None;
        }
        let minor = |i: usize, j: usize| {
            let rest: Vec<Vec<Term>> = (0..n).filter(|a| *a != i).map(|a| (0..n).filter(|b| *b != j).map(|b| m[a][b].clone()).collect()).collect();
            let d = super::determinant(&rest);
            if (i + j) % 2 == 0 { d } else { neg(d) }
        };
        Some((0..n).map(|i| (0..n).map(|j| self.fit(&div(minor(j, i), det.clone()))).collect()).collect())
    }

    fn replaced(&self, t: &Term, at: &[Term]) -> R<Term> {
        self.chart.names.iter().zip(at).try_fold(t.clone(), |t, (n, a)| self.calc.put(&t, n, a))
    }

    /// 辺の値の、古い座標の文字に写像を入れる
    pub(super) fn in_new(&self, v: Val) -> R<Val> {
        let Some(c) = &self.change else { return Ok(v) };
        v.map(|t| self.replaced(t, &c.at).map(|t| self.fit(&t)))
    }

    /// 新しい座標の番号の名前（真偽の文に書く）
    pub(super) fn new_names(&self) -> Option<&[String]> {
        self.change.as_ref().map(|c| c.other.chart.names.as_slice())
    }

    /// 番号 `i` の微分: 新しい座標か古い座標で。もう片方の文字は、合成関数の規則で
    pub(super) fn slope(&self, t: &Term, new: bool, i: usize) -> R<Term> {
        let Some(c) = &self.change else {
            return if new { Err("新しい座標の微分には、座標の変換の行が要ります".into()) } else { self.calc.diff(t, &self.chart.names[i]) };
        };
        let (own, others, table): (&[String], &[String], &[Vec<Term>]) = if new { (&c.other.chart.names, &self.chart.names, &c.jac) } else { (&self.chart.names, &c.other.chart.names, &c.inv) };
        let mut parts = vec![self.calc.diff(t, &own[i])?];
        for (a, n) in others.iter().enumerate() {
            parts.push(mul(vec![table[a][i].clone(), self.calc.diff(t, n)?]));
        }
        Ok(add(parts))
    }

    /// 分数で書いた番号の微分の値。`next` は、上が空のときに掛かる相手
    pub(super) fn partial_value(&self, s: &Scan, p: &Partial, b: usize) -> R<(Val, usize)> {
        let by = p.by.iter().map(|(new, l)| Ok((*new, self.number(l)?))).collect::<R<Vec<_>>>()?;
        if let Some((new, l)) = &p.top {
            let a = self.number(l)?;
            let one = if let Some(c) = &self.change {
                let own = if *new { &c.other.chart.names } else { &self.chart.names };
                Term::Sym(own[a].clone())
            } else if *new || by.iter().any(|b| b.0) {
                return Err("新しい座標の微分には、座標の変換の行が要ります".into());
            } else {
                Term::Sym(self.chart.names[a].clone())
            };
            let t = by.iter().try_fold(one, |t, (new, i)| self.slope(&t, *new, *i))?;
            return Ok((Val::scalar(t), p.end));
        }
        let (a, e) = p.inner.unwrap_or_default();
        let (v, end) = if a < e { (self.sum(s, a, e)?, p.end) } else { self.factor(s, p.end, b)? };
        let v = by.iter().try_fold(v, |v, (new, i)| v.map(|t| self.slope(t, *new, *i)))?;
        Ok((v, end))
    }

    /// 印の付いた量 `{tilde_g}_(ij)`・`{tilde_V}^(i)` の成分の表。印の無い名前・添字の数が合わなければ None
    pub(super) fn changed(&self, name: &str, rank: usize) -> R<Option<Val>> {
        let (Some(c), Some(base)) = (&self.change, plain_name(name)) else { return Ok(None) };
        let o = &c.other;
        Ok(match (base, rank) {
            ("g", 2) => Some(o.metric()),
            ("Gamma", 3) => {
                let g = o.gamma()?;
                Some(Val { up: vec![true, false, false], c: o.all(3).iter().map(|a| g[a[0]][a[1]][a[2]].clone()).collect() })
            }
            ("R" | "Riem", 4) => Some(o.curvature()?),
            ("R" | "Ric", 2) => Some(o.ricci()?),
            _ => match self.tensor(base)? {
                Some(v) if v.up.len() == rank => Some(self.carried(&v, c)?),
                _ => None,
            },
        })
    }

    /// テンソルの変換の法則で移した成分
    fn carried(&self, v: &Val, c: &Change) -> R<Val> {
        let moved = v.map(|t| self.replaced(t, &c.at))?;
        let out = self.all(v.up.len()).iter().map(|to| {
            let parts = self.all(v.up.len()).iter().map(|from| {
                let mut f = vec![moved.c[self.offset(from)].clone()];
                f.extend(from.iter().zip(to).zip(&v.up).map(|((a, i), up)| if *up { c.inv[*i][*a].clone() } else { c.jac[*a][*i].clone() }));
                mul(f)
            }).collect();
            self.fit(&add(parts))
        }).collect();
        Ok(Val { up: v.up.clone(), c: out })
    }

    /// 印の付いた量の、添字の上げ下げ（新しい計量で）
    pub(super) fn moved_new(&self, v: &Val, k: usize) -> R<Val> {
        match &self.change {
            Some(c) => c.other.moved(v, k),
            None => self.moved(v, k),
        }
    }

    /// 名前 `v` が、この行で読む、印の付いた量か
    pub(super) fn is_changed(&self, v: &str) -> bool {
        self.change.is_some() && plain_name(v).is_some_and(|n| matches!(n, "g" | "Gamma" | "R" | "Ric" | "Riem") || super::names::known(self.sheet, n) || super::names::formal(self.sheet, n)) && !function(self.sheet, v).is_some()
    }
}
