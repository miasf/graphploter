//! 番号の付いた式の値。基底 $e_i$・構造定数 $C^k_{ij}$・$\delta$・和 $\sum_k$ の所だけをここで計算し、残り（関数・根号・スライダー）は
//! 今までの厳密値の道（[`Converter`]）に渡す。値は、数か、積の表の元（基底ごとの係数）

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::table::{Element, Table};
use super::text::{self, DELTA, SIGN};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::term::{add, div, mul, neg, pow, sub, Term};
use crate::exact::{self, num};
use crate::parser::{BinOp, Constant, Expr, Formula};

/// 番号の文字の、今の番号
pub(super) type Env = Vec<(String, i64)>;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Value {
    Number(Term),
    Element(Element),
}

/// 値が出ないわけ
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Halt {
    Say(String),
    /// 番号が、書いてある範囲の外（まだ決めていない所と同じく、0 とは言わない）
    Outside(String),
    Late,
}

impl Halt {
    pub fn text(&self) -> String {
        match self {
            Halt::Say(s) | Halt::Outside(s) => text::restored(s),
            Halt::Late => "時間の中で計算し終わりませんでした".into(),
        }
    }
}

pub(super) type Got<T> = Result<T, Halt>;

pub(super) fn say<T>(s: impl Into<String>) -> Got<T> {
    Err(Halt::Say(s.into()))
}

/// 計算に使う一覧の行
pub(super) struct Sheet {
    pub params: Params,
    /// 解析器に渡す名前
    pub names: Vec<String>,
    /// 計算できる普通の行（スライダーで決めた数 `s=…`）の定義の表
    pub defs: Rc<crate::expand::Defs>,
    /// 番号の動く範囲（始めと終わり）
    pub range: (i64, i64),
    /// 基底の元の番号の並び（$e_i$ は 1 個ずつ、$E_{ij}$ は 2 個ずつ）
    pub labels: Vec<Vec<i64>>,
    /// 基底の文字と、1 文字の元 $e$（$e^2=s$。番号の代わりに名前で書く）
    pub letter: Option<String>,
    /// 積の表。まだ無ければ None（表を作る途中）
    pub table: Option<Rc<Table>>,
    /// 表が括弧積 $[x,y]$ のものか（並べて書いた積は決まっていない）
    pub bracket: bool,
    /// 係数の表 `{pzC}`: 番号 → 値。書いていない番号は未定
    pub constants: BTreeMap<String, BTreeMap<[i64; 3], Term>>,
    /// 式で決めた係数 $C^k_{ij}=\dots$: 3 つの番号の文字と、中身
    pub rules: BTreeMap<String, ([String; 3], Expr)>,
    /// ベクトル・行列の成分 `{pzu}_(j)`・`{pzR}_(a,i)`: 大きさと、行優先の成分（番号は 1 から）
    pub arrays: BTreeMap<String, (Vec<usize>, Vec<Term>)>,
    /// 名前を付けた元 $x=2e_1+e_2$
    pub elements: BTreeMap<String, Expr>,
    pub busy: RefCell<Vec<String>>,
    /// 場合分けの条件などで、スライダーの今の値を使ったか（答えは、今の値でだけ正しい）
    pub fixed: std::cell::Cell<bool>,
}

fn e_uses(e: &Expr, params: &Params) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().any(|v| params.contains_key(v))
}

fn listed(e: &Expr) -> Vec<Expr> {
    if let Expr::Tuple(v) = e { v.clone() } else { vec![e.clone()] }
}

pub(super) fn tidy(t: Term) -> Term {
    exact::commands::expand(&t)
}

impl Sheet {
    /// 番号の範囲だけを決めた、空の一覧
    pub fn empty(params: &Params, defs: Rc<crate::expand::Defs>, range: (i64, i64)) -> Sheet {
        Sheet {
            params: params.clone(),
            names: vec![text::head("basis"), DELTA.into(), SIGN.into()],
            defs,
            range,
            labels: Vec::new(),
            letter: None,
            table: None,
            bracket: false,
            constants: BTreeMap::new(),
            rules: BTreeMap::new(),
            arrays: BTreeMap::new(),
            elements: BTreeMap::new(),
            busy: RefCell::default(),
            fixed: std::cell::Cell::new(false),
        }
    }

    /// 式を読む（番号の名前は、もうそろえてある）
    pub fn parse(&self, text: &str) -> Got<Expr> {
        crate::parser::parse_with(text, &self.names).map_err(|e| Halt::Say(e.to_string()))
    }

    /// ここで計算する節か
    fn ours(&self, e: &Expr) -> bool {
        match e {
            Expr::Index { name, .. } => name == DELTA || name.starts_with("pz"),
            Expr::Var(v) => self.elements.contains_key(v) || self.letter.as_ref() == Some(v),
            Expr::Const(Constant::E) => self.letter.as_deref() == Some("e"),
            Expr::Op { op, args } if op == "sumset" => args.iter().any(|a| self.touches(a)),
            Expr::List(v, _) if v.len() == 2 => v.iter().any(|a| self.touches(a)),
            Expr::Binder { op, body, .. } if op == "sum" => self.touches(body),
            _ => false,
        }
    }

    pub fn touches(&self, e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|n| {
            if found.get() || self.ours(n) {
                found.set(true);
                return Some(n.clone());
            }
            None
        });
        found.get()
    }

    /// 番号
    pub fn whole(&self, e: &Expr, env: &Env) -> Got<i64> {
        match e {
            Expr::Num(v) if v.fract() == 0.0 => return Ok(*v as i64),
            Expr::Var(v) => {
                if let Some(x) = env.iter().rev().find(|x| x.0 == *v) {
                    return Ok(x.1);
                }
            }
            _ => {}
        }
        let t = self.plain(e, env)?;
        let t = exact::vanish::at_sliders(&t, &self.params).unwrap_or(t);
        let n = t.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok());
        n.map_or_else(|| say("番号が整数に決まりません"), Ok)
    }

    /// 番号の付いた名前の無い式（スライダーは文字のまま。決めていない 1 文字は、どの実数でもよい文字）
    pub fn plain(&self, e: &Expr, env: &Env) -> Got<Term> {
        let e = e.substitute(&|v| env.iter().rev().find(|x| x.0 == v).map(|x| Expr::Num(x.1 as f64)));
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let free: Vec<(String, Term)> = vars.into_iter().filter(|v| !self.params.contains_key(v) && self.defs.get(v).is_none()).map(|v| (v.clone(), Term::Sym(v))).collect();
        let moving = e_uses(&e, &self.params);
        let read = |keep: bool| {
            exact::with_work_limit(exact::DEFAULT_WORK, || {
                let mut c = Converter::new(&self.defs, &self.params);
                c.keep_params = keep;
                c.term_with(free.clone(), &e).map(|t| exact::assume::refine(&t, &c.assume))
            })
            .0
        };
        let r = match read(true) {
            // 条件 k ≡ i + cj (mod 6) は、c の値が決まらないと決まらない
            Err(exact::Stop::NotFound(_) | exact::Stop::NotExist(_)) if moving => {
                let r = read(false);
                self.fixed.set(self.fixed.get() || r.is_ok());
                r
            }
            r => r,
        };
        r.map_err(|s| match s {
            exact::Stop::NotFound(s) | exact::Stop::NotExist(s) => Halt::Say(s),
            exact::Stop::TimeUp => Halt::Late,
        })
    }

    /// 条件が成り立つか
    fn holds(&self, f: &Formula, env: &Env) -> Got<bool> {
        let e = Expr::Cond(Box::new(f.clone())).substitute(&|v| env.iter().rev().find(|x| x.0 == v).map(|x| Expr::Num(x.1 as f64)));
        let (r, _) = exact::with_work_limit(exact::DEFAULT_WORK, || Converter::new(&self.defs, &self.params).condition(&e));
        match r {
            Ok(Some(b)) => Ok(b),
            _ => say("Σ の下の条件が成り立つかを決められません"),
        }
    }

    /// 係数 $C^k_{ij}$
    pub fn constant(&self, name: &str, at: [i64; 3]) -> Got<Term> {
        let shown = text::restored(name);
        let word = format!("{shown}^{}_{{{},{}}}", at[2], at[0], at[1]);
        if at.iter().any(|i| *i < self.range.0 || *i > self.range.1) {
            return Err(Halt::Outside(format!("{word} の番号は、範囲（{} から {} まで）の外です", self.range.0, self.range.1)));
        }
        if let Some(t) = self.constants.get(name).and_then(|m| m.get(&at)) {
            return Ok(t.clone());
        }
        if let Some((letters, body)) = self.rules.get(name) {
            let env: Env = letters.iter().cloned().zip(at).collect();
            return self.number(body, &env);
        }
        say(format!("{word} が決まっていません（0 とは限りません）"))
    }

    pub fn number(&self, e: &Expr, env: &Env) -> Got<Term> {
        match self.value(e, env)? {
            Value::Number(t) => Ok(t),
            Value::Element(_) => say("数になるはずの所が、基底の元の和です"),
        }
    }

    fn unit(&self, at: &[i64]) -> Got<Value> {
        let Some(k) = self.labels.iter().position(|l| l == at) else {
            let word = at.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
            return Err(Halt::Outside(format!("番号 {word} の元は、基底（番号は {} から {} まで）の外です", self.range.0, self.range.1)));
        };
        Ok(Value::Element((0..self.labels.len()).map(|j| if j == k { Term::one() } else { Term::zero() }).collect()))
    }

    /// 数 $c$ を元として見る: 0 か、単位元の $c$ 倍
    fn lifted(&self, c: Term) -> Got<Element> {
        let n = self.labels.len();
        if c.is_zero() {
            return Ok(vec![Term::zero(); n]);
        }
        if self.letter.is_some() {
            return Ok(vec![c, Term::zero()]);
        }
        let Some(t) = &self.table else { return say("数と、基底の元は足せません") };
        match (t.unit(true), t.unit(false)) {
            (super::table::Unit::One(a), super::table::Unit::One(b)) if a == b => Ok(a.into_iter().map(|x| mul(vec![c.clone(), x])).collect()),
            _ => say("この積には両側の単位元が無いので、数と基底の元は足せません（数 1 にあたる元がありません）"),
        }
    }

    /// 2 つの値を同じ種類に
    pub fn paired(&self, a: Value, b: Value) -> Got<(Value, Value)> {
        Ok(match (a, b) {
            (Value::Number(a), Value::Element(b)) => (Value::Element(self.lifted(a)?), Value::Element(b)),
            (Value::Element(a), Value::Number(b)) => (Value::Element(a), Value::Element(self.lifted(b)?)),
            same => same,
        })
    }

    fn sum(&self, a: Value, b: Value) -> Got<Value> {
        Ok(match self.paired(a, b)? {
            (Value::Element(a), Value::Element(b)) => Value::Element(a.into_iter().zip(b).map(|(x, y)| add(vec![x, y])).collect()),
            (Value::Number(a), Value::Number(b)) => Value::Number(add(vec![a, b])),
            _ => return say("内部エラー: 値の種類"),
        })
    }

    /// 基底 $1,e$（$e^2=pe+q$）の逆元 $\frac{a+pb-be}{a^2+pab-qb^2}$。分母が 0 なら無い
    fn inverse(&self, v: &[Term]) -> Got<Element> {
        let rule = self.letter.as_ref().and(self.table.as_ref()).and_then(|t| t.product(1, 1));
        let (Some(rule), [a, b]) = (rule, v) else { return say("逆元は、基底 1, e の積（e² = … の行）でだけ計算します") };
        let [q, p] = [rule[0].clone(), rule[1].clone()];
        let whole = tidy(add(vec![pow(a.clone(), Term::int(2)), mul(vec![p.clone(), a.clone(), b.clone()]), neg(mul(vec![q, pow(b.clone(), Term::int(2))]))]));
        let now = exact::vanish::at_sliders(&whole, &self.params);
        if exact::vanish::vanishes(&whole) || now.as_ref().is_some_and(exact::vanish::vanishes) {
            return say(format!("この元には逆元がありません（a + be の a² + pab − qb² が 0。e² = pe + q）{}", if whole.is_number() { "" } else { "。スライダーの今の値で" }));
        }
        Ok(vec![div(add(vec![a.clone(), mul(vec![p, b.clone()])]), whole.clone()), div(neg(b.clone()), whole)])
    }

    pub fn product(&self, a: Value, b: Value) -> Got<Value> {
        Ok(match (a, b) {
            (Value::Number(a), Value::Number(b)) => Value::Number(mul(vec![a, b])),
            (Value::Number(c), Value::Element(v)) | (Value::Element(v), Value::Number(c)) => Value::Element(v.into_iter().map(|x| tidy(mul(vec![c.clone(), x]))).collect()),
            (Value::Element(_), Value::Element(_)) if self.bracket => return say("この一覧で決まっているのは括弧積 [x, y] だけです。並べて書いた積 xy は決まっていません"),
            (Value::Element(a), Value::Element(b)) => {
                let Some(t) = &self.table else { return say("積の表がまだ決まっていません") };
                Value::Element(t.times(&a, &b).map_err(|(i, j)| Halt::Say(format!("{}{} の値が決まっていません（0 とは限りません）", t.names[i][0], t.names[j][0])))?)
            }
        })
    }

    pub fn value(&self, e: &Expr, env: &Env) -> Got<Value> {
        if !self.touches(e) {
            return Ok(Value::Number(self.plain(e, env)?));
        }
        match e {
            Expr::Const(Constant::E) => Ok(Value::Element(vec![Term::zero(), Term::one()])),
            Expr::Var(v) if self.letter.as_ref() == Some(v) => Ok(Value::Element(vec![Term::zero(), Term::one()])),
            Expr::Var(v) if self.elements.contains_key(v) => {
                if self.busy.borrow().contains(v) {
                    return say(format!("{} の決め方が、自分自身を使っています", crate::expand::screen_name(v)));
                }
                self.busy.borrow_mut().push(v.clone());
                let r = self.value(&self.elements[v], &Env::new());
                self.busy.borrow_mut().pop();
                r
            }
            Expr::Index { name, index } => {
                let at = listed(index).iter().map(|i| self.whole(i, env)).collect::<Got<Vec<_>>>()?;
                if name == DELTA {
                    return Ok(Value::Number(Term::int(i64::from(at.windows(2).all(|w| w[0] == w[1])))));
                }
                if name == SIGN {
                    return Ok(Value::Number(Term::int(sign(&at))));
                }
                if *name == text::head("basis") {
                    return self.unit(&at);
                }
                if let Some((shape, cells)) = self.arrays.get(name) {
                    let inside = at.len() == shape.len() && at.iter().zip(shape).all(|(i, n)| *i >= 1 && *i <= *n as i64);
                    if !inside {
                        return Err(Halt::Outside(format!("{} の番号 {} は範囲の外です", text::restored(name), at.iter().map(i64::to_string).collect::<Vec<_>>().join(", "))));
                    }
                    let p = at.iter().zip(shape).fold(0, |p, (i, n)| p * n + (*i as usize - 1));
                    return Ok(Value::Number(cells[p].clone()));
                }
                let at: [i64; 3] = at.try_into().map_err(|_| Halt::Say("係数の番号は 3 つです".into()))?;
                self.constant(name, at).map(Value::Number)
            }
            // [x, y]: 括弧積の表ならその値、ふつうの積なら交換子 xy − yx
            Expr::List(v, _) if v.len() == 2 => {
                let (x, y) = (self.value(&v[0], env)?, self.value(&v[1], env)?);
                let (Value::Element(a), Value::Element(b)) = (&x, &y) else { return say("[x, y] の中には、基底の元の式を書いてください") };
                if !self.bracket {
                    let back = self.product(Value::Number(Term::int(-1)), self.product(y.clone(), x.clone())?)?;
                    return self.sum(self.product(x, y)?, back);
                }
                let Some(t) = &self.table else { return say("積の表がまだ決まっていません") };
                let got = t.times(a, b).map_err(|(i, j)| Halt::Say(format!("[{}, {}] の値が決まっていません（0 とは限りません）", t.names[i][0], t.names[j][0])))?;
                Ok(Value::Element(got))
            }
            Expr::Neg(a) => Ok(match self.value(a, env)? {
                Value::Number(t) => Value::Number(neg(t)),
                Value::Element(v) => Value::Element(v.into_iter().map(neg).collect()),
            }),
            Expr::Bin(op, a, b) => {
                let x = self.value(a, env)?;
                match op {
                    BinOp::Add => self.sum(x, self.value(b, env)?),
                    BinOp::Sub => {
                        let y = self.product(Value::Number(Term::int(-1)), self.value(b, env)?)?;
                        self.sum(x, y)
                    }
                    BinOp::Mul => {
                        // 0 倍は、範囲の外の元・未定の係数を見ない
                        if matches!(&x, Value::Number(t) if t.is_zero()) {
                            return Ok(x);
                        }
                        self.product(x, self.value(b, env)?)
                    }
                    BinOp::Div => {
                        let d = match self.value(b, env)? {
                            Value::Number(d) => d,
                            Value::Element(v) => return self.product(x, Value::Element(self.inverse(&v)?)),
                        };
                        if exact::vanish::vanishes(&d) {
                            return say("0 で割っています");
                        }
                        Ok(match x {
                            Value::Number(t) => Value::Number(div(t, d)),
                            Value::Element(v) => Value::Element(v.into_iter().map(|t| div(t, d.clone())).collect()),
                        })
                    }
                    BinOp::Pow => {
                        let v = match x {
                            Value::Number(t) => return Ok(Value::Number(pow(t, self.number(b, env)?))),
                            Value::Element(v) => v,
                        };
                        let n = self.whole(b, env)?;
                        if n == 0 {
                            return self.lifted(Term::one()).map(Value::Element);
                        }
                        let (v, n) = if n < 0 { (self.inverse(&v)?, -n) } else { (v, n) };
                        if n > 2 && !self.table.as_ref().is_some_and(|t| t.associative() == super::table::Law::Holds) {
                            return say("結合法則が確かめられていない積なので、3 乗からの累乗は括弧の付け方で変わりえます。(xx)x か x(xx) と書いてください");
                        }
                        let job = crate::timing::job();
                        let mut out = Value::Element(v.clone());
                        for _ in 1..n {
                            if job.out_of_time() {
                                return Err(Halt::Late);
                            }
                            out = self.product(out, Value::Element(v.clone()))?;
                        }
                        Ok(out)
                    }
                }
            }
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 => {
                let (a, b) = (self.whole(&args[0], env)?, self.whole(&args[1], env)?);
                self.total(std::slice::from_ref(var), &[(a, b)], &Formula::True, body, env)
            }
            Expr::Op { op, args } if op == "sumset" && args.len() == 3 => {
                let vars: Option<Vec<String>> = listed(&args[0]).into_iter().map(|v| if let Expr::Var(v) = v { Some(v) } else { None }).collect();
                let (Some(vars), Expr::Cond(c)) = (vars, &args[1]) else { return say("Σ の番号を読めません") };
                self.total(&vars, &vec![self.range; vars.len()], c, &args[2], env)
            }
            _ => {
                // 関数・場合分けなどの中の、番号の付いた所だけを先に数にする
                let failed: RefCell<Option<Halt>> = RefCell::default();
                let bound: RefCell<Vec<(String, Term)>> = RefCell::default();
                let e = e.rewrite(&|n| {
                    if failed.borrow().is_some() || !self.ours(n) {
                        return None;
                    }
                    match self.number(n, env) {
                        Ok(t) => {
                            let name = format!("pzvalue{}", bound.borrow().len());
                            bound.borrow_mut().push((name.clone(), t));
                            Some(Expr::Var(name))
                        }
                        Err(h) => {
                            *failed.borrow_mut() = Some(h);
                            None
                        }
                    }
                });
                if let Some(h) = failed.into_inner() {
                    return Err(h);
                }
                let mut t = self.plain(&e, env)?;
                for (n, v) in bound.into_inner() {
                    t = exact::diff::subst_checked(&t, &n, &v).map_err(|_| Halt::Say("この式は計算できません".into()))?;
                }
                Ok(Value::Number(t))
            }
        }
    }

    /// Σ の値
    fn total(&self, vars: &[String], ranges: &[(i64, i64)], cond: &Formula, body: &Expr, env: &Env) -> Got<Value> {
        let mut at: Vec<i64> = ranges.iter().map(|r| r.0).collect();
        let mut out = Value::Number(Term::zero());
        if ranges.iter().any(|r| r.1 < r.0) {
            return Ok(out);
        }
        let job = crate::timing::job();
        loop {
            if job.out_of_time() {
                return Err(Halt::Late);
            }
            let mut env = env.clone();
            env.extend(vars.iter().cloned().zip(at.iter().copied()));
            if *cond == Formula::True || self.holds(cond, &env)? {
                out = self.sum(out, self.value(body, &env)?)?;
            }
            if !advance(&mut at, ranges) {
                return Ok(out);
            }
        }
    }

    /// 係数の差 $a-b$（元なら基底ごと）
    pub fn differences(&self, a: Value, b: Value) -> Got<Vec<Term>> {
        Ok(match self.paired(a, b)? {
            (Value::Element(a), Value::Element(b)) => a.into_iter().zip(b).map(|(x, y)| tidy(sub(x, y))).collect(),
            (Value::Number(a), Value::Number(b)) => vec![tidy(sub(a, b))],
            _ => return say("内部エラー: 値の種類"),
        })
    }
}

/// 番号の並びの、並べ替えの符号（重なりがあれば 0）
fn sign(at: &[i64]) -> i64 {
    (0..at.len()).flat_map(|j| (0..j).map(move |i| (i, j))).map(|(i, j)| (at[j] - at[i]).signum()).product()
}

/// 番号の並びを 1 つ進める（後ろがいちばん速い）。終わりなら false
pub(super) fn advance(at: &mut [i64], ranges: &[(i64, i64)]) -> bool {
    for k in (0..at.len()).rev() {
        if at[k] < ranges[k].1 {
            at[k] += 1;
            return true;
        }
        at[k] = ranges[k].0;
    }
    false
}
