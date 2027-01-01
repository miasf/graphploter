//! 「$R$ は環」の行の下の、決めていない環の元の文: $(a+b)^2=a^2+ab+ba+b^2$・$(-a)(-b)=ab$、可換環の $(a+b)^2=a^2+2ab+b^2$、
//! 整域の $ab=0\Rightarrow a=0\lor b=0$。
//!
//! 元の式は、文字の語（順のある積）に整数の係数を付けた和にする。両辺が同じ和なら、どの環でも等しい。可換環・整域・体なら、語の中の順を並べ替える
//! （$ab=ba$ の行があれば、その 2 文字だけ）。整域・体では、積が 0 なら因数のどれかが 0。
//!
//! 違うときは、その種類の環（2 次の整数の行列の環、$\mathbb Z/n\mathbb Z$、$\mathbb Z/p\mathbb Z$）の元を順に入れて、反例を探す。見つからなければ、決められないと答える。
//! 環の名前を決めた行があるとき・「環」の行が無いときは、今までの道が読む

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::parser::{parse, parse_formula, BinOp, Expr, Formula, Rel};

/// 語と係数
type Sum = Vec<(Vec<usize>, i64)>;
const TERMS: usize = 300;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Ring,
    Commutative,
    Domain,
}

#[derive(Clone)]
enum S {
    Eq(Sum, Sum),
    And(Vec<S>),
    Or(Vec<S>),
    Not(Box<S>),
    Implies(Box<S>, Box<S>),
}

fn gathered(v: Sum) -> Sum {
    let mut out: Sum = Vec::new();
    for (w, c) in v {
        match out.iter_mut().find(|x| x.0 == w) {
            Some(x) => x.1 += c,
            None => out.push((w, c)),
        }
    }
    out.retain(|x| x.1 != 0);
    out.sort();
    out
}

fn minus(a: &Sum, b: &Sum) -> Sum {
    let mut out: Sum = a.clone();
    for (w, c) in b {
        let c: i64 = *c;
        out.push((w.clone(), -c));
    }
    gathered(out)
}

fn times(a: &Sum, b: &Sum) -> Option<Sum> {
    let out = gathered(a.iter().flat_map(|x| b.iter().map(move |y| ([x.0.clone(), y.0.clone()].concat(), x.1 * y.1))).collect());
    (out.len() <= TERMS).then_some(out)
}

fn read_sum(e: &Expr, names: &[String]) -> Option<Sum> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => gathered(vec![(Vec::new(), *v as i64)]),
        Expr::Var(n) => vec![(vec![names.iter().position(|m| m == n)?], 1)],
        Expr::Neg(a) => minus(&Sum::new(), &read_sum(a, names)?),
        Expr::Bin(BinOp::Add, a, b) => gathered(read_sum(a, names)?.into_iter().chain(read_sum(b, names)?).collect()),
        Expr::Bin(BinOp::Sub, a, b) => minus(&read_sum(a, names)?, &read_sum(b, names)?),
        Expr::Bin(BinOp::Mul, a, b) => times(&read_sum(a, names)?, &read_sum(b, names)?)?,
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if k.fract() != 0.0 || !(1.0..=6.0).contains(&k) {
                return None;
            }
            let a = read_sum(a, names)?;
            (1..k as usize).try_fold(a.clone(), |t, _| times(&t, &a))?
        }
        _ => return None,
    })
}

fn read_statement(f: &Formula, names: &[String]) -> Option<S> {
    let all = |v: &[Formula]| v.iter().map(|g| read_statement(g, names)).collect::<Option<Vec<_>>>();
    Some(match f {
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
            let v: Vec<Sum> = c.exprs.iter().map(|e| read_sum(e, names)).collect::<Option<_>>()?;
            let mut each: Vec<S> = v.windows(2).map(|w| S::Eq(w[0].clone(), w[1].clone())).collect();
            if each.len() == 1 { each.pop()? } else { S::And(each) }
        }
        Formula::Ne(a, b) => S::Not(Box::new(S::Eq(read_sum(a, names)?, read_sum(b, names)?))),
        Formula::Not(a) => S::Not(Box::new(read_statement(a, names)?)),
        Formula::And(v) => S::And(all(v)?),
        Formula::Or(v) => S::Or(all(v)?),
        Formula::Implies(a, b) => S::Implies(Box::new(read_statement(a, names)?), Box::new(read_statement(b, names)?)),
        _ => return None,
    })
}

/// 使える条件
#[derive(Clone, Default)]
struct Facts {
    /// 0 の文字・交換する文字の組・0 の式
    zero: Vec<usize>,
    swap: Vec<(usize, usize)>,
    none: Vec<Sum>,
}

impl Facts {
    fn normal(&self, s: &Sum, kind: Kind) -> Sum {
        gathered(s.iter().filter(|(w, _)| !w.iter().any(|k| self.zero.contains(k))).map(|(w, c)| {
            let mut w = w.clone();
            // 隣どうしを、交換してよいときだけ小さい順に
            for _ in 0..w.len() {
                for k in 1..w.len() {
                    let (a, b) = (w[k - 1], w[k]);
                    if a > b && (kind != Kind::Ring || self.swap.contains(&(a, b)) || self.swap.contains(&(b, a))) {
                        w.swap(k - 1, k);
                    }
                }
            }
            (w, *c)
        }).collect())
    }

    fn assume(&mut self, s: &S, kind: Kind) {
        match s {
            S::And(v) => v.iter().for_each(|s| self.assume(s, kind)),
            S::Eq(a, b) => {
                if let ([(p, 1)], [(q, 1)]) = (a.as_slice(), b.as_slice()) {
                    if let ([x, y], [z, w]) = (p.as_slice(), q.as_slice()) {
                        if x == w && y == z {
                            self.swap.push((*x, *y));
                        }
                    }
                }
                let gap = self.normal(&minus(a, b), kind);
                match gap.as_slice() {
                    [(w, 1 | -1)] if w.len() == 1 => self.zero.push(w[0]),
                    [] => {}
                    _ => self.none.push(gap),
                }
            }
            _ => {}
        }
    }

    fn prove(&self, s: &S, kind: Kind, depth: usize) -> bool {
        let here = match s {
            S::Eq(a, b) => {
                let gap = self.normal(&minus(a, b), kind);
                gap.is_empty() || self.none.iter().any(|z| {
                    let z = self.normal(z, kind);
                    z == gap || z == minus(&Sum::new(), &gap)
                })
            }
            S::And(v) => v.iter().all(|s| self.prove(s, kind, depth)),
            S::Or(v) => v.iter().any(|s| self.prove(s, kind, depth)),
            S::Implies(a, b) => {
                let cases = if let S::Or(v) = &**a { v.clone() } else { vec![(**a).clone()] };
                cases.iter().all(|a| {
                    let mut more = self.clone();
                    more.assume(a, kind);
                    more.prove(b, kind, depth)
                })
            }
            S::Not(_) => false,
        };
        // 整域では、積が 0 なら因数のどれかが 0
        here || kind == Kind::Domain && depth > 0 && self.none.iter().any(|z| {
            let z = self.normal(z, kind);
            matches!(z.as_slice(), [(w, 1 | -1)] if !w.is_empty() && w.iter().all(|k| {
                let mut more = self.clone();
                more.zero.push(*k);
                more.prove(s, kind, depth - 1)
            }))
        })
    }
}

/// 2 次の行列（余りの環は、対角に同じ数）の計算。法 0 は整数
struct Model {
    name: String,
    modulus: i64,
    pool: Vec<[i64; 4]>,
}

impl Model {
    fn cut(&self, a: [i64; 4]) -> [i64; 4] {
        if self.modulus == 0 { a } else { a.map(|v| v.rem_euclid(self.modulus)) }
    }

    fn value(&self, s: &Sum, at: &[[i64; 4]]) -> [i64; 4] {
        let mut out = [0i64; 4];
        for (w, c) in s {
            let t = w.iter().fold([1i64, 0, 0, 1], |a: [i64; 4], k| {
                let b = at[*k];
                self.cut([a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3]])
            });
            let c: i64 = *c;
            for (x, y) in out.iter_mut().zip(t) {
                *x += c * y;
            }
        }
        self.cut(out)
    }

    fn holds(&self, s: &S, at: &[[i64; 4]]) -> bool {
        match s {
            S::Eq(a, b) => self.value(a, at) == self.value(b, at),
            S::And(v) => v.iter().all(|s| self.holds(s, at)),
            S::Or(v) => v.iter().any(|s| self.holds(s, at)),
            S::Not(a) => !self.holds(a, at),
            S::Implies(a, b) => !self.holds(a, at) || self.holds(b, at),
        }
    }

    fn text(&self, a: &[i64; 4]) -> String {
        if self.pool.iter().all(|a| a[1] == 0 && a[2] == 0 && a[0] == a[3]) { a[0].to_string() } else { format!("({} {}; {} {})", a[0], a[1], a[2], a[3]) }
    }
}

fn models(kind: Kind) -> Vec<Model> {
    let residues = |n: i64| Model { name: format!("ℤ/{n}ℤ"), modulus: n, pool: (0..n).map(|k: i64| [k, 0, 0, k]).collect() };
    let whole = Model { name: "ℤ".into(), modulus: 0, pool: [1i64, 2, -1, 3, 0, -2].iter().map(|k| [*k, 0, 0, *k]).collect() };
    let matrices = Model { name: "2 次の整数の行列の環".into(), modulus: 0, pool: (0..16i64).map(|k: i64| [(k / 8) % 2, (k / 4) % 2, (k / 2) % 2, k % 2]).collect() };
    match kind {
        Kind::Domain => vec![whole, residues(2), residues(3), residues(5)],
        Kind::Commutative => vec![whole, residues(2), residues(4), residues(6), residues(3)],
        Kind::Ring => vec![whole, residues(4), residues(6), residues(2), matrices],
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn said(line: &str) -> Option<(String, Kind, &str)> {
    let (n, w) = line.split_once('は')?;
    let (n, w) = (n.trim().trim_matches('$'), w.trim());
    let kind = match w {
        "環" | "単位的環" | "斜体" => Kind::Ring,
        "可換環" => Kind::Commutative,
        "整域" | "体" | "可換体" => Kind::Domain,
        _ => return None,
    };
    (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())).then(|| (n.to_string(), kind, w))
}

/// 教科書で決まっている環の種類の文 `ℤ は整域`・`ℚ @gauss(x) は体`
fn known_ring(t: &str) -> Option<String> {
    let (r, w) = t.split_once('は')?;
    let (r, w) = (r.trim(), w.trim());
    let (base, over) = match r.split_once("@gauss(") {
        Some((b, x)) => (b.trim(), Some(x.trim().strip_suffix(')')?.trim()).filter(|x| x.len() == 1)),
        None => (r, None),
    };
    if !["ℤ", "ℚ", "ℝ", "ℂ"].contains(&base) || r.contains("@gauss(") && over.is_none() {
        return None;
    }
    let field = base != "ℤ" && over.is_none_or(|x| x == "i");
    let (truth, why) = match w {
        "環" | "可換環" => (true, "和と積の決まりを満たします".to_string()),
        "整域" => (true, "可換環で、0 でない元の積は 0 になりません".to_string()),
        "体" | "可換体" if field => (true, "0 でない元に、どれも逆元があります".to_string()),
        "体" | "可換体" => (false, format!("{} に逆元がありません", over.filter(|x| *x != "i").unwrap_or("2"))),
        _ => return None,
    };
    Some(answer(Answer { kind: format!("{}。{why}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), latex: String::new() }))
}

/// `ℤ/nℤ は体`（n は文字）を `n∈ℙ` に。直した文と文字
fn residue_field(t: &str) -> Option<(String, String)> {
    let (mut out, mut rest, mut letter) = (String::new(), t, None::<String>);
    while let Some(at) = rest.find("ℤ/") {
        let after = &rest[at + "ℤ/".len()..];
        let n = after.chars().next().filter(|c| c.is_ascii_lowercase())?.to_string();
        let tail = after[1..].strip_prefix('ℤ')?.trim_start().strip_prefix('は')?.trim_start();
        let tail = ["整域", "体"].iter().find_map(|w| tail.strip_prefix(w))?;
        if letter.get_or_insert(n.clone()) != &n {
            return None;
        }
        out += &rest[..at];
        out += &format!("({n}∈{})", super::whole_claims::PRIMES);
        rest = tail;
    }
    Some((out + rest, letter?))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && !l.is_empty()).collect();
    let say = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    if let Some((n, _, w)) = said(t) {
        // R = ℤ/12ℤ のように決めた環は、今までの道が答える
        if sheet.lines.iter().any(|l| l.trim().strip_prefix(n.as_str()).is_some_and(|r| r.trim_start().starts_with(['=', ':']))) {
            return None;
        }
        return (!sheet.params.contains_key(&n)).then(|| answer(Answer { kind: format!("{n} は{w}です（下の行の条件に使います）"), latex: String::new() }));
    }
    if let Some(out) = known_ring(t) {
        return Some(out);
    }
    if let Some((text, letter)) = residue_field(t) {
        let typed = above.iter().any(|l| super::whole_claims::ranged(l).is_some_and(|r| r.0.contains(&letter)));
        notes.push("ℤ/nℤ が体（整域）になるのは、n が素数のとき".into());
        if typed && !text.contains(['⇔', '⇒', '∧', '∨']) {
            let prime = above.iter().filter_map(|l| super::whole_claims::ranged(l)).any(|r| r.1 == super::whole_claims::PRIMES && r.0.contains(&letter));
            return say(if prime { "成り立つ（真）".into() } else { format!("{letter} についての条件です（{letter} が素数のとき成り立ち、ほかの自然数では成り立ちません）") });
        }
        if !text.contains(['⇔', '⇒', '∧', '∨']) {
            return say(format!("{letter} についての条件です（{letter} が素数のとき成り立ち、ほかの自然数では成り立ちません）"));
        }
        if let Some(own) = super::whole_claims::same_sides(&text) {
            return say(if own { "成り立つ（真）" } else { "真か偽か、この方法では決められません" }.into());
        }
        return Some(format!("@forall({letter}∈ℕ) ({text})"));
    }
    let (ring, kind, word) = above.iter().find_map(|l| said(l))?;
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with('=')));
    if decided(&ring) {
        return None;
    }
    let members = |l: &str| -> Option<Vec<String>> {
        let (l, r) = l.split_once('∈')?;
        (r.trim() == ring).then_some(())?;
        l.split(',').map(|n| if let Ok(Expr::Var(n)) = parse(n.trim()) { Some(n) } else { None }).collect()
    };
    if let Some(names) = members(t) {
        return say(format!("{} は、{word} {ring} の元です（{ring} は、どの{word}でもと読みます）", names.join("、")));
    }
    let f = parse_formula(t, &[]).ok()?;
    let mut names: Vec<String> = above.iter().filter_map(|l| members(l)).flatten().collect();
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    names.extend(free.iter().filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())).cloned());
    names.sort();
    names.dedup();
    if free.is_empty() || names.iter().any(|n| decided(n)) || names.len() > 4 {
        return None;
    }
    let own = read_statement(&f, &names)?;
    let (mut given, mut unread) = (Vec::new(), false);
    for l in above.iter().filter(|l| said(l).is_none() && members(l).is_none()) {
        match parse_formula(l, &[]).ok().and_then(|f| read_statement(&f, &names)) {
            Some(s) => given.push(s),
            None => unread |= crate::generic::uses(l, &ring) || names.iter().any(|n| crate::generic::uses(l, n)),
        }
    }
    let mut facts = Facts::default();
    given.iter().for_each(|s| facts.assume(s, kind));
    notes.push(format!("{ring} は、どの{word}でもと読みました{}", if given.is_empty() { "" } else { "（上の行を条件にしました）" }));
    if facts.prove(&own, kind, 4) {
        return say("成り立つ（真）。環の決まり（分配法則・結合法則）と条件から出ます".into());
    }
    if !unread {
        for m in models(kind) {
            let size = m.pool.len();
            for code in 0..size.pow(names.len() as u32) {
                let mut c = code;
                let at: Vec<[i64; 4]> = names.iter().map(|_| {
                    let v = m.pool[c % size];
                    c /= size;
                    v
                }).collect();
                if given.iter().all(|s| m.holds(s, &at)) && !m.holds(&own, &at) {
                    let shown: Vec<String> = names.iter().zip(&at).filter(|(n, _)| free.contains(n)).map(|(n, a)| format!("{n} = {}", m.text(a))).collect();
                    // a² = a・ab = 0 だけの行は、条件のつもりかもしれない
                    let condition = given.is_empty() && matches!(&own, S::Eq(a, b) if a.is_empty() || b.is_empty());
                    return say(if condition { format!("{ring} の元についての条件です（どの元でも成り立つわけではありません。満たさない例: {ring} = {}、{}）", m.name, shown.join("、")) } else { format!("成り立たない（偽）。反例: {ring} = {}、{}", m.name, shown.join("、")) });
                }
            }
        }
    }
    say("真か偽か、この方法では決められません".into())
}
