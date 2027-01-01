//! とびとびの成分を持つ、次元の高い直積の部分集合: $E=\{x\in\{0,1\}^n\mid\sum_ix_i\equiv0\pmod2\}$ と、
//! とびとびと連続の混ざった $S=\{(x,y)\in\{0,1\}^4\times[0,1]\mid\sum_ix_i+y=2\}$。
//!
//! すべての点を並べずに数える。条件が、成分ごとの値の和 $\sum_if(i,x_i)$・1 つの成分 $x_3$ だけを通して $x$ に頼るとき、成分を 1 つずつ足しながら
//! 「和の値 → そうなる点の個数」の表を作る（$\{0,1\}^n$ の $\sum x_i$ なら、表は $n+1$ 行）。条件は、表の行ごとに 1 回だけ調べる。
//!
//! - 和の値は分数のまま、共通の分母を掛けた整数で持つ（丸めで 2 つの値が混ざらない）
//! - 連続に動く成分が 1 つあれば、表の行ごとに、その成分の 1 変数の条件を解く（数直線の道 [`setmath::solved`]）。解き切れなければ、断る
//! - 連続に動く成分が 2 つ以上あれば、表の行ごとに、その成分の凸多面体を調べる（`product_sets/faces.rs`）
//! - 和の形でない条件（$x_ix_{i+1}=0$ など）は、点を 1 つずつ調べる。時間で区切って続きを足し、終わらなければ「調べ終わらない」と言う
//! - 受けるのは、成分が 4 つ以上のとびとびの集合と、ベクトルの成分 $(x,y)\in\{0,1\}^4\times[0,1]$ のある組。ほかは今までの道
//! - テストは `core/tests/product_sets.rs`

mod faces;

use std::collections::HashMap;

use dashu::base::BitTest;
use dashu::integer::{IBig, UBig};

use super::setmath::{self, Num, Seg};
use super::set_of_sets::{number_text, outside, SHOWN};
use super::{Row, Shaped};
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::scene::Scene;

/// 表の行の数の限り（超えたら、和では数えない）
const STATES: usize = 200_000;
/// 点を並べて見せるときに調べる点の数
const LISTED: u64 = 1 << 16;
/// 今までの道が点を並べて数える大きさ（これより大きい直積の個数だけ、ここで答える）
const SMALL: f64 = 4096.0;

/// 成分 1 つの動く範囲
#[derive(Debug, Clone)]
enum Axis {
    Finite(Vec<Num>),
    Line(SetE),
}

/// 読んだ集合
#[derive(Debug, Clone)]
struct Space {
    /// 点の文字と、その成分の番号（1 つの数の文字なら 1 つ）
    letters: Vec<(String, Vec<usize>)>,
    axes: Vec<Axis>,
    conds: Vec<Formula>,
}

fn axes(s: &SetE, out: &mut Vec<Axis>, depth: usize) -> Option<()> {
    if depth > 32 {
        return None;
    }
    match s {
        SetE::Product(v) => v.iter().try_for_each(|s| axes(s, out, depth + 1)),
        SetE::Named(n) => {
            let set = crate::expand::set_def(n)?;
            crate::expand::note_used(n);
            axes(&set, out, depth + 1)
        }
        SetE::Finite(items) => {
            let mut v: Vec<Num> = items.iter().map(|e| if matches!(e, Expr::Tuple(_)) { None } else { setmath::number(e) }).collect::<Option<_>>()?;
            v.sort_by(Num::cmp);
            v.dedup_by(|a, b| a.cmp(b).is_eq());
            out.push(Axis::Finite(v));
            Some(())
        }
        SetE::Interval { .. } | SetE::Numbers('ℝ') => {
            out.push(Axis::Line(s.clone()));
            Some(())
        }
        _ => None,
    }
}

/// 条件の中の、文字 `x` の成分 $x_k$ の番号のいちばん大きいもの（成分を使わなければ 1）
fn top_index(parts: &[Formula], x: &str) -> usize {
    let most = std::cell::Cell::new(1usize);
    for f in parts {
        f.rewrite_exprs(&|e| {
            let k = match e {
                Expr::Index { name, index } if name == x => setmath::number(index).map(|n| n.v),
                Expr::Var(v) => v.strip_prefix(x).and_then(|d| d.trim_start_matches('_').parse::<f64>().ok()),
                _ => None,
            };
            if let Some(k) = k.filter(|k| *k >= 1.0 && k.fract() == 0.0 && *k < 1e6) {
                most.set(most.get().max(k as usize));
            }
            None
        });
    }
    most.get()
}

/// 集合を読む。とびとびの成分の無いもの・ほかの形は None
fn read(set: &SetE) -> Option<Space> {
    let mut s = set.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        crate::expand::note_used(n);
        s = crate::expand::set_as_written(n)?;
    }
    let SetE::Builder { point, cond } = &s else { return None };
    let names: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let at = parts.iter().position(|f| matches!(f, Formula::In(p, _) if p == point))?;
    let Formula::In(_, carrier) = parts.remove(at) else { return None };
    let mut all = Vec::new();
    let mut letters = Vec::new();
    match (names.as_slice(), &carrier) {
        ([x], _) => {
            axes(&carrier, &mut all, 0)?;
            letters.push((x.clone(), (0..all.len()).collect()));
        }
        (names, SetE::Product(v)) if v.len() == names.len() => {
            for (x, s) in names.iter().zip(v) {
                let from = all.len();
                axes(s, &mut all, 0)?;
                letters.push((x.clone(), (from..all.len()).collect()));
            }
        }
        // 冪が因子に開かれた (x,y)∈{0,1}²×[0,1]×[0,1]: 使っている成分の番号から、y の成分の数を決める
        (names, SetE::Product(v)) if v.len() > names.len() => {
            let mut from = 0;
            for (j, x) in names.iter().enumerate() {
                let left = names.len() - j - 1;
                let used = top_index(&parts, x);
                let first = all.len();
                let mut taken = 0;
                while from < v.len() && (taken == 0 || all.len() - first < used) {
                    axes(&v[from], &mut all, 0)?;
                    from += 1;
                    taken += 1;
                }
                if v.len() - from < left {
                    return None;
                }
                letters.push((x.clone(), (first..all.len()).collect()));
            }
            if from != v.len() {
                return None;
            }
        }
        _ => return None,
    }
    all.iter().any(|a| matches!(a, Axis::Finite(_))).then_some(Space { letters, axes: all, conds: parts })
}

/// 条件が $x$ に頼る 1 つの和 $\sum_kf_k(x_k)$: 仮の名前と、成分ごとの、値の番号ごとの足す数
struct Sum {
    name: String,
    add: Vec<Vec<IBig>>,
    /// 共通の分母と、足し始めの数
    base: IBig,
    scale: IBig,
}

/// 表の 1 行: 和の値・個数・そうなる点の 1 つ（値の番号）
struct Line {
    sums: Vec<IBig>,
    count: UBig,
}

enum Counted {
    /// 和の表と、和の仮の名前で書いた条件
    Table(Vec<Sum>, Vec<Line>, Vec<Formula>),
    /// 和の形でない
    Other,
}

/// 番号で選ぶ場合分け $x_1\ (i=1),\ x_2\ (i=2),\dots$ の、番号が決まったもの（解析器が $x_i$ をこの形に開く）
fn chosen(e: &Expr) -> Option<Expr> {
    let Expr::Op { op, args } = e else { return None };
    if op != "cases" {
        return None;
    }
    for c in args {
        let Expr::Op { op, args } = c else { return None };
        let ("case", [v, Expr::Op { op: rel, args: sides }]) = (op.as_str(), args.as_slice()) else { return None };
        let ("rel:=", [a, b]) = (rel.as_str(), sides.as_slice()) else { return None };
        if setmath::number(a)?.cmp(&setmath::number(b)?).is_eq() {
            return Some(v.clone());
        }
    }
    None
}

/// [`chosen`] の形の場合分けの、番号 `var` ごとの値の表（どの場合の条件も「番号 = 整数」のとき）
fn by_number(e: &Expr, var: &str) -> Option<HashMap<i64, Expr>> {
    let Expr::Op { op, args } = e else { return None };
    if op != "cases" {
        return None;
    }
    let own = |e: &Expr| matches!(e, Expr::Var(v) if v == var) || var == "i" && matches!(e, Expr::Const(crate::parser::Constant::I));
    let mut out = HashMap::with_capacity(args.len());
    for c in args {
        let Expr::Op { op, args } = c else { return None };
        let ("case", [v, Expr::Op { op: rel, args: sides }]) = (op.as_str(), args.as_slice()) else { return None };
        let ("rel:=", [a, b]) = (rel.as_str(), sides.as_slice()) else { return None };
        let n = match (a, b) {
            (a, Expr::Num(n)) if own(a) => *n,
            (Expr::Num(n), b) if own(b) => *n,
            _ => return None,
        };
        if n.fract() != 0.0 || n.abs() > 1e9 || v.uses_var(var) {
            return None;
        }
        // 同じ番号は、先に書いた場合
        out.entry(n as i64).or_insert_with(|| v.clone());
    }
    Some(out)
}

impl Space {
    fn finite(&self) -> Vec<usize> {
        (0..self.axes.len()).filter(|k| matches!(self.axes[*k], Axis::Finite(_))).collect()
    }

    fn lines(&self) -> Vec<usize> {
        (0..self.axes.len()).filter(|k| matches!(self.axes[*k], Axis::Line(_))).collect()
    }

    fn values(&self, k: usize) -> &[Num] {
        if let Axis::Finite(v) = &self.axes[k] { v } else { &[] }
    }

    /// とびとびの成分の、組の総数
    fn total(&self) -> UBig {
        self.finite().iter().fold(UBig::ONE, |n, k| n * UBig::from(self.values(*k).len()))
    }

    /// ベクトルの成分を持つ組か（$(x,y)\in\{0,1\}^4\times[0,1]$）
    fn grouped(&self) -> bool {
        self.letters.len() > 1 && self.letters.iter().any(|l| l.1.len() > 1)
    }

    /// 1 つの文字 x の成分に、番号を付けた名前 x1, x2, … か（$x\in\{0,1\}^n$ は、解析器がこの組に開いて渡す）
    fn numbered(&self) -> bool {
        let Some(head) = self.letters.first().and_then(|l| l.0.strip_suffix('1')) else { return false };
        !head.is_empty() && self.letters.iter().enumerate().all(|(k, l)| l.0.strip_prefix(head) == Some(&(k + 1).to_string()))
    }

    /// 成分 1 つの式 $x_3$・$y$ の、成分の番号
    fn component(&self, e: &Expr) -> Option<usize> {
        match e {
            Expr::Index { name, index } => {
                let (_, at) = self.letters.iter().find(|l| l.0 == *name).filter(|l| l.1.len() > 1)?;
                let k = setmath::number(index)?.v;
                (k.fract() == 0.0 && k >= 1.0).then(|| at.get(k as usize - 1).copied()).flatten()
            }
            Expr::Var(v) => {
                if let Some((_, at)) = self.letters.iter().find(|l| l.0 == *v) {
                    return if let [k] = at.as_slice() { Some(*k) } else { None };
                }
                // x_3 は、1 つの名前 x3 で届く
                self.letters.iter().filter(|l| l.1.len() > 1).find_map(|(n, at)| {
                    let d = v.strip_prefix(n.as_str())?.trim_start_matches('_');
                    at.get(d.parse::<usize>().ok()?.checked_sub(1)?).copied()
                })
            }
            _ => None,
        }
    }

    /// 点の文字を使っているか
    fn mentions(&self, e: &Expr) -> bool {
        let seen = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            let hit = match e {
                Expr::Index { name, .. } => self.letters.iter().any(|l| l.0 == *name),
                Expr::Var(v) => self.letters.iter().any(|l| l.0 == *v) || self.component(e).is_some(),
                _ => false,
            };
            seen.set(seen.get() || hit);
            None
        });
        seen.get()
    }

    /// 式 `e` の中の成分 `k` に値を入れた数
    fn put(&self, e: &Expr, k: usize, v: &Num) -> Option<Num> {
        setmath::number(&e.rewrite(&|e| (self.component(e) == Some(k)).then(|| v.expr())))
    }

    /// 式の中の成分の番号（番号が決まらない成分・ベクトルのままの文字があれば None）
    fn components(&self, e: &Expr) -> Option<Vec<usize>> {
        let out = std::cell::RefCell::new(Vec::new());
        let bad = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            if let Some(k) = self.component(e) {
                if !out.borrow().contains(&k) {
                    out.borrow_mut().push(k);
                }
                return Some(Expr::Num(0.0));
            }
            let raw = match e {
                Expr::Index { name, .. } | Expr::Var(name) => self.letters.iter().any(|l| l.0 == *name),
                _ => false,
            };
            bad.set(bad.get() || raw);
            None
        });
        (!bad.get()).then(|| out.into_inner())
    }

    /// 和 `@sum(i,a,b) f(i,x_i)`・成分 1 つを、成分ごとの足す数に。とびとびの成分だけのときだけ
    fn sum(&self, e: &Expr, name: String) -> Option<Sum> {
        let terms: Vec<Expr> = match e {
            Expr::Binder { op, var, args, body } if op == "sum" => {
                let [a, b] = args.as_slice() else { return None };
                let (a, b) = (setmath::number(a)?.v, setmath::number(b)?.v);
                if a.fract() != 0.0 || b.fract() != 0.0 || b - a > 1e5 {
                    return None;
                }
                // 番号で選ぶ場合分けは、先に「番号 → 成分」の表にする（番号ごとに n 個の場合を書き直すと、n² 個の節を作る）
                let picks = std::cell::RefCell::new(Vec::<HashMap<i64, Expr>>::new());
                let body = body.rewrite(&|e| {
                    let table = by_number(e, var)?;
                    picks.borrow_mut().push(table);
                    Some(Expr::Var(format!("?pick{}", picks.borrow().len() - 1)))
                });
                let picks = picks.into_inner();
                let at = |j: i64| {
                    let n = Expr::Num(j as f64);
                    let put = body.substitute(&|v| (v == var).then(|| n.clone())).rewrite(&|e| match e {
                        Expr::Const(crate::parser::Constant::I) if var == "i" => Some(n.clone()),
                        // 表に無い番号は、場合分けの値が無い（成分として読めない名前のまま残し、和の形でないとする）
                        Expr::Var(v) => picks.get(v.strip_prefix("?pick")?.parse::<usize>().ok()?)?.get(&j).cloned(),
                        _ => None,
                    });
                    put.rewrite(&chosen)
                };
                (a as i64..=b as i64).map(at).collect()
            }
            e => vec![e.clone()],
        };
        let mut found: Vec<Vec<Num>> = self.axes.iter().map(|a| if let Axis::Finite(v) = a { vec![Num::whole(0); v.len()] } else { Vec::new() }).collect();
        let mut base = Num::whole(0);
        for t in &terms {
            match self.components(t)?.as_slice() {
                [] => base = base.add(&setmath::number(t)?),
                [k] => {
                    if !matches!(self.axes[*k], Axis::Finite(_)) {
                        return None;
                    }
                    for (j, v) in self.values(*k).iter().enumerate() {
                        found[*k][j] = found[*k][j].add(&self.put(t, *k, v)?);
                    }
                }
                _ => return None,
            }
        }
        // 共通の分母
        let mut scale = IBig::ONE;
        for n in found.iter().flatten().chain([&base]) {
            let d = IBig::from(n.q.as_ref()?.0.denominator().clone());
            if &scale % &d != IBig::ZERO {
                scale *= d;
            }
        }
        let whole = |n: &Num| n.q.as_ref().map(|q| q.0.numerator() * (&scale / IBig::from(q.0.denominator().clone())));
        let add = found.iter().map(|v| v.iter().map(whole).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()?;
        Some(Sum { name, add, base: whole(&base)?, scale })
    }

    /// 条件の中の和・成分を、仮の名前に替える
    fn split(&self) -> Option<(Vec<Sum>, Vec<Formula>)> {
        let sums = std::cell::RefCell::new(Vec::<(Expr, Sum)>::new());
        let take = |e: &Expr| -> Option<Expr> {
            let kind = matches!(e, Expr::Binder { op, .. } if op == "sum") || self.component(e).is_some_and(|k| matches!(self.axes[k], Axis::Finite(_)));
            if !kind || !self.mentions(e) {
                return None;
            }
            if let Some((_, s)) = sums.borrow().iter().find(|s| s.0 == *e) {
                return Some(Expr::Var(s.name.clone()));
            }
            let name = format!("?sum{}", sums.borrow().len());
            let s = self.sum(e, name.clone())?;
            sums.borrow_mut().push((e.clone(), s));
            Some(Expr::Var(name))
        };
        let conds: Vec<Formula> = self.conds.iter().map(|f| f.rewrite_exprs(&take)).collect();
        // まだ点の文字が残っていれば、和の形でない（連続の成分だけは残ってよい）
        let left = std::cell::Cell::new(false);
        for f in &conds {
            f.rewrite_exprs(&|e| {
                let vector = match e {
                    Expr::Index { name, .. } => self.letters.iter().any(|l| l.0 == *name),
                    Expr::Var(v) => self.letters.iter().any(|l| l.0 == *v && l.1.len() > 1),
                    _ => false,
                };
                left.set(left.get() || vector);
                None
            });
            let mut vars = Vec::new();
            f.collect_vars(&mut vars);
            left.set(left.get() || vars.iter().any(|v| self.component(&Expr::Var(v.clone())).is_some_and(|k| matches!(self.axes[k], Axis::Finite(_)))));
        }
        (!left.get()).then(|| (sums.into_inner().into_iter().map(|s| s.1).collect(), conds))
    }

    fn table(&self) -> Counted {
        let Some((sums, conds)) = self.split() else { return Counted::Other };
        let mut rows: HashMap<Vec<IBig>, UBig> = HashMap::from([(sums.iter().map(|s| s.base.clone()).collect(), UBig::ONE)]);
        for k in self.finite() {
            // 足す数が同じ値は、まとめて数える
            let mut steps: HashMap<Vec<&IBig>, usize> = HashMap::new();
            for j in 0..self.values(k).len() {
                *steps.entry(sums.iter().map(|s| &s.add[k][j]).collect()).or_default() += 1;
            }
            let mut next: HashMap<Vec<IBig>, UBig> = HashMap::with_capacity(rows.len());
            for (at, n) in &rows {
                for (step, times) in &steps {
                    let to: Vec<IBig> = at.iter().zip(step).map(|(a, b)| a + *b).collect();
                    *next.entry(to).or_default() += n * UBig::from(*times);
                }
            }
            if next.len() > STATES {
                return Counted::Other;
            }
            rows = next;
        }
        let mut rows: Vec<Line> = rows.into_iter().map(|(sums, count)| Line { sums, count }).collect();
        rows.sort_by(|a, b| a.sums.cmp(&b.sums));
        Counted::Table(sums, rows, conds)
    }

    /// 番号 `r` の点（とびとびの成分の、辞書式の順。連続の成分は None）
    fn point(&self, r: u64) -> Vec<Option<Num>> {
        let mut out: Vec<Option<Num>> = vec![None; self.axes.len()];
        let mut r = r;
        for k in self.finite().into_iter().rev() {
            let v = self.values(k);
            out[k] = v.get((r % v.len().max(1) as u64) as usize).cloned();
            r /= v.len().max(1) as u64;
        }
        out
    }

    /// 条件に点を入れたもの。和は、先に値にする
    fn at(&self, p: &[Option<Num>]) -> Formula {
        if let Some((sums, conds)) = self.split() {
            // とびとびの成分の、値の番号（範囲に無い値は、もう断ってある）
            let at = |k: usize| p[k].as_ref().and_then(|v| self.values(k).iter().position(|a| a.cmp(v).is_eq()));
            let index: Option<Vec<(usize, usize)>> = self.finite().into_iter().map(|k| at(k).map(|j| (k, j))).collect();
            if let Some(index) = index {
                let line = Line { sums: sums.iter().map(|s| index.iter().fold(s.base.clone(), |n, (k, j)| n + &s.add[*k][*j])).collect(), count: UBig::ONE };
                let f = put_sums(&conds, &sums, &line);
                return f.rewrite_exprs(&|e| self.component(e).and_then(|k| p[k].as_ref()).map(Num::expr));
            }
        }
        let conds = self.conds.iter().map(|f| {
            let f = f.rewrite_exprs(&|e| self.component(e).and_then(|k| p[k].as_ref()).map(Num::expr));
            // ベクトルのままの x・動く番号の x_(i)
            self.letters.iter().filter(|l| l.1.len() > 1).fold(f, |f, (n, at)| match at.iter().map(|k| p[*k].as_ref().map(Num::expr)).collect::<Option<Vec<_>>>() {
                Some(v) => super::point_letters::put_formula(&f, n, v),
                None => f,
            })
        });
        Formula::And(conds.collect())
    }
}

/// 個数の文（大きい 2 の冪は、冪でも書く）
fn count_text(n: &UBig) -> String {
    let s = n.to_string();
    let bits = n.bit_len();
    let power = bits > 13 && *n == UBig::ONE << (bits - 1);
    let up = || (bits - 1).to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect::<String>();
    match (power, s.len() <= 25) {
        (true, true) => format!("2{} = {s}", up()),
        (true, false) => format!("2{}", up()),
        (false, true) => s,
        (false, false) => format!("約 {}.{}×10^{}", &s[..1], &s[1..4], s.len() - 1),
    }
}

/// 答え
enum Found {
    /// とびとびの集合: 個数と、はじめの点（辞書式の順。並べられなければ空）
    Points { count: UBig, first: Vec<String>, more: bool },
    /// 1 つずつ調べている途中: 見つけた個数・調べた個数・全部の個数
    Partial { count: u64, seen: u64, total: UBig },
    /// 連続の成分のある集合: 解の形ごとの、とびとびの成分の選び方の数
    Mixed { name: String, pieces: Vec<(Vec<Seg>, UBig)>, empty: UBig },
    /// 連続の成分が 2 つ以上
    Sections(faces::Sections),
}

const TWICE: &str = "内部エラー: 連続に動く成分の読み";
const UNSOLVED: &str = "とびとびの成分の値ごとに、連続に動く成分の範囲を決め切れません（条件を、その成分の 1 変数の式として解けません）";
const UNSURE: &str = "条件に入るかどうかを決められない点があるので、個数は言えません";

fn tuple_text(p: &[Option<Num>]) -> String {
    format!("({})", p.iter().flatten().map(number_text).collect::<Vec<_>>().join(", "))
}

/// 場合分けの文に開いてよい式の大きさ
const LONG: usize = 300;

/// 行の条件が成り立つか（文字の残らない文）
fn holds(f: &Formula) -> Result<bool, String> {
    if *f == Formula::And(Vec::new()) {
        return Ok(true);
    }
    let sliders = crate::expand::sliders();
    // 数だけの文は、分数の計算で（成分の多い点の最小・最大を、場合分けの文に開くと大きくなりすぎる）
    if let Ok(t) = crate::value_logic::finite::Truth::new(&sliders).at(Vec::new(), f) {
        return Ok(t);
    }
    let size = std::cell::Cell::new(0usize);
    let _ = f.rewrite_exprs(&|_| {
        size.set(size.get() + 1);
        None
    });
    if size.get() > LONG {
        return Err(UNSURE.to_string());
    }
    crate::judge::holds(f, &sliders).or_else(|| crate::judge::truth(f, &sliders)).ok_or_else(|| UNSURE.to_string())
}

fn put_sums(conds: &[Formula], sums: &[Sum], line: &Line) -> Formula {
    let value = |v: &str| {
        let k = sums.iter().position(|s| s.name == v)?;
        let q = crate::groebner::Rat(dashu::rational::RBig::from_parts_signed(line.sums[k].clone(), sums[k].scale.clone()));
        Some(Num::new(Expr::Num(q.f()), q.f(), Some(q)).expr())
    };
    Formula::And(conds.iter().map(|f| crate::logic::substitute(f, &value)).collect())
}

#[derive(Debug, Clone, Default)]
struct Work {
    next: u64,
    count: u64,
    first: Vec<String>,
}

/// 集合を調べる。`whole` なら、時間で区切らずに終わる大きさだけ
fn answer(s: &Space, whole: bool) -> Result<Found, String> {
    let lines = s.lines();
    if lines.len() > 1 {
        return faces::answer(s).map(Found::Sections);
    }
    let total = s.total();
    let table = s.table();
    if let [y] = lines.as_slice() {
        let Axis::Line(range) = &s.axes[*y] else { return Err(TWICE.into()) };
        let name = s.letters.iter().find(|l| l.1 == [*y]).map(|l| l.0.clone()).ok_or(TWICE)?;
        let mut pieces: Vec<(String, Vec<Seg>, UBig)> = Vec::new();
        let mut empty = UBig::ZERO;
        let own = Formula::In(Expr::Var(name.clone()), range.clone());
        let mut solve = |cond: Formula, count: &UBig| -> Result<(), String> {
            let cond = Formula::And(vec![own.clone(), cond]);
            let found = setmath::solved(&cond, &name).ok().flatten().filter(|l| l.complete).ok_or(UNSOLVED)?;
            let segs: Vec<Seg> = found.spans.iter().map(Seg::of_span).collect();
            if segs.is_empty() {
                empty += count;
                return Ok(());
            }
            let text = super::set_of_sets::segments_text(&segs);
            match pieces.iter_mut().find(|p| p.0 == text) {
                Some(p) => p.2 += count,
                None => pieces.push((text, segs, count.clone())),
            }
            Ok(())
        };
        match &table {
            Counted::Table(sums, rows, conds) => {
                for r in rows {
                    solve(put_sums(conds, sums, r), &r.count)?;
                }
            }
            Counted::Other => {
                let n = u64::try_from(&total).ok().filter(|n| *n <= LISTED).ok_or_else(|| too_many(&total))?;
                for r in 0..n {
                    solve(s.at(&s.point(r)), &UBig::ONE)?;
                }
            }
        }
        pieces.sort_by(|a, b| {
            let low = |s: &[Seg]| s.first().and_then(|s| s.lo.as_ref()).map_or(f64::NEG_INFINITY, |e| e.0.v);
            low(&a.1).total_cmp(&low(&b.1))
        });
        return Ok(Found::Mixed { name, pieces: pieces.into_iter().map(|p| (p.1, p.2)).collect(), empty });
    }
    if let Counted::Table(sums, rows, conds) = &table {
        let mut good: Vec<&Line> = Vec::new();
        for r in rows {
            if holds(&put_sums(conds, sums, r))? {
                good.push(r);
            }
        }
        let count = good.iter().fold(UBig::ZERO, |n, r| n + &r.count);
        // はじめの点: 小さい順に調べて、和が表の成り立つ行にあるもの
        let mut first = Vec::new();
        let most = u64::try_from(&total).unwrap_or(u64::MAX).min(LISTED);
        let finite = s.finite();
        // 成分の多い点は、並べても読めない
        let enough = if s.axes.len() > 12 { 2 } else { SHOWN };
        for r in 0..if s.axes.len() > 24 { 0 } else { most } {
            if first.len() == enough || count == UBig::from(first.len()) {
                break;
            }
            let mut rest = r;
            let mut at: Vec<IBig> = sums.iter().map(|s| s.base.clone()).collect();
            for k in finite.iter().rev() {
                let n = s.values(*k).len() as u64;
                let j = (rest % n) as usize;
                rest /= n;
                at.iter_mut().zip(sums).for_each(|(a, s)| *a += &s.add[*k][j]);
            }
            if good.binary_search_by(|g| g.sums.cmp(&at)).is_ok() {
                first.push(tuple_text(&s.point(r)));
            }
        }
        let more = UBig::from(first.len()) < count;
        return Ok(Found::Points { count, first, more });
    }
    // 1 つずつ
    let n = u64::try_from(&total).map_err(|_| too_many(&total))?;
    let key = crate::timing::digest(&[&"product_sets", s, &crate::expand::sliders(), &crate::expand::current_defs()]);
    let (mut work, paused) = match crate::timing::resume::<Work>(&key) {
        crate::timing::Resumed::Done(w) | crate::timing::Resumed::Paused(w) => (w, true),
        crate::timing::Resumed::Continue(w) => (w.unwrap_or_default(), false),
    };
    if (whole || crate::mesh::fixed_timing()) && n > LISTED {
        return Err(too_many(&total));
    }
    let job = crate::timing::job();
    while !paused && work.next < n {
        if work.next % 64 == 63 && job.out_of_time() {
            break;
        }
        let p = s.point(work.next);
        if holds(&s.at(&p))? {
            work.count += 1;
            if work.first.len() < SHOWN {
                work.first.push(tuple_text(&p));
            }
        }
        work.next += 1;
    }
    let done = work.next == n;
    crate::timing::save(&key, work.clone(), done);
    if !done {
        let t = crate::timing::count_text;
        crate::timing::note_unfinished(&format!("{} 個の点のうち {} 個まで調べました", t(n as f64), t(work.next as f64)));
        return Ok(Found::Partial { count: work.count, seen: work.next, total });
    }
    let more = (work.first.len() as u64) < work.count;
    Ok(Found::Points { count: UBig::from(work.count), first: work.first, more })
}

fn too_many(total: &UBig) -> String {
    format!("調べる点が {} 個あり、1 つずつでは調べ終わりません（条件が、少ない種類の値しかとらない成分の和 Σ f(x_i) だけで決まれば、並べずに数えられます）", count_text(total))
}

/// 種類の文と、注
fn told(s: &Space, found: &Found) -> (String, Vec<String>) {
    let mut notes = Vec::new();
    let kind = match found {
        Found::Points { count, .. } if *count == UBig::ZERO => {
            notes.push(format!("{} 個の点をすべて調べて、条件をみたすものはありません", count_text(&s.total())));
            "空集合".to_string()
        }
        Found::Points { count, first, more } => {
            notes.push(format!("成分が {} 個の点の全部 {} 個のうち、条件をみたすもの", s.axes.len(), count_text(&s.total())));
            let list = if first.is_empty() { String::new() } else { format!(": {}{}", first.join(", "), if *more { ", …" } else { "" }) };
            format!("有限集合（{} 個{list}）", count_text(count))
        }
        Found::Partial { count, seen, total } => {
            let t = crate::timing::count_text;
            format!("有限集合（{} 個以上。調べ終わっていません: {} 個の点のうち {} 個まで）", t(*count as f64), count_text(total), t(*seen as f64))
        }
        Found::Sections(f) => {
            let (kind, more) = f.told(s);
            notes.extend(more);
            kind
        }
        Found::Mixed { pieces, .. } if pieces.is_empty() => {
            notes.push("とびとびの成分のどの選び方でも、条件をみたす値がありません".into());
            "空集合".into()
        }
        Found::Mixed { name, pieces, empty } => {
            let y = crate::expand::screen_name(name);
            let points = pieces.iter().all(|(v, _)| v.iter().all(|s| s.as_point().is_some()));
            if points {
                // 値ごとの個数
                let mut by: Vec<(Num, UBig)> = Vec::new();
                for (v, n) in pieces {
                    for p in v.iter().filter_map(Seg::as_point) {
                        match by.iter_mut().find(|b| b.0.cmp(p).is_eq()) {
                            Some(b) => b.1 += n,
                            None => by.push((p.clone(), n.clone())),
                        }
                    }
                }
                by.sort_by(|a, b| a.0.cmp(&b.0));
                let all = by.iter().fold(UBig::ZERO, |n, b| n + &b.1);
                let many = by.len() > SHOWN;
                let list = by.iter().take(SHOWN).map(|(v, n)| format!("{y} = {} で {} 個", number_text(v), count_text(n))).collect::<Vec<_>>().join("、");
                notes.push(format!("{y} がとる値は {}{} だけで、ほかの {y} では空です", by.iter().take(SHOWN).map(|b| number_text(&b.0)).collect::<Vec<_>>().join(", "), if many { ", …" } else { "" }));
                format!("有限集合（{} 個: {list}{}）", count_text(&all), if many { "、…" } else { "" })
            } else {
                let list = pieces.iter().take(SHOWN).map(|(v, n)| format!("{y} ∈ {} が {} 通り", super::set_of_sets::segments_text(v), count_text(n))).collect::<Vec<_>>().join("、");
                if *empty > UBig::ZERO {
                    notes.push(format!("とびとびの成分の選び方のうち {} 通りでは、空です", count_text(empty)));
                }
                format!("無限集合（とびとびの成分の選び方ごとに、{list}{}）", if pieces.len() > SHOWN { "、…" } else { "" })
            }
        }
    };
    (kind, notes)
}

/// 受ける集合か: 成分が 4 つ以上のとびとびの集合か、ベクトルの成分のある組
fn takes(s: &Space) -> bool {
    s.grouped() || s.lines().is_empty() && s.axes.len() > 3
}

/// 有限集合の直積そのもの $\{0,1\}^n$ の点の個数（成分ごとの個数の積。点も成分も並べない）。成分が 4 つ以上のとき
pub(crate) fn whole_product(set: &SetE) -> Option<Result<(f64, Expr), String>> {
    let mut s = set.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        let next = crate::expand::set_as_written(n)?;
        crate::expand::note_used(n);
        s = next;
    }
    if !matches!(s, SetE::Product(_)) {
        return None;
    }
    let mut all = Vec::new();
    axes(&s, &mut all, 0)?;
    let space = Space { letters: Vec::new(), axes: all, conds: Vec::new() };
    if space.axes.len() <= 3 || !space.lines().is_empty() {
        return None;
    }
    let total = space.total();
    let value = total.to_f64().value();
    if !value.is_finite() {
        return Some(Err(format!("点が {} 個あり、f64 の数で表せる大きさを超えます", count_text(&total))));
    }
    // 同じ個数の成分をまとめて、冪の積に
    let mut sizes: Vec<(usize, u32)> = Vec::new();
    for k in 0..space.axes.len() {
        let n = space.values(k).len();
        match sizes.iter_mut().find(|s| s.0 == n) {
            Some(s) => s.1 += 1,
            None => sizes.push((n, 1)),
        }
    }
    let power = |(n, k): (usize, u32)| Expr::Bin(BinOp::Pow, Box::new(Expr::Num(n as f64)), Box::new(Expr::Num(f64::from(k))));
    let expr = if value < 9_007_199_254_740_992.0 { Some(Expr::Num(value)) } else { sizes.into_iter().map(power).reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))) };
    Some(Ok((value, expr?)))
}

/// 命令の個数 $\#E$・$|E|$。今までの道が数え切れない大きさ・形のときだけ
pub(crate) fn count(set: &SetE) -> Option<Result<f64, String>> {
    let s = read(set).filter(takes)?;
    let total = s.total().to_f64().value();
    // 小さい直積も、和の表で数えられるなら、点を並べるより速い
    let small = !s.grouped() && total <= SMALL;
    if small && (!s.lines().is_empty() || matches!(s.table(), Counted::Other)) {
        return None;
    }
    let found = crate::timing::whole(|| answer(&s, true));
    if small && found.is_err() {
        return None;
    }
    Some(found.and_then(|f| match f {
        Found::Points { count, .. } => Ok(count.to_f64().value()),
        Found::Partial { total, .. } => Err(too_many(&total)),
        Found::Sections(f) if f.pieces.is_empty() => Ok(0.0),
        Found::Sections(f) => f.points().map(|n| n.to_f64().value()).or_else(|| f.endless().then_some(f64::INFINITY)).ok_or_else(|| UNSURE.to_string()),
        Found::Mixed { pieces, .. } => {
            if pieces.iter().any(|(v, _)| v.iter().any(|s| s.as_point().is_none())) {
                return Ok(f64::INFINITY);
            }
            Ok(pieces.iter().map(|(v, n)| v.len() as f64 * n.to_f64().value()).sum())
        }
    }))
}

/// 点の文 `((1,1,0,0),0)`・`(1,1,0,0,0)` の成分の数
fn flat(e: &Expr, out: &mut Vec<Num>) -> Option<()> {
    match e {
        Expr::Tuple(v) => v.iter().try_for_each(|e| flat(e, out)),
        e => {
            out.push(setmath::number(e)?);
            Some(())
        }
    }
}

fn parsed(text: &str) -> Option<Space> {
    let set = crate::parser::parse_set(super::set_of_sets::bare(text), &crate::expand::names()).ok()?;
    read(&set).filter(takes)
}

/// $E=\varnothing$・$E\ne\varnothing$ の真偽（ここで数える集合でなければ None）
pub(crate) fn emptiness(text: &str, params: &crate::eval::Params) -> Option<bool> {
    let at = outside(text, |c| "∈∉=≠⊆⊂⊇⊃⊊⊋<>≤≥∧∨¬⇒⇔,;∣".contains(c));
    let (set, equal) = match at.as_slice() {
        [(k, c @ ('=' | '≠'))] => {
            let (left, right) = (text[..*k].trim(), text[k + c.len_utf8()..].trim());
            (if right == "∅" { left } else if left == "∅" { right } else { return None }, *c == '=')
        }
        // 書き直した形 ¬(∃t∈E, t∈E)・∃t∈E, t∈E
        _ => {
            let t = text.trim();
            let (t, equal) = t.strip_prefix('¬').map_or((t, false), |t| (super::set_of_sets::bare(t), true));
            let rest = t.strip_prefix("@exists")?.trim_start();
            let end = super::set_of_sets::matching(rest)?;
            let inner = rest.get(1..end)?;
            let (v, set) = inner.split_once('∈')?;
            let (w, again) = rest[end + 1..].split_once('∈')?;
            (v.trim() == w.trim() && set.trim() == again.trim()).then_some(())?;
            (set.trim(), equal)
        }
    };
    let s = parsed(set)?;
    crate::views::note_sliders(set, params);
    let none = match crate::timing::whole(|| answer(&s, true)).ok()? {
        Found::Points { count, .. } => count == UBig::ZERO,
        Found::Mixed { pieces, .. } => pieces.is_empty(),
        Found::Sections(f) => f.pieces.is_empty(),
        Found::Partial { .. } => return None,
    };
    Some(none == equal)
}

/// 主張 $((1,1,0,0),0)\in S$・$S=\varnothing$
fn claimed(row: &Row, left: &str, sign: char, right: &str) -> Result<Shaped, String> {
    let known = |v: bool, why: String| {
        let mut s = Scene::new(if v { "成り立つ（真）" } else { "成り立たない（偽）" });
        if !why.is_empty() {
            s.note(why);
        }
        Ok(Shaped::Scene(s))
    };
    let (set, empty) = match (left.trim(), right.trim()) {
        ("∅", r) => (r, true),
        (l, "∅") => (l, true),
        (_, r) => (r, false),
    };
    if empty != matches!(sign, '=' | '≠') {
        return Ok(Shaped::No);
    }
    let Some(s) = parsed(set) else { return Ok(Shaped::No) };
    crate::views::note_sliders(set, row.params);
    if empty {
        let found = answer(&s, true)?;
        let none = match &found {
            Found::Points { count, .. } => *count == UBig::ZERO,
            Found::Mixed { pieces, .. } => pieces.is_empty(),
            Found::Sections(f) => f.pieces.is_empty(),
            Found::Partial { count, .. } if *count > 0 => false,
            Found::Partial { total, .. } => return Err(too_many(total)),
        };
        return known(none == (sign == '='), told(&s, &found).0);
    }
    let Ok(point) = crate::parser::parse_with(left, &crate::expand::names()) else { return Ok(Shaped::No) };
    let mut p = Vec::new();
    if flat(&point, &mut p).is_none() {
        return Ok(Shaped::No);
    }
    if p.len() != s.axes.len() {
        return Err(format!("点の成分の数（{}）が、集合の点の成分の数（{}）と違います", p.len(), s.axes.len()));
    }
    // 今までの道が読める形（文字 1 つか、数の文字だけの組）は、そのまま
    if !s.grouped() && s.axes.len() <= 64 {
        return Ok(Shaped::No);
    }
    let want = sign == '∈';
    for (k, v) in p.iter().enumerate() {
        let inside = match &s.axes[k] {
            Axis::Finite(all) => all.iter().any(|a| a.cmp(v).is_eq()),
            Axis::Line(r) => holds(&Formula::In(v.expr(), r.clone()))?,
        };
        if !inside {
            return known(!want, format!("{} 番目の成分 {} が、その範囲にありません", k + 1, number_text(v)));
        }
    }
    let at: Vec<Option<Num>> = p.into_iter().map(Some).collect();
    known(holds(&s.at(&at))? == want, String::new())
}

/// 行を見る
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains(['⦃', '∈', '∉', '∅']) && !super::set_of_sets::name_of(text).is_some_and(|n| crate::expand::is_set_name(&n)) {
        return Ok(Shaped::No);
    }
    if let [(k, c @ ('∈' | '∉' | '=' | '≠'))] = outside(text, |c| "∈∉=≠⊆⊂⊇⊃⊊⊋<>≤≥∧∨¬⇒⇔,;∣".contains(c)).as_slice() {
        let (left, right) = (&text[..*k], &text[k + c.len_utf8()..]);
        if *c != '=' || right.trim() == "∅" || left.trim() == "∅" {
            return claimed(row, left, *c, right);
        }
    }
    let definition = text.split_once('=').filter(|(h, _)| super::set_of_sets::name_of(h).is_some_and(|n| !row.params.contains_key(&n) && crate::expand::definable(&n)));
    let right = definition.map_or(text, |d| d.1).trim();
    let braced = super::set_of_sets::braced(super::set_of_sets::bare(right)).is_some();
    // 名前だけの行 S（ベクトルの成分のある組は、図の道が読めない）
    if !braced && (definition.is_some() || super::set_of_sets::name_of(right).is_none_or(|n| !crate::expand::is_set_name(&n))) {
        return Ok(Shaped::No);
    }
    let Some(s) = parsed(right).filter(|s| braced || s.grouped()) else { return Ok(Shaped::No) };
    // 表示の次元が足りていれば、点を描く今までの道
    if !s.grouped() && s.axes.len() <= row.space.dims {
        return Ok(Shaped::No);
    }
    // 数の文字を並べた組 (a, b, c, d) は、平面の点どうしの関係とも読める（今までどおり）
    if s.letters.len() > 1 && !s.grouped() && !s.numbered() {
        return Ok(Shaped::No);
    }
    crate::views::note_sliders(right, row.params);
    let found = answer(&s, false)?;
    let (kind, notes) = told(&s, &found);
    let mut scene = Scene::new(kind);
    notes.into_iter().for_each(|n| scene.note(n));
    if let Found::Sections(f) = &found {
        f.draw(&s, |p| row.place(p), &mut scene);
    }
    if !s.grouped() && s.axes.len() <= crate::numbered::MAX_DIMS {
        scene.note(format!("次元を {} にすると、点の射影を描けます", s.axes.len()));
    }
    if let Some((h, _)) = definition {
        crate::expand::mark_def_line(&crate::expand::set_def_name(h), Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}
