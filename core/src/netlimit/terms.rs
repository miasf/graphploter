//! 数列の番号 $n$ の作り方（文書 28 の 2.4 の「$\lim_{a_n \to 0}$」。[`Nearby`] の 2 つ目）。
//!
//! 近づくのは、$a_n$ が $q_0$ の近くに入る番号 $n$。前提として $a_n \to q_0$（$n \to \infty$）を確かめ、近づかない数列は誤りにする
//! （部分列だけが近づく $\sin n \to 0$ なども「近づきません」）。$a_n$ がちょうど $q_0$ の項は、ふつうの極限で $x = a$ を除くのと同じく使わない

use super::careful::Careful;
use super::spread::{delta, End, Nearby, Shell};
use crate::eval::{Params, Program};
use crate::expand::Expander;
use crate::limit;
use crate::parser::Expr;
use std::cell::RefCell;

/// 続けて全部調べる番号（一般項の式があるとき・漸化式のとき）
const ALL: usize = 512;
/// 一般項の式があるときに調べる、いちばん大きい番号 $2^{46}$ と、漸化式などで 1 項ずつ計算するときの番号
const FAR: i32 = 46;
const LAST: usize = 4096;

/// 標本 1 つ: 番号・$a_n$・近さ・$E$ とその丸め誤差
#[derive(Clone, Copy, Debug)]
pub struct Term {
    pub n: f64,
    pub q: f64,
    pub d: f64,
    pub e: f64,
    noise: f64,
}

#[derive(Clone)]
pub struct Terms {
    /// 使える標本（番号の順）
    pub list: Vec<Term>,
    /// $q_0$ ちょうどの項の番号
    exact: Vec<f64>,
}

/// 番号 `var` で動く数列の項（`a_(n)`・`a_(n+1)`）の節を、出てきた順に
pub fn indexed(e: &Expr, var: &str) -> Vec<Expr> {
    let found = RefCell::new(Vec::new());
    e.rewrite(&|node| {
        if matches!(node, Expr::Index { index, .. } if index.uses_var(var)) {
            let mut f = found.borrow_mut();
            if !f.contains(node) {
                f.push(node.clone());
            }
            return Some(node.clone());
        }
        None
    });
    found.into_inner()
}

/// 数列の項を一般項の式に直したもの（漸化式・規則が 2 つ以上・初項のスライダーのある数列なら `None`）
pub(crate) fn closed(e: &Expr, x: &Expander, depth: usize) -> Option<Expr> {
    let failed = std::cell::Cell::new(depth > 8);
    let out = e.rewrite(&|node| {
        let Expr::Index { name, index } = node else { return None };
        let own = |p: &String| p.strip_prefix(name.as_str()).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
        let rule = x.defs.seq(name).and_then(|s| s.single_step()).filter(|_| !failed.get() && !x.params.keys().any(own));
        let body = rule.and_then(|(v, shift, body)| {
            crate::expand::note_used(name);
            let at = if shift == 0 { (**index).clone() } else { Expr::Bin(crate::parser::BinOp::Sub, index.clone(), Box::new(Expr::Num(shift as f64))) };
            closed(&body.substitute(&|s| (s == v).then(|| at.clone())), x, depth + 1)
        });
        if body.is_none() {
            failed.set(true);
        }
        Some(body.unwrap_or_else(|| node.clone()))
    });
    (!failed.get()).then_some(out)
}

fn run(p: &Program, cols: &[Vec<f64>], len: usize) -> Vec<f64> {
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![num_complex::Complex64::default(); len];
    p.eval_batch(&refs, &mut out);
    out.into_iter().map(limit::real_sample).collect()
}

/// 番号 `ns` の列と、項の列。1 項ずつ計算して、項が多すぎれば短くする
fn columns(x: &Expander, nodes: &[Expr], var: &str) -> Result<(Vec<Vec<f64>>, Vec<Vec<f64>>), String> {
    let forms: Option<Vec<Expr>> = nodes.iter().map(|n| closed(n, x, 0)).collect();
    if let Some(forms) = forms {
        let compiled: Result<Vec<(Program, Careful)>, String> = forms
            .iter()
            .map(|e| {
                let e = Expander::new(x.defs, x.params).scalar(e)?;
                let p = Program::compile_with(&e, &[var], x.params)?;
                crate::expand::note_params(p.used_params());
                Ok((p, Careful::new(&e, &[var.to_string()], x.params)))
            })
            .collect();
        if let Ok(compiled) = compiled {
            let mut ns: Vec<f64> = (1..=ALL).map(|n| n as f64).collect();
            for j in 9..FAR {
                let base = f64::from(j).exp2();
                // 続く 24 個（周期を見る）と、間に散らした番号（ゆっくりした揺れを見る）
                ns.extend((0..24).map(|k| base + f64::from(k)));
                ns.extend((1..200).map(|k| (base * (1.0 + f64::from(k) / 200.0)).floor() + f64::from(k * k % 7)));
            }
            ns.sort_by(f64::total_cmp);
            ns.dedup();
            let ns = vec![ns];
            let mut cols = ns.clone();
            let mut off = vec![vec![0.0; ns[0].len()]];
            for (p, c) in &compiled {
                let v = run(p, &ns, ns[0].len());
                off.push(ns[0].iter().zip(&v).map(|(n, v)| c.noise(&[*n], &[]).unwrap_or(1e-15 * v.abs())).collect());
                cols.push(v);
            }
            return Ok((cols, off));
        }
    }
    // 漸化式など: 番号を数にして 1 項ずつ（前の項は覚えている）
    let mut one = Expander::new(x.defs, x.params);
    let mut cols: Vec<Vec<f64>> = vec![Vec::new(); nodes.len() + 1];
    let ns = (1..=ALL).chain([1024, 2048, LAST - 24].into_iter().flat_map(|b| (0..24).map(move |k| b + k)));
    for n in ns {
        let mut row = vec![n as f64];
        for node in nodes {
            let at = node.substitute(&|s| (s == var).then_some(Expr::Num(n as f64)));
            let v = one.scalar(&at).and_then(|e| Program::compile_with(&e, &[], x.params));
            match v {
                Ok(p) => {
                    crate::expand::note_params(p.used_params());
                    row.push(run(&p, &[], 1)[0]);
                }
                Err(e) if cols[0].len() < 12 => return Err(e),
                Err(_) => break,
            }
        }
        if row.len() < cols.len() {
            break;
        }
        cols.iter_mut().zip(row).for_each(|(c, v)| c.push(v));
    }
    let off = cols.iter().enumerate().map(|(k, c)| c.iter().map(|v| if k == 0 { 0.0 } else { 2.5e-16 * v.abs() }).collect()).collect();
    Ok((cols, off))
}

impl Terms {
    /// `left` → `target` の、`body` の標本。`var` は番号の文字
    pub(crate) fn new(x: &Expander, left: &Expr, target: f64, side: i8, body: &Expr, var: &str) -> Result<Terms, String> {
        let mut nodes = indexed(left, var);
        for n in indexed(body, var) {
            if !nodes.contains(&n) {
                nodes.push(n);
            }
        }
        // 番号の文字は「#n」、項は「#a0」, …
        let hash = "#n".to_string();
        let own: Vec<Expr> = nodes.iter().map(|n| n.substitute(&|s| (s == var).then(|| Expr::Var(hash.clone())))).collect();
        let (cols, off) = columns(x, &own, &hash)?;
        let names: Vec<String> = std::iter::once(hash.clone()).chain((0..nodes.len()).map(|k| format!("#a{k}"))).collect();
        let program = |e: &Expr| -> Result<(Program, Careful), String> {
            let e = e.rewrite(&|node| nodes.iter().position(|n| n == node).map(|k| Expr::Var(names[k + 1].clone())));
            let e = e.substitute(&|s| (s == var).then(|| Expr::Var(hash.clone())));
            let e = Expander::new(x.defs, x.params).scalar(&e)?;
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            let p = Program::compile_with(&e, &refs, x.params)?;
            crate::expand::note_params(p.used_params());
            Ok((p, Careful::new(&e, &names, x.params)))
        };
        let count = cols[0].len();
        let (qp, qn) = program(left)?;
        let q = run(&qp, &cols, count);
        // 中身を命令列にできない（番号まで足す Σ など）なら、番号ごとに計算する
        let compiled = program(body).ok();
        let mut single = Expander::new(x.defs, x.params);
        let e = match &compiled {
            Some((p, _)) => run(p, &cols, count),
            None => each(&mut single, body, var, &cols[0], x.params)?,
        };
        let mut out = Terms { list: Vec::new(), exact: Vec::new() };
        for i in 0..count {
            let at: Vec<f64> = cols.iter().map(|c| c[i]).collect();
            let given: Vec<f64> = off.iter().map(|c| c[i]).collect();
            let blur = qn.noise(&at, &given).unwrap_or(1e-15 * q[i].abs());
            let d = if target.is_infinite() {
                if q[i].signum() == target.signum() { 1.0 / q[i].abs() } else { f64::INFINITY }
            } else if (q[i] - target) * f64::from(side) < 0.0 {
                f64::INFINITY
            } else {
                (q[i] - target).abs()
            };
            if q[i].is_nan() {
                continue;
            }
            // 丸めの残りだけの項（sin(πn)）も、ちょうどと見る
            if target.is_finite() && d <= 16.0 * (blur + 1.2e-16 * target.abs()) {
                out.exact.push(cols[0][i]);
                continue;
            }
            let noise = compiled.as_ref().and_then(|(_, c)| c.noise(&at, &given)).unwrap_or(1e-14 * e[i].abs());
            // 丸めの残りだけの値（sin(πn) など）は 0
            let (e, noise) = if e[i].abs() <= 16.0 * noise && noise <= 1e-9 { (0.0, 0.0) } else { (e[i], noise) };
            out.list.push(Term { n: cols[0][i], q: q[i], d, e, noise });
        }
        Ok(out)
    }

    /// 途中からずっと $q_0$ ちょうどか（$2^{-n}$ が f64 の下にあふれて 0 になるのは、近づいているので数えない）
    pub fn stuck(&self) -> bool {
        match (self.list.last(), self.exact.last()) {
            (None, _) => true,
            (Some(l), Some(e)) => l.n < 0.25 * e && l.d > 1e-100,
            _ => false,
        }
    }

    /// 使わなかった、$q_0$ ちょうどの項の数
    pub fn left_out(&self) -> usize {
        let last = self.list.last().map_or(0.0, |l| l.n);
        self.exact.iter().filter(|n| **n < last).count()
    }

    /// 倍々の番号の区切りごとの、いちばん遠い項の近さ（番号の対数, 近さ）
    pub fn tails(&self) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = Vec::new();
        for t in &self.list {
            let j = t.n.log2().floor();
            match out.last_mut() {
                Some(l) if l.0 == j => l.1 = l.1.max(t.d),
                _ => out.push((j, t.d)),
            }
        }
        out
    }

    /// $q > q_0$・$q < q_0$ の項があるか
    pub fn sides(&self, target: f64) -> (bool, bool) {
        let half = &self.list[self.list.len() / 2..];
        (half.iter().any(|t| t.q > target), half.iter().any(|t| t.q < target))
    }

    /// 近さが 0 に近づくか。`None` は決められない
    pub fn approaches(&self) -> Option<bool> {
        let t = self.tails();
        let n = t.len();
        if n < 3 {
            // 数項で丸めの下まで行った（1/n! など）
            return Some(self.list.last().is_some_and(|l| l.d < 1e-6));
        }
        let (a, b, c) = (t[n / 3], t[2 * n / 3], t[n - 1]);
        if !c.1.is_finite() || (c.1 >= 0.95 * a.1 && c.1 >= 0.95 * b.1) {
            return Some(false);
        }
        if c.1 < 1e-6 * a.1.min(1.0) || (c.1 < 0.3 * b.1 && b.1 < 0.3 * a.1) {
            return Some(true);
        }
        // 1/ln n のようにゆっくり: 番号の対数の逆数で 0 へ延ばして、残りが無いこと
        let rest = |p: (f64, f64), q: (f64, f64)| (q.0 * q.1 - p.0 * p.1) / (q.0 - p.0);
        let (r, s) = (rest(a, c), rest(b, c));
        if r.abs() < 0.05 * c.1 && s.abs() < 0.05 * c.1 {
            Some(true)
        } else if r > 0.5 * c.1 && s > 0.5 * c.1 {
            Some(false)
        } else {
            None
        }
    }
}

/// 番号ごとに展開して計算した値
fn each(one: &mut Expander, body: &Expr, var: &str, ns: &[f64], params: &Params) -> Result<Vec<f64>, String> {
    let mut out = Vec::with_capacity(ns.len());
    for &n in ns {
        if n > LAST as f64 {
            out.push(f64::NAN);
            continue;
        }
        let at = body.substitute(&|s| (s == var).then_some(Expr::Num(n)));
        match one.scalar(&at).and_then(|e| Program::compile_with(&e, &[], params)) {
            Ok(p) => out.push(run(&p, &[], 1)[0]),
            Err(e) if out.is_empty() => return Err(e),
            Err(_) => out.push(f64::NAN),
        }
    }
    Ok(out)
}

impl Nearby for Terms {
    fn shell(&mut self, k: usize) -> Result<Option<Shell>, String> {
        let d = delta(k);
        let scale = self.list.iter().filter(|t| t.d >= 1e-3 && t.e.is_finite()).fold(0.0f64, |m, t| m.max(t.e.abs()));
        let mut ends: Option<(End, End)> = None;
        let (mut lost, mut kept) = (0, 0);
        for t in self.list.iter().filter(|t| t.d >= 0.5 * d && t.d < d && !t.e.is_nan()) {
            if t.noise > 1e-6 * scale.max(t.e.abs()).min(f64::MAX) {
                lost += 1;
                continue;
            }
            kept += 1;
            let end = End { e: t.e, noise: t.noise, at: vec![t.n, t.q] };
            match &mut ends {
                None => ends = Some((end.clone(), end)),
                Some((lo, hi)) => {
                    if t.e < lo.e {
                        *lo = end;
                    } else if t.e > hi.e {
                        *hi = end;
                    }
                }
            }
        }
        // 丸めに埋もれた項が多い段は使わない
        Ok(ends.filter(|_| kept >= 3 * lost).map(|(lo, hi)| Shell { k, lo, hi }))
    }
}
