//! 有限個の場合だけの確率空間で、両辺を数にして反例を探す。
//!
//! 確率変数は、場合ごとの値の並び。平均・分散・条件つき平均 $E[X\mid Y]$（$Y$ の値ごとの平均。また確率変数になる）・確率を、定義のとおりに足して求める。
//! どの分布でも成り立つという主張は、1 つの分布で両辺がはっきり違えば偽。値は小さい分数から作るので、差は丸めの誤差よりずっと大きい

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::tree::{index, Given, Head, Link, Tree};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};

/// 試す分布の数
const TRIES: usize = 6_000;

/// 文字の動く範囲
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Range {
    Real,
    AtLeastZero,
    Positive,
    Negative,
    Natural,
}

/// 探す条件
pub(super) struct Setting<'a> {
    pub tree: &'a Tree,
    pub random: BTreeMap<String, Range>,
    pub fixed: BTreeMap<String, Range>,
    /// 値の決まっている文字（スライダー）
    pub values: BTreeMap<String, f64>,
    /// 独立な組
    pub apart: BTreeSet<(String, String)>,
    /// 平均などで決まる文字 $\mu=E[X]$・$\sigma^2=V[X]$（文字・何乗か・式）
    pub bound: Vec<(String, u32, Expr)>,
    /// 満たすべき関係
    pub conditions: Vec<Link>,
    /// 標準偏差 $\sigma(X)$ が 0 の分布を除くか
    pub spread: bool,
    /// データ: どの場合も同じ重みで、場合の数がこの文字の値
    pub data: Option<String>,
    /// まとめて独立か（2 つずつだけ独立な例を使わない）
    pub joint: bool,
}

/// 1 つの確率空間（重みの和は 1）
struct World<'a> {
    tree: &'a Tree,
    spread: bool,
    weight: Vec<f64>,
    random: BTreeMap<String, Vec<f64>>,
    fixed: BTreeMap<String, f64>,
}

/// 見つけた反例
pub(super) struct Found {
    pub told: String,
    pub left: f64,
    pub right: f64,
    /// 反例の文字の値
    pub fixed: BTreeMap<String, f64>,
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs() + b.abs())
}

/// はっきり違うか
fn far(a: f64, b: f64) -> bool {
    (a - b).abs() > 1e-6 * (1.0 + a.abs() + b.abs())
}

/// 関係が成り立つか（際どければ None）
pub(super) fn holds(a: f64, rel: Rel, b: f64) -> Option<bool> {
    let tie = close(a, b);
    if !tie && !far(a, b) {
        return None;
    }
    Some(match rel {
        Rel::Eq => tie,
        Rel::Le => tie || a < b,
        Rel::Ge => tie || a > b,
        Rel::Lt => !tie && a < b,
        Rel::Gt => !tie && a > b,
    })
}

impl World<'_> {
    fn same(&self, v: f64) -> Vec<f64> {
        vec![v; self.weight.len()]
    }

    fn value(&self, e: &Expr) -> Option<Vec<f64>> {
        let map = |a: Vec<f64>, f: &dyn Fn(f64) -> f64| a.into_iter().map(f).collect::<Vec<_>>();
        let out = match e {
            Expr::Num(v) => self.same(*v),
            Expr::Const(Constant::Pi) => self.same(std::f64::consts::PI),
            Expr::Const(Constant::E) => self.same(std::f64::consts::E),
            Expr::Var(n) => match index(n) {
                Some(k) => self.node(k)?,
                None => self.random.get(n).cloned().or_else(|| self.fixed.get(n).map(|v| self.same(*v)))?,
            },
            Expr::Neg(a) => map(self.value(a)?, &|v| -v),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.value(a)?, self.value(b)?);
                a.iter()
                    .zip(&b)
                    .map(|(x, y)| match op {
                        BinOp::Add => x + y,
                        BinOp::Sub => x - y,
                        BinOp::Mul => x * y,
                        BinOp::Div => x / y,
                        BinOp::Pow => x.powf(*y),
                    })
                    .collect()
            }
            Expr::Call(f, v) => {
                let v: Vec<Vec<f64>> = v.iter().map(|a| self.value(a)).collect::<Option<_>>()?;
                let one = v.first()?.clone();
                match f {
                    Func::Exp => map(one, &f64::exp),
                    Func::Ln => map(one, &f64::ln),
                    Func::Sqrt => map(one, &|v| if v < 0.0 && v > -1e-12 { 0.0 } else { v.sqrt() }),
                    Func::Abs => map(one, &f64::abs),
                    Func::Sin => map(one, &f64::sin),
                    Func::Cos => map(one, &f64::cos),
                    Func::Min => (0..one.len()).map(|k| v.iter().map(|a| a[k]).fold(f64::INFINITY, f64::min)).collect(),
                    Func::Max => (0..one.len()).map(|k| v.iter().map(|a| a[k]).fold(f64::NEG_INFINITY, f64::max)).collect(),
                    _ => return None,
                }
            }
            _ => return None,
        };
        out.iter().all(|v| v.is_finite() && v.abs() < 1e6).then_some(out)
    }

    /// 起こったことの印（1 か 0）
    fn event(&self, links: &[Link]) -> Option<Vec<f64>> {
        let mut out = self.same(1.0);
        for (a, rel, b) in links {
            let (a, b) = (self.value(a)?, self.value(b)?);
            for k in 0..out.len() {
                if !holds(a[k], *rel, b[k])? {
                    out[k] = 0.0;
                }
            }
        }
        Some(out)
    }

    /// 条件のもとでの平均
    fn mean(&self, v: &[f64], given: &Given) -> Option<Vec<f64>> {
        let on = self.event(&given.event)?;
        let by: Vec<Vec<f64>> = given.by.iter().map(|e| self.value(e)).collect::<Option<_>>()?;
        let at = |k: usize| {
            let (mut sum, mut total) = (0.0, 0.0);
            for j in (0..v.len()).filter(|j| by.iter().all(|b| close(b[*j], b[k]))) {
                let w = self.weight[j] * on[j];
                sum += w * v[j];
                total += w;
            }
            // 丸めで残ったごく小さい平均は 0
            (total > 0.0).then(|| sum / total).map(|m| if m.abs() < 1e-13 { 0.0 } else { m })
        };
        if by.is_empty() {
            return at(0).map(|m| self.same(m));
        }
        (0..v.len()).map(at).collect()
    }

    fn cov(&self, a: &[f64], b: &[f64], given: &Given) -> Option<Vec<f64>> {
        let (p, q) = (self.mean(a, given)?, self.mean(b, given)?);
        let gaps: Vec<f64> = (0..a.len()).map(|k| (a[k] - p[k]) * (b[k] - q[k])).collect();
        // 丸めで残ったごく小さい分散は 0
        Some(self.mean(&gaps, given)?.into_iter().map(|v| if v.abs() < 1e-12 { 0.0 } else { v }).collect())
    }

    fn node(&self, k: usize) -> Option<Vec<f64>> {
        let node = self.tree.nodes.get(k)?;
        let parts: Vec<Vec<f64>> = node.parts.iter().map(|p| self.value(p)).collect::<Option<_>>()?;
        let root = |v: Vec<f64>| v.into_iter().map(|v| v.max(0.0).sqrt()).collect::<Vec<_>>();
        Some(match node.head {
            Head::Mean => self.mean(&parts[0], &node.given)?,
            Head::Var => self.cov(&parts[0], &parts[0], &node.given)?,
            Head::Cov => self.cov(&parts[0], &parts[1], &node.given)?,
            Head::Dev => {
                let v = root(self.cov(&parts[0], &parts[0], &node.given)?);
                if self.spread && v.iter().any(|v| *v < 1e-6) {
                    return None;
                }
                v
            }
            Head::Corr => {
                let (s, t) = (root(self.cov(&parts[0], &parts[0], &node.given)?), root(self.cov(&parts[1], &parts[1], &node.given)?));
                let c = self.cov(&parts[0], &parts[1], &node.given)?;
                (0..c.len()).map(|k| (s[k] * t[k] > 1e-6).then(|| c[k] / (s[k] * t[k]))).collect::<Option<_>>()?
            }
            Head::Prob => self.mean(&self.event(&node.event)?, &node.given)?,
            Head::Density => return None,
        })
    }
}

/// 同じ並びを返す、ばらばらの数
struct Dice(u64);

impl Dice {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % n as u64) as usize
    }
}

/// 分数で書けるなら分数で
pub(super) fn shown(v: f64) -> String {
    if close(v, v.round()) {
        return format!("{}", v.round() + 0.0);
    }
    for d in 2..=720u32 {
        let n = v * f64::from(d);
        if (n - n.round()).abs() < 1e-10 * (1.0 + n.abs()) {
            return format!("{}/{d}", n.round());
        }
    }
    let t = format!("{v:.4}");
    format!("約 {}", t.trim_end_matches('0').trim_end_matches('.'))
}

/// 組の書き方: (X, Y) が (0, 1) を確率 1/2、…
fn told(world: &World, data: bool, hidden: &dyn Fn(&str) -> bool) -> String {
    let names: Vec<&String> = world.random.keys().collect();
    let mut out = Vec::new();
    if data {
        out.extend(names.iter().map(|n| format!("{} = ({})", crate::expand::screen_name(n), world.random[*n].iter().map(|v| shown(*v)).collect::<Vec<_>>().join(", "))));
    } else if !names.is_empty() {
        let mut groups: Vec<(Vec<f64>, f64)> = Vec::new();
        for (k, w) in world.weight.iter().enumerate() {
            let at: Vec<f64> = names.iter().map(|n| world.random[*n][k]).collect();
            match groups.iter_mut().find(|g| g.0 == at) {
                Some(g) => g.1 += w,
                None => groups.push((at, *w)),
            }
        }
        let row = |v: &[f64]| {
            let v: Vec<String> = v.iter().map(|v| shown(*v)).collect();
            if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) }
        };
        let who = if names.len() == 1 { names[0].clone() } else { format!("({})", names.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")) };
        if let [one] = groups.as_slice() {
            out.push(format!("{who} がいつも {} を取り", row(&one.0)));
        } else {
            out.push(format!("{who} が {} で取り", groups.iter().map(|(v, w)| format!("{} を確率 {}", row(v), shown(*w))).collect::<Vec<_>>().join("、")));
        }
    }
    let fixed: Vec<String> = world.fixed.iter().filter(|f| !hidden(f.0)).map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(*v))).collect();
    if !fixed.is_empty() {
        out.push(fixed.join("、"));
    }
    let out = out.join("、");
    out.strip_suffix("取り").map_or(format!("{out} の"), |t| format!("{t}取る"))
}

fn pool(range: Range) -> &'static [f64] {
    match range {
        Range::Real => &[2.0, 1.0, -1.0, 3.0, 0.5, -2.0],
        Range::AtLeastZero => &[1.0, 2.0, 0.0, 3.0, 0.5, 4.0],
        Range::Positive => &[2.0, 1.0, 3.0, 0.5, 1.5, 4.0],
        Range::Negative => &[-1.0, -2.0, -0.5, -3.0, -1.5, -4.0],
        Range::Natural => &[2.0, 1.0, 3.0, 4.0, 5.0, 6.0],
    }
}

impl Setting<'_> {
    /// t 番目の確率空間
    fn world(&self, t: usize, dice: &mut Dice) -> World<'_> {
        if let Some(count) = &self.data {
            let cells = 2 + t % 3;
            let random = self.random.iter().map(|(n, r)| (n.clone(), (0..cells).map(|_| pool(*r)[dice.next(pool(*r).len())]).collect())).collect_tree();
            let mut fixed = self.constants(dice);
            fixed.insert(count.clone(), cells as f64);
            return World { tree: self.tree, spread: self.spread, weight: vec![1.0 / cells as f64; cells], random, fixed };
        }
        // 中心から標準偏差の k 倍の所に 1/k² の確率（チェビシェフの不等式の等号）
        if let ([(n, Range::Real)], true) = (self.random.iter().map(|(n, r)| (n, *r)).collect::<Vec<_>>().as_slice(), t % 11 == 10) {
            let q = [0.25, 1.0 / 9.0, 0.0625, 0.5][t / 11 % 4];
            let center = pool(Range::Real)[t / 44 % 6];
            let step = pool(Range::Positive)[t / 264 % 6];
            // 幅の文字は、中心からの距離か、標準偏差の何倍か
            let mut fixed = self.constants(dice);
            for (n, v) in &mut fixed {
                if !self.values.contains_key(n) && self.fixed.get(n).is_some_and(|r| *r != Range::Negative && *r != Range::Natural || *r == Range::Natural && f64::sqrt(1.0 / q).fract() == 0.0) {
                    let steps = if self.fixed.get(n) == Some(&Range::Natural) { *v } else { step };
                    *v = [*v, steps, f64::sqrt(1.0 / q)][dice.next(3)];
                }
            }
            return World { tree: self.tree, spread: self.spread, weight: vec![q / 2.0, 1.0 - q, q / 2.0], random: BTreeMap::from([((*n).clone(), vec![center - step, center, center + step])]), fixed };
        }
        let names: Vec<&String> = self.random.keys().collect();
        let tied: Vec<bool> = names.iter().map(|n| self.apart.iter().any(|(a, b)| a == *n || b == *n)).collect();
        // どの 2 つも独立だが、3 つまとめては独立でない組
        if names.len() == 3 && !self.joint && tied.iter().all(|t| *t) && t % 5 == 4 {
            let mark = |at: usize, k: usize| match at {
                0 => k & 1,
                1 => k >> 1,
                _ => (k & 1) ^ (k >> 1),
            };
            let random = names.iter().enumerate().map(|(at, n)| ((*n).clone(), (0..4).map(|k| mark(at, k) as f64 + 1.0).collect())).collect_tree();
            return World { tree: self.tree, spread: self.spread, weight: vec![0.25; 4], random, fixed: self.constants(dice) };
        }
        // 独立な文字は、別々のさいころで決める
        let sides: Vec<usize> = tied.iter().map(|t| if *t { 2 + dice.next(2) } else { 1 }).collect();
        let free = if tied.iter().all(|t| *t) { 1 } else if t < 200 { 1 + t % 3 } else { 2 + dice.next(3) };
        let cells = sides.iter().product::<usize>() * free;
        let even = t % 2 == 0;
        let shares: Vec<Vec<f64>> = sides.iter().chain([&free]).map(|n| (0..*n).map(|_| if even { 1.0 } else { 1.0 + dice.next(3) as f64 }).collect()).collect();
        let digit = |k: usize, at: usize| {
            let k = k / sides[..at].iter().product::<usize>();
            if at == sides.len() { k } else { k % sides[at] }
        };
        let weight: Vec<f64> = (0..cells).map(|k| (0..=sides.len()).map(|at| shares[at][digit(k, at)]).product()).collect();
        let total: f64 = weight.iter().sum();
        let mut random = BTreeMap::new();
        for (at, n) in names.iter().enumerate() {
            let range = self.random[*n];
            // 正の値だけの分布も、ときどき（対数・根号の中）
            let range = if range == Range::Real && t % 3 == 2 { Range::Positive } else { range };
            let values = pool(range);
            let column: Vec<f64> = if tied[at] {
                let faces: Vec<f64> = (0..sides[at]).map(|_| values[dice.next(values.len())]).collect();
                (0..cells).map(|k| faces[digit(k, at)]).collect()
            } else {
                let mut column: Vec<f64> = (0..cells).map(|_| values[dice.next(values.len())]).collect();
                if range == Range::Real && dice.next(4) == 0 {
                    column[0] = 0.0;
                }
                column
            };
            random.insert((*n).clone(), column);
        }
        World { tree: self.tree, spread: self.spread, weight: weight.iter().map(|w| w / total).collect(), random, fixed: self.constants(dice) }
    }

    fn constants(&self, dice: &mut Dice) -> BTreeMap<String, f64> {
        let mut out: BTreeMap<String, f64> = self.fixed.iter().map(|(n, r)| (n.clone(), pool(*r)[dice.next(pool(*r).len())])).collect_tree();
        out.extend(self.values.iter().map(|(n, v)| (n.clone(), *v)));
        out
    }

    /// 主張 `links`（全部が成り立つという主張）の反例
    pub fn search(&self, links: &[Link]) -> Option<Found> {
        let mut dice = Dice(20_270_102);
        // 条件の $E[X]=2$・$V[X]=1$ に、1 次式で合わせる
        let wanted: Vec<(&String, Option<f64>, Option<f64>)> = self
            .random
            .iter()
            .filter(|r| *r.1 == Range::Real)
            .map(|(n, _)| {
                let of = |head: Head| {
                    self.conditions.iter().find_map(|(a, rel, b)| {
                        let k = if let Expr::Var(k) = a { index(k)? } else { return None };
                        let node = self.tree.nodes.get(k)?;
                        (*rel == Rel::Eq && node.head == head && node.given.by.is_empty() && node.given.event.is_empty() && node.parts == [Expr::Var(n.clone())]).then(|| super::tree::number(b)).flatten()
                    })
                };
                (n, of(Head::Mean), of(Head::Var))
            })
            .filter(|w| w.1.is_some() || w.2.is_some())
            .collect();
        'next: for t in 0..TRIES {
            let mut world = self.world(t, &mut dice);
            for (n, mean, var) in &wanted {
                let own = world.random[*n].clone();
                let none = Given::default();
                let (Some(m), Some(v)) = (world.mean(&own, &none), world.cov(&own, &own, &none)) else { continue 'next };
                let scale = match var {
                    Some(_) if v[0] < 1e-9 => continue 'next,
                    Some(w) => (w / v[0]).sqrt(),
                    None => 1.0,
                };
                let center = mean.unwrap_or(m[0]);
                world.random.insert((*n).clone(), own.iter().map(|x| (x - m[0]) * scale + center).collect());
            }
            for (n, power, e) in &self.bound {
                let Some(v) = world.value(e).filter(|v| v.iter().all(|x| close(*x, v[0]))) else { continue 'next };
                if *power == 2 && v[0] < 1e-9 {
                    continue 'next;
                }
                world.fixed.insert(n.clone(), if *power == 2 { v[0].sqrt() } else { v[0] });
            }
            for (a, rel, b) in &self.conditions {
                let (Some(a), Some(b)) = (world.value(a), world.value(b)) else { continue 'next };
                if !a.iter().zip(&b).all(|(a, b)| holds(*a, *rel, *b) == Some(true)) {
                    continue 'next;
                }
            }
            // どの辺にも値があるときだけ
            let mut sides = Vec::new();
            for (a, rel, b) in links {
                let (Some(a), Some(b)) = (world.value(a), world.value(b)) else { continue 'next };
                sides.push((a, *rel, b));
            }
            for (a, rel, b) in sides {
                if let Some(k) = (0..a.len()).find(|&k| holds(a[k], rel, b[k]) == Some(false)) {
                    return Some(Found { told: told(&world, self.data.is_some(), &|n| self.values.contains_key(n)), left: a[k], right: b[k], fixed: world.fixed.clone() });
                }
            }
        }
        None
    }
}
