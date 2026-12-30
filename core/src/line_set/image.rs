//! 数直線の集合の像 {f(t) ∣ t ∈ T}（文書 26 の 2.4）。
//!
//! f の折れ目・値の無い所・導関数の零点で T を分けると、間では f は単調で連続なので、像は「両端での片側の極限」の間の開区間になる。
//! それに、T に入る分ける点の値を足して和を取る。どの t でも取られない端だけが、開いた端として残る

use super::signs::{Sign, Solver};
use super::{LineSet, Span};
use crate::eval::Program;
use crate::interval::Interval;
use crate::limit::{program_samples, side_judged, Behavior};
use crate::parser::Expr;

/// 数直線の全体の代わりにする範囲の端。これ以上の端は ±∞ とみなし、f の値は極限で決める
pub(crate) const FAR: f64 = 1_099_511_627_776.0;

/// f が折れ目なく書ける区間と、その式
type Region = (f64, f64, Expr);

struct Work<'a, 'b> {
    s: &'a Solver<'b>,
    found: Vec<Span>,
    /// 分けきれなかった区間。ほかで見つけた像に収まるかを後で見る
    pending: Vec<Region>,
    doubt: bool,
}

/// 像。`unknown` は、T に入るか決まらなかった t の区間。`clip` の外は切り落とす（切った端は閉じた端にする）
pub(crate) fn image(s: &Solver, f: &Expr, t: &LineSet, unknown: &[(f64, f64)], clip: (f64, f64)) -> LineSet {
    let mut w = Work { s, found: Vec::new(), pending: Vec::new(), doubt: false };
    for span in &t.spans {
        if span.is_point() {
            w.point(f, span.lo);
        } else {
            w.span(f, span);
        }
    }
    w.pending.extend(unknown.iter().map(|&(a, b)| (a, b, f.clone())));
    let tol = |v: f64| 1e-9 * v.abs().max(1e-3 * s.size);
    let mut set = LineSet::of(std::mem::take(&mut w.found), &tol);
    // 分けきれなかった所（sin t の遠く・sin(1/t) の 0 の近く）: 値の範囲が、もう見つけた像に入るなら、足すものは無い
    let mut extra = Vec::new();
    for (a, b, e) in std::mem::take(&mut w.pending) {
        if !w.enclosed(&set, &e, a, b, clip) {
            w.doubt = true;
            if unknown.iter().all(|u| *u != (a, b)) {
                extra.extend(w.hull(&e, a, b));
            }
        }
    }
    if !extra.is_empty() {
        extra.extend(set.spans.iter().copied());
        set = LineSet::of(extra, &tol);
    }
    set.complete = !w.doubt && !s.sampled.get();
    set.clipped(clip.0, clip.1)
}

/// f を、折れ目・跳びの間ごとの、折れ目の無い式に分ける。戻り値の 2 つ目は、分けられなかった区間（文書 26 の SN11）
#[allow(clippy::type_complexity)]
pub(crate) fn regions(s: &Solver, f: &Expr, lo: f64, hi: f64) -> (Vec<(f64, f64, Expr)>, Vec<(f64, f64)>) {
    let mut w = Work { s, found: Vec::new(), pending: Vec::new(), doubt: false };
    let mut out = Vec::new();
    w.regions(f, lo, hi, &mut out);
    (out, w.pending.into_iter().map(|p| (p.0, p.1)).collect())
}

/// 折れ目の無い式の、x での片側の極限（`dir` は x から離れる向き、`defined` は x で値があるか）。求められなければ None
pub(crate) fn one_side(s: &Solver, e: &Expr, x: f64, dir: f64, defined: bool) -> Option<f64> {
    let prog = s.program(e)?;
    Work { s, found: Vec::new(), pending: Vec::new(), doubt: false }.side(e, &prog, x, dir, defined)
}

impl Work<'_, '_> {
    fn point(&mut self, f: &Expr, t: f64) {
        let v = self.s.value(f, t).v;
        if v.is_finite() {
            self.found.push(Span::point(v));
        }
    }

    /// 折れる関数を、折れ目の間ごとの式に直した区間の並び
    fn regions(&mut self, f: &Expr, lo: f64, hi: f64, out: &mut Vec<Region>) {
        let Some(node) = self.s.bent(f) else {
            out.push((lo, hi, f.clone()));
            return;
        };
        for (a, b, part) in self.s.split(f, &node, lo, hi).0 {
            match part {
                Ok(e) => self.regions(&e, a, b, out),
                Err(Sign::Undef) => {}
                Err(_) => self.pending.push((a, b, f.clone())),
            }
        }
    }

    fn span(&mut self, f: &Expr, t: &Span) {
        let mut regions = Vec::new();
        self.regions(f, t.lo, t.hi, &mut regions);
        let inside = |x: f64| x.abs() < FAR && t.contains(x);
        for (lo, hi, e) in regions {
            // 枝がとても多い関数（$\sqrt[n]n$ の n を動かしたもの）は、ここで時間を使い切る。残りは、決まらない所にする
            if crate::timing::overtime() {
                self.pending.push((lo, hi, e));
                continue;
            }
            let dom = self.s.domain(&e, lo, hi);
            for (k, &g) in dom.gaps.iter().enumerate() {
                let (p, q) = (dom.xs[k], dom.xs[k + 1]);
                match g {
                    Sign::Undef => {}
                    Sign::Pos => self.smooth(f, &e, (p, dom.at[k] == Sign::Pos), (q, dom.at[k + 1] == Sign::Pos), &inside),
                    _ => self.pending.push((p, q, e.clone())),
                }
            }
            for &x in dom.xs.iter().filter(|x| inside(**x)) {
                self.point(f, x);
            }
        }
    }

    /// 値があって折れ目の無い (p, q)（組の 2 つ目は、端の点でも値があるか）
    fn smooth(&mut self, f: &Expr, e: &Expr, p: (f64, bool), q: (f64, bool), inside: &dyn Fn(f64) -> bool) {
        let Some(prog) = self.s.program(e) else {
            self.pending.push((p.0, q.0, e.clone()));
            return;
        };
        let Ok(d) = crate::diff::diff(e, self.s.var) else {
            self.pending.push((p.0, q.0, e.clone()));
            return;
        };
        let cut = self.s.signs(&d, p.0, q.0);
        let n = cut.xs.len() - 1;
        // 遠くの極限と、丸めで同じ値になる分け目の点: 取られない端を、取られる端にしない（(eᵗ − e⁻ᵗ)/(eᵗ + e⁻ᵗ) は t = 20 で 1 に丸まる）
        let mut limits: Vec<f64> = Vec::new();
        // 導関数の符号が決まった区間の、取られない端（最初の区間の左・最後の区間の右）。そこまで折り返しが無いときだけ見る。
        // 符号が決まるかどうかは最後の桁の丸めで変わるので、上と両方で見ないと、計算機によって答えが変わる（x/√(1 + x²) の 1）
        let mut open: [Option<f64>; 2] = [None, None];
        for (k, &g) in cut.gaps.iter().enumerate() {
            let (a, b) = (cut.xs[k], cut.xs[k + 1]);
            if crate::timing::overtime() {
                self.pending.push((a, b, e.clone()));
                continue;
            }
            let from = |s: &Self| s.side(e, &prog, a, 1.0, k > 0 || p.1);
            let to = |s: &Self| s.side(e, &prog, b, -1.0, k + 1 < n || q.1);
            match g {
                Sign::Zero => self.point(e, 0.5 * a + 0.5 * b),
                Sign::Neg | Sign::Pos => match (from(self), to(self)) {
                    (Some(u), Some(v)) => {
                        self.found.push(Span::new(u.min(v), u.max(v), true, true));
                        if k == 0 && (a.abs() >= FAR || !p.1) && u.is_finite() {
                            open[0] = Some(u);
                        }
                        if k + 1 == n && (b.abs() >= FAR || !q.1) && v.is_finite() {
                            open[1] = Some(v);
                        }
                    }
                    _ => self.pending.push((a, b, e.clone())),
                },
                // 導関数の符号が決まらない所（遠くで 0 に近づく）: 標本が単調で、両端の値があるなら、単調とみなす
                _ => match (from(self), to(self)) {
                    (Some(u), Some(v)) if self.monotone(e, a, b, u, v) => {
                        self.found.push(Span::new(u.min(v), u.max(v), true, true));
                        let ends = [(a.abs() >= FAR || (k == 0 && !p.1), u), (b.abs() >= FAR || (k + 1 == n && !q.1), v)];
                        // 時間切れで符号が決まらなかっただけなら、標本の間の山を見落としているかもしれない（x¹⁰⁰ e⁻ˣ の標本は両端の 0 ばかり）。
                        // 両端が同じ値なら、単調なのは定数だけなので、これも同じ
                        // 遠くや細かい所に山のありうる式（$\arctan t+5e^{-(t-12345)^2}$）も、標本の間に落としているかもしれない
                        let far = if self.s.near.is_finite() { self.s.near } else { 32.0 };
                        self.doubt |= self.s.hurried.get() || u == v || !ends.iter().any(|e| e.0) || !crate::claim::doubt::ordinary(e, far);
                        limits.extend(ends.iter().filter(|e| e.0 && e.1.is_finite()).map(|e| e.1));
                    }
                    _ => self.pending.push((a, b, e.clone())),
                },
            }
        }
        for k in 1..n {
            let (x, turn) = (cut.xs[k], matches!((cut.gaps[k - 1], cut.gaps[k]), (Sign::Neg, Sign::Pos) | (Sign::Pos, Sign::Neg)));
            let v = self.s.value(f, x).v;
            let near = |l: &f64| (l - v).abs() <= 1e-9 * l.abs().max(1e-3 * self.s.size);
            let straight = |g: &[Sign]| !(g.contains(&Sign::Pos) && g.contains(&Sign::Neg));
            let rounded = open[0].is_some_and(|l| near(&l) && straight(&cut.gaps[..=k])) || open[1].is_some_and(|l| near(&l) && straight(&cut.gaps[k - 1..]));
            if inside(x) && (turn || !rounded && !limits.iter().any(near)) {
                self.point(f, x);
            }
        }
    }

    /// x での片側の極限（`dir` は x から離れる向き）。x で値があって折れ目が無ければ、その値
    fn side(&self, e: &Expr, prog: &Program, x: f64, dir: f64, defined: bool) -> Option<f64> {
        if x.abs() < FAR && defined {
            let v = self.s.value(e, x).v;
            if v.is_finite() {
                return Some(v);
            }
        }
        // ∞ の側は、x の向きへ遠ざかる標本を見る
        let (at, dir) = if x.abs() < FAR { (x, dir) } else { (f64::INFINITY.copysign(x), 1.0_f64.copysign(x)) };
        let mut sample = |xs: &[f64]| Ok(program_samples(prog, xs));
        if let Ok((Behavior::Value(v), _)) = side_judged(&mut sample, at, dir) {
            // 極限の見積もりは 9〜10 桁。その幅の中のいちばん短い小数にする（0.99999999998 → 1）
            let pad = 2e-10 * v.abs().max(1e-3 * self.s.size);
            return Some(if v.is_finite() { crate::boundary::shortest(v - pad, v + pad) } else { v });
        }
        // 極に近づくと大きくなり続ける（丸めで頭打ちになって、上の判定では決まらない）
        if at.is_finite() {
            let xs: Vec<f64> = (8..40).map(|k| at + dir * at.abs().max(1.0) * 0.5_f64.powi(k)).collect();
            let v = program_samples(prog, &xs);
            if v.iter().all(|w| w.is_finite()) && v.windows(2).all(|w| w[1].abs() > w[0].abs() && w[0] * w[1] > 0.0) && v[31].abs() > 1e6 * v[0].abs() {
                return Some(f64::INFINITY.copysign(v[31]));
            }
        }
        self.symbolic(e, at, dir)
    }

    /// 標本で決まらない極限を、式の計算で求める（遠くで桁落ちする √(t+1) − √t・(1 + 1/t)^t、あふれる t e^(−t)）
    fn symbolic(&self, e: &Expr, at: f64, dir: f64) -> Option<f64> {
        use crate::exact::limit::{limit, take_notes, Lim, Point};
        use crate::exact::term::Term;
        const VAR: &str = " line set t";
        let to = if at == f64::INFINITY {
            Point::PlusInf
        } else if at == f64::NEG_INFINITY {
            Point::MinusInf
        } else if at.fract() == 0.0 {
            Point::Finite(Term::Num(crate::exact::num::rat_of_literal(at)?))
        } else {
            return None;
        };
        let defs = crate::expand::current_defs();
        let (found, _) = crate::exact::with_work_limit(200_000, || {
            let mut c = crate::exact::convert::Converter::new(&defs, self.s.params);
            let t = c.term_with(vec![(self.s.var.to_string(), Term::Sym(VAR.into()))], e).ok()?;
            limit(&t, VAR, &to, if dir > 0.0 { 1 } else { -1 }).ok()
        });
        take_notes();
        match found? {
            Lim::PlusInf => Some(f64::INFINITY),
            Lim::MinusInf => Some(f64::NEG_INFINITY),
            Lim::Value(t) => crate::exact::ode::real_value(&t).filter(|v| v.is_finite()),
        }
    }

    /// 両端へ等比に近づく標本の位置
    fn ladder(a: f64, b: f64) -> Vec<f64> {
        let mut xs: Vec<f64> = (1..60).map(|i| 0.7_f64.powi(i)).flat_map(|w| [a + (b - a) * w, b - (b - a) * w]).filter(|x| *x > a && *x < b).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        xs
    }

    /// 標本が、a での値 u から b での値 v まで単調に進むか（丸めの分は許す。あふれて値の無い標本は飛ばす）
    fn monotone(&self, e: &Expr, a: f64, b: f64, u: f64, v: f64) -> bool {
        let up = u <= v;
        let mut last = (u, 0.0);
        for w in Self::ladder(a, b).into_iter().map(|x| self.s.value(e, x)).filter(|w| w.v.is_finite()) {
            let slack = 1e-9 * w.v.abs().min(last.0.abs()).max(1e-3 * self.s.size) + 4.0 * (w.err + last.1);
            if if up { w.v < last.0 - slack } else { w.v > last.0 + slack } {
                return false;
            }
            last = (w.v, w.err);
        }
        let slack = 1e-9 * last.0.abs().max(1e-3 * self.s.size) + 4.0 * last.1;
        if up { last.0 <= v + slack } else { last.0 >= v - slack }
    }

    /// 標本の値の範囲（決めきれなかった所の、見えている分）
    fn hull(&self, e: &Expr, a: f64, b: f64) -> Option<Span> {
        let prog = self.s.program(e)?;
        let v: Vec<f64> = self.s.eval(&prog, &Self::ladder(a, b)).into_iter().filter(|v| v.is_finite()).collect();
        let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
        (lo <= hi).then(|| Span::closed(lo, hi))
    }

    /// [a, b] の上の e の値（`clip` の中だけ）が、もう見つけた像に入ると、区間演算で言えるか
    fn enclosed(&self, set: &LineSet, e: &Expr, a: f64, b: f64, clip: (f64, f64)) -> bool {
        let Some(prog) = self.s.program(e).filter(Program::supports_interval) else { return false };
        let mut xs = vec![a];
        xs.extend(Self::ladder(a, b));
        xs.push(b);
        xs.windows(2).all(|w| {
            let v = prog.eval_interval_dec(&[Interval::new(w[0], w[1])]);
            let (lo, hi) = (v.lo.max(clip.0), v.hi.min(clip.1));
            let eps = 1e-9 * lo.abs().max(hi.abs()).max(1e-3 * self.s.size);
            v.is_empty() || lo > hi || set.spans.iter().any(|s| s.lo <= lo + eps && hi - eps <= s.hi)
        })
    }
}
