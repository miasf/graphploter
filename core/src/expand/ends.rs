//! Σ・Π の端の読み（bg1）: $\sum_{k=a}^{b}$ は「$a\le k\le b$ の整数 $k$ の和」。端が整数の数でない書き方を、ここで 1 つの読みにそろえる。
//!
//! - 端が座標の式（$\sum_{k=1}^{x}$・$\sum_{k=x}^{2x}$）: 条件で書いた $\sum_{1\le k\le x}$ と同じ節（[`crate::pointwise::ranged`]）。
//!   端が整数でない所も含むので、グラフは階段になる。上の端が ∞ なら、下の端から先の級数を点ごとに
//! - 端が整数でない数（2.5・√10）: $\lceil a\rceil$ から $\lfloor b\rfloor$ まで
//! - 下の端が −∞: 添字の符号を変えて、上の端が ∞ の和に。両側の和は $\sum_{k\ge0}+\sum_{k<0}$ で、両方が値を持つときだけ
//!   （対称に足して 0 になる $\sum_{n=-\infty}^{\infty}n$ は発散）

use super::{add_note, definable, is_argument, Expander, LIMIT_INTEGRAL_SAMPLE};
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr};
use crate::pointwise::ranged;

/// 端を、この割合より近い整数とみなす（$0.1\cdot30$ の丸めの差）
const NEAR: f64 = 1e-9;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

/// 下の端 `v` 以上の最初の整数（`up`）・上の端 `v` 以下の最後の整数
pub(crate) fn whole_end(v: f64, up: bool) -> f64 {
    let near = v.round();
    if (v - near).abs() <= NEAR { near } else if up { v.ceil() } else { v.floor() }
}

/// 番号の符号を変えた $\sum_{k=-\infty}^{b}f(k)=\sum_{k=-b}^{\infty}f(-k)$ の節
fn reflected(op: &str, var: &str, hi: &Expr, body: &Expr) -> Expr {
    let turned = body.substitute(&|n: &str| (n == var).then(|| Expr::Neg(Box::new(Expr::Var(var.to_string())))));
    let from = match hi {
        Expr::Num(v) => num(0.0 - v),
        e => Expr::Neg(Box::new(e.clone())),
    };
    Expr::Binder { op: op.into(), var: var.into(), args: vec![from, num(f64::INFINITY)], body: Box::new(turned) }
}

/// 下の端が −∞ の Σ・Π を、上の端が ∞ のものの式（両側なら 2 つの和・積）に。下の端が −∞ でなければ None
pub(crate) fn from_minus_infinity(op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
    let [lo, hi] = args else { return None };
    if lo.infinity_sign() != Some(-1) || !matches!(op, "sum" | "prod") {
        return None;
    }
    match hi.infinity_sign() {
        None => Some(reflected(op, var, hi, body)),
        Some(1) => {
            let right = Expr::Binder { op: op.into(), var: var.into(), args: vec![num(0.0), num(f64::INFINITY)], body: Box::new(body.clone()) };
            let left = reflected(op, var, &num(-1.0), body);
            Some(Expr::Bin(if op == "sum" { BinOp::Add } else { BinOp::Mul }, Box::new(right), Box::new(left)))
        }
        Some(_) => None,
    }
}

/// 極限の文字 `var` が、中身の Σ・Π の端（端に引数を使う定義の引数も）に出てくる番号の文字か。座標 x などは実数のまま
pub(crate) fn counts(var: &str, body: &Expr) -> bool {
    if !definable(var) {
        return false;
    }
    let found = std::cell::Cell::new(false);
    let _ = body.rewrite(&|e| {
        let hit = match e {
            Expr::Binder { op, args, .. } => matches!(op.as_str(), "sum" | "prod") && args.iter().any(|a| a.uses_var(var)),
            Expr::Apply { args, .. } => args.iter().any(|a| a.uses_var(var)) && crate::discrete::letters::calls_sum(e),
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// 上極限・下極限の、番号と読む文字。$\limsup_{k\to\infty}\sin\frac{k\pi}3=\frac{\sqrt3}2$ の k は、実数でなく番号
pub(crate) fn numbered(var: &str) -> bool {
    matches!(var, "i" | "j" | "k" | "l" | "m" | "n" | "N" | "K" | "M")
}

/// 端が整数でないときの注の頭
const BETWEEN: &str = "端が整数でないので、";

/// 作ってから捨てるまでの間に付いた「端が整数でないので」の注を消す
pub(super) struct Quiet(bool);

impl Quiet {
    pub(super) fn start() -> Quiet {
        Quiet(super::noted(&|n| n.starts_with(BETWEEN)))
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        if !self.0 {
            super::forget_note(BETWEEN);
        }
    }
}

/// 端に座標の入る Σ・Π の注の終わり
const STAIRS: &str = "階段になります";

/// 端に座標の入る Σ・Π を使う展開した式が、座標が整数の所でだけ値を持つか（見本の点で見る。描く前の案内のため）。
/// 約数の和など、式の形から整数の点で描くと分かるもの（[`ranged::lattice`]）は除く
pub(crate) fn only_at_integers(e: &Expr, params: &crate::eval::Params) -> bool {
    let (ranged, lattice) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    let _ = e.rewrite(&|x| {
        if let Expr::Op { op, args } = x {
            if op == ranged::OP {
                ranged.set(true);
                lattice.set(lattice.get() || [2, 5].iter().any(|i| !matches!(&args[*i], Expr::Tuple(v) if v.is_empty())));
            }
        }
        None
    });
    const XYZ: [&str; 3] = ["x", "y", "z"];
    if !ranged.get() || lattice.get() {
        return false;
    }
    let Ok(prog) = crate::eval::Program::compile_with(e, &XYZ, params) else { return false };
    let any = |points: [[f64; 4]; 3]| {
        let mut out = [0.0; 4];
        prog.eval_batch_real(&[&points[0], &points[1], &points[2]], &mut out);
        out.iter().any(|v| v.is_finite())
    };
    let only = any([[2.0, 3.0, 5.0, 4.0], [1.0, 2.0, 2.0, 3.0], [1.0, 1.0, 2.0, 2.0]]) && !any([[2.3, 3.6, 5.2, 4.7], [1.4, 2.7, 2.2, 3.6], [1.3, 1.6, 2.4, 2.7]]);
    if only {
        super::NOTES.with(|n| n.borrow_mut().retain(|n| !n.ends_with(STAIRS)));
    }
    only
}

/// 番号の条件 $a\le v<n$・$v\le n$（下の端が無ければ 1 から。教科書の書き方）の、整数の端 [a, n − 1]。端が文字で、整数のときだけ使える形。
/// 数の端は、ここで整数にする
pub(crate) fn letter_ends(cond: &crate::parser::Formula, v: &str) -> Option<[Expr; 2]> {
    use crate::parser::{Formula, Rel};
    fn pairs<'a>(f: &'a Formula, out: &mut Vec<(&'a Expr, Rel, &'a Expr)>) -> bool {
        match f {
            Formula::Chain(c) => {
                out.extend(c.exprs.windows(2).zip(&c.rels).map(|(p, r)| (&p[0], *r, &p[1])));
                true
            }
            Formula::And(all) => all.iter().all(|g| pairs(g, out)),
            _ => false,
        }
    }
    let mut all = Vec::new();
    if !pairs(cond, &mut all) {
        return None;
    }
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    let (mut lo, mut hi) = (None, None);
    for (a, rel, b) in all {
        let (small, large, strict) = match rel {
            Rel::Le | Rel::Lt => (a, b, rel == Rel::Lt),
            Rel::Ge | Rel::Gt => (b, a, rel == Rel::Gt),
            Rel::Eq => return None,
        };
        let below = is_v(large);
        let end = if below { small } else if is_v(small) { large } else { return None };
        let slot = if below { &mut lo } else { &mut hi };
        if end.uses_var(v) || slot.is_some() {
            return None;
        }
        *slot = Some(match end {
            Expr::Num(x) if strict => num(if below { x.floor() + 1.0 } else { x.ceil() - 1.0 }),
            e if strict => Expr::Bin(if below { BinOp::Add } else { BinOp::Sub }, Box::new(e.clone()), Box::new(num(1.0))),
            e => e.clone(),
        });
    }
    Some([lo.unwrap_or(num(1.0)), hi?])
}

impl Expander<'_> {
    /// 仮引数のままでは展開できない定義（端に引数の入る Σ・Π）の $f^{(k)}(u)$: 引数を動く文字にして展開し、微分してから入れる
    pub(super) fn derivative_through(&mut self, name: &str, k: usize, arg: &Expr) -> Result<Option<super::Val>, String> {
        const OWN: &str = "#arg";
        let Some(super::Def::Function { args: params, body }) = self.defs.get(name).cloned() else { return Ok(None) };
        let [p] = params.as_slice() else { return Ok(None) };
        let depth = self.stack.len();
        self.enter(name)?;
        let f = self.scalar(&body.substitute(&|n: &str| (n == p).then(|| Expr::Var(OWN.into()))));
        self.stack.truncate(depth);
        let f = f?;
        let d = crate::diff::diff_n_marked(&f, OWN, k)?;
        let at = self.scalar(arg)?;
        if let Some(v) = self.derivative_at(&f, OWN, k, &d, &at)? {
            return Ok(Some(super::Val::S(v)));
        }
        Ok(Some(super::Val::S(d.substitute(&|n: &str| (n == OWN).then(|| at.clone())))))
    }

    /// 端の片方か両方が ∞・−∞ で、今までの道（整数から ∞ まで）でない Σ・Π。ほかは None
    pub(super) fn endless_ends(&mut self, sum: bool, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        let (sym, op) = if sum { ("Σ", "sum") } else { ("Π", "prod") };
        if let Some(turned) = from_minus_infinity(op, var, &[lo.clone(), hi.clone()], body) {
            let Expr::Bin(join, right, left) = &turned else { return self.scalar(&turned).map(Some) };
            // 文字の入った、全部の整数の上の有理式の和は、打ち切らずに留数の閉じた形で（$\sum\frac1{(x-k)^2}=\frac{\pi^2}{\sin^2\pi x}$）
            if sum && !self.free_names(body, var).is_empty() {
                if let Some((e, _)) = crate::discrete::whole_sums::closed(var, body, self.params).filter(|c| !c.1.symmetric) {
                    let mut names = Vec::new();
                    body.collect_vars(&mut names);
                    names.iter().filter(|n| self.params.contains_key(*n)).for_each(|n| super::note_param(n));
                    return self.scalar(&e).map(Some);
                }
            }
            if !matches!((&**right, &**left), (Expr::Binder { op: a, .. }, Expr::Binder { op: b, .. }) if a == op && b == op) {
                return self.scalar(&turned).map(Some);
            }
            let mut half = |e: &Expr, side: &str| {
                self.scalar(e).map_err(|e| {
                    if e.starts_with(sym) && e != LIMIT_INTEGRAL_SAMPLE {
                        format!("{var} {side} の側で、{e}。両側の{}は、{var} ≥ 0 の側と {var} < 0 の側の両方が収束するときだけ値があります", if sum { "和" } else { "積" })
                    } else {
                        e
                    }
                })
            };
            let (a, b) = (half(right, "≥ 0")?, half(left, "< 0")?);
            return Ok(Some(match (&a, &b) {
                (Expr::Num(a), Expr::Num(b)) => num(if sum { a + b } else { a * b }),
                _ => self.scalar(&Expr::Bin(*join, Box::new(a), Box::new(b)))?,
            }));
        }
        if hi.infinity_sign() != Some(1) || lo.infinity_sign().is_some() || !self.moving_ends(&[lo]) {
            return Ok(None);
        }
        let index = Expr::Var(var.to_string());
        let lits = vec![Lit { l: lo.clone(), op: Op::Le, r: index }];
        let Some(shape) = ranged::read(sum, lits, var, &|_| false) else { return Ok(None) };
        self.ranged_node(&shape, var, body).map(Some)
    }

    /// 端に、点ごとに変わる文字（座標・媒介変数・外側の動く添字）があり、ほかの決めていない文字が無いか。
    /// 極限の変数（`#limit`）は、標本ごとに数を入れて足す今までの道（項の数に上限が無い）で
    fn moving_ends(&self, ends: &[&Expr]) -> bool {
        let free: Vec<String> = ends.iter().flat_map(|e| self.free_names(e, "")).collect();
        // 内部の名前は、動く実数と分かっているものだけ（乱数の標本の番号などは、端に使えない）
        let own = |n: &str| ["#near", "#arg", "#int"].iter().any(|w| n.starts_with(w));
        !free.is_empty() && free.iter().all(|n| self.moving.contains(n) || if n.starts_with('#') { own(n) } else { !definable(n) })
    }

    /// 座標が端に入る `Σ_{var=lo}^{hi}`（文書 36 の RG3・bg1）。端は展開した式。端が数だけなら None
    pub(super) fn ranged_ends(&mut self, sum: bool, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<Option<Expr>, String> {
        let whole = ranged::whole_valued(lo) && ranged::whole_valued(hi);
        let free: Vec<String> = [lo, hi].iter().flat_map(|e| self.free_names(e, "")).collect();
        let known = whole && !free.is_empty() && !free.iter().any(|n| is_argument(n));
        if !known && !self.moving_ends(&[lo, hi]) {
            return Ok(None);
        }
        let index = || Expr::Var(var.to_string());
        let lits = vec![Lit { l: lo.clone(), op: Op::Le, r: index() }, Lit { l: index(), op: Op::Le, r: hi.clone() }];
        let Some(shape) = ranged::read(sum, lits, var, &|_| false) else { return Ok(None) };
        let out = self.ranged_node(&shape, var, body)?;
        // 外側の添字が端なら、端はいつも整数
        if !whole && free.iter().any(|n| !n.starts_with('#') && !self.moving.contains(n)) {
            add_note(&format!("{} は、範囲に入る整数 {} のすべてで計算。端が整数でない所も含むので、{STAIRS}", if sum { "Σ" } else { "Π" }, var.trim_end_matches('′')));
        }
        Ok(Some(out))
    }

    /// 範囲の形 `shape` の節。項は、添字が点ごとに動くものとして展開する（中の Σ の端に使える）。点の和は成分ごと
    pub(super) fn ranged_node(&mut self, shape: &ranged::Shape, var: &str, body: &Expr) -> Result<Expr, String> {
        self.moving.push(var.to_string());
        let term = self.scalar(body);
        self.moving.pop();
        let term = term?;
        if let (true, Expr::Tuple(items)) = (shape.sum, &term) {
            return items.iter().map(|t| self.ranged_term(shape, var, t)).collect::<Result<_, _>>().map(Expr::Tuple);
        }
        self.ranged_term(shape, var, &term)
    }

    fn ranged_term(&mut self, shape: &ranged::Shape, var: &str, term: &Expr) -> Result<Expr, String> {
        let sym = if shape.sum { "Σ" } else { "Π" };
        if matches!(term, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) {
            return Err(format!("範囲に座標や文字の入る {sym} は、項が 1 つの数のときだけ計算できます"));
        }
        if !shape.endless() {
            return Ok(ranged::node(shape, var, term, None));
        }
        // 遠くの項だけで決まる発散は、どの点でも同じなので、行の誤りにする
        if self.free_names(term, var).is_empty() && shape.rest.is_empty() {
            const FAR: i64 = 1024;
            let far = if shape.sum { self.infinite_sum(var, FAR, term) } else { self.infinite_prod(var, (&num(FAR as f64), FAR), term) };
            if let Err(e) = far {
                if !e.contains("実数の値になりません") {
                    return Err(e);
                }
            }
        }
        super::mark_numeric();
        let log = (!shape.sum).then(|| crate::product::node(0, term.clone(), &self.product_log_expr(term, var)));
        Ok(ranged::node(shape, var, term, log))
    }

    /// 数の端: 下の端以上の最初の整数・上の端以下の最後の整数。整数でなければ、そう読んだことを注に
    pub(super) fn whole_ends(&mut self, var: &str, lo: &Expr, hi: Option<&Expr>, what: &str) -> Result<(i64, i64), String> {
        let a = self.number(lo, what)?;
        let b = hi.map(|h| self.number(h, what)).transpose()?;
        let (from, to) = (whole_end(a, true), b.map_or(f64::INFINITY, |b| whole_end(b, false)));
        let text = crate::equation::format_number;
        let var = var.trim_end_matches('′');
        // スライダーの端では書かない（動かす間に注が出たり消えたりすると、下の行の位置がずれる）
        let mut names = Vec::new();
        [Some(lo), hi].into_iter().flatten().for_each(|e| e.collect_vars(&mut names));
        if names.is_empty() && self.limit_sample_depth == 0 && !self.probing_limit && ((a - from).abs() > NEAR || b.is_some_and(|b| (b - to).abs() > NEAR)) {
            let range = b.map_or_else(|| format!("{} ≤ {var}", text(a)), |b| format!("{} ≤ {var} ≤ {}", text(a), text(b)));
            add_note(&format!("{BETWEEN}{range} の整数 {var} で計算"));
        }
        Ok((from as i64, to as i64))
    }
}
