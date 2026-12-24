//! 内積と随伴: $\langle Tf,g\rangle=\langle f,Ug\rangle$・$\langle S(a),b\rangle=\langle a,T(b)\rangle$ を、決まっていない $f,g$・$a,b$ のまま確かめる。
//!
//! - 数列: 帯の行列を転置して、片方の作用素を全部もう片方へ移し、数列の等式にする
//! - 関数（多項式の重みの $\int_a^bfg\,w\,dx$）: 部分積分で $f$ の微分を全部 $g$ へ移す。残る形 $\int\varphi\cdot Lg$・端の値の積・1 つの関数だけの
//!   積分は 1 通りなので、係数が全部消えれば「真」
//! - 「偽」は、多項式・1 つの項だけ 1 の数列を入れて、値が違ったときだけ

use std::collections::BTreeMap;

use crate::exact::num::Rat;
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};

use super::coef::{power, whole};
use super::fun::{self, Fun, Halt, Key};
use super::read::{function, halt, said, Kind, Scope, Val, World, R};
use super::seq::{Seq, Verdict};
use super::{say, Judged, Out, Shown};

/// 内積の決まりの行の名前（`textbook/quantities.rs` と同じ）
const INNER: &str = "inner";

/// 関数の内積の決まり: 2 つの文字・動く文字・両端・中身
#[derive(Debug, Clone)]
pub(super) struct Rule {
    names: [String; 2],
    var: String,
    ends: [Expr; 2],
    body: Expr,
}

impl Rule {
    pub(super) fn var(&self) -> &str {
        &self.var
    }

    pub(super) fn is_var(&self, v: &str) -> bool {
        self.var == v
    }
}

/// 関数の双線型の式の、1 通りの形
#[derive(Debug, Clone, Default, PartialEq)]
struct Form(BTreeMap<Piece, Rat>);

/// 式の 1 つの項
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Piece {
    /// $\int x^i\varphi(x)\,\psi^{(s)}(x)\,dx$
    Both(i64, i64),
    /// 片方の値 × もう片方の値（微分の階数と点）
    Points((i64, Rat), (i64, Rat)),
    /// $\int x^i\varphi\,dx$ × もう片方の値（`true` なら、左の関数の積分）
    Mixed(bool, i64, (i64, Rat)),
}

impl Form {
    fn put(&mut self, p: Piece, c: Rat) {
        let v = self.0.remove(&p).unwrap_or(Rat::ZERO) + c;
        if !v.is_zero() {
            self.0.insert(p, v);
        }
    }

    fn add(&mut self, o: &Form, c: &Rat) {
        o.0.iter().for_each(|(p, v)| self.put(p.clone(), v * c));
    }
}

/// 1 つの関数の項 $x^i\varphi^{(r)}(x)$ か、値 $\varphi^{(r)}(\beta)$
type Factor = (i64, Option<Rat>);

struct Domain {
    lo: Rat,
    hi: Rat,
}

impl Domain {
    /// $c\int x^i\varphi^{(r)}\psi^{(s)}$（点を持つ側は外に出る値）
    fn product(&self, out: &mut Form, i: i64, a: Factor, b: Factor, c: Rat) -> Option<()> {
        match (a, b) {
            ((r, Some(p)), (s, Some(q))) => {
                let v = (power(&self.hi, i + 1)? - power(&self.lo, i + 1)?) / whole(i + 1);
                self.points(out, (r, p), (s, q), c * v);
            }
            ((r, Some(p)), (s, None)) => self.moment(out, false, i, s, (r, p), c)?,
            ((r, None), (s, Some(q))) => self.moment(out, true, i, r, (s, q), c)?,
            ((0, None), (s, None)) => out.put(Piece::Both(i, s), c),
            ((r, None), (s, None)) => {
                // ∫ xⁱ φ⁽ʳ⁾ ψ⁽ˢ⁾ = [xⁱ φ⁽ʳ⁻¹⁾ ψ⁽ˢ⁾] − ∫ φ⁽ʳ⁻¹⁾ (i xⁱ⁻¹ ψ⁽ˢ⁾ + xⁱ ψ⁽ˢ⁺¹⁾)
                self.points(out, (r - 1, self.hi.clone()), (s, self.hi.clone()), &c * power(&self.hi, i)?);
                self.points(out, (r - 1, self.lo.clone()), (s, self.lo.clone()), -&c * power(&self.lo, i)?);
                if i > 0 {
                    self.product(out, i - 1, (r - 1, None), (s, None), -&c * whole(i))?;
                }
                self.product(out, i, (r - 1, None), (s + 1, None), -c)?;
            }
        }
        Some(())
    }

    fn points(&self, out: &mut Form, a: (i64, Rat), b: (i64, Rat), c: Rat) {
        out.put(Piece::Points(a, b), c);
    }

    /// $c\,v\int x^i\varphi^{(r)}$（`left` なら φ は左の関数、v はもう片方の値）
    fn moment(&self, out: &mut Form, left: bool, i: i64, r: i64, v: (i64, Rat), c: Rat) -> Option<()> {
        if r == 0 {
            out.put(Piece::Mixed(left, i, v), c);
            return Some(());
        }
        for (e, s) in [(&self.hi, Rat::ONE), (&self.lo, -Rat::ONE)] {
            let w = &c * &s * power(e, i)?;
            let own = (r - 1, e.clone());
            if left { self.points(out, own, v.clone(), w) } else { self.points(out, v.clone(), own, w) }
        }
        if i > 0 {
            self.moment(out, left, i - 1, r - 1, v, -c * whole(i))?;
        }
        Some(())
    }
}

/// 式の中の内積ごとの値を足した、行の片側
enum Side {
    /// 関数: 決まっていない 2 つの関数の双線型の式（元の内積の並び）
    Fun(Vec<(Rat, Fun, Fun)>),
    /// 数列: $\langle a,s\rangle$ の s
    Seq(Seq),
}

impl World<'_> {
    /// `@dot(f,g)=@int(x,0,1)(f(x)g(x))`
    pub(super) fn pairing(&self) -> Option<Rule> {
        self.lines.iter().find_map(|l| {
            let s = Scan::new(l)?;
            let (Tok::Op(o), Tok::LParen) = (s.tok(0)?, s.tok(1)?) else { return None };
            let end = s.close(1).filter(|_| o == "dot")?;
            let args = s.arguments(1, end);
            let [a, b] = args.as_slice() else { return None };
            let names = [crate::views::unwritten(a), crate::views::unwritten(b)];
            if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) || names[0] == names[1] {
                return None;
            }
            let Expr::Binder { op, var, args, body } = self.expr(&s.from(end + 2), &names)? else { return None };
            let [lo, hi] = <[Expr; 2]>::try_from(args).ok()?;
            if op == "int" {
                self.used.borrow_mut().insert(INNER.into());
            }
            (op == "int").then_some(Rule { names, var, ends: [lo, hi], body: *body })
        })
    }

    /// 数列の内積の決まりの行があれば、$\sum a_nb_n$（番号は初めから）か
    pub(super) fn plain_sum(&self) -> Result<(), String> {
        for l in &self.lines {
            let Some((names, var, from, body)) = self.sum_rule(l) else { continue };
            let env = names.clone().map(|n| Seq::generic(&n, self.start));
            let body = body.substitute(&|v| (v == var).then(|| Expr::Var("n".into())));
            let own = self.row_sequence(&body).map_err(said)?;
            let want = env[0].zip(&env[1], &|x, y| crate::exact::term::mul(vec![x, y]))?;
            self.letters.borrow_mut().clear();
            if from != self.start || own != want {
                return Err("重みの付いた数列の内積は、まだ計算できません（⟨a, b⟩ = Σ aₙbₙ だけ）".into());
            }
        }
        Ok(())
    }

    /// `@dot(a,b)=@sum(n,1,∞) a_(n)b_(n)`
    fn sum_rule(&self, line: &str) -> Option<([String; 2], String, i64, Expr)> {
        let s = Scan::new(line)?;
        let (Tok::Op(o), Tok::LParen) = (s.tok(0)?, s.tok(1)?) else { return None };
        let end = s.close(1).filter(|_| o == "dot")?;
        let args = s.arguments(1, end);
        let [a, b] = args.as_slice() else { return None };
        let names = [crate::views::unwritten(a), crate::views::unwritten(b)];
        if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) || names[0] == names[1] {
            return None;
        }
        let Expr::Binder { op, var, args, body } = self.expr(&s.from(end + 2), &[])? else { return None };
        let (Some(Expr::Num(from)), Some(1)) = (args.first(), args.get(1).and_then(Expr::infinity_sign)) else { return None };
        (op == "sum").then_some((names, var, *from as i64, *body))
    }

    /// 数列の内積の決まりの行の説明
    pub(super) fn sum_row(&self, line: &str) -> Option<Out> {
        let (names, ..) = self.sum_rule(line)?;
        let [a, b] = names.map(|n| crate::expand::screen_name(&n));
        Some(Out::Shown(Shown { kind: format!("数列の内積の決まり。⟨S({a}), {b}⟩ = ⟨{a}, T({b})⟩ のように使います"), defines: Some(INNER.into()), ..Shown::default() }))
    }

    /// 決まっていない数列・関数の内積の等式。受けなければ None
    pub(super) fn paired(&self, line: &str) -> Result<Option<Out>, String> {
        if !line.contains("@dot(") {
            return Ok(None);
        }
        let kinds = self.operators(line);
        let Some(kind) = kinds.first().copied() else { return Ok(None) };
        let Some((exprs, rels)) = self.chain(line, &self.unknowns(line)) else { return Ok(None) };
        let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return Ok(None) };
        let rule = self.pairing();
        if kind == Kind::Seq {
            self.plain_sum()?;
        }
        let judged = match kind {
            Kind::Seq => {
                let (Side::Seq(a), Side::Seq(b)) = (self.side(l, kind, None).map_err(said)?, self.side(r, kind, None).map_err(said)?) else { return Ok(None) };
                match a.same(&b)? {
                    Verdict::True => Judged::True("左の作用素を右へ移すと、同じ数列になる（有限個の項だけが 0 でないどの数列でも。係数が有界なら ℓ² の全部でも）".into()),
                    Verdict::False { at, example, .. } => {
                        // 移した側の数列が at 番目で違う: もう片方は、at 番目だけ 1 の数列
                        let names: Vec<String> = self.letters.borrow().iter().cloned().collect();
                        let other = names.iter().find(|n| !example.iter().any(|e| e.0 == **n)).cloned().unwrap_or_default();
                        let mut all = example;
                        all.push((other, BTreeMap::from([(at, Rat::ONE)])));
                        all.sort_by(|a, b| a.0.cmp(&b.0));
                        Judged::False(say::unequal(&all, a.start))
                    }
                    Verdict::Unknown => Judged::Unknown,
                }
            }
            Kind::Fun => {
                let Some(rule) = rule else { return Err("関数の内積の決まりがありません（⟨f, g⟩ = ∫₀¹ f(x)g(x) dx の行を足してください）".into()) };
                let (Side::Fun(a), Side::Fun(b)) = (self.side(l, kind, Some(&rule)).map_err(said)?, self.side(r, kind, Some(&rule)).map_err(said)?) else { return Ok(None) };
                self.functions(&rule, &a, &b).map_err(said)?
            }
        };
        let kind = match judged {
            Judged::True(t) => format!("成り立つ（真）。{t}"),
            Judged::False(t) => format!("成り立たない（偽）。{t}"),
            Judged::Unknown => "真か偽か、この方法では決められません".into(),
        };
        Ok(Some(Out::Shown(Shown { kind, ..Shown::default() })))
    }

    fn side(&self, e: &Expr, kind: Kind, rule: Option<&Rule>) -> R<Side> {
        let again = |e: &Expr| self.side(e, kind, rule);
        match e {
            Expr::Op { op, args } if op == "dot" && args.len() == 2 => {
                let var = rule.map(|r| r.var.as_str());
                let scope = Scope { var, open: true, ..Scope::new(kind) };
                let (a, b) = (self.value(&args[0], &scope)?, self.value(&args[1], &scope)?);
                match (a, b) {
                    (Val::Seq(a), Val::Seq(b)) => {
                        // 名前の順で、初めの文字の側から全部移す
                        let (a, b) = if a.names() <= b.names() { (a, b) } else { (b, a) };
                        let names: Vec<String> = a.names().into_iter().collect();
                        let ([n], false) = (names.as_slice(), a.names() == b.names()) else { return halt("内積の両側は、違う文字の数列 1 つずつにしてください") };
                        let t = a.banded(n).and_then(|m| m.transpose()).ok_or(Halt::Text("この作用素は、内積の右へ移せません".into()))?;
                        Ok(Side::Seq(t.put("b", &b)?))
                    }
                    (a @ (Val::Num(_) | Val::Fun(_)), b @ (Val::Num(_) | Val::Fun(_))) if kind == Kind::Fun => Ok(Side::Fun(vec![(Rat::ONE, function(&a)?, function(&b)?)])),
                    _ => halt("内積の両側は、数列か関数にしてください"),
                }
            }
            Expr::Neg(a) => scaled(again(a)?, &-Rat::ONE),
            Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
                let sign = if *o == BinOp::Sub { -Rat::ONE } else { Rat::ONE };
                match (again(a)?, scaled(again(b)?, &sign)?) {
                    (Side::Seq(a), Side::Seq(b)) => Ok(Side::Seq(a.zip(&b, &|x, y| crate::exact::term::add(vec![x, y]))?)),
                    (Side::Fun(mut a), Side::Fun(b)) => {
                        a.extend(b);
                        Ok(Side::Fun(a))
                    }
                    _ => halt("数列と関数の内積は足せません"),
                }
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let number = |e: &Expr| if let Ok(Val::Num(t)) = self.value(e, &Scope::new(kind)) { t.as_rat().cloned() } else { None };
                match (number(a), number(b)) {
                    (Some(c), None) => scaled(again(b)?, &c),
                    (None, Some(c)) => scaled(again(a)?, &c),
                    _ => halt("内積の式は、⟨Tf, g⟩ = ⟨f, Ug⟩ の形にしてください"),
                }
            }
            _ => halt("内積の式は、⟨Tf, g⟩ = ⟨f, Ug⟩ の形にしてください"),
        }
    }

    fn end(&self, e: &Expr) -> R<Term> {
        match self.value(e, &Scope::new(Kind::Fun))? {
            Val::Num(t) => Ok(t),
            v => Ok(function(&v)?.rest),
        }
    }

    /// 内積の中身を、2 つの関数の値で
    fn body(&self, rule: &Rule, f: &Fun, g: &Fun) -> R<Fun> {
        let given = BTreeMap::from([(rule.names[0].clone(), f.clone()), (rule.names[1].clone(), g.clone())]);
        self.value(&rule.body, &Scope { var: Some(&rule.var), given: &given, ..Scope::new(Kind::Fun) }).and_then(|v| function(&v))
    }

    /// 決まった 2 つの関数の内積の値
    pub(super) fn product_value(&self, rule: &Rule, f: &Fun, g: &Fun) -> R<Term> {
        let v = self.body(rule, f, g)?.integral(&self.end(&rule.ends[0])?, &self.end(&rule.ends[1])?)?;
        if v.parts.is_empty() { Ok(v.rest) } else { Err(Halt::Curved) }
    }

    fn functions(&self, rule: &Rule, a: &[(Rat, Fun, Fun)], b: &[(Rat, Fun, Fun)]) -> R<Judged> {
        let (lo, hi) = (self.end(&rule.ends[0])?, self.end(&rule.ends[1])?);
        let names: Vec<String> = a.iter().chain(b).flat_map(|(_, f, g)| f.names().into_iter().chain(g.names())).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        let sum = |v: &[(Rat, Fun, Fun)], at: &[(String, crate::exact::poly::Poly)]| -> R<Fun> {
            let mut out = Fun::of(Term::zero());
            for (c, f, g) in v {
                let fill = |f: &Fun| at.iter().try_fold(f.clone(), |f, (n, p)| f.given(n, &Fun::poly(p)));
                out = out.add(&self.body(rule, &fill(f)?, &fill(g)?)?.integral(&lo, &hi)?.scale(c)?)?;
            }
            Ok(out)
        };
        if let Some(m) = fun::counterexample(&names, &|at| Ok((sum(a, at)?, sum(b, at)?))) {
            return Ok(Judged::False(say::missed(&m, &rule.var)));
        }
        let (Some(lo), Some(hi), [first, _]) = (lo.as_rat(), hi.as_rat(), names.as_slice()) else { return Ok(Judged::Unknown) };
        // 重み: 中身に 1, 1 を入れたもの（f(x)·g(x)·w(x) の形か、2 通りの値で確かめる）
        let one = Fun::of(Term::one());
        let w = self.body(rule, &one, &one)?;
        let Some(weight) = w.as_poly() else { return Ok(Judged::Unknown) };
        let probe = |p: Term, q: Term| -> R<bool> {
            let v = self.body(rule, &Fun::of(p.clone()), &Fun::of(q.clone()))?;
            let want = crate::exact::commands::expand(&crate::exact::term::mul(vec![w.rest.clone(), p, q]));
            Ok(crate::exact::commands::expand(&v.rest) == want)
        };
        let x2 = crate::exact::term::pow(fun::x(), Term::int(2));
        if !probe(fun::x(), x2.clone())? || !probe(x2, crate::exact::term::pow(fun::x(), Term::int(5)))? {
            return Ok(Judged::Unknown);
        }
        let mut total = Form::default();
        let level = a.iter().chain(b).flat_map(|(_, f, g)| f.parts.keys().chain(g.parts.keys())).map(|k| k.j).min().unwrap_or(0).min(0);
        let domain = Domain { lo: lo.clone(), hi: hi.clone() };
        for (side, sign) in [(a, Rat::ONE), (b, -Rat::ONE)] {
            for (c, f, g) in side {
                let (f, g) = if f.names().contains(first) { (f, g) } else { (g, f) };
                if !f.rest.is_zero() || !g.rest.is_zero() || !f.linear() || !g.linear() {
                    return Ok(Judged::Unknown);
                }
                let c = c * &sign;
                for ((k, u), (l, v)) in f.parts.iter().flat_map(|p| g.parts.iter().map(move |q| (p, q))) {
                    let factor = |k: &Key| -> Option<Factor> {
                        if k.a.is_zero() {
                            return Some((k.j - level, Some(k.b.clone())));
                        }
                        (k.a == Rat::ONE && k.b.is_zero()).then_some((k.j - level, None))
                    };
                    let (Some(p), Some(q)) = (factor(k), factor(l)) else { return Ok(Judged::Unknown) };
                    for (d, e) in weight.0.iter().enumerate().filter(|(_, e)| !e.is_zero()) {
                        let mut own = Form::default();
                        if domain.product(&mut own, k.i + l.i + d as i64, p.clone(), q.clone(), u * v * e).is_none() {
                            return Ok(Judged::Unknown);
                        }
                        total.add(&own, &c);
                    }
                }
            }
        }
        // 0 からの積分は、0 で 0
        total.0.retain(|p, _| {
            let gone = |(r, at): &(i64, Rat)| at.is_zero() && *r < -level;
            !match p {
                Piece::Points(a, b) => gone(a) || gone(b),
                Piece::Mixed(_, _, v) => gone(v),
                _ => false,
            }
        });
        let shown = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ");
        Ok(if total.0.is_empty() { Judged::True(format!("どの多項式 {shown} でも（微分できる関数でも）、部分積分で左右が同じ式になる")) } else { Judged::Unknown })
    }
}

fn scaled(s: Side, c: &Rat) -> R<Side> {
    Ok(match s {
        Side::Seq(s) => Side::Seq(s.map(&|t| crate::exact::term::mul(vec![Term::Num(c.clone()), t]))),
        Side::Fun(v) => Side::Fun(v.into_iter().map(|(d, f, g)| (d * c, f, g)).collect()),
    })
}
