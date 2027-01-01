//! 自分で決めた和と定数倍の空間 $V=(\mathbb R_{>0},\oplus,\odot)$・$x\oplus y=xy$・$a\odot x=x^a$（文書 37 の LN5）。
//!
//! - 組の行を読むのは、代数・群・環と同じ読み手（`algebra/read.rs`。種類は `Shape::Linear`）。ここは 8 つの法則の検査と、次元
//! - 法則は、一般の元を入れた両辺を比べる。成分の多項式になる演算（$x\oplus y=x+y+1$）は多項式の等式、正の数の積とべきだけの演算
//!   （$xy$・$x^a$）は指数の等式（[`Power`]）で、どちらも全部の元について決まる。ほかの演算は、数を入れて反例を探すだけ（真とは言わない）
//! - 使う行の $2\oplus3$・$2\odot(3\oplus4)$ は、決めた式に書き直す（[`Ops::rewrite`]）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use fieldnum::elimination::{rank, Grid};
use fieldnum::multilinear::{Poly, Rat};

use super::element::{Env, Letter, Reader, Shape as Form, Value};
use super::read::cuts;
use super::{tidy, Field, World};
use crate::algebra::read::Lines;
use crate::algebra::{plane, OpDef, Role, Shape, Source};
use crate::eval::Params;
use crate::parser::{BinOp, Expr};
use crate::scene::Scene;
use crate::structure::laws::{Found, Outcome};
use crate::views::{split_args, written};

/// 引数ごとの文字と、右辺
type Rule = (Vec<Vec<String>>, String);

/// 和 ⊕ と定数倍 ⊙
pub(crate) struct Ops {
    add: Rule,
    act: Rule,
    /// 台の成分の数
    size: usize,
    /// 台が正の数の全部か（偽なら ℝⁿ の全部）
    positive: bool,
}

/// 正の数の積の形: 底（文字の番号か、素数）→ 指数（スカラーの文字の多項式）
type Power = BTreeMap<(bool, u32), Poly>;

fn text(rule: &Rule, args: &[&[String]]) -> Option<Vec<String>> {
    let names: Vec<&String> = rule.0.iter().flatten().collect();
    let mut given = Vec::new();
    for (p, a) in rule.0.iter().zip(args) {
        if p.len() != a.len() {
            return None;
        }
        given.extend(a.iter().map(|t| format!("({t})")));
    }
    let body = thin(&crate::algebra::put(&rule.1, &names, &given)?);
    if rule.0[0].len().max(rule.0[1].len()) == 1 {
        return Some(vec![body]);
    }
    let inner = super::read::strip(&body)?;
    Some(split_args(&inner)?.into_iter().map(|a| a.text).collect())
}

/// べきの二重の括弧 `x^((2))` を 1 つに（2 階微分の書き方と読まれないように）
fn thin(t: &str) -> String {
    let mut out = t.to_string();
    while let Some(at) = out.find("^((") {
        let cs: Vec<char> = out[at + 1..].chars().collect();
        let Some(end) = crate::views::matching(&cs, 1).filter(|e| cs.get(e + 1) == Some(&')')) else { break };
        out = format!("{}^{}{}", &out[..at], cs[1..=end].iter().collect::<String>(), cs[end + 2..].iter().collect::<String>());
    }
    out
}

impl Ops {
    pub(crate) fn of(s: &Source) -> Option<Ops> {
        if s.shape != Shape::Linear {
            return None;
        }
        let rule = |r| if let Some(OpDef::Rule(p, b)) = s.ops.get(&r) { Some((p.clone(), b.clone())) } else { None };
        let (add, act) = (rule(Role::And)?, rule(Role::Or)?);
        let c = tidy(&s.carrier.as_ref()?.text);
        let (size, positive) = match c.as_str() {
            "ℝ" | "(-∞,∞)" | "[-∞,∞]" => (1, false),
            "(0,∞)" => (1, true),
            t if t.starts_with('ℝ') => (plane(t)?, false),
            _ => return None,
        };
        (add.0.iter().all(|p| p.len() == size) && act.0.len() == 2 && act.0[0].len() == 1 && act.0[1].len() == size).then_some(Ops { add, act, size, positive })
    }

    /// 式の一覧の、和と定数倍を決めた組（1 つ目）
    pub(super) fn find(lines: &[String], params: &Params) -> Option<Ops> {
        if !lines.iter().any(|l| l.contains('⊙') && l.trim_end().ends_with(')')) {
            return None;
        }
        let table = Lines::read(lines, params);
        lines.iter().find_map(|l| Ops::of(&table.algebra(l)?.1.ok()?))
    }

    fn sum(&self, x: &[String], y: &[String]) -> Option<Vec<String>> {
        text(&self.add, &[x, y])
    }

    fn scaled(&self, a: &str, x: &[String]) -> Option<Vec<String>> {
        text(&self.act, &[&[a.to_string()], x])
    }

    /// 演算を決めた行か（`x⊕y=xy`）
    pub(super) fn declares(&self, line: &str) -> Option<char> {
        let (left, right) = line.split_once('=')?;
        let sign = ['⊕', '⊙'].into_iter().find(|c| left.contains(*c))?;
        let rule = if sign == '⊕' { &self.add } else { &self.act };
        let of = |p: &Vec<String>| if p.len() == 1 { written(&p[0]) } else { format!("({})", p.iter().map(|n| written(n)).collect::<Vec<_>>().join(",")) };
        (tidy(left) == format!("{}{sign}{}", of(&rule.0[0]), of(&rule.0[1])) && tidy(right) == tidy(&rule.1)).then_some(sign)
    }

    /// 式の中の ⊕・⊙ を、決めた式に（⊙ の方が強い）。無ければ None
    pub(super) fn rewrite(&self, line: &str) -> Option<String> {
        if !line.contains(['⊕', '⊙']) {
            return None;
        }
        let sides = cuts(&tidy(line), &['=', '≠', '<', '>', '≤', '≥', ',']);
        let mut out = String::new();
        for (sign, t) in sides {
            if sign != ' ' {
                out.push(sign);
            }
            out.push_str(&self.opened(&t)?);
        }
        Some(out)
    }

    fn opened(&self, t: &str) -> Option<String> {
        let t = tidy(t);
        if !t.contains(['⊕', '⊙']) {
            return Some(t);
        }
        let parts = |v: &str| -> Option<Vec<String>> {
            let v = tidy(v);
            if self.size == 1 { Some(vec![v]) } else { Some(split_args(&super::read::strip(&v)?)?.into_iter().map(|a| a.text).collect()) }
        };
        let joined = |v: Vec<String>| if v.len() == 1 { format!("({})", v[0]) } else { format!("({})", v.join(",")) };
        for sign in ['⊕', '⊙'] {
            let pieces = cuts(&t, &[sign]);
            if pieces.len() < 2 {
                continue;
            }
            let pieces: Vec<String> = pieces.iter().map(|p| self.opened(&p.1)).collect::<Option<_>>()?;
            if sign == '⊕' {
                let (first, rest) = pieces.split_first()?;
                return rest.iter().try_fold(first.clone(), |s, p| Some(joined(self.sum(&parts(&s)?, &parts(p)?)?)));
            }
            // a⊙b⊙x = a⊙(b⊙x)
            let (last, rest) = pieces.split_last()?;
            return rest.iter().rev().try_fold(last.clone(), |s, a| Some(joined(self.scaled(a, &parts(&s)?)?)));
        }
        // 括弧の中（関数の引数も）
        let cs: Vec<char> = t.chars().collect();
        let open = cs.iter().position(|c| matches!(c, '(' | '['))?;
        let end = crate::views::matching(&cs, open)?;
        let inner = self.rewrite(&cs[open + 1..end].iter().collect::<String>()).unwrap_or_else(|| cs[open + 1..end].iter().collect());
        let rest = self.opened(&cs[end + 1..].iter().collect::<String>())?;
        Some(format!("{}{inner}{}{rest}", cs[..=open].iter().collect::<String>(), cs[end]))
    }
}

/// 点の文字の名前（成分ごと）
fn letters(name: char, n: usize) -> Vec<String> {
    if n == 1 { vec![name.to_string()] } else { (1..=n).map(|k| format!("{name}_{k}")).collect() }
}

struct Judge<'a> {
    ops: &'a Ops,
    world: World<'a>,
    params: &'a Params,
}

const SCALARS: [f64; 5] = [0.0, 1.0, -1.0, 2.0, 3.0];

impl Judge<'_> {
    /// 両辺が、全部の元について同じか
    fn same(&self, left: Option<Vec<String>>, right: Option<Vec<String>>) -> Outcome {
        let (Some(l), Some(r)) = (left, right) else { return Outcome::Open("この式は読めません".into()) };
        if l.len() != r.len() {
            return Outcome::Fails("成分の数が違います".into());
        }
        let known = self.poly(&l).zip(self.poly(&r)).map(|(a, b)| a == b).or_else(|| if self.ops.positive { self.power(&l[0]).zip(self.power(&r[0])).map(|(a, b)| a == b) } else { None });
        if known == Some(true) {
            return Outcome::Proved;
        }
        match self.search(&l, &r) {
            (Some(t), _) => Outcome::Fails(t),
            (None, _) if known == Some(false) => Outcome::Fails("両辺の式が違います".into()),
            (None, 0) => Outcome::Open("この方法では決められません".into()),
            (None, n) => Outcome::Sought(n),
        }
    }

    /// 成分の多項式（文字はどれも動く数）
    fn poly(&self, v: &[String]) -> Option<Vec<Poly>> {
        let r = Reader::new(&self.world);
        let mut env = Env::new();
        for n in self.names() {
            env.insert(n.clone(), Letter { value: Value::num(Poly::var(self.index(&n))), arg: None });
        }
        v.iter().map(|t| r.text(t, &env).ok().filter(|v| v.shape == Form::Num).map(|v| v.items[0].clone())).collect()
    }

    fn names(&self) -> Vec<String> {
        let points = ['x', 'y', 'z'].iter().flat_map(|c| letters(*c, self.ops.size)).map(|n| super::unwritten(&n));
        ["a", "b"].iter().map(|s| s.to_string()).chain(points).collect()
    }

    fn index(&self, n: &str) -> u32 {
        super::element::COORD + self.names().iter().position(|m| m == n).unwrap_or(0) as u32
    }

    /// 正の数の積の形
    fn power(&self, t: &str) -> Option<Power> {
        self.product(&self.world.parse(t, &Env::new())?)
    }

    fn product(&self, e: &Expr) -> Option<Power> {
        let mix = |a: Power, b: &Power, k: &Poly| -> Option<Power> {
            let mut out = a;
            for (x, p) in b {
                let s = out.get(x).cloned().unwrap_or_default().add(&p.mul(k)?)?;
                if s.is_zero() { out.remove(x); } else { out.insert(*x, s); }
            }
            Some(out)
        };
        let one = Poly::constant(Rat::ONE);
        match e {
            Expr::Num(v) if *v > 0.0 => {
                let r = Rat::decimal(&format!("{v}"))?;
                let mut out = Power::new();
                for (n, sign) in [(r.n, 1), (r.d, -1)] {
                    let mut n = u32::try_from(n).ok()?;
                    let mut p = 2;
                    while n > 1 {
                        while n % p == 0 {
                            n /= p;
                            out = mix(out, &[((true, p), one.clone())].into(), &Poly::constant(Rat::int(sign)))?;
                        }
                        p = if p * p > n && n > 1 { n } else { p + 1 };
                    }
                }
                Some(out)
            }
            Expr::Var(n) if ["x", "y", "z"].contains(&n.as_str()) => Some([((false, self.index(n)), one)].into()),
            Expr::Bin(BinOp::Mul, a, b) => mix(self.product(a)?, &self.product(b)?, &one),
            Expr::Bin(BinOp::Div, a, b) => mix(self.product(a)?, &self.product(b)?, &Poly::constant(Rat::int(-1))),
            Expr::Bin(BinOp::Pow, a, k) => {
                let r = Reader::new(&self.world);
                let env: Env = ["a", "b"].iter().map(|n| (n.to_string(), Letter { value: Value::num(Poly::var(self.index(n))), arg: None })).collect_tree();
                let k = r.eval(k, &env).ok().filter(|v| v.shape == Form::Num)?.items[0].clone();
                // 指数はスカラーだけの式
                k.vars().iter().all(|v| *v == self.index("a") || *v == self.index("b")).then_some(())?;
                mix(Power::new(), &self.product(a)?, &k)
            }
            _ => None,
        }
    }

    /// 数を入れた値
    fn value(&self, v: &[String], at: &[(String, f64)]) -> Option<Vec<f64>> {
        let mut params = self.params.clone();
        for (n, x) in at {
            params.insert(n.clone(), num_complex::Complex64::new(*x, 0.0));
        }
        let e: Vec<Expr> = v.iter().map(|t| { let e = self.world.parse(t, &Env::new())?; crate::expand::isolated(|| crate::expand::expand(&e, &params)).ok() }).collect::<Option<_>>()?;
        crate::expand::numbers(&e, &params).filter(|v| v.iter().all(|x| x.is_finite()))
    }

    /// 台の元の見本
    fn samples(&self) -> Vec<Vec<f64>> {
        match (self.ops.positive, self.ops.size) {
            (true, _) => [1.0, 2.0, 3.0, 0.5].map(|v| vec![v]).to_vec(),
            (_, 1) => [0.0, 1.0, -1.0, 2.0].map(|v| vec![v]).to_vec(),
            (_, n) => (0..n).map(|i| (0..n).map(|k| f64::from(i == k)).collect()).chain([vec![1.0; n], (0..n).map(|k| 2.0 - 3.0 * (k % 2) as f64).collect()]).collect(),
        }
    }

    /// 反例と、試した組の数
    fn search(&self, l: &[String], r: &[String]) -> (Option<String>, u64) {
        let used: String = l.iter().chain(r).cloned().collect();
        let points: Vec<char> = ['x', 'y', 'z'].into_iter().filter(|c| used.contains(*c)).collect();
        let scalars: Vec<&str> = ["a", "b"].into_iter().filter(|c| used.contains(*c)).collect();
        let samples = self.samples();
        let total = samples.len().pow(points.len() as u32) * SCALARS.len().pow(scalars.len() as u32);
        let mut count = 0;
        let number = crate::equation::format_number;
        let shown = |v: &[f64]| if v.len() == 1 { number(v[0]) } else { format!("({})", v.iter().map(|x| number(*x)).collect::<Vec<_>>().join(", ")) };
        for mut k in 0..total.min(3000) {
            let mut at: Vec<(String, f64)> = Vec::new();
            let mut say: Vec<String> = Vec::new();
            for s in &scalars {
                let v = SCALARS[k % SCALARS.len()];
                k /= SCALARS.len();
                at.push((s.to_string(), v));
                say.push(format!("{s} = {}", number(v)));
            }
            for c in &points {
                let p = &samples[k % samples.len()];
                k /= samples.len();
                at.extend(letters(*c, self.ops.size).iter().map(|n| super::unwritten(n)).zip(p.iter().copied()));
                say.push(format!("{c} = {}", shown(p)));
            }
            let Some((p, q)) = self.value(l, &at).zip(self.value(r, &at)) else { continue };
            count += 1;
            if p.iter().zip(&q).any(|(x, y)| (x - y).abs() > 1e-9 * (1.0 + x.abs() + y.abs())) {
                return (Some(format!("{}: 左辺 {}、右辺 {}", say.join("、"), shown(&p), shown(&q))), count);
            }
        }
        (None, count)
    }

    /// どの x にも x⊕y = 零ベクトル となる y があるか（文書 31 の判定に渡す）
    fn inverse(&self, zero: &[String]) -> Outcome {
        let set = if self.ops.positive { "(0,∞)" } else { "ℝ" };
        let (p, q): (Vec<String>, Vec<String>) = (0..self.ops.size.min(3)).map(|k| (["p", "q", "r"][k].to_string(), ["s", "u", "v"][k].to_string())).unzip();
        let Some(sum) = self.ops.sum(&p, &q) else { return Outcome::Open("この式は読めません".into()) };
        let all = |w: &str, v: &[String]| v.iter().map(|n| format!("@{w}({n}∈{set}) ")).collect::<String>();
        let equal: Vec<String> = sum.iter().zip(zero).map(|(a, b)| format!("({a}={b})")).collect();
        crate::structure::laws::asked(&format!("{}{}({})", all("forall", &p), all("exists", &q), equal.join("∧")), self.params)
    }

    /// 値が台に入るか
    fn closed(&self, v: Option<Vec<String>>) -> Outcome {
        let Some(v) = v else { return Outcome::Open("この式は読めません".into()) };
        if v.len() != self.ops.size {
            return Outcome::Fails(format!("値の成分は {} 個です", v.len()));
        }
        if self.ops.positive {
            if self.power(&v[0]).is_some() {
                return Outcome::Proved;
            }
        } else if self.poly(&v).is_some() {
            return Outcome::Proved;
        }
        // 値が無い・正でない組を探す
        let mut tried = 0;
        for x in self.samples() {
            for y in self.samples() {
                for a in SCALARS {
                    let mut at = vec![("a".to_string(), a)];
                    for (c, p) in [('x', &x), ('y', &y)] {
                        at.extend(letters(c, self.ops.size).iter().map(|n| super::unwritten(n)).zip(p.iter().copied()));
                    }
                    tried += 1;
                    let got = self.value(&v, &at);
                    if got.as_ref().is_none_or(|g| self.ops.positive && g[0] <= 0.0) {
                        let n = crate::equation::format_number;
                        let uses = |c: char| v.iter().any(|t| t.contains(c));
                        let mut say: Vec<String> = Vec::new();
                        if uses('a') { say.push(format!("a = {}", n(a))); }
                        if uses('x') { say.push(format!("x = {}", n(x[0]))); }
                        if uses('y') { say.push(format!("y = {}", n(y[0]))); }
                        return Outcome::Fails(format!("{} の値は {}", say.join("、"), got.map_or("なし".into(), |g| n(g[0]))));
                    }
                }
            }
        }
        Outcome::Sought(tried)
    }
}

/// 法則の答えと、次元（全部の法則が決まったときだけ）と基底の文
pub(crate) fn examine(ops: &Ops, params: &Params) -> (Vec<Found>, Option<(usize, String)>) {
    let clean: Params = params.iter().filter(|p| !["a", "b", "x", "y", "z"].contains(&p.0.as_str()) && !p.0.starts_with(['x', 'y', 'z'])).map(|(n, v)| (n.clone(), *v)).collect_tree();
    let j = Judge { ops, world: World::new(Vec::new(), &clean), params: &clean };
    let n = ops.size;
    let [x, y, z] = ['x', 'y', 'z'].map(|c| letters(c, n));
    let (add, act) = (|p: &[String], q: &[String]| ops.sum(p, q), |a: &str, p: &[String]| ops.scaled(a, p));
    let then = |p: Option<Vec<String>>, f: &dyn Fn(&[String]) -> Option<Vec<String>>| p.and_then(|p| f(&p));
    let mut out = vec![
        Found::new("和が閉じている", j.closed(add(&x, &y))),
        Found::new("定数倍が閉じている", j.closed(act("a", &x))),
        Found::new("和の結合", j.same(then(add(&x, &y), &|s| add(s, &z)), then(add(&y, &z), &|s| add(&x, s)))),
        Found::new("和の交換", j.same(add(&x, &y), add(&y, &x))),
    ];
    // 零ベクトルは 0⊙x（空間なら、x によらない）
    let sample: Vec<String> = vec!["1".into(); n];
    let zero: Option<Vec<String>> = act("0", &sample).and_then(|v| j.value(&v, &[])).map(|v| v.iter().map(|x| format!("{x}")).collect());
    let shown = |v: &[String]| { let t: Vec<String> = v.iter().map(|x| x.replace('-', "−")).collect(); if n == 1 { t[0].clone() } else { format!("({})", t.join(", ")) } };
    let unit = zero.as_ref().map_or(Outcome::Open("0⊙x の値が決まりません".into()), |e| j.same(add(&x, e), Some(x.clone())));
    // 0⊙x が駄目でも、小さい数の中に零ベクトルがあるか
    let (zero, unit) = if unit.holds() { (zero, unit) } else {
        let other = ["0", "1", "-1"].iter().map(|e| vec![e.to_string(); n]).find(|e| j.same(add(&x, e), Some(x.clone())).holds());
        match other { Some(e) => (Some(e), Outcome::Proved), None => (None, unit) }
    };
    out.push(Found { value: zero.as_ref().map(|e| shown(e)), ..Found::new("零ベクトル", unit) });
    out.push(match &zero {
        Some(e) => {
            // 空間なら (−1)⊙x。そうでなくても、逆ベクトルそのものはあるかもしれない
            let quick = j.same(then(act("-1", &x), &|s| add(&x, s)), Some(e.clone()));
            if quick.holds() { Found::new("逆ベクトル（(−1)⊙x）", quick) } else { Found::new("逆ベクトル", j.inverse(e)) }
        }
        None => Found::new("逆ベクトル", Outcome::Open("零ベクトルが決まらない".into())),
    });
    out.extend([
        Found::new("a⊙(x⊕y) = a⊙x ⊕ a⊙y", j.same(then(add(&x, &y), &|s| act("a", s)), act("a", &x).zip(act("a", &y)).and_then(|(p, q)| add(&p, &q)))),
        Found::new("(a+b)⊙x = a⊙x ⊕ b⊙x", j.same(act("a+b", &x), act("a", &x).zip(act("b", &x)).and_then(|(p, q)| add(&p, &q)))),
        Found::new("a⊙(b⊙x) = (ab)⊙x", j.same(then(act("b", &x), &|s| act("a", s)), act("a b", &x))),
        Found::new("1⊙x = x", j.same(act("1", &x), Some(x.clone()))),
    ]);
    let size = if out.iter().all(|f| f.out.holds()) { dimension(&j, zero.as_ref()) } else { None };
    (out, size)
}

/// $a_1\odot g_1\oplus\cdots\oplus a_n\odot g_n$ が台の全部を 1 回ずつ動くような $g_k$ が見つかれば、その数
fn dimension(j: &Judge, zero: Option<&Vec<String>>) -> Option<(usize, String)> {
    let ops = j.ops;
    if ops.positive {
        // a⊙2 の指数が a の 1 次式なら、正の数の全部を 1 回ずつ
        let p = j.power(&ops.scaled("a", &["2".into()])?[0])?;
        let one = p.len() == 1 && p.iter().all(|(b, k)| b.0 && k.0.len() <= 2 && k.0.keys().all(|m| m.is_empty() || *m == vec![(j.index("a"), 1)]) && k.0.keys().any(|m| !m.is_empty()));
        return one.then(|| (1, "基底は 2（1 でない元なら何でもよい）。a⊙2 はすべての正の数を 1 回ずつとる".into()));
    }
    let zero: Vec<f64> = zero?.iter().map(|t| t.parse().ok()).collect::<Option<_>>()?;
    let names: Vec<String> = ["a", "b"].iter().map(|s| s.to_string()).chain(["z"].iter().flat_map(|_| letters('z', ops.size))).take(ops.size.max(1)).collect();
    if ops.size > 3 {
        return None;
    }
    let basis: Vec<Vec<String>> = (0..ops.size).map(|i| zero.iter().enumerate().map(|(k, z)| format!("{}", z + f64::from(i == k))).collect()).collect();
    let mut sum = ops.scaled(&names[0], &basis[0])?;
    for (a, g) in names.iter().zip(&basis).skip(1) {
        sum = ops.sum(&sum, &ops.scaled(a, g)?)?;
    }
    let c = j.poly(&sum)?;
    // 係数の 1 次式で、行列が正則
    let at: Vec<u32> = names.iter().map(|n| j.index(&super::unwritten(n))).collect();
    let mut m = vec![Rat::ZERO; ops.size * ops.size];
    for (i, p) in c.iter().enumerate() {
        for (mono, x) in &p.0 {
            match mono.as_slice() {
                [] => {}
                [(v, 1)] => m[i * ops.size + at.iter().position(|a| a == v)?] = *x,
                _ => return None,
            }
        }
    }
    let shown: Vec<String> = basis.iter().map(|g| if g.len() == 1 { g[0].replace('-', "−") } else { format!("({})", g.join(", ").replace('-', "−")) }).collect();
    (rank(&Field(None), &Grid::new(ops.size, ops.size, m))? == ops.size).then(|| (ops.size, format!("基底は {}", shown.join("、"))))
}

/// 組の行 `V=(台,⊕,⊙)` の答え
pub(crate) fn scene(s: &Source, name: &str, params: &Params) -> Result<Scene, String> {
    let ops = Ops::of(s).ok_or_else(|| format!("{name} の台は、ℝ・ℝⁿ・正の数 (0, ∞) のどれかにし、⊕ と ⊙ の式の成分の数を台に合わせてください"))?;
    let (found, size) = examine(&ops, params);
    let bad = found.iter().filter(|f| f.out.fails()).count();
    let open = found.iter().filter(|f| !f.out.holds() && !f.out.fails()).count();
    let mut out = Scene::new(match (bad, open, &size) {
        (0, 0, Some((n, _))) => format!("ベクトル空間 {name}（ℝ の上で {n} 次元）"),
        (0, 0, None) => format!("ベクトル空間 {name}（ℝ の上。次元は、この方法では決まりません）"),
        (0, _, _) => format!("{name} がベクトル空間かどうかは、決められません（決まらない法則が {open} 個）"),
        _ => format!("{name} はベクトル空間ではありません（成り立たない法則が {bad} 個）"),
    });
    crate::structure::tell(&mut out, &found);
    if let Some((_, t)) = size {
        out.note(t);
    }
    Ok(out)
}
