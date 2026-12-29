//! 複素数の変数の極限と微分（文書 44）: $\lim_{z\to0}\frac{\bar z}z$ は近づく向きで値が違うので存在せず、$f(z)=\bar z$ は微分できない。
//! 実数の変数の規則（$\bar z=z$）のまま計算すると、どちらも 1 になってしまう。
//!
//! 複素数の変数と読むのは、文字が $z$・$w$・$\zeta$ で中身に共役・実部・虚部・偏角があるときと、近づく先（微分の点）が実数でないとき。
//! 絶対値だけなら、実数の値を出して「複素数なら」を添える。

use super::*;
use crate::eval::Program;
use crate::functions::Func;
use crate::parser::Constant;
use num_complex::Complex64 as C;

/// 複素数の変数の、ふつうの文字
fn usual(v: &str) -> bool {
    matches!(v, "z" | "w" | "zeta")
}

/// 変数 `v` の共役・実部・虚部・偏角があるか（`size` なら絶対値も）
fn plain(e: &Expr, v: &str, size: bool) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        if let Expr::Call(f, a) = x {
            let hit = matches!(f, Func::Conj | Func::Re | Func::Im | Func::Arg) || size && *f == Func::Abs;
            found.set(found.get() || hit && a.iter().any(|a| a.uses_var(v)));
        }
        None
    });
    found.get()
}

/// 変数 `v` の共役・実部・虚部・偏角・絶対値が無いか
pub(crate) fn analytic(e: &Expr, v: &str) -> bool {
    !plain(e, v, true)
}

/// i·h の積があるか
fn imaginary_step(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Mul, a, b) = x {
            let (i, h) = (|e: &Expr| matches!(e, Expr::Const(Constant::I)), |e: &Expr| matches!(e, Expr::Var(v) if v == "h"));
            found.set(found.get() || i(a) && h(b) || h(a) && i(b));
        }
        None
    });
    found.get()
}

fn point(re: Expr, im: Expr) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(re), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(im))))
}

fn text(v: C) -> String {
    let near = |v: f64| if v.abs() < 1e-6 { 0.0 } else { (v * 1e6).round() / 1e6 };
    crate::discrete::complex_letters::complex_text(C::new(near(v.re), near(v.im)))
}

/// 微分できない理由の文の中の言葉
pub(crate) const NOT_HOLOMORPHIC: &str = "複素数の関数として微分できません";

/// 複素数の変数の極限が ∞ のときの文の中の言葉
pub(crate) const EVERY_WAY: &str = "どの向きからでも";

/// 共役・絶対値などの無い式の、除去できる点での値（$\frac{(z-i)^2}{(z^2+1)^2}$ の導関数の $z=i$）。
/// 円を半分にするたびに値のばらつきも半分ほどになり、円の上の平均が続く 3 つの円でそろえば、その平均。
/// 小さい円では $0/0$ の桁落ちで値が乱れるので、大きい円から見て初めてそろう所を使う
fn removable(rings: &[Vec<C>]) -> Option<C> {
    let mean = |v: &Vec<C>| v.iter().sum::<C>() / v.len() as f64;
    let spread = |v: &Vec<C>| v.iter().map(|c| (c - mean(v)).norm()).fold(0.0, f64::max);
    rings.windows(4).find_map(|w| {
        let m: Vec<C> = w.iter().map(mean).collect();
        let size = m[3].norm().max(1.0);
        let shrinks = w.windows(2).all(|p| (0.05..0.6).contains(&(spread(&p[1]) / spread(&p[0]))));
        let agree = m[1..].windows(2).all(|p| (p[1] - p[0]).norm() <= 1e-11 * size);
        (shrinks && agree).then(|| m[2])
    })
}

/// 点のまわりの円の上の値から、極限を決める。円の上の平均は、正則な関数ではちょうど中心の値になる
pub(crate) fn toward(f: &Program, at: C, z: impl std::fmt::Display, analytic: bool) -> Result<C, String> {
    const TURN: usize = 16;
    let circle = |k: i32| {
        let r = 2f64.powi(-k);
        let points: Vec<C> = (0..TURN).map(|j| at + C::from_polar(r, std::f64::consts::TAU * j as f64 / TURN as f64)).collect();
        let (u, v): (Vec<f64>, Vec<f64>) = points.iter().map(|p| (p.re, p.im)).unzip();
        let mut out = vec![C::default(); TURN];
        f.eval_batch(&[&u, &v], &mut out);
        out
    };
    let rings: Vec<Vec<C>> = (3..=22).map(circle).collect();
    let whole = |v: &Vec<C>| v.iter().all(|c| c.re.is_finite() && c.im.is_finite());
    if rings.iter().filter(|v| whole(v)).count() < 15 {
        return Err("極限を数値計算で判定できません（点の近くに、値の無い所があります）".into());
    }
    let rings: Vec<Vec<C>> = rings.into_iter().filter(whole).collect();
    let mean = |v: &Vec<C>| v.iter().sum::<C>() / TURN as f64;
    let spread = |v: &Vec<C>| v.iter().map(|c| (c - mean(v)).norm()).fold(0.0, f64::max);
    let last = &rings[rings.len() - 1];
    let least = |v: &Vec<C>| v.iter().map(|c| c.norm()).fold(f64::INFINITY, f64::min);
    // どの向きからも大きくなる
    if rings.windows(2).all(|p| least(&p[1]) > 1.05 * least(&p[0])) && least(last) > 1e2 {
        return Err(format!("極限は有限の値になりません（絶対値が、{EVERY_WAY} +∞ に発散します。拡張した複素平面では ∞）"));
    }
    if let Some(v) = removable(&rings).filter(|_| analytic) {
        let near = |x: f64| if (x - (x * 1e9).round() / 1e9).abs() <= 1e-11 * v.norm().max(1.0) { (x * 1e9).round() / 1e9 } else { x };
        return Ok(C::new(near(v.re), near(v.im)));
    }
    let size = mean(last).norm().max(1.0);
    let half = &rings[rings.len() / 2];
    if spread(last) <= 1e-5 * size && (spread(last) <= 0.1 * spread(half) || spread(last) <= 1e-9 * size) {
        // 続く 2 つの円の平均が最も近い所の値
        let best = rings.windows(2).min_by(|p, q| (mean(&p[1]) - mean(&p[0])).norm().total_cmp(&(mean(&q[1]) - mean(&q[0])).norm())).map(|p| (mean(&p[1]), (mean(&p[1]) - mean(&p[0])).norm()));
        let (v, gap) = best.unwrap_or((mean(last), f64::INFINITY));
        if (mean(last) - v).norm() > 1e-4 * size {
            return Err("極限を数値計算で判定できません".into());
        }
        let near = |x: f64| {
            let round = (x * 1e9).round() / 1e9;
            if (x - round).abs() <= gap.max(1e-14 * size) * 4.0 { round } else { x }
        };
        return Ok(C::new(near(v.re), near(v.im)));
    }
    // 向きごとの値が落ち着いているのに、向きで違う
    let before = &rings[rings.len() - 4];
    // 向きごとの差が、同じ向きの値の揺れと変わらなければ、桁落ちの乱れかもしれない
    let moved = last.iter().zip(before).map(|(a, b)| (a - b).norm()).fold(0.0, f64::max);
    if spread(last) <= 1e-2 * size && spread(last) <= 10.0 * moved {
        return Err("極限を数値計算で判定できません（近くの値が、桁落ちで乱れます）".into());
    }
    // 正則な式で、大きい円ではそろっていくのに小さい円で乱れるのは、桁落ち
    if analytic && rings.windows(2).take(3).all(|p| spread(&p[1]) < 0.7 * spread(&p[0])) {
        return Err("極限を数値計算で判定できません（近くの値が、桁落ちで乱れます）".into());
    }
    if last.iter().zip(before).all(|(a, b)| (a - b).norm() <= 1e-3 * size) {
        let (a, b) = (0..TURN).flat_map(|a| (0..a).map(move |b| (b, a))).max_by(|p, q| (last[p.0] - last[p.1]).norm().total_cmp(&(last[q.0] - last[q.1]).norm())).unwrap_or((0, 4));
        let way = |j: usize| match j {
            0 => "実軸の右".to_string(),
            4 => "虚軸の上".to_string(),
            8 => "実軸の左".to_string(),
            12 => "虚軸の下".to_string(),
            j => format!("偏角 {}° の向き", crate::critical::num_text(22.5 * j as f64)),
        };
        // 実軸と虚軸で違えば、それで言う
        let (a, b) = if (last[0] - last[4]).norm() > 0.1 * (last[a] - last[b]).norm() { (0, 4) } else { (a, b) };
        return Err(format!("極限は存在しません（{z} を{}から近づけると {}、{}からは {}）", way(a), text(last[a]), way(b), text(last[b])));
    }
    Err("極限は存在しません（近づく向きや距離で値が揺れて、どの値にも近づきません）".into())
}

impl Expander<'_> {
    /// 実数の変数の、値が複素数の極限 $\lim_{t\to0}\frac{e^{it}-1}t=i$・$\lim_{n\to\infty}(1+\frac in)^n=e^i$。実部と虚部の極限から
    fn turned_limit(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
        use crate::functions::Func;
        if !matches!(op, "lim" | "seqlim") || matches!(body, Expr::Call(Func::Re | Func::Im | Func::Abs | Func::Arg, _)) {
            return None;
        }
        let far = args.first()?.infinity_sign();
        let at = match far {
            Some(_) => 0.0,
            None => isolated(|| self.scalar(&args[0])).ok().and_then(|t| self.constant_value(&t)).filter(|a| a.im == 0.0 && a.re.is_finite())?.re,
        };
        let mut local = "#turned".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        // 中身に積分があれば、式にできないので、虚部の極限が 0 でないかを見る
        let opened = isolated(|| self.limit_body(&body.substitute(&|n| (n == var).then(|| Expr::Var(local.clone()))))).ok();
        if !crate::oscillation::bare_i(opened.as_ref().unwrap_or(body)) || opened.as_ref().is_some_and(|f| !self.free_names(f, &local).is_empty()) {
            return None;
        }
        if let Some(opened) = &opened {
            let f = Program::compile_with(opened, &[&local], self.params).ok()?;
            let points: Vec<f64> = match far {
                Some(s) => [7.0, 40.0, 300.0].iter().map(|v| v * f64::from(s)).collect(),
                None => [0.1, 0.01, 1e-3, -0.1, -0.01, -1e-3].iter().map(|h| at + h).collect(),
            };
            let mut out = vec![C::default(); points.len()];
            f.eval_batch(&[&points], &mut out);
            if !out.iter().any(|v| v.is_finite() && v.im.abs() > 1e-9 * v.norm()) {
                return None;
            }
        }
        // 中の積分は、実部と虚部の積分に分けておく（標本ごとの積分は実数だけ）
        let split = if opened.is_none() { crate::oscillation::parted(body) } else { None };
        let mut part = |take: Func| {
            let inside = match (&split, take) {
                (Some((re, _)), Func::Re) => re.clone(),
                (Some((_, im)), _) => im.clone(),
                _ => Expr::Call(take, vec![body.clone()]),
            };
            let v = self.limit_value(op, var, args, &inside)?;
            let v = v.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| self.constant_value(&v).map(|v| v.re)).unwrap_or(f64::NAN);
            if v.is_finite() {
                Ok(v)
            } else {
                let name = if take == Func::Re { "実部" } else { "虚部" };
                Err(format!("極限は有限の値になりません（{name}が{}）", if v.is_nan() { "どの値にも近づきません" } else if v > 0.0 { " +∞ に発散します" } else { " −∞ に発散します" }))
            }
        };
        let value = part(Func::Im).and_then(|im| Ok(C::new(part(Func::Re)?, im)));
        match value {
            // i^n の「周期 4: 1, −0, −1, −0」は実部だけの列なので、出さない
            Err(e) if e.contains("振動") => Some(Err("振動のため、極限値を求められません（実部か虚部が揺れ続けます）".into())),
            Ok(v) if opened.is_none() && v.im == 0.0 => None,
            v => Some(v.map(complex_constant)),
        }
    }

    /// 複素数の変数の極限 $\lim_{z\to a}f(z)$ と、値が複素数の極限の値。値が実数の、実数の変数の極限なら None
    pub(super) fn complex_limit(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
        self.complex_variable_limit(op, var, args, body).or_else(|| self.turned_limit(op, var, args, body))
    }

    fn complex_variable_limit(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
        let [target] = args else { return None };
        if op != "lim" {
            return None;
        }
        let at = isolated(|| self.scalar(target)).ok().and_then(|t| self.constant_value(&t))?;
        if !at.re.is_finite() || !at.im.is_finite() {
            return None;
        }
        let mut local = "#complex".to_string();
        while body.uses_var(&local) {
            local.push('#');
        }
        let opened = isolated(|| self.limit_body(&body.substitute(&|n| (n == var).then(|| Expr::Var(local.clone()))))).ok()?;
        // ih と書いた h は、虚軸の向きの実数の刻み（複素ステップ Im f(x+ih)/h）
        if var == "h" && imaginary_step(body) {
            return None;
        }
        let own = var;
        let forced = var.starts_with(crate::derivatives::along::COMPLEX);
        let var = var.strip_prefix(crate::derivatives::along::COMPLEX).unwrap_or(var);
        let whole = forced || at.im != 0.0 || (usual(var) || var == "h") && plain(&opened, &local, false);
        if !whole && !(usual(var) && plain(&opened, &local, true)) || !self.free_names(&opened, &local).is_empty() {
            return None;
        }
        let f = opened.substitute(&|n| (n == local).then(|| point(Expr::Var("#u".into()), Expr::Var("#v".into()))));
        let f = Program::compile_with(&f, &["#u", "#v"], self.params).ok()?;
        f.used_params().iter().for_each(|p| note_param(p));
        let whole_function = analytic(&opened, &local);
        // 正則な式の標本が 0/0 の桁落ちで乱れるときは、展開の先頭から（検算 q11）
        let value = toward(&f, at, screen_name(var), whole_function).or_else(|e| {
            // （共役・絶対値などの入った式は、展開の側が断る）
            crate::exact::laurent_value::limit(body, own, target, self.params).ok_or(e)
        });
        if whole {
            return Some(value.map(complex_constant));
        }
        // 絶対値だけの式は、実数の極限のまま
        if let Err(e) = value {
            if e.starts_with("極限は存在しません") {
                add_note(&format!("{0} を実数と読みました。{0} が複素数なら、{e}", screen_name(var)));
            }
        }
        None
    }

    /// 導関数 $f'(a)$ の $f$（仮引数 `letter`、本体 `body` の引数は `v`）が、複素数の関数として微分できるか確かめる
    pub(super) fn differentiable(&mut self, name: &str, letter: &str, body: &Expr, v: &str, at: &Expr) -> Result<(), String> {
        let given = isolated(|| self.scalar(at)).ok().and_then(|a| self.constant_value(&a));
        let off = given.is_some_and(|a| a.im != 0.0);
        let sure = off && plain(body, v, true) || usual(letter) && plain(body, v, false);
        if !sure && !(usual(letter) && plain(body, v, true)) {
            return Ok(());
        }
        let f = body.substitute(&|n| (n == v).then(|| point(Expr::Var("#u".into()), Expr::Var("#v".into()))));
        let Ok(f) = isolated(|| self.scalar(&f)) else { return Ok(()) };
        let Ok(f) = Program::compile_with(&f, &["#u", "#v"], self.params) else { return Ok(()) };
        const H: f64 = 1e-5;
        // 実軸の向きと虚軸の向きの傾き
        let slopes = |a: C| {
            let (u, w) = ([a.re + H, a.re - H, a.re, a.re], [a.im, a.im, a.im + H, a.im - H]);
            let mut out = [C::default(); 4];
            f.eval_batch(&[&u, &w], &mut out);
            ((out[0] - out[1]) / (2.0 * H), (out[2] - out[3]) / C::new(0.0, 2.0 * H))
        };
        let points = match given {
            Some(a) => vec![a],
            None => vec![C::new(0.7, 0.4), C::new(-0.9, 1.3), C::new(1.6, -0.8)],
        };
        let bad = points.into_iter().find_map(|a| {
            let (p, q) = slopes(a);
            ((p - q).norm() > 1e-4 * p.norm().max(q.norm()).max(1.0)).then_some((a, p, q))
        });
        let Some((a, p, q)) = bad else { return Ok(()) };
        let z = screen_name(letter);
        let why = format!("{z} = {} で、実軸の向きの傾きは {}、虚軸の向きの傾きは {}", text(a), text(p), text(q));
        if !sure {
            add_note(&format!("{z} を実数として微分しました（複素数の関数としては微分できません: {why}）"));
            return Ok(());
        }
        Err(format!("{name} は、{}{NOT_HOLOMORPHIC}（{why}）。z と z̄ で分けた微分は ∂/∂z・∂/∂z̄ で書けます", if given.is_some() { "この点で" } else { "" }))
    }
}
