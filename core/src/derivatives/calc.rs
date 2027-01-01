//! 微分・積分・極限の入れ子を、**式のまま**計算する（文書 41 の D7）。式の決まっていない関数 $p$ も、文字のまま動かす。
//!
//! 値は厳密値の道の式 [`Term`]。決まっていない関数の値 $p(x)$・$p'(0)$ と、計算の残った積分 $\int_0^xp(t)\,dt$ は、
//! **印**（[`Mark`]。1 文字の名前）にして式に入れる。印の中身は表に持ち、微分・代入は印の中まで届く。
//!
//! - 微分: 印は合成関数の規則・積分の端と中身の微分（ライプニッツの規則）で
//! - 積分: 印の微分がある項は $C\,p^{(k)}=\left(\int C\,dp^{(k-1)}\right)'-\dots$（部分積分）で落とす。残った印の項は積分のまま
//! - 差の商の極限 $\lim_{h\to0}\frac{N(h)}{h^m}$: $N$ の $m$ 階までの微分係数で決める（$N(0)=\dots=N^{(m-1)}(0)=0$ なら $\frac{N^{(m)}(0)}{m!}$）
//! - 等式: 差が、印を別々の文字と見て 0 になるときだけ「真」。「偽」は、印の関数に具体的な式を入れて外れる点を見つけたときだけ
//!
//! 決まっていない関数は、何回でも微分できるものとして計算する（呼ぶ側が注に書く）

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::eval::Params;
use crate::exact::assume::Assumptions;
use crate::exact::limit::Point;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::{commands, convert::Converter, definite, diff as plain, integrate, latex, num, solve, zero_test, Stop};
use crate::expand::{Def, Defs};
use crate::parser::Expr;

/// 印の名前の始まり（私用の文字。利用者は打てない）
const FIRST: u32 = 0xE100;
/// 積分の端の −∞・∞ の文字（[`Calc::over`]）
const BELOW: &str = "#-inf";
const ABOVE: &str = "#inf";
/// 入れ子の深さ・印の数の上限
const DEPTH: usize = 24;
const MARKS: usize = 400;

#[derive(Clone, PartialEq, Debug)]
enum Kind {
    /// 決まっていない関数の、引数ごとの微分の階数と、引数
    Fun { name: String, order: Vec<u8>, at: Vec<Term> },
    /// 計算の残った積分。動く文字 `var` は、入れ子の深さごとに同じ名前（`#t1`・`#t2`。内側の積分の文字と混ざらない）
    Int { var: String, body: Term, lo: Term, hi: Term },
}

pub(super) struct Calc<'a> {
    params: &'a Params,
    defs: Rc<Defs>,
    /// 式の決まっていない関数の名前
    pub opaque: BTreeSet<String>,
    /// 印の表（[`Calc::also`] で足した計算とも分け合う）
    marks: Rc<RefCell<Vec<Kind>>>,
    depth: RefCell<usize>,
    fresh: RefCell<usize>,
    /// 積分を計算せずに、印のまま持つ（汎関数の微分は、積分の中で微分してから）
    held: std::cell::Cell<bool>,
    /// 対数の中が正の所だけで決めたか
    pub positive: std::cell::Cell<bool>,
}

type R<T> = Result<T, String>;

fn stop(s: Stop) -> String {
    match s {
        Stop::NotFound(s) | Stop::NotExist(s) => s,
        Stop::TimeUp => "計算が大きすぎます".into(),
    }
}


/// 文字 `v` を含む有理式でない所（1/v・√・ln など、途中で切れるかもしれない所）が無いか
fn tame(t: &Term, v: &str) -> bool {
    use crate::functions::Func;
    let mut vars = Vec::new();
    solve::collect_syms(t, &mut vars);
    if !vars.iter().any(|x| x == v) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(a) | Term::Mul(a) => a.iter().all(|x| tame(x, v)),
        Term::Pow(b, e) => {
            let whole = e.as_rat().and_then(num::as_int).is_some_and(|k| k > num::Int::ZERO);
            whole && tame(b, v) || matches!(&**b, Term::Atom(crate::exact::term::Atom::E)) && tame(e, v)
        }
        Term::Fn(f, a) => matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Atan | Func::Tanh) && a.iter().all(|x| tame(x, v)),
        _ => false,
    }
}

/// 常用対数を、自然対数の比に
fn common(t: &Term) -> Term {
    use crate::functions::Func;
    match t {
        Term::Add(v) => add(v.iter().map(common).collect()),
        Term::Mul(v) => mul(v.iter().map(common).collect()),
        Term::Pow(b, e) => pow(common(b), common(e)),
        Term::Fn(Func::Log10, v) if v.len() == 1 => mul(vec![Term::Fn(Func::Ln, vec![common(&v[0])]), pow(Term::Fn(Func::Ln, vec![Term::int(10)]), Term::int(-1))]),
        t => t.clone(),
    }
}

impl<'a> Calc<'a> {
    pub fn new(params: &'a Params, opaque: BTreeSet<String>) -> Self {
        Calc { params, defs: crate::expand::current_defs(), opaque, marks: Default::default(), depth: RefCell::new(0), fresh: RefCell::new(0), held: Default::default(), positive: Default::default() }
    }

    pub fn hold(&self, on: bool) {
        self.held.set(on);
    }

    /// 決まっていない関数を 1 つ足した、同じ印の表の計算
    pub fn also(&self, name: &str) -> Calc<'a> {
        let mut opaque = self.opaque.clone();
        opaque.insert(name.into());
        let c = Calc { marks: self.marks.clone(), ..Calc::new(self.params, opaque) };
        *c.fresh.borrow_mut() = *self.fresh.borrow();
        c
    }

    /// 式に出てくる文字（印の中も。動く文字と印は除く）
    pub fn letters(&self, t: &Term) -> Vec<String> {
        let mut vars = Vec::new();
        solve::collect_syms(t, &mut vars);
        let mut out: Vec<String> = vars.into_iter().filter(|v| !v.starts_with('#') && self.of(v).is_none()).collect();
        for (_, k) in self.marks_in(t) {
            let inner = match k {
                Kind::Fun { at, .. } => at,
                Kind::Int { body, lo, hi, .. } => vec![body, lo, hi],
            };
            inner.iter().for_each(|a| out.extend(self.letters(a)));
        }
        out.sort();
        out.dedup();
        out
    }

    /// 関数 `name` の印を含む式か（積分の中も）
    fn mentions(&self, t: &Term, name: &str) -> bool {
        self.marks_in(t).any(|(_, k)| match k {
            Kind::Fun { name: n, at, .. } => n == name || at.iter().any(|a| self.mentions(a, name)),
            Kind::Int { body, lo, hi, .. } => [body, lo, hi].iter().any(|a| self.mentions(a, name)),
        })
    }

    /// 向きの関数 `h` の入った積分 × 係数（係数は、$\int u$ のような h の無い積分でもよい）の和で、範囲が全部同じなら、まとめた積分の中と
    /// 動く文字。h が積分の外にあれば None
    pub fn single_integral(&self, t: &Term, h: &str) -> Option<(Term, String)> {
        let mut all = self.integrals(t, h)?;
        (all.len() == 1).then(|| all.remove(0)).map(|(v, w, ..)| (v, w))
    }

    /// [`Calc::single_integral`] の、範囲ごとに分けたもの（中身・動く文字・下の端・上の端）
    pub fn integrals(&self, t: &Term, h: &str) -> Option<Vec<(Term, String, Term, Term)>> {
        let items = match commands::expand(t) {
            Term::Add(v) => v,
            t => vec![t],
        };
        let mut found: Vec<(Vec<Term>, String, Term, Term)> = Vec::new();
        for item in items {
            // 中に向きの関数のある積分が、ちょうど 1 つ（残りは係数）
            let marks: Vec<(String, Kind)> = self.marks_in(&item).filter(|(s, _)| self.mentions(&Term::Sym(s.clone()), h)).collect();
            let [(s, Kind::Int { var, body, lo, hi })] = marks.as_slice() else { return None };
            let c = plain::diff(&item, s).ok()?;
            if self.mentions(&c, h) {
                return None;
            }
            let body = mul(vec![c, body.clone()]);
            match found.iter_mut().find(|(_, w, a, b)| w == var && a == lo && b == hi) {
                Some(g) => g.0.push(body),
                None => found.push((vec![body], var.clone(), lo.clone(), hi.clone())),
            }
        }
        Some(found.into_iter().map(|(v, w, a, b)| (add(v), w, a, b)).collect())
    }

    /// $\int_a^b\sum_kc_kh^{(k)}\,dx$ を部分積分したときの、端の項 $\Bigl[\sum_k\sum_{j<k}(-1)^jc_k^{(j)}h^{(k-1-j)}\Bigr]_a^b$
    pub fn boundary(&self, (inside, var, lo, hi): &(Term, String, Term, Term), h: &str) -> R<Term> {
        let mut out = Vec::new();
        for (k, mark) in self.slots(inside, h) {
            let c = self.partial(inside, &mark)?;
            for j in 0..k {
                let at = self.fun(h, vec![(k - 1 - j) as u8], vec![Term::Sym(var.clone())]);
                let t = mul(vec![self.diff_n(&c, var, j)?, at]);
                let t = if j % 2 == 0 { t } else { neg(t) };
                out.push(self.put(&t, var, hi)?);
                out.push(neg(self.put(&t, var, lo)?));
            }
        }
        Ok(self.neat(&add(out)))
    }

    /// 決まっていない関数 `name` の微分の印の、引数ごとの階数と名前
    pub fn orders(&self, t: &Term, name: &str) -> Vec<(Vec<u8>, String)> {
        self.marks_in(t).filter_map(|(s, k)| match k {
            Kind::Fun { name: n, order, .. } if n == name => Some((order, s)),
            _ => None,
        }).collect()
    }

    /// 印の関数に簡単な式を入れて、式が 0 でない定数になる例の文
    pub fn constant_example(&self, t: &Term) -> Option<String> {
        for kind in 0..2 {
            let pick = |name: &str, n: usize| simple_function(name, n, kind);
            let now = self.tidy(&self.concrete(t, &pick).ok()?);
            if now.is_number() && crate::exact::ball::eval(&now, 80).is_ok_and(|v| v.is_real() && v.to_f64().0.abs() > 1e-9) {
                return Some(format!("{} のとき、中身の差がどこでも {}", self.example(t, &pick), super::show::term_text(&now)?));
            }
        }
        None
    }

    /// 印の関数に入れた式の文（$u(x)=x+1$、…）
    fn example(&self, t: &Term, pick: &dyn Fn(&str, usize) -> Term) -> String {
        let shown: Vec<String> = self.names_used(t).into_iter().filter_map(|(name, n)| {
            let letters: Vec<&str> = if n == 1 { vec!["x"] } else { ["x", "y", "z", "w"].into_iter().take(n).collect() };
            let mut f = pick(&name, n);
            for (i, l) in letters.iter().enumerate() {
                f = plain::subst(&f, &format!("#{i}"), &Term::Sym((*l).into()));
            }
            Some(format!("{}({}) = {}", crate::expand::screen_name(&name), letters.join(", "), super::show::term_text(&f)?))
        }).collect();
        shown.join("、")
    }

    /// 印のまま持っていた積分を計算し、範囲の同じ積分は 1 つにまとめる（部分積分で同じ形になるように）
    pub fn settle(&self, t: &Term) -> R<Term> {
        let items = match commands::expand(t) {
            Term::Add(v) => v,
            t => vec![t],
        };
        let mut groups: Vec<(String, Term, Term, Vec<Term>)> = Vec::new();
        let mut rest = Vec::new();
        for item in items {
            let ints: Vec<(String, Kind)> = self.marks_in(&item).filter(|(_, k)| matches!(k, Kind::Int { .. })).collect();
            let ([(s, Kind::Int { var, body, lo, hi })], true) = (ints.as_slice(), !ints.is_empty()) else {
                rest.push(item);
                continue;
            };
            let c = plain::diff(&item, s).map_err(stop)?;
            if self.moves(&c, s) || self.moves(&c, var) {
                rest.push(item);
                continue;
            }
            let body = mul(vec![c, body.clone()]);
            match groups.iter_mut().find(|g| g.0 == *var && g.1 == *lo && g.2 == *hi) {
                Some(g) => g.3.push(body),
                None => groups.push((var.clone(), lo.clone(), hi.clone(), vec![body])),
            }
        }
        for (var, lo, hi, v) in groups {
            rest.push(self.integral(&add(v), &var, &lo, &hi)?);
        }
        Ok(self.simple(&add(rest)))
    }

    fn mark(&self, k: Kind) -> Term {
        let mut m = self.marks.borrow_mut();
        let at = m.iter().position(|x| *x == k).unwrap_or_else(|| {
            m.push(k);
            m.len() - 1
        });
        Term::Sym(char::from_u32(FIRST + at as u32).unwrap_or('?').to_string())
    }

    fn of(&self, name: &str) -> Option<Kind> {
        let mut c = name.chars();
        let (Some(a), None) = (c.next(), c.next()) else { return None };
        let k = (a as u32).checked_sub(FIRST)? as usize;
        self.marks.borrow().get(k).cloned()
    }

    fn fun(&self, name: &str, order: Vec<u8>, at: Vec<Term>) -> Term {
        let at = at.iter().map(|t| self.simple(t)).collect();
        self.mark(Kind::Fun { name: name.into(), order, at })
    }

    /// 展開した形のほうが短ければ、そちら（見せるとき）
    pub fn neat(&self, t: &Term) -> Term {
        let (a, b) = (self.simple(t), self.tidy(t));
        if self.latex(&b).len() < self.latex(&a).len() { b } else { a }
    }

    /// 印のある式か
    pub fn marked(&self, t: &Term) -> bool {
        self.marks_in(t).next().is_some()
    }

    fn marks_in(&self, t: &Term) -> impl Iterator<Item = (String, Kind)> + '_ {
        let mut vars = Vec::new();
        solve::collect_syms(t, &mut vars);
        vars.sort();
        vars.dedup();
        vars.into_iter().filter_map(|v| self.of(&v).map(|k| (v, k)))
    }

    /// 文字 `v` で変わる式か（印の中も）
    pub fn moves(&self, t: &Term, v: &str) -> bool {
        let mut vars = Vec::new();
        solve::collect_syms(t, &mut vars);
        vars.iter().any(|x| x == v)
            || self.marks_in(t).any(|(_, k)| match k {
                Kind::Fun { at, .. } => at.iter().any(|a| self.moves(a, v)),
                Kind::Int { var, body, lo, hi } => var != v && [body, lo, hi].iter().any(|a| self.moves(a, v)),
            })
    }

    pub fn simple(&self, t: &Term) -> Term {
        vanish::simple(t, &Assumptions::new())
    }

    fn tidy(&self, t: &Term) -> Term {
        self.simple(&commands::expand(t))
    }

    /// 印の中まで届く代入。0 で割る形になれば Err
    pub fn put(&self, t: &Term, v: &str, to: &Term) -> R<Term> {
        let mut out = t.clone();
        for (s, k) in self.marks_in(t).collect::<Vec<_>>() {
            let new = match k {
                Kind::Fun { name, order, at } if at.iter().any(|a| self.moves(a, v)) => {
                    let at = at.iter().map(|a| self.put(a, v, to)).collect::<R<Vec<_>>>()?;
                    self.fun(&name, order, at)
                }
                Kind::Int { var, body, lo, hi } if var != v && [&body, &lo, &hi].iter().any(|a| self.moves(a, v)) => {
                    let (body, lo, hi) = (self.put(&body, v, to)?, self.put(&lo, v, to)?, self.put(&hi, v, to)?);
                    self.formal(&body, &var, &lo, &hi)?
                }
                _ => continue,
            };
            // 新しい印と古い印が入れ替わらないように、いったん別の名前に
            out = plain::subst(&out, &s, &Term::Sym(format!("#{}", if let Term::Sym(n) = &new { n.clone() } else { s.clone() })));
            if new.is_zero() {
                out = plain::subst(&out, &format!("#{s}"), &new);
            }
        }
        let mut vars = Vec::new();
        solve::collect_syms(&out, &mut vars);
        for n in vars.iter().filter(|n| n.strip_prefix('#').is_some_and(|m| self.of(m).is_some())) {
            out = plain::subst(&out, n, &Term::Sym(n[1..].to_string()));
        }
        plain::subst_checked(&out, v, to).map_err(|_| "0 で割る形になります".to_string())
    }

    /// 積分の入れ子の深さ
    fn layers(&self, t: &Term) -> usize {
        self.marks_in(t).map(|(_, k)| match k {
            Kind::Fun { at, .. } => at.iter().map(|a| self.layers(a)).max().unwrap_or(0),
            Kind::Int { body, .. } => 1 + self.layers(&body),
        }).max().unwrap_or(0)
    }

    /// 計算の残った積分 $\int_{lo}^{hi}body\,dv$ の印
    fn formal(&self, body: &Term, v: &str, lo: &Term, hi: &Term) -> R<Term> {
        if body.is_zero() || self.simple(&sub(lo.clone(), hi.clone())).is_zero() {
            return Ok(Term::zero());
        }
        let var = format!("#t{}", 1 + self.layers(body));
        let body = if var == v { body.clone() } else { self.put(body, v, &Term::Sym(var.clone()))? };
        Ok(self.mark(Kind::Int { var, body: self.tidy(&body), lo: self.simple(lo), hi: self.simple(hi) }))
    }

    /// 文字 `v` での微分（印の中も）
    pub fn diff(&self, t: &Term, v: &str) -> R<Term> {
        if self.marks.borrow().len() > MARKS {
            return Err("計算が大きすぎます".into());
        }
        let mut out = vec![plain::diff(t, v).map_err(stop)?];
        for (s, k) in self.marks_in(t).collect::<Vec<_>>() {
            let inner = match k {
                Kind::Fun { name, order, at } => {
                    let mut parts = Vec::new();
                    for (i, a) in at.iter().enumerate() {
                        let d = self.diff(a, v)?;
                        if !d.is_zero() {
                            let mut order = order.clone();
                            order[i] += 1;
                            parts.push(mul(vec![d, self.fun(&name, order, at.clone())]));
                        }
                    }
                    add(parts)
                }
                Kind::Int { var, .. } if var == v => continue,
                Kind::Int { var, body, lo, hi } => {
                    let ends = |e: &Term| -> R<Term> { Ok(mul(vec![self.diff(e, v)?, if self.moves(e, v) { self.put(&body, &var, e)? } else { Term::zero() }])) };
                    let under = if self.moves(&body, v) { self.integral(&self.diff(&body, v)?, &var, &lo, &hi)? } else { Term::zero() };
                    add(vec![ends(&hi)?, neg(ends(&lo)?), under])
                }
            };
            if !inner.is_zero() {
                out.push(mul(vec![plain::diff(t, &s).map_err(stop)?, inner]));
            }
        }
        Ok(self.simple(&add(out)))
    }

    /// 微分を `n` 回
    pub fn diff_n(&self, t: &Term, v: &str, n: usize) -> R<Term> {
        (0..n).try_fold(t.clone(), |t, _| self.diff(&t, v))
    }

    /// $\int_a^bf\,dv$
    pub fn integral(&self, f: &Term, v: &str, a: &Term, b: &Term) -> R<Term> {
        if self.held.get() {
            return self.formal(f, v, a, b);
        }
        let mut rest = self.tidy(f);
        let mut done: Vec<Term> = Vec::new();
        // 印の微分のある項を、部分積分で落とす
        'next: for _ in 0..16 {
            let mut found: Vec<(u32, String, Kind)> = self
                .marks_in(&rest)
                .filter_map(|(s, k)| match &k {
                    Kind::Fun { order, at, .. } if order.iter().zip(at).any(|(o, a)| *o > 0 && self.moves(a, v)) => Some((order.iter().map(|o| u32::from(*o)).sum(), s, k)),
                    _ => None,
                })
                .collect();
            found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            for (_, s, k) in found {
                let Kind::Fun { name, mut order, at } = k else { continue };
                // 動く引数が 1 つだけで、その引数で微分している
                let moving: Vec<usize> = (0..at.len()).filter(|i| self.moves(&at[*i], v)).collect();
                let [i] = moving[..] else { continue };
                if order[i] == 0 {
                    continue;
                }
                let du = self.diff(&at[i], v)?;
                if self.moves(&du, v) || du.is_zero() {
                    continue;
                }
                let c = plain::diff(&rest, &s).map_err(stop)?;
                let mut inside = Vec::new();
                solve::collect_syms(&c, &mut inside);
                if inside.contains(&s) || !tame(&c, v) {
                    continue;
                }
                order[i] -= 1;
                let Term::Sym(q) = self.fun(&name, order, at) else { continue };
                let c = mul(vec![c, pow(du, Term::int(-1))]);
                let p = integrate::antiderivative(&c, &q).map_err(stop)?.ok_or("部分積分ができません")?;
                let left = self.tidy(&sub(rest.clone(), self.diff(&p, v)?));
                let mut now = Vec::new();
                solve::collect_syms(&left, &mut now);
                if now.contains(&s) {
                    continue;
                }
                rest = left;
                done.push(p);
                continue 'next;
            }
            break;
        }
        let p = add(done);
        let mut out = vec![self.put(&p, v, b)?, neg(self.put(&p, v, a)?)];
        // 印の無い項は計算し、ある項は積分のまま
        let items = match commands::expand(&rest) {
            Term::Add(v) => v,
            t => vec![t],
        };
        // 零ベクトルと、零ベクトルとの内積は 0
        fn nothing(t: &Term) -> bool {
            t.is_zero() || matches!(t, Term::Tuple(v) if v.iter().all(Term::is_zero)) || matches!(t, Term::Mul(v) if v.iter().any(nothing))
        }
        let items: Vec<Term> = items.into_iter().filter(|t| !nothing(t)).collect();
        let (kept, free): (Vec<Term>, Vec<Term>) = items.into_iter().partition(|t| self.marks_in(t).any(|(s, _)| self.moves(&Term::Sym(s), v)));
        let (kept, free) = (add(kept), add(free));
        if !free.is_zero() {
            out.push(self.settled(&free, v, a, b)?);
        }
        if !kept.is_zero() {
            out.push(self.formal(&kept, v, a, b)?);
        }
        Ok(self.simple(&add(out)))
    }

    /// $\int_{lo}^{hi}f\,dv$（端の無い側は ±∞）。決まっていない関数は、試験関数（遠くで 0）として、∞ での値を 0 にする
    pub fn over(&self, f: &Term, v: &str, lo: Option<Term>, hi: Option<Term>) -> R<Term> {
        if !self.marked(f) {
            let end = |t: Option<Term>, inf: Point| t.map_or(inf, Point::Finite);
            return definite::definite(f, v, &end(lo, Point::MinusInf), &end(hi, Point::PlusInf), &Assumptions::new()).map_err(|s| match s {
                Stop::NotExist(w) => format!("試験関数との積の積分が有限になりません（{w}）"),
                s => stop(s),
            });
        }
        let (a, b) = (lo.unwrap_or_else(|| Term::Sym(BELOW.into())), hi.unwrap_or_else(|| Term::Sym(ABOVE.into())));
        let mut out = self.integral(f, v, &a, &b)?;
        for (s, k) in self.marks_in(&out).collect::<Vec<_>>() {
            if matches!(&k, Kind::Fun { at, .. } if at.iter().any(|a| self.moves(a, BELOW) || self.moves(a, ABOVE))) {
                out = plain::subst(&out, &s, &Term::zero());
            }
        }
        Ok(out)
    }

    /// 印の動かない積分
    fn settled(&self, f: &Term, v: &str, a: &Term, b: &Term) -> R<Term> {
        if a.is_number() && b.is_number() {
            let end = |t: &Term| Point::Finite(t.clone());
            if let Ok(t) = definite::definite(f, v, &end(a), &end(b), &Assumptions::new()) {
                return Ok(t);
            }
        }
        if let Some(t) = self.power_kernel(f, v, a, b) {
            return Ok(t);
        }
        // 端が文字: 途中で切れない式だけ、原始関数の差で
        if !tame(f, v) {
            return Err("途中で値の切れるかもしれない式の積分は、端が文字のままでは計算できません".into());
        }
        let p = integrate::antiderivative(f, v).map_err(stop)?.ok_or("原始関数が見つかりません")?;
        if !tame(&p, v) {
            return Err("原始関数が、途中で切れるかもしれない形です".into());
        }
        Ok(sub(self.put(&p, v, b)?, self.put(&p, v, a)?))
    }

    /// 分数階の積分の核 $\int_0^bv^p(b-v)^q\,dv=B(p+1,q+1)\,b^{p+q+1}$（$p,q>-1$ の数。$b$ は文字の式。$b>0$ での値）
    fn power_kernel(&self, f: &Term, v: &str, a: &Term, b: &Term) -> Option<Term> {
        use crate::functions::Func;
        if !a.is_zero() || b.is_number() {
            return None;
        }
        if let Term::Add(items) = commands::expand(f) {
            return Some(add(items.iter().map(|t| self.power_kernel(t, v, a, b)).collect::<Option<Vec<_>>>()?));
        }
        let (mut c, mut p, mut q) = (Vec::new(), Vec::new(), Vec::new());
        let factors = if let Term::Mul(v) = f { v.clone() } else { vec![f.clone()] };
        for t in factors {
            if !self.moves(&t, v) {
                c.push(t);
                continue;
            }
            let (base, e) = if let Term::Pow(b, e) = &t { ((**b).clone(), (**e).clone()) } else { (t.clone(), Term::one()) };
            if !e.is_number() {
                return None;
            }
            if base == Term::Sym(v.into()) {
                p.push(e);
            } else if self.zero(&sub(base.clone(), sub(b.clone(), Term::Sym(v.into())))) {
                q.push(e);
            } else {
                return None;
            }
        }
        // 核の無い多項式は、ふつうの原始関数で
        if q.is_empty() {
            return None;
        }
        let (p, q) = (add(p), add(q));
        let more = |t: &Term| crate::exact::values::real_sign(&add(vec![t.clone(), Term::one()])) == Some(1);
        if !more(&p) || !more(&q) {
            return None;
        }
        let gamma = |t: Vec<Term>| crate::exact::term::call(Func::Gamma, vec![add(t)]);
        c.push(gamma(vec![p.clone(), Term::one()]));
        c.push(gamma(vec![q.clone(), Term::one()]));
        c.push(pow(gamma(vec![p.clone(), q.clone(), Term::int(2)]), Term::int(-1)));
        c.push(pow(b.clone(), add(vec![p, q, Term::one()])));
        Some(mul(c))
    }

    /// $\lim_{h\to a}$。`side` は 0（両側）・±1
    pub fn limit(&self, t: &Term, h: &str, a: &Term, side: i32) -> R<Term> {
        if !self.moves(t, h) {
            return Ok(t.clone());
        }
        let t = if a.is_zero() { t.clone() } else { self.put(t, h, &add(vec![a.clone(), Term::Sym(h.into())]))? };
        // h^{-m} の m
        let power = |f: &Term| match f {
            Term::Pow(b, e) if **b == Term::Sym(h.into()) => e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(-k).ok()).filter(|k| *k > 0),
            _ => None,
        };
        let m = match &t {
            Term::Mul(v) => v.iter().filter_map(power).sum::<i64>(),
            Term::Add(v) => v.iter().map(|x| if let Term::Mul(f) = x { f.iter().filter_map(power).sum() } else { power(x).unwrap_or(0) }).max().unwrap_or(0),
            t => power(t).unwrap_or(0),
        };
        if (0..=6).contains(&m) {
            let mut n = commands::expand(&mul(vec![pow(Term::Sym(h.into()), Term::int(m)), t.clone()]));
            let mut fact = 1i64;
            for k in 0..=m {
                let Ok(at) = self.put(&n, h, &Term::zero()) else { break };
                let at = self.simple(&at);
                if k == m {
                    // 絶対値・段のある式は、微分の値だけでは極限と言えない
                    if smooth(&n) {
                        return Ok(mul(vec![Term::rat(1, fact as u64), at]));
                    }
                    break;
                }
                if !self.zero(&at) || !smooth(&n) {
                    break;
                }
                let Ok(d) = self.diff(&n, h) else { break };
                n = d;
                fact *= k + 1;
            }
        }
        if self.marked(&t) {
            return Err("決まっていない関数の入ったこの極限は、式のままでは計算できません".into());
        }
        match crate::exact::limit::limit(&t, h, &Point::Finite(Term::zero()), side).map_err(stop)? {
            crate::exact::limit::Lim::Value(v) => Ok(v),
            _ => Err("極限が有限の値になりません".into()),
        }
    }

    /// 恒等的に 0 と示せるか（印は、別々の文字）
    pub fn zero(&self, t: &Term) -> bool {
        if t.is_zero() || self.tidy(t).is_zero() || self.settle(t).is_ok_and(|t| t.is_zero()) || commands::expand(&fused(&commands::expand(t))).is_zero() {
            return true;
        }
        let mut vars = Vec::new();
        solve::collect_syms(t, &mut vars);
        vars.iter().any(|x| matches!(zero_test::is_zero(t, x), zero_test::Verdict::Zero))
    }

    /// 式を、値の式に。`env` は束縛した文字
    pub fn term(&self, e: &Expr, env: &[(String, Term)]) -> R<Term> {
        if *self.depth.borrow() >= DEPTH {
            return Err("関数の呼び出しの入れ子が深すぎます".into());
        }
        *self.depth.borrow_mut() += 1;
        let r = self.lifted(e, env);
        *self.depth.borrow_mut() -= 1;
        r
    }

    fn name(&self, base: &str) -> String {
        let mut n = self.fresh.borrow_mut();
        *n += 1;
        format!("#{base}{n}")
    }

    fn lifted(&self, e: &Expr, env: &[(String, Term)]) -> R<Term> {
        let bound: RefCell<Vec<(String, Term)>> = RefCell::new(env.to_vec());
        let failed: RefCell<Option<String>> = RefCell::new(None);
        let lifted = e.rewrite(&|e| {
            if failed.borrow().is_some() {
                return Some(Expr::Num(0.0));
            }
            let t = self.special(e, env)?;
            Some(match t {
                Ok(t) => {
                    let n = self.name("e");
                    bound.borrow_mut().push((n.clone(), t));
                    Expr::Var(n)
                }
                Err(w) => {
                    *failed.borrow_mut() = Some(w);
                    Expr::Num(0.0)
                }
            })
        });
        if let Some(w) = failed.into_inner() {
            return Err(w);
        }
        let mut bound = bound.into_inner();
        // 数の文字のほかは、動く文字のまま
        let mut vars = Vec::new();
        lifted.collect_vars(&mut vars);
        for v in vars {
            if !bound.iter().any(|b| b.0 == v) && !self.params.contains_key(&v) && self.defs.get(&v).is_none() {
                bound.push((v.clone(), Term::Sym(v)));
            }
        }
        let mut c = Converter::new(&self.defs, self.params);
        c.keep_params = true;
        c.term_with(bound, &lifted).map_err(stop)
    }

    /// 関数の呼び出し・微分・積分・極限の節の値（ほかの節は None）
    fn special(&self, e: &Expr, env: &[(String, Term)]) -> Option<R<Term>> {
        Some(match e {
            Expr::Apply { name, primes, args } => {
                let k = usize::from(*primes);
                let args = match args.iter().map(|a| self.term(a, env)).collect::<R<Vec<_>>>() {
                    Ok(a) => a,
                    Err(w) => return Some(Err(w)),
                };
                if self.opaque.contains(name) {
                    let mut order = vec![0; args.len()];
                    if k > 0 && args.len() != 1 {
                        return Some(Err(format!("{name}′ は、1 変数の関数に使ってください")));
                    }
                    order[0] = *primes;
                    return Some(Ok(self.fun(name, order, args)));
                }
                // 関数どうしの式 fg・f∘g・f+cg に付けた名前（L(fg)(x) の引数）
                if let (Some(Def::Value(e)), [_]) = (self.defs.get(name).cloned(), args.as_slice()) {
                    const X: &str = "#x";
                    if let Some(body) = self.at_point(&e, &Expr::Var(X.into())) {
                        return Some(self.applied(&[X.to_string()], &body, args, k));
                    }
                }
                let Some(Def::Function { args: letters, body }) = self.defs.get(name).cloned() else { return Some(Err(format!("関数 {} が決まっていません", crate::expand::screen_name(name)))) };
                // 点を 1 つ渡した u(X(t)) は、成分ごと
                let args = match args.as_slice() {
                    [one] if letters.len() > 1 => components(one).filter(|c| c.len() == letters.len()).unwrap_or(args),
                    _ => args,
                };
                if letters.len() != args.len() || k > 0 && args.len() != 1 {
                    return Some(Err(format!("{} の引数の数が違います", crate::expand::screen_name(name))));
                }
                self.applied(&letters, &body, args, k)
            }
            Expr::Binder { op, var, args, body } if op == "lim" => {
                let (to, side) = match args.as_slice() {
                    [a] => (a, 0),
                    [a, s] => (a, if s.is_minus_one() { -1 } else { 1 }),
                    _ => return Some(Err("極限の書き方が違います".into())),
                };
                if to.infinity_sign().is_some() {
                    return Some(Err("∞ での極限は、式のままでは計算できません".into()));
                }
                (|| {
                    let own = self.name("h");
                    let t = self.term(body, &with(env, var, Term::Sym(own.clone())))?;
                    let to = self.term(to, env)?;
                    self.limit(&t, &own, &to, side).or_else(|e| super::rate::leading(self, &t, &own, &to).ok_or(e))
                })()
            }
            Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => {
                if args.iter().any(|a| a.infinity_sign().is_some()) {
                    return Some(Err("端が ∞ の積分は、式のままでは計算できません".into()));
                }
                (|| {
                    let own = self.name("s");
                    let t = self.term(body, &with(env, var, Term::Sym(own.clone())))?;
                    self.integral(&t, &own, &self.term(&args[0], env)?, &self.term(&args[1], env)?)
                })()
            }
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let n = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(n)] if n.fract() == 0.0 && (0.0..=12.0).contains(n) => *n as usize,
                    _ => return Some(Err("微分の回数は、数で書いてください".into())),
                };
                (|| {
                    // 文字が値を持っている（(d/dx f)(2) の形）なら、文字のまま微分してから入れる
                    let own = self.name("d");
                    let now = env.iter().rev().find(|p| p.0 == *var).map_or_else(|| Term::Sym(var.clone()), |p| p.1.clone());
                    let t = self.term(body, &with(env, var, Term::Sym(own.clone())))?;
                    self.put(&self.diff_n(&t, &own, n)?, &own, &now)
                })()
            }
            Expr::Op { op, args } if op == "at" && args.len() % 2 == 1 && args.len() >= 3 => (|| {
                let mut inner = env.to_vec();
                let mut puts = Vec::new();
                for p in args[1..].chunks(2) {
                    let Expr::Var(v) = &p[0] else { return Err("点での値の書き方が違います".to_string()) };
                    let own = self.name("a");
                    inner = with(&inner, v, Term::Sym(own.clone()));
                    puts.push((own, self.term(&p[1], env)?));
                }
                let mut t = self.term(&args[0], &inner)?;
                for (n, v) in puts {
                    t = self.put(&t, &n, &v)?;
                }
                Ok(t)
            })(),
            _ => return None,
        })
    }

    /// 関数どうしの式 $fg$・$f\circ g$・$3f-g$ の、点 `x` での値の式。関数が 1 つも無ければ None
    fn at_point(&self, e: &Expr, x: &Expr) -> Option<Expr> {
        let function = |n: &String| self.opaque.contains(n) || matches!(self.defs.get(n), Some(Def::Function { args, .. }) if args.len() == 1);
        match e {
            Expr::Var(n) if function(n) => Some(Expr::Apply { name: n.clone(), primes: 0, args: vec![x.clone()] }),
            Expr::Prime { name, order } if function(name) => Some(Expr::Apply { name: name.clone(), primes: *order, args: vec![x.clone()] }),
            Expr::Op { op, args } if op == "compose" => args.iter().rev().try_fold(x.clone(), |x, f| self.at_point(f, &x)),
            Expr::Neg(a) => Some(Expr::Neg(Box::new(self.at_point(a, x)?))),
            Expr::Bin(op, a, b) => {
                let (p, q) = (self.at_point(a, x), self.at_point(b, x));
                if p.is_none() && q.is_none() {
                    return None;
                }
                let part = |p: Option<Expr>, e: &Expr| Box::new(p.unwrap_or_else(|| e.clone()));
                Some(Expr::Bin(*op, part(p, a), part(q, b)))
            }
            _ => None,
        }
    }

    /// 関数の本体に引数を入れた値（`k` 回微分してから）
    pub fn applied(&self, letters: &[String], body: &Expr, args: Vec<Term>, k: usize) -> R<Term> {
        // 本体は、引数を別の文字のまま計算してから入れる（途中の約分で消える点を、先に入れて 0/0 にしない）
        let own: Vec<String> = letters.iter().map(|_| self.name("p")).collect();
        let env: Vec<(String, Term)> = letters.iter().zip(&own).map(|(l, o)| (l.clone(), Term::Sym(o.clone()))).collect();
        let mut t = self.term(body, &env)?;
        if k > 0 {
            t = self.diff_n(&t, &own[0], k)?;
        }
        for (o, a) in own.iter().zip(&args) {
            t = self.put(&t, o, a)?;
        }
        Ok(t)
    }

    /// 印の関数に具体的な式を入れた値（反例を探すとき）。`pick` は (名前) → 引数 `#0, #1, …` の式
    fn concrete(&self, t: &Term, pick: &dyn Fn(&str, usize) -> Term) -> R<Term> {
        let mut out = t.clone();
        for (s, k) in self.marks_in(t).collect::<Vec<_>>() {
            let v = match k {
                Kind::Fun { name, order, at } => {
                    let mut f = pick(&name, at.len());
                    for (i, n) in order.iter().enumerate() {
                        for _ in 0..*n {
                            f = plain::diff(&f, &format!("#{i}")).map_err(stop)?;
                        }
                    }
                    for (i, a) in at.iter().enumerate() {
                        f = plain::subst(&f, &format!("#{i}"), &self.concrete(a, pick)?);
                    }
                    f
                }
                Kind::Int { var, body, lo, hi } => {
                    let c = |t: &Term| self.concrete(t, pick);
                    self.settled(&c(&body)?, &var, &c(&lo)?, &c(&hi)?)?
                }
            };
            out = plain::subst(&out, &s, &v);
        }
        Ok(out)
    }

    /// 式が恒等的に 0 か。0 でないときは、外れる例の文
    pub fn decide(&self, t: &Term) -> Verdict {
        // ベクトルは成分ごとに
        if let Some(v) = components(&self.tidy(t)) {
            let mut open = false;
            for c in &v {
                match self.decide(c) {
                    Verdict::True => {}
                    Verdict::Unknown => open = true,
                    no => return no,
                }
            }
            return if open { Verdict::Unknown } else { Verdict::True };
        }
        if self.zero(t) {
            return Verdict::True;
        }
        if !self.marked(t) {
            // 対数が実数にならない点（$\log_2p$ の $p=-\frac53$）は、反例にしない
            let mut inside = Vec::new();
            let natural = common(t);
            let t = &natural;
            vanish::logs(t, &mut inside);
            let real: Vec<Term> = inside.iter().filter(|u| !u.is_number()).map(|u| Term::Fn(crate::functions::Func::Ln, vec![u.clone()])).collect();
            return match vanish::decide(t, &Assumptions::new(), &real, self.params) {
                Zero::Always(_) => Verdict::True,
                Zero::Never(p, d) => Verdict::False(format!("{}左 − 右 = {}", if p.is_empty() { "どの点でも、".into() } else { at_text(&p) }, crate::critical::num_text(d))),
                // 差が純虚数（−2πi など）
                Zero::Unknown => match vanish::decide(&crate::exact::commands::expand(&mul(vec![Term::Atom(crate::exact::term::Atom::I), t.clone()])), &Assumptions::new(), &real, self.params) {
                    Zero::Never(p, d) => Verdict::False(format!("{}左 − 右 = {}i", if p.is_empty() { String::new() } else { at_text(&p) }, crate::critical::num_text(-d))),
                    _ if self.positive_logs(t, &inside) => {
                        self.positive.set(true);
                        Verdict::True
                    }
                    _ => Verdict::Unknown,
                },
            };
        }
        // 決まっていない関数に、簡単な式を入れてみる
        for kind in 0..4i64 {
            let pick = |name: &str, n: usize| simple_function(name, n, kind);
            let Ok(now) = self.concrete(t, &pick) else { continue };
            if let Zero::Never(p, d) = vanish::decide(&now, &Assumptions::new(), &[], self.params) {
                return Verdict::False(format!("{} のとき、{}左 − 右 = {}", self.example(t, &pick), at_text(&p), crate::critical::num_text(d)));
            }
        }
        Verdict::Unknown
    }

    /// 対数の中がどれも正の所では 0 か: 積でない中身を正の文字と置き、$\ln\frac{1-p}p=\ln(1-p)-\ln p$ と開いて比べる
    fn positive_logs(&self, t: &Term, inside: &[Term]) -> bool {
        let base: Vec<&Term> = inside.iter().filter(|u| !u.is_number() && !matches!(u, Term::Mul(_) | Term::Pow(..))).collect();
        if base.is_empty() {
            return false;
        }
        let name = |k: usize| format!("#log{k}");
        let a = base.iter().enumerate().fold(Assumptions::new(), |a, (k, _)| a.with(&name(k), crate::exact::assume::Props::POSITIVE));
        let letter = |u: &Term| base.iter().position(|b| *b == u).map_or_else(|| u.clone(), |k| Term::Sym(name(k).into()));
        let part = |u: &Term| match u {
            Term::Pow(b, e) => pow(letter(b), (**e).clone()),
            u => letter(u),
        };
        let open = |u: &Term| match u {
            Term::Mul(v) => mul(v.iter().map(part).collect()),
            u => part(u),
        };
        fn logs(t: &Term, by: &dyn Fn(&Term) -> Term) -> Term {
            let go = |t: &Term| logs(t, by);
            match t {
                Term::Add(v) => add(v.iter().map(go).collect()),
                Term::Mul(v) => mul(v.iter().map(go).collect()),
                Term::Pow(b, e) => pow(go(b), go(e)),
                Term::Fn(crate::functions::Func::Ln, v) if v.len() == 1 => by(&v[0]),
                t => t.clone(),
            }
        }
        let wide = logs(t, &|u| crate::exact::assume::expand_log(&Term::Fn(crate::functions::Func::Ln, vec![open(u)]), &a));
        // $\ln$ の文字を、値の文字に
        let plain = logs(&wide, &|u| match u {
            Term::Sym(n) if n.starts_with("#log") => Term::Sym(format!("#value{}", &n[4..]).into()),
            u => Term::Fn(crate::functions::Func::Ln, vec![u.clone()]),
        });
        self.zero(&plain)
    }

    /// 式に出てくる、決まっていない関数の名前と引数の数
    fn names_used(&self, t: &Term) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for (_, k) in self.marks_in(t) {
            let more = match k {
                Kind::Fun { name, at, .. } => {
                    let mut v = vec![(name, at.len())];
                    at.iter().for_each(|a| v.extend(self.names_used(a)));
                    v
                }
                Kind::Int { body, lo, hi, .. } => [body, lo, hi].iter().flat_map(|a| self.names_used(a)).collect(),
            };
            for m in more {
                if !out.contains(&m) {
                    out.push(m);
                }
            }
        }
        out.sort();
        out
    }

    /// 式の LaTeX。印は $p'(x)$・$\int_0^xp(t)\,dt$ の形に
    pub fn latex(&self, t: &Term) -> String {
        let mut s = latex::to_latex(t, &latex::Style { decimal: false, input: false });
        for (n, k) in self.marks_in(t).collect::<Vec<_>>() {
            let list = |v: &[Term]| v.iter().map(|a| self.latex(a)).collect::<Vec<_>>().join(",");
            let new = match k {
                Kind::Fun { name, order, at } => {
                    let f = super::show::name_latex(&name);
                    let total: u32 = order.iter().map(|o| u32::from(*o)).sum();
                    let head = match (order.len(), total) {
                        (_, 0) => f,
                        (1, 1..=3) => format!("{f}{}", "'".repeat(total as usize)),
                        (1, n) => format!("{f}^{{({n})}}"),
                        _ => {
                            // 引数の場所の名前: 文字 x・関数の値 x(t) はその字、ほかの式 2x・1 なら x, y, z
                            let place = |a: &Term| match a {
                                Term::Sym(_) => match self.marks_in(a).next() {
                                    Some((_, Kind::Fun { name, order, .. })) if order.iter().all(|o| *o == 0) => Some(super::show::name_latex(&name)),
                                    Some(_) => None,
                                    None => Some(self.latex(a)),
                                },
                                _ => None,
                            };
                            let letters: Vec<String> = match at.iter().map(place).collect::<Option<Vec<_>>>() {
                                Some(v) if (1..v.len()).all(|k| !v[..k].contains(&v[k])) => v,
                                _ if at.len() <= 3 => ["x", "y", "z"].iter().take(at.len()).map(|v| v.to_string()).collect(),
                                _ => at.iter().map(|a| self.latex(a)).collect(),
                            };
                            let by: String = order.iter().zip(&letters).map(|(o, l)| l.repeat(usize::from(*o))).collect();
                            format!("{f}_{{{by}}}")
                        }
                    };
                    format!("{head}\\left({}\\right)", list(&at))
                }
                Kind::Int { var, body, lo, hi } => {
                    // 内側から t, s, r（入れ子の積分で、同じ文字を 2 度使わない）
                    let deep: usize = var.trim_start_matches("#t").parse().unwrap_or(1);
                    let v = ["t", "s", "r", "q"].into_iter().skip(deep - 1).find(|v| !self.moves(&body, v)).unwrap_or("t");
                    let body = self.put(&body, &var, &Term::Sym(v.into())).unwrap_or(body);
                    let sum = matches!(body, Term::Add(_));
                    let b = self.latex(&body);
                    format!("\\int_{{{}}}^{{{}}}{}\\,d{v}", self.latex(&lo), self.latex(&hi), if sum { format!("\\left({b}\\right)") } else { b })
                }
            };
            s = s.replace(&n, &new);
        }
        s.replace(BELOW, "-\\infty").replace(ABOVE, "\\infty")
    }

    /// 印の無い式の、計算エンジンの文
    pub fn engine(&self, t: &Term) -> Option<String> {
        (!self.marked(t)).then(|| latex::to_engine(t))
    }

    /// 決まっていない関数 `name` の $k$ 階の微分の値の印の名前（汎関数の微分で、$u,u',\dots$ で微分するとき）
    pub fn slots(&self, t: &Term, name: &str) -> Vec<(usize, String)> {
        self.marks_in(t).filter_map(|(s, k)| match k {
            Kind::Fun { name: n, order, .. } if n == name && order.len() == 1 => Some((usize::from(order[0]), s)),
            _ => None,
        }).collect()
    }

    /// 文字 `v` の入った、折れ目・段のある関数（$\lvert u+vh\rvert$ など）があるか（積分の中も）
    pub fn bent(&self, t: &Term, v: &str) -> bool {
        use crate::functions::Func;
        let own = match t {
            Term::Fn(f, a) => {
                let whole = matches!(f, Func::Sin | Func::Cos | Func::Tan | Func::Exp | Func::Ln | Func::Sqrt | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh | Func::Asin | Func::Acos);
                a.iter().any(|a| self.bent(a, v)) || !whole && a.iter().any(|a| self.moves(a, v))
            }
            Term::Add(a) | Term::Mul(a) | Term::Tuple(a) => a.iter().any(|a| self.bent(a, v)),
            Term::Pow(a, b) => self.bent(a, v) || self.bent(b, v),
            Term::Num(_) | Term::Atom(_) => false,
            Term::Sym(n) => match self.of(n) {
                Some(Kind::Int { body, lo, hi, .. }) => [body, lo, hi].iter().any(|a| self.bent(a, v)),
                Some(Kind::Fun { at, .. }) => at.iter().any(|a| self.bent(a, v)),
                None => false,
            },
            _ => self.moves(t, v),
        };
        own
    }

    /// $v=0$ の `side` の側（±1）での、1 次までの近似が同じ、折れ目の無い式: $u(0)=0$ の $\lvert u\rvert$ を $\pm v\lvert u'(0)\rvert$ に。
    /// ほかの $\lvert u\rvert$ は、$u(0)\ne0$ なので（積分の中なら、ほとんどの点で）そのまま微分できる
    pub fn sided(&self, t: &Term, v: &str, side: i32) -> R<Term> {
        use crate::functions::Func;
        if !self.bent(t, v) {
            return Ok(t.clone());
        }
        let all = |a: &[Term]| a.iter().map(|a| self.sided(a, v, side)).collect::<R<Vec<_>>>();
        Ok(match t {
            Term::Fn(Func::Abs, a) if a.len() == 1 => {
                let inner = self.sided(&a[0], v, side)?;
                let at = self.settle(&self.put(&inner, v, &Term::zero())?)?;
                match self.decide(&at) {
                    Verdict::True => {
                        let slope = self.settle(&self.put(&self.diff(&inner, v)?, v, &Term::zero())?)?;
                        mul(vec![Term::int(i64::from(side)), Term::Sym(v.into()), crate::exact::term::call(Func::Abs, vec![slope])])
                    }
                    Verdict::False(_) => crate::exact::term::call(Func::Abs, vec![inner]),
                    Verdict::Unknown => return Err("絶対値の中が 0 かどうかを決められないので、微分できるか分かりません".into()),
                }
            }
            Term::Add(a) => add(all(a)?),
            Term::Mul(a) => mul(all(a)?),
            Term::Pow(a, b) => pow(self.sided(a, v, side)?, self.sided(b, v, side)?),
            Term::Fn(f, a) if !a.iter().any(|a| self.moves(a, v)) || a.iter().any(|a| self.bent(a, v)) => crate::exact::term::call(*f, all(a)?),
            Term::Sym(n) => match self.of(n) {
                Some(Kind::Int { var, body, lo, hi }) if !self.bent(&lo, v) && !self.bent(&hi, v) => self.formal(&self.sided(&body, v, side)?, &var, &lo, &hi)?,
                _ => return Err("折れ目のある関数の入ったこの式の微分は、まだ計算できません".into()),
            },
            _ => return Err("折れ目・段のある関数の微分は、絶対値だけ計算できます".into()),
        })
    }

    /// 多項式・指数関数・三角関数だけの式か（積分の中も）。決まっていない関数が小さければ、2 次より先の項はその 2 乗より小さい
    pub fn calm(&self, t: &Term) -> bool {
        smooth(t) && whole_powers(t) && self.marks_in(t).all(|(_, k)| match k {
            Kind::Int { body, lo, hi, .. } => [body, lo, hi].iter().all(|a| self.calm(a)),
            Kind::Fun { at, .. } => at.iter().all(|a| self.calm(a)),
        })
    }

    pub fn partial(&self, t: &Term, mark: &str) -> R<Term> {
        plain::diff(t, mark).map_err(stop)
    }
}

/// 指数関数の積 $e^ae^{-b}$ を 1 つ $e^{a-b}$ にし、指数を展開する（正規分布どうしの比など）
pub(super) fn fused(t: &Term) -> Term {
    use crate::exact::term::Atom;
    let base = |b: &Term| matches!(b, Term::Atom(Atom::E));
    match t {
        Term::Mul(v) => {
            let (mut e, mut rest) = (Vec::new(), Vec::new());
            for f in v {
                match f {
                    Term::Pow(b, q) if base(b) => e.push((**q).clone()),
                    // (c e^q)^(−1) の中の指数も
                    Term::Pow(b, k) if k.as_rat().and_then(num::as_int).is_some() => match &**b {
                        Term::Mul(inner) => {
                            for g in inner {
                                match g {
                                    Term::Pow(b, q) if base(b) => e.push(mul(vec![(**k).clone(), (**q).clone()])),
                                    g => rest.push(pow(g.clone(), (**k).clone())),
                                }
                            }
                        }
                        _ => rest.push(fused(f)),
                    },
                    f => rest.push(fused(f)),
                }
            }
            if !e.is_empty() {
                rest.push(pow(Term::Atom(Atom::E), commands::expand(&add(e))));
            }
            mul(rest)
        }
        Term::Add(v) => add(v.iter().map(fused).collect()),
        Term::Pow(b, q) if base(b) => pow((**b).clone(), commands::expand(q)),
        _ => t.clone(),
    }
}

/// 文字の入った累乗が、0 以上の整数乗か、数の累乗だけか
fn whole_powers(t: &Term) -> bool {
    match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().all(whole_powers),
        Term::Pow(b, e) => whole_powers(b) && whole_powers(e) && (b.is_number() || e.as_rat().and_then(num::as_int).is_some_and(|k| k >= num::Int::ZERO)),
        _ => true,
    }
}

/// 値がベクトルの式（ベクトルの定数倍と和）の成分。ベクトルが無ければ None
pub(super) fn components(t: &Term) -> Option<Vec<Term>> {
    match t {
        Term::Tuple(v) => Some(v.clone()),
        Term::Add(v) => {
            let all = v.iter().map(components).collect::<Option<Vec<_>>>()?;
            let n = all.first()?.len();
            all.iter().all(|c| c.len() == n).then(|| (0..n).map(|k| add(all.iter().map(|c| c[k].clone()).collect())).collect())
        }
        Term::Mul(v) => {
            let at: Vec<usize> = (0..v.len()).filter(|k| components(&v[*k]).is_some()).collect();
            let [k] = at[..] else { return None };
            let rest: Vec<Term> = v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| f.clone()).collect();
            Some(components(&v[k])?.into_iter().map(|c| mul(rest.iter().cloned().chain([c]).collect())).collect())
        }
        _ => None,
    }
}

/// 反例を探すときに入れる、引数 `#0, #1, …` の簡単な式
fn simple_function(name: &str, n: usize, kind: i64) -> Term {
    let seed = name.bytes().map(i64::from).sum::<i64>() % 3;
    let x = |i: usize| Term::Sym(format!("#{i}"));
    let sum = add((0..n).map(|i| mul(vec![Term::int(i as i64 + 1), x(i)])).collect());
    let k = Term::int(1 + kind.min(1) * seed);
    match kind {
        0 => add(vec![sum, Term::one()]),
        1 => add(vec![mul(vec![sum.clone(), sum.clone()]), sum, k]),
        2 => add(vec![pow(sum, Term::int(3)), Term::int(2)]),
        _ => pow(Term::Atom(crate::exact::term::Atom::E), sum),
    }
}

pub(super) enum Verdict {
    True,
    /// 外れる例
    False(String),
    Unknown,
}

fn at_text(p: &[(String, Term)]) -> String {
    if p.is_empty() { String::new() } else { format!("{} で ", vanish::point_text(p)) }
}

fn with(env: &[(String, Term)], v: &str, t: Term) -> Vec<(String, Term)> {
    env.iter().filter(|p| p.0 != v).cloned().chain([(v.to_string(), t)]).collect()
}

/// 折れ目・段・根号の無い式か（$h=0$ のまわりで何回でも微分できる）。根号と割り算は、$h$ を入れて 0 でなければよいので、呼ぶ側の代入で見る
fn smooth(t: &Term) -> bool {
    use crate::functions::Func;
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(smooth),
        Term::Pow(b, e) => smooth(b) && smooth(e) && (e.as_rat().and_then(num::as_int).is_some() || b.is_number()),
        Term::Fn(f, v) => matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh) && v.iter().all(smooth),
        _ => false,
    }
}
