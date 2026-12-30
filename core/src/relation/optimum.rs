//! 条件の上の上限・下限 $\sup\{f(v)\mid\text{条件}\}$（文書 33 の TI4）。
//!
//! `\sup_{\lVert v\rVert=1}\lVert Av\rVert`・`\max_{x^2+y^2=1}xy` は、定義のとおり集合 $\{f\mid\text{条件}\}$ の上限として読む
//! （書き直しは構文解析）。動く文字が 2 つ以上の成分を持つとき（平面・空間のベクトル、x と y の組）を、ここで計算する。
//!
//! 計算: 動く点を $v=t\,u$（u は向き、$t>0$）と書き、向きごとに t の側の条件の境目と、いちばん良い t を求める。向きは格子で全部調べてから、
//! 良かった所を詰める。条件の形（どのノルムか・楕円か・直線か）を見分けないので、どの書き方でも同じ道になる。
//! ベクトルかどうかと成分の数は、使われ方（ノルムの中・行列との積・$v\in\mathbb R^2$）で決める。

pub(crate) mod ball;
pub(crate) mod rayleigh;

use super::judge::Tri;
use super::order::snap;
use crate::eval::{Params, Program};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 見つけた上限（下限）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Best {
    pub value: f64,
    /// 集合に入るか
    pub attained: Tri,
    /// t をいくらでも動かせる所まで続き、値が決まらない
    pub open: bool,
    /// 取る点（動く文字の成分の順。取る点が無ければ、近づく点）
    pub at: Vec<f64>,
    /// 向きを探した値でなく、式から決めた値か（平方完成・特異値）
    pub exact: bool,
}

/// 動く成分の数の上限
const COMPONENTS: usize = 3;
/// 向きの数（平面・空間）
const TURN: usize = 720;
const SPHERE: usize = 1600;
/// t の列: 10 の −4 乗から 6 乗まで、1 桁ごとの点の数
const PER_DECADE: usize = 10;
const DECADES: (i32, i32) = (-4, 6);
/// 詰める向きの数
const STARTS: usize = 4;
/// 条件の境目の上と見る余裕
const ON_EDGE: f64 = 1e-9;

/// 集合 {`point` ∣ `cond`} の上限（`up` でなければ下限）。読めない条件・点の見つからない条件なら None。
/// `vectors` なら、ベクトルを動かすときだけ
pub(crate) fn over(point: &Expr, cond: &Formula, params: &Params, up: bool, vectors: bool) -> Option<Result<Best, String>> {
    let (point, cond) = (&rayleigh::turned(point, params), &cond.rewrite_exprs(&|e| Some(rayleigh::turned(e, params))));
    let (names, kinds) = ball::moving(point, cond, params)?;
    if let ([x], [Kind::Number]) = (names.as_slice(), kinds.as_slice()) {
        if let Some(best) = stepped(point, cond, x, params, up) {
            return Some(Ok(best));
        }
    }
    if vectors && kinds.iter().all(|k| *k == Kind::Number) {
        return whole_quadratic(point, cond, &names, &vec![1; names.len()], params, up).map(Ok);
    }
    let mut last = None;
    for n in 2..=ball::TRY {
        let sizes: Vec<usize> = kinds.iter().map(|k| match k { Kind::Number => 1, Kind::Vector => n, Kind::Sized(k) => *k }).collect();
        let total: usize = sizes.iter().sum();
        // 全体の上の 2 次式（最小二乗法 min ‖Av − b‖）は、平方完成で（文書 33 の TI10）
        if let Some(best) = whole_quadratic(point, cond, &names, &sizes, params, up) {
            return Some(Ok(best));
        }
        // 単位球の上の線形写像の伸び（作用素ノルム）は、特異値で（文書 33 の TS3）
        if let Some(best) = ball::best(point, cond, &names, &sizes, params, up) {
            return Some(Ok(best));
        }
        // 二次形式の、球・楕円の上の最大と最小（レイリー商）は、固有値で（文書 37 の LN6）
        if let Some(best) = rayleigh::best(point, cond, &names, &sizes, params, up) {
            return Some(Ok(best));
        }
        if total > COMPONENTS {
            last.get_or_insert(Err(format!("動かす成分が {total} 個の上限・下限は、まだ計算できません（{COMPONENTS} 個まで）")));
            if !kinds.contains(&Kind::Vector) {
                break;
            }
            continue;
        }
        match Search::new(point, cond, &names, &sizes, params, up) {
            Ok(Some(s)) => return s.run().map(Ok).or(last),
            Ok(None) => return None,
            // 行列と大きさが合わない: 次の成分の数で
            Err(e) => last = Some(Err(e)),
        }
        if !kinds.contains(&Kind::Vector) {
            break;
        }
    }
    last
}

/// 動く文字の数
pub(crate) fn letters(point: &Expr, cond: &Formula, params: &Params) -> usize {
    ball::moving(point, cond, params).map_or(0, |m| m.0.len())
}

/// 動く文字と、成分の数の組み合わせ（ベクトルの成分の数は 2 から順に）
fn kind_sizes(point: &Expr, cond: &Formula, params: &Params) -> Option<Vec<(Vec<String>, Vec<usize>)>> {
    let (names, kinds) = ball::moving(point, cond, params)?;
    let most = if kinds.contains(&Kind::Vector) { ball::TRY } else { 2 };
    Some((2..=most).map(|n| (names.clone(), kinds.iter().map(|k| match k { Kind::Number => 1, Kind::Vector => n, Kind::Sized(k) => *k }).collect())).collect())
}

/// 動く文字が 1 つの数で、式に跳ぶ所・値の無い所があるとき（[`super::optimum_line`]）。式がなめらか・条件が読めないなら None
fn stepped(point: &Expr, cond: &Formula, x: &str, params: &Params, up: bool) -> Option<Best> {
    // 等式で決まる点（x² = 2）・条件の無い式（{f(x) | x ∈ ℝ}）も、読めれば同じ道で
    let mut c = Conditions::default();
    if !c.add(cond, params, 0).ok()? || c.holes || !c.zero.is_empty() {
        return None;
    }
    let goal = number(point, params).ok()?;
    let mut parts = Vec::new();
    crate::breakpoints::collect(&goal, x, &mut parts);
    // √・|x| の折れ目だけなら、値は続いている（今までの道）
    if !parts.iter().any(|(_, k)| *k != crate::breakpoints::Kind::Jump) {
        return None;
    }
    let compile = |e: &Expr| Program::compile_with(e, &[x], params).ok();
    let least: Vec<(Program, bool)> = c.least.iter().map(|(e, s)| Some((compile(e)?, *s))).collect::<Option<_>>()?;
    let apart: Vec<Program> = c.apart.iter().map(&compile).collect::<Option<_>>()?;
    // 条件の境目: 原点と、原点からの半直線の上の符号の変わる所
    let probe = Search { n: 1, goal: compile(&goal)?, least: Vec::new(), zero: None, apart: Vec::new(), holes: false, sign: 1.0 };
    let count = (DECADES.1 - DECADES.0) as usize * PER_DECADE;
    let ts: Vec<f64> = (0..=count).map(|k| 10f64.powf(DECADES.0 as f64 + k as f64 / PER_DECADE as f64)).collect();
    let mut cuts = vec![0.0];
    for p in least.iter().map(|l| &l.0).chain(&apart) {
        for u in [[1.0], [-1.0]] {
            let v = probe.along(p, &u, &ts);
            for k in 0..ts.len() {
                if v[k] == 0.0 {
                    cuts.push(u[0] * ts[k]);
                } else if k > 0 && v[k] * v[k - 1] < 0.0 {
                    cuts.push(u[0] * probe.root(p, &u, ts[k - 1], ts[k], v[k - 1] < 0.0));
                }
            }
        }
    }
    // 式の跳ぶ所・値の無い所は、条件の合う範囲（無限なら原点から 32 まで）の中で探す
    let (lo, hi) = cuts.iter().fold((0.0f64, 0.0f64), |(a, b), &c| (a.min(c), b.max(c)));
    let wide = |c: f64| least.iter().all(|(p, _)| probe.along(p, &[1.0], &[c])[0] > 0.0);
    let (endless_low, endless_high) = (wide(lo - 1e6), wide(hi + 1e6));
    let (a, b) = (if endless_low { lo - 32.0 } else { lo }, if endless_high { hi + 32.0 } else { hi });
    if b <= a {
        return None;
    }
    let found = crate::breakpoints::find(&goal, x, params, a, b);
    // 分ける点が多すぎる（⌊x⌋ の長い区間）ときは、今までの道
    if found.too_many_singular || found.points.len() + 1 >= crate::breakpoints::MAX_POINTS {
        return None;
    }
    // 端の点も、式の値の無い所かもしれない（1 で終わる (x² − 1)/(x − 1)）が、端はもう分ける点に入っている
    cuts.extend(found.points.iter().map(|p| snap(*p)));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|p, q| (*p - *q).abs() <= 1e-13 * (1.0 + q.abs()));
    super::optimum_line::Line { goal: &probe.goal, least: &least, apart: &apart, sign: if up { 1.0 } else { -1.0 } }.run(&cuts)
}

/// 動く文字の成分の名前
fn parts_of(names: &[String], sizes: &[usize]) -> Vec<Vec<String>> {
    names.iter().zip(sizes).map(|(v, &n)| if n == 1 { vec![v.clone()] } else { (1..=n).map(|j| format!("{v} {j}")).collect() }).collect()
}

/// ベクトルの文字を、成分の組に替える
fn put(e: &Expr, names: &[String], parts: &[Vec<String>]) -> Expr {
    e.substitute(&|n| {
        let k = names.iter().position(|v| v == n)?;
        (parts[k].len() > 1).then(|| Expr::Tuple(parts[k].iter().map(|p| Expr::Var(p.clone())).collect()))
    })
}

/// 条件が ℝⁿ の全体で、式が 2 次式（かその平方根）のときの、正確な最小・最大。値が決まらない・その形でないときは None
fn whole_quadratic(point: &Expr, cond: &Formula, names: &[String], sizes: &[usize], params: &Params, up: bool) -> Option<Best> {
    use crate::views::setmath::quadratic::{least, Least};
    let parts = parts_of(names, sizes);
    let mut c = Conditions::default();
    let read = c.add(&cond.rewrite_exprs(&|e| Some(put(e, names, &parts))), params, 0).ok()?;
    if !read || c.holes || !c.least.is_empty() || !c.zero.is_empty() || !c.apart.is_empty() {
        return None;
    }
    let goal = number(&put(point, names, &parts), params).ok()?;
    match least(&goal, &parts.concat(), up)? {
        Least::At { value, point, .. } => Some(Best { value: value.v, attained: Tri::In, open: false, at: point.iter().map(|x| x.v).collect(), exact: true }),
        Least::Endless => None,
    }
}

// ---------------------------------------------------------------------------
// 動く文字
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Number,
    /// ベクトル（成分の数は式から決まる）
    Vector,
    /// v ∈ ℝ² のように、成分の数が書いてある
    Sized(usize),
}

/// 文字 `name` が、使われ方からベクトルか
fn kind(f: &Formula, name: &str, moving: &[String], params: &Params) -> Kind {
    let mut size = None;
    memberships(f, &mut |e, s| {
        if matches!(e, Expr::Var(v) if v == name) {
            size = size.or(dimension(s, 0));
        }
    });
    if let Some(n) = size {
        return if n == 1 { Kind::Number } else { Kind::Sized(n) };
    }
    let matrix = |e: &Expr| !moving.iter().any(|m| e.uses_var(m)) && matches!(crate::expand::matrix_value(e, params), Ok(Some((r, c, _))) if r * c > 1);
    let found = std::cell::Cell::new(false);
    // 組 (x, y) の中の文字は、組の成分の数
    let uses = |e: &Expr| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| match x {
            Expr::Tuple(_) | Expr::Matrix { .. } => Some(x.clone()),
            // A(x, y)
            Expr::Apply { args, .. } if args.len() > 1 => Some(x.clone()),
            Expr::Var(n) if n == name => {
                hit.set(true);
                None
            }
            _ => None,
        });
        hit.get()
    };
    f.rewrite_exprs(&|e| {
        e.rewrite(&|x| {
            let hit = match x {
                Expr::Op { op, args } => matches!(op.as_str(), "norm" | "lpnorm" | "dot" | "transpose") && args.iter().take(2).any(uses),
                Expr::Bin(BinOp::Mul, a, b) => uses(a) && matrix(b) || uses(b) && matrix(a),
                _ => false,
            };
            if hit {
                found.set(true);
            }
            None
        });
        None
    });
    if found.get() { Kind::Vector } else { Kind::Number }
}

/// 論理式の中の所属 点 ∈ 集合 を、全部見る
fn memberships(f: &Formula, see: &mut dyn FnMut(&Expr, &SetE)) {
    match f {
        Formula::And(v) => v.iter().for_each(|g| memberships(g, see)),
        Formula::In(e, s) => see(e, s),
        _ => {}
    }
}

/// 集合の点の成分の数（分かるときだけ）
fn dimension(s: &SetE, depth: usize) -> Option<usize> {
    match s {
        SetE::Numbers('ℝ') | SetE::Interval { .. } => Some(1),
        SetE::Product(parts) => parts.iter().map(|p| dimension(p, depth)).sum(),
        SetE::Diff(a, _) | SetE::Inter(a, _) => dimension(a, depth),
        SetE::Builder { point: Expr::Tuple(p), .. } => Some(p.len()),
        SetE::Named(n) if depth < 8 => dimension(&crate::expand::set_def(n)?, depth + 1),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 条件
// ---------------------------------------------------------------------------

/// 条件を、0 と比べる式に直したもの
#[derive(Default)]
struct Conditions {
    /// 0 以上（真なら、0 は含まない）
    least: Vec<(Expr, bool)>,
    /// 0 に等しい
    zero: Vec<Expr>,
    /// 0 でない
    apart: Vec<Expr>,
    /// 除く点がある（v ∈ ℝ² ∖ {0}）
    holes: bool,
}

impl Conditions {
    /// 「かつ」でつないだ関係と所属だけ。ほかの形は偽
    fn add(&mut self, f: &Formula, params: &Params, depth: usize) -> Result<bool, String> {
        use crate::diff::sub;
        match f {
            Formula::True => Ok(true),
            Formula::And(v) => v.iter().try_fold(true, |ok, g| Ok(ok && self.add(g, params, depth)?)),
            Formula::Ne(a, b) => {
                // v ≠ 0: 成分の組と 0 は、どれかの成分が 0 でない（1 点を除くだけ）
                match (components(a, params)?, components(b, params)?) {
                    (Some(_), _) | (_, Some(_)) => self.holes = true,
                    _ => self.apart.push(number(&sub(a.clone(), b.clone()), params)?),
                }
                Ok(true)
            }
            Formula::Chain(c) => {
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                    if *r == Rel::Eq {
                        // A v = (1, 2) は成分ごと
                        if let (Some(p), Some(q)) = (components(a, params)?, components(b, params)?) {
                            if p.len() != q.len() {
                                return Err("成分の数の違うベクトルは比べられません".into());
                            }
                            self.zero.extend(p.into_iter().zip(q).map(|(x, y)| sub(x, y)));
                            continue;
                        }
                    }
                    let (a, b) = (number(a, params)?, number(b, params)?);
                    match r {
                        Rel::Le => self.least.push((sub(b, a), false)),
                        Rel::Lt => self.least.push((sub(b, a), true)),
                        Rel::Ge => self.least.push((sub(a, b), false)),
                        Rel::Gt => self.least.push((sub(a, b), true)),
                        Rel::Eq => self.zero.push(sub(a, b)),
                    }
                }
                Ok(true)
            }
            Formula::In(e, s) => self.member(e, s, params, depth),
            _ => Ok(false),
        }
    }

    fn member(&mut self, e: &Expr, s: &SetE, params: &Params, depth: usize) -> Result<bool, String> {
        use crate::diff::sub;
        match s {
            SetE::Numbers('ℝ') => Ok(true),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let v = number(e, params)?;
                if lo.infinity_sign().is_none() {
                    self.least.push((sub(v.clone(), number(lo, params)?), *lo_open));
                }
                if hi.infinity_sign().is_none() {
                    self.least.push((sub(number(hi, params)?, v), *hi_open));
                }
                Ok(true)
            }
            SetE::Product(parts) => {
                let Some(items) = components(e, params)? else { return Ok(false) };
                if items.len() != parts.len() {
                    return Err("成分の数の違う集合です".into());
                }
                items.iter().zip(parts).try_fold(true, |ok, (x, p)| Ok(ok && self.member(x, p, params, depth)?))
            }
            SetE::Diff(a, b) if matches!(**b, SetE::Finite(_)) => {
                self.holes = true;
                self.member(e, a, params, depth)
            }
            SetE::Inter(a, b) => Ok(self.member(e, a, params, depth)? && self.member(e, b, params, depth)?),
            SetE::Named(n) if depth < 8 => match crate::expand::set_def(n) {
                Some(d) => self.member(e, &d, params, depth + 1),
                None => Ok(false),
            },
            SetE::Builder { point, cond } => {
                let vars: Vec<String> = match point {
                    Expr::Var(v) => vec![v.clone()],
                    Expr::Tuple(p) => p.iter().filter_map(|x| if let Expr::Var(v) = x { Some(v.clone()) } else { None }).collect(),
                    _ => return Ok(false),
                };
                let values = if vars.len() == 1 { vec![e.clone()] } else { components(e, params)?.unwrap_or_default() };
                if values.len() != vars.len() || matches!(point, Expr::Tuple(p) if p.len() != vars.len()) {
                    return Ok(false);
                }
                let inside = cond.rewrite_exprs(&|x| Some(x.substitute(&|n| vars.iter().position(|v| v == n).map(|k| values[k].clone()))));
                self.add(&inside, params, depth + 1)
            }
            _ => Ok(false),
        }
    }
}

/// ベクトルなら、その成分
fn components(e: &Expr, params: &Params) -> Result<Option<Vec<Expr>>, String> {
    Ok(crate::expand::matrix_value(e, params)?.filter(|(r, c, _)| r.min(c) == &1 && r * c > 1).map(|m| m.2))
}

/// 数の式（定義を開いたもの）。ベクトル・行列なら誤り
fn number(e: &Expr, params: &Params) -> Result<Expr, String> {
    crate::expand::number_value(e, params)?.ok_or_else(|| "上限・下限の条件と中身は、数になる式で書いてください（ベクトルなら大きさ ‖v‖ など）".to_string())
}

// ---------------------------------------------------------------------------
// 探す
// ---------------------------------------------------------------------------

/// 向き 1 つの、いちばん良い点
#[derive(Debug, Clone, Copy)]
struct Hit {
    /// 向きをそろえた値（上限なら f、下限なら −f）
    value: f64,
    t: f64,
    /// 端を含まない条件の境目
    edge: bool,
}

/// 向きごとに見る t の列
fn lengths() -> Vec<f64> {
    let count = (DECADES.1 - DECADES.0) as usize * PER_DECADE;
    (0..=count).map(|k| 10f64.powf(DECADES.0 as f64 + k as f64 / PER_DECADE as f64)).collect()
}

struct Search {
    n: usize,
    goal: Program,
    least: Vec<(Program, bool)>,
    zero: Option<Program>,
    apart: Vec<Program>,
    holes: bool,
    sign: f64,
}

impl Search {
    /// 読めない条件・等式が 2 本以上（半直線の上では見つからない）なら None
    fn new(point: &Expr, cond: &Formula, names: &[String], sizes: &[usize], params: &Params, up: bool) -> Result<Option<Search>, String> {
        let parts = parts_of(names, sizes);
        let put = |e: &Expr| put(e, names, &parts);
        let mut c = Conditions::default();
        if !c.add(&cond.rewrite_exprs(&|e| Some(put(e))), params, 0)? {
            return Ok(None);
        }
        let goal = number(&put(point), params)?;
        if c.zero.len() > 1 {
            return Ok(None);
        }
        let all: Vec<&str> = parts.iter().flatten().map(String::as_str).collect();
        let compile = |e: &Expr| Program::compile_with(e, &all, params);
        Ok(Some(Search {
            n: all.len(),
            goal: compile(&goal)?,
            least: c.least.iter().map(|(e, s)| Ok((compile(e)?, *s))).collect::<Result<_, String>>()?,
            zero: c.zero.first().map(&compile).transpose()?,
            apart: c.apart.iter().map(compile).collect::<Result<_, _>>()?,
            holes: c.holes,
            sign: if up { 1.0 } else { -1.0 },
        }))
    }

    /// 向き `u` の半直線の上の、t = `ts` の値
    fn along(&self, p: &Program, u: &[f64], ts: &[f64]) -> Vec<f64> {
        let columns: Vec<Vec<f64>> = u.iter().map(|c| ts.iter().map(|t| c * t).collect()).collect();
        let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
        p.eval_batch(&refs, &mut out);
        out.into_iter().map(crate::eval::as_real).collect()
    }

    /// `a`〜`b` の中の、符号の変わる所（両側の値の符号は違う）
    fn root(&self, p: &Program, u: &[f64], mut a: f64, mut b: f64, below: bool) -> f64 {
        for _ in 0..16 {
            let ts: Vec<f64> = (1..16).map(|k| a + (b - a) * k as f64 / 16.0).collect();
            let v = self.along(p, u, &ts);
            let k = v.iter().position(|x| (*x < 0.0) != below).unwrap_or(ts.len());
            let (lo, hi) = (if k == 0 { a } else { ts[k - 1] }, ts.get(k).copied().unwrap_or(b));
            if hi - lo >= b - a || hi <= lo {
                break;
            }
            (a, b) = (lo, hi);
        }
        // 境目のちょうどの点が小さな数なら、そこを（‖v‖ = 1 の t = 1）
        let mid = 0.5 * (a + b);
        let near = snap(mid);
        if (near - mid).abs() <= 4.0 * (b - a) + 1e-14 * mid { near } else { mid }
    }

    /// 半直線 `u` の上の、値が 0 になる t（`v` は t = `ts` の値）
    fn crossings(&self, p: &Program, v: &[f64], u: &[f64], ts: &[f64]) -> Vec<f64> {
        let mut out = Vec::new();
        for k in 0..ts.len() {
            if v[k] == 0.0 {
                out.push(ts[k]);
            } else if k > 0 && v[k] * v[k - 1] < 0.0 {
                out.push(self.root(p, u, ts[k - 1], ts[k], v[k - 1] < 0.0));
            }
        }
        out
    }

    /// 半直線 `u` が、条件の形の縁と交わる最も遠い t
    fn edge(&self, u: &[f64], ts: &[f64]) -> Option<f64> {
        let near = |p: &Program, t: f64| self.along(p, u, &[t])[0] >= -ON_EDGE * (1.0 + t);
        let ends: Vec<f64> = self.zero.iter().chain(self.least.iter().map(|l| &l.0)).flat_map(|p| self.crossings(p, &self.along(p, u, ts), u, ts)).collect();
        ends.into_iter().filter(|t| self.least.iter().all(|(p, _)| near(p, *t))).max_by(f64::total_cmp)
    }

    /// 半直線 `u` の上の、いちばん良い点
    fn ray(&self, u: &[f64], ts: &[f64]) -> Option<Hit> {
        let sides: Vec<Vec<f64>> = self.least.iter().map(|(p, _)| self.along(p, u, ts)).collect();
        let mut tries: Vec<(f64, bool)> = Vec::new();
        let crossings = |p: &Program, v: &[f64]| self.crossings(p, v, u, ts);
        if let Some(z) = &self.zero {
            tries.extend(crossings(z, &self.along(z, u, ts)).into_iter().map(|t| (t, false)));
        } else {
            for ((p, strict), v) in self.least.iter().zip(&sides) {
                tries.extend(crossings(p, v).into_iter().map(|t| (t, *strict)));
            }
            // 中の点: 条件に合う点の中でいちばん良い所を詰める
            let goal = self.along(&self.goal, u, ts);
            let best = (0..ts.len()).filter(|&k| goal[k].is_finite() && sides.iter().all(|v| v[k] > 0.0)).max_by(|&a, &b| (self.sign * goal[a]).total_cmp(&(self.sign * goal[b])));
            if let Some(k) = best {
                let (mut a, mut b, mut at) = (ts[k.saturating_sub(1)], ts[(k + 1).min(ts.len() - 1)], ts[k]);
                if k > 0 && k + 1 < ts.len() {
                    for _ in 0..14 {
                        let fine: Vec<f64> = (0..=16).map(|j| a + (b - a) * j as f64 / 16.0).collect();
                        let v = self.along(&self.goal, u, &fine);
                        let inside: Vec<Vec<f64>> = self.least.iter().map(|(p, _)| self.along(p, u, &fine)).collect();
                        let Some(j) = (0..fine.len()).filter(|&j| v[j].is_finite() && inside.iter().all(|s| s[j] > 0.0)).max_by(|&i, &j| (self.sign * v[i]).total_cmp(&(self.sign * v[j]))) else { break };
                        at = fine[j];
                        (a, b) = (fine[j.saturating_sub(1)], fine[(j + 1).min(16)]);
                    }
                }
                tries.push((at, false));
                tries.push((ts[k], false));
            }
        }
        if tries.is_empty() {
            return None;
        }
        let at: Vec<f64> = tries.iter().map(|t| t.0).collect();
        let goal = self.along(&self.goal, u, &at);
        let checks: Vec<(Vec<f64>, bool)> = self.least.iter().map(|(p, s)| (self.along(p, u, &at), *s)).collect();
        let apart: Vec<Vec<f64>> = self.apart.iter().map(|p| self.along(p, u, &at)).collect();
        let mut best: Option<Hit> = None;
        for (k, &(t, edge)) in tries.iter().enumerate() {
            let slack = ON_EDGE * (1.0 + t);
            if !goal[k].is_finite() || checks.iter().any(|(v, _)| !(v[k] >= -slack)) || apart.iter().any(|v| v[k].abs() <= 1e-12) {
                continue;
            }
            let edge = edge || checks.iter().any(|(v, strict)| *strict && v[k] <= slack);
            let hit = Hit { value: self.sign * goal[k], t, edge };
            if best.is_none_or(|b| hit.value > b.value || hit.value == b.value && b.edge && !hit.edge) {
                best = Some(hit);
            }
        }
        best
    }

    /// 向きの格子
    fn directions(&self) -> (Vec<Vec<f64>>, f64) {
        use std::f64::consts::PI;
        if self.n == 1 {
            return (vec![vec![1.0], vec![-1.0]], 0.1);
        }
        if self.n == 2 {
            let step = 2.0 * PI / TURN as f64;
            return ((0..TURN).map(|k| (step * k as f64).sin_cos()).map(|(s, c)| vec![c, s]).collect(), step);
        }
        // 球面に、ほぼ同じ間隔で（黄金角のらせん）。座標軸の向きは必ず入れる
        let golden = PI * (3.0 - 5f64.sqrt());
        let mut out: Vec<Vec<f64>> = (0..SPHERE)
            .map(|k| {
                let z = 1.0 - 2.0 * (k as f64 + 0.5) / SPHERE as f64;
                let (r, (s, c)) = ((1.0 - z * z).sqrt(), (golden * k as f64).sin_cos());
                vec![r * c, r * s, z]
            })
            .collect();
        for j in 0..3 {
            for s in [1.0, -1.0] {
                let mut u = vec![0.0; 3];
                u[j] = s;
                out.push(u);
            }
        }
        (out, (4.0 * PI / SPHERE as f64).sqrt())
    }

    /// 向きを詰める: まわりの向きのほうが良ければ移り、良くなければ幅を半分に
    fn climb(&self, u: Vec<f64>, hit: Hit, step: f64) -> (Vec<f64>, Hit) {
        if self.n == 1 {
            return (u, hit);
        }
        let near = |t: f64| (0..=12).map(|k| t * 4f64.powf(k as f64 / 6.0 - 1.0)).collect::<Vec<f64>>();
        let (mut u, mut hit, mut h) = (u, hit, step);
        let mut ts = near(hit.t);
        for _ in 0..200 {
            if h < 1e-12 {
                break;
            }
            // u に直交する向き
            let mut frame: Vec<Vec<f64>> = Vec::new();
            if self.n == 2 {
                frame.push(vec![-u[1], u[0]]);
            } else {
                let j = (0..3).min_by(|&a, &b| u[a].abs().total_cmp(&u[b].abs())).unwrap_or(0);
                let mut e = vec![0.0; 3];
                e[j] = 1.0;
                let cross = |a: &[f64], b: &[f64]| vec![a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                let unit = |v: Vec<f64>| {
                    let l = v.iter().map(|x| x * x).sum::<f64>().sqrt();
                    v.into_iter().map(|x| x / l).collect::<Vec<f64>>()
                };
                let a = unit(cross(&u, &e));
                frame.push(cross(&u, &a));
                frame.push(a);
            }
            let moves: Vec<Vec<f64>> = if self.n == 2 {
                vec![vec![1.0], vec![-1.0]]
            } else {
                (-1..=1).flat_map(|a| (-1..=1).map(move |b| vec![a as f64, b as f64])).filter(|m| m.iter().any(|x| *x != 0.0)).collect()
            };
            let next = moves
                .iter()
                .filter_map(|m| {
                    let v: Vec<f64> = (0..self.n).map(|j| u[j] + h * m.iter().zip(&frame).map(|(a, f)| a * f[j]).sum::<f64>()).collect();
                    let l = v.iter().map(|x| x * x).sum::<f64>().sqrt();
                    let v: Vec<f64> = v.into_iter().map(|x| x / l).collect();
                    self.ray(&v, &ts).map(|g| (v, g))
                })
                .max_by(|a, b| a.1.value.total_cmp(&b.1.value));
            match next {
                Some((v, g)) if g.value > hit.value => {
                    (u, hit) = (v, g);
                    ts = near(hit.t);
                }
                _ => h *= 0.5,
            }
        }
        (u, hit)
    }

    fn run(&self) -> Option<Best> {
        let ts = lengths();
        let (dirs, step) = self.directions();
        let hits: Vec<Option<Hit>> = dirs.iter().map(|u| self.ray(u, &ts)).collect();
        let mut order: Vec<usize> = (0..dirs.len()).filter(|&k| hits[k].is_some()).collect();
        order.sort_by(|&a, &b| hits[b].map_or(f64::NEG_INFINITY, |h| h.value).total_cmp(&hits[a].map_or(f64::NEG_INFINITY, |h| h.value)));
        // 離れた向きから、良い順に
        let mut starts: Vec<usize> = Vec::new();
        for k in order {
            let apart = |j: &usize| dirs[k].iter().zip(&dirs[*j]).map(|(a, b)| a * b).sum::<f64>() < (6.0 * step).cos();
            if starts.iter().all(apart) {
                starts.push(k);
                if starts.len() == STARTS {
                    break;
                }
            }
        }
        let mut found: Vec<(Vec<f64>, Hit)> = starts.into_iter().filter_map(|k| Some(self.climb(dirs[k].clone(), hits[k]?, step))).collect();
        found.sort_by(|a, b| b.1.value.total_cmp(&a.1.value));
        // 原点（向きを持たない点）。条件に合わなくても、近くに合う点があれば上限の候補
        let zero = vec![0.0; self.n];
        let at = |p: &Program| self.along(p, &zero, &[0.0])[0];
        let origin = Some(self.sign * at(&self.goal)).filter(|v| v.is_finite() && self.zero.is_none());
        let inside = !self.holes && self.least.iter().all(|(p, s)| { let v = at(p); v > 0.0 || v == 0.0 && !s }) && self.apart.iter().all(|p| at(p).abs() > 1e-12);
        let touching = inside || self.least.iter().all(|(p, _)| at(p) >= 0.0);
        let origin = origin.filter(|_| touching);
        let Some((u, top)) = found.first().cloned() else {
            return origin.filter(|_| inside).map(|v| Best { value: snap(self.sign * v), attained: Tri::In, open: false, at: zero, exact: false });
        };
        let scale = 1.0 + top.value.abs();
        if let Some(v) = origin.filter(|v| *v >= top.value - 1e-12 * scale) {
            return Some(Best { value: snap(self.sign * v), attained: if inside { Tri::In } else { Tri::Out }, open: false, at: zero, exact: false });
        }
        // t の列の端まで良くなり続ける: 決まらない（‖Av‖/‖v‖ のように、t によらない値なら決まっている）
        let far = top.t >= 0.5 * 10f64.powi(DECADES.1) || top.t <= 2.0 * 10f64.powi(DECADES.0);
        let steady = || {
            let v = self.along(&self.goal, &u, &[top.t / 10.0, top.t * 10.0, 1.0]);
            v.iter().any(|x| (self.sign * x - top.value).abs() <= 1e-9 * scale)
        };
        let open = far && !steady();
        let kept = found.iter().any(|(_, h)| !h.edge && h.value >= top.value - 1e-12 * scale);
        Some(Best { value: snap(self.sign * top.value), attained: if kept { Tri::In } else { Tri::Out }, open, at: u.iter().map(|c| c * top.t).collect(), exact: false })
    }
}
