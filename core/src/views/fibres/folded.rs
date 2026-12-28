//! 数直線の写像 $g$ で、値 $y$ へ来る元の全部: $g$ を単調な区間に分け、区間ごとに 1 つずつ戻す。
//!
//! - 個数 $N(y)=\#\{x\mid g(x)=y\}$
//! - 重みつきの和 $\sum_{g(x)=y}\frac{p(x)}{\lvert g'(x)\rvert}$（$p$ は元の側の密度。$Y=g(X)$ の密度になる）
//! - $g(x)\le y$ となる元の側の区間（$P(Y\le y)$ は、そこに入る $p$ の量）
//!
//! 単調な区間は、導関数の符号から決める（`views/darboux/shape.rs`）。分けきれない $g$ は、理由を言って断る（途中までの個数を答えない）

use crate::eval::{Params, Program};
use crate::parser::Expr;
use crate::views::darboux::shape::{rises, shape};

/// 単調な区間 1 つ（`from`・`to` は、区間の左の端・右の端での極限）
#[derive(Debug, Clone)]
pub(crate) struct Piece {
    pub a: f64,
    pub b: f64,
    pub from: f64,
    pub to: f64,
    g: Program,
    slope: Program,
}

/// $[a,b]$ の上の $g$
#[derive(Debug, Clone)]
pub(crate) struct Folded {
    pub pieces: Vec<Piece>,
    /// 値がずっと同じ区間（区間・値）。そこへ来る元は無限個ある
    pub flat: Vec<(f64, f64, f64)>,
    pub range: (f64, f64),
}

fn one(p: &Program, x: f64) -> f64 {
    let mut out = [f64::NAN];
    p.eval_batch_real(&[&[x]], &mut out);
    out[0]
}

impl Piece {
    fn low(&self) -> f64 {
        self.from.min(self.to)
    }

    fn high(&self) -> f64 {
        self.from.max(self.to)
    }

    pub fn rising(&self) -> bool {
        self.to > self.from
    }

    /// $g(x)=y$ の $x$（$y$ は端の値の間）
    fn back(&self, y: f64) -> f64 {
        let up = self.rising();
        let (mut lo, mut hi) = (self.a, self.b);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if !(mid > lo && mid < hi) {
                break;
            }
            let v = one(&self.g, mid);
            if v == y {
                return mid;
            }
            if (v < y) == up { lo = mid } else { hi = mid }
        }
        // 近いほうの端
        let gap = |x: f64| { let v = one(&self.g, x); if v.is_finite() { (v - y).abs() } else { f64::INFINITY } };
        if gap(lo) <= gap(hi) { lo } else { hi }
    }
}

impl Folded {
    /// 展開した式 `e`（変数は `var`。ほかはスライダー）の、$[a,b]$ の上の単調な区間
    pub fn of(e: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Result<Folded, String> {
        const HARD: &str = "上がり下がりの区間に分けきれないので、値へ来る元の全部は並べられません";
        if !(a < b && a.is_finite() && b.is_finite()) {
            return Err("元の範囲は、端のある区間にしてください".into());
        }
        let s = shape(e, var, params, a, b)?;
        if !s.complete() || s.sampled {
            return Err(HARD.into());
        }
        let size = 10.0_f64.max(2.0 * a.abs()).max(2.0 * b.abs());
        let (mut pieces, mut flat) = (Vec::new(), Vec::new());
        for gap in &s.gaps {
            let (runs, stuck) = rises(gap, var, params, size);
            if !stuck.is_empty() {
                return Err(HARD.into());
            }
            let d = crate::diff::diff(&gap.e, var).map_err(|_| HARD.to_string())?;
            let g = Program::compile_with(&gap.e, &[var], params)?;
            let slope = Program::compile_with(&d, &[var], params)?;
            for r in runs {
                if r.from == r.to {
                    flat.push((r.a, r.b, r.from));
                } else {
                    pieces.push(Piece { a: r.a, b: r.b, from: r.from, to: r.to, g: g.clone(), slope: slope.clone() });
                }
            }
        }
        Ok(Folded { pieces, flat, range: (a, b) })
    }

    /// $\sum_{g(x)=y}\frac{p(x)}{\lvert g'(x)\rvert}$。単調な区間の端に来る元は、片側だけの分なので半分に数える: 値の跳ばない所では
    /// 左右の極限と同じになり（$\sin X$ の 0。端の 0・$2\pi$ と中の $\pi$）、跳ぶ所では真ん中になる。値がずっと同じ区間に当たれば NaN
    pub fn density(&self, y: f64, p: &dyn Fn(f64) -> f64) -> f64 {
        let size = self.size();
        let near = |v: f64| (v - y).abs() <= 1e-12 * size.max(y.abs());
        if self.flat.iter().any(|f| near(f.2)) {
            return f64::NAN;
        }
        let at = |piece: &Piece, x: f64| p(x) / one(&piece.slope, x).abs();
        self.pieces
            .iter()
            .map(|q| match (near(q.from), near(q.to)) {
                (true, _) => 0.5 * at(q, q.a),
                (_, true) => 0.5 * at(q, q.b),
                _ if q.low() < y && y < q.high() => at(q, q.back(y)),
                _ => 0.0,
            })
            .sum()
    }

    /// いちばん大きい値（上限）
    pub fn top(&self) -> f64 {
        self.pieces.iter().map(Piece::high).chain(self.flat.iter().map(|f| f.2)).fold(f64::NEG_INFINITY, f64::max)
    }

    fn size(&self) -> f64 {
        self.pieces.iter().flat_map(|p| [p.from, p.to]).filter(|v| v.is_finite()).fold(0.0, |m: f64, v| m.max(v.abs()))
    }

    /// 値 $y$ へ来る元の全部（小さい順）。`edges` なら単調な区間の端も調べる（折り返しの点は 1 つに数える）。
    /// 値がずっと同じ区間に当たれば None（無限個）
    pub fn sources(&self, y: f64, edges: bool) -> Option<Vec<f64>> {
        let size = self.size();
        let near = |v: f64| (v - y).abs() <= 1e-12 * size.max(y.abs());
        if self.flat.iter().any(|f| near(f.2)) {
            return None;
        }
        let mut out: Vec<f64> = Vec::new();
        for p in &self.pieces {
            let x = if near(p.from) || near(p.to) {
                let x = if near(p.from) { p.a } else { p.b };
                // 端の値が、本当にその点の値か（開いた端・値の無い点は除く）
                if !edges || !near(one(&p.g, x)) {
                    continue;
                }
                x
            } else if p.low() < y && y < p.high() {
                p.back(y)
            } else {
                continue;
            };
            if out.last().is_none_or(|l| (l - x).abs() > 1e-12 * self.range.0.abs().max(self.range.1.abs())) {
                out.push(x);
            }
        }
        Some(out)
    }

    /// $g(x)\le y$ の元の区間（小さい順。隣り合うものは 1 つに）
    pub fn below(&self, y: f64) -> Vec<(f64, f64)> {
        let mut parts: Vec<(f64, f64)> = self.flat.iter().filter(|f| f.2 <= y).map(|f| (f.0, f.1)).collect();
        for p in &self.pieces {
            if p.high() <= y {
                parts.push((p.a, p.b));
            } else if p.low() < y {
                let x = p.back(y);
                parts.push(if p.rising() { (p.a, x) } else { (x, p.b) });
            }
        }
        parts.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut out: Vec<(f64, f64)> = Vec::new();
        for (a, b) in parts {
            match out.last_mut() {
                Some(l) if a <= l.1 => l.1 = l.1.max(b),
                _ => out.push((a, b)),
            }
        }
        out
    }

    /// 個数や式の変わる値（折り返し・端の値）。小さい順
    pub fn levels(&self) -> Vec<f64> {
        let mut v: Vec<f64> = self.pieces.iter().flat_map(|p| [p.from, p.to]).chain(self.flat.iter().map(|f| f.2)).filter(|v| v.is_finite()).collect();
        v.sort_by(f64::total_cmp);
        let size = v.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
        v.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * size);
        v
    }
}
