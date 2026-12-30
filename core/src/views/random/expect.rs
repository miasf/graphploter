//! 標本でない平均（文書 36 の RG1）: 量 $g$ と条件 $B$ の $E[g\,\mathbf 1_B]$・$P(B)$ を、和と積分で求める [`Terms`]。
//!
//! # 分け方
//!
//! 1. $g$ を積の和に開く（$(X-1)(Y+2) = XY + 2X - Y - 2$。[`opened`]）。条件は「かつ」でつながった条件 1 つずつ
//! 2. 積 1 つの因子と条件を、使う乱数が重なるものどうしにまとめる。重ならないまとまりは独立なので、平均は積になる
//!    （$E[XY\mid X>0] = E[X\mid X>0]\,E[Y]$）
//! 3. まとまり 1 つの平均は、乱数が
//!    - 離散だけなら、全部の値の組の和。値が限りなくある分布（ポアソン・幾何）は、項が十分小さくなるまで足す
//!    - 連続が 1 つ（と離散いくつか）なら、離散の値ごとに、密度を掛けた積分（[`crate::quad`]）
//!    - 正規分布だけで、因子が 1 次式 1 つ、条件が同じ 1 次式 $S$ だけについてなら、因子を $S$ への 1 次式に替えて 1 つの積分に
//!      （$E[X\mid X+Y>1]$）
//!    - 連続が 2 つ（と離散いくつか）なら、離散の値ごとに 2 重積分（[`super::pairs`]。$P(X+Y\le1)$・$E[Z^2\mid Z^2+W^2<1]$）
//!    - ほかは求めない（標本の平均に任せる）
//!
//! 和も積分も、収束を確かめられないときは答えを返さない。大きさが無限と分かるときは [`Failure::Endless`]

use fieldnum::dist::Dist;

use super::{add, bin, call, constant, dist, events_of, free_vars, is_draw, laws, linear, mul, num, random, sub, table, walk, Table, FROM_TABLE};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::quad::{integrate_split, Budget, Tol, Trouble};

/// 求め方（行の種類の文に出す）
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub(super) enum How {
    /// 分布の式・和
    Sum,
    /// 密度の数値積分
    Integral,
}

/// 求められなかったわけ
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Failure {
    /// この道では求められない（標本で見積もる）
    Unknown,
    /// 大きさの平均が有限でない
    Endless,
}

type Found<T> = Result<T, Failure>;

/// 開いた積の数・和の組の数・積分の外の組の数の目安（超えたら標本に任せる）
const PRODUCTS: usize = 2_000;
const GRID: usize = 4_000_000;
const OUTER: usize = 4_000;

/// 式の中の乱数の節（重なりなし）。番号の決まらない乱数・表から引く値（道すじ・点ごとの平均）があれば `None`
pub(super) fn nodes(e: &Expr) -> Option<Vec<Expr>> {
    let mut out: Vec<Expr> = Vec::new();
    let mut other = false;
    walk(e, &mut |n| {
        if is_law(n) {
            if !out.contains(n) {
                out.push(n.clone());
            }
            return true;
        }
        other |= matches!(n, Expr::Var(v) if super::is_sample(v));
        false
    });
    (!other).then_some(out)
}

/// 宣言した乱数 1 つの節（名前のある分布か、値の表・自分の密度）か
fn is_law(e: &Expr) -> bool {
    is_draw(e) && matches!(e, Expr::Call(_, args) if matches!(args[0], Expr::Num(k) if k as usize == FROM_TABLE || laws::is_named(k as usize)))
}

/// 乱数 1 つの分布
enum Source {
    /// 値と確率。`endless` なら、値が限りなくある（先の値は [`Source::more`]）
    Atoms(Vec<(f64, f64)>),
    Whole(Dist),
    Density(Dist),
    Own(std::rc::Rc<Table>),
}

impl Source {
    fn of(node: &Expr) -> Option<Source> {
        let Expr::Call(_, args) = node else { return None };
        let (Expr::Num(kind), Expr::Num(a), Expr::Num(b)) = (&args[0], &args[1], &args[2]) else { return None };
        if *kind as usize == FROM_TABLE {
            let t = table(*a as u64)?;
            return match &*t {
                Table::Values(v, _) => Some(Source::Atoms(v.iter().map(|v| (*v, 1.0 / v_len(&t))).collect())),
                Table::Weighted(w) => Some(Source::Atoms(w.at.iter().copied().zip(w.p.iter().copied()).collect())),
                Table::Density(..) => Some(Source::Own(t)),
                _ => None,
            };
        }
        let d = dist(*kind as usize, *a, *b)?;
        d.check().ok()?;
        if d.discrete() {
            let (first, last) = d.whole_range();
            return Some(if last.is_finite() && last - first < 1e5 { Source::Atoms(whole(&d, first, last)) } else { Source::Whole(d) });
        }
        // 分散 0 の正規分布は 1 点
        if let Dist::Normal { mean, var: 0.0 } = d {
            return Some(Source::Atoms(vec![(mean, 1.0)]));
        }
        Some(Source::Density(d))
    }

    fn continuous(&self) -> bool {
        matches!(self, Source::Density(_) | Source::Own(_))
    }

    /// 離散の値と確率。限りなくあるものは、真ん中から標準偏差の `reach` 倍まで
    fn atoms(&self, reach: f64) -> Vec<(f64, f64)> {
        match self {
            Source::Atoms(v) => v.clone(),
            Source::Whole(d) => {
                let (first, last) = d.whole_range();
                let ((mean, sd), far) = (d.middle(), reach);
                whole(d, (mean - far * sd - 5.0).floor().max(first), (mean + far * sd + 5.0).ceil().min(last))
            }
            _ => Vec::new(),
        }
    }

    fn endless(&self) -> bool {
        matches!(self, Source::Whole(_))
    }
}

fn v_len(t: &Table) -> f64 {
    if let Table::Values(v, _) = t { v.len() as f64 } else { 1.0 }
}

fn whole(d: &Dist, first: f64, last: f64) -> Vec<(f64, f64)> {
    (0..=(last - first) as usize).map(|k| first + k as f64).map(|v| (v, d.pdf(v))).filter(|p| p.1 > 0.0).collect()
}

/// 乱数の節の、離散の値と確率の全部（連続なら `None`。限りなくある分布は、残りの確率が $10^{-15}$ ほどになるまで）
pub(super) fn atoms_of(node: &Expr) -> Option<Vec<(f64, f64)>> {
    let s = Source::of(node)?;
    (!s.continuous()).then(|| s.atoms(12.0))
}

/// 積の和に開く。項 1 つは因子の並び（乱数の無い因子も入る）
pub(super) fn opened(e: &Expr, params: &Params) -> Option<Vec<Vec<Expr>>> {
    let whole = || Some(vec![vec![e.clone()]]);
    if !random(e) {
        return whole();
    }
    let short = |v: Vec<Vec<Expr>>| (v.len() <= PRODUCTS).then_some(v);
    let times = |a: &[Vec<Expr>], b: &[Vec<Expr>]| -> Option<Vec<Vec<Expr>>> {
        if a.len() * b.len() > PRODUCTS {
            return None;
        }
        Some(a.iter().flat_map(|p| b.iter().map(|q| p.iter().chain(q).cloned().collect())).collect())
    };
    match e {
        Expr::Neg(a) => Some(opened(a, params)?.into_iter().map(|mut t| {
            t.push(num(-1.0));
            t
        }).collect()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let mut out = opened(a, params)?;
            let right = if *op == BinOp::Sub { Expr::Neg(b.clone()) } else { (**b).clone() };
            out.extend(opened(&right, params)?);
            short(out)
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&opened(a, params)?, &opened(b, params)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let one = super::div(num(1.0), (**b).clone());
            Some(opened(a, params)?.into_iter().map(|mut t| {
                t.push(one.clone());
                t
            }).collect())
        }
        // 和のべき (X + Y)²。1 つの乱数だけの式は、そのまま 1 つの因子で足りる
        Expr::Bin(BinOp::Pow, a, k) if nodes(a).is_some_and(|n| n.len() > 1) => match constant(k, params) {
            Some(k) if k >= 1.0 && k <= 12.0 && k.fract() == 0.0 => {
                let base = opened(a, params)?;
                if base.len() == 1 && base[0].len() == 1 {
                    return whole();
                }
                (1..k as usize).try_fold(base.clone(), |out, _| times(&out, &base))
            }
            _ => whole(),
        },
        _ => whole(),
    }
}

/// 条件を「かつ」の 1 つずつに分けた指示関数（分けられない条件は、そのまま 1 つ）
fn conditions(cond: Option<&Expr>) -> Vec<Expr> {
    let Some(c) = cond else { return Vec::new() };
    let split = (|| {
        let Expr::Call(Func::Piece, args) = c else { return None };
        events_of(c)?;
        let (Expr::Num(k), Expr::Num(strict)) = (&args[0], &args[1]) else { return None };
        Some((0..*k as usize).map(|j| call(Func::Piece, vec![num(1.0), num(f64::from((*strict as u64 >> j & 1) as u32)), args[2 + j].clone(), num(1.0), num(0.0), num(0.0), num(0.0)])).collect::<Vec<_>>())
    })();
    split.unwrap_or_else(|| vec![c.clone()])
}

/// 平均の計算 1 回分: 条件と、もう計算したまとまり
pub(super) struct Terms<'a> {
    params: &'a Params,
    conditions: Vec<Expr>,
    kept: Vec<(Vec<Expr>, Found<f64>)>,
    how: How,
}

impl<'a> Terms<'a> {
    pub(super) fn new(cond: Option<&Expr>, params: &'a Params) -> Terms<'a> {
        Terms { params, conditions: conditions(cond), kept: Vec::new(), how: How::Sum }
    }

    /// 今までに使った求め方（積分を 1 つでも使えば積分）
    pub(super) fn how(&self) -> How {
        self.how
    }

    /// 条件の確率 $P(B)$
    pub(super) fn chance(&mut self) -> Found<f64> {
        let factors = self.conditions.clone();
        self.product(factors)
    }

    /// $E[g\,\mathbf 1_B]$
    pub(super) fn total(&mut self, g: &Expr) -> Found<f64> {
        if !free_vars(g, self.params).is_empty() || self.conditions.iter().any(|c| !free_vars(c, self.params).is_empty()) {
            return Err(Failure::Unknown);
        }
        let whole = |s: &mut Self| {
            let mut f = vec![g.clone()];
            f.extend(s.conditions.iter().cloned());
            s.product(f)
        };
        // 1 つのまとまりで済むなら、開かない（開くと、消し合う無限大ができることがある）
        match whole(self) {
            Err(Failure::Unknown) => {}
            done => return done,
        }
        let mut sum = 0.0;
        for mut factors in opened(g, self.params).ok_or(Failure::Unknown)? {
            factors.extend(self.conditions.iter().cloned());
            sum += match self.product(factors) {
                Ok(v) => v,
                // 項が無限大でも、合わせた量は有限かもしれない
                Err(_) => return Err(Failure::Unknown),
            };
        }
        if sum.is_finite() { Ok(sum) } else { Err(Failure::Unknown) }
    }

    /// 条件つきの平均 $E[g\mid B]$（`chance` は 0 でない $P(B)$）
    pub(super) fn mean(&mut self, g: &Expr, chance: f64) -> Found<f64> {
        Ok(self.total(g)? / chance)
    }

    /// 因子の積の平均
    fn product(&mut self, factors: Vec<Expr>) -> Found<f64> {
        let mut out = 1.0;
        let mut groups: Vec<(Vec<Expr>, Vec<Expr>)> = Vec::new();
        for f in factors {
            let own = nodes(&f).ok_or(Failure::Unknown)?;
            if own.is_empty() {
                out *= constant(&f, self.params).ok_or(Failure::Unknown)?;
                continue;
            }
            let (mut names, mut parts) = (own, vec![f]);
            let mut rest = Vec::new();
            for g in groups {
                if g.0.iter().any(|n| names.contains(n)) {
                    names.extend(g.0.into_iter().filter(|n| !names.contains(n)).collect::<Vec<_>>());
                    parts.splice(0..0, g.1);
                } else {
                    rest.push(g);
                }
            }
            rest.push((names, parts));
            groups = rest;
        }
        for (names, parts) in groups {
            out *= match self.kept.iter().find(|k| k.0 == parts) {
                Some(k) => k.1?,
                None => {
                    let v = self.group(&names, &parts);
                    self.kept.push((parts, v));
                    v?
                }
            };
        }
        if out.is_finite() { Ok(out) } else { Err(Failure::Unknown) }
    }

    /// 乱数の重なる因子の積の平均
    fn group(&mut self, names: &[Expr], parts: &[Expr]) -> Found<f64> {
        // 1 次式 1 つなら、分布の平均の式
        if let [Some((rest, terms))] = parts.iter().map(|p| parts_of(p, self.params)).collect::<Vec<_>>().as_slice() {
            let mean = terms.iter().try_fold(*rest, |s, (n, d)| match super::moments(n) {
                Some((Expr::Num(m), _)) if m.is_finite() => Some(s + d * m),
                _ => None,
            });
            if let Some(m) = mean {
                return Ok(m);
            }
        }
        let sources = names.iter().map(Source::of).collect::<Option<Vec<_>>>().ok_or(Failure::Unknown)?;
        let name = |k: usize| format!("#draw{k}");
        let open = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|k| Expr::Var(name(k))));
        // 続いた値の乱数の 1 次式が、ちょうど 1 つの値になる条件は確率 0
        if parts.iter().any(|p| pinned(p, self.params)) {
            return Ok(0.0);
        }
        let (smooth, whole): (Vec<usize>, Vec<usize>) = (0..names.len()).partition(|&k| sources[k].continuous());
        match smooth.as_slice() {
            [] => self.sum(&sources, &parts.iter().map(open).collect::<Vec<_>>()),
            &[_] | &[_, _] => {
                if smooth.len() == 2 && whole.is_empty() {
                    if let Some((node, parts)) = projected(parts, self.params) {
                        return self.group(&[node], &parts);
                    }
                }
                self.how = How::Integral;
                // 2 つなら、連続の節はそのまま残す
                let plain = smooth.len() == 2;
                let open = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|m| m == n).filter(|k| !plain || !smooth.contains(k)).map(|k| Expr::Var(name(k))));
                let parts: Vec<Expr> = parts.iter().map(open).collect();
                let size: usize = whole.iter().map(|&k| sources[k].atoms(9.0).len().max(1)).fold(1, usize::saturating_mul);
                if size > OUTER {
                    return Err(Failure::Unknown);
                }
                let mut total = 0.0;
                let mut at = vec![0usize; whole.len()];
                let lists: Vec<Vec<(f64, f64)>> = whole.iter().map(|&k| sources[k].atoms(9.0)).collect();
                loop {
                    let chance: f64 = at.iter().zip(&lists).map(|(i, l)| l[*i].1).product();
                    let fixed: Vec<Expr> = parts
                        .iter()
                        .map(|p| p.substitute(&|v: &str| whole.iter().position(|&k| name(k) == v).map(|j| num(lists[j][at[j]].0))))
                        .collect();
                    total += chance * match smooth.as_slice() {
                        &[x, y] => super::pairs::Pair::new([&names[x], &names[y]], &fixed, self.params).and_then(|p| p.checked()).ok_or(Failure::Unknown)?,
                        s => integral(&sources[s[0]], &fixed, &name(s[0]), self.params)?,
                    };
                    // 次の組
                    let Some(j) = (0..at.len()).find(|&j| at[j] + 1 < lists[j].len()) else { return Ok(total) };
                    at[j] += 1;
                    at[..j].fill(0);
                }
            }
            _ if whole.is_empty() => {
                let (node, parts) = projected(parts, self.params).ok_or(Failure::Unknown)?;
                self.group(&[node], &parts)
            }
            _ => Err(Failure::Unknown),
        }
    }

    /// 離散の値の組のすべての和
    fn sum(&self, sources: &[Source], parts: &[Expr]) -> Found<f64> {
        let names: Vec<String> = (0..sources.len()).map(|k| format!("#draw{k}")).collect();
        let vars: Vec<&str> = names.iter().map(String::as_str).collect();
        let progs = parts.iter().map(|p| Program::compile_with(p, &vars, self.params).map_err(|_| Failure::Unknown)).collect::<Result<Vec<_>, _>>()?;
        progs.iter().for_each(|p| crate::expand::note_params(p.used_params()));
        let grid = |reach: f64| -> Found<(f64, f64)> {
            let lists: Vec<Vec<(f64, f64)>> = sources.iter().map(|s| s.atoms(reach)).collect();
            let size = lists.iter().map(Vec::len).fold(1, usize::saturating_mul);
            if size > GRID {
                return Err(Failure::Unknown);
            }
            let (mut total, mut large) = (0.0, 0.0f64);
            const CHUNK: usize = 4096;
            for from in (0..size).step_by(CHUNK) {
                let len = CHUNK.min(size - from);
                let mut chance = vec![1.0; len];
                let mut columns = Vec::with_capacity(lists.len());
                let mut step = 1;
                for l in &lists {
                    columns.push((0..len).map(|j| l[(from + j) / step % l.len()].0).collect::<Vec<f64>>());
                    chance.iter_mut().enumerate().for_each(|(j, c)| *c *= l[(from + j) / step % l.len()].1);
                    step *= l.len();
                }
                let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
                let value = multiplied(&progs, &inputs, len);
                for (v, c) in value.iter().zip(&chance) {
                    if !v.is_finite() {
                        // 値の無い所（ln 0 など）は、黙って除かない
                        return Err(Failure::Unknown);
                    }
                    total += v * c;
                    large += (v * c).abs();
                }
            }
            Ok((total, large))
        };
        if !sources.iter().any(Source::endless) {
            return grid(0.0).map(|v| v.0);
        }
        // 限りなくある値は、範囲を広げても変わらなくなるまで
        let mut before = grid(12.0)?;
        for reach in [24.0, 48.0, 96.0, 192.0] {
            let next = match grid(reach) {
                Ok(v) => v,
                Err(_) => break,
            };
            if (next.1 - before.1).abs() <= 1e-13 * next.1 {
                return Ok(next.0);
            }
            before = next;
        }
        if let ([s @ Source::Whole(d)], true) = (sources, parts.len() == 1) {
            // 項の大きさが、先へ行っても減らない（E[2^X]）
            let list = s.atoms(24.0);
            let last: Vec<f64> = list.iter().map(|p| p.0).collect();
            let size: Vec<f64> = multiplied(&progs, &[&last], last.len()).iter().zip(&last).map(|(v, x)| (v * d.pdf(*x)).abs()).collect();
            let half = size.len() / 2;
            if half > 8 && size[half..].iter().all(|v| *v > 0.0) && size[half..].windows(2).all(|w| w[1] >= w[0] * (1.0 - 1e-6)) {
                return Err(Failure::Endless);
            }
        }
        Err(Failure::Unknown)
    }
}

/// 因子の積の値。初めに 0 になった所（条件の外）では、ほかの因子の値が無くてもよい（$E[\ln X\mid X>0]$）
fn multiplied(progs: &[Program], inputs: &[&[f64]], len: usize) -> Vec<f64> {
    let mut out = vec![1.0; len];
    let mut v = vec![0.0; len];
    // 条件は後ろに並ぶ
    for p in progs.iter().rev() {
        p.eval_batch_real(inputs, &mut v);
        out.iter_mut().zip(&v).for_each(|(o, v)| *o = if *o == 0.0 { 0.0 } else { *o * v });
    }
    out
}

/// 密度を掛けた積分
fn integral(source: &Source, parts: &[Expr], var: &str, params: &Params) -> Found<f64> {
    let progs = parts.iter().map(|p| Program::compile_with(p, &[var], params).map_err(|_| Failure::Unknown)).collect::<Result<Vec<_>, _>>()?;
    progs.iter().for_each(|p| crate::expand::note_params(p.used_params()));
    let (mut cuts, ends) = match source {
        Source::Density(d) => {
            let (mean, sd) = d.middle();
            let mut cuts: Vec<f64> = [-24.0, -12.0, -8.0, -5.0, -3.0, -1.5, 0.0, 1.5, 3.0, 5.0, 8.0, 12.0, 24.0].iter().map(|k| mean + k * sd).collect();
            // 山の偏った分布・裾の重い分布は、累積でも分ける
            cuts.extend([1e-9, 1e-4, 0.02, 0.25, 0.5, 0.75, 0.98, 1.0 - 1e-4, 1.0 - 1e-9].iter().map(|p| d.quantile(&|x| crate::views::spread::below(d, x), *p)));
            // べきで減る裾は、桁ごとに分ける
            if d.heavy_tail() {
                cuts.extend((1..=9).flat_map(|k| [-1.0, 1.0].map(|way| mean + way * sd * 10f64.powi(k))));
            }
            (cuts, d.support())
        }
        Source::Own(t) => {
            let Table::Density(d, _) = &**t else { return Err(Failure::Unknown) };
            let cuts = [0.0, 1e-9, 1e-4, 0.02, 0.1, 0.25, 0.5, 0.75, 0.9, 0.98, 1.0 - 1e-4, 1.0 - 1e-9, 1.0].iter().map(|p| d.quantile(*p)).collect();
            (cuts, (f64::NEG_INFINITY, f64::INFINITY))
        }
        _ => return Err(Failure::Unknown),
    };
    cuts.retain(|c| c.is_finite());
    let (lo, hi) = (cuts.iter().copied().fold(f64::INFINITY, f64::min), cuts.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    let width = hi - lo;
    // 条件の端を探す点: 真ん中は細かく、遠くは粗く
    let (mean, sd) = match source {
        Source::Density(d) => d.middle(),
        _ => (0.5 * (lo + hi), 0.05 * width),
    };
    let spots: Vec<f64> = (-600..=600).map(|k| mean + sd * (0.03 * f64::from(k)).sinh()).filter(|x| (ends.0..=ends.1).contains(x)).collect();
    for p in parts {
        // 折れ目・特異点
        cuts.extend(crate::breakpoints::find(p, var, params, lo.max(mean - 40.0 * sd), hi.min(mean + 40.0 * sd)).points);
        cuts.extend(edges(p, var, params, &spots));
        // 分布の幅に比べて細い山
        cuts.extend(crate::breakpoints::peak_cuts(p, var, params, lo, hi));
    }
    if let Source::Own(t) = source {
        if let Table::Density(_, own) = &**t {
            cuts.extend(crate::breakpoints::find(&own.body, super::SAMPLE, params, lo - width, hi + width).points);
        }
    }
    let density = |xs: &[f64]| -> Vec<f64> {
        match source {
            Source::Density(d) => xs.iter().map(|x| d.pdf(*x)).collect(),
            Source::Own(t) => match &**t {
                Table::Density(d, own) => {
                    let mut out = vec![0.0; xs.len()];
                    own.prog.eval_batch_real(&[xs], &mut out);
                    out.iter().map(|v| if v.is_finite() { v / d.total } else { 0.0 }).collect()
                }
                _ => vec![f64::NAN; xs.len()],
            },
            _ => vec![f64::NAN; xs.len()],
        }
    };
    let mut points: Vec<f64> = cuts.into_iter().filter(|c| c.is_finite() && *c > ends.0 && *c < ends.1).chain([ends.0, ends.1]).collect();
    points.sort_by(f64::total_cmp);
    // 丸めだけ違う同じ点（四分位と条件の端が重なるなど）は 1 つに。細すぎる区間は積分できない
    points.dedup_by(|b, a| a.is_finite() && *b - *a <= 1e-12 * (a.abs() + sd));
    // 中身の値 v を `shape(v)` に替えた積分
    let whole = |shape: &dyn Fn(f64) -> f64| -> Found<f64> {
        let missing = std::cell::Cell::new(false);
        let mut f = |xs: &[f64], out: &mut [f64]| {
            let value = multiplied(&progs, &[xs], xs.len());
            for ((o, v), p) in out.iter_mut().zip(value).zip(density(xs)) {
                // 密度が 0 の所では、値が無くてもよい
                *o = if p == 0.0 { 0.0 } else { shape(v) * p };
                missing.set(missing.get() || v.is_nan() && p > 0.0);
            }
        };
        // べきで減る裾: 遠くで「大きさ × x」が減らなければ、積分は収束しない
        if let Source::Density(d) = source {
            for (end, way) in [(ends.0, -1.0), (ends.1, 1.0)] {
                if !(d.heavy_tail() && end.is_infinite()) {
                    continue;
                }
                let xs = [1e5, 1e6, 1e7, 1e8].map(|k| mean + way * sd * k);
                let mut ys = [0.0; 4];
                f(&xs, &mut ys);
                let size: Vec<f64> = xs.iter().zip(ys).map(|(x, y)| (x * y).abs()).collect();
                if size.iter().all(|v| *v > 0.0) && size.windows(2).all(|w| w[1] >= w[0] * (1.0 - 1e-3)) {
                    return Err(Failure::Endless);
                }
            }
        }
        let (mut total, mut large) = (0.0, 0.0f64);
        // 区間ごとの、中の 31 点の値
        let probes: Vec<Vec<f64>> = points
            .windows(2)
            .map(|w| {
                (1..32)
                    .map(|k| {
                        let mut y = [0.0];
                        f(&[inside_of(w[0], w[1], f64::from(k) / 32.0)], &mut y);
                        y[0]
                    })
                    .collect()
            })
            .collect();
        let bound = |w: &[f64], v: &[f64]| if (w[1] - w[0]).is_finite() { (w[1] - w[0]) * v.iter().fold(0.0f64, |m, y| m.max(y.abs())) } else { 0.0 };
        let around = points.windows(2).zip(&probes).map(|(w, v)| bound(w, v)).fold(0.0f64, f64::max);
        for (w, v) in points.windows(2).zip(&probes) {
            // 条件の外（どこも 0）の区間は飛ばす
            if v.iter().all(|y| *y == 0.0) {
                continue;
            }
            // 丸めだけ違う 2 つの端の間（sin² の 0 の点と範囲の端 π など）は、相対の誤差の目標に届かない。答えの桁に出ない大きさなら、点の値で足す
            if (w[1] - w[0]).is_finite() && w[1] - w[0] <= 1e-6 * sd && v.iter().all(|y| y.is_finite()) && bound(w, v) <= 1e-17 * around {
                total += (w[1] - w[0]) * v.iter().sum::<f64>() / v.len() as f64;
                continue;
            }
            let budget = Budget::new(400_000);
            let tol = Tol { rel: 1e-12, panels: 2000, ends: false };
            let v = if w[0].is_finite() && w[1].is_finite() {
                integrate_split(&mut f, w[0], w[1], &[], false, tol, &budget)
            } else {
                // 無限の側は x = m + L/s（0 < s ≤ 1）と置き換える。L は、有限の端の、真ん中からの離れ
                let far = if w[0].is_finite() { w[0] - mean } else { w[1] - mean };
                let mut g = |ss: &[f64], out: &mut [f64]| {
                    let xs: Vec<f64> = ss.iter().map(|s| mean + far / s).collect();
                    f(&xs, out);
                    out.iter_mut().zip(ss).for_each(|(o, s)| *o = if *o == 0.0 { 0.0 } else { *o * far.abs() / (s * s) });
                };
                integrate_split(&mut g, 0.0, 1.0, &[], false, tol, &budget)
            };
            if missing.get() || budget.exhausted() || budget.nondecay.get() || budget.slowdecay.get() || budget.unresolved.get() {
                return Err(Failure::Unknown);
            }
            let v = match v {
                Ok(v) if v.is_finite() => v,
                Err(Trouble::Diverges { .. }) => return Err(Failure::Endless),
                _ => return Err(Failure::Unknown),
            };
            total += v;
            large = large.max(v.abs());
        }
        // 打ち消し合って残った、丸めだけの値は 0
        Ok(if total.abs() <= 1e-13 * large { 0.0 } else { total })
    };
    match whole(&|v| v) {
        // 正と負が打ち消し合って 0 になる積分は、相対の誤差の目標に届かない。打ち消し合わない 2 つの差にする
        Err(Failure::Unknown) => Ok(whole(&|v| v.abs() + v)? - whole(&f64::abs)?),
        done => done,
    }
}

/// 等号の条件 $L=c$ で、$L$ が続いた値の乱数の入った 1 次式か
fn pinned(e: &Expr, params: &Params) -> bool {
    let Expr::Call(Func::Piece, args) = e else { return false };
    let (Some(_), Some(Expr::Neg(a))) = (events_of(e), args.get(2)) else { return false };
    let Expr::Call(Func::Abs, d) = &**a else { return false };
    parts_of(&d[0], params).is_some_and(|(_, l)| l.iter().any(|t| Source::of(&t.0).is_some_and(|s| s.continuous())))
}

/// 区間（端は無限でもよい）の中の点（割合 s）
fn inside_of(a: f64, b: f64, s: f64) -> f64 {
    match (a.is_finite(), b.is_finite()) {
        (true, true) => a + (b - a) * s,
        (true, false) => a + a.abs().max(1.0) * s / (1.0 - s),
        (false, true) => b - b.abs().max(1.0) * (1.0 - s) / s,
        _ => (2.0 * s - 1.0) / (s * (1.0 - s)),
    }
}

/// 条件の余裕の符号が変わる所: 1 次式ならちょうどの端、ほかは `spots` の間で変わる所を半分ずつに挟む
fn edges(e: &Expr, var: &str, params: &Params, spots: &[f64]) -> Vec<f64> {
    let mut out = Vec::new();
    walk(e, &mut |n| {
        if let Expr::Call(Func::Piece, args) = n {
            for m in args[2..].iter().filter(|m| m.uses_var(var)) {
                let Ok(p) = Program::compile_with(m, &[var], params) else { continue };
                let at = |x: f64| {
                    let mut y = [0.0];
                    p.eval_batch_real(&[&[x]], &mut y);
                    y[0]
                };
                let line = |x: f64, y: f64| (at(0.0) + (at(1.0) - at(0.0)) * x - y).abs() <= 1e-12 * (y.abs() + at(0.0).abs());
                if [2.0, -1.0, 7.5].into_iter().all(|x| line(x, at(x))) && at(1.0) != at(0.0) {
                    out.push(-at(0.0) / (at(1.0) - at(0.0)));
                    continue;
                }
                let ys: Vec<f64> = spots.iter().map(|x| at(*x)).collect();
                for (x, y) in spots.windows(2).zip(ys.windows(2)) {
                    if (y[0] >= 0.0) == (y[1] >= 0.0) {
                        continue;
                    }
                    let (mut a, mut b) = (x[0], x[1]);
                    for _ in 0..80 {
                        let c = 0.5 * (a + b);
                        if (at(c) >= 0.0) == (y[0] >= 0.0) { a = c } else { b = c }
                    }
                    out.push(0.5 * (a + b));
                }
            }
        }
        false
    });
    out.retain(|v| v.is_finite());
    out
}

/// 正規分布だけのまとまり: 条件（後ろの因子）がどれも同じ 1 次式 $S = \sum c_kX_k$ についてで、残りの因子が 1 つの 1 次式 $L$ だけなら、
/// $E[L\mid S] = m_L + \frac{\operatorname{Cov}(L,S)}{\operatorname{Var}S}(S - m_S)$ に替えて、$S$ 1 つの式にする
fn projected(parts: &[Expr], params: &Params) -> Option<(Expr, Vec<Expr>)> {
    let edge = |e: &Expr| -> Option<Expr> {
        let Expr::Call(Func::Piece, args) = e else { return None };
        (events_of(e).is_some() && args.len() == 7).then(|| args[2].clone())
    };
    let (conds, rest): (Vec<&Expr>, Vec<&Expr>) = parts.iter().partition(|p| edge(p).is_some());
    let first = conds.first()?;
    // 等号の余裕 −|d| は、確率 0 の条件（確率の計算は 0 を返す）
    if conds.iter().any(|c| matches!(edge(c), Some(Expr::Neg(a)) if matches!(&*a, Expr::Call(Func::Abs, _)))) {
        return None;
    }
    let (_, base) = parts_of(&edge(first)?, params)?;
    let (mean, var) = law_of_sum(&base)?;
    if !(var > 0.0) {
        return None;
    }
    let node = super::rand_node(vec![num(0.0), num(mean), num(var), num(0.0), num(fieldnum::rng::name_id("#sum") as f64), num(0.0), Expr::Var(super::SAMPLE.into())]);
    let mut out = Vec::new();
    match rest.as_slice() {
        [] => {}
        [l] => {
            let (c, own) = parts_of(l, params)?;
            let own_mean = law_of_sum(&own)?.0;
            let slope = cov(&own, &base)? / var;
            out.push(add(num(c + own_mean), mul(num(slope), sub(node.clone(), num(mean)))));
        }
        _ => return None,
    }
    for c in &conds {
        let Expr::Call(f, args) = c else { return None };
        let (rest, own) = parts_of(&edge(c)?, params)?;
        // S の何倍か
        let k = own.first()?.1 / base.iter().find(|t| t.0 == own[0].0)?.1;
        let same = own.len() == base.len() && own.iter().all(|t| base.iter().any(|b| b.0 == t.0 && (b.1 * k - t.1).abs() <= 1e-12 * t.1.abs()));
        if !same {
            return None;
        }
        let mut args = args.clone();
        args[2] = add(num(rest), mul(num(k), node.clone()));
        out.push(Expr::Call(*f, args));
    }
    Some((node, out))
}

/// 1 次式の、決まった部分の値と、節ごとの係数（0 でないもの）
pub(super) fn parts_of(e: &Expr, params: &Params) -> Option<(f64, Vec<(Expr, f64)>)> {
    let l = linear(e, params, &is_law)?;
    let rest = constant(&l.rest, params)?;
    Some((rest, l.terms.into_iter().filter(|t| t.1 != 0.0).collect()))
}

/// 独立な正規分布の和の、平均と分散
pub(super) fn law_of_sum(terms: &[(Expr, f64)]) -> Option<(f64, f64)> {
    terms.iter().try_fold((0.0, 0.0), |(m, v), (n, c)| match super::law_of_node(n)?.0 {
        Dist::Normal { mean, var } => Some((m + c * mean, v + c * c * var)),
        _ => None,
    })
}

/// 独立な乱数の 1 次式どうしの共分散（共通の乱数の分だけ）
pub(super) fn cov(a: &[(Expr, f64)], b: &[(Expr, f64)]) -> Option<f64> {
    let mut out = 0.0;
    for (n, c) in a {
        for (_, d) in b.iter().filter(|t| t.0 == *n) {
            let Expr::Call(_, args) = n else { return None };
            let (Expr::Num(kind), Expr::Num(p), Expr::Num(q)) = (&args[0], &args[1], &args[2]) else { return None };
            out += c * d * super::known_moments(*kind as usize, *p, *q)?.1;
        }
    }
    Some(out)
}

/// 条件の余裕を持つ指示関数で、条件の中だけの値にした式（外では 0。値の無い標本を条件が外していればよい）
pub(super) fn inside(cond: &Expr, e: Expr) -> Expr {
    super::when(bin(BinOp::Sub, cond.clone(), num(0.5)), e, num(0.0))
}
