//! どの有界作用素でも成り立つかを聞く、随伴とノルムの公式 $(ST)^*=T^*S^*$・$\lVert T^*T\rVert=\lVert T\rVert^2$・$\lVert ST\rVert\le\lVert S\rVert\lVert T\rVert$・
//! $\langle Tx,y\rangle=\langle x,T^*y\rangle$。
//!
//! 大文字の作用素と随伴の語 $T^*ST$ の和にして（[`Words`]）、
//! - 作用素の等式は、語の和として同じか
//! - ノルムは $\lVert A^*A\rVert=\lVert A\rVert^2$・$\lVert A^*\rVert=\lVert A\rVert$ でそろえ、不等式は $\lVert AB\rVert\le\lVert A\rVert\lVert B\rVert$ と三角不等式で
//! - 「偽」は、2 次の実行列を実際に入れて、両辺がはっきり違ったときだけ
//!
//! 大文字を行で決めてあれば読まない。ノルムは作用素ノルム（行列では最大の特異値）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::inner_products::{relation, told};
use super::Sheet;
use crate::functions::Func;
use crate::parser::{parse, BinOp, Expr, Tok};

/// 作用素 1 つ: 名前と、随伴か。ベクトルは終わりだけ
type Word = Vec<(String, bool)>;
type Words = BTreeMap<Word, i64>;

#[derive(Clone, Debug)]
enum Side {
    /// 作用素・ベクトル
    Operator(Words),
    /// 数: 係数と、ノルム・内積の積の和
    Number(Vec<(i64, Vec<Factor>)>),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Factor {
    Norm(Words),
    Dot(Words, Words),
}

fn capital(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && !matches!(n, "C" | "D" | "E" | "L" | "N" | "O")
}

fn vector(n: &str) -> bool {
    matches!(n, "x" | "y" | "z" | "u" | "v" | "w")
}

fn star(w: &Words) -> Option<Words> {
    w.iter().map(|(k, c)| (!k.iter().any(|l| vector(&l.0))).then(|| (k.iter().rev().map(|(n, s)| (n.clone(), !s)).collect(), *c))).collect()
}

fn times(a: &Words, b: &Words) -> Option<Words> {
    let mut out = Words::new();
    for (p, c) in a {
        for (q, d) in b {
            if p.iter().any(|l| vector(&l.0)) {
                return None;
            }
            *out.entry(p.iter().chain(q).cloned().collect()).or_insert(0) += c * d;
        }
    }
    out.retain(|_, c| *c != 0);
    Some(out)
}

fn plus(a: Words, b: &Words, s: i64) -> Words {
    let mut out = a;
    for (k, c) in b {
        *out.entry(k.clone()).or_insert(0) += s * c;
    }
    out.retain(|_, c| *c != 0);
    out
}

/// 随伴の名前（`T^(∗)` を `{hat_sT}` のように書き直したもの）
const STAR: &str = "starred";

fn words(e: &Expr) -> Option<Words> {
    let one = |n: &str, s: bool| Words::from([(vec![(n.to_string(), s)], 1)]);
    Some(match e {
        Expr::Var(n) if n == "I" => Words::from([(Vec::new(), 1)]),
        Expr::Var(n) if capital(n) || vector(n) => one(n, false),
        Expr::Num(v) if *v == 0.0 => Words::new(),
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => Words::from([(Vec::new(), *v as i64)]),
        Expr::Neg(a) => plus(Words::new(), &words(a)?, -1),
        Expr::Bin(BinOp::Add, a, b) => plus(words(a)?, &words(b)?, 1),
        Expr::Bin(BinOp::Sub, a, b) => plus(words(a)?, &words(b)?, -1),
        Expr::Bin(BinOp::Mul, a, b) => times(&words(a)?, &words(b)?)?,
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Var(s) if s == STAR => star(&words(a)?)?,
            Expr::Num(k) if (1.0..=5.0).contains(k) && k.fract() == 0.0 => {
                let w = words(a)?;
                (1..*k as usize).try_fold(w.clone(), |s, _| times(&s, &w))?
            }
            _ => return None,
        },
        _ => return None,
    })
}

fn side(e: &Expr) -> Option<Side> {
    if let Some(w) = words(e) {
        // 数だけの辺は数
        if w.keys().all(Vec::is_empty) {
            let k = w.values().sum();
            return Some(Side::Number(if k == 0 { Vec::new() } else { vec![(k, Vec::new())] }));
        }
        return Some(Side::Operator(w));
    }
    let number = |e: &Expr| match side(e)? {
        Side::Number(v) => Some(v),
        Side::Operator(_) => None,
    };
    let product = |a: &[(i64, Vec<Factor>)], b: &[(i64, Vec<Factor>)]| a.iter().flat_map(|(c, p)| b.iter().map(move |(d, q)| (c * d, p.iter().chain(q).cloned().collect::<Vec<_>>()))).collect::<Vec<_>>();
    Some(Side::Number(match e {
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("norm", [v]) => vec![(1, vec![Factor::Norm(words(v)?)])],
            ("dot", [a, b]) => vec![(1, vec![Factor::Dot(words(a)?, words(b)?)])],
            _ => return None,
        },
        Expr::Neg(a) => number(a)?.into_iter().map(|(c, f)| (-c, f)).collect(),
        Expr::Bin(BinOp::Add, a, b) => [number(a)?, number(b)?].concat(),
        Expr::Bin(BinOp::Sub, a, b) => number(a)?.into_iter().chain(number(b)?.into_iter().map(|(c, f)| (-c, f))).collect(),
        Expr::Bin(BinOp::Mul, a, b) => product(&number(a)?, &number(b)?),
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) if (1.0..=5.0).contains(k) && k.fract() == 0.0 => {
                let v = number(a)?;
                (1..*k as usize).fold(v.clone(), |s, _| product(&s, &v))
            }
            _ => return None,
        },
        Expr::Call(Func::Abs, v) => {
            let v = number(v.first()?)?;
            // 内積 1 つの絶対値は、コーシー・シュワルツの左辺として扱わない
            return v.iter().all(|(c, f)| *c >= 0 && f.iter().all(|f| matches!(f, Factor::Norm(_)))).then_some(Side::Number(v));
        }
        _ => return None,
    }))
}

/// ノルムの決まった形: $\lVert A^*A\rVert=\lVert A\rVert^2$・$\lVert A^*\rVert=\lVert A\rVert$・$\lVert cA\rVert=|c|\lVert A\rVert$
fn normal(f: &Factor) -> (i64, Vec<Factor>) {
    match f {
        Factor::Norm(w) => {
            if let (1, Some((k, c))) = (w.len(), w.iter().next()) {
                let plain = !k.iter().any(|l| vector(&l.0));
                if k.is_empty() {
                    return (c.abs(), Vec::new());
                }
                if plain && k.len() % 2 == 0 {
                    let (a, b) = k.split_at(k.len() / 2);
                    let turned: Word = b.iter().rev().map(|(n, s)| (n.clone(), !s)).collect();
                    if turned == a {
                        let (m, inner) = normal(&Factor::Norm(Words::from([(b.to_vec(), 1)])));
                        return (c.abs() * m * m, inner.iter().chain(&inner).cloned().collect());
                    }
                }
                let own = Words::from([(k.clone(), 1)]);
                let least = if plain { star(&own).map_or(own.clone(), |s| s.min(own)) } else { own };
                return (c.abs(), vec![Factor::Norm(least)]);
            }
            let flipped = plus(Words::new(), w, -1);
            let all: Vec<Words> = [Some(w.clone()), Some(flipped.clone()), star(w), star(&flipped)].into_iter().flatten().collect();
            (1, vec![Factor::Norm(all.into_iter().min().unwrap_or_else(|| w.clone()))])
        }
        // ⟨Tx,y⟩=⟨x,T*y⟩: 作用素を全部、右へ
        Factor::Dot(a, b) => {
            let mut pairs: Words = Words::new();
            for (p, c) in a {
                for (q, d) in b {
                    let Some((x, rest)) = p.split_last() else { return (1, vec![f.clone()]) };
                    let moved: Word = [x.clone()].into_iter().chain(rest.iter().rev().map(|(n, s)| (n.clone(), !s))).chain(q.iter().cloned()).collect();
                    *pairs.entry(moved).or_insert(0) += c * d;
                }
            }
            pairs.retain(|_, c| *c != 0);
            (1, vec![Factor::Dot(pairs, Words::new())])
        }
    }
}

fn collected(v: &[(i64, Vec<Factor>)]) -> BTreeMap<Vec<Factor>, i64> {
    let mut out = BTreeMap::new();
    for (c, f) in v {
        let mut key = Vec::new();
        let mut k = *c;
        for f in f {
            let (m, n) = normal(f);
            k *= m;
            key.extend(n);
        }
        // 内積は 1 つの語ずつに
        if let [Factor::Dot(w, _)] = key.as_slice() {
            for (x, d) in w {
                *out.entry(vec![Factor::Dot(Words::from([(x.clone(), 1)]), Words::new())]).or_insert(0) += k * d;
            }
            continue;
        }
        key.sort();
        *out.entry(key).or_insert(0) += k;
    }
    out.retain(|_, c| *c != 0);
    out
}

type Square = [[f64; 2]; 2];

struct Made {
    operators: BTreeMap<String, Square>,
    vectors: BTreeMap<String, [f64; 2]>,
}

impl Made {
    fn letter(&self, l: &(String, bool)) -> Square {
        if let Some(v) = self.vectors.get(&l.0) {
            return [[v[0], 0.0], [v[1], 0.0]];
        }
        let m = self.operators[&l.0];
        if l.1 { [[m[0][0], m[1][0]], [m[0][1], m[1][1]]] } else { m }
    }

    fn of(&self, w: &Words) -> Square {
        let mut out = [[0.0; 2]; 2];
        for (k, c) in w {
            let mut m = [[1.0, 0.0], [0.0, 1.0]];
            for l in k {
                let b = self.letter(l);
                let a = m;
                for (i, row) in m.iter_mut().enumerate() {
                    for (j, x) in row.iter_mut().enumerate() {
                        *x = a[i][0] * b[0][j] + a[i][1] * b[1][j];
                    }
                }
            }
            for i in 0..2 {
                for j in 0..2 {
                    out[i][j] += *c as f64 * m[i][j];
                }
            }
        }
        out
    }

    /// 最大の特異値
    fn norm(m: Square) -> f64 {
        let s: f64 = m.iter().flatten().map(|x| x * x).sum();
        let d = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        ((s + (s * s - 4.0 * d * d).max(0.0).sqrt()) / 2.0).sqrt()
    }

    fn number(&self, v: &[(i64, Vec<Factor>)]) -> f64 {
        v.iter().map(|(c, f)| {
            f.iter().map(|f| match f {
                Factor::Norm(w) => Made::norm(self.of(w)),
                Factor::Dot(a, b) => {
                    let (a, b) = (self.of(a), self.of(b));
                    a[0][0] * b[0][0] + a[1][0] * b[1][0]
                }
            }).product::<f64>() * *c as f64
        }).sum()
    }
}

fn names(s: &Side, out: &mut Vec<String>) {
    let mut of = |w: &Words| w.keys().flatten().for_each(|l| if !out.contains(&l.0) { out.push(l.0.clone()) });
    match s {
        Side::Operator(w) => of(w),
        Side::Number(v) => v.iter().flat_map(|x| &x.1).for_each(|f| match f {
            Factor::Norm(w) => of(w),
            Factor::Dot(a, b) => {
                of(a);
                of(b);
            }
        }),
    }
}

/// 2 次の行列とベクトルの例
fn examples(names: &[String]) -> Vec<Made> {
    const SQUARES: [Square; 6] = [[[1.0, 1.0], [0.0, 1.0]], [[0.0, 1.0], [0.0, 0.0]], [[1.0, 0.0], [0.0, 2.0]], [[1.0, 0.0], [0.0, 0.0]], [[0.0, 0.0], [0.0, 1.0]], [[1.0, 2.0], [-1.0, 1.0]]];
    const ARROWS: [[f64; 2]; 4] = [[1.0, 1.0], [1.0, 0.0], [0.0, 1.0], [2.0, -1.0]];
    let sizes: Vec<usize> = names.iter().map(|n| if vector(n) { ARROWS.len() } else { SQUARES.len() }).collect();
    (0..sizes.iter().product::<usize>().min(20_000)).map(|k| {
        let mut rest = k;
        let (mut operators, mut vectors) = (BTreeMap::new(), BTreeMap::new());
        for (n, s) in names.iter().zip(&sizes) {
            let d = rest % s;
            rest /= s;
            if vector(n) { vectors.insert(n.clone(), ARROWS[d]); } else { operators.insert(n.clone(), SQUARES[d]); }
        }
        Made { operators, vectors }
    }).collect()
}

/// ノルムの積 $\lVert w\rVert\le\prod\lVert w_i\rVert$ が、語を切って並べたものか
fn cut(small: &[Factor], big: &[Factor]) -> bool {
    let word = |f: &Factor| match f {
        Factor::Norm(w) if w.len() == 1 => w.iter().next().filter(|p| *p.1 == 1).map(|p| p.0.clone()),
        _ => None,
    };
    let Some(pieces) = big.iter().map(word).collect::<Option<Vec<Word>>>() else { return false };
    let Some(mut left) = small.iter().map(word).collect::<Option<Vec<Word>>>() else { return false };
    // 語の頭から、使っていない右辺の語（か、その随伴）を取る
    fn go(now: &mut Vec<Word>, pieces: &[Word], used: &mut Vec<bool>) -> bool {
        while now.last().is_some_and(Vec::is_empty) {
            now.pop();
        }
        let Some(w) = now.last().cloned() else { return used.iter().all(|u| *u) };
        for (k, p) in pieces.iter().enumerate() {
            if used[k] || p.len() > w.len() {
                continue;
            }
            let turned: Word = p.iter().rev().map(|(n, s)| (n.clone(), !s)).collect();
            if w[..p.len()] == p[..] || w[..p.len()] == turned[..] && !p.iter().any(|l| vector(&l.0)) {
                used[k] = true;
                let saved = now.clone();
                *now.last_mut().expect("語") = w[p.len()..].to_vec();
                if go(now, pieces, used) {
                    return true;
                }
                *now = saved;
                used[k] = false;
            }
        }
        false
    }
    go(&mut left, &pieces, &mut vec![false; pieces.len()])
}

/// $\lVert\sum c_kw_k\rVert\le\sum\lvert c_k\rvert\lVert w_k\rVert$ の、右辺に合う切り方があるか
fn bounded(small: &BTreeMap<Vec<Factor>, i64>, big: &BTreeMap<Vec<Factor>, i64>) -> bool {
    let (Some((l, 1)), 1) = (small.iter().next(), small.len()) else { return false };
    if let (1, Some((r, k))) = (big.len(), big.iter().next()) {
        if *k >= 1 && cut(l, r) {
            return true;
        }
    }
    let [Factor::Norm(w)] = l.as_slice() else { return false };
    let mut rest: Vec<(Vec<Factor>, i64)> = big.iter().map(|(k, c)| (k.clone(), *c)).collect();
    w.iter().all(|(k, c)| {
        let one = normal(&Factor::Norm(Words::from([(k.clone(), 1)])));
        let Some(r) = rest.iter_mut().find(|r| r.1 >= c.abs() * one.0 && (r.0 == one.1 || cut(&one.1, &r.0))) else { return false };
        r.1 -= c.abs() * one.0;
        true
    }) && rest.iter().all(|r| r.1 >= 0)
}

/// ノルムの定義 $\sup_{\lVert x\rVert=1}\lVert Ax\rVert$・$\sup_{x\ne0}\frac{\lVert Ax\rVert}{\lVert x\rVert}$ を $\lVert A\rVert$ に
fn supremum(t: &str) -> Option<String> {
    let at = ["@sup(", "@max("].iter().find_map(|h| t.find(h).map(|k| (k, h.len() - 1)))?;
    let rest = &t[at.0 + at.1..];
    let end = crate::views::set_of_sets::matching(rest)?;
    let (v, cond) = rest[1..end].split_once(';')?;
    let (v, cond) = (v.trim(), cond.chars().filter(|c| !c.is_whitespace()).collect::<String>());
    vector(v).then_some(())?;
    let unit = [format!("@norm({v})=1"), format!("@norm({v})<=1")].contains(&cond);
    let body = rest[end + 1..].trim_start();
    let gap = rest.len() - body.len();
    let norm = |t: &str| -> Option<(String, usize)> {
        let r = t.strip_prefix("@norm")?;
        let e = crate::views::set_of_sets::matching(r)?;
        Some((r[1..e].trim().strip_suffix(v)?.to_string(), "@norm".len() + e + 1))
    };
    let (a, len) = if unit {
        norm(body)?
    } else {
        let e = (cond == format!("{v}≠0")).then(|| crate::views::set_of_sets::matching(body)).flatten()?;
        let inner = crate::views::set_of_sets::bare(&body[..=e]);
        let (top, low) = inner.split_once('/')?;
        let low = crate::views::set_of_sets::bare(low).trim().to_string();
        (low == format!("@norm({v})")).then_some(())?;
        (norm(crate::views::set_of_sets::bare(top).trim())?.0, e + 1)
    };
    Some(format!("{}@norm({a}){}", &t[..at.0], &rest[gap + len..]))
}

/// 負の項を反対の辺へ移した三角不等式 $\lVert S\rVert-\lVert T\rVert\le\lVert S-T\rVert$ か
fn triangular(small: &BTreeMap<Vec<Factor>, i64>, big: &BTreeMap<Vec<Factor>, i64>) -> bool {
    use super::chance::poly::Poly;
    use crate::exact::num::Rat;
    let mut all: Vec<(i64, &Words)> = Vec::new();
    for (side, sign) in [(big, 1), (small, -1)] {
        for (k, c) in side {
            let [Factor::Norm(w)] = k.as_slice() else { return false };
            all.push((sign * c, w));
        }
    }
    let named = |c: i64, w: &Words| -> super::inner_products::Value2 { (Rat::from(c), w.iter().map(|(k, d)| (format!("{k:?}"), Poly::num(Rat::from(*d)))).collect_tree()) };
    let (up, down): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| p.0 > 0);
    let [(c, w)] = down.as_slice() else { return false };
    super::inner_products::triangle(&named(-c, w), &up.iter().map(|(c, w)| named(*c, w)).collect::<Vec<_>>())
}

pub(super) fn read(t: &str, sheet: &Sheet) -> Option<String> {
    let opened = supremum(t);
    let t = opened.as_deref().unwrap_or(t);
    let starred = t.contains("^(∗)") || t.contains("^(*)");
    if !starred && !t.contains("@norm(") && !t.contains("@dot(") || t.contains(['⇒', '⇔', ',']) && !t.contains("@dot(") {
        return None;
    }
    let (l, sign, r) = relation(t)?;
    // 大文字のうち、決めてあるものがあれば、その値で
    let s = crate::generic::Scan::new(t)?;
    let big: Vec<String> = (0..s.len_tokens()).filter_map(|k| if let Some(Tok::Var(n)) = s.tok(k) { Some(n.clone()) } else { None }).filter(|n| capital(n)).collect();
    if big.is_empty() || big.iter().any(|n| crate::derivatives::taken(sheet, n)) || sheet.lines.iter().any(|l| l.trim() != t && big.iter().any(|n| l.trim_start().starts_with(&format!("{n}(")) || l.contains(&format!("({n}f)")) || l.contains(&format!("{n}:")) || l.contains(&format!("{n} ∈")) || l.contains(&format!("{n}∈")))) {
        return None;
    }
    let one = |t: &str| side(&parse(&t.replace("^(∗)", &format!("^({{{STAR}}})")).replace("^(*)", &format!("^({{{STAR}}})"))).ok()?);
    let (a, b) = (one(&l)?, one(&r)?);
    let (a, b) = match (a, b) {
        // P=0 の右辺
        (Side::Operator(a), Side::Number(v)) if v.is_empty() => (Side::Operator(a), Side::Operator(Words::new())),
        p => p,
    };
    let mut list = Vec::new();
    names(&a, &mut list);
    names(&b, &mut list);
    if list.len() > 4 {
        return None;
    }
    let whose = {
        let (v, o): (Vec<&String>, Vec<&String>) = list.iter().partition(|n| vector(n));
        let join = |v: Vec<&String>| v.into_iter().map(String::as_str).collect::<Vec<_>>().join("・");
        if v.is_empty() { format!("どの有界作用素 {} でも（行列も）", join(o)) } else { format!("どの有界作用素 {} と、どのベクトル {} でも（行列も）", join(o), join(v)) }
    };
    let shown = |m: &Made| {
        let num = crate::critical::num_text;
        m.operators.iter().map(|(n, m)| format!("{n} = ({} {}; {} {})", num(m[0][0]), num(m[0][1]), num(m[1][0]), num(m[1][1]))).chain(m.vectors.iter().map(|(n, v)| format!("{n} = ({}, {})", num(v[0]), num(v[1])))).collect::<Vec<_>>().join("、")
    };
    let made = examples(&list);
    match (&a, &b) {
        (Side::Operator(a), Side::Operator(b)) if sign == '=' => {
            // 随伴の無い積の等式は、行列の段が読む。1 つの文字だけを決める行も
            if !starred {
                return None;
            }
            if a == b {
                return told(format!("成り立つ（真）。{whose}"));
            }
            // 片側に作用素の無い等式・T*=T は、作用素への条件
            let hit = made.iter().find(|m| Made::norm(m.of(&plus(a.clone(), b, -1))) > 1e-9)?;
            let plain = |w: &Words| w.len() == 1 && w.keys().all(|k| k.len() <= 1);
            if plain(a) && plain(b) || a.keys().all(Vec::is_empty) || b.keys().all(Vec::is_empty) {
                return None;
            }
            told(format!("一般には成り立たない（偽）。反例: {}", shown(hit)))
        }
        (Side::Number(a), Side::Number(b)) => {
            let (p, q) = (collected(a), collected(b));
            if p == q && sign != '<' || sign == '≤' && (bounded(&p, &q) || triangular(&p, &q)) {
                return told(format!("成り立つ（真）。{whose}（作用素ノルム）"));
            }
            for m in &made {
                let (x, y) = (m.number(a), m.number(b));
                let slack = 1e-9 * (1.0 + x.abs().max(y.abs()));
                let bad = match sign { '=' => (x - y).abs() > slack, '<' => x >= y - slack, _ => x > y + slack };
                if bad {
                    // 片側に作用素の無い ‖T‖=1 は、条件
                    if sign == '=' && (p.keys().all(Vec::is_empty) || q.keys().all(Vec::is_empty)) {
                        return None;
                    }
                    let num = crate::critical::num_text;
                    let (x, y) = if t.contains(">=") || t.contains('≥') { (y, x) } else { (x, y) };
                    return told(format!("一般には成り立たない（偽）。反例: {} のとき、左辺 {}・右辺 {}（行列の作用素ノルム）", shown(m), num(x), num(y)));
                }
            }
            told("真か偽か、この方法では決められません（2 次の行列で試した限り、反例は見つかりません）".into())
        }
        _ => None,
    }
}
