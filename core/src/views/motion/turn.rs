//! 複素の形をまとめて回す: $\operatorname{Re}(e^{i\theta}\mathbf v)$（$\mathbf v\in\mathbb C^n$）の行に、元の $\operatorname{Re}\mathbf v$ と
//! $\operatorname{Im}\mathbf v$ を止めて残し、通り道の楕円と、今の矢印を描く（偏光・波）。
//!
//! $e^{i\theta}(\mathbf a+i\mathbf b)$ の実部は $\cos\theta\,\mathbf a-\sin\theta\,\mathbf b$。長さ $\lVert\mathbf v\rVert$ は変わらず、
//! 共役を付けない $\mathbf v\cdot\mathbf v$ は $e^{2i\theta}$ 倍になる。楕円の半径は $\sqrt{\frac{\lVert\mathbf v\rVert^2\pm\lvert\mathbf v\cdot\mathbf v\rvert}2}$
//! （$\mathbf v\cdot\mathbf v=0$ なら円、$\lvert\mathbf v\cdot\mathbf v\rvert=\lVert\mathbf v\rVert^2$ なら線分）。
//!
//! $\theta$ の所は、スライダーでも、値の決まっていない文字（$t$ など。▶ で 1 周する）でもよい。成分ごとに
//! $(\operatorname{Re}(e^{i\theta}v_1),\dots)$ と書いた行も同じ

use super::super::Row;
use crate::complex_rows::time::shown;
use crate::eval::Program;
use crate::expand::expand;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::{Arrow, Frames, Label, Layer, Part, Role, Scene, Target, Track, P3};
use num_complex::Complex64 as C;
use std::f64::consts::TAU;

const POINTS: usize = 240;
const FRAMES: usize = 120;

/// $\operatorname{Re}(e^{X}\,G)$ の X と G（組か、組の名前の式）
pub(super) struct Rotor {
    pub angle: Expr,
    pub inner: Vec<Expr>,
}

/// 積の因子（割り算の下は 1/b）
fn factors(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, out);
            out.push(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), b.clone()));
        }
        Expr::Neg(a) => {
            out.push(Expr::Num(-1.0));
            factors(a, out);
        }
        _ => out.push(e.clone()),
    }
}

/// $e^{X}$ の X
fn exponent(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Bin(BinOp::Pow, a, x) if matches!(**a, Expr::Const(Constant::E)) => Some(x),
        Expr::Call(Func::Exp, args) => args.first(),
        _ => None,
    }
}

fn imaginary(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Const(Constant::I)));
        None
    });
    found.get()
}

/// 行の右辺（定義・範囲つきの定義の中身）
pub(super) fn body(source: &str) -> Option<Expr> {
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let mut e = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => e.clone(),
        ([_, e], [crate::parser::Rel::Eq]) => e.clone(),
        _ => return None,
    };
    // 範囲の付いた値は、範囲を外した中身（組なら成分ごとに付いていることもある）
    let bare = |e: &Expr| match e {
        Expr::Op { op, args } if op == "cases" && !args.is_empty() => args[0].clone(),
        e => e.clone(),
    };
    e = bare(&e);
    if let Expr::Tuple(items) = &e {
        e = Expr::Tuple(items.iter().map(bare).collect());
    }
    Some(e)
}

/// 式を $\operatorname{Re}(e^XG)$ に分ける（X は、$i$ と文字 1 つの式。$e^{\dots}$ が 2 つ以上あれば、その形の初めのもの）
pub(super) fn split(e: &Expr, row: &Row) -> Option<Rotor> {
    let one = |e: &Expr| -> Option<(Expr, Expr)> {
        let Expr::Call(Func::Re, args) = e else { return None };
        let mut list = Vec::new();
        factors(args.first()?, &mut list);
        let turns = |x: &Expr| {
            exponent(x).is_some_and(|x| {
                let mut names = Vec::new();
                x.collect_vars(&mut names);
                imaginary(x) && names.len() == 1 && !crate::expand::is_defined(&names[0])
            })
        };
        let k = list.iter().position(turns)?;
        let angle = exponent(&list[k])?.clone();
        list.remove(k);
        let inner = list.into_iter().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(1.0));
        Some((angle, inner))
    };
    let parts = |e: Expr| if let Expr::Tuple(v) = e { v } else { vec![e] };
    match e {
        Expr::Tuple(items) if items.len() > 1 => {
            let all: Vec<Option<(Expr, Expr)>> = items.iter().map(one).collect();
            let angle = all.iter().flatten().next()?.0.clone();
            let inner = items
                .iter()
                .zip(all)
                .map(|(e, p)| match p {
                    Some((a, g)) if a == angle => expand(&g, row.params).ok(),
                    // 0 の成分
                    None => matches!(e, Expr::Num(v) if *v == 0.0).then(|| e.clone()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Rotor { angle, inner })
        }
        _ => {
            let (angle, g) = one(e)?;
            let inner = parts(expand(&g, row.params).ok()?);
            (inner.len() > 1).then_some(Rotor { angle, inner })
        }
    }
}

/// 回す角の、文字と、文字の値からの角 $X=i(k\theta+c)$
pub(super) struct Angle {
    pub letter: String,
    /// スライダーか
    pub slider: bool,
    rate: f64,
    from: f64,
}

impl Angle {
    pub(super) fn of(x: &Expr, row: &Row) -> Result<Angle, String> {
        let bad = || "e^{iθ} の肩は、i と実数の文字 1 つの 1 次式で書いてください".to_string();
        let x = expand(x, row.params)?;
        let mut names = Vec::new();
        x.collect_vars(&mut names);
        let [letter] = names.as_slice() else { return Err(bad()) };
        let p = Program::compile_with(&x, &[letter], row.params).map_err(|e| e.to_string())?;
        let at = |v: f64| {
            let mut out = [C::default()];
            p.eval_batch(&[&[v]], &mut out);
            out[0]
        };
        let (a, b, c) = (at(0.0), at(1.0), at(-2.5));
        let (rate, from) = (b.im - a.im, a.im);
        let straight = [a, b, c].iter().all(|v| v.re.abs() < 1e-12) && (c.im - (from - 2.5 * rate)).abs() < 1e-9 * (1.0 + rate.abs());
        if !straight || rate == 0.0 {
            return Err(bad());
        }
        let slider = row.params.contains_key(letter);
        if slider {
            crate::expand::note_params(std::slice::from_ref(letter));
        }
        Ok(Angle { letter: letter.clone(), slider, rate, from })
    }

    /// 今の角（文字のままなら 0 から）
    pub(super) fn now(&self, row: &Row) -> f64 {
        if self.slider { self.from + self.rate * row.params.get(&self.letter).map_or(0.0, |v| v.re) } else { self.from }
    }

    pub(super) fn name(&self) -> String {
        crate::expand::screen_name(&self.letter)
    }
}

pub(super) fn constants(inner: &[Expr], row: &Row) -> Option<Vec<C>> {
    inner
        .iter()
        .map(|e| {
            let p = Program::compile_with(e, &[], row.params).ok()?;
            crate::expand::note_params(p.used_params());
            let mut out = [C::default()];
            p.eval_batch(&[], &mut out);
            (out[0].re.is_finite() && out[0].im.is_finite()).then_some(out[0])
        })
        .collect()
}

fn number(v: f64) -> String {
    shown(C::new(v, 0.0))
}

pub(super) fn draw(row: &Row, rotor: &Rotor, v: &[C]) -> Result<Scene, String> {
    let angle = Angle::of(&rotor.angle, row)?;
    let name = angle.name();
    if v.len() > row.space.dims.max(3) {
        return Err(format!("成分が {} 個のベクトルです。次元を {} にすると描けます", v.len(), v.len()));
    }
    let at = |phi: f64| -> Vec<f64> {
        let e = C::new(phi.cos(), phi.sin());
        v.iter().map(|c| (e * c).re).collect()
    };
    let place = |p: &[f64]| row.place(p);
    let origin = place(&vec![0.0; v.len()]);
    let mut s = Scene::new(format!("複素ベクトル v に e^{{i{name}}} を掛けた実部（止まった 2 本の矢印が、元の Re v と Im v）"));
    let ellipse: Vec<P3> = (0..=POINTS).map(|k| place(&at(TAU * k as f64 / POINTS as f64))).collect();
    s.line(Layer::new(Role::Aux, &ellipse).named(&format!("Re(e^{{i{name}}} v) の通り道")));
    let (re, im): (Vec<f64>, Vec<f64>) = v.iter().map(|c| (c.re, c.im)).unzip();
    let arrow = |to: P3, role: Role, tone: u8, tag: &str| Arrow { role, tone, from: origin, to, tag: tag.into() };
    s.arrows.push(arrow(place(&re), Role::Aux, 1, "Re v"));
    s.arrows.push(arrow(place(&im), Role::Aux, 2, "Im v"));
    let now = angle.now(row);
    let head = place(&at(now));
    s.arrows.push(arrow(head, Role::Main, 0, ""));
    let dot = s.point(Layer::new(Role::Result, &[head]).named(&format!("Re(e^{{i{name}}} v)")));
    s.labels.push(Label { at: place(&re), text: "Re v".into(), role: Role::Aux });
    s.labels.push(Label { at: place(&im), text: "Im v".into(), role: Role::Aux });
    let size: f64 = v.iter().map(|c| c.norm_sqr()).sum();
    let dot_product: C = v.iter().map(|c| c * c).sum();
    let state = |phi: f64| {
        let r: f64 = at(phi).iter().map(|x| x * x).sum();
        format!("実部の長さ {}、虚部の長さ {}", number(r.sqrt()), number((size - r).max(0.0).sqrt()))
    };
    if !angle.slider {
        // 決めていない文字は、▶ で 1 周
        let phi = |k: usize| now + TAU * angle.rate.signum() * k as f64 / FRAMES as f64;
        let mut arrows = Vec::new();
        let mut dots = Vec::new();
        for k in 0..=FRAMES {
            let p = place(&at(phi(k)));
            for a in &s.arrows[..2] {
                arrows.extend(a.from.into_iter().chain(a.to));
            }
            arrows.extend(origin.into_iter().chain(p));
            dots.extend(p);
        }
        s.frames = Some(Frames {
            name: name.clone(),
            times: (0..=FRAMES).map(|k| TAU / angle.rate.abs() * k as f64 / FRAMES as f64).collect(),
            at: 0,
            tracks: vec![Track { target: Target::Arrows, part: Part::All, data: arrows }, Track { target: Target::Points(dot), part: Part::All, data: dots }],
            texts: (0..=FRAMES).map(|k| state(phi(k))).collect(),
        });
    }
    let turned = C::new((2.0 * now).cos(), (2.0 * now).sin()) * dot_product;
    s.note(format!("‖v‖ = {} は回しても変わりません（今は{}）", number(size.sqrt()), state(now)));
    s.note(format!("共役を付けない v·v = {} は e^{{2i{name}}} 倍になります（今は {}）", shown(dot_product), shown(turned)));
    let (big, small) = (((size + dot_product.norm()) / 2.0).max(0.0).sqrt(), ((size - dot_product.norm()) / 2.0).max(0.0).sqrt());
    let zero = 1e-9 * (1.0 + size);
    s.note(if size <= zero {
        "v = 0 なので、回しても動きません".to_string()
    } else if dot_product.norm() <= zero {
        format!("v·v = 0 なので、通り道は半径 {} の円です（円偏光）", number(big))
    } else if small * small <= zero {
        format!("Re v と Im v が平行なので、通り道は長さ {} の線分です（直線偏光）", number(2.0 * big))
    } else {
        format!("通り道は、半径 {} と {} の楕円です（楕円偏光）", number(big), number(small))
    });
    Ok(s)
}
