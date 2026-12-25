//! 確率積分の標準形・等式・平均（文書 41 の CG5）
//!
//! # 標準形
//!
//! $F_w=f$ となる $F(w,t)$ があれば、伊藤の公式から $\int_a^bf\,dW=F(W_b,b)-F(W_a,a)-\int_a^b(F_t+\frac12f_w)\,dt$、
//! ストラトノビッチなら $\int_a^bf\circ dW=F(W_b,b)-F(W_a,a)-\int_a^bF_t\,dt$。これで式は、端の値 $W_{\tau_k}$ と、道の時間の積分
//! $J=\int g(W_t,t)\,dt$（$g$ が $w$ を含むものだけ。時間だけなら計算する）の式になる。
//!
//! **違う標準形は、違う量**: $W_{\tau_1},\dots,W_{\tau_n}$ と、互いに 1 次独立な $g$ の $J$ は、同時の分布が密度を持つ（$W_{\tau}$ を決めても、
//! 間の道の動き方で $J$ が変わる）。だから、残った式が恒等的に 0 でなければ、確率 1 では等しくない。真も偽も、道の数値は使わずに言える
//!
//! # 平均
//!
//! $E[J_1\cdots J_q\,h(W_s)]$ は、$h$ を先に $E[h(W_s)\mid W_r]$ にならし、$\frac{d}{dr}$ をとると $J$ が 1 つ減る。0 個まで下ろせば正規分布の平均だけになる。
//! 原始関数の無い中身は、等長性 $E[\int f\,dW\int g\,dW]=\int E[fg]\,dt$ で（[`isometry`]）

use std::cell::RefCell;
use std::rc::Rc;

use super::super::random;
use super::super::sde::{meaning_of, state_letter, Integral, Kind, Meaning};
use super::sums::{rat, Fail, Got, Reading, Sum, OPAQUE};
use crate::diff::{add, diff, mul};
use crate::eval::Params;
use crate::expand::{current_defs, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 積分の中の時刻と、道の値
pub(super) const TAU: &str = "·t";
pub(super) const OMEGA: &str = "·w";
/// 中身に書いた、積分の外の文字 t（[`super::ito`] が付け替える）
pub(super) const OUTER: &str = "sdeouter";

/// 1 つの式の集まりの、端の時刻と、道の時間の積分
pub(super) struct Model<'a> {
    pub params: &'a Params,
    now: bool,
    /// 端の時刻（小さい順。0 番は時刻 0）
    pub times: Vec<Sum>,
    /// ブラウン運動の名前（1 つだけ）
    pub noise: String,
    /// $J$: 何番目の間か（`times[k]`〜`times[k + 1]`）と、中身 $g$
    pub atoms: RefCell<Vec<(usize, Sum)>>,
    pub opaque: RefCell<Vec<Expr>>,
}

fn end_letter(k: usize) -> String {
    format!("w@{k}")
}

fn atom_letter(k: usize) -> String {
    format!("J@{k}")
}

/// 時刻の文字は 0 以上とみる
fn time_like(name: &str) -> bool {
    name == TAU || name == "t" || name.starts_with("·r") || name.starts_with('T')
}

/// 式の中の、道の表の値の節
pub(super) fn nodes(e: &Expr) -> Vec<Expr> {
    let mut out: Vec<Expr> = Vec::new();
    random::walk(e, &mut |n| {
        let found = meaning_of(n).is_some();
        if found && !out.contains(n) {
            out.push(n.clone());
        }
        found
    });
    out
}

/// 道の表のほかの乱数が無いか
pub(super) fn only_paths(e: &Expr) -> bool {
    let mut bare = false;
    random::walk(e, &mut |n| {
        if meaning_of(n).is_some() {
            return true;
        }
        bare |= matches!(n, Expr::Call(Func::RandAt, _)) || matches!(n, Expr::Var(v) if random::is_sample(v));
        bare
    });
    !bare
}

impl<'a> Model<'a> {
    fn reading<T>(&self, node: &dyn Fn(&Expr) -> Option<Got<Sum>>, f: impl FnOnce(&Reading) -> T) -> T {
        f(&Reading { params: self.params, now: self.now, nonnegative: &time_like, node, opaque: &self.opaque })
    }

    /// 式 `exprs` を標準形に。`now` なら、スライダーは今の値の有理数にする
    pub fn read(exprs: &[&Expr], params: &'a Params, now: bool) -> Got<(Model<'a>, Vec<Sum>)> {
        let mut m = Model { params, now, times: vec![Sum::zero()], noise: String::new(), atoms: RefCell::default(), opaque: RefCell::default() };
        if !exprs.iter().all(|e| only_paths(e)) {
            return Err(Fail::Shape);
        }
        for n in exprs.iter().flat_map(|e| nodes(e)) {
            let Some((what, at, _)) = meaning_of(&n) else { continue };
            m.end(at)?;
            match what {
                Meaning::Wiener(w) => m.named(&w)?,
                Meaning::Process => return Err(Fail::Shape),
                Meaning::Integral(i) => {
                    m.end(&i.from)?;
                    m.noises(&i)?;
                }
            }
        }
        let mut times = std::mem::take(&mut m.times);
        // 差し込みで並べる（比べられなければ、この形では書けない）
        for k in 1..times.len() {
            let mut j = k;
            while j > 0 && !m.before(&times[j - 1], &times[j])? {
                times.swap(j - 1, j);
                j -= 1;
            }
        }
        if !times[0].is_zero() {
            return Err(Fail::Shape);
        }
        m.times = times;
        let out = exprs.iter().map(|e| m.whole(e)).collect::<Got<Vec<_>>>()?;
        Ok((m, out))
    }

    fn named(&mut self, w: &str) -> Got<()> {
        if self.noise.is_empty() {
            self.noise = w.into();
        }
        if self.noise == w { Ok(()) } else { Err(Fail::Shape) }
    }

    fn noises(&mut self, i: &Integral) -> Got<()> {
        if i.kind != Kind::Time {
            self.named(&i.by)?;
        }
        let mut vars = Vec::new();
        i.body.collect_vars(&mut vars);
        for v in vars.iter().filter_map(|v| v.strip_prefix("sdestate_")).filter(|v| i.inner.iter().all(|x| x.0 != *v)) {
            self.named(v)?;
        }
        i.inner.iter().try_for_each(|x| self.noises(&x.1))
    }

    fn end(&mut self, e: &Expr) -> Got<()> {
        let s = self.reading(&|_| None, |r| r.read(e))?;
        if !self.times.contains(&s) {
            self.times.push(s);
        }
        Ok(())
    }

    /// 時刻 `a` が `b` より前か。スライダーは今の値で、決めていない文字は正の数として比べる
    fn before(&self, a: &Sum, b: &Sum) -> Got<bool> {
        if let (Some(p), Some(q)) = (self.value(a), self.value(b)) {
            // 今の値が同じでも、式が違えば（T = 1 と 1）、文字のままでは順番が決まらない
            return if p == q { Err(Fail::Shape) } else { Ok(p < q) };
        }
        let d = b.minus(a);
        if d.plainly_positive() {
            Ok(true)
        } else if d.scaled(rat(-1, 1)).plainly_positive() {
            Ok(false)
        } else {
            Err(Fail::Shape)
        }
    }

    /// 文字の値（スライダー・決まった数）を入れた値。実数でなければ `None`
    pub fn value(&self, s: &Sum) -> Option<f64> {
        let known = self.opaque.borrow();
        let at = |n: &str| match n.strip_prefix(OPAQUE).and_then(|k| k.parse::<usize>().ok()) {
            Some(k) => random::constant(known.get(k)?, self.params),
            None => self.params.get(n).filter(|c| c.im == 0.0).map(|c| c.re),
        };
        let v = s.at(&at)?;
        (v.im.abs() <= 1e-9 * v.re.abs().max(1.0) && v.re.is_finite()).then_some(v.re)
    }

    fn index(&self, e: &Expr) -> Got<usize> {
        let s = self.reading(&|_| None, |r| r.read(e))?;
        self.times.iter().position(|t| *t == s).ok_or(Fail::Shape)
    }

    fn whole(&self, e: &Expr) -> Got<Sum> {
        let node = |n: &Expr| -> Option<Got<Sum>> {
            let (what, at, _) = meaning_of(n)?;
            Some(self.index(at).and_then(|k| match what {
                Meaning::Wiener(_) => Ok(if k == 0 { Sum::zero() } else { Sum::letter(&end_letter(k)) }),
                Meaning::Process => Err(Fail::Shape),
                Meaning::Integral(i) => self.index(&i.from).and_then(|a| self.integral(&i, a, k)),
            }))
        };
        self.reading(&node, |r| r.read(e))
    }

    /// 積分の中身を、[`TAU`] と [`OMEGA`] の和に
    pub fn body(&self, i: &Integral, e: &Expr) -> Got<Sum> {
        let own = state_letter(&self.noise);
        let node = |n: &Expr| -> Option<Got<Sum>> {
            let Expr::Var(v) = n else { return None };
            match v.as_str() {
                "t" => Some(Ok(Sum::letter(TAU))),
                OUTER => Some(Ok(match self.params.get("t").filter(|_| self.now) {
                    Some(c) => match crate::exact::num::rat_of_literal(c.re) {
                        Some(q) => Sum::number(q),
                        None => return Some(Err(Fail::Shape)),
                    },
                    None => Sum::letter("t"),
                })),
                v if v == own => Some(Ok(Sum::letter(OMEGA))),
                v => {
                    let name = v.strip_prefix("sdestate_")?;
                    Some(i.inner.iter().find(|x| x.0 == name).ok_or(Fail::Shape).and_then(|x| self.running(&x.1)))
                }
            }
        };
        let s = self.reading(&node, |r| r.read(e))?;
        if s.whole_powers(OMEGA) { Ok(s) } else { Err(Fail::Shape) }
    }

    /// 内側の積分 $\int_0^{t}f\,dW$ を、$W_t$ と $t$ の式に（時間の積分が残れば書けない）
    fn running(&self, i: &Integral) -> Got<Sum> {
        if !self.reading(&|_| None, |r| r.read(&i.from))?.is_zero() {
            return Err(Fail::Shape);
        }
        let (f, g) = self.parts(i)?;
        if g.uses(OMEGA) {
            return Err(Fail::Shape);
        }
        let start = f.put_in(OMEGA, &Sum::zero())?.put_in(TAU, &Sum::zero())?;
        let dummy = "·r";
        let t = Sum::letter(TAU);
        Ok(f.minus(&start).plus(&g.put_in(TAU, &Sum::letter(dummy))?.integral(dummy, &Sum::zero(), &t)?))
    }

    /// 積分を $F(W_b,b)-F(W_a,a)+\int_a^bg\,dt$ にする $F$ と $g$
    fn parts(&self, i: &Integral) -> Got<(Sum, Sum)> {
        let f = self.body(i, &i.body)?;
        if i.kind == Kind::Time {
            return Ok((Sum::zero(), f));
        }
        let up = f.primitive(OMEGA)?;
        let mut g = up.slope(TAU).scaled(rat(-1, 1));
        if i.kind == Kind::Ito {
            g = g.minus(&f.slope(OMEGA).scaled(rat(1, 2)));
        }
        Ok((up, g))
    }

    /// $\int_a^bE[f^2]\,dt$ が有限か（有限でなければ `Endless`）
    fn square_integrable(&self, f: &Sum, a: usize, b: usize) -> Got<()> {
        if f.whole_powers(TAU) {
            return Ok(());
        }
        f.power(2).gauss(OMEGA, &Sum::zero(), &Sum::letter(TAU))?.integral(TAU, &self.times[a], &self.times[b]).map(|_| ())
    }

    fn integral(&self, i: &Integral, a: usize, b: usize) -> Got<Sum> {
        if a > b {
            return Err(Fail::Shape);
        }
        if a == b {
            return Ok(Sum::zero());
        }
        if i.kind != Kind::Time {
            self.square_integrable(&self.body(i, &i.body)?, a, b)?;
        }
        let (up, g) = self.parts(i)?;
        let end = |k: usize| -> Got<Sum> {
            // 時刻 0 では W = 0 を先に入れる（$W_tt^{-1/4}\to0$。2 乗可積分なら、そうなる）
            let w = if k == 0 { Sum::zero() } else { Sum::letter(&end_letter(k)) };
            up.put_in(OMEGA, &w)?.put_in(TAU, &self.times[k])
        };
        let mut out = end(b)?.minus(&end(a)?);
        for term in g.terms() {
            if !term.uses(OMEGA) {
                out = out.plus(&term.integral(TAU, &self.times[a], &self.times[b])?);
                continue;
            }
            let (factor, own) = term.split_factor(&[TAU, OMEGA]).ok_or(Fail::Shape)?;
            for k in a..b {
                let mut atoms = self.atoms.borrow_mut();
                let at = atoms.iter().position(|x| x.0 == k && x.1 == own).unwrap_or_else(|| {
                    atoms.push((k, own.clone()));
                    atoms.len() - 1
                });
                out = out.plus(&factor.times(&Sum::letter(&atom_letter(at))));
            }
        }
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // 平均
    // -----------------------------------------------------------------------

    /// 標準形の和の平均
    pub fn mean(&self, s: &Sum) -> Got<Sum> {
        let last = self.times.len() - 1;
        let ends: Vec<String> = (1..=last).map(end_letter).collect();
        let count = self.atoms.borrow().len();
        let atoms: Vec<String> = (0..count).map(atom_letter).collect();
        let mut out = Sum::zero();
        for term in s.terms() {
            let own: Vec<&str> = ends.iter().chain(&atoms).map(String::as_str).collect();
            let (factor, mut rest) = term.split_factor(&own).ok_or(Fail::Shape)?;
            // 端ごとの関数 φ_k(W_{τ_k}) の積と、J の重なり
            let mut ends_of = Vec::new();
            for w in &ends {
                let (left, mine) = rest.split_factor(&[w]).ok_or(Fail::Shape)?;
                ends_of.push(mine.put_in(w, &Sum::letter(OMEGA))?);
                rest = left;
            }
            let mut held = Vec::new();
            for (k, j) in atoms.iter().enumerate() {
                if rest.in_exponent(j) {
                    return Err(Fail::Shape);
                }
                let n = i64::try_from(rest.degree(j).ceil()).unwrap_or(99);
                if !rest.whole_powers(j) || n > 12 {
                    return Err(Fail::Shape);
                }
                held.extend(std::iter::repeat_n(k, n as usize));
                rest = rest.put_in(j, &Sum::int(1))?;
            }
            let start = ends_of.last().cloned().unwrap_or(Sum::int(1));
            let m = if last == 0 { rest.clone() } else { self.at_end(last, &self.times[last], &held, &start, &ends_of, 0)?.times(&rest) };
            out = out.plus(&factor.times(&m));
        }
        // 端どうしが指数関数の中で混ざった形は、分けられない
        if out.letters().iter().any(|n| n.contains('@') || n.starts_with('·')) { Err(Fail::Shape) } else { Ok(out) }
    }

    /// $E[\prod J(s)\,h(W_s)]$（$s$ は k 番目の間の中の時刻。`ends` は端ごとの関数で、k 番より前の分を途中で掛ける）
    fn at_end(&self, k: usize, s: &Sum, held: &[usize], h: &Sum, ends: &[Sum], depth: usize) -> Got<Sum> {
        if k == 0 {
            return if held.is_empty() { h.put_in(OMEGA, &Sum::zero()) } else { Ok(Sum::zero()) };
        }
        if depth > 24 || h.len() > 400 {
            return Err(Fail::Shape);
        }
        let w = Sum::letter(OMEGA);
        // E[h(W_s) ∣ W_r = w]
        let smooth = |r: &Sum| h.gauss(OMEGA, &w, &s.minus(r));
        let piece = |j: usize| self.atoms.borrow()[j].0 + 1;
        let start = &self.times[k - 1];
        let mut out = Sum::zero();
        if held.iter().all(|j| piece(*j) != k) {
            let mut first = smooth(start)?;
            if k > 1 {
                first = first.times(&ends[k - 2]);
            }
            out = self.at_end(k - 1, start, held, &first, ends, depth + 1)?;
        }
        let name = format!("·r{depth}");
        let r = Sum::letter(&name);
        for (n, j) in held.iter().enumerate().filter(|(_, j)| piece(**j) == k) {
            let mut rest = held.to_vec();
            rest.remove(n);
            let g = self.atoms.borrow()[*j].1.put_in(TAU, &r)?;
            let inside = self.at_end(k, &r, &rest, &g.times(&smooth(&r)?), ends, depth + 1)?;
            out = out.plus(&inside.integral(&name, start, s)?);
        }
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // 書き出し
    // -----------------------------------------------------------------------

    /// 標準形を、画面の字の名前の式に（$W_T$・$\int_0^TW_t\,dt$ は 1 つの文字）
    pub fn text(&self, s: &Sum) -> Option<String> {
        let time = |k: usize| self.plain(&self.times[k].expr(&|n| self.letter(n)));
        let w = crate::expand::screen_name(&self.noise);
        let mut names: Vec<(String, String)> = Vec::new();
        for n in s.letters() {
            if let Some(k) = n.strip_prefix("w@").and_then(|k| k.parse::<usize>().ok()) {
                names.push((n, format!("{w}_{}", wrapped(&time(k)?))));
            } else if let Some(k) = n.strip_prefix("J@").and_then(|k| k.parse::<usize>().ok()) {
                let (piece, g) = self.atoms.borrow()[k].clone();
                let g = self.plain(&g.expr(&|n| match n {
                    TAU => Expr::Var("t".into()),
                    OMEGA => Expr::Var(held(0)),
                    _ => self.letter(n),
                }))?;
                let g = g.replace(&held(0), &format!("{w}_t"));
                names.push((n, format!("(∫[{}→{}] {g} dt)", time(piece)?, time(piece + 1)?)));
            }
        }
        // 文字は仮の名前で簡約してから、画面の字に替える
        let e = s.expr(&|n| names.iter().position(|x| x.0 == n).map_or_else(|| self.letter(n), |k| Expr::Var(held(k))));
        let mut out = self.plain(&e)?;
        for (k, (_, shown)) in names.iter().enumerate() {
            out = out.replace(&held(k), shown);
        }
        Some(out)
    }

    fn letter(&self, n: &str) -> Expr {
        match n.strip_prefix(OPAQUE).and_then(|k| k.parse::<usize>().ok()) {
            Some(k) => self.opaque.borrow()[k].clone(),
            None => Expr::Var(n.into()),
        }
    }

    /// 平均の値の式（端の値の文字は残らない）
    pub fn expr(&self, s: &Sum) -> Expr {
        s.expr(&|n| self.letter(n))
    }

    fn plain(&self, e: &Expr) -> Option<String> {
        plain(e, self.params)
    }
}

fn wrapped(t: &str) -> String {
    if t.chars().all(|c| c.is_alphanumeric() || c == '.') { t.into() } else { format!("{{{t}}}") }
}

/// 式を簡約して、画面の字に
pub(super) fn plain(e: &Expr, params: &Params) -> Option<String> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let (t, a) = crate::exact::vanish::expr_with(e, params, &vars).ok()?;
    Some(term_text(&crate::exact::vanish::simple(&t, &a)))
}

/// 簡約した式の、画面の字
pub(super) fn term_text(t: &crate::exact::term::Term) -> String {
    use crate::exact::latex::{to_latex, Style};
    super::super::forms::words(&to_latex(t, &Style { decimal: false, input: false }))
}

/// `k` 番目の、後で画面の字（W_T など）に替える仮の文字（1 文字なので、簡約した式の中でそのまま出る）
pub(super) fn held(k: usize) -> String {
    char::from_u32(0xE000 + k as u32).map_or_else(String::new, String::from)
}

// ---------------------------------------------------------------------------
// 等式
// ---------------------------------------------------------------------------

/// 等式の答え
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Verdict {
    /// いつも等しい（`true` なら、スライダーの今の値で）
    Same(bool),
    /// 違う（左 − 右の標準形の文。書けなければ空）
    Different(String),
    /// 2 乗が積分できないなど、積分が決まらない
    Endless,
    Unknown,
}

/// 展開した両辺（道の表の値の節のある式）が等しいか
pub(super) fn judge(left: &Expr, right: &Expr, params: &Params) -> Verdict {
    let mut last = Verdict::Unknown;
    for now in [false, true] {
        match Model::read(&[left, right], params, now) {
            Ok((m, v)) => {
                let d = v[0].minus(&v[1]);
                if d.is_zero() {
                    return Verdict::Same(now);
                }
                last = if m.clearly_nonzero(&d) { Verdict::Different(m.text(&d).unwrap_or_default()) } else { Verdict::Unknown };
            }
            Err(Fail::Endless) => return Verdict::Endless,
            Err(Fail::Shape) => {}
        }
    }
    if last != Verdict::Unknown {
        return last;
    }
    match by_slopes(left, right, params) {
        // 方程式の過程・2 つ以上のブラウン運動（文書 41 の CG9）
        Verdict::Unknown => super::paths::judge(left, right, params),
        v => v,
    }
}

impl Model<'_> {
    /// 残った式が、文字のどこかの値で 0 でないか（独立と限らない定数 $\ln2$・$\pi$ が打ち消していないか）
    fn clearly_nonzero(&self, d: &Sum) -> bool {
        let known = self.opaque.borrow();
        (0..4).any(|round| {
            let at = |n: &str| -> Option<f64> {
                if let Some(k) = n.strip_prefix(OPAQUE).and_then(|k| k.parse::<usize>().ok()) {
                    return random::constant(known.get(k)?, self.params);
                }
                if let Some(c) = self.params.get(n) {
                    return (c.im == 0.0).then_some(c.re);
                }
                // 名前と回で決まる、0.3〜1.7 の数
                Some(0.3 + 1.4 * fieldnum::rng::unit(round, fieldnum::rng::name_id(n), 0, 0, 0))
            };
            d.at(&at).is_some_and(|v| v.is_finite() && v.norm() > 1e-7)
        })
    }
}

/// 原始関数の書けない中身の等式: 端の時刻が 1 つの文字 $T$ のとき、$\Phi(W_T,T)-\Phi(0,0)$ を伊藤の公式で開いて、$dW$ と $dt$ の係数を比べる。
/// 分解 $c+\int A\,dW+\int B\,dt$ は 1 通りなので、どの $T$ でも等しいのは $c=0$・$A=0$・$B=0$ のときだけ
fn by_slopes(left: &Expr, right: &Expr, params: &Params) -> Verdict {
    use crate::exact::vanish::{decide, expr_with, Zero};
    let d = crate::diff::sub(left.clone(), right.clone());
    if !only_paths(&d) {
        return Verdict::Unknown;
    }
    let found = nodes(&d);
    let (mut noise, mut time) = (String::new(), None::<String>);
    let mut parts: Vec<Rc<Integral>> = Vec::new();
    let mut slots: Vec<(Expr, Expr)> = Vec::new();
    for n in &found {
        let Some((what, Expr::Var(at), _)) = meaning_of(n) else { return Verdict::Unknown };
        if time.get_or_insert_with(|| at.clone()) != at {
            return Verdict::Unknown;
        }
        match what {
            Meaning::Wiener(w) => {
                if !noise.is_empty() && noise != w {
                    return Verdict::Unknown;
                }
                noise.clone_from(&w);
                slots.push((n.clone(), Expr::Var(state_letter(&w))));
            }
            Meaning::Integral(i) if i.from == Expr::Num(0.0) && i.inner.is_empty() => {
                if i.kind != Kind::Time {
                    if !noise.is_empty() && noise != i.by {
                        return Verdict::Unknown;
                    }
                    noise.clone_from(&i.by);
                }
                slots.push((n.clone(), Expr::Var(format!("sdepart{}", parts.len()))));
                parts.push(i);
            }
            _ => return Verdict::Unknown,
        }
    }
    let (Some(time), false) = (time, parts.is_empty()) else { return Verdict::Unknown };
    let w = state_letter(&noise);
    let hole = |k: usize| format!("sdepart{k}");
    let whole = d.rewrite(&|e| slots.iter().find(|s| s.0 == *e).map(|s| s.1.clone()));
    let mut coefs = Vec::new();
    for (k, i) in parts.iter().enumerate() {
        let Ok(c) = diff(&whole, &hole(k)) else { return Verdict::Unknown };
        // 積分の 1 次式で、係数は数・スライダーだけ。中身に T があってはいけない
        if !random::free_vars(&c, params).is_empty() || c.uses_var(&time) || i.body.uses_var(&time) && time != "t" || i.body.uses_var(OUTER) {
            return Verdict::Unknown;
        }
        let mut vars = Vec::new();
        i.body.collect_vars(&mut vars);
        if vars.iter().any(|v| v.starts_with("sdestate_") && *v != w) {
            return Verdict::Unknown;
        }
        coefs.push(c);
    }
    let none = |e: &Expr| e.substitute(&|v| v.starts_with("sdepart").then_some(Expr::Num(0.0)));
    let phi = none(&whole).substitute(&|v| (v == time).then(|| Expr::Var("t".into())));
    let slope = |e: &Expr, v: &str| diff(e, v).ok();
    let half = |e: Expr| mul(Expr::Num(0.5), e);
    let made = || -> Option<[Expr; 3]> {
        let one = slope(&phi, &w)?;
        let mut drift = add(slope(&phi, "t")?, half(slope(&one, &w)?));
        let mut spread = one;
        for (c, i) in coefs.iter().zip(&parts) {
            let f = mul(c.clone(), i.body.clone());
            match i.kind {
                Kind::Time => drift = add(drift, f),
                Kind::Ito => spread = add(spread, f),
                Kind::Strat => {
                    drift = add(drift, half(slope(&f, &w)?));
                    spread = add(spread, f);
                }
            }
        }
        let start = phi.substitute(&|v| (v == w || v == "t").then_some(Expr::Num(0.0)));
        Some([start, spread, drift])
    };
    let Some(all) = made() else { return Verdict::Unknown };
    let mut now = false;
    for e in &all {
        let Ok((t, a)) = expr_with(e, params, &[w.clone(), "t".into()]) else { return Verdict::Unknown };
        match decide(&t, &a, &[], params) {
            Zero::Always(by) => now |= by,
            // スライダーの T は 1 つの値だけなので、係数が違っても、その T では等しいことがある
            Zero::Never(..) if !params.contains_key(&time) => return Verdict::Different(String::new()),
            _ => return Verdict::Unknown,
        }
    }
    Verdict::Same(now)
}

// ---------------------------------------------------------------------------
// 平均・分散
// ---------------------------------------------------------------------------

/// 求めた平均・分散
pub(super) struct Found {
    pub value: f64,
    /// 式（書けなければ、数値の積分で求めた）
    pub form: Option<Expr>,
}

/// 平均の道の答え
pub(super) enum Reached {
    Found(Found),
    /// 有限でない・2 乗が積分できない
    Endless,
    /// 2 乗が積分できるかを示せない
    Unsure,
    /// 道の値だけの式でない・この方法では求められない
    No,
}

/// 展開した式の積 `factors` の平均（`centred` なら共分散 $E[ab]-E[a]E[b]$）を、記号のまま（`now` でなければスライダーも文字のまま）
pub(super) fn symbolic(factors: &[&Expr], centred: bool, params: &Params, now: bool) -> Got<(f64, Expr)> {
    let (m, v) = Model::read(factors, params, now)?;
    let product = v.iter().fold(Sum::int(1), |p, s| p.times(s));
    let mut out = m.mean(&product)?;
    if centred {
        out = out.minus(&v.iter().try_fold(Sum::int(1), |p, s| Ok(p.times(&m.mean(s)?)))?);
    }
    Ok((m.value(&out).unwrap_or(f64::NAN), m.expr(&out)))
}

/// 平均・分散（`spread`）
pub(super) fn moment(e: &Expr, spread: bool, params: &Params) -> Reached {
    if spread { covariance(e, e, params) } else { reached(&[e], false, params) }
}

pub(super) fn covariance(a: &Expr, b: &Expr, params: &Params) -> Reached {
    reached(&[a, b], true, params)
}

fn reached(factors: &[&Expr], centred: bool, params: &Params) -> Reached {
    if factors.iter().all(|e| nodes(e).is_empty()) || !factors.iter().all(|e| only_paths(e)) {
        return Reached::No;
    }
    match symbolic(factors, centred, params, true) {
        Ok((v, e)) if v.is_finite() => return Reached::Found(Found { value: v, form: Some(e) }),
        Err(Fail::Endless) => return Reached::Endless,
        _ => {}
    }
    isometry(factors, centred, params)
}

/// 積分の 2 次までの式の平均: $E\int f\,dW=0$ と $E[\int f\,dW\int g\,dW]=\int E[fg]\,dt$
fn isometry(factors: &[&Expr], centred: bool, params: &Params) -> Reached {
    // 道の値 W_τ は ∫_0^τ 1 dW
    let mut atoms: Vec<(Expr, Rc<Integral>, Expr)> = Vec::new();
    let mut flats: Vec<(Expr, Flat)> = Vec::new();
    for n in factors.iter().flat_map(|e| nodes(e)) {
        if atoms.iter().any(|a| a.0 == n) {
            continue;
        }
        let Some((what, at, name)) = meaning_of(&n) else { return Reached::No };
        if flats.iter().any(|f| f.0 == n) {
            continue;
        }
        let of = match what {
            Meaning::Wiener(w) => Rc::new(Integral { kind: Kind::Ito, by: w, body: Expr::Num(1.0), from: Expr::Num(0.0), inner: Vec::new() }),
            Meaning::Integral(i) if i.kind == Kind::Ito && i.inner.is_empty() && super::super::sde::is_noise(&i.by) && noises_of(&i.body).iter().all(|w| super::super::sde::is_noise(w)) => i,
            // 係数が定数の過程 B = ρW + √(1 − ρ²)Z は、ブラウン運動の値の和
            Meaning::Process => {
                let Some(parts) = flat_process(&name, at, params) else { return Reached::No };
                for a in &parts.1 {
                    if !atoms.iter().any(|b| b.0 == a.0) {
                        atoms.push(a.clone());
                    }
                }
                flats.push((n, parts));
                continue;
            }
            _ => return Reached::No,
        };
        let at = at.clone();
        atoms.push((n, of, at));
    }
    // 中身の 2 乗が積分できると示せるものだけ
    for (_, i, at) in &atoms {
        let (Some(a), Some(b)) = (random::constant(&i.from, params), random::constant(at, params)) else { return Reached::No };
        if b < a {
            return Reached::No;
        }
        match square_mean_finite(&i.body, b, params) {
            Some(true) => {}
            Some(false) => return Reached::Endless,
            None => return Reached::Unsure,
        }
    }
    let hole = |k: usize| format!("sdepart{k}");
    let opaque = RefCell::default();
    let node = |n: &Expr| {
        if let Some((_, (start, parts))) = flats.iter().find(|f| f.0 == *n) {
            let base = Reading { params, now: true, nonnegative: &time_like, node: &|_| None, opaque: &opaque }.read(start);
            return Some(base.map(|s| parts.iter().filter_map(|a| atoms.iter().position(|b| b.0 == a.0)).fold(s, |s, k| s.plus(&Sum::letter(&hole(k))))));
        }
        atoms.iter().position(|a| a.0 == *n).map(|k| Ok(Sum::letter(&hole(k))))
    };
    let read = Reading { params, now: true, nonnegative: &time_like, node: &node, opaque: &opaque };
    let Ok(v) = factors.iter().map(|e| read.read(e)).collect::<Got<Vec<_>>>() else { return Reached::No };
    let letters: Vec<String> = (0..atoms.len()).map(hole).collect();
    let mut total = Expr::Num(0.0);
    let mut value = 0.0;
    let mut closed = true;
    let number = |s: &Sum| -> Option<f64> { s.at(&|n| random::constant(opaque.borrow().get(n.strip_prefix(OPAQUE)?.parse::<usize>().ok()?)?, params)).map(|v| v.re) };
    let product = v.iter().fold(Sum::int(1), |p, s| p.times(s));
    let own: Vec<&str> = letters.iter().map(String::as_str).collect();
    for term in product.terms() {
        let Some((c, rest)) = term.split_factor(&own) else { return Reached::No };
        let mut held = Vec::new();
        for (k, l) in letters.iter().enumerate() {
            let n = i64::try_from(rest.degree(l).ceil()).unwrap_or(9);
            if rest.in_exponent(l) || !rest.whole_powers(l) || n > 2 {
                return Reached::No;
            }
            held.extend(std::iter::repeat_n(k, n as usize));
        }
        let Some(c_value) = number(&c) else { return Reached::No };
        let c = c.expr(&|n| n.strip_prefix(OPAQUE).and_then(|k| opaque.borrow().get(k.parse::<usize>().ok()?).cloned()).unwrap_or(Expr::Var(n.into())));
        match held.as_slice() {
            // 平均 0（共分散では、定数の項は引いて消える）
            [] if centred => {}
            [] => {
                total = add(total, c);
                value += c_value;
            }
            [_] => {}
            [p, q] => {
                let Some((v, e)) = paired(&atoms[*p], &atoms[*q], params) else { return Reached::No };
                value += c_value * v;
                closed &= e.is_some();
                total = add(total, mul(c, e.unwrap_or(Expr::Num(0.0))));
            }
            _ => return Reached::No,
        }
    }
    Reached::Found(Found { value, form: closed.then_some(total) })
}

/// 中身の 2 乗の平均 $E[f(W_t,t)^2]$（`t` の式）。端が ∞ の積分の分散 $\int_a^\infty E[f^2]\,dt$ から
pub(super) fn second_moment(i: &Integral, params: &Params) -> Option<Expr> {
    if !i.inner.is_empty() || !super::super::sde::is_noise(&i.by) || i.kind != Kind::Ito {
        return None;
    }
    let m = Model { params, now: false, times: vec![Sum::zero()], noise: i.by.clone(), atoms: RefCell::default(), opaque: RefCell::default() };
    let f = m.body(i, &i.body).ok()?;
    let g = f.power(2).gauss(OMEGA, &Sum::zero(), &Sum::letter(TAU)).ok()?;
    Some(m.expr(&g).substitute(&|v| (v == TAU).then(|| Expr::Var("t".into()))))
}

/// 係数が定数の過程の、初めの値と、ブラウン運動ごとの $\int_0^\tau b_m\,dW^{(m)}$
type Flat = (Expr, Vec<Atom>);

fn flat_process(name: &str, at: &Expr, params: &Params) -> Option<Flat> {
    let law = super::super::sde::law(vec![name.to_string()], params).ok()?;
    let k = law.states.iter().position(|s| s == name)?;
    if law.from != 0 || law.drift[k] != Expr::Num(0.0) || random::constant(&law.starts[k], params).is_none() {
        return None;
    }
    let mut parts = Vec::new();
    for (w, b) in law.noises.iter().zip(&law.spread[k]) {
        random::constant(b, params)?;
        if *b == Expr::Num(0.0) {
            continue;
        }
        let of = Rc::new(Integral { kind: Kind::Ito, by: w.clone(), body: b.clone(), from: Expr::Num(0.0), inner: Vec::new() });
        // 同じ過程・時刻・ブラウン運動なら、同じ量
        let key = Expr::Op { op: "flat".into(), args: vec![Expr::Var(name.into()), Expr::Var(w.clone()), at.clone()] };
        parts.push((key, of, at.clone()));
    }
    Some((law.starts[k].clone(), parts))
}

fn noises_of(body: &Expr) -> Vec<String> {
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    vars.iter().filter_map(|v| v.strip_prefix("sdestate_")).map(String::from).collect()
}

type Atom = (Expr, Rc<Integral>, Expr);

/// $\int E[fg]\,dt$（重なる時間の上で）。式は、中身が時間だけのとき
fn paired(p: &Atom, q: &Atom, params: &Params) -> Option<(f64, Option<Expr>)> {
    if p.1.by != q.1.by {
        return Some((0.0, Some(Expr::Num(0.0))));
    }
    let end = |e: &Expr| random::constant(e, params);
    let from = if end(&p.1.from)? >= end(&q.1.from)? { &p.1.from } else { &q.1.from };
    let to = if end(&p.2)? <= end(&q.2)? { &p.2 } else { &q.2 };
    let (a, b) = (end(from)?, end(to)?);
    if a >= b {
        return Some((0.0, Some(Expr::Num(0.0))));
    }
    let f = mul(p.1.body.clone(), q.1.body.clone());
    let names = noises_of(&f);
    if names.is_empty() {
        let defs = current_defs();
        let whole = Expr::Binder { op: "int".into(), var: "t".into(), args: vec![from.clone(), to.clone()], body: Box::new(f.clone()) };
        let Ok(Val::S(v)) = Expander::new(&defs, params).val(&whole) else { return None };
        return Some((random::constant(&v, params)?, Some(whole)));
    }
    let [w] = names.as_slice() else { return None };
    let prog = crate::eval::Program::compile_with(&f, &["t", &state_letter(w)], params).ok()?;
    crate::expand::note_params(prog.used_params());
    let (v, rough) = (time_integral(&prog, a, b, 2_000), time_integral(&prog, a, b, 1_000));
    ((v - rough).abs() <= 1e-7 * v.abs().max(1.0)).then_some((v, None))
}

/// $\int_a^bE[g(\sqrt tZ,t)]\,dt$。時刻はガウス・ルジャンドル、$Z$ は等間隔の和（指数で減る端なので、台形の和がとても細かい）
fn time_integral(prog: &crate::eval::Program, a: f64, b: f64, half: usize) -> f64 {
    const NODES: [(f64, f64); 4] = [(0.183_434_642_495_649_8, 0.362_683_783_378_362), (0.525_532_409_916_329, 0.313_706_645_877_887_3), (0.796_666_477_413_626_7, 0.222_381_034_453_374_48), (0.960_289_856_497_536_2, 0.101_228_536_290_376_26)];
    const PANELS: usize = 24;
    let zs: Vec<f64> = (0..=2 * half).map(|k| 9.0 * (k as f64 / half as f64 - 1.0)).collect();
    let weight = 9.0 / half as f64 / std::f64::consts::TAU.sqrt();
    let (mut out, mut sum) = (vec![0.0; zs.len()], 0.0);
    // √t の折れを均すため、t = a + (b − a)s² で刻む
    for k in 0..PANELS {
        let (mid, wide) = ((k as f64 + 0.5) / PANELS as f64, 0.5 / PANELS as f64);
        for (x, w) in NODES.iter().flat_map(|(x, w)| [(-x, *w), (*x, *w)]) {
            let s = mid + wide * x;
            let t = a + (b - a) * s * s;
            let ws: Vec<f64> = zs.iter().map(|z| z * t.sqrt()).collect();
            prog.eval_batch_real(&[&vec![t; zs.len()], &ws], &mut out);
            let mean: f64 = zs.iter().zip(&out).map(|(z, v)| v * (-0.5 * z * z).exp()).sum::<f64>() * weight;
            sum += w * wide * mean * 2.0 * s * (b - a);
        }
    }
    sum
}

/// $\int_0^bE[f(W_t,t)^2]\,dt$ が有限か。示せなければ `None`
fn square_mean_finite(f: &Expr, b: f64, params: &Params) -> Option<bool> {
    let names = noises_of(f);
    if names.is_empty() {
        // 時間だけの中身は、2 乗の積分そのものを計算する段で確かめる
        return Some(true);
    }
    if let [w] = names.as_slice() {
        // e^{c w²} の形: E[e^{2cW²}] は 4ct < 1 のときだけ有限
        let w = state_letter(w);
        if let Some(c) = square_exponent(f, &w, params) {
            return if c <= 0.0 || 4.0 * c * b < 1.0 { Some(true) } else { Some(false) };
        }
    }
    tame(f, params).then_some(true)
}

/// $f=p(w)\,e^{cw^2+\dots}$ の $c$（指数関数の中が $w$ の 2 次式で、ほかの因子がおとなしいとき）
fn square_exponent(f: &Expr, w: &str, params: &Params) -> Option<f64> {
    match f {
        Expr::Call(Func::Exp, a) => {
            let second = diff(&diff(&a[0], w).ok()?, w).ok()?;
            let c = random::constant(&second, params)?;
            (c != 0.0).then_some(0.5 * c)
        }
        Expr::Bin(BinOp::Pow, a, b) if **a == Expr::Const(crate::parser::Constant::E) => square_exponent(&Expr::Call(Func::Exp, vec![(**b).clone()]), w, params),
        Expr::Bin(BinOp::Mul, a, b) => match (square_exponent(a, w, params), square_exponent(b, w, params)) {
            (Some(p), Some(q)) => Some(p + q),
            (Some(p), None) if tame(b, params) => Some(p),
            (None, Some(q)) if tame(a, params) => Some(q),
            _ => None,
        },
        Expr::Neg(a) => square_exponent(a, w, params),
        _ => None,
    }
}

/// 負にならないと式の形で分かるか
fn never_negative(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Const(_) => true,
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => never_negative(a) && never_negative(b),
        Expr::Bin(BinOp::Pow, a, b) => never_negative(a) || matches!(**b, Expr::Num(n) if n % 2.0 == 0.0),
        Expr::Call(Func::Exp | Func::Abs | Func::Sqrt | Func::Cosh, _) => true,
        _ => false,
    }
}

/// 式の形から分かる、正の下限
fn floor_of(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => (*v > 0.0).then_some(*v),
        Expr::Const(_) => Some(0.5),
        Expr::Call(Func::Cosh, _) => Some(1.0),
        Expr::Bin(BinOp::Add, a, b) => match (floor_of(a), floor_of(b)) {
            (Some(p), Some(q)) => Some(p + q),
            (Some(p), None) if never_negative(b) => Some(p),
            (None, Some(q)) if never_negative(a) => Some(q),
            _ => None,
        },
        Expr::Bin(BinOp::Mul, a, b) => Some(floor_of(a)? * floor_of(b)?),
        Expr::Bin(BinOp::Pow, a, b) => floor_of(a).filter(|_| never_negative(b) && floor_of(a).is_some_and(|v| v >= 1.0)),
        Expr::Call(Func::Sqrt, a) => floor_of(&a[0]).map(f64::sqrt),
        _ => None,
    }
}

/// 道の値について、せいぜい 1 次か（指数関数に入れても、2 乗の平均が有限）
fn at_most_linear(e: &Expr, params: &Params) -> bool {
    let fixed = |e: &Expr| noises_of(e).is_empty();
    fixed(e)
        || match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => at_most_linear(a, params),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => at_most_linear(a, params) && at_most_linear(b, params),
            Expr::Bin(BinOp::Mul, a, b) => fixed(a) && at_most_linear(b, params) || fixed(b) && at_most_linear(a, params),
            Expr::Bin(BinOp::Div, a, b) => fixed(b) && at_most_linear(a, params),
            Expr::Call(Func::Abs, a) => at_most_linear(&a[0], params),
            Expr::Call(Func::Sin | Func::Cos | Func::Atan | Func::Tanh, a) => tame(&a[0], params),
            _ => false,
        }
}

/// 道の値について $e^{C|w|}$ より速く増えず、極も無いと、式の形で分かるか（どの時刻でも 2 乗の平均が有限）
fn tame(e: &Expr, params: &Params) -> bool {
    let all = |v: &[Expr]| v.iter().all(|e| tame(e, params));
    if noises_of(e).is_empty() {
        // 時間だけの因子は、[0, b] の中で有限であること（t = 0 で極があれば示せない）
        return !e.uses_var("t") || matches!(e, Expr::Var(_)) || match e {
            Expr::Neg(a) => tame(a, params),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => tame(a, params) && tame(b, params),
            Expr::Bin(BinOp::Div, a, b) => tame(a, params) && (!b.uses_var("t") || floor_of(b).is_some()),
            Expr::Bin(BinOp::Pow, a, b) => tame(a, params) && matches!(**b, Expr::Num(n) if n >= 0.0) || !a.uses_var("t") && tame(b, params),
            Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Abs | Func::Sqrt | Func::Atan | Func::Tanh, a) => all(a),
            _ => false,
        };
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => tame(a, params),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => tame(a, params) && tame(b, params),
        Expr::Bin(BinOp::Div, a, b) => tame(a, params) && (floor_of(b).is_some() && tame(b, params) || noises_of(b).is_empty() && !b.uses_var("t") && random::constant(b, params).is_some_and(|v| v != 0.0)),
        Expr::Bin(BinOp::Pow, a, b) => match &**b {
            Expr::Num(n) if *n >= 0.0 => tame(a, params) && (n.fract() == 0.0 || never_negative(a)),
            Expr::Num(_) => floor_of(a).is_some() && tame(a, params),
            b => **a == Expr::Const(crate::parser::Constant::E) && at_most_linear(b, params),
        },
        Expr::Call(Func::Exp | Func::Sinh | Func::Cosh, a) => at_most_linear(&a[0], params),
        Expr::Call(Func::Sin | Func::Cos | Func::Atan | Func::Tanh | Func::Abs | Func::Sign | Func::Max | Func::Min, a) => all(a),
        Expr::Call(Func::Sqrt, a) => never_negative(&a[0]) && all(a),
        Expr::Call(Func::Ln, a) => floor_of(&a[0]).is_some() && all(a),
        _ => false,
    }
}
