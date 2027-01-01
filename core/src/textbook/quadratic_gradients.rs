//! 決めていない行列・ベクトルの 2 次式の勾配: $\nabla_x\|Ax-b\|^2=2A^{\mathsf T}(Ax-b)$・$\nabla_x(x^{\mathsf T}Ax)=(A+A^{\mathsf T})x$・
//! $f(x)=\frac12x^{\mathsf T}Ax-b^{\mathsf T}x,\ A^{\mathsf T}=A$ の下の $\nabla f(x)=Ax-b$。
//!
//! 成分を文字とする行列（大きさは、式の形に合う 2 と 3 の組の全部）を入れて、両辺を多項式として比べる。$x$ について 2 次以下・1 つの行列について 2 次以下の式の
//! 成分は、番号を高々 3 つ動かす和なので、大きさ 3 までで同じ多項式なら、どの大きさでも同じ。違えば偽

use std::collections::BTreeMap;

use super::open_letters::inlined;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::Poly;
use crate::views::set_of_sets::{matching, outside};

/// 成分が多項式の行列
#[derive(Clone, PartialEq, Debug)]
struct Block {
    rows: usize,
    cols: usize,
    items: Vec<Poly>,
}

impl Block {
    fn number(p: Poly) -> Block {
        Block { rows: 1, cols: 1, items: vec![p] }
    }

    fn scalar(&self) -> bool {
        self.rows == 1 && self.cols == 1
    }

    fn turned(&self) -> Block {
        Block { rows: self.cols, cols: self.rows, items: (0..self.cols).flat_map(|j| (0..self.rows).map(move |i| (i, j))).map(|(i, j)| self.items[i * self.cols + j].clone()).collect() }
    }

    fn plus(&self, o: &Block, minus: bool) -> Option<Block> {
        ((self.rows, self.cols) == (o.rows, o.cols)).then(|| Block { rows: self.rows, cols: self.cols, items: self.items.iter().zip(&o.items).map(|(a, b)| if minus { a.sub(b) } else { a.add(b) }).collect() })
    }

    fn times(&self, o: &Block) -> Option<Block> {
        if self.scalar() || o.scalar() {
            let (k, m) = if self.scalar() { (self, o) } else { (o, self) };
            return Some(Block { rows: m.rows, cols: m.cols, items: m.items.iter().map(|p| p.mul(&k.items[0])).collect::<Option<_>>()? });
        }
        // 縦のベクトルどうしは内積
        if self.cols == 1 && o.cols == 1 && self.rows == o.rows {
            return self.turned().times(o);
        }
        (self.cols == o.rows).then_some(())?;
        let mut items = Vec::new();
        for i in 0..self.rows {
            for j in 0..o.cols {
                let mut s = Poly::num(Rat::ZERO);
                for k in 0..self.cols {
                    s = s.add(&self.items[i * self.cols + k].mul(&o.items[k * o.cols + j])?);
                }
                items.push(s);
            }
        }
        Some(Block { rows: self.rows, cols: o.cols, items })
    }
}

type Letters = BTreeMap<String, Block>;

fn turns(k: &Expr) -> bool {
    matches!(k, Expr::Var(t) if t == "T")
}

fn value(e: &Expr, at: &Letters) -> Option<Block> {
    Some(match e {
        Expr::Num(v) => Block::number(Poly::num(rat_of_literal(*v)?)),
        Expr::Var(n) => at.get(n)?.clone(),
        Expr::Neg(a) => Block::number(Poly::num(-Rat::ONE)).times(&value(a, at)?)?,
        Expr::Bin(BinOp::Pow, a, k) if turns(k) => value(a, at)?.turned(),
        Expr::Bin(BinOp::Pow, a, k) if **k == Expr::Num(2.0) => {
            if let Expr::Op { op, args } = &**a {
                if op == "norm" {
                    let m = value(args.first()?, at)?;
                    let sum = m.items.iter().try_fold(Poly::num(Rat::ZERO), |s, p| Some(s.add(&p.mul(p)?)))?;
                    return Some(Block::number(sum));
                }
            }
            let m = value(a, at)?;
            (m.rows == m.cols).then_some(())?;
            m.times(&m)?
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let Expr::Num(k) = **b else { return None };
            (k != 0.0).then_some(())?;
            value(a, at)?.times(&Block::number(Poly::num(Rat::ONE / rat_of_literal(k)?)))?
        }
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a, at)?, value(b, at)?);
            match op {
                BinOp::Add => a.plus(&b, false)?,
                BinOp::Sub => a.plus(&b, true)?,
                _ => a.times(&b)?,
            }
        }
        _ => return None,
    })
}

/// 多項式の、文字 `v` での微分
fn slope(p: &Poly, v: &str) -> Poly {
    let mut out = Poly::num(Rat::ZERO);
    for (k, c) in &p.0 {
        let Some(e) = k.get(v) else { continue };
        let mut k2 = k.clone();
        if *e == 1 {
            k2.remove(v);
        } else {
            k2.insert(v.into(), e - 1);
        }
        out = out.add(&Poly([(k2, c.clone() * Rat::from(i64::from(*e)))].into()));
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Matrix,
    Vector,
    Number,
}

fn kind(n: &str) -> Option<Kind> {
    if n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) {
        return Some(Kind::Matrix);
    }
    match n {
        "lambda" | "mu" | "alpha" | "beta" | "gamma" | "eta" | "k" | "t" => Some(Kind::Number),
        _ => (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "e" | "i") || n.starts_with("vec_") || matches!(n, "theta" | "beta")).then_some(Kind::Vector),
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.starts_with("@bdiff(") && !t.starts_with("@grad ") || t.contains(['⦃', '⟦', '[', ';', '⇒', '∧', '∨']) {
        return Ok(None);
    }
    Ok(told(t, sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let cuts = outside(t, |c| "=<>≤≥≠,⇔".contains(c));
    let [(at, '=')] = cuts.as_slice() else { return None };
    let (left, right) = (t[..*at].trim(), t[at + 1..].trim());
    let names: Vec<String> = sheet.functions().keys().cloned().collect();
    let parse = |x: &str| inlined(&crate::parser::parse_with(x, &names).ok()?, sheet, None);
    let (v, body) = if let Some(rest) = left.strip_prefix("@bdiff") {
        let end = matching(rest)?;
        (rest[1..end].trim().trim_matches(['{', '}']).to_string(), rest[end + 1..].trim())
    } else {
        // $\nabla f(x)$
        let call = left.strip_prefix("@grad")?.trim();
        let Expr::Apply { primes: 0, args, .. } = crate::parser::parse_with(call, &names).ok()? else { return None };
        let [Expr::Var(v)] = args.as_slice() else { return None };
        (v.clone(), call)
    };
    (kind(&v)? == Kind::Vector).then_some(())?;
    let (body, right) = (parse(body)?, parse(right)?);
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    right.collect_vars(&mut free);
    free.retain(|n| n != "T");
    let caps = free.iter().filter(|n| kind(n) == Some(Kind::Matrix)).count();
    let others = free.iter().filter(|n| kind(n) == Some(Kind::Vector)).count();
    // 行列か、ベクトルの積 $b^{\mathsf T}x$ のある式だけ
    let turned = { let hit = std::cell::Cell::new(false); let _ = body.rewrite(&|x| { hit.set(hit.get() || matches!(x, Expr::Bin(BinOp::Pow, _, k) if turns(k)) || matches!(x, Expr::Op { op, .. } if op == "norm")); None }); hit.get() };
    let settled = |n: &String| sheet.params.contains_key(n) || crate::derivatives::taken(sheet, n);
    if caps > 2 || others > 3 || caps == 0 && !turned || free.iter().any(|n| kind(n).is_none() || settled(n)) || !free.contains(&v) {
        return None;
    }
    // 対称の条件 $A^{\mathsf T}=A$
    let tight = |l: &str| l.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let even: Vec<&String> = free.iter().filter(|n| sheet.others.iter().any(|l| { let l = tight(l); l == format!("{n}^(T)={n}") || l == format!("{n}={n}^(T)") })).collect();
    let unread = sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t && crate::parser::definition_head(l).is_none()).any(|l| {
        let known = { let l = tight(l); even.iter().any(|n| l == format!("{n}^(T)={n}") || l == format!("{n}={n}^(T)")) };
        !known && !outside(l, |c| "=<>≤≥≠".contains(c)).is_empty() && crate::generic::Scan::new(l).is_some_and(|s| s.names().iter().any(|n| free.contains(n)))
    });
    let sizes = [2usize, 3];
    let moving: Vec<&String> = free.iter().filter(|n| kind(n) != Some(Kind::Number)).collect();
    let (mut tried, mut bad) = (0, None::<Vec<(usize, usize)>>);
    for code in 0..4usize.pow(moving.len() as u32) {
        let mut at = Letters::new();
        let mut shapes = Vec::new();
        let mut fine = true;
        for (k, n) in moving.iter().enumerate() {
            let c = code / 4usize.pow(k as u32) % 4;
            let (rows, cols) = if kind(n) == Some(Kind::Matrix) { (sizes[c % 2], sizes[c / 2]) } else { (sizes[c % 2], 1) };
            fine &= kind(n) == Some(Kind::Matrix) || c < 2;
            fine &= !(even.contains(n) || *n == "I") || rows == cols;
            let items = (0..rows * cols).map(|p| {
                let (i, j) = (p / cols, p % cols);
                let (i, j) = if even.contains(n) { (i.min(j), i.max(j)) } else { (i, j) };
                if *n == "I" { Poly::num(if i == j { Rat::ONE } else { Rat::ZERO }) } else { Poly::var(&format!("{n}{i}{j}")) }
            }).collect();
            at.insert((*n).clone(), Block { rows, cols, items });
            shapes.push((rows, cols));
        }
        if !fine {
            continue;
        }
        for n in free.iter().filter(|n| kind(n) == Some(Kind::Number)) {
            at.insert(n.clone(), Block::number(Poly::var(n)));
        }
        let Some(f) = value(&body, &at).filter(Block::scalar) else { continue };
        let size = at.get(&v)?.rows;
        let grad = Block { rows: size, cols: 1, items: (0..size).map(|i| slope(&f.items[0], &format!("{v}{i}0"))).collect() };
        let Some(r) = value(&right, &at) else { continue };
        if (r.rows, r.cols) != (size, 1) {
            continue;
        }
        // 次数の守り
        let high = f.items[0].0.keys().any(|k| k.iter().filter(|(n, _)| n.starts_with(v.as_str())).map(|(_, e)| *e).sum::<u32>() > 2);
        (!high).then_some(())?;
        tried += 1;
        if grad != r {
            bad = bad.or(Some(shapes));
        }
    }
    (tried > 0 && !(unread && bad.is_some())).then_some(())?;
    let list = moving.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    notes.push(format!("{list} は、大きさの合うどの行列・ベクトルでもと読みました{}", if even.is_empty() { String::new() } else { format!("（上の行から、{} は対称行列）", even.iter().map(|n| n.as_str()).collect::<Vec<_>>().join("・")) }));
    let kind = match bad {
        None => "成り立つ（真）（成分を文字とする行列を入れて、両辺を多項式として比べました）".to_string(),
        Some(s) => format!(
            "成り立たない（偽）。{} のとき、成分の多項式が違います{}",
            moving.iter().zip(&s).map(|(n, (r, c))| if *c == 1 { format!("{} が {r} 次のベクトル", crate::expand::screen_name(n)) } else { format!("{n} が {r}×{c} 行列") }).collect::<Vec<_>>().join("、"),
            if even.is_empty() && caps > 0 { "（対称行列などの条件があれば、その行を上に足してください）" } else { "" }
        ),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
