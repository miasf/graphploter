//! 次元の高い重積分（4 重以上）と、一部の変数だけの積分（周辺化）、条件の値（アイバーソンの括弧）の積分（mi1）。
//!
//! - 領域の条件 $g_i\ge0$ から、変数を内側から 1 つずつ消す（[`Expander::fibres`]）: 条件を $v$ の範囲 $\max_jl_j\le v\le\min_jh_j$ に解き、
//!   残りの変数の条件（判別式 ≥ 0・下の端 ≤ 上の端）を次の変数へ渡す
//! - **4 重以上の領域**（[`Expander::many_region`]）: 球・楕円体・単体・多面体は公式（[`crate::exact::dirichlet`]）、ほかは上の範囲の累次積分を、
//!   1 つの変数あたりの点の数を増やしながら（[`Grid`]）。範囲に直せない条件は、箱の中の準モンテカルロ法（[`Expander::scattered`]）。
//!   どちらも誤差を自分で見積もり、足りない桁は書かない（[`shown`]）
//! - **4 重以上の累次積分**（[`Expander::deep_integral`]）: 変数の分かれる積の和は、1 重の積分の積の和
//! - **周辺化**（[`Expander::marginal`]）: 積分しない変数が条件に残る $\int_{x^2+y^2+w^2\le4}1\,dw$ は、残る変数の式
//!   （$4-x^2-y^2\ge0$ なら $2\sqrt{4-x^2-y^2}$、それ以外 0）にする

use super::*;
use crate::diff::{add, div, mul, sub};
use crate::eval::Program;

/// 変数 1 つの範囲
struct Fibre {
    var: String,
    lows: Vec<Expr>,
    highs: Vec<Expr>,
    /// 抜ける区間 $(r_1,r_2)$ と、抜けるための条件 ≥ 0
    hole: Option<(Expr, Expr, Expr)>,
    /// この変数を使うが、範囲に直せず、この変数で積む前に中身へ掛ける条件（≥ 0 でなければ 0）
    guards: Vec<Expr>,
}

/// 変数を消す順（内側から）と、範囲に直せなかった条件
struct Fibres {
    order: Vec<Fibre>,
    /// 範囲に直せなかった、書いてある条件（≥ 0）
    masks: Vec<Expr>,
    /// 積分の変数を全部消した後に残った条件（≥ 0）
    left: Vec<Expr>,
    /// どれかの変数の端が片方しか無い
    open: bool,
}

/// 1 つの段: 変数・下の端・上の端・抜ける区間
type Level = (String, Vec<Expr>, Vec<Expr>, Option<(Expr, Expr, Expr)>);

impl Fibres {
    /// 外側から
    fn levels(&self) -> Vec<Level> {
        self.order.iter().rev().map(|x| (x.var.clone(), x.lows.clone(), x.highs.clone(), x.hole.clone())).collect()
    }

    /// 少ないほどよい
    fn cost(&self) -> usize {
        100 * self.masks.len() + 10 * usize::from(self.open) + self.order.iter().map(|f| f.guards.len()).sum::<usize>()
    }
}

/// 条件 $g\ge0$。`implied` は、内側の範囲の「下の端 ≤ 上の端」から出たもの（内側の積分が 0 になるので、使わなくても値は変わらない）
#[derive(Clone)]
struct Need {
    g: Expr,
    implied: bool,
}

/// 条件 1 つを変数の範囲に直したもの
struct Bounds {
    lows: Vec<Expr>,
    highs: Vec<Expr>,
    hole: Option<(Expr, Expr, Expr)>,
    rest: Vec<Need>,
}

fn call(f: Func, a: Vec<Expr>) -> Expr {
    Expr::Call(f, a)
}

fn negated(e: &Expr) -> Expr {
    match e {
        Expr::Num(v) => Expr::Num(-v),
        Expr::Neg(a) => (**a).clone(),
        e => Expr::Neg(Box::new(e.clone())),
    }
}

/// 条件（左 ≤ 右）の並びを $g\ge0$ の並びに。min でまとめた「かつ」（名前の集合 $(x,y)\in D$ の条件）は 1 つずつに、
/// 値の無い所を外にする max(−∞, g)（[`crate::diff::nan_outside`]）は中身に
fn needs_of(pairs: &[(Expr, bool, Expr)]) -> Vec<Need> {
    fn put(g: Expr, out: &mut Vec<Need>) {
        match g {
            Expr::Call(Func::Min, v) => v.into_iter().for_each(|g| put(g, out)),
            Expr::Call(Func::Max, mut v) if v.len() == 2 && v[0] == Expr::Num(f64::NEG_INFINITY) => put(v.remove(1), out),
            g => out.push(Need { g, implied: false }),
        }
    }
    let mut out = Vec::new();
    for (l, _, r) in pairs {
        if l.infinity_sign() == Some(-1) || r.infinity_sign() == Some(1) {
            continue;
        }
        put(if *l == Expr::Num(0.0) { r.clone() } else { sub(r.clone(), l.clone()) }, &mut out);
    }
    out
}

/// 条件が全部成り立てば `value`、そうでなければ 0
fn when(conds: Vec<Expr>, value: Expr) -> Expr {
    if conds.is_empty() {
        return value;
    }
    let mut args = vec![Expr::Num(conds.len() as f64), Expr::Num(0.0)];
    args.extend(conds);
    args.extend([value, Expr::Num(0.0), Expr::Num(0.0), Expr::Num(0.0)]);
    call(Func::Piece, args)
}

fn fold(es: &[Expr], f: Func) -> Option<Expr> {
    es.iter().cloned().reduce(|a, b| call(f, vec![a, b]))
}

/// 値と誤差の見積もりから、書いてよい桁だけの数と、誤差の文
fn shown(value: f64, error: f64) -> (f64, Option<String>) {
    if error <= 1e-10 * value.abs().max(1e-300) || error <= 1e-14 {
        return (value, None);
    }
    let place = error.log10().ceil() as i32;
    // 10 の累乗を掛けて丸める（0.1 の刻みで割ると端数が残る）
    let kept = format!("{value:.*}", (-place).max(0) as usize).parse().unwrap_or(value);
    let kept = if place > 0 { (value / 10f64.powi(place)).round() * 10f64.powi(place) } else { kept };
    (kept, Some(format!("数値積分。誤差の目安 ±{}", crate::equation::format_number(10f64.powi(place)))))
}

/// 1 つの塊で計算する点の数
const CHUNK: usize = 8192;
/// 変数 1 つあたりの点の数（増やしながら比べる）
const ORDERS: [usize; 15] = [4, 6, 8, 10, 12, 16, 20, 24, 32, 40, 48, 64, 96, 128, 192];
/// 1 つの点の数の段で計算してよい点の数（これを超える段へは進まない。値は、そこまでの誤差で書く）
const MAX_POINTS: f64 = 2e7;

/// 範囲の端が全部決まる累次積分の、点の和
struct Grid {
    /// 外側から: 下の端・上の端・抜ける区間（r₁, r₂, 抜けるか ≥ 0）
    levels: Vec<(Vec<Program>, Vec<Program>, Option<[Program; 3]>)>,
    f: Program,
    masks: Vec<Program>,
    /// 0 で折れる（絶対値を使う）ので、0 で分ける
    split: bool,
}

impl Grid {
    fn end(progs: &[Program], cols: &[&[f64]], from: f64, pick: fn(f64, f64) -> f64, len: usize) -> Vec<f64> {
        let mut all = vec![from; len];
        let mut out = vec![0.0; len];
        for p in progs {
            p.eval_batch_real(cols, &mut out);
            for (a, v) in all.iter_mut().zip(&out) {
                *a = if v.is_nan() || a.is_nan() { f64::NAN } else { pick(*a, *v) };
            }
        }
        all
    }

    /// 1 つの変数に m 点ずつ置いた和。中身の値が無い点があれば None
    fn sum(&self, m: usize) -> Option<f64> {
        let rule = gauss_legendre(m);
        self.sweep(0, Vec::new(), vec![1.0], &rule)
    }

    fn sweep(&self, level: usize, cols: Vec<Vec<f64>>, weights: Vec<f64>, rule: &(Vec<f64>, Vec<f64>)) -> Option<f64> {
        let len = weights.len();
        let ins: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let Some((lows, highs, hole)) = self.levels.get(level) else {
            let mut out = vec![0.0; len];
            self.f.eval_batch_real(&ins, &mut out);
            let mut inside = vec![true; len];
            let mut g = vec![0.0; len];
            for p in &self.masks {
                p.eval_batch_real(&ins, &mut g);
                inside.iter_mut().zip(&g).for_each(|(i, v)| *i &= *v >= 0.0);
            }
            let mut total = 0.0;
            for ((v, w), i) in out.iter().zip(&weights).zip(inside) {
                if i && *w != 0.0 {
                    if !v.is_finite() {
                        return None;
                    }
                    total += v * w;
                }
            }
            return Some(total);
        };
        let lo = Self::end(lows, &ins, f64::NEG_INFINITY, f64::max, len);
        let hi = Self::end(highs, &ins, f64::INFINITY, f64::min, len);
        let gap = hole.as_ref().map(|h| [0, 1, 2].map(|k| Self::end(&h[k..=k], &ins, 0.0, |_, v| v, len)));
        let mut total = 0.0;
        let mut next: Vec<Vec<f64>> = vec![Vec::new(); level + 1];
        let mut ws: Vec<f64> = Vec::new();
        for j in 0..len {
            if !(lo[j] < hi[j]) {
                continue;
            }
            let mut spans = vec![(lo[j], hi[j])];
            if let Some([a, b, d]) = &gap {
                if d[j] > 0.0 && a[j] < b[j] {
                    spans = vec![(lo[j], hi[j].min(a[j])), (lo[j].max(b[j]), hi[j])];
                }
            }
            if self.split || lo[j].is_infinite() && hi[j].is_infinite() {
                spans = spans.into_iter().flat_map(|(a, b)| if a < 0.0 && b > 0.0 { vec![(a, 0.0), (0.0, b)] } else { vec![(a, b)] }).collect();
            }
            for (a, b) in spans.into_iter().filter(|(a, b)| a < b) {
                for (s, w) in rule.0.iter().zip(&rule.1) {
                    // t = sin(πs/2): 端で √ の形になる中身がなめらかになる
                    let (t, dt) = (0.5 * std::f64::consts::PI * s).sin_cos();
                    let dt = 0.5 * std::f64::consts::PI * dt;
                    let (x, dx) = if a.is_finite() && b.is_finite() {
                        let h = 0.5 * (b - a);
                        (0.5 * (a + b) + h * t, h * dt)
                    } else {
                        let u = 0.5 * (1.0 + t);
                        let far = u / (1.0 - u);
                        let d = 0.5 * dt / ((1.0 - u) * (1.0 - u));
                        (if a.is_finite() { a + far } else { b - far }, d)
                    };
                    for (n, c) in next.iter_mut().zip(cols.iter().map(|c| c[j]).chain([x])) {
                        n.push(c);
                    }
                    ws.push(weights[j] * w * dx);
                }
            }
            if ws.len() >= CHUNK || j + 1 == len {
                total += self.sweep(level + 1, std::mem::replace(&mut next, vec![Vec::new(); level + 1]), std::mem::take(&mut ws), rule)?;
            }
        }
        if !ws.is_empty() {
            total += self.sweep(level + 1, next, ws, rule)?;
        }
        Some(total)
    }

    /// 点を増やしながらの (値, 誤差の見積もり)。頼みの持ち時間を過ぎたら、続きは次の頼みで（[`crate::timing`]）
    fn refine(&self, key: &str) -> Option<(f64, f64)> {
        use crate::timing::{job, note_unfinished, resume, save, Resumed};
        let mut seen: Vec<f64> = match resume::<Vec<f64>>(key) {
            Resumed::Done(v) => return estimate(&v),
            Resumed::Paused(v) => {
                note_unfinished(&format!("1 つの変数に {} 点まで", ORDERS[v.len() - 1]));
                return estimate(&v);
            }
            Resumed::Continue(v) => v.unwrap_or_default(),
        };
        let time = job();
        while let Some(m) = ORDERS.get(seen.len()) {
            if seen.len() >= 3 && (*m as f64).powi(self.levels.len() as i32) > MAX_POINTS {
                break;
            }
            seen.push(self.sum(*m)?);
            if let [.., a, b, c] = seen.as_slice() {
                let size = 1e-12 * c.abs();
                if (c - b).abs() <= size && (b - a).abs() <= size {
                    break;
                }
            }
            if seen.len() >= 3 && time.out_of_time() && ORDERS.get(seen.len()).is_some_and(|m| (*m as f64).powi(self.levels.len() as i32) <= MAX_POINTS) {
                note_unfinished(&format!("1 つの変数に {m} 点まで"));
                let now = estimate(&seen);
                save(key, seen, false);
                return now;
            }
        }
        let out = estimate(&seen);
        save(key, seen, true);
        out
    }
}

/// 点を増やした値の並びから、最後の値と誤差（最後の 2 回の動きの大きい方）
fn estimate(seen: &[f64]) -> Option<(f64, f64)> {
    match seen {
        [.., a, b, c] => Some((*c, (c - b).abs().max(0.1 * (b - a).abs()))),
        _ => None,
    }
}

/// 値が無い所のある積分の誤り
const UNDEFINED: &str = "積分する範囲の中に、中身の値が決まらない所があります";
const ENDLESS: &str = "積分する領域が限りなく広がっていて、収束を確かめられません（発散するか、とても遅く 0 に近づきます）";

impl Expander<'_> {
    /// 積分の変数でもスライダーでもない文字（座標・定義の引数）
    fn outside(&self, es: &[&Expr], vars: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for e in es {
            e.collect_vars(&mut out);
        }
        out.retain(|v| !vars.contains(v) && !self.params.contains_key(v));
        out.sort();
        out.dedup();
        out
    }

    /// [`Self::outside`] のうち、決まっていない文字（座標・媒介変数・定義の引数・外側の積分の変数でない）
    fn unknown<'e>(&self, others: &'e [String]) -> Option<&'e String> {
        let known = |v: &str| v.starts_with('#') || crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || matches!(v, "r" | "theta" | "phi" | "rho");
        others.iter().find(|v| self.int_depth == 0 && !known(v))
    }

    /// 使ったスライダーを記録する（条件の係数は、読んだときの値で範囲に直すので、式に残らない）
    fn note_inside(&self, es: &[&Expr]) {
        let mut used = Vec::new();
        es.iter().for_each(|e| e.collect_vars(&mut used));
        used.iter().filter(|n| self.params.contains_key(*n)).for_each(|n| note_param(n));
    }

    /// 条件 $g\ge0$ を `v` の範囲に。直せなければ None
    fn solved(&self, g: &Expr, v: &str, names: &[&str]) -> Option<Bounds> {
        let mut out = Bounds { lows: Vec::new(), highs: Vec::new(), hole: None, rest: Vec::new() };
        // 式の形で読む（標本の点だけで 2 次式と決めると、sin(200πs) を 0 とみる）
        let number = |e: &Expr| self.constant_value(e).filter(|c| c.im == 0.0 && !names.iter().any(|n| e.uses_var(n))).map(|c| c.re);
        let mut parts = coefficients(g, v).unwrap_or_default();
        while parts.len() > 1 && parts.last().and_then(number) == Some(0.0) {
            parts.pop();
        }
        if (1..=3).contains(&parts.len()) {
            let mut at = |k: usize| if k < parts.len() { std::mem::replace(&mut parts[k], Expr::Num(0.0)) } else { Expr::Num(0.0) };
            let (c, b, a) = (at(0), at(1), number(&at(2))?);
            let known = number(&b);
            let b = known.map_or(b, Expr::Num);
            if a == 0.0 {
                match known {
                    Some(k) if k > 0.0 => out.lows.push(div(negated(&c), Expr::Num(k))),
                    Some(k) if k < 0.0 => out.highs.push(div(c, Expr::Num(-k))),
                    Some(_) => out.rest.push(Need { g: c, implied: false }),
                    None => return None,
                }
                return Some(out);
            }
            // b = 0 なら ±√(c/−a)、ほかは根の公式
            let (r1, r2, disc) = if known == Some(0.0) {
                let square = div(if a < 0.0 { c } else { negated(&c) }, Expr::Num(a.abs()));
                let root = call(Func::Sqrt, vec![square.clone()]);
                (negated(&root), root, square)
            } else {
                let disc = sub(mul(b.clone(), b.clone()), mul(Expr::Num(4.0 * a), c));
                let root = call(Func::Sqrt, vec![disc.clone()]);
                let (mid, width) = (div(negated(&b), Expr::Num(2.0 * a)), div(root, Expr::Num(2.0 * a.abs())));
                (sub(mid.clone(), width.clone()), add(mid, width), disc)
            };
            if a < 0.0 {
                out.lows.push(r1);
                out.highs.push(r2);
                out.rest.push(Need { g: disc, implied: true });
            } else {
                out.hole = Some((r1, r2, disc));
            }
            return Some(out);
        }
        let (lows, highs, conds) = isolate(g, v)?;
        out.rest = conds.into_iter().map(|g| Need { g, implied: false }).collect();
        (out.lows, out.highs) = (lows, highs);
        Some(out)
    }

    /// 変数を内側から消す順を探す。書いてある条件がどれも範囲に直る順があれば、それ。領域が空と分かれば Err(())
    fn fibres(&self, vars: &[String], needs: Vec<Need>, others: &[String]) -> Result<Fibres, ()> {
        let mut tries = 400usize;
        self.fibres_within(vars, needs, others, &mut tries)
    }

    fn fibres_within(&self, vars: &[String], needs: Vec<Need>, others: &[String], tries: &mut usize) -> Result<Fibres, ()> {
        let names: Vec<&str> = vars.iter().chain(others).map(String::as_str).collect();
        // 数だけの条件
        let mut open: Vec<Need> = Vec::new();
        for n in needs {
            match self.numeric_value(&n.g).filter(|_| !names.iter().any(|v| n.g.uses_var(v))) {
                Some(v) if v.im == 0.0 && v.re >= 0.0 => {}
                Some(_) => return Err(()),
                None => {
                    if !open.iter().any(|o| o.g == n.g) {
                        open.push(n);
                    }
                }
            }
        }
        if vars.is_empty() {
            return Ok(Fibres { order: Vec::new(), masks: Vec::new(), left: open.into_iter().map(|n| n.g).collect(), open: false });
        }
        let mut best: Option<Fibres> = None;
        for k in (0..vars.len()).rev() {
            if best.is_some() && *tries == 0 {
                break;
            }
            *tries = tries.saturating_sub(1);
            let v = vars[k].as_str();
            let mut fibre = Fibre { var: v.into(), lows: Vec::new(), highs: Vec::new(), hole: None, guards: Vec::new() };
            let (mut masks, mut rest) = (Vec::new(), Vec::new());
            let mut pairs: Vec<(usize, usize)> = Vec::new();
            for n in &open {
                if !n.g.uses_var(v) {
                    rest.push(n.clone());
                    continue;
                }
                match self.solved(&n.g, v, &names) {
                    Some(b) if b.hole.is_none() || fibre.hole.is_none() => {
                        // 2 次式の 2 つの根: 下の端 ≤ 上の端は判別式で足りる
                        if b.rest.iter().any(|n| n.implied) {
                            pairs.push((fibre.lows.len(), fibre.highs.len()));
                        }
                        fibre.lows.extend(b.lows);
                        fibre.highs.extend(b.highs);
                        fibre.hole = fibre.hole.or(b.hole);
                        rest.extend(b.rest);
                    }
                    _ if n.implied => fibre.guards.push(n.g.clone()),
                    _ => masks.push(n.g.clone()),
                }
            }
            // 下の端 ≤ 上の端
            for (i, l) in fibre.lows.iter().enumerate() {
                for (j, h) in fibre.highs.iter().enumerate() {
                    if pairs.contains(&(i, j)) {
                        continue;
                    }
                    rest.push(Need {
                        g: match if *l == negated(h) { h.clone() } else { sub(h.clone(), l.clone()) } {
                            Expr::Call(Func::Sqrt, a) if a.len() == 1 => a[0].clone(),
                            g => g,
                        },
                        implied: true,
                    });
                }
            }
            let one_sided = fibre.lows.is_empty() || fibre.highs.is_empty();
            let outer: Vec<String> = vars.iter().filter(|w| *w != v).cloned().collect();
            let mut found = self.fibres_within(&outer, rest, others, tries)?;
            found.order.insert(0, fibre);
            found.masks.extend(masks);
            found.open |= one_sided;
            let cost = found.cost();
            if best.as_ref().is_none_or(|b| cost < b.cost()) {
                best = Some(found);
            }
            if cost == 0 {
                break;
            }
        }
        best.ok_or(())
    }

    /// 公式（球・楕円体・単体・多面体）で分かる値
    fn by_formula(&self, vars: &[String], needs: &[Need], f: &Expr) -> Option<f64> {
        use crate::exact::term::Term;
        let own: Vec<(String, Term)> = vars.iter().map(|v| (v.clone(), Term::Sym(v.clone()))).collect();
        let mut c = crate::exact::convert::Converter::new(self.defs, self.params);
        let t = crate::exact::with_work_limit(400_000, || {
            let conds = needs.iter().map(|n| c.term_with(own.clone(), &n.g).ok()).collect::<Option<Vec<_>>>()?;
            crate::exact::dirichlet::region(&c.term_with(own.clone(), f).ok()?, vars, &conds)
        })
        .0?;
        let (re, im) = crate::exact::ball::value(&t, 80).ok()?.to_f64();
        (im == 0.0 && re.is_finite()).then_some(re)
    }

    /// 4 変数以上の領域の上の積分。`pairs` は条件（左 ≤ 右）
    pub(super) fn many_region(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Result<Expr, String> {
        let needs: Vec<Need> = needs_of(pairs);
        let depth = self.int_depth;
        self.int_depth += vars.len();
        let f = self.scalar(body);
        self.int_depth = depth;
        let f = f?;
        if matches!(f, Expr::Tuple(_) | Expr::List(..)) {
            return Err("積分する式は、数の値の式にしてください".into());
        }
        let all: Vec<&Expr> = needs.iter().map(|n| &n.g).chain([&f]).collect();
        self.note_inside(&all);
        mark_numeric();
        let others = self.outside(&all, vars);
        if let Some(v) = self.unknown(&others) {
            return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
        }
        if !others.is_empty() {
            return self.fibre_value(vars, needs, &others, f)?.ok_or_else(|| {
                format!("{} だけで積分するとき、範囲を {} の式に直せない条件です（条件を、積分する変数の範囲で書いてください）", vars.join("・"), others.iter().map(|v| screen_name(v)).collect::<Vec<_>>().join("・"))
            });
        }
        let formula = self.by_formula(vars, &needs, &f);
        let Ok(plan) = self.fibres(vars, needs.clone(), &[]) else { return Ok(Expr::Num(0.0)) };
        if let Some(v) = formula {
            if plan.masks.is_empty() && !plan.open && !self.agrees(&plan, &f, v) {
                return Err("公式の値と数値積分が食い違ったので、値を出しません".into());
            }
            return Ok(Expr::Num(v));
        }
        if !plan.masks.is_empty() {
            return self.scattered(vars, &needs, &f);
        }
        if plan.order.iter().all(|x| x.guards.is_empty() && x.hole.is_none() && x.lows.iter().chain(&x.highs).all(|e| self.constant_value(e).is_some())) {
            // 箱
            let ends = plan.order.iter().rev().map(|x| {
                let end = |es: &[Expr], pick: fn(f64, f64) -> f64, none: f64| Expr::Num(es.iter().filter_map(|e| self.constant_value(e)).map(|c| c.re).reduce(pick).unwrap_or(none));
                (x.var.clone(), end(&x.lows, f64::max, f64::NEG_INFINITY), end(&x.highs, f64::min, f64::INFINITY))
            }).collect::<Vec<_>>();
            if let Some(v) = self.apart(&ends, &f)? {
                return Ok(v);
            }
        }
        self.gridded(plan.levels(), &f, plan.open)
    }

    /// 公式の値が、粗い点の和（1 つの変数に 6〜8 点。$\int\lvert f\rvert$ の 5% まで）と合うか。点の和が作れなければ真
    fn agrees(&self, plan: &Fibres, f: &Expr, v: f64) -> bool {
        let levels = plan.levels();
        let m = match levels.len() {
            0..=5 => 8,
            6 | 7 => 6,
            // 点の数が多すぎる次元では、公式だけ
            _ => return true,
        };
        let sum = |f: &Expr, m: usize| self.grid(&levels, f).ok().and_then(|g| g.sum(m));
        match (sum(f, m), sum(f, m - 2), sum(&call(Func::Abs, vec![f.clone()]), m)) {
            // 点の和そのものが動いている分（中心で発散する 1/r² など）は、許しに足す
            (Some(a), Some(b), Some(size)) => (a - v).abs() <= 0.05 * size + 10.0 * (a - b).abs() + 1e-12,
            _ => true,
        }
    }

    /// スライダーの値の並び（覚えた計算の鍵）
    fn settings(&self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = self.params.iter().map(|(k, v)| (k.clone(), format!("{v:?}"))).collect();
        v.sort();
        v
    }

    fn grid(&self, levels: &[Level], f: &Expr) -> Result<Grid, String> {
        let names: Vec<String> = levels.iter().map(|l| l.0.clone()).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let prog = |e: &Expr, k: usize| Program::compile_with(e, &names[..k], self.params);
        let split = std::cell::Cell::new(false);
        let look = |e: &Expr| {
            e.rewrite(&|x| {
                split.set(split.get() || matches!(x, Expr::Call(Func::Abs, _)));
                None
            });
        };
        look(f);
        let mut grid = Grid { levels: Vec::new(), f: prog(f, names.len())?, masks: Vec::new(), split: false };
        for (k, (_, lows, highs, hole)) in levels.iter().enumerate() {
            lows.iter().chain(highs).for_each(look);
            let several = |es: &[Expr]| es.iter().map(|e| prog(e, k)).collect::<Result<Vec<_>, _>>();
            let hole = match hole {
                Some((a, b, d)) => Some([prog(a, k)?, prog(b, k)?, prog(d, k)?]),
                None => None,
            };
            grid.levels.push((several(lows)?, several(highs)?, hole));
        }
        grid.split = split.get();
        Ok(grid)
    }

    /// 端の決まった累次積分（外側から）の値を、点の和で
    fn gridded(&mut self, levels: Vec<Level>, f: &Expr, open: bool) -> Result<Expr, String> {
        let grid = self.grid(&levels, f)?;
        let key = crate::timing::digest(&[&"many integral", &levels, f, &self.settings()]);
        let (v, error) = grid.refine(&key).ok_or(UNDEFINED)?;
        if !v.is_finite() || open && error > 1e-4 * v.abs().max(1e-12) {
            return Err(ENDLESS.into());
        }
        let (v, note) = shown(v, error);
        if let Some(n) = note {
            APPROX.with(|a| *a.borrow_mut() = true);
            add_note(&n);
        }
        Ok(Expr::Num(v))
    }

    /// 範囲に直せない条件の領域: 領域を囲む箱を点で探し、その中の準モンテカルロ法（ずらした格子 16 組の散らばりが誤差の目安）
    fn scattered(&mut self, vars: &[String], needs: &[Need], f: &Expr) -> Result<Expr, String> {
        let n = vars.len();
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let key = crate::timing::digest(&[&"scattered integral", &needs.iter().map(|c| &c.g).collect::<Vec<_>>(), f, &self.settings()]);
        let conds = needs.iter().map(|c| Program::compile_with(&c.g, &names, self.params)).collect::<Result<Vec<_>, _>>()?;
        let f = Program::compile_with(f, &names, self.params)?;
        // 黄金比を n 次元にした数 φ（φ^{n+1} = φ + 1）の逆数のべきの刻み
        let mut phi = 1.5f64;
        for _ in 0..60 {
            phi = (1.0 + phi).powf(1.0 / (n as f64 + 1.0));
        }
        let steps: Vec<f64> = (1..=n).map(|k| phi.powi(-(k as i32))).collect();
        let points = |lo: &[f64], hi: &[f64], from: usize, count: usize, shift: f64| -> Vec<Vec<f64>> {
            (0..n).map(|k| (from..from + count).map(|i| lo[k] + (hi[k] - lo[k]) * (shift * (k as f64 + 1.0) * 0.754_877_666 + (i as f64 + 0.5) * steps[k]).fract()).collect()).collect()
        };
        let inside = |cols: &[Vec<f64>]| -> Vec<bool> {
            let ins: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut ok = vec![true; cols[0].len()];
            let mut g = vec![0.0; ok.len()];
            for p in &conds {
                p.eval_batch_real(&ins, &mut g);
                ok.iter_mut().zip(&g).for_each(|(o, v)| *o &= *v >= 0.0);
            }
            ok
        };
        // 点の入る範囲。入らなければ None
        let reach = |lo: &[f64], hi: &[f64], shift: f64| -> Option<(Vec<f64>, Vec<f64>)> {
            let cols = points(lo, hi, 0, 1 << 16, shift);
            let ok = inside(&cols);
            let hit = |c: &Vec<f64>| c.iter().zip(&ok).filter(|(_, o)| **o).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (v, _)| (a.min(*v), b.max(*v)));
            let ends: Vec<(f64, f64)> = cols.iter().map(hit).collect();
            ends[0].0.is_finite().then(|| ends.into_iter().unzip())
        };
        let mut size = 1.0 / 64.0;
        let mut found = None;
        let mut widest = 0.0f64;
        while size <= 1e7 {
            if let Some((lo, hi)) = reach(&vec![-size; n], &vec![size; n], 0.3) {
                widest = size;
                let most = lo.iter().chain(&hi).fold(0.0f64, |m, v| m.max(v.abs()));
                if most < 0.5 * size {
                    found = Some((lo, hi));
                    break;
                }
            } else if found.is_none() && widest > 0.0 {
                // 前の箱には点が入り、広げた箱では領域が点の間に隠れた
                found = Some((vec![-widest; n], vec![widest; n]));
                break;
            }
            size *= 2.0;
        }
        let Some((mut lo, mut hi)) = found else {
            return Err(if widest > 0.0 { ENDLESS.into() } else { "積分する領域が見つかりません（空か、とても小さいか、原点からとても遠くにあります）".to_string() });
        };
        for k in 0..12 {
            let margin: Vec<f64> = lo.iter().zip(&hi).map(|(a, b)| 0.1 * (b - a)).collect();
            let (a, b): (Vec<f64>, Vec<f64>) = (lo.iter().zip(&margin).map(|(v, m)| v - m).collect(), hi.iter().zip(&margin).map(|(v, m)| v + m).collect());
            let Some((c, d)) = reach(&a, &b, 0.1 + 0.07 * f64::from(k)) else { break };
            let grown = c.iter().zip(&lo).any(|(c, l)| c < l) || d.iter().zip(&hi).any(|(d, h)| d > h);
            lo.iter_mut().zip(c).for_each(|(l, c)| *l = l.min(c));
            hi.iter_mut().zip(d).for_each(|(h, d)| *h = h.max(d));
            if !grown && k > 2 {
                break;
            }
        }
        for (l, h) in lo.iter_mut().zip(hi.iter_mut()) {
            let m = 0.05 * (*h - *l);
            (*l, *h) = (*l - m, *h + m);
        }
        let volume: f64 = lo.iter().zip(&hi).map(|(a, b)| b - a).product();
        const GROUPS: usize = 16;
        /// 1 組あたりの点の数
        const POINTS: usize = 1 << 18;
        use crate::timing::{resume, save, Resumed};
        // 頼みの持ち時間を過ぎたら、続きは次の頼みで（機械の速さで値が変わらないように、点の数は決まった数まで足す）
        let (mut count, mut sums, paused) = match resume::<(usize, [f64; GROUPS])>(&key) {
            Resumed::Done((c, s)) => (c, s, false),
            Resumed::Paused((c, s)) => (c, s, true),
            Resumed::Continue(s) => s.map_or((0, [0.0; GROUPS], false), |(c, s)| (c, s, false)),
        };
        let time = crate::timing::job();
        while count < POINTS && !paused {
            for (g, sum) in sums.iter_mut().enumerate() {
                let cols = points(&lo, &hi, count, 1 << 14, (g as f64 + 0.5) / GROUPS as f64);
                let ok = inside(&cols);
                let ins: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
                let mut out = vec![0.0; ok.len()];
                f.eval_batch_real(&ins, &mut out);
                for (v, _) in out.iter().zip(&ok).filter(|(_, o)| **o) {
                    if !v.is_finite() {
                        return Err(UNDEFINED.into());
                    }
                    *sum += v;
                }
            }
            count += 1 << 14;
            save(&key, (count, sums), count >= POINTS);
            if time.out_of_time() {
                break;
            }
        }
        if count < POINTS {
            crate::timing::note_unfinished(&format!("準モンテカルロ法の {} 点まで", crate::timing::count_text((count * GROUPS) as f64)));
        }
        let values = sums.map(|s| s * volume / count as f64);
        let mean = values.iter().sum::<f64>() / GROUPS as f64;
        let spread = (values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / ((GROUPS - 1) * GROUPS) as f64).sqrt();
        let (v, note) = shown(mean, (3.0 * spread).max(1e-6 * mean.abs()));
        APPROX.with(|a| *a.borrow_mut() = true);
        if let Some(n) = note {
            add_note(&n);
        }
        Ok(Expr::Num(v))
    }

    /// 4 重以上の累次積分 $\int\!\!\int\!\!\int\!\!\int$。ここで求められない形は None（今までの道へ）
    pub(super) fn deep_integral(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Expr>, String> {
        if self.int_depth > 0 || self.probing_limit || self.limit_sample_depth > 0 {
            return Ok(None);
        }
        let mut chain = vec![(var, args)];
        let mut inner = body;
        while let Expr::Binder { op, var, args, body } = inner {
            if op != "int" || args.len() != 2 || chain.iter().any(|(v, _)| v == var) {
                break;
            }
            chain.push((var, args));
            inner = body;
        }
        if chain.len() < 4 || has_integral(inner) {
            return Ok(None);
        }
        self.int_depth += chain.len();
        let read = (|| {
            let ends = chain.iter().map(|(v, a)| Ok((v.to_string(), self.scalar(&a[0])?, self.scalar(&a[1])?))).collect::<Result<Vec<_>, String>>()?;
            Ok::<_, String>((ends, self.scalar(inner)?))
        })();
        self.int_depth -= chain.len();
        let (ends, f) = read?;
        let own: Vec<String> = ends.iter().map(|e| e.0.clone()).collect();
        let all: Vec<&Expr> = ends.iter().flat_map(|(_, a, b)| [a, b]).chain([&f]).collect();
        if crate::parser::uses_i(&f) {
            return Ok(None);
        }
        self.note_inside(&all);
        if !ends.iter().any(|(_, a, b)| own.iter().any(|v| a.uses_var(v) || b.uses_var(v))) {
            if let Some(v) = self.apart(&ends, &f)? {
                return Ok(Some(v));
            }
        }
        if !self.outside(&all, &own).is_empty() {
            return Ok(None);
        }
        // 端の大小で符号の変わる積分は、点の和が 0 にしてしまうので、今までの道で
        let (mut sign, mut levels) = (1.0, Vec::new());
        for (v, a, b) in ends {
            let real = |e: &Expr| e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| self.constant_value(e).map(|c| c.re));
            let (a, b) = match (real(&a), real(&b)) {
                (Some(x), Some(y)) if x > y => {
                    sign = -sign;
                    (b, a)
                }
                _ => (a, b),
            };
            levels.push((v, a, b));
        }
        if !self.ordered(&levels) {
            return Ok(None);
        }
        let open = levels.iter().any(|(_, a, b)| a.infinity_sign().is_some() || b.infinity_sign().is_some());
        let finite = |e: Expr| if e.infinity_sign().is_some() { Vec::new() } else { vec![e] };
        mark_numeric();
        let v = self.gridded(levels.into_iter().map(|(v, a, b)| (v, finite(a), finite(b), None)).collect(), &f, open)?;
        Ok(Some(mul(Expr::Num(sign), v)))
    }

    /// 端が外側の変数の式の累次積分で、どこでも「下の端 ≤ 上の端」か（外側の範囲の中の点で確かめる）
    fn ordered(&self, levels: &[(String, Expr, Expr)]) -> bool {
        let names: Vec<&str> = levels.iter().map(|l| l.0.as_str()).collect();
        let mut points: Vec<Vec<f64>> = vec![Vec::new(); 1];
        for (k, (_, a, b)) in levels.iter().enumerate() {
            let at = |e: &Expr, p: &[f64]| match e.infinity_sign() {
                Some(s) => Some(f64::from(s) * 1e3),
                None => Program::compile_with(e, &names[..k], self.params).ok().map(|q| {
                    let mut out = [0.0];
                    q.eval_batch_real(&p.iter().map(std::slice::from_ref).collect::<Vec<_>>(), &mut out);
                    out[0]
                }),
            };
            let mut next = Vec::new();
            for p in &points {
                let (Some(lo), Some(hi)) = (at(a, p), at(b, p)) else { return false };
                if !(lo <= hi) {
                    return false;
                }
                for t in [0.03, 0.31, 0.68, 0.97] {
                    next.push(p.iter().copied().chain([lo + (hi - lo) * t]).collect());
                }
            }
            points = next;
            points.truncate(4096);
        }
        true
    }

    /// 箱の上の、変数の分かれる積の和: $\int\!\cdots\!\int\sum_k\prod_if_{ki}(x_i)=\sum_k\prod_i\int f_{ki}\,dx_i$。分かれなければ None
    fn apart(&mut self, ends: &[(String, Expr, Expr)], f: &Expr) -> Result<Option<Expr>, String> {
        let mut terms = Vec::new();
        spread(f, 1.0, &mut terms);
        if terms.len() * ends.len() > 400 {
            return Ok(None);
        }
        let mut split = Vec::new();
        for (k, factors) in &terms {
            let mut own = vec![Vec::new(); ends.len()];
            let mut free = vec![Expr::Num(*k)];
            for t in factors {
                let used: Vec<usize> = (0..ends.len()).filter(|&i| t.uses_var(&ends[i].0)).collect();
                match used.as_slice() {
                    [] => free.push(t.clone()),
                    [i] => own[*i].push(t.clone()),
                    _ => return Ok(None),
                }
            }
            split.push((free, own));
        }
        let mut known: Vec<(usize, Expr, Expr)> = Vec::new();
        let mut total = Expr::Num(0.0);
        for (free, own) in split {
            let mut product = free.into_iter().reduce(mul).unwrap_or(Expr::Num(1.0));
            for (i, fs) in own.into_iter().enumerate() {
                let (v, a, b) = &ends[i];
                let g = fs.into_iter().reduce(mul).unwrap_or(Expr::Num(1.0));
                let one = match known.iter().find(|(k, h, _)| *k == i && *h == g) {
                    Some((_, _, w)) => w.clone(),
                    None => {
                        let w = self.integral(v, &[a.clone(), b.clone()], &g)?;
                        known.push((i, g, w.clone()));
                        w
                    }
                };
                product = mul(product, one);
            }
            total = add(total, product);
        }
        Ok(Some(total))
    }

    /// 一部の変数だけの積分（周辺化）。積分しない文字が無い・範囲に直せないときは None
    pub(super) fn marginal(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Result<Option<Expr>, String> {
        let needs: Vec<Need> = needs_of(pairs);
        let others = self.outside(&needs.iter().map(|n| &n.g).collect::<Vec<_>>(), vars);
        if others.is_empty() || self.unknown(&others).is_some() {
            return Ok(None);
        }
        self.int_depth += vars.len();
        let f = self.scalar(body);
        self.int_depth -= vars.len();
        let f = f?;
        let all: Vec<&Expr> = needs.iter().map(|n| &n.g).chain([&f]).collect();
        self.note_inside(&all);
        let others = self.outside(&all, vars);
        self.fibre_value(vars, needs, &others, f)
    }

    fn fibre_value(&mut self, vars: &[String], needs: Vec<Need>, others: &[String], f: Expr) -> Result<Option<Expr>, String> {
        let Ok(plan) = self.fibres(vars, needs, others) else { return Ok(Some(Expr::Num(0.0))) };
        let mut value = f;
        if !plan.masks.is_empty() {
            return Ok(None);
        }
        for x in plan.order {
            value = when(x.guards, value);
            let (lo, hi) = (fold(&x.lows, Func::Max).unwrap_or(Expr::Num(f64::NEG_INFINITY)), fold(&x.highs, Func::Min).unwrap_or(Expr::Num(f64::INFINITY)));
            let whole = self.between(&x.var, &lo, &hi, &value)?;
            value = match x.hole {
                None => whole,
                Some((a, b, d)) => {
                    let inside = |e: Expr| {
                        let e = if lo.infinity_sign().is_some() { e } else { call(Func::Max, vec![e, lo.clone()]) };
                        if hi.infinity_sign().is_some() { e } else { call(Func::Min, vec![e, hi.clone()]) }
                    };
                    let gap = self.between(&x.var, &inside(a), &inside(b), &value)?;
                    sub(whole, when(vec![d], gap))
                }
            };
        }
        // 数でない残りの条件（外の文字の範囲）の外では 0
        Ok(Some(when(plan.left, value)))
    }

    /// $\int_a^b g\,dv$（端は外の文字の式）。$v$ の多項式なら原始関数の差、ほかは今までの積分
    fn between(&mut self, v: &str, a: &Expr, b: &Expr, g: &Expr) -> Result<Expr, String> {
        if let Some(c) = coefficients(g, v) {
            if a.infinity_sign().is_some() || b.infinity_sign().is_some() {
                if c.iter().all(|c| *c == Expr::Num(0.0)) {
                    return Ok(Expr::Num(0.0));
                }
                return Err(format!("積分が収束しません（{} の範囲が限りなく続いていて、中身が 0 に近づきません）", screen_name(v)));
            }
            return Ok(c.into_iter().enumerate().fold(Expr::Num(0.0), |s, (k, c)| {
                let n = k as f64 + 1.0;
                let at = |e: &Expr| if k == 0 { e.clone() } else { crate::diff::pow(e.clone(), Expr::Num(n)) };
                // 対称な範囲 [−h, h] は、偶数のべきだけ 2 倍
                let width = match (*a == negated(b), k % 2) {
                    (true, 0) => mul(Expr::Num(2.0 / n), at(b)),
                    (true, _) => Expr::Num(0.0),
                    _ => div(sub(at(b), at(a)), Expr::Num(n)),
                };
                add(s, mul(c, width))
            }));
        }
        self.integral(v, &[a.clone(), b.clone()], g)
    }

    /// 中身に条件の値の因子（$\mathbf 1_S$・$[\varphi]$）のある $\int_a^bf\,dv$ で、条件か端に積分しない文字があるもの: 条件を積分の範囲に移す。
    /// 当てはまらなければ None
    pub(super) fn indicated(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Expr>, String> {
        let [lo, hi] = args else { return Ok(None) };
        let mut factors = Vec::new();
        product(body, &mut factors);
        let (conds, rest): (Vec<_>, Vec<_>) = factors.into_iter().map(|t| (condition_of(t), t)).partition(|(c, _)| c.is_some());
        if conds.is_empty() {
            return Ok(None);
        }
        let conds: Vec<Expr> = conds.into_iter().filter_map(|(c, _)| c).flatten().collect();
        let own = [var.to_string()];
        let mut used = Vec::new();
        conds.iter().for_each(|c| condition_vars(c, &mut used));
        [lo, hi].iter().for_each(|e| e.collect_vars(&mut used));
        used.retain(|v| *v != var && self.undefined_name(v));
        if used.is_empty() {
            return Ok(None);
        }
        let rel = |op: &str, l: Expr, r: Expr| Expr::Op { op: op.into(), args: vec![l, r] };
        let v = || Expr::Var(var.into());
        let mut chains = conds;
        // ∫_a^b の a > b は、向きが逆の積分
        let (mut lo, mut hi, mut sign) = (lo.clone(), hi.clone(), 1.0);
        let (l, h) = (self.scalar(&lo)?, self.scalar(&hi)?);
        match (self.constant_value(&l), self.constant_value(&h)) {
            (Some(a), Some(b)) if a.re > b.re => {
                std::mem::swap(&mut lo, &mut hi);
                sign = -1.0;
            }
            _ if l.infinity_sign() == Some(1) || h.infinity_sign() == Some(-1) => return Ok(None),
            (Some(_), Some(_)) => {}
            _ if l.infinity_sign().is_some() || h.infinity_sign().is_some() => {}
            // 端が文字の式: 大小が決まらないので今までの道
            _ => return Ok(None),
        }
        if l.infinity_sign().is_none() {
            chains.push(rel("rel:≤", lo, v()));
        }
        if h.infinity_sign().is_none() {
            chains.push(rel("rel:≤", v(), hi));
        }
        let pairs = self.condition_pairs(&own, &chains)?;
        let f = rest.into_iter().map(|(_, t)| t.clone()).reduce(mul).unwrap_or(Expr::Num(1.0));
        Ok(self.marginal(&own, &pairs, &f)?.map(|e| mul(Expr::Num(sign), e)))
    }
}

/// 厳密値の道の $\int_a^b$ を、領域の積分 `@intset` の引数にする: 中身に条件の値の因子があるとき、端が数の 4 重以上の累次積分のとき
pub(crate) fn as_region(var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Vec<Expr>> {
    let chain = |v: &str, lo: &Expr, hi: &Expr| {
        let v = Expr::Var(v.into());
        match (lo.infinity_sign(), hi.infinity_sign()) {
            (None, None) => Some(Some(Expr::Op { op: "rel:≤≤".into(), args: vec![lo.clone(), v, hi.clone()] })),
            (Some(-1), None) => Some(Some(Expr::Op { op: "rel:≤".into(), args: vec![v, hi.clone()] })),
            (None, Some(1)) => Some(Some(Expr::Op { op: "rel:≤".into(), args: vec![lo.clone(), v] })),
            (Some(-1), Some(1)) => Some(None),
            _ => None,
        }
    };
    // 逆向きの範囲は、今までの道で
    let forward = |lo: &Expr, hi: &Expr| match (lo, hi) {
        (Expr::Num(a), Expr::Num(b)) => a <= b,
        (Expr::Neg(a), Expr::Num(b)) => matches!(**a, Expr::Num(a) if -a <= *b),
        _ => lo.infinity_sign().is_some() && hi.infinity_sign().is_some(),
    };
    if !forward(lo, hi) {
        return None;
    }
    let mut factors = Vec::new();
    product(body, &mut factors);
    let (conds, rest): (Vec<_>, Vec<_>) = factors.into_iter().map(|t| (condition_of(t), t)).partition(|(c, _)| c.is_some());
    if !conds.is_empty() {
        let f = rest.into_iter().map(|(_, t)| t.clone()).reduce(mul).unwrap_or(Expr::Num(1.0));
        let conds = conds.into_iter().filter_map(|(c, _)| c).flatten();
        return Some([Expr::Var(var.into())].into_iter().chain(chain(var, lo, hi)?).chain(conds).chain([f]).collect());
    }
    let (mut vars, mut chains, mut inner) = (vec![Expr::Var(var.into())], vec![chain(var, lo, hi)??], body);
    while let Expr::Binder { op, var, args, body } = inner {
        let [lo, hi] = args.as_slice() else { return None };
        let v = Expr::Var(var.clone());
        if op != "int" || vars.contains(&v) || !forward(lo, hi) || lo.infinity_sign().is_some() {
            return None;
        }
        vars.push(v);
        chains.push(chain(var, lo, hi)??);
        inner = body;
    }
    (vars.len() > 3).then(|| [Expr::Tuple(vars)].into_iter().chain(chains).chain([inner.clone()]).collect())
}

/// 積の因子
fn product<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            product(a, out);
            product(b, out);
        }
        e => out.push(e),
    }
}

/// 条件の値 `@indicator(@cases(1, 条件; 0))`・`@iverson(…)`（読んだ後は、場合分けだけが残る）の条件
fn condition_of(e: &Expr) -> Option<Vec<Expr>> {
    let Expr::Op { op, args } = e else { return None };
    if let ("indicator" | "iverson", [inner]) = (op.as_str(), args.as_slice()) {
        return condition_of(inner);
    }
    let [Expr::Op { args: case, .. }, Expr::Op { args: other, .. }] = args.as_slice() else { return None };
    if !matches!(other.as_slice(), [Expr::Num(0.0)]) {
        return None;
    }
    let (Expr::Num(1.0), conds) = case.split_first().filter(|_| op == "cases")? else { return None };
    conds.iter().all(|c| matches!(c, Expr::Cond(_)) || matches!(c, Expr::Op { op, .. } if op.starts_with("rel:"))).then(|| conds.to_vec())
}

fn condition_vars(c: &Expr, out: &mut Vec<String>) {
    match c {
        Expr::Op { args, .. } => args.iter().for_each(|e| e.collect_vars(out)),
        Expr::Cond(f) => f.collect_vars(out),
        e => e.collect_vars(out),
    }
}

/// 和の項（係数と因子の並び）に分ける。和の積は開かない。$e^{u+v}$ は $e^ue^v$ に
fn spread(e: &Expr, k: f64, out: &mut Vec<(f64, Vec<Expr>)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            spread(a, k, out);
            spread(b, k, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            spread(a, k, out);
            spread(b, -k, out);
        }
        Expr::Neg(a) => spread(a, -k, out),
        e => {
            let mut fs = Vec::new();
            let mut k = k;
            parts_of(e, &mut k, &mut fs);
            // 1 次の和の因子が 1 つだけなら配る（(x + y)z）
            if let Some(i) = fs.iter().position(|f| matches!(f, Expr::Bin(BinOp::Add | BinOp::Sub, ..))) {
                let sum = fs.remove(i);
                let mut inner = Vec::new();
                spread(&sum, k, &mut inner);
                if inner.len() <= 32 {
                    for (c, more) in inner {
                        let whole = fs.iter().cloned().chain(more).reduce(mul).unwrap_or(Expr::Num(1.0));
                        spread(&whole, c, out);
                    }
                    return;
                }
                fs.push(sum);
            }
            out.push((k, fs));
        }
    }
}

fn parts_of(e: &Expr, k: &mut f64, out: &mut Vec<Expr>) {
    match e {
        Expr::Num(v) => *k *= v,
        Expr::Neg(a) => {
            *k = -*k;
            parts_of(a, k, out);
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            parts_of(a, k, out);
            parts_of(b, k, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            parts_of(a, k, out);
            let mut under = Vec::new();
            let mut c = 1.0;
            parts_of(b, &mut c, &mut under);
            *k /= c;
            out.extend(under.into_iter().map(|u| div(Expr::Num(1.0), u)));
        }
        // e^{u+v}
        Expr::Bin(BinOp::Pow, b, x) if matches!(&**b, Expr::Const(crate::parser::Constant::E)) => exponents(x, &|t| Expr::Bin(BinOp::Pow, b.clone(), Box::new(t)), out),
        Expr::Call(Func::Exp, x) if x.len() == 1 => exponents(&x[0], &|t| call(Func::Exp, vec![t]), out),
        // (x + y)² は展開する
        Expr::Bin(BinOp::Pow, b, n) if matches!(**n, Expr::Num(n) if (2.0..=4.0).contains(&n) && n.fract() == 0.0) => {
            let Expr::Num(n) = **n else { return };
            if matches!(&**b, Expr::Bin(..) | Expr::Neg(_)) {
                (0..n as usize).for_each(|_| parts_of(b, k, out));
            } else {
                out.push(e.clone());
            }
        }
        e => out.push(e.clone()),
    }
}

fn exponents(x: &Expr, exp: &dyn Fn(Expr) -> Expr, out: &mut Vec<Expr>) {
    let mut terms = Vec::new();
    add_terms(x, 1.0, &mut terms);
    out.extend(terms.into_iter().map(|(s, t)| exp(if s < 0.0 { Expr::Neg(Box::new(t)) } else { t })));
}

/// `g` が `v` の多項式（8 次まで）なら、係数（低い次数から）
fn coefficients(g: &Expr, v: &str) -> Option<Vec<Expr>> {
    const MOST: usize = 8;
    if !g.uses_var(v) {
        return Some(vec![g.clone()]);
    }
    let join = |a: Vec<Expr>, b: Vec<Expr>, op: fn(Expr, Expr) -> Expr| -> Vec<Expr> {
        let at = |c: &Vec<Expr>, k: usize| c.get(k).cloned().unwrap_or(Expr::Num(0.0));
        (0..a.len().max(b.len())).map(|k| op(at(&a, k), at(&b, k))).collect()
    };
    let times = |a: &[Expr], b: &[Expr]| -> Option<Vec<Expr>> {
        if a.len() + b.len() > MOST + 2 {
            return None;
        }
        let mut out = vec![Expr::Num(0.0); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = add(out[i + j].clone(), mul(x.clone(), y.clone()));
            }
        }
        Some(out)
    };
    match g {
        Expr::Var(_) => Some(vec![Expr::Num(0.0), Expr::Num(1.0)]),
        Expr::Neg(a) => Some(coefficients(a, v)?.iter().map(negated).collect()),
        Expr::Bin(BinOp::Add, a, b) => Some(join(coefficients(a, v)?, coefficients(b, v)?, add)),
        Expr::Bin(BinOp::Sub, a, b) => Some(join(coefficients(a, v)?, coefficients(b, v)?, sub)),
        Expr::Bin(BinOp::Mul, a, b) => times(&coefficients(a, v)?, &coefficients(b, v)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => Some(coefficients(a, v)?.into_iter().map(|c| div(c, (**b).clone())).collect()),
        Expr::Bin(BinOp::Pow, a, n) => {
            let Expr::Num(n) = **n else { return None };
            if n.fract() != 0.0 || !(1.0..=MOST as f64).contains(&n) {
                return None;
            }
            let base = coefficients(a, v)?;
            (1..n as usize).try_fold(base.clone(), |p, _| times(&p, &base))
        }
        _ => None,
    }
}
