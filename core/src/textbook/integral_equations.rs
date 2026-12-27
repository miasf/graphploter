//! 端の動く積分の方程式 $u(t)=g(t)+\int_c^tK(t,s,u(s))\,ds$ を、同じ解を持つ微分方程式と初期値の行に直す。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $u(t)=1+\int_0^tu(s)^2ds$ | $u'(t)=u(t)^2,\ u(0)=1$ |
//! | $u(t)=t-\int_0^t(t-s)u(s)\,ds$ | $u''(t)=-u(t),\ u(0)=0,\ u'(0)=1$ |
//! | $u(t)=1+\int_0^te^{t-s}u(s)\,ds$ | $u'(t)=u(t)+(u(t)-1),\ u(0)=1$ |
//!
//! 両辺を $t$ で微分すると、端の値 $K(t,t,u(t))$ と $\int_c^tK_t\,ds$ が出る（ライプニッツの規則）。積分が消えるまで（4 回まで）か、残った積分が
//! 元の積分と同じ形になるまで繰り返す。$t=c$ では積分が 0 なので、各段の値が初期値になる。
//! 解く道・図・ほかの行の $u(2)$ は、微分方程式の行と同じ（[`super::solutions`]）。端が定数の積分（$\int_0^1$）の方程式は直さない

use super::{Read, Sheet};
use crate::diff::{add, diff, mul, neg};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::name_of;

/// 微分する回数の上限
const ORDERS: usize = 4;

/// 積分の中の $u(s)$ と、外の $u^{(k)}(t)$ の代わりの文字
const INNER: &str = "\u{1}u";

fn outer(k: usize) -> String {
    format!("\u{1}{k}")
}

/// 積分を含まない部分と、1 つにまとめた積分の中身
struct Sides {
    free: Expr,
    kernel: Expr,
}

struct Equation<'a> {
    unknown: &'a str,
    var: &'a str,
    /// 積分の下の端
    from: Option<Expr>,
}

impl Equation<'_> {
    /// 和に分け、積分の項は係数を中へ入れる（`by` は掛かっている、積分の外の因子）
    fn split(&mut self, e: &Expr, by: &Expr, out: &mut Sides) -> Option<()> {
        match e {
            Expr::Neg(a) => self.split(a, &neg(by.clone()), out),
            Expr::Bin(BinOp::Add, a, b) => {
                self.split(a, by, out)?;
                self.split(b, by, out)
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                self.split(a, by, out)?;
                self.split(b, &neg(by.clone()), out)
            }
            Expr::Bin(BinOp::Mul, a, b) if integral(b) => self.split(b, &mul(by.clone(), self.known(a)?), out),
            Expr::Bin(BinOp::Mul, a, b) if integral(a) => self.split(a, &mul(by.clone(), self.known(b)?), out),
            Expr::Bin(BinOp::Div, a, b) if integral(a) => self.split(a, &mul(by.clone(), crate::diff::div(Expr::Num(1.0), self.known(b)?)), out),
            Expr::Binder { op, var, args, body } if op == "int" => {
                let [lo, hi] = args.as_slice() else { return None };
                if *hi != Expr::Var(self.var.into()) || lo.uses_var(self.var) || var == self.var || self.from.as_ref().is_some_and(|f| f != lo) || integral(body) {
                    return None;
                }
                self.from = Some(lo.clone());
                // u(s) だけを代わりの文字に。u(t − s) のような形があれば、この道では解けない
                let body = body.rewrite(&|e| matches!(e, Expr::Apply { name, primes: 0, args } if name == self.unknown && args.as_slice() == [Expr::Var(var.clone())]).then(|| Expr::Var(INNER.into())));
                let body = body.substitute(&|v: &str| (v == var).then(|| Expr::Var("\u{1}s".into())));
                self.known(&body)?;
                out.kernel = add(out.kernel.clone(), mul(by.clone(), body));
                Some(())
            }
            e => {
                out.free = add(out.free.clone(), mul(by.clone(), self.known(e)?));
                Some(())
            }
        }
    }

    /// 未知関数も積分も無い、文に書き戻せる式
    fn known(&self, e: &Expr) -> Option<Expr> {
        (!calls(e, self.unknown)).then_some(())?;
        text(e, self.unknown, self.var)?;
        Some(e.clone())
    }
}

/// 積分を含むか
fn integral(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Binder { op, .. } if op == "int"));
        None
    });
    found.get()
}

fn calls(e: &Expr, name: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Apply { name: n, .. } | Expr::Prime { name: n, .. } if n == name) || *e == Expr::Var(name.into()));
        None
    });
    found.get()
}

/// 式を、読み直せる文に。書けない節があれば None
fn text(e: &Expr, unknown: &str, var: &str) -> Option<String> {
    let go = |e: &Expr| text(e, unknown, var);
    Some(match e {
        Expr::Num(v) if v.is_finite() => format!("{v}"),
        Expr::Const(Constant::Pi) => "pi".into(),
        Expr::Const(Constant::E) => "e".into(),
        Expr::Var(v) if v == INNER || v == "\u{1}s" => "0".into(),
        Expr::Var(v) => match v.strip_prefix('\u{1}') {
            Some(k) => format!("{}{}({})", crate::views::written(unknown), "'".repeat(k.parse().ok()?), crate::views::written(var)),
            None => crate::views::written(v),
        },
        Expr::Neg(a) => format!("(-{})", go(a)?),
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match op {
                BinOp::Add => format!("({a}+{b})"),
                BinOp::Sub => format!("({a}-{b})"),
                BinOp::Mul => format!("({a}*{b})"),
                BinOp::Div => format!("(({a})/({b}))"),
                BinOp::Pow => format!("({a})^({b})"),
            }
        }
        Expr::Call(f @ (Func::Sin | Func::Cos | Func::Tan | Func::Exp | Func::Ln | Func::Sqrt | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan), a) => {
            let [a] = a.as_slice() else { return None };
            format!("{}({})", f.names().first()?, go(a)?)
        }
        _ => return None,
    })
}

/// $t$ についての全微分（$u^{(k)}(t)$ は $u^{(k+1)}(t)$ に）
fn total(e: &Expr, var: &str, order: usize) -> Option<Expr> {
    let mut sum = diff(e, var).ok()?;
    for k in 0..=order {
        let slope = diff(e, &outer(k)).ok()?;
        if slope != Expr::Num(0.0) {
            sum = add(sum, mul(slope, Expr::Var(outer(k + 1))));
        }
    }
    Some(sum)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(open(line, sheet).map(|(text, note)| {
        notes.push(note);
        text
    }))
}

fn open(line: &str, sheet: &Sheet) -> Option<(String, String)> {
    if !line.contains("@int(") {
        return None;
    }
    let (head, right) = line.split_once('=')?;
    let (unknown, var) = head.trim().strip_suffix(')')?.split_once('(')?;
    let (unknown, var) = (name_of(unknown)?, name_of(var)?);
    if sheet.params.contains_key(&unknown) || sheet.params.contains_key(&var) || unknown == var || !right.contains(crate::views::written(&unknown).as_str()) {
        return None;
    }
    let tree = crate::parser::parse_with(right, std::slice::from_ref(&unknown)).ok()?;
    if !calls(&tree, &unknown) {
        return None;
    }
    let mut eq = Equation { unknown: &unknown, var: &var, from: None };
    let mut sides = Sides { free: Expr::Num(0.0), kernel: Expr::Num(0.0) };
    eq.split(&tree, &Expr::Num(1.0), &mut sides)?;
    let from = eq.from.clone()?;
    if !sides.kernel.uses_var(INNER) {
        return None;
    }
    let start = text(&from, &unknown, &var)?;
    // 段ごとの、t = c での値
    let mut starts: Vec<Expr> = Vec::new();
    let at_start = |e: &Expr, starts: &[Expr]| {
        e.substitute(&|v: &str| match v.strip_prefix('\u{1}').and_then(|k| k.parse::<usize>().ok()) {
            Some(k) => starts.get(k).cloned(),
            None => (v == var).then(|| from.clone()),
        })
    };
    let edge = |k: &Expr| k.substitute(&|v: &str| if v == INNER { Some(Expr::Var(outer(0))) } else if v == "\u{1}s" { Some(Expr::Var(var.clone())) } else { None });
    let (free, first) = (sides.free, sides.kernel);
    let (mut value, mut kernel) = (free.clone(), first.clone());
    for order in 1..=ORDERS {
        starts.push(at_start(&value, &starts));
        value = add(total(&value, &var, order)?, edge(&kernel));
        kernel = diff(&kernel, &var).ok()?;
        let closed = if kernel == Expr::Num(0.0) {
            true
        } else if order == 1 && same(&kernel, &first) {
            // ∫K = u − g
            value = add(value.clone(), crate::diff::sub(Expr::Var(outer(0)), free.clone()));
            true
        } else {
            false
        };
        if closed {
            let u = crate::views::written(&unknown);
            let mut out = format!("{u}{}({})={}", "'".repeat(order), crate::views::written(&var), text(&value, &unknown, &var)?);
            for (k, s) in starts.iter().enumerate() {
                out.push_str(&format!(",{u}{}({start})={}", "'".repeat(k), text(s, &unknown, &var)?));
            }
            return Some((out, format!("積分方程式を {order} 回微分して、同じ解を持つ微分方程式と {} での値に直しました", if start == "0" { format!("{var} = 0") } else { "積分の始まりの点".into() })));
        }
    }
    None
}

/// 2 つの核がどこでも同じか: 差を多項式の形にそろえて 0 になるか（$e^{t-s}$ を $t$ で微分した $e^{t-s}\ln e$ のような書き方の違いを消す）
fn same(a: &Expr, b: &Expr) -> bool {
    let mut names = Vec::new();
    a.collect_vars(&mut names);
    b.collect_vars(&mut names);
    names.dedup();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    crate::solve::form::vanishes(&crate::diff::sub(a.clone(), b.clone()), &names)
}
