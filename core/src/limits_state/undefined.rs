//! 値の無い式の行に、何が起きたかを添える（文書 44）: $f(z)=\frac1z$ の $f(0)$（0 で割る）・$f(\infty)$（$\infty$ は数でない）。
//!
//! 文字が $z$・$w$・$\zeta$ の関数は、拡張した複素平面 $\widehat{\mathbb C}=\mathbb C\cup\{\infty\}$ での値も言う:
//! どの向きから近づいても絶対値が限りなく大きくなれば $\infty$、1 つの数に近づけばその数、向きで違えば「決まらない」。
//! 値が数の行・等式の答えは、今までの道のまま（添え書きだけ）。$f(0)=\infty$ を真か偽と言うのは、$f\colon\widehat{\mathbb C}\to\widehat{\mathbb C}$ と
//! 宣言した写像（[`crate::textbook::spheres`]）だけ。宣言が無ければ「定義されません」

use super::{eval, State};
use crate::equation::Plot;
use crate::eval::{Params, Program};
use crate::exact::term::Term;
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};
use num_complex::Complex64 as C;

/// 関数の引数を置く、利用者の書けない名前
const AT: &str = "#at";

/// 値の決まらない所
#[derive(PartialEq, Clone, Copy)]
enum Why {
    /// 0 で割る
    Zero,
    /// 0/0
    Both,
    /// ln 0
    Log,
    /// 0 の偏角
    Angle,
}

const NO_ANGLE: &str = "0 の偏角は決まりません";

fn value(e: &Expr, at: Option<C>, params: &Params) -> Option<C> {
    let mut out = [C::default()];
    let p = Program::compile_with(e, &["#u", "#v"], params).ok()?;
    let a = at.unwrap_or_default();
    p.eval_batch(&[&[a.re], &[a.im]], &mut out);
    Some(out[0])
}

/// 0 で割っている所を、内側から探す。`e` は [`AT`] を `#u + i#v` にした式
fn cause(e: &Expr, at: Option<C>, params: &Params) -> Option<Why> {
    let zero = |e: &Expr| value(e, at, params).is_some_and(|v| v == C::default()) || at.is_none() && crate::value::poles::hidden_zero(e, params);
    let inside = |v: &[&Expr]| v.iter().find_map(|a| cause(a, at, params));
    match e {
        Expr::Neg(a) => cause(a, at, params),
        Expr::Bin(op, a, b) => inside(&[a, b]).or_else(|| match op {
            BinOp::Div if zero(b) => Some(if zero(a) { Why::Both } else { Why::Zero }),
            BinOp::Pow if zero(a) && value(b, at, params).is_some_and(|k| k.im == 0.0 && k.re < 0.0) => Some(Why::Zero),
            // 0^{-1} を掛けた形の 0/0 は、分けて数えない
            _ => None,
        }),
        // 場合分けは、選ばれた場合の値だけ（z≠0 の場合の sin z/z は、z=0 では使わない）
        Expr::Call(Func::Piece, args) => {
            let values: Vec<f64> = args.iter().map(|a| value(a, at, params).map_or(f64::NAN, |v| v.re)).collect();
            args.get(crate::functions::piece_index(args.len(), |k| values[k])?).and_then(|a| cause(a, at, params))
        }
        Expr::Call(f, args) => inside(&args.iter().collect::<Vec<_>>()).or_else(|| match f {
            Func::Ln | Func::Log10 if args.first().is_some_and(zero) => Some(Why::Log),
            Func::Arg if args.first().is_some_and(zero) => Some(Why::Angle),
            Func::Tan if args.len() == 1 && zero(&Expr::Call(Func::Cos, args.clone())) => Some(Why::Zero),
            _ => None,
        }),
        _ => None,
    }
}

/// $\widehat{\mathbb C}$ での値
enum Extended {
    Infinity,
    Number(C),
    /// 向きで違うなど
    None,
}

/// 関数の呼び出し $f(a)$ と、その中身（引数を [`AT`] に）
struct Called {
    name: String,
    /// 複素数の変数の文字か
    complex: bool,
    letter: String,
    body: Expr,
    /// 引数の値。∞ なら None
    at: Option<C>,
}

fn called(e: &Expr, params: &Params) -> Option<Called> {
    let Expr::Apply { name, primes: 0, args } = e else { return None };
    let [a] = args.as_slice() else { return None };
    let letter = crate::discrete::written_arguments(name).filter(|v| v.len() == 1)?.pop()?;
    let defs = crate::expand::current_defs();
    let open = |e: &Expr| crate::expand::isolated(|| Expander::new(&defs, params).scalar(e)).ok();
    let at = match a.infinity_sign() {
        Some(_) => None,
        None => Some(value(&open(a)?, None, params).filter(|v| v.re.is_finite() && v.im.is_finite())?),
    };
    let body = open(&Expr::Apply { name: name.clone(), primes: 0, args: vec![Expr::Var(AT.into())] })?;
    let complex = matches!(letter.as_str(), "z" | "w" | "zeta") || at.is_some_and(|a| a.im != 0.0);
    Some(Called { name: name.clone(), complex, letter, body, at })
}

/// 複素数の文（1i は i）
fn number_text(v: C) -> String {
    match crate::discrete::complex_text(v).as_str() {
        "1i" => "i".into(),
        "−1i" | "-1i" => "−i".into(),
        t => t.to_string(),
    }
}

impl Called {
    /// ∞ を引数か値に取れると宣言した写像か
    fn on_sphere(&self) -> bool {
        crate::textbook::spheres::ends(&self.name).is_some_and(|e| e.to && (e.from || self.at.is_some()))
    }

    fn with(&self, put: &Expr) -> Expr {
        self.body.substitute(&|n| (n == AT).then(|| put.clone()))
    }

    /// $a$ のまわりの円の上の値（$a=\infty$ なら $w=1/z\to0$）から
    fn extended(&self, params: &Params) -> Extended {
        let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
        let point = bin(BinOp::Add, Expr::Var("#u".into()), bin(BinOp::Mul, Expr::Const(crate::parser::Constant::I), Expr::Var("#v".into())));
        let e = self.with(&if self.at.is_none() { bin(BinOp::Div, Expr::Num(1.0), point) } else { point });
        let Ok(p) = crate::eval::with_real_strict(false, || Program::compile_with(&e, &["#u", "#v"], params)) else { return Extended::None };
        match crate::expand::toward(&p, self.at.unwrap_or_default(), &self.letter, crate::expand::analytic(&self.body, AT)) {
            Ok(v) => Extended::Number(v),
            Err(e) if e.contains(crate::expand::EVERY_WAY) => Extended::Infinity,
            Err(_) => Extended::None,
        }
    }

    /// 実軸に沿った厳密な極限（円の上の値と合うときだけ）
    fn exact(&self, near: C, params: &Params) -> Option<Term> {
        let to = self.at.map_or(Expr::Num(f64::INFINITY), |a| Expr::Num(a.re));
        if self.at.is_some_and(|a| a.im != 0.0) {
            return None;
        }
        let e = Expr::Binder { op: "lim".into(), var: "t".into(), args: vec![to], body: Box::new(Expr::Apply { name: self.name.clone(), primes: 0, args: vec![Expr::Var("t".into())] }) };
        let State::Value(t) = eval::of_expr(&e, params, eval::LIGHT_WORK).0.ok()? else { return None };
        let v = crate::exact::ball::value(&t, 64).ok()?.to_f64();
        ((v.0 - near.re).hypot(v.1 - near.im) <= 1e-6 * (1.0 + near.norm())).then_some(t)
    }

    /// 何が起きたかの文。0 で割る所も ∞ も無ければ None
    fn told(&self, params: &Params) -> Option<String> {
        let (f, z) = (crate::expand::screen_name(&self.name), crate::expand::screen_name(&self.letter));
        let a = self.at.map_or("∞".to_string(), number_text);
        let extended = || match self.extended(params) {
            Extended::Infinity => format!("。拡張した複素平面 ℂ̂ では {f}({a}) = ∞（どの向きから近づいても、絶対値が限りなく大きくなる）"),
            Extended::Number(v) => {
                let v = self.exact(v, params).filter(Term::is_number).map_or_else(|| number_text(v), |t| super::number(&t));
                if self.at.is_none() { format!("。拡張した複素平面 ℂ̂ では {f}(∞) = {v}（{z} → ∞ の極限）") } else { format!("。{z} → {a} の極限は {v}（この点だけ値を決め直せば、続いた関数になる）") }
            }
            Extended::None => format!("。拡張した複素平面 ℂ̂ でも、{z} → {a} の近づき方で極限が違うので、値は決まりません"),
        };
        let Some(at) = self.at else {
            return Some(format!("∞ は数ではないので、{f}(∞) は {z} に数を入れた値ではありません{}", if self.complex { extended() } else { String::new() }));
        };
        let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
        let here = self.with(&bin(BinOp::Add, Expr::Var("#u".into()), bin(BinOp::Mul, Expr::Const(crate::parser::Constant::I), Expr::Var("#v".into()))));
        Some(match cause(&here, Some(at), params)? {
            Why::Zero => format!("{z} = {a} では 0 で割ることになるので、{f}({a}) という数はありません{}", if self.complex { extended() } else { String::new() }),
            Why::Both => {
                // 除ける特異点の値は、実数の変数でも同じ
                let more = if self.complex || matches!(self.extended(params), Extended::Number(_)) { extended() } else { String::new() };
                format!("{z} = {a} では 0/0 の形になるので、{f}({a}) という数はありません{more}")
            }
            Why::Log => format!("{z} = {a} では ln 0 が出てくるので、{f}({a}) という数はありません（ln は 0 で決まらない）"),
            Why::Angle => format!("{z} = {a} では 0 の偏角が出てくるので、{f}({a}) という数はありません（{NO_ANGLE}）"),
        })
    }
}

fn wanted(e: &Expr) -> bool {
    matches!(e, Expr::Apply { .. } | Expr::Bin(..) | Expr::Neg(_) | Expr::Call(..))
}

/// 行の結果 `old` に、値の無い理由を添える
pub(super) fn explain(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    let quick = source.contains(['(', '/']) || source.contains("arg") || source.contains("Arg");
    let settled = |old: &Result<Plot, String>| match old {
        Ok(Plot::Scene(_) | Plot::Limit { .. }) => true,
        Ok(_) => false,
        Err(e) => !e.contains("値が実数になりません"),
    };
    // 「T(0) = ∞ は真」と決めた等式も、写像の宣言が要るので見る
    let decided = settled(&old);
    if !quick || source.contains(|c| "∈∣⇔⇒∧∨¬∀∃⦃≤≥<>≠".contains(c)) || decided && (old.is_err() || !source.contains('=')) {
        return old;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return old };
    let [chain] = chains.as_slice() else { return old };
    match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        // 拡張した複素平面の上の写像と宣言してあれば、∞ も値
        ([_], []) if decided => old,
        ([e], []) if crate::expand::kind_label().is_none() && called(e, params).is_some_and(|c| c.on_sphere() && c.told(params).is_some() && matches!(c.extended(params), Extended::Infinity)) => {
            crate::value::remember(Vec::new());
            crate::expand::clear_notes();
            crate::expand::set_kind("値: ∞（拡張した複素平面 ℂ̂ の点。どの向きから近づいても、絶対値が限りなく大きくなる）".into());
            Ok(Plot::Multi(Vec::new()))
        }
        ([e], []) if wanted(e) && crate::expand::kind_label().is_none() && crate::expand::def_line().is_none() => {
            let Some(v) = crate::equation::constant_expression(source, params).ok().and_then(|e| Program::compile_with(&e, &[], params).ok().map(|_| e)).and_then(|e| value(&e, None, params).map(|v| (v, e))) else { return old };
            let finite = v.0.re.is_finite() && v.0.im.is_finite() && !crate::value::poles::inside(&v.1, params);
            let call = called(e, params);
            // 実数の関数の F(∞)（分布関数など）で値の出ている行は、そのまま
            let far = call.as_ref().is_some_and(|c| c.at.is_none() && c.complex);
            if finite && !far {
                return old;
            }
            let why = match &call {
                Some(c) => c.told(params),
                None => cause(&v.1, None, params).map(|w| match w {
                    Why::Zero => "0 で割っているので、値がありません".to_string(),
                    Why::Both => "0/0 の形なので、値は決まりません".to_string(),
                    Why::Log => "ln 0 は決まりません".to_string(),
                    Why::Angle => NO_ANGLE.to_string(),
                }),
            };
            if let Some(w) = why {
                crate::expand::add_note(&w);
            }
            old
        }
        ([l, r], [Rel::Eq]) => {
            // 0 の偏角のある等式は、真とも偽とも言えない
            let defs = crate::expand::current_defs();
            let no_angle = |e: &Expr| crate::expand::isolated(|| Expander::new(&defs, params).scalar(e)).ok().and_then(|e| cause(&e, None, params)) == Some(Why::Angle);
            if old.is_err() && (no_angle(l) || no_angle(r)) {
                return Err(format!("{NO_ANGLE}（左右を比べられないので、等式の真偽も決まりません）"));
            }
            let (Some(c), other) = (match (called(l, params), called(r, params)) {
                (Some(c), None) => (Some(c), r),
                (None, Some(c)) => (Some(c), l),
                _ => (None, l),
            }) else {
                return old;
            };
            if !c.complex && c.at.is_none() && old.is_ok() {
                return old;
            }
            // 決まっている等式で、∞ も 0 で割る所も無ければ、そのまま
            let Some(why) = c.told(params) else { return old };
            if !c.complex {
                return old.map_err(|e| format!("{e}。{why}"));
            }
            if !c.on_sphere() {
                let (f, a) = (crate::expand::screen_name(&c.name), c.at.map_or("∞".to_string(), number_text));
                let how = if matches!(c.extended(params), Extended::Infinity) || c.at.is_none() { format!("。ℂ̂ の値の等式として調べるには、{f}: ℂ̂ → ℂ̂ と宣言してください") } else { String::new() };
                return Err(format!("{f}({a}) は定義されません（{why}）{how}"));
            }
            let answer = |yes: bool| {
                crate::value::remember(Vec::new());
                crate::expand::clear_notes();
                crate::expand::set_kind(format!("{}（拡張した複素平面 ℂ̂ の等式として）", if yes { "成り立つ（真）" } else { "成り立たない（偽）" }));
                crate::expand::add_note(&why);
                Ok(Plot::Multi(Vec::new()))
            };
            let infinite = other.infinity_sign();
            match c.extended(params) {
                // −∞ は、向きのある実数の無限大
                Extended::Infinity if infinite == Some(1) => answer(true),
                Extended::Infinity if infinite.is_none() && crate::discrete::letters::number(other, params).is_some() => answer(false),
                Extended::Number(v) if infinite.is_some() && c.at.is_none() => {
                    let _ = v;
                    answer(false)
                }
                Extended::Number(v) if c.at.is_none() => {
                    let (Some(t), State::Value(o)) = (c.exact(v, params), match eval::of_expr(other, params, eval::LIGHT_WORK).0 {
                        Ok(s) => s,
                        Err(_) => return old.map_err(|e| format!("{e}。{why}")),
                    }) else {
                        return old.map_err(|e| format!("{e}。{why}"));
                    };
                    match super::same_value(&t, &o) {
                        Some(yes) => answer(yes),
                        None => old.map_err(|e| format!("{e}。{why}")),
                    }
                }
                _ => old.map_err(|e| format!("{e}。{why}")),
            }
        }
        _ => old,
    }
}
