//! 空間の間の写像（文書 37 の LN5）: 始域・終域・規則を持ち、規則に一般の元を入れた値から、線型かどうかと行列を決める。
//!
//! | 行 | 計算エンジンの文 |
//! |---|---|
//! | $T:\mathbb R^3\to\mathbb R^2,\ (x,y,z)\mapsto(x+y,y-z)$ | `@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y-z))` |
//! | $D:\mathbb R[t]_{\le3}\to\mathbb R[t]_{\le2},\ p\mapsto p'$ | `@arrow D=⦃(p,y)∣((p,y)∈…×…)∧(y=p')⦄` |
//! | $T(x,y,z)=(x+y,y-z)$（宣言が無ければ、始域は引数の数、終域は値の成分の数） | そのまま |

use std::cell::OnceCell;

use fieldnum::elimination::{Arith, Grid};
use fieldnum::multilinear::{Poly, Rat};

use super::element::{Env, Halt, Letter, Reader, Shape, Value, COORD, UNIT};
use super::{plain, say, shown_name, tidy, Kind, Linear, Space, World, BIG};
use crate::parser::Expr;
use crate::views::{matching, split_args, split_outside, written};

/// 写像の宣言（空の文は、書いていない）
#[derive(Debug, Clone, Default)]
pub(super) struct Declared {
    pub from: String,
    pub to: String,
    pub vars: Vec<String>,
    pub rule: String,
    /// `@spacemap` の行か（今までの矢印の行でない）
    pub own: bool,
}

impl Declared {
    pub fn texts(&self) -> [&str; 3] {
        [&self.from, &self.to, &self.rule]
    }

    /// 始域か終域が、平面のグラフの写像（数から数）でない
    pub fn spacey(&self) -> bool {
        self.own || [&self.from, &self.to].iter().any(|t| super::worded_space(t))
    }
}

fn name_of(text: &str) -> Option<String> {
    super::named_text(text)
}

/// 括弧の外の `;` で分ける（`@spacemap(…)` の中。行列の `;` は括弧の中）
fn fields(line: &str, head: &str) -> Option<Vec<String>> {
    let rest = line.trim().strip_prefix(head)?;
    let cs: Vec<char> = rest.chars().collect();
    if cs.first() != Some(&'(') || matching(&cs, 0) != Some(cs.len() - 1) {
        return None;
    }
    let inner: String = cs[1..cs.len() - 1].iter().collect();
    Some(split_outside(&inner, ';')?.into_iter().map(|a| tidy(&a.text)).collect())
}

/// `∧` でつながった条件を、外側の括弧を外して並べる
pub(super) fn conditions(text: &str) -> Option<Vec<String>> {
    let t = text.trim();
    let cs: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    let split = |by: char| split_outside(t, by).filter(|v| v.len() > 1);
    if let Some(parts) = split('∧').or_else(|| split(',')) {
        for p in parts {
            out.extend(conditions(&p.text)?);
        }
        return Some(out);
    }
    if cs.first() == Some(&'(') && matching(&cs, 0) == Some(cs.len() - 1) && split_args(&t[1..t.len() - 1])?.len() == 1 || cs.first() == Some(&'(') && matching(&cs, 0) == Some(cs.len() - 1) && t.contains(['=', '∈']) {
        return conditions(&t[1..t.len() - 1]);
    }
    Some(vec![tidy(t)])
}

/// 写像の宣言の行なら、名前と中身
pub(super) fn declaration(line: &str) -> Option<(String, Declared)> {
    if let Some(f) = fields(line, "@spacemap") {
        let [name, from, to, vars, rule] = f.try_into().ok()?;
        let vars = if vars.is_empty() { Vec::new() } else { vars.split(',').map(name_of).collect::<Option<_>>()? };
        return Some((name_of(&name)?, Declared { from, to, vars, rule, own: true }));
    }
    if let Some(f) = fields(line, "@mapdecl") {
        let [name, from, to] = f.try_into().ok()?;
        let space = |t: &str| match t.split_once('x') {
            _ if t.contains(',') => None,
            Some((r, c)) => Some(format!("ℝ^({r}×{c})")),
            None if t == "1" => Some("ℝ".to_string()),
            None => Some(format!("ℝ^({t})")),
        };
        return Some((name_of(&name)?, Declared { from: space(&from)?, to: space(&to)?, ..Default::default() }));
    }
    let (name, body) = line.trim().strip_prefix("@arrow")?.split_once('=')?;
    let inner = body.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let bar = split_outside(inner, '∣')?;
    let [head, cond] = bar.as_slice() else { return None };
    let letters: Vec<String> = split_args(head.text.trim().strip_prefix('(')?.strip_suffix(')')?)?.iter().map(|a| name_of(&a.text)).collect::<Option<_>>()?;
    let conds = conditions(&cond.text)?;
    let (member, rules) = conds.split_first()?;
    let range = member.split_once('∈')?.1;
    let count = letters.len().checked_sub(rules.len()).filter(|n| *n > 0)?;
    let mut rule = Vec::new();
    for (l, r) in letters[count..].iter().zip(rules) {
        let (a, b) = r.split_once('=')?;
        (name_of(a)? == *l).then(|| rule.push(b.trim().to_string()))?;
    }
    let parts: Vec<String> = split_outside(range, '×')?.iter().map(|a| tidy(&a.text)).collect();
    let scalar = |p: &[String]| p.iter().all(|t| matches!(t.as_str(), "[-∞,∞]" | "(-∞,∞)" | "ℝ"));
    let power = |n: usize| if n == 1 { "ℝ".to_string() } else { format!("ℝ^({n})") };
    let (from, to) = if parts.len() == 2 && (rules.len() == 1 && count == 1 || !scalar(&parts)) {
        (parts[0].clone(), parts[1].clone())
    } else if parts.len() == letters.len() && count == 1 && scalar(&parts[1..]) {
        // p ↦ (p(0), p(1))
        (parts[0].clone(), power(rules.len()))
    } else if parts.len() == letters.len() && scalar(&parts) {
        (power(count), power(rules.len()))
    } else {
        return None;
    };
    let rule = if let [one] = rule.as_slice() { one.clone() } else { format!("({})", rule.join(",")) };
    let own = rules.len() + count > 4;
    Some((name_of(name)?, Declared { from, to, vars: letters[..count].to_vec(), rule, own }))
}

/// 名前の付いていない括弧の微分 `(p+q)'` を、`@diff(t)(p+q)` に
pub(super) fn primes(text: &str, var: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    for k in 0..cs.len() {
        if cs[k] != '(' || k > 0 && (cs[k - 1].is_alphanumeric() || matches!(cs[k - 1], '}' | '\'' | '_' | '^')) {
            continue;
        }
        let Some(end) = matching(&cs, k) else { return text.into() };
        let order = cs[end + 1..].iter().take_while(|c| matches!(c, '\'' | '′')).count();
        if order > 0 {
            let part = |a: usize, b: usize| cs[a..b].iter().collect::<String>();
            let head = format!("@diff({}) ", written(var)).repeat(order);
            return primes(&format!("{}({head}{}){}", part(0, k), part(k, end + 1), part(end + 1 + order, cs.len())), var);
        }
    }
    text.into()
}

/// 一般の元（座標の文字 $c_0,c_1,\dots$ から）
pub(super) fn element(r: &Reader, kind: &Kind, coords: &[Poly]) -> Option<(Value, Option<u32>)> {
    let value = |shape, items| Some((Value { shape, items }, None));
    match kind {
        Kind::Tuple(1) => Some((Value::num(coords[0].clone()), None)),
        Kind::Tuple(n) => value(Shape::Vec(*n), coords.to_vec()),
        Kind::Matrix(1, 1) => Some((Value::num(coords[0].clone()), None)),
        Kind::Matrix(m, 1) => value(Shape::Vec(*m), coords.to_vec()),
        Kind::Matrix(m, n) => value(Shape::Mat(*m, *n), coords.to_vec()),
        Kind::Poly(t, _) => {
            let v = r.var(t);
            let mut sum = Poly::zero();
            let mut power = Poly::constant(Rat::ONE);
            for c in coords {
                sum = sum.add(&c.mul(&power)?)?;
                power = power.mul(&Poly::var(v))?;
            }
            Some((Value::num(sum), Some(v)))
        }
        Kind::Complex(k) => {
            let z = coords.chunks(2).map(|c| c[0].add(&c[1].mul(&Poly::var(UNIT))?)).collect::<Option<Vec<_>>>()?;
            element(r, k, &z)
        }
        _ => None,
    }
}

/// 元の座標（この空間の元でなければ None）
pub(super) fn coordinates(r: &Reader, kind: &Kind, v: &Value) -> Option<Vec<Poly>> {
    let n = kind.dim();
    if v.shape == Shape::Num && v.items[0].is_zero() {
        return Some(vec![Poly::zero(); n]);
    }
    if let Kind::Complex(k) = kind {
        let mut out = Vec::new();
        for p in placed(r, k, v)? {
            let parts = p.split(&|x| x == UNIT);
            out.push(parts.get(&Vec::new()).cloned().unwrap_or_default());
            out.push(parts.get(&vec![(UNIT, 1)]).cloned().unwrap_or_default());
        }
        return Some(out);
    }
    if v.is_complex() { None } else { placed(r, kind, v) }
}

/// 座標の並び（複素数のままのこともある）
fn placed(r: &Reader, kind: &Kind, v: &Value) -> Option<Vec<Poly>> {
    match (kind, v.shape) {
        (Kind::Tuple(m), Shape::Vec(k)) if *m == k => Some(v.items.clone()),
        (Kind::Tuple(1) | Kind::Matrix(1, 1), Shape::Num) => Some(v.items.clone()),
        (Kind::Matrix(a, b), Shape::Mat(c, d)) if (*a, *b) == (c, d) => Some(v.items.clone()),
        (Kind::Matrix(a, 1), Shape::Vec(k)) if *a == k => Some(v.items.clone()),
        (Kind::Poly(t, deg), Shape::Num) => {
            let t = r.var(t);
            let mut out = vec![Poly::zero(); deg + 1];
            for (m, p) in v.items[0].split(&|x| x == t) {
                let k = m.first().map_or(0, |x| x.1) as usize;
                *out.get_mut(k)? = p;
            }
            Some(out)
        }
        _ => None,
    }
}

/// 線型でない理由
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Fault {
    /// 反例つきで、線型でない
    Not(String),
    /// 決められない・読めない
    Unknown(String),
}

impl Fault {
    pub fn text(&self) -> String {
        match self {
            Fault::Not(t) => format!("線型写像ではありません: {t}"),
            Fault::Unknown(t) => t.clone(),
        }
    }
}

pub(super) struct Map {
    pub name: String,
    pub from: Space,
    pub to: Space,
    vars: Vec<String>,
    rule: String,
    result: OnceCell<Result<Linear, Fault>>,
}

/// 規則に `v` を入れた値
fn put(r: &Reader, vars: &[String], rule: &str, v: &Value, arg: Option<u32>) -> Result<Value, Halt> {
    let mut env = Env::new();
    if let [one] = vars {
        // 多項式の空間の変数 t（規則 p ↦ tp′ の t）
        if let Some(t) = arg {
            env.insert(r.name(t), Letter { value: Value::num(Poly::var(t)), arg: None });
        }
        env.insert(one.clone(), Letter { value: v.clone(), arg });
    } else {
        if v.items.len() != vars.len() {
            return Err(Halt::Cannot("引数の数がそろっていません".into()));
        }
        for (n, p) in vars.iter().zip(&v.items) {
            env.insert(n.clone(), Letter { value: Value::num(p.clone()), arg: None });
        }
    }
    r.text(rule, &env)
}

fn letters(n: usize) -> Vec<Poly> {
    (0..n as u32).map(|k| Poly::var(COORD + k)).collect()
}

/// 終域が商 V/U の規則 `v+U`・`[v]`・`@class(v,U)` の、代表の元 v
fn representative(w: &World, rule: &str, to: &Space) -> String {
    let t = rule.trim();
    if let Some(inner) = t.strip_prefix('[').and_then(|t| t.strip_suffix(']')).filter(|i| !i.contains(['[', ']'])) {
        return tidy(inner);
    }
    if let Some(args) = t.strip_prefix("@class").and_then(super::read::strip).and_then(|t| split_args(&t)) {
        return tidy(&args[0].text);
    }
    let parts = super::read::cuts(t, &['+', '-']);
    if let [head @ .., ('+', last)] = parts.as_slice() {
        if !head.is_empty() && w.space(last).ok().flatten().is_some_and(|s| Some(&s.span) == to.over.as_ref()) {
            return tidy(&t[..t.rfind('+').unwrap_or(t.len())]);
        }
    }
    t.to_string()
}

/// 値の形から決まる、終域
fn target(v: &Value) -> Kind {
    match v.shape {
        Shape::Num => Kind::Tuple(1),
        Shape::Vec(n) => Kind::Tuple(n),
        Shape::Mat(r, c) => Kind::Matrix(r, c),
    }
}

impl Map {
    pub fn read(w: &World, name: &str) -> Result<Option<Map>, String> {
        let declared = w.declared.get(name).cloned();
        let (vars, rule) = match &declared {
            Some(d) if !d.rule.is_empty() => (d.vars.clone(), d.rule.clone()),
            _ => match w.function(name) {
                Some((v, r)) => (v, r),
                None => return Ok(None),
            },
        };
        let made = |from, to| Map { name: name.into(), from, to, vars: vars.clone(), rule: rule.clone(), result: OnceCell::new() };
        if let Some(d) = &declared {
            let side = |t: &str| -> Result<Space, String> {
                let t = if matches!(t, "[-∞,∞]" | "(-∞,∞)") { "ℝ" } else { t };
                let s = w.space(t)?.ok_or_else(|| format!("{} を、空間として読めません", plain(t)))?;
                if s.shift.is_none() { Ok(s) } else { Err("写像の始域と終域は、部分空間か、商 V/U にしてください".into()) }
            };
            return match (side(&d.from), side(&d.to)) {
                (Ok(a), Ok(b)) => {
                    let rule = if b.over.is_some() { representative(w, &rule, &b) } else { rule.clone() };
                    Ok(Some(Map { rule, ..made(a, b) }))
                }
                // 数の区間の写像 f:[0,1]→ℝ は、空間の写像ではない
                (Err(e), _) | (_, Err(e)) => if d.spacey() { Err(e) } else { Ok(None) },
            };
        }
        let field = super::Field(None);
        let guess = |n: usize| -> Option<Map> {
            let r = Reader::new(w);
            r.size.set(Some(n));
            let kind = Kind::Tuple(n);
            let (v, arg) = element(&r, &kind, &letters(n))?;
            let out = put(&r, &vars, &rule, &v, arg);
            let to = match &out {
                Ok(v) => target(v),
                // 値の式が多項式でない写像: 成分の数だけ数える
                Err(Halt::Rough(_)) => match w.parse(&rule, &Env::new())? {
                    Expr::Tuple(v) => Kind::Tuple(v.len()),
                    Expr::Matrix { .. } => return None,
                    _ => Kind::Tuple(1),
                },
                Err(_) => return None,
            };
            let ok = out.is_err() || coordinates(&r, &to, out.as_ref().ok()?).is_some();
            ok.then(|| made(Space::whole(field, kind), Space::whole(field, to)))
        };
        if vars.len() > 1 {
            return Ok(guess(vars.len()));
        }
        Ok((1..=8).find_map(guess))
    }

    /// 値 $T(v)$
    pub fn value(&self, r: &Reader, v: Value) -> Result<Value, Halt> {
        let arg = if let Kind::Poly(t, _) = self.from.kind.shape() { Some(r.var(t)) } else { None };
        put(r, &self.vars, &self.rule, &v, arg)
    }

    pub fn arrow(&self) -> String {
        format!("{}: {} → {}", shown_name(&self.name), say::space_name(&self.from), say::space_name(&self.to))
    }

    /// 線型なら、標準の座標での行列。線型でなければ、その理由
    pub fn read_linear(&self, w: &World) -> &Result<Linear, Fault> {
        self.result.get_or_init(|| self.decide(w))
    }

    fn decide(&self, w: &World) -> Result<Linear, Fault> {
        let r = Reader::new(w);
        let unknown = |t: &str| Fault::Unknown(t.to_string());
        let n = self.from.kind.dim();
        r.size.set(Some(self.from.kind.side()));
        let Some((v, arg)) = element(&r, &self.from.kind, &letters(n)) else { return Err(unknown("この空間の写像は、まだ計算できません")) };
        let out = match put(&r, &self.vars, &self.rule, &v, arg) {
            Ok(v) => v,
            Err(Halt::Rough(why)) => return Err(self.by_numbers(w, &r).unwrap_or(Fault::Unknown(format!("線型かどうかを、式の計算では決められません（{why}）")))),
            Err(e) => return Err(Fault::Unknown(e.text())),
        };
        let field = if self.from.field.0.is_some() { self.from.field } else { self.to.field };
        let Some(c) = coordinates(&r, &self.to.kind, &out) else {
            return Err(Fault::Unknown(format!("値 {} が、終域 {} の元ではありません", say::value_text(&r, &out), say::space_name(&self.to))));
        };
        // 𝔽ₚ では x^p = x（𝔽₂ の x² + y は線型）
        let c: Vec<Poly> = c.iter().map(|p| say::reduced(p, field)).collect::<Option<_>>().ok_or_else(|| unknown("分母が 0 になる成分があるか、計算が大きすぎます"))?;
        self.well_defined(&r, &c, field)?;
        let mut a = vec![Rat::ZERO; c.len() * n];
        for (i, p) in c.iter().enumerate() {
            for (m, x) in &p.0 {
                if let Some(v) = m.iter().map(|v| v.0).find(|v| *v < COORD) {
                    return Err(Fault::Unknown(format!("{} が決まっていません（スライダーか定義の行を足してください）", crate::expand::screen_name(&r.name(v)))));
                }
                let x = field.reduce(*x).ok_or_else(|| unknown("分母が 0 になる成分があります"))?;
                if x.is_zero() {
                    continue;
                }
                match m.as_slice() {
                    [(v, 1)] => a[i * n + (v - COORD) as usize] = x,
                    _ if self.to.over.is_some() => return Err(unknown("商空間への写像で、代表の式が 1 次式でないものは、線型かどうかをまだ決められません")),
                    _ => return Err(self.counterexample(&r, &c, field)),
                }
            }
        }
        let l = Linear { field, from: self.from.kind.clone(), to: self.to.kind.clone(), matrix: Grid::new(c.len(), n, a) };
        // 始域・終域が部分空間なら、値が終域に入るか
        let image = self.from.span.image(&field, &l.matrix).ok_or_else(|| unknown(BIG))?;
        if !image.inside(&field, &self.to.span).ok_or_else(|| unknown(BIG))? {
            return Err(Fault::Unknown(format!("値が、終域 {} の外へ出ます", say::space_name(&self.to))));
        }
        Ok(l)
    }

    /// 商 V/N から出る写像の値が、代表の取り方で変わらないか: N の元 u を足した値との差が、（終域が商なら、その分母の）0 か
    fn well_defined(&self, r: &Reader, c: &[Poly], field: super::Field) -> Result<(), Fault> {
        let Some(over) = &self.from.over else { return Ok(()) };
        let big = || Fault::Unknown(BIG.into());
        let below = self.to.over.clone().unwrap_or_else(|| fieldnum::subspace::Span::zero(c.len()));
        for u in &over.basis {
            let moved = |p: &Poly| p.replace(&|v| if v >= COORD { Poly::var(v).add(&Poly::constant(u[(v - COORD) as usize])) } else { None });
            let gap: Vec<Poly> = c.iter().map(|p| say::reduced(&moved(p)?.sub(p)?, field)).collect::<Option<_>>().ok_or_else(big)?;
            // 0 か、分母の空間の元か（係数ごとに）
            let monomials: std::collections::BTreeSet<_> = gap.iter().flat_map(|p| p.0.keys().cloned()).collect();
            for m in &monomials {
                let row: Vec<Rat> = gap.iter().map(|p| p.0.get(m).copied().unwrap_or(Rat::ZERO)).collect();
                if below.has(&field, &row).ok_or_else(big)? {
                    continue;
                }
                // 値の違う代表の例
                let n = u.len();
                let at = |v: &[Rat]| -> Option<Vec<Rat>> { c.iter().map(|p| p.replace(&|x| (x >= COORD).then(|| Poly::constant(v[(x - COORD) as usize])))?.number().and_then(|x| field.reduce(x))).collect() };
                let show = |kind: &Kind, v: &[Rat]| element(r, kind, &v.iter().map(|x| Poly::constant(*x)).collect::<Vec<_>>()).map_or("?".into(), |v| say::value_text(r, &v.0));
                let starts = std::iter::once(vec![Rat::ZERO; n]).chain((0..n).map(|k| (0..n).map(|j| Rat::int(i128::from(j == k))).collect()));
                for v in starts {
                    let w: Option<Vec<Rat>> = v.iter().zip(u).map(|(a, b)| field.add(a, b)).collect();
                    if let (Some(x), Some(w)) = (at(&v), w) {
                        if let Some(y) = at(&w).filter(|y| *y != x) {
                            let k = &self.from.kind;
                            return Err(Fault::Unknown(format!("代表の取り方で値が変わるので、商空間からの写像になりません（{} と {} は同じ元を表すのに、値は {} と {}）", show(k, &v), show(k, &w), show(&self.to.kind, &x), show(&self.to.kind, &y))));
                        }
                    }
                }
                return Err(Fault::Unknown("代表の取り方で値が変わるので、商空間からの写像になりません".into()));
            }
        }
        Ok(())
    }

    /// 座標の多項式 `c` の写像が線型でない例を、小さい整数から
    fn counterexample(&self, r: &Reader, c: &[Poly], field: super::Field) -> Fault {
        let n = self.from.kind.dim();
        let at = |u: &[i128]| -> Option<Vec<Rat>> { c.iter().map(|p| p.replace(&|v| Some(Poly::constant(Rat::int(u[(v - COORD) as usize]))))?.number().and_then(|x| field.reduce(x))).collect() };
        let say = |f: &dyn Fn(&[Rat]) -> Option<(Value, Option<u32>)>, v: &[Rat]| f(v).map_or("?".into(), |v| say::value_text(r, &v.0));
        let from = |v: &[Rat]| element(r, &self.from.kind, &v.iter().map(|x| Poly::constant(*x)).collect::<Vec<_>>());
        let to = |v: &[Rat]| element(r, &self.to.kind, &v.iter().map(|x| Poly::constant(*x)).collect::<Vec<_>>());
        let t = shown_name(&self.name);
        let rats = |u: &[i128]| u.iter().map(|x| Rat::int(*x)).collect::<Vec<_>>();
        let zero = vec![0; n];
        let find = || -> Option<String> {
            let o = at(&zero)?;
            if o.iter().any(|x| !x.is_zero()) {
                return Some(format!("{t}(0) = {} で、0 になりません", say(&to, &o)));
            }
            // 1 つの成分が 1・−1・2 のもの、次に 2 つの成分
            let mut tries: Vec<Vec<i128>> = Vec::new();
            for i in 0..n {
                for k in [1, -1, 2] {
                    let mut u = zero.clone();
                    u[i] = k;
                    tries.push(u);
                }
            }
            for i in 0..n {
                for j in i + 1..n {
                    let mut u = zero.clone();
                    (u[i], u[j]) = (1, 1);
                    tries.push(u);
                }
            }
            for u in &tries {
                let twice = u.iter().map(|x| 2 * x).collect::<Vec<_>>();
                let (one, two) = (at(u)?, at(&twice)?);
                let want = one.iter().map(|x| field.add(x, x)).collect::<Option<Vec<_>>>()?;
                if want != two {
                    let u = say(&from, &rats(u));
                    return Some(format!("{t}(2u) = {}、2{t}(u) = {}（u = {u}）", say(&to, &two), say(&to, &want)));
                }
            }
            for u in &tries {
                for v in &tries {
                    let sum = u.iter().zip(v).map(|(a, b)| a + b).collect::<Vec<_>>();
                    let (a, b, s) = (at(u)?, at(v)?, at(&sum)?);
                    let want = a.iter().zip(&b).map(|(x, y)| field.add(x, y)).collect::<Option<Vec<_>>>()?;
                    if want != s {
                        return Some(format!("{t}(u + v) = {}、{t}(u) + {t}(v) = {}（u = {}、v = {}）", say(&to, &s), say(&to, &want), say(&from, &rats(u)), say(&from, &rats(v))));
                    }
                }
            }
            None
        };
        match find() {
            Some(t) => Fault::Not(t),
            // 𝔽_p では x^p = x なので、式の次数だけでは言えない
            None if field.0.is_some() => Fault::Unknown("線型かどうかを決められません（反例は見つかりません）".into()),
            None => Fault::Not("値が、座標の 1 次式ではありません".into()),
        }
    }

    /// 多項式でない規則（$|x|$・$\sin x$）の反例を、数を入れて探す。見つからなければ None（線型とは言わない）
    fn by_numbers(&self, w: &World, r: &Reader) -> Option<Fault> {
        let Kind::Tuple(n) = self.from.kind else { return None };
        let e = w.parse(&self.rule, &Env::new())?;
        let items = if let Expr::Tuple(v) = &e { v.clone() } else { vec![e] };
        let _ = r;
        if self.vars.len() != n {
            return None;
        }
        let at = |u: &[f64]| -> Option<Vec<f64>> {
            let mut params = w.params.clone();
            for (name, x) in self.vars.iter().zip(u) {
                params.insert(name.clone(), num_complex::Complex64::new(*x, 0.0));
            }
            let v: Vec<Expr> = items.iter().map(|e| crate::expand::isolated(|| crate::expand::expand(e, &params)).ok()).collect::<Option<_>>()?;
            crate::expand::numbers(&v, &params).filter(|v| v.iter().all(|x| x.is_finite()))
        };
        let t = shown_name(&self.name);
        let text = |v: &[f64]| { let v: Vec<String> = v.iter().map(|x| crate::equation::format_number(*x)).collect(); if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) } };
        let far = |a: &[f64], b: &[f64]| a.iter().zip(b).any(|(x, y)| (x - y).abs() > 1e-6 * (1.0 + x.abs() + y.abs()));
        if let Some(o) = at(&vec![0.0; n]).filter(|o| far(o, &vec![0.0; o.len()])) {
            return Some(Fault::Not(format!("{t}(0) = {} で、0 になりません", text(&o))));
        }
        for i in 0..n {
            for k in [1.0, -1.0, 2.0] {
                let u: Vec<f64> = (0..n).map(|j| if j == i { k } else { 0.0 }).collect();
                for c in [2.0, -1.0] {
                    let Some((a, b)) = at(&u).zip(at(&u.iter().map(|x| c * x).collect::<Vec<_>>())) else { continue };
                    let want: Vec<f64> = a.iter().map(|x| c * x).collect();
                    if far(&want, &b) {
                        let c = if c < 0.0 { "−".to_string() } else { "2".into() };
                        return Some(Fault::Not(format!("{t}({c}u) = {}、{c}{t}(u) = {}（u = {}）", text(&b), text(&want), text(&u))));
                    }
                }
            }
        }
        None
    }
}
