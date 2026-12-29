//! 曲率の名前: 計量の行があるときの $R$（スカラー曲率）・$K$（ガウス曲率）・$\operatorname{Ric}$・$\operatorname{Riem}$ と、$\det g$・$\sqrt{|g|}$。
//!
//! 名前の値は、添字の式と同じ成分の表（[`super::Eval::curvature`]）から、定義の和 $R=g^{ij}R_{ij}$・$K=\frac{R_{1212}}{\det g}$ で作る。
//! 自分で決めた $R$（半径のスライダーなど）・$K$ がある式の一覧では、今までの読みのまま（[`own`]）。

use super::{christoffel, metric_line, slots, split, var, Eval, Val, R};
use crate::derivatives::decides;
use crate::exact::term::{add, div, mul, neg, sub, Term};
use crate::generic::{uses, Scan};
use crate::parser::{Rel, Tok};
use crate::textbook::Sheet;

/// 曲率の名前の種類
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Curved {
    Scalar,
    Gauss,
    Ricci,
    Riemann,
}

fn kind(name: &str) -> Option<Curved> {
    match name {
        "R" => Some(Curved::Scalar),
        "K" => Some(Curved::Gauss),
        "Ric" => Some(Curved::Ricci),
        "Riem" => Some(Curved::Riemann),
        _ => None,
    }
}

/// 曲率に使う名前か（計量の行があるかは見ない）
pub(super) fn is_name(name: &str) -> bool {
    kind(name).is_some()
}

/// 名前 `name` が、計量の行から決まる曲率か
pub(super) fn curved(sheet: &Sheet, name: &str) -> Option<Curved> {
    let kind = kind(name)?;
    (super::has_metric(sheet) && !own(sheet, name)).then_some(kind)
}

/// 利用者が `name` を別のものに使っているか: スライダー・計量の行の中の文字・引数つきの定義・曲率の式でない行の文字
pub(super) fn own(sheet: &Sheet, name: &str) -> bool {
    sheet.params.contains_key(name) || sheet.lines.iter().any(|l| {
        if !uses(l, name) {
            return false;
        }
        if metric_line(l) {
            return true;
        }
        // 座標の関数の行 K(x,y)=… に直してあっても、書いた形 K=… で見る
        let bare = super::as_written(l, sheet);
        let l = bare.as_ref().unwrap_or(l);
        let Some(s) = Scan::new(l) else { return true };
        let called = bare.is_none() && decides(l, name) && s.tok(1) == Some(&Tok::LParen) && !on_fields(&s, 0, sheet);
        // K=⟦…⟧・R=⦃…⦄・K=[0,1] は、行列・集合・区間を決める行（曲率は数）
        let thing = decides(l, name) && matches!(name, "R" | "K") && l.contains(['⟦', '⦃', '[', '∪', '∩', '×', '→', '∣', '∈'])
            || decides(l, name) && s.tok(2) == Some(&Tok::LParen) && s.close(2) == Some(s.len_tokens() - 1) && s.arguments(2, s.len_tokens() - 1).len() > 1;
        called || thing || !about_curvature(&s, sheet)
    })
}

/// 字句 `k` の名前に、決めたベクトル場だけを入れた `Ric(X,Y)` か
pub(super) fn on_fields(s: &Scan, k: usize, sheet: &Sheet) -> bool {
    s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| (k + 2..e).all(|j| s.tok(j) == Some(&Tok::Comma) || var(s, j).is_some_and(|v| super::is_field(sheet, v))))
}

/// 曲率の式の行か: 添字つきの量か ∇ があるか、曲率の名前と数だけの辺がある
fn about_curvature(s: &Scan, sheet: &Sheet) -> bool {
    let n = s.len_tokens();
    let tensor = (0..n).any(|k| match s.tok(k) {
        Some(Tok::Op(o)) => o == "bdiff",
        Some(Tok::Var(v)) => {
            let (base, digits) = split(v);
            v.starts_with("Gamma") || matches!(v.as_str(), "Ric" | "Riem") || matches!(base, "g" | "R") && slots(s, k + 1, digits).len() >= 2
        }
        _ => false,
    });
    tensor || plain_claim(s, sheet)
}

/// `K=-1`・`R=2K`・`K+1=0`・`R`: どれかの辺が、曲率の名前・数・スライダーの和と積だけ
pub(super) fn plain_claim(s: &Scan, sheet: &Sheet) -> bool {
    let n = s.len_tokens();
    let mut cuts = vec![0];
    cuts.extend((0..n).filter(|k| s.tok(*k) == Some(&Tok::Rel(Rel::Eq))).map(|k| k + 1));
    let sides: Vec<(usize, usize)> = cuts.iter().enumerate().map(|(i, a)| (*a, cuts.get(i + 1).map_or(n, |b| b - 1))).collect();
    let axis = |a: usize, b: usize| b == a + 1 && matches!(s.tok(a), Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y" | "z"));
    if sides.iter().any(|(a, b)| a >= b || axis(*a, *b)) {
        return false;
    }
    sides.iter().any(|(a, b)| {
        let named = (*a..*b).any(|k| var(s, k).is_some_and(|v| kind(v).is_some()));
        named && (*a..*b).all(|k| match s.tok(k) {
            Some(Tok::Var(v)) => kind(v).is_some() || sheet.params.contains_key(v),
            Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::LParen | Tok::RParen) => true,
            _ => false,
        })
    })
}

/// `@det(g)`・`@det g`・`abs(g)`・`abs(@det(g))` の終わりの次の字句と、絶対値つきか
pub(super) fn gram(s: &Scan, k: usize, b: usize) -> Option<(usize, bool)> {
    let name = |k: usize| var(s, k) == Some("g") && !matches!(s.tok(k + 1), Some(Tok::Sub | Tok::Caret | Tok::LParen));
    let out = match s.tok(k)? {
        Tok::Op(o) if o == "det" => {
            if name(k + 1) {
                k + 2
            } else {
                s.close(k + 1).filter(|e| *e == k + 3 && name(k + 2))? + 1
            }
        }
        Tok::Func(crate::functions::Func::Abs) => {
            let e = s.close(k + 1)?;
            let inner = if name(k + 2) { k + 3 } else { gram(s, k + 2, b).filter(|x| !x.1)?.0 };
            (inner == e).then_some(e + 1)?
        }
        _ => return None,
    };
    (out <= b).then_some((out, matches!(s.tok(k), Some(Tok::Func(_)))))
}

impl Eval<'_> {
    /// 曲率の名前の値
    pub(super) fn named_curvature(&self, kind: Curved) -> R<Val> {
        match kind {
            Curved::Riemann => self.curvature(),
            Curved::Ricci => self.ricci(),
            Curved::Scalar => {
                let r = self.ricci()?;
                self.book.say_line("スカラー曲率は R = g^{ij}R_{ij}");
                let n = self.chart.n();
                let parts = (0..n * n).map(|k| mul(vec![self.chart.inverse[k / n][k % n].clone(), r.c[k].clone()])).collect();
                Ok(Val::scalar(self.fit(&add(parts))))
            }
            Curved::Gauss => {
                if self.chart.n() != 2 {
                    return Err(format!("ガウス曲率 K は、座標が 2 つの計量のものです（この計量の座標は ({}) の {} つ。スカラー曲率 R・リッチ R_{{ij}} は書けます）", self.chart.listed(), self.chart.n()));
                }
                let r = self.lowered(&self.curvature()?, 0)?;
                self.book.say_line("ガウス曲率は K = R_{1212}/det g（= R/2）");
                Ok(Val::scalar(self.fit(&div(r.c[self.offset(&[0, 1, 0, 1])].clone(), self.determinant()))))
            }
        }
    }

    /// リッチ $R_{lj}=R^i{}_{lij}$
    pub(super) fn ricci(&self) -> R<Val> {
        let r = self.curvature()?;
        let n = self.chart.n();
        let c = self.all(2).iter().map(|at| self.fit(&add((0..n).map(|a| r.c[self.offset(&[a, at[0], a, at[1]])].clone()).collect()))).collect();
        Ok(Val { up: vec![false, false], c })
    }

    /// $\det g$
    pub(super) fn determinant(&self) -> Term {
        self.fit(&super::determinant(&self.chart.metric))
    }

    /// 添字 `k` を下げる（もう下なら、そのまま）
    pub(super) fn lowered(&self, v: &Val, k: usize) -> R<Val> {
        if v.up[k] { self.moved(v, k) } else { Ok(v.clone()) }
    }

    /// 字句 `k` からの `@det(g)`・`@det g`・`abs(g)`・`sqrt(abs(g))`・`sqrt(@det g)`: 行列式か、その正の平方根と、次の字句
    pub(super) fn volume(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Val, usize)>> {
        if !super::has_metric(self.sheet) || self.scalar_named("g") {
            return Ok(None);
        }
        let end = |k: usize| gram(s, k, b);
        if let Some((e, _)) = end(k) {
            self.measured()?;
            let d = self.determinant();
            // |g| は det g の絶対値
            let bars = matches!(s.tok(k), Some(Tok::Func(_)));
            return Ok(Some((Val::scalar(if bars { crate::exact::term::call(crate::functions::Func::Abs, vec![d]) } else { d }), e)));
        }
        let root = matches!(s.tok(k), Some(Tok::Func(crate::functions::Func::Sqrt))) && s.tok(k + 1) == Some(&Tok::LParen);
        let Some(close) = s.close(k + 1).filter(|c| root && *c < b) else { return Ok(None) };
        let minus = s.tok(k + 2) == Some(&Tok::Minus);
        let Some((e, bars)) = end(k + 2 + usize::from(minus)) else { return Ok(None) };
        if e != close {
            return Ok(None);
        }
        self.measured()?;
        let Some((root, assumed)) = &self.chart.root else { return Ok(None) };
        // √det g は、det g が正のとき（√(−det g) は負のとき）だけ
        let square = mul(vec![root.clone(), root.clone()]);
        let d = self.determinant();
        let same = self.calc.zero(&sub(square.clone(), if minus { neg(d.clone()) } else { d.clone() }));
        if !bars && !same {
            return Err(format!("det g の符号が{}なので、この根号の値は実数になりません（√|g| と書いてください）", if self.calc.zero(&add(vec![square, d])) != minus { "負" } else { "正" }));
        }
        if !assumed.is_empty() {
            self.book.say_line(&format!("{} の所で", assumed.join("・")));
        }
        Ok(Some((Val::scalar(root.clone()), close + 1)))
    }

    /// 字句 `k` が、この段の添字つきの名前か、曲率の名前か
    pub(super) fn curved_at(&self, s: &Scan, k: usize) -> Option<Curved> {
        if christoffel(s, k, self.sheet).is_some() || self.indexable(s, k) {
            return None;
        }
        curved(self.sheet, var(s, k)?)
    }
}
