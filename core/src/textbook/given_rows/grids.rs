//! 成分を決めた行列・ベクトルと、決めていない行列・ベクトルの混ざった文。
//!
//! 決めていない名前の成分を文字にして、上の行を成分の方程式にする。1 つの文字について 1 次の方程式から順に文字を消し、
//! 主張の両辺の差が 0 なら真、0 でない数なら偽。文字が残れば、残った文字に小さい整数を入れて反例を探す。
//! 長さの不等式 $|\vec a\cdot\vec b|\le5|\vec b|$ は、両辺を 2 乗した 2 次形式の符号で決める

use std::collections::BTreeMap;

use super::super::Sheet;
use super::{above, rows};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{parse_formula, BinOp, Expr, Formula, Rel};
use crate::textbook::chance::poly::{read as fraction, Poly};
use crate::textbook::given_equations::apart;
use crate::views::unnamed_sets::settles;

/// 反例を探す組の数
const TRIES: usize = 6_000;

/// 成分の表。`plain` は数（1×1 の行列でない）
#[derive(Clone, Debug)]
struct Grid {
    rows: usize,
    cols: usize,
    cells: Vec<Poly>,
    plain: bool,
}

fn zero() -> Poly {
    Poly::num(Rat::ZERO)
}

fn one() -> Poly {
    Poly::num(Rat::ONE)
}

fn constant(p: &Poly) -> Option<Rat> {
    p.letters().is_empty().then(|| p.eval(&|_| None)).flatten()
}

impl Grid {
    fn number(p: Poly) -> Grid {
        Grid { rows: 1, cols: 1, cells: vec![p], plain: true }
    }

    fn unit(n: usize) -> Grid {
        Grid { rows: n, cols: n, cells: (0..n * n).map(|k| if k % (n + 1) == 0 { one() } else { zero() }).collect(), plain: false }
    }

    fn at(&self, r: usize, c: usize) -> &Poly {
        &self.cells[r * self.cols + c]
    }

    fn map(&self, f: impl Fn(&Poly) -> Poly) -> Grid {
        Grid { cells: self.cells.iter().map(f).collect(), ..self.clone() }
    }

    fn add(&self, o: &Grid) -> Option<Grid> {
        ((self.rows, self.cols, self.plain) == (o.rows, o.cols, o.plain)).then(|| Grid { cells: self.cells.iter().zip(&o.cells).map(|(a, b)| a.add(b)).collect(), ..self.clone() })
    }

    fn mul(&self, o: &Grid) -> Option<Grid> {
        if self.plain || o.plain {
            // 行列の右に書いた文字 Av は、数でなくベクトルかもしれない
            if !self.plain && constant(&o.cells[0]).is_none() {
                return None;
            }
            let (p, g) = if self.plain { (&self.cells[0], o) } else { (&o.cells[0], self) };
            return Some(Grid { cells: g.cells.iter().map(|c| c.mul(p)).collect::<Option<_>>()?, ..g.clone() });
        }
        // 縦ベクトルどうしは内積
        if self.cols == 1 && o.cols == 1 && self.rows == o.rows && self.rows > 1 {
            return Some(Grid::number(self.cells.iter().zip(&o.cells).try_fold(zero(), |s, (a, b)| Some(s.add(&a.mul(b)?)))?));
        }
        (self.cols == o.rows).then_some(())?;
        let mut cells = Vec::new();
        for r in 0..self.rows {
            for c in 0..o.cols {
                cells.push((0..self.cols).try_fold(zero(), |s, k| Some(s.add(&self.at(r, k).mul(o.at(k, c))?)))?);
            }
        }
        Some(Grid { rows: self.rows, cols: o.cols, cells, plain: false })
    }

    fn turned(&self) -> Grid {
        Grid { rows: self.cols, cols: self.rows, cells: (0..self.cols).flat_map(|c| (0..self.rows).map(move |r| (r, c))).map(|(r, c)| self.at(r, c).clone()).collect(), plain: false }
    }

    fn det(&self) -> Option<Poly> {
        (self.rows == self.cols && !self.plain).then_some(())?;
        fn minor(g: &Grid, r: usize, left: &[usize]) -> Option<Poly> {
            if left.is_empty() {
                return Some(one());
            }
            let mut out = zero();
            for (k, c) in left.iter().enumerate() {
                let rest: Vec<usize> = left.iter().copied().filter(|x| x != c).collect();
                let t = g.at(r, *c).mul(&minor(g, r + 1, &rest)?)?;
                out = if k % 2 == 0 { out.add(&t) } else { out.sub(&t) };
            }
            Some(out)
        }
        minor(self, 0, &(0..self.cols).collect::<Vec<_>>())
    }

    /// 数の成分の逆行列
    fn inverse(&self) -> Option<Grid> {
        let n = self.rows;
        let d = constant(&self.det()?).filter(|d| *d != Rat::ZERO)?;
        let mut cells = Vec::new();
        for r in 0..n {
            for c in 0..n {
                // 余因子の転置
                let small = Grid { rows: n - 1, cols: n - 1, cells: (0..n).filter(|i| *i != c).flat_map(|i| (0..n).filter(|j| *j != r).map(move |j| (i, j))).map(|(i, j)| self.at(i, j).clone()).collect(), plain: false };
                let m = if n == 1 { one() } else { small.det()? };
                let sign = if (r + c) % 2 == 0 { Rat::ONE } else { -Rat::ONE };
                cells.push(m.scale(&(sign / d.clone())));
            }
        }
        Some(Grid { cells, ..self.clone() })
    }
}

/// 名前の付いた、数の成分の行 $A=\begin{pmatrix}\dots\end{pmatrix}$・$\vec a=(1,2)$
fn named(line: &str) -> Option<(String, Grid)> {
    let (head, body) = line.split_once('=')?;
    let n = head.trim();
    let vector = n.strip_prefix("{vec_").and_then(|r| r.strip_suffix('}')).is_some_and(|r| r.len() == 1);
    (vector || n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())).then_some(())?;
    (body.contains('⟦') || vector && body.trim_start().starts_with('(')).then_some(())?;
    let cell = |e: &Expr| -> Option<Poly> { fraction(e, &|_| None).and_then(|f| f.eval(&|_| None)).map(Poly::num) };
    let g = match crate::parser::parse(body).ok()? {
        Expr::Matrix { rows, cols, items } => Grid { rows, cols, cells: items.iter().map(cell).collect::<Option<_>>()?, plain: false },
        Expr::Tuple(v) if vector => Grid { rows: v.len(), cols: 1, cells: v.iter().map(cell).collect::<Option<_>>()?, plain: false },
        _ => return None,
    };
    (g.rows * g.cols > 1 && (g.rows == g.cols || g.cols == 1) && g.rows <= 4).then(|| (crate::views::unwritten(n), g))
}

pub(super) fn known(line: &str) -> bool {
    named(line.trim()).is_some()
}

struct Page<'a> {
    known: &'a [(String, Grid)],
    size: usize,
    /// 値の決まっている・ほかの決め方をした名前
    taken: &'a dyn Fn(&str) -> bool,
}

fn vector(n: &str) -> bool {
    n.len() == 5 && n.starts_with("vec_")
}

/// 数に使う文字（$u,v,w,x,y,z$ はベクトルかもしれない）
fn scalar(n: &str) -> bool {
    n.len() == 1 && "abcdkpqrst".contains(n) || ["alpha", "beta", "gamma", "lambda", "mu", "theta"].contains(&n)
}

impl Page<'_> {
    fn read(&self, e: &Expr) -> Option<Grid> {
        let n = self.size;
        Some(match e {
            Expr::Num(v) => Grid::number(Poly::num(crate::exact::num::rat_of_literal(*v)?)),
            // 書いた行列・点 (1,2)
            Expr::Matrix { rows, cols, items } => Grid { rows: *rows, cols: *cols, cells: items.iter().map(|e| self.read(e).filter(|g| g.plain).map(|g| g.cells[0].clone())).collect::<Option<_>>()?, plain: false },
            Expr::Tuple(v) => Grid { rows: v.len(), cols: 1, cells: v.iter().map(|e| self.read(e).filter(|g| g.plain).map(|g| g.cells[0].clone())).collect::<Option<_>>()?, plain: false },
            Expr::Var(x) => {
                if let Some(k) = self.known.iter().find(|k| k.0 == *x) {
                    return Some(k.1.clone());
                }
                if (self.taken)(x) {
                    return None;
                }
                let made = |r: usize, c: usize| Grid { rows: r, cols: c, cells: (0..r * c).map(|k| Poly::var(&format!("{x}#{}{}", k / c + 1, k % c + 1))).collect(), plain: false };
                match x.as_str() {
                    "I" | "E" => Grid::unit(n),
                    "O" => Grid::unit(n).map(|_| zero()),
                    _ if vector(x) => made(n, 1),
                    _ if scalar(x) => Grid::number(Poly::var(x)),
                    _ if x.len() == 1 && x.starts_with(|c: char| c.is_ascii_uppercase()) => made(n, n),
                    _ => return None,
                }
            }
            Expr::Neg(a) => self.read(a)?.map(|p| p.scale(&-Rat::ONE)),
            Expr::Bin(BinOp::Pow, a, k) => {
                if matches!(&**k, Expr::Var(t) if t == "T") {
                    return Some(self.read(a)?).filter(|g| !g.plain).map(|g| g.turned());
                }
                // |v|²
                let inner = match &**a {
                    Expr::Call(Func::Abs, v) => v.first(),
                    Expr::Op { op, args } if op == "norm" => args.first(),
                    _ => None,
                };
                let k = fraction(k, &|_| None)?.eval(&|_| None)?;
                let k: i64 = crate::exact::num::as_int(&k)?.try_into().ok()?;
                if let Some(v) = inner {
                    (k == 2).then_some(())?;
                    return Some(Grid::number(square(&self.read(v)?)?));
                }
                let g = self.read(a)?;
                (g.plain || g.rows == g.cols).then_some(())?;
                let g = if k < 0 { if g.plain { Grid::number(Poly::num(Rat::ONE / constant(&g.cells[0]).filter(|c| *c != Rat::ZERO)?)) } else { g.inverse()? } } else { g };
                (k.unsigned_abs() <= 6).then_some(())?;
                (0..k.unsigned_abs()).try_fold(if g.plain { Grid::number(one()) } else { Grid::unit(g.rows) }, |s, _| s.mul(&g))?
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                match op {
                    BinOp::Add => a.add(&b)?,
                    BinOp::Sub => a.add(&b.map(|p| p.scale(&-Rat::ONE)))?,
                    BinOp::Mul => a.mul(&b)?,
                    _ => {
                        let c = constant(&b.cells[0]).filter(|c| b.plain && *c != Rat::ZERO)?;
                        a.map(|p| p.scale(&(Rat::ONE / c.clone())))
                    }
                }
            }
            Expr::Op { op, args } if args.len() == 1 && op == "det" => Grid::number(self.read(&args[0])?.det()?),
            Expr::Op { op, args } if args.len() == 1 && op == "tr" => {
                let g = self.read(&args[0])?;
                (g.rows == g.cols && !g.plain).then(|| Grid::number((0..g.rows).fold(zero(), |s, k| s.add(g.at(k, k)))))?
            }
            _ => return None,
        })
    }

    /// 0 以上の量 $c\,|u|\,|v|$ の 2 乗
    fn size(&self, e: &Expr) -> Option<Poly> {
        match e {
            Expr::Call(Func::Abs, v) => square(&self.read(v.first()?)?),
            Expr::Op { op, args } if op == "norm" => square(&self.read(args.first()?)?),
            Expr::Bin(BinOp::Mul, a, b) => self.size(a)?.mul(&self.size(b)?),
            Expr::Num(v) if *v >= 0.0 => {
                let v = crate::exact::num::rat_of_literal(*v)?;
                Some(Poly::num(v.clone() * v))
            }
            Expr::Call(Func::Sqrt, v) => self.read(v.first()?).filter(|g| g.plain).filter(|g| constant(&g.cells[0]).is_some_and(|c| c >= Rat::ZERO)).map(|g| g.cells[0].clone()),
            _ => None,
        }
    }

    /// 等式 2 辺の、成分の差
    fn gaps(&self, a: &Expr, b: &Expr) -> Option<Vec<Poly>> {
        let naught = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
        let (l, r) = (self.read(a)?, self.read(b)?);
        // 右辺の 0 は、零行列・零ベクトルとも読む
        if naught(b) {
            return Some(l.cells);
        }
        if naught(a) {
            return Some(r.cells);
        }
        Some(l.add(&r.map(|p| p.scale(&-Rat::ONE)))?.cells)
    }
}

/// 長さの 2 乗
fn square(g: &Grid) -> Option<Poly> {
    (g.plain || g.cols == 1).then_some(())?;
    g.cells.iter().try_fold(zero(), |s, p| Some(s.add(&p.mul(p)?)))
}

/// 成分の方程式から、1 つの文字について 1 次のものを順に解く
struct Solved {
    /// 消した文字と、残った文字の式
    gone: Vec<(String, Poly)>,
    /// 消せなかった方程式
    rest: Vec<Poly>,
}

fn solve(mut eqs: Vec<Poly>) -> Option<Solved> {
    let mut gone: Vec<(String, Poly)> = Vec::new();
    loop {
        eqs.retain(|p| !p.is_zero());
        // ほかの項に出ない文字 v の c·v+…=0
        let found = eqs.iter().enumerate().find_map(|(k, p)| {
            p.0.iter().find_map(|(key, c)| {
                let (v, e) = key.iter().next().filter(|_| key.len() == 1)?;
                (*e == 1 && p.0.keys().filter(|o| o.contains_key(v)).count() == 1).then(|| (k, v.clone(), c.clone()))
            })
        });
        let Some((k, v, c)) = found else { return Some(Solved { gone, rest: eqs }) };
        let p = eqs.remove(k);
        let by = Poly::var(&v).sub(&p.scale(&(Rat::ONE / c)));
        let put = |p: &Poly| p.put(&|n| (n == v).then(|| by.clone()));
        eqs = eqs.iter().map(put).collect::<Option<_>>()?;
        for g in &mut gone {
            g.1 = put(&g.1)?;
        }
        gone.push((v, by));
    }
}

impl Solved {
    fn put(&self, p: &Poly) -> Option<Poly> {
        p.put(&|n| self.gone.iter().find(|g| g.0 == n).map(|g| g.1.clone()))
    }

    /// 方程式が両立しないか（複素数の範囲でも）
    fn empty(&self) -> bool {
        self.rest.iter().any(|p| constant(p).is_some()) || !self.rest.is_empty() && without(&self.rest) == Some(true)
    }
}

fn without(ps: &[Poly]) -> Option<bool> {
    let mut names: Vec<String> = ps.iter().flat_map(Poly::letters).collect();
    names.sort();
    names.dedup();
    if names.len() <= 8 { apart::<8>(ps, &names) } else if names.len() <= 12 { apart::<12>(ps, &names) } else { None }
}

/// 2 次形式がいつも 0 以上か。2 次の項だけでなければ None
fn never_negative(p: &Poly) -> Option<bool> {
    let names = p.letters();
    let mut m = vec![vec![Rat::ZERO; names.len()]; names.len()];
    for (key, c) in &p.0 {
        let at: Vec<usize> = key.iter().flat_map(|(n, e)| std::iter::repeat_n(names.iter().position(|m| m == n).unwrap_or(0), *e as usize)).collect();
        let [a, b] = at.as_slice() else { return None };
        let half = c.clone() / Rat::from(2);
        m[*a][*b] += half.clone();
        m[*b][*a] += half;
    }
    for k in 0..names.len() {
        if m[k][k] < Rat::ZERO || m[k][k] == Rat::ZERO && m[k][k..].iter().any(|v| *v != Rat::ZERO) {
            return Some(false);
        }
        if m[k][k] == Rat::ZERO {
            continue;
        }
        for i in k + 1..names.len() {
            let by = m[i][k].clone() / m[k][k].clone();
            for j in k..names.len() {
                let v = by.clone() * m[k][j].clone();
                m[i][j] -= v;
            }
        }
    }
    Some(true)
}

enum Claim {
    /// どれも 0
    Equal(Vec<Poly>),
    /// 0 以上
    AtLeast(Poly),
}

pub(super) fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let lines: Vec<&str> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != t).collect();
    let mut known: Vec<(String, Grid)> = lines.iter().filter_map(|l| named(l)).collect();
    if known.is_empty() {
        return None;
    }
    let vars = |l: &str| -> Option<Vec<String>> {
        let mut v = Vec::new();
        parse_formula(l, &[]).ok()?.collect_vars(&mut v);
        Some(v)
    };
    let own = vars(t)?;
    let solid = |n: &String| vector(n) || n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase());
    let mut letters: Vec<String> = own.iter().filter(|n| *n != "T").cloned().collect();
    // 上の行のうち、文字でつながるもの。数 a・k だけでつながる行は、ほかの文
    let up: Vec<&str> = above(t, sheet).iter().map(|l| l.trim()).filter(|l| *l != t && named(l).is_none()).collect();
    let mut used = vec![false; up.len()];
    while let Some(k) = (0..up.len()).find(|&k| !used[k] && vars(up[k]).is_some_and(|v| v.iter().any(|n| letters.contains(n) && !known.iter().any(|x| x.0 == *n)))) {
        used[k] = true;
        letters.extend(vars(up[k])?.into_iter().filter(|n| n != "T"));
    }
    letters.sort();
    letters.dedup();
    // $S(X)=XX^{\mathsf T}$ と決めた S(A+B)・q(A) は、積でなく関数の値
    if sheet.lines.iter().filter_map(|l| crate::parser::definition_head(l.trim())).any(|(n, _)| letters.contains(&n)) {
        return None;
    }
    known.retain(|k| letters.contains(&k.0));
    let open: Vec<&String> = letters.iter().filter(|n| solid(n) && !known.iter().any(|k| k.0 == **n) && !["I", "E", "O"].contains(&n.as_str())).collect();
    let size = known.first()?.1.rows;
    if open.is_empty() || open.len() > 3 || known.iter().any(|k| k.1.rows != size) || letters.iter().any(|n| sheet.params.contains_key(n)) {
        return None;
    }
    // 分解の行 $A=LU$・$PA=LU$・$A=QR$ は、因子の名前を決める行
    let split = |l: &str| -> bool {
        let Ok(Formula::Chain(c)) = parse_formula(l, &[]) else { return false };
        let uses = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v
        };
        let is_known = |n: &String| known.iter().any(|k| k.0 == *n);
        let single = |e: &Expr| matches!(e, Expr::Var(n) if is_known(n));
        let fresh = |e: &Expr| uses(e).iter().filter(|n| solid(n) && !is_known(n) && !["I", "E", "O", "T"].contains(&n.as_str())).count();
        named(l).is_none() && c.exprs.len() == 2 && (single(&c.exprs[0]) && fresh(&c.exprs[1]) > 0 || uses(&c.exprs[0]).iter().any(is_known) && !uses(&c.exprs[1]).iter().any(is_known) && fresh(&c.exprs[1]) > 1)
    };
    if lines.iter().copied().chain([t]).any(split) {
        return None;
    }
    // 成分の式 $C_{ij}=A_{ik}B_{kj}$ など、ほかの決め方をした名前
    if open.iter().any(|n| lines.iter().any(|l| {
        let n = crate::generic::body::written(n);
        settles(l, &n) && !l.strip_prefix(n.as_str()).is_some_and(|r| r.trim_start().starts_with('='))
    })) {
        return None;
    }
    // どの名前も式で決めた一覧 $L=D-A$ は、値の道で計算する
    let made = |n: &String| lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::unwritten(h.trim()) == **n && vars(r.trim()).is_some_and(|v| !v.contains(n) && v.iter().all(|m| m == "T" || known.iter().any(|k| k.0 == *m)))));
    if open.iter().all(|n| made(n)) {
        return None;
    }
    let names: Vec<&String> = known.iter().map(|k| &k.0).collect();
    if (1..names.len()).any(|k| names[..k].contains(&names[k])) {
        return None;
    }
    // 行が決める名前（B=A^{-1} の B）は、上の行に出てくるときだけ
    let written = |n: &str| crate::generic::body::written(n);
    let defines = |l: &str, n: &str| l.strip_prefix(written(n).as_str()).is_some_and(|r| r.trim_start().starts_with('='));
    let settled = |n: &str| lines.iter().any(|l| !defines(l, n) && !up.contains(l) && settles(l, &written(n)));
    let taken = |n: &str| settled(n);
    let page = Page { known: &known, size, taken: &taken };
    let (mut given, mut barred, mut unread, mut count) = (Vec::new(), Vec::new(), false, 0);
    for (l, _) in up.iter().zip(&used).filter(|(_, u)| **u) {
        count += 1;
        let read = match parse_formula(l, &[]).ok() {
            Some(Formula::Chain(c)) if c.rels.iter().all(|r| *r == Rel::Eq) => c.exprs.windows(2).map(|p| page.gaps(&p[0], &p[1])).collect::<Option<Vec<_>>>().map(|v| given.extend(v.into_iter().flatten())),
            Some(Formula::Ne(a, b)) => page.gaps(&a, &b).map(|v| barred.push(v)),
            _ => None,
        };
        unread |= read.is_none();
    }
    // つながっていても字句に分けられない行（「A は対称行列」）
    unread |= up.iter().any(|l| vars(l).is_none() && open.iter().any(|n| l.contains(&written(n))));
    let claim = match parse_formula(t, &[]).ok()? {
        Formula::Chain(c) if c.exprs.len() == 2 => match c.rels[0] {
            Rel::Eq => Claim::Equal(page.gaps(&c.exprs[0], &c.exprs[1])?),
            Rel::Le => Claim::AtLeast(page.size(&c.exprs[1])?.sub(&page.size(&c.exprs[0])?)),
            Rel::Ge => Claim::AtLeast(page.size(&c.exprs[0])?.sub(&page.size(&c.exprs[1])?)),
            _ => return None,
        },
        _ => return None,
    };
    // 条件の無い等式のうち、決めていない文字が両辺にある AB=BA は、「どの行列でも」の道が答える
    let two = |f: Formula| if let Formula::Chain(c) = f { Some(c.exprs) } else { None };
    if count == 0 && matches!(claim, Claim::Equal(_)) {
        let sides = two(parse_formula(t, &[]).ok()?)?;
        let uses = |e: &Expr, n: &String| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.contains(n)
        };
        // B=A^{-1} は、B を決める行
        let naming = open.iter().any(|n| matches!(&sides[0], Expr::Var(v) if v == *n) && !uses(&sides[1], n));
        if naming || open.iter().all(|n| sides.iter().all(|e| uses(e, n))) {
            return None;
        }
    }
    let solved = solve(given)?;
    let list = open.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let what = if open.iter().all(|n| vector(n)) { "ベクトル" } else { "行列" };
    let from = rows(count + known.len());
    let done = |kind: String| {
        let out = answer(Answer { kind, latex: String::new() });
        crate::derivatives::remember(known.iter().map(|k| k.0.clone()).collect());
        Some(out)
    };
    if solved.empty() {
        return if unread { None } else { done(format!("{from}を同時に満たす{what} {list} がありません")) };
    }
    let (claims, order) = match claim {
        Claim::Equal(v) => (v.iter().map(|p| solved.put(p)).collect::<Option<Vec<_>>>()?, false),
        Claim::AtLeast(p) => (vec![solved.put(&p)?], true),
    };
    // 残った方程式から出るか
    let follows = |p: &Poly| p.is_zero() || !solved.rest.is_empty() && p.mul(&Poly::var("#t")).is_some_and(|q| without(&solved.rest.iter().cloned().chain([q.sub(&one())]).collect::<Vec<_>>()) == Some(true));
    let truth = if order { claims[0].is_zero() || never_negative(&claims[0]) == Some(true) } else { claims.iter().all(follows) };
    // 「どの行列でも」の道が答える、条件の無い恒等式
    if truth && count == 0 && !order {
        return None;
    }
    if truth {
        return done(if order { format!("成り立つ（真）。どの{what} {list} でも（両辺を 2 乗した差が、成分の 2 次式としていつも 0 以上）") } else { format!("成り立つ（真）。{from}を満たす、どの{what} {list} でも（成分を文字にして、上の行の方程式を解いて比べました）") });
    }
    if unread {
        return None;
    }
    // 残った文字に小さい整数を入れて、`good` な例を探す
    let example = |solved: &Solved, more: &[Poly], good: &dyn Fn(&dyn Fn(&Poly) -> Option<Rat>) -> bool| -> Option<String> {
        let mut free: Vec<String> = more.iter().chain(&solved.rest).flat_map(Poly::letters).chain(solved.gone.iter().flat_map(|g| g.1.letters())).collect();
        for n in &open {
            let cells = if vector(n) { size } else { size * size };
            let cols = if vector(n) { 1 } else { size };
            free.extend((0..cells).map(|k| format!("{n}#{}{}", k / cols + 1, k % cols + 1)).filter(|c| !solved.gone.iter().any(|g| g.0 == *c)));
        }
        free.sort();
        free.dedup();
        const VALUES: [i64; 5] = [0, 1, -1, 2, 3];
        let total = VALUES.len().checked_pow(free.len() as u32).unwrap_or(usize::MAX);
        // 文字が多いときは、飛び飛びに
        let step = if total <= TRIES { 1 } else { (total / TRIES) | 1 };
        (0..total.min(TRIES)).find_map(|k| {
            let mut k = k.wrapping_mul(step) % total;
            let mut at: BTreeMap<&str, Rat> = BTreeMap::new();
            for n in &free {
                at.insert(n, Rat::from(VALUES[k % VALUES.len()]));
                k /= VALUES.len();
            }
            let value = |p: &Poly| p.eval(&|n| at.get(n).cloned());
            if solved.rest.iter().any(|p| value(p) != Some(Rat::ZERO)) {
                return None;
            }
            for b in &barred {
                let v: Vec<Rat> = b.iter().map(|p| value(&solved.put(p)?)).collect::<Option<_>>()?;
                if v.iter().all(|v| *v == Rat::ZERO) {
                    return None;
                }
            }
            good(&value).then_some(())?;
            let cell = |n: &str| solved.gone.iter().find(|g| g.0 == n).map_or_else(|| at.get(n).cloned(), |g| value(&g.1)).map_or(String::new(), |v| v.to_string().replace('-', "−"));
            let mut told: Vec<String> = open.iter().map(|n| {
                let grid: Vec<Vec<String>> = (1..=size).map(|r| (1..=if vector(n) { 1 } else { size }).map(|c| cell(&format!("{n}#{r}{c}"))).collect()).collect();
                let text = if vector(n) { format!("({})", grid.iter().map(|r| r[0].clone()).collect::<Vec<_>>().join(", ")) } else { format!("[{}]", grid.iter().map(|r| format!("[{}]", r.join(", "))).collect::<Vec<_>>().join(", ")) };
                format!("{} = {text}", crate::expand::screen_name(n))
            }).collect();
            told.extend(letters.iter().filter(|n| scalar(n)).map(|n| format!("{} = {}", crate::expand::screen_name(n), cell(n))));
            Some(told.join("、"))
        })
    };
    let found = example(&solved, &claims, &|value| if order { value(&claims[0]).is_some_and(|v| v < Rat::ZERO) } else { claims.iter().any(|p| value(p).is_some_and(|v| v != Rat::ZERO)) })?;
    let never = !order && (claims.iter().any(|p| constant(p).is_some_and(|c| c != Rat::ZERO)) || without(&solved.rest.iter().chain(&claims).cloned().collect::<Vec<_>>()) == Some(true));
    if never {
        return done(format!("成り立たない（偽）。{from}を満たす{what} {list} では、決して成り立ちません（例: {found}）"));
    }
    // 条件の無い AB=I は、B を決める条件でもある
    if count == 0 && !order {
        let yes = example(&solve(claims)?, &[], &|_| true)?;
        return done(format!("{from}だけからは決まりません（{yes} では成り立ち、{found} では成り立ちません）"));
    }
    done(format!("成り立たない（偽）。反例: {found}"))
}
