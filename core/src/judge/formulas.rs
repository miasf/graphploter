//! 範囲つきの文字の恒等式を、式の計算で示す: $\forall a,b>0\ \ln(ab)=\ln a+\ln b$・$\forall x\in[-1,1]\ \arcsin x+\arccos x=\frac\pi2$・
//! $\forall x\in(-\frac\pi2,\frac\pi2)\ 1+\tan^2x=\frac1{\cos^2x}$。三角関数の 1 次の和の上下（$\sin x+\cos x\le\sqrt2$）は振幅で。
//!
//! 真と言うのは、範囲のどこでも両辺に値があると示せて（対数の中は正・分母は 0 でない・$\arcsin$ の中は $[-1,1]$）、
//! 規則で開いた両辺の差が式の計算だけで 0 になるとき。偽と言うのは、範囲の中の分数の点で両辺の値がはっきり違うとき。
//! [`super::decide`] がほかの道で決められなかった文だけに使う

use super::{Answer, Params};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;

/// 動く文字と範囲
struct Letter {
    name: String,
    range: Option<SetE>,
    /// 下の端の値と、そこが開いているか
    low: (f64, bool),
    high: (f64, bool),
}

struct Page<'a> {
    letters: Vec<Letter>,
    params: &'a Params,
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    // 積分などを開いたときの注を、行に残さない
    crate::expand::isolated(|| judged(f, params))
}

fn judged(f: &Formula, params: &Params) -> Option<Answer> {
    let (mut letters, mut at): (Vec<Letter>, _) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        let end = |e: &Expr| value(e, params).filter(|v| v.im == 0.0).map(|v| v.re);
        let (low, high) = match range.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => ((f64::NEG_INFINITY, true), (f64::INFINITY, true)),
            Some(SetE::Interval { lo, hi, lo_open, hi_open }) => ((edge(lo).or_else(|| end(lo))?, *lo_open), (edge(hi).or_else(|| end(hi))?, *hi_open)),
            _ => return None,
        };
        if letters.iter().any(|l| l.name == *var) {
            return None;
        }
        letters.push(Letter { name: var.clone(), range: range.as_deref().cloned(), low, high });
        at = body;
    }
    let Formula::Chain(c) = at else { return None };
    if letters.is_empty() || letters.len() > 4 || !c.exprs.iter().all(super::literal::faithful) {
        return None;
    }
    let page = Page { letters, params };
    let sides: Vec<Expr> = c.exprs.iter().map(|e| crate::expand::expand(e, params).ok()).collect::<Option<_>>()?;
    let mut names = Vec::new();
    sides.iter().for_each(|e| e.collect_vars(&mut names));
    if !names.iter().all(|n| params.contains_key(n) || page.letters.iter().any(|l| l.name == *n)) {
        return None;
    }
    if c.rels.iter().all(|r| *r == Rel::Eq) {
        return page.identity(&sides);
    }
    let all = c.rels.iter().zip(sides.windows(2)).all(|(r, p)| match r {
        Rel::Le => page.bounded(&p[0], &p[1], false),
        Rel::Lt => page.bounded(&p[0], &p[1], true),
        Rel::Ge => page.bounded(&p[1], &p[0], false),
        Rel::Gt => page.bounded(&p[1], &p[0], true),
        Rel::Eq => false,
    });
    all.then(|| Answer::Known(true, Vec::new()))
}

fn edge(e: &Expr) -> Option<f64> {
    let far = |e: &Expr| matches!(e, Expr::Num(v) if *v == f64::INFINITY);
    match e {
        e if far(e) => Some(f64::INFINITY),
        Expr::Neg(a) if far(a) => Some(f64::NEG_INFINITY),
        Expr::Num(v) => Some(*v),
        _ => None,
    }
}

fn value(e: &Expr, params: &Params) -> Option<C> {
    let p = crate::eval::Program::compile_with(e, &[], params).ok()?;
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
}

fn op(o: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(o, Box::new(a), Box::new(b))
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

fn is_e(e: &Expr) -> bool {
    matches!(e, Expr::Const(Constant::E))
}

impl Page<'_> {
    fn letter(&self, n: &str) -> Option<&Letter> {
        self.letters.iter().find(|l| l.name == n)
    }

    /// 範囲の全部で成り立つか、ほかの道に問う
    fn everywhere(&self, small: Expr, rel: Rel, big: Expr) -> bool {
        self.ask(Formula::Chain(Chain { exprs: vec![small, big], rels: vec![rel], pos: vec![0, 0] }))
    }

    fn ask(&self, body: Formula) -> bool {
        let f = self.letters.iter().rev().fold(body, |body, l| Formula::Quant { exists: false, var: l.name.clone(), range: l.range.clone().map(Box::new), body: Box::new(body) });
        super::truth(&f, self.params) == Some(true)
    }

    fn fixed(&self, e: &Expr) -> bool {
        !self.letters.iter().any(|l| e.uses_var(&l.name))
    }

    /// 形だけで正と分かるか（`strict` でなければ 0 以上）
    fn sized(&self, e: &Expr, strict: bool) -> bool {
        if self.fixed(e) {
            return value(e, self.params).is_some_and(|v| v.im == 0.0 && if strict { v.re > 0.0 } else { v.re >= 0.0 });
        }
        let go = |e: &Expr| self.sized(e, strict);
        match e {
            Expr::Var(n) => self.letter(n).is_some_and(|l| l.low.0 > 0.0 || l.low.0 == 0.0 && (l.low.1 || !strict)),
            Expr::Bin(BinOp::Add, a, b) => self.sized(a, false) && go(b) || go(a) && self.sized(b, false),
            Expr::Bin(BinOp::Mul, a, b) => go(a) && go(b),
            Expr::Bin(BinOp::Div, a, b) => go(a) && self.sized(b, true),
            Expr::Bin(BinOp::Pow, a, p) => self.sized(a, true) && self.real(p) || !strict && matches!(&**p, Expr::Num(n) if n.rem_euclid(2.0) == 0.0) && self.real(a),
            Expr::Call(Func::Exp, v) => self.real(&v[0]),
            Expr::Call(Func::Sqrt, v) => go(&v[0]),
            Expr::Call(Func::Abs, v) => !strict && self.real(&v[0]),
            _ => false,
        }
    }

    fn positive(&self, e: &Expr) -> bool {
        self.sized(e, true) || self.real(e) && self.everywhere(Expr::Num(0.0), Rel::Lt, e.clone())
    }

    fn nonzero(&self, e: &Expr) -> bool {
        match e {
            Expr::Bin(BinOp::Mul, a, b) => self.nonzero(a) && self.nonzero(b),
            Expr::Bin(BinOp::Pow, a, _) => self.nonzero(a),
            Expr::Neg(a) => self.nonzero(a),
            // 余弦の 0 でない範囲
            Expr::Call(Func::Cos, v) if matches!(&v[0], Expr::Var(_)) => {
                let Expr::Var(n) = &v[0] else { return false };
                let half = std::f64::consts::FRAC_PI_2;
                self.letter(n).is_some_and(|l| (l.low.0 > -half || l.low.1 && l.low.0 >= -half) && (l.high.0 < half || l.high.1 && l.high.0 <= half))
            }
            e => self.sized(e, true) || self.real(e) && self.ask(Formula::Ne(e.clone(), Expr::Num(0.0))),
        }
    }

    /// 範囲のどこでも、実数の値があるか
    fn real(&self, e: &Expr) -> bool {
        let go = |e: &Expr| self.real(e);
        if self.fixed(e) {
            return value(e, self.params).is_some_and(|v| v.im == 0.0);
        }
        match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => go(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
            Expr::Bin(BinOp::Div, a, b) => go(a) && go(b) && self.nonzero(b),
            Expr::Bin(BinOp::Pow, a, p) if is_e(a) => go(p),
            Expr::Bin(BinOp::Pow, a, p) => match &**p {
                Expr::Num(n) if n.fract() == 0.0 && *n >= 1.0 => go(a),
                p => go(a) && go(p) && self.positive(a),
            },
            Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh | Func::Abs, v) => go(&v[0]),
            Expr::Call(Func::Ln | Func::Log10, v) => self.positive(&v[0]),
            Expr::Call(Func::Sqrt, v) => self.sized(&v[0], false) || go(&v[0]) && self.everywhere(Expr::Num(0.0), Rel::Le, v[0].clone()),
            Expr::Call(Func::Tan, v) => go(&v[0]) && self.nonzero(&call(Func::Cos, v[0].clone())),
            Expr::Call(Func::Asin | Func::Acos, v) => match &v[0] {
                Expr::Var(n) => self.letter(n).is_some_and(|l| l.low.0 >= -1.0 && l.high.0 <= 1.0),
                u => go(u) && self.everywhere(call(Func::Abs, u.clone()), Rel::Le, Expr::Num(1.0)),
            },
            _ => false,
        }
    }

    /// 対数・逆三角関数・正接を開いた式。[`Page::real`] を確かめた式に使う
    fn opened(&self, e: &Expr) -> Expr {
        if self.fixed(e) {
            return e.clone();
        }
        match e {
            Expr::Neg(a) => Expr::Neg(Box::new(self.opened(a))),
            // 正の数どうしの積・商の累乗
            Expr::Bin(BinOp::Pow, a, p) if matches!(&**a, Expr::Bin(BinOp::Mul | BinOp::Div, x, y) if self.positive(x) && self.positive(y)) => {
                let Expr::Bin(o, x, y) = &**a else { return e.clone() };
                let power = |x: &Expr| self.opened(&op(BinOp::Pow, x.clone(), (**p).clone()));
                op(*o, power(x), power(y))
            }
            Expr::Bin(o, a, b) => op(*o, self.opened(a), self.opened(b)),
            Expr::Call(f, v) if v.len() == 1 => match (f, &v[0]) {
                (Func::Sin, Expr::Call(Func::Asin, u)) | (Func::Cos, Expr::Call(Func::Acos, u)) | (Func::Tan, Expr::Call(Func::Atan, u)) => self.opened(&u[0]),
                (Func::Cos, Expr::Call(Func::Asin, u)) | (Func::Sin, Expr::Call(Func::Acos, u)) => {
                    call(Func::Sqrt, op(BinOp::Sub, Expr::Num(1.0), op(BinOp::Pow, self.opened(&u[0]), Expr::Num(2.0))))
                }
                (Func::Acos, u) => op(BinOp::Sub, op(BinOp::Div, Expr::Const(Constant::Pi), Expr::Num(2.0)), call(Func::Asin, self.opened(u))),
                (Func::Tan, u) => {
                    let u = self.opened(u);
                    op(BinOp::Div, call(Func::Sin, u.clone()), call(Func::Cos, u))
                }
                (Func::Ln, u) => self.log(u),
                (Func::Log10, u) => op(BinOp::Div, self.log(u), call(Func::Ln, Expr::Num(10.0))),
                (_, u) => call(*f, self.opened(u)),
            },
            e => e.clone(),
        }
    }

    /// 正の数の対数
    fn log(&self, e: &Expr) -> Expr {
        let keep = || call(Func::Ln, self.opened(e));
        match e {
            Expr::Bin(BinOp::Mul, a, b) if self.positive(a) && self.positive(b) => op(BinOp::Add, self.log(a), self.log(b)),
            Expr::Bin(BinOp::Div, a, b) if self.positive(a) && self.positive(b) => op(BinOp::Sub, self.log(a), self.log(b)),
            Expr::Bin(BinOp::Pow, a, p) if is_e(a) => self.opened(p),
            Expr::Bin(BinOp::Pow, a, p) if self.positive(a) => op(BinOp::Mul, self.opened(p), self.log(a)),
            Expr::Call(Func::Exp, v) => self.opened(&v[0]),
            Expr::Call(Func::Sqrt, v) if self.positive(&v[0]) => op(BinOp::Div, self.log(&v[0]), Expr::Num(2.0)),
            Expr::Num(n) if *n == 1.0 => Expr::Num(0.0),
            _ => keep(),
        }
    }

    fn identity(&self, sides: &[Expr]) -> Option<Answer> {
        if let Some(at) = self.apart(sides) {
            return Some(Answer::Known(false, at));
        }
        if !sides.iter().all(|e| self.real(e)) {
            return None;
        }
        // 名前から整数・正の数と読まれない文字に替えてから
        let free: Vec<String> = (0..self.letters.len()).map(|k| format!("ϑ{k}")).collect();
        let put = |e: &Expr| self.opened(e).substitute(&|n: &str| self.letters.iter().position(|l| l.name == n).map(|k| Expr::Var(free[k].clone())));
        let sides: Vec<Expr> = sides.iter().map(put).collect();
        let same = |a: &Expr, b: &Expr| crate::discrete::complex_letters::same(a, b, &free, self.params) || crate::discrete::letters::proved(a, b, &free, &[], self.params);
        sides.windows(2).all(|p| same(&p[0], &p[1])).then(|| Answer::Known(true, Vec::new()))
    }

    /// 両辺の値がはっきり違う、範囲の中の分数の点
    fn apart(&self, sides: &[Expr]) -> Option<Vec<(String, String)>> {
        const POINTS: [f64; 11] = [1.0, 2.0, 0.5, 3.0, 0.25, 5.0, -0.5, -1.0, -2.0, -0.25, 0.0];
        let own: Vec<Vec<f64>> = self
            .letters
            .iter()
            .map(|l| POINTS.into_iter().filter(|v| (*v > l.low.0 || *v == l.low.0 && !l.low.1) && (*v < l.high.0 || *v == l.high.0 && !l.high.1)).collect())
            .collect();
        if own.iter().any(Vec::is_empty) {
            return None;
        }
        for k in 0..POINTS.len() * 3 {
            // 文字ごとに、違う速さで回す
            let at: Vec<f64> = own.iter().enumerate().map(|(j, v)| v[(k / (3usize.pow(j as u32)).min(27) + j * k) % v.len()]).collect();
            let put = |e: &Expr| {
                e.substitute(&|n: &str| {
                    let v = at[self.letters.iter().position(|l| l.name == n)?];
                    Some(if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) })
                })
            };
            let Some(v) = sides.iter().map(|e| value(&put(e), self.params).filter(|v| v.im == 0.0)).collect::<Option<Vec<C>>>() else { continue };
            if v.windows(2).any(|p| (p[0] - p[1]).norm() > 1e-6 * (1.0 + p[0].norm() + p[1].norm())) {
                return Some(self.letters.iter().zip(&at).map(|(l, v)| (l.name.clone(), format!("= {v}"))).collect());
            }
        }
        None
    }

    /// $c+a\sin u+b\cos u$ の (c, a, b)。u は 1 種類
    fn wave(&self, e: &Expr, angle: &mut Option<Expr>) -> Option<[Expr; 3]> {
        let zero = || Expr::Num(0.0);
        if self.fixed(e) {
            return Some([e.clone(), zero(), zero()]);
        }
        let each = |v: [Expr; 3], f: &dyn Fn(Expr) -> Expr| v.map(f);
        match e {
            Expr::Neg(a) => Some(each(self.wave(a, angle)?, &|x| Expr::Neg(Box::new(x)))),
            Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ([c, s, t], [d, u, v]) = (self.wave(a, angle)?, self.wave(b, angle)?);
                Some([op(*o, c, d), op(*o, s, u), op(*o, t, v)])
            }
            Expr::Bin(BinOp::Mul, k, a) if self.fixed(k) => Some(each(self.wave(a, angle)?, &|x| op(BinOp::Mul, (**k).clone(), x))),
            Expr::Bin(o @ (BinOp::Mul | BinOp::Div), a, k) if self.fixed(k) => Some(each(self.wave(a, angle)?, &|x| op(*o, x, (**k).clone()))),
            Expr::Call(f @ (Func::Sin | Func::Cos), v) => {
                if angle.get_or_insert_with(|| v[0].clone()) != &v[0] {
                    return None;
                }
                let one = Expr::Num(1.0);
                Some(if *f == Func::Sin { [zero(), one, zero()] } else { [zero(), zero(), one] })
            }
            _ => None,
        }
    }

    /// `small` ≤ `big` が、振幅から言えるか
    fn bounded(&self, small: &Expr, big: &Expr, strict: bool) -> bool {
        let mut angle = None;
        let gap = op(BinOp::Sub, big.clone(), small.clone());
        let Some([c, a, b]) = self.wave(&gap, &mut angle) else { return false };
        if !angle.is_some_and(|u| self.real(&u)) {
            return false;
        }
        let two = |x: &Expr| op(BinOp::Pow, x.clone(), Expr::Num(2.0));
        let room = op(BinOp::Sub, two(&c), op(BinOp::Add, two(&a), two(&b)));
        let (Some(low), Some(left)) = (value(&c, self.params), value(&room, self.params)) else { return false };
        if low.im != 0.0 || left.im != 0.0 || low.re < 0.0 {
            return false;
        }
        left.re > 1e-9 * (1.0 + low.re * low.re) || !strict && crate::belongs::is_exact_zero(&room, self.params)
    }
}
