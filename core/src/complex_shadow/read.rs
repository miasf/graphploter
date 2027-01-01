//! 行の文から、実部 $p$ と虚部 $q$ の多項式の関係へ。
//!
//! 文字 1 つ $x_j$ を $p_j+iq_j$ と置き、四則・整数乗・共役・Re・Im・$\lvert\cdot\rvert$・$\lVert\cdot\rVert$ を多項式のまま計算する。
//! $\lvert u\rvert=\sqrt{u\bar u}$ は根号の印を持たせ、比べるときに両辺を 2 乗する（右辺の符号の条件も付ける）。
//! 結び方（∧・∨・¬・カンマ）は、「かつ」の組の和集合に開く。読めない形は、近い式で済ませずに理由を返す

use super::pol::*;
use super::project::{never_negative, simplified, Sys, R};
use crate::equation::coord_index;
use crate::eval::{Params, Program};
use crate::exact::algebraic::{of_term, QRad};
use crate::exact::num::rat_of_literal;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

pub(super) struct Reader<'a> {
    pub params: &'a Params,
    /// 複素数の文字
    pub vars: Vec<String>,
    /// 文字が実数（$q$ を置かない。[`super::swept`]）
    pub real: bool,
    /// 平方根で書けない数を丸めた
    pub rounded: std::cell::Cell<bool>,
    pub work: Work,
}

/// 式の値
#[derive(Clone)]
enum Val {
    /// (実部 + i 虚部) / (分母の実部 + i 虚部)
    Frac([Pol; 2], Option<[Pol; 2]>),
    /// 0 以上の実数の式の平方根
    Root(Pol),
    Tuple(Vec<Val>),
}

const LONG: &str = "式が長いので、時間内に計算できませんでした";
const ORDER: &str = "大小は、両辺がいつも実数の式だけ比べられます（|x|・Re x・Im x などで書いてください）";
const ROOTS: &str = "|x| や √ を含む式は、|x| ≤ a・|x| = |y|・|x|² + |y|² のように、2 乗すると多項式になる形だけを読めます";

impl From<Stop> for String {
    fn from(_: Stop) -> String {
        LONG.into()
    }
}

type Read<T> = Result<T, String>;

/// 2 つの条件の「かつ」
fn both(a: &[Sys], b: &[Sys]) -> Vec<Sys> {
    a.iter().flat_map(|x| b.iter().map(|y| x.iter().chain(y).cloned().collect::<Sys>())).filter(|s| simplified(s).is_some()).collect()
}

/// いちばん外のカンマで分ける
fn listed(src: &str) -> Vec<&str> {
    let (mut depth, mut from, mut out) = (0i32, 0, Vec::new());
    for (k, c) in src.char_indices() {
        match c {
            '(' | '[' | '{' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '}' | '⦄' | '⟧' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&src[from..k]);
                from = k + 1;
            }
            _ => {}
        }
    }
    out.push(&src[from..]);
    out
}

/// 組の実部・虚部 `Im (x,y)` を、1 つの引数 `Im((x,y))` に（解析器の Im は引数が 1 個）
fn paired(src: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some((k, _)) = rest.char_indices().find(|(k, _)| rest[*k..].starts_with("Im") || rest[*k..].starts_with("Re")) {
        let word = rest[..k].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
        let after = &rest[k + 2..];
        let inner = after.trim_start();
        let close = inner.starts_with('(').then(|| {
            let mut depth = 0;
            inner.char_indices().find_map(|(j, c)| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                (depth == 0).then_some(j)
            })
        });
        out.push_str(&rest[..k + 2]);
        match close.flatten().filter(|j| !word && listed(&inner[1..*j]).len() > 1) {
            Some(j) => {
                out.push_str(&format!("(({}))", paired(&inner[1..j])));
                rest = &inner[j + 1..];
            }
            None => rest = after,
        }
    }
    out + rest
}

/// 集合の点の文字の名前（名前の定義はたどる）
fn names_of(s: &SetE, depth: usize) -> Option<Vec<String>> {
    let name = |e: &Expr| if let Expr::Var(n) = e { Some(n.clone()) } else { None };
    match s {
        SetE::Builder { point: Expr::Tuple(v), .. } => v.iter().map(name).collect(),
        SetE::Builder { point, .. } => Some(vec![name(point)?]),
        SetE::Named(n) if depth < 8 => names_of(&crate::expand::set_def_written(n)?, depth + 1),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) => names_of(a, depth + 1).or_else(|| names_of(b, depth + 1)),
        _ => None,
    }
}

/// 行の関係と、複素数の文字。`vars` が空なら、式から決める
pub(super) fn relation(src: &str, vars: &[String], params: &Params) -> Read<(Formula, Vec<String>)> {
    // 名前を付けた集合 A = ⦃…⦄ は、右辺
    let src = src.split_once('=').filter(|(l, r)| r.trim_start().starts_with('⦃') && !l.contains(['<', '>', '(', '⦃'])).map_or(src, |(_, r)| r);
    let names = crate::expand::names();
    let parts = listed(src)
        .into_iter()
        .map(|t| crate::views::complex_sets::written(|| crate::parser::parse_formula(paired(t.trim()).as_str(), &names)).map_err(|e| e.to_string()))
        .collect::<Read<Vec<Formula>>>()?;
    let mut f = if parts.len() == 1 { parts.into_iter().next().unwrap_or(Formula::True) } else { Formula::And(parts) };
    let mut vars = vars.to_vec();
    if let Formula::Set(s) = &f {
        if vars.is_empty() {
            vars = names_of(s, 0).ok_or("集合の点の文字を読めません（{(x, y) ∈ ℂ² ∣ …} の形で書いてください）")?;
        }
        let point = if let [v] = &vars[..] { Expr::Var(v.clone()) } else { Expr::Tuple(vars.iter().cloned().map(Expr::Var).collect()) };
        f = Formula::In(point, s.clone());
    }
    if vars.is_empty() {
        f.collect_vars(&mut vars);
        vars.retain(|v| !params.contains_key(v) && !crate::expand::is_defined(v));
        // x, y, z, w, … の順。ほかの文字は、その後ろに名前の順で
        vars.sort_by_key(|v| (coord_index(v).unwrap_or(usize::MAX), v.clone()));
    }
    if vars.is_empty() {
        return Err("複素数の文字がありません".into());
    }
    if let Some(v) = vars.iter().enumerate().find(|(k, v)| vars[..*k].contains(v)).map(|(_, v)| v) {
        return Err(format!("文字 {v} が 2 回あります"));
    }
    Ok((f, vars))
}

impl Reader<'_> {
    fn n(&self) -> usize {
        if self.real { self.vars.len() } else { 2 * self.vars.len() }
    }

    fn real(&self, k: K) -> Val {
        Val::Frac([Pol::constant(self.n(), k), Pol::zero(self.n())], None)
    }

    /// 数の式の、平方根の数としての値（書けなければ、丸めた値）
    pub fn number(&self, e: &Expr) -> Read<K> {
        match self.value(e, 0)? {
            Val::Frac([a, b], None) if b.is_zero() => a.as_constant().ok_or_else(|| "数で書いてください".into()),
            Val::Root(p) => p.as_constant().and_then(|k| self.root(&k)).ok_or_else(|| "数で書いてください".into()),
            _ => Err("実数で書いてください".into()),
        }
    }

    /// 0 以上の数の平方根
    fn root(&self, k: &K) -> Option<K> {
        if let Some(s) = k.as_rational().and_then(|q| QRad::sqrt_rational(&q)) {
            return Some(s);
        }
        self.rounded.set(true);
        rat_of_literal(k.approx().sqrt()).map(rat)
    }

    /// 文字の無い式の値を、ちょうど平方根の数で書ければ
    fn exact(&self, e: &Expr) -> Option<K> {
        of_term(&crate::exact::term_of(e, self.params)?)
    }

    fn uses(&self, e: &Expr) -> bool {
        self.vars.iter().any(|v| e.uses_var(v))
    }

    fn value(&self, e: &Expr, depth: usize) -> Read<Val> {
        if depth > 200 {
            return Err(LONG.into());
        }
        let n = self.n();
        let go = |e: &Expr| self.value(e, depth + 1);
        if let Expr::Num(v) = e {
            return Ok(self.real(rat(rat_of_literal(*v).ok_or("有限の数ではありません")?)));
        }
        if let Expr::Var(v) = e {
            if let Some(k) = self.vars.iter().position(|x| x == v) {
                let im = if self.real { Pol::zero(n) } else { Pol::var(n, self.vars.len() + k) };
                return Ok(Val::Frac([Pol::var(n, k), im], None));
            }
        }
        let fixed = !self.uses(e);
        if fixed && !matches!(e, Expr::Tuple(_)) && !crate::parser::uses_i(e) {
            let mut used = Vec::new();
            e.collect_vars(&mut used);
            used.retain(|v| self.params.contains_key(v));
            crate::expand::note_params(&used);
            if let Some(k) = self.exact(e) {
                return Ok(self.real(k));
            }
        }
        match e {
            Expr::Const(Constant::I) => return Ok(Val::Frac([Pol::zero(n), Pol::constant(n, int(1))], None)),
            Expr::Neg(a) => return self.times(&self.real(int(-1)), &go(a)?),
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => return self.plus(&go(a)?, &go(b)?),
                BinOp::Sub => return self.plus(&go(a)?, &self.times(&self.real(int(-1)), &go(b)?)?),
                BinOp::Mul => return self.times(&go(a)?, &go(b)?),
                BinOp::Div => {
                    let b = self.inverse(&go(b)?)?;
                    return self.times(&go(a)?, &b);
                }
                BinOp::Pow if self.uses(a) || crate::parser::uses_i(a) => {
                    if let Some(k) = self.exact(b).and_then(|k| k.as_rational()) {
                        if let Some(k) = crate::exact::num::as_int(&k) {
                            let k = i64::try_from(&k).map_err(|_| LONG)?;
                            return self.power(&go(a)?, k);
                        }
                        if k == crate::exact::num::Rat::ONE / crate::exact::num::Rat::from(2) {
                            return self.sqrt(&go(a)?);
                        }
                    }
                    return Err("指数は、整数だけ読めます".into());
                }
                BinOp::Pow => {}
            },
            Expr::Tuple(v) => return Ok(Val::Tuple(v.iter().map(go).collect::<Read<_>>()?)),
            Expr::Matrix { rows, cols, items } if *rows == 1 || *cols == 1 => return Ok(Val::Tuple(items.iter().map(go).collect::<Read<_>>()?)),
            Expr::Op { op, args } if op == "norm" && args.len() == 1 => {
                let v = go(&args[0])?;
                return self.norm(&v);
            }
            Expr::Call(f @ (Func::Re | Func::Im | Func::Conj | Func::Abs | Func::Sqrt), args) => {
                let v = if let [a] = &args[..] { go(a)? } else { Val::Tuple(args.iter().map(go).collect::<Read<_>>()?) };
                return match f {
                    Func::Abs => self.norm(&v),
                    Func::Sqrt => self.sqrt(&v),
                    f => self.part(*f, &v),
                };
            }
            _ => {}
        }
        if let Some(v) = if let Expr::Var(v) = e { self.params.get(v) } else { None } {
            let k = |v: f64| rat_of_literal(v).map(|q| Pol::constant(n, rat(q))).ok_or("スライダーの値が有限の数ではありません");
            return Ok(Val::Frac([k(v.re)?, k(v.im)?], None));
        }
        if fixed {
            // 平方根の数でない定数（π・sin 1 など）は、値で
            let used = Program::compile_with(e, &[], self.params)?;
            let mut out = [num_complex::Complex64::default()];
            used.eval_batch(&[], &mut out);
            let near = |v: f64| rat_of_literal(v).map(rat).ok_or("値が有限の数になりません");
            self.rounded.set(true);
            return Ok(Val::Frac([Pol::constant(n, near(out[0].re)?), Pol::constant(n, near(out[0].im)?)], None));
        }
        let open = crate::expand::expand(e, self.params)?;
        if open == *e {
            return Err("射影を調べられるのは、x・y などの多項式（共役・Re・Im・|x| を含む）の関係式だけです".into());
        }
        go(&open)
    }

    fn plus(&self, a: &Val, b: &Val) -> Read<Val> {
        let w = &self.work;
        Ok(match (a, b) {
            (Val::Frac(x, None), Val::Frac(y, None)) => Val::Frac([x[0].add(&y[0]), x[1].add(&y[1])], None),
            (Val::Frac(x, d), Val::Frac(y, e)) => {
                let one = [Pol::constant(self.n(), int(1)), Pol::zero(self.n())];
                let (d, e) = (d.as_ref().unwrap_or(&one), e.as_ref().unwrap_or(&one));
                if d == e {
                    return Ok(Val::Frac([x[0].add(&y[0]), x[1].add(&y[1])], Some(d.clone())));
                }
                let (p, q) = (mul(x, e, w)?, mul(y, d, w)?);
                Val::Frac([p[0].add(&q[0]), p[1].add(&q[1])], Some(mul(d, e, w)?))
            }
            (Val::Tuple(x), Val::Tuple(y)) if x.len() == y.len() => Val::Tuple(x.iter().zip(y).map(|(a, b)| self.plus(a, b)).collect::<Read<_>>()?),
            (Val::Root(p), v) | (v, Val::Root(p)) => {
                let k = p.as_constant().and_then(|k| self.root(&k));
                match (k, v) {
                    (Some(k), v) => self.plus(&self.real(k), v)?,
                    (None, Val::Frac([a, b], None)) if a.is_zero() && b.is_zero() => Val::Root(p.clone()),
                    // |x| + |x| = 2|x|
                    (None, Val::Root(q)) if p == q => Val::Root(p.scale(&int(4))),
                    _ => return Err(ROOTS.into()),
                }
            }
            _ => return Err("組と数は足せません".into()),
        })
    }

    fn times(&self, a: &Val, b: &Val) -> Read<Val> {
        let w = &self.work;
        Ok(match (a, b) {
            (Val::Frac(x, d), Val::Frac(y, e)) => Val::Frac(
                mul(x, y, w)?,
                match (d, e) {
                    (None, None) => None,
                    (Some(d), Some(e)) => Some(mul(d, e, w)?),
                    (d, e) => d.clone().or_else(|| e.clone()),
                },
            ),
            (Val::Root(p), Val::Root(q)) if p == q => Val::Frac([p.clone(), Pol::zero(self.n())], None),
            (Val::Root(p), Val::Root(q)) => Val::Root(p.mul(q, w)?),
            (Val::Root(p), v) | (v, Val::Root(p)) => match (p.as_constant().and_then(|k| self.root(&k)), v) {
                (Some(k), v) => self.times(&self.real(k), v)?,
                // 0 以上の式なら、根号の中へ
                (None, Val::Frac([a, b], None)) if b.is_zero() && never_negative(a) => Val::Root(p.mul(&a.mul(a, w)?, w)?),
                (None, Val::Tuple(v)) => {
                    let root = Val::Root(p.clone());
                    Val::Tuple(v.iter().map(|v| self.times(&root, v)).collect::<Read<_>>()?)
                }
                _ => return Err(ROOTS.into()),
            },
            (Val::Tuple(v), s) | (s, Val::Tuple(v)) if !matches!(s, Val::Tuple(_)) => Val::Tuple(v.iter().map(|v| self.times(s, v)).collect::<Read<_>>()?),
            _ => return Err("組どうしの積は読めません".into()),
        })
    }

    fn inverse(&self, v: &Val) -> Read<Val> {
        let one = || [Pol::constant(self.n(), int(1)), Pol::zero(self.n())];
        match v {
            Val::Frac([a, b], None) => {
                if a.is_zero() && b.is_zero() {
                    return Err("0 で割っています".into());
                }
                if let (Some(x), Some(y)) = (a.as_constant(), b.as_constant()) {
                    let d = x.mul(&x).add(&y.mul(&y));
                    return Ok(Val::Frac([Pol::constant(self.n(), div(&x, &d)), Pol::constant(self.n(), div(&y.neg(), &d))], None));
                }
                Ok(Val::Frac(one(), Some([a.clone(), b.clone()])))
            }
            Val::Frac(x, Some(d)) => Ok(Val::Frac(d.clone(), Some(x.clone()))),
            Val::Root(p) => match p.as_constant().and_then(|k| self.root(&k)).filter(|k| !k.is_zero()) {
                Some(k) => Ok(self.real(div(&int(1), &k))),
                None => Err(ROOTS.into()),
            },
            Val::Tuple(_) => Err("組では割れません".into()),
        }
    }

    fn power(&self, v: &Val, k: i64) -> Read<Val> {
        if k < 0 {
            return self.power(&self.inverse(v)?, -k);
        }
        if let (Val::Root(p), 0) = (v, k % 2) {
            return Ok(Val::Frac([p.pow((k / 2) as u32, &self.work)?, Pol::zero(self.n())], None));
        }
        let mut out = self.real(int(1));
        // 繰り返し 2 乗（$z^{10^6}$ を 100 万回の掛け算にしない）
        let (mut base, mut left) = (v.clone(), k);
        while left > 0 {
            if left & 1 == 1 {
                out = self.times(&out, &base)?;
            }
            left >>= 1;
            if left > 0 {
                base = self.times(&base, &base)?;
            }
        }
        Ok(out)
    }

    fn part(&self, f: Func, v: &Val) -> Read<Val> {
        Ok(match v {
            Val::Tuple(v) => Val::Tuple(v.iter().map(|v| self.part(f, v)).collect::<Read<_>>()?),
            Val::Root(p) => if f == Func::Im { self.real(zero()) } else { Val::Root(p.clone()) },
            Val::Frac([a, b], None) => match f {
                Func::Re => Val::Frac([a.clone(), Pol::zero(self.n())], None),
                Func::Im => Val::Frac([b.clone(), Pol::zero(self.n())], None),
                _ => Val::Frac([a.clone(), b.neg()], None),
            },
            Val::Frac(x, Some(d)) => {
                // 分母を実数にして
                let c = [d[0].clone(), d[1].neg()];
                let den = Some([mul(d, &c, &self.work)?[0].clone(), Pol::zero(self.n())]);
                let [a, b] = mul(x, &c, &self.work)?;
                match f {
                    Func::Re => Val::Frac([a, Pol::zero(self.n())], den),
                    Func::Im => Val::Frac([b, Pol::zero(self.n())], den),
                    _ => Val::Frac([a, b.neg()], den),
                }
            }
        })
    }

    /// $\lvert v\rvert^2$（組なら成分の和）
    fn square(&self, v: &Val) -> Read<Pol> {
        let w = &self.work;
        match v {
            Val::Frac([a, b], None) => Ok(a.mul(a, w)?.add(&b.mul(b, w)?)),
            Val::Root(p) => Ok(p.clone()),
            Val::Tuple(v) => v.iter().try_fold(Pol::zero(self.n()), |s, v| Ok(s.add(&self.square(v)?))),
            Val::Frac(_, Some(_)) => Err("分母に文字のある式の絶対値は、まだ読めません".into()),
        }
    }

    fn norm(&self, v: &Val) -> Read<Val> {
        // 実数の数なら、そのまま
        if let Val::Frac([a, b], None) = v {
            if let (Some(k), true) = (a.as_constant(), b.is_zero()) {
                return Ok(self.real(if k.sign() < 0 { k.neg() } else { k }));
            }
        }
        Ok(Val::Root(self.square(v)?))
    }

    fn sqrt(&self, v: &Val) -> Read<Val> {
        match v {
            Val::Frac([a, b], None) if b.is_zero() && never_negative(a) => Ok(Val::Root(a.clone())),
            _ => Err(ROOTS.into()),
        }
    }

    /// 論理式を、「かつ」の組の和集合に
    pub fn formula(&self, f: &Formula, not: bool, depth: usize) -> Read<Vec<Sys>> {
        if depth > 60 {
            return Err(LONG.into());
        }
        let go = |f: &Formula, not: bool| self.formula(f, not, depth + 1);
        let all = |v: Vec<Vec<Sys>>| v.iter().fold(vec![Vec::new()], |a, b| both(&a, b));
        let yes = |b: bool| if b { vec![Vec::new()] } else { Vec::new() };
        Ok(match f {
            Formula::True => yes(!not),
            Formula::False => yes(not),
            Formula::Not(a) => go(a, !not)?,
            Formula::And(v) | Formula::Or(v) => {
                let each = v.iter().map(|g| go(g, not)).collect::<Read<Vec<_>>>()?;
                if matches!(f, Formula::And(_)) != not { all(each) } else { each.concat() }
            }
            Formula::Nand(a, b) => go(&Formula::And(vec![(**a).clone(), (**b).clone()]), !not)?,
            Formula::Nor(a, b) => go(&Formula::Or(vec![(**a).clone(), (**b).clone()]), !not)?,
            Formula::Implies(a, b) => go(&Formula::Or(vec![Formula::Not(a.clone()), (**b).clone()]), not)?,
            Formula::Xor(a, b) | Formula::Iff(a, b) => {
                let same = matches!(f, Formula::Iff(..)) != not;
                [both(&go(a, false)?, &go(b, !same)?), both(&go(a, true)?, &go(b, same)?)].concat()
            }
            Formula::Ne(a, b) => self.compare(&self.value(a, 0)?, &self.value(b, 0)?, Rel::Eq, !not)?,
            // 積 = 0 は、因子のどれかが 0（分母のある式は、0 の所と値の無い所を分けられないので開かない）
            Formula::Chain(c) if self.product(c).is_some() => {
                let parts = self.product(c).unwrap_or_default().into_iter().map(|e| Formula::Chain(crate::parser::Chain { exprs: vec![e, Expr::Num(0.0)], ..c.clone() })).collect();
                go(&Formula::Or(parts), not)?
            }
            Formula::Chain(c) => {
                let v = c.exprs.iter().map(|e| self.value(e, 0)).collect::<Read<Vec<_>>>()?;
                let each = c.rels.iter().enumerate().map(|(k, r)| self.compare(&v[k], &v[k + 1], *r, not)).collect::<Read<Vec<_>>>()?;
                if not { each.concat() } else { all(each) }
            }
            Formula::In(p, s) => self.member(p, s, not, depth)?,
            Formula::Set(_) => return Err("集合だけの条件は読めません（(x, y) ∈ A の形で書いてください）".into()),
            Formula::Big { .. } | Formula::Quant { .. } => return Err("∃・∀・⋃・⋂ を含む関係式の射影は、まだ調べられません".into()),
        })
    }

    /// $uv=0$・$0=u^2v$ の因子
    fn product(&self, c: &crate::parser::Chain) -> Option<Vec<Expr>> {
        fn split(e: &Expr, out: &mut Vec<Expr>) {
            match e {
                Expr::Bin(BinOp::Mul, a, b) => {
                    split(a, out);
                    split(b, out);
                }
                Expr::Neg(a) => split(a, out),
                Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k >= 1.0 && k.fract() == 0.0) => split(a, out),
                e => out.push(e.clone()),
            }
        }
        let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
        let e = match (&c.exprs[..], &c.rels[..]) {
            ([e, z], [Rel::Eq]) | ([z, e], [Rel::Eq]) if zero(z) => e,
            _ => return None,
        };
        let mut out = Vec::new();
        split(e, &mut out);
        let plain = |e: &Expr| matches!(self.value(e, 0), Ok(Val::Frac(_, None) | Val::Root(_)));
        (out.len() > 1 && out.iter().all(plain)).then_some(out)
    }

    fn member(&self, p: &Expr, s: &SetE, not: bool, depth: usize) -> Read<Vec<Sys>> {
        let is = |s: &SetE| Formula::In(p.clone(), s.clone());
        let go = |f: Formula| self.formula(&f, not, depth + 1);
        let cannot = || "この集合は、射影の計算ではまだ読めません（ℂ・ℝ・区間・有限集合・{(x, y) ∣ …} を読めます）".to_string();
        match s {
            SetE::Empty => go(Formula::False),
            SetE::Numbers('ℂ') => go(Formula::True),
            SetE::Numbers('ℝ') => {
                let v = self.part(Func::Im, &self.value(p, 0)?)?;
                self.compare(&v, &self.real(zero()), Rel::Eq, not)
            }
            SetE::Named(n) => go(is(&crate::expand::set_def_written(n).ok_or_else(cannot)?)),
            SetE::Union(a, b) => go(Formula::Or(vec![is(a), is(b)])),
            SetE::Inter(a, b) => go(Formula::And(vec![is(a), is(b)])),
            SetE::Diff(a, b) => go(Formula::And(vec![is(a), Formula::Not(Box::new(is(b)))])),
            SetE::Finite(v) => go(Formula::Or(v.iter().map(|e| Formula::Not(Box::new(Formula::Ne(p.clone(), e.clone())))).collect())),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let end = |a: &Expr, b: &Expr, open: bool| Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![if open { Rel::Lt } else { Rel::Le }], pos: vec![0; 2] });
                let mut all = vec![is(&SetE::Numbers('ℝ'))];
                let part = Expr::Call(Func::Re, vec![p.clone()]);
                all.extend((lo.infinity_sign() != Some(-1)).then(|| end(lo, &part, *lo_open)));
                all.extend((hi.infinity_sign() != Some(1)).then(|| end(&part, hi, *hi_open)));
                go(Formula::And(all))
            }
            SetE::Product(sets) => {
                let Expr::Tuple(items) = p else { return Err(cannot()) };
                if items.len() != sets.len() {
                    return Err(format!("文字が {} 個、集合の成分が {} 個で合いません", items.len(), sets.len()));
                }
                go(Formula::And(items.iter().zip(sets).map(|(e, s)| Formula::In(e.clone(), s.clone())).collect()))
            }
            SetE::Builder { point, cond } => {
                let (names, items) = match (point, p) {
                    (Expr::Tuple(n), Expr::Tuple(i)) if n.len() == i.len() => (n.clone(), i.clone()),
                    (Expr::Var(_), Expr::Tuple(_)) | (Expr::Tuple(_), _) => return Err("点の成分の数が、集合と合いません".into()),
                    (n, p) => (vec![n.clone()], vec![p.clone()]),
                };
                let names = names.iter().map(|e| if let Expr::Var(n) = e { Some(n.clone()) } else { None }).collect::<Option<Vec<String>>>().ok_or_else(cannot)?;
                go(crate::logic::substitute(cond, &|n: &str| names.iter().position(|m| m == n).map(|k| items[k].clone())))
            }
            _ => Err(cannot()),
        }
    }

    /// a rel b（`not` なら、その否定）
    fn compare(&self, a: &Val, b: &Val, rel: Rel, not: bool) -> Read<Vec<Sys>> {
        let w = &self.work;
        let (a, b, r) = match (rel, not) {
            (Rel::Eq, false) => (a, b, R::Eq),
            (Rel::Eq, true) => (a, b, R::Ne),
            (Rel::Lt, false) | (Rel::Ge, true) => (a, b, R::Lt),
            (Rel::Le, false) | (Rel::Gt, true) => (a, b, R::Le),
            (Rel::Gt, false) | (Rel::Le, true) => (b, a, R::Lt),
            (Rel::Ge, false) | (Rel::Lt, true) => (b, a, R::Le),
        };
        if let (Val::Tuple(x), Val::Tuple(y)) = (a, b) {
            if x.len() != y.len() || !matches!(r, R::Eq | R::Ne) {
                return Err("成分の数の違う組・組の大小は比べられません".into());
            }
            let each = x.iter().zip(y).map(|(x, y)| self.compare(x, y, Rel::Eq, r == R::Ne)).collect::<Read<Vec<_>>>()?;
            return Ok(if r == R::Ne { each.concat() } else { each.iter().fold(vec![Vec::new()], |a, b| both(&a, b)) });
        }
        let pair = |a: &Pol, b: &Pol, r: R| vec![vec![(a.sub(b), r)]];
        // 数の √ は、数にする
        let plain = |v: &Val| match v {
            Val::Root(p) => p.as_constant().and_then(|k| self.root(&k)).map_or_else(|| v.clone(), |k| self.real(k)),
            v => v.clone(),
        };
        let real = |v: &Val| match v {
            Val::Frac([a, b], None) if b.is_zero() => Ok(a.clone()),
            Val::Frac(_, None) => Err(ORDER.to_string()),
            _ => Err(ROOTS.to_string()),
        };
        match (&plain(a), &plain(b)) {
            (Val::Root(p), Val::Root(q)) => Ok(pair(p, q, r)),
            (Val::Root(p), v) | (v, Val::Root(p)) if matches!(r, R::Eq | R::Ne) => {
                let Val::Frac([b, im], None) = v else { return Err(ROOTS.into()) };
                let mut sys = vec![(p.sub(&b.mul(b, w)?), r)];
                if r == R::Eq {
                    sys.extend([(b.neg(), R::Le), (im.clone(), R::Eq)]);
                    return Ok(vec![sys]);
                }
                Ok(vec![sys, vec![(b.clone(), R::Lt)], vec![(im.clone(), R::Ne)]])
            }
            // √p ≤ b
            (Val::Root(p), v) => {
                let b = real(v)?;
                Ok(vec![vec![(p.sub(&b.mul(&b, w)?), r), (b.neg(), r)]])
            }
            // a ≤ √p
            (v, Val::Root(p)) => {
                let a = real(v)?;
                Ok(vec![vec![(a.clone(), R::Lt)], vec![(a.mul(&a, w)?.sub(p), r)]])
            }
            (Val::Frac(x, d), Val::Frac(y, e)) => {
                let one = [Pol::constant(self.n(), int(1)), Pol::zero(self.n())];
                let dens = [d, e].map(|d| d.clone().unwrap_or_else(|| one.clone()));
                let (p, q) = (mul(x, &dens[1], w)?, mul(y, &dens[0], w)?);
                let top = [p[0].sub(&q[0]), p[1].sub(&q[1])];
                let den = mul(&dens[0], &dens[1], w)?;
                let size = den[0].mul(&den[0], w)?.add(&den[1].mul(&den[1], w)?);
                let mut parts = match r {
                    R::Eq => vec![vec![(top[0].clone(), R::Eq), (top[1].clone(), R::Eq)]],
                    R::Ne => vec![vec![(top[0].clone(), R::Ne)], vec![(top[1].clone(), R::Ne)]],
                    _ => {
                        let flat = |v: &[Pol; 2], d: &[Pol; 2]| -> Read<bool> { Ok(mul(v, &[d[0].clone(), d[1].neg()], w)?[1].is_zero()) };
                        if !flat(x, &dens[0])? || !flat(y, &dens[1])? {
                            return Err(ORDER.into());
                        }
                        vec![vec![(mul(&top, &[den[0].clone(), den[1].neg()], w)?[0].clone(), r)]]
                    }
                };
                if size.as_constant().is_none() && !(r == R::Eq && self.apart(&top, &size)) {
                    parts.iter_mut().for_each(|s| s.push((size.neg(), R::Lt)));
                }
                Ok(parts)
            }
            _ => Err("組と数は比べられません".into()),
        }
    }

    /// 分母が 0 の所では、分子が 0 でないか（$y=1/x$ の $xy=1$）。分母が文字 1 つのべきのときだけ見る
    fn apart(&self, top: &[Pol; 2], size: &Pol) -> bool {
        let m = self.vars.len();
        let on: Vec<usize> = (0..m).filter(|k| size.uses(*k) || size.uses(m + k)).collect();
        let [k] = on[..] else { return false };
        let at = |p: &Pol| p.at(k, &zero()).at(m + k, &zero());
        // |x|² の正の数倍のべきか
        let Ok(unit) = (|| {
            let (p, q) = (Pol::var(self.n(), k), Pol::var(self.n(), m + k));
            let r = p.mul(&p, &self.work)?.add(&q.mul(&q, &self.work)?);
            r.pow((size.deg_in(k) / 2) as u32, &self.work)
        })() else { return false };
        let Some(lead) = size.t.values().next_back() else { return false };
        unit.scale(lead) == *size && top.iter().any(|p| at(p).as_constant().is_some_and(|c| !c.is_zero()))
    }
}

/// 複素数の積
fn mul(a: &[Pol; 2], b: &[Pol; 2], w: &Work) -> Result<[Pol; 2], Stop> {
    Ok([a[0].mul(&b[0], w)?.sub(&a[1].mul(&b[1], w)?), a[0].mul(&b[1], w)?.add(&a[1].mul(&b[0], w)?)])
}
