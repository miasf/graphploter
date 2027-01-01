//! クリフォードの積の計算（文書 40 の EA6）: 式を読む体 [`Reader`] に、積・べき・逆元・逆順・計量の値・指数を足す。
//!
//! 元は $\Lambda V$ と同じ [`Elem`]（$\wedge$ の基底）で、積だけが `fieldnum::exterior::clifford` のもの。[`Reader::cliff`] が無い行では、
//! ここの関数はどれも「読まない」を返すので、外積の行の読みは変わらない

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use fieldnum::canonical::Ring;
use fieldnum::exterior::clifford::{conjugate, reversed, Form};
use fieldnum::exterior::{Ext, Matrix};

use super::super::read::{unit, Def, Env, Reader};
use super::super::say::{Names, Sign, Style};
use super::super::scalar::{Letter, C};
use super::super::value::{say, Elem, Got, Halt, How, Kind, Map, Space, Value};
use crate::exact::num::{self, Rat};
use crate::expand::screen_name;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Tok};

/// 決めていない計量の名前 $g$ の意味
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::exterior) enum Unnamed {
    /// 標準の内積
    Standard,
    /// 積の決まりの行から決まる計量
    Rules,
    /// 決めないと計算できない
    Missing,
}

/// 1 行を読む間の、クリフォード代数の決めごと
#[derive(Debug)]
pub(in crate::exterior) struct Setting {
    pub names: Names,
    /// 計量か 2 次形式の名前
    pub metric: Option<String>,
    pub unnamed: Unnamed,
    pub n: usize,
    /// 決まりの行から解いた計量。Err は、足りないものの文
    pub form: RefCell<Result<Rc<Form<C>>, String>>,
    /// この代数に付けた名前（`C=T(V)/⟨…⟩`）
    pub algebras: Vec<String>,
    /// 生成元か、クリフォードの積を使った
    pub touched: Cell<bool>,
    /// u·v を使った
    pub dotted: Cell<bool>,
    /// 決めていない i を使った
    pub imaginary: Cell<bool>,
    /// 0 でないと決めて割ったもの
    pub divided: RefCell<BTreeSet<String>>,
}

impl Reader<'_> {
    fn touch(&self) {
        if let Some(c) = &self.cliff {
            c.touched.set(true);
        }
    }

    /// 計量（決まりが足りなければ、その文）
    pub fn form(&self) -> Got<Rc<Form<C>>> {
        let Some(c) = &self.cliff else { return Err(Halt::Not) };
        c.form.borrow().clone().map_err(Halt::Say)
    }

    /// 積 $ab$
    pub fn clifford(&self, a: &Elem, b: &Elem) -> Got<Value> {
        self.touch();
        let form = self.form()?;
        let dim = a.join(b)?;
        if a.dual || b.dual {
            return say("双対の側の元には、クリフォードの積はありません");
        }
        self.inside(a)?;
        self.inside(b)?;
        let x = form.product(&self.s.ring, &a.x, &b.x).ok_or(Halt::Big)?;
        Ok(self.lowered(Elem::new(dim.or(self.dim), x)))
    }

    /// 番号と次元が、計量の大きさに収まるか
    fn inside(&self, e: &Elem) -> Got<()> {
        let Some(c) = &self.cliff else { return Ok(()) };
        if let Some(k) = e.dim.filter(|k| *k != c.n && !e.x.terms.keys().all(Vec::is_empty)) {
            return say(format!("{k} 次元のベクトルと、{} 次元の空間のクリフォード代数は、一緒に計算できません", c.n));
        }
        match e.top().filter(|k| *k >= c.n) {
            Some(k) => self.outside(k),
            None => Ok(()),
        }
    }

    /// 決まりの無い生成元（番号は 0 から）
    pub fn outside<T>(&self, k: usize) -> Got<T> {
        let Some(c) = &self.cliff else { return Err(Halt::Not) };
        say(format!("{} の積の決まりがありません（この代数の生成元は {} 個です）", Style::Plain.basis(&[k], Sign::Product(c.names)), c.n))
    }

    /// 0 次だけの元は、数に
    fn lowered(&self, e: Elem) -> Value {
        if e.x.terms.keys().all(Vec::is_empty) { Value::Num(e.x.at(&self.s.ring, &[])) } else { Value::Elem(e) }
    }

    /// $x^{k}$・$x^{-1}$・$x^\dagger$（字句 a..b がべき）。読まない形なら None
    pub fn clifford_power(&self, e: &Elem, t: &Scan, (a, b): (usize, usize), env: &Env) -> Got<Option<Value>> {
        if self.cliff.is_none() || self.free.get() {
            return Ok(None);
        }
        if b - a == 1 && matches!(t.tok(a), Some(Tok::Var(v)) if v == "†") {
            self.touch();
            return Ok(Some(Value::Elem(Elem { x: reversed(&self.s.ring, &e.x), ..e.clone() })));
        }
        if matches!(t.tok(a), Some(Tok::Sym('∧' | '⊗' | '⊤'))) || matches!(t.tok(a), Some(Tok::Var(v)) if v == "T") {
            return Ok(None);
        }
        let k = self.whole_at(t, (a, b), env, "べきの数")?;
        self.touch();
        let base = if k < 0 { self.inverted(e)? } else { Value::Elem(e.clone()) };
        if k.unsigned_abs() > 64 {
            return Err(Halt::Big);
        }
        (0..k.unsigned_abs()).try_fold(Value::Num(self.s.ring.one()), |p, _| self.multiplied(&p, &base)).map(Some)
    }

    /// 数と元の積
    fn multiplied(&self, a: &Value, b: &Value) -> Got<Value> {
        match (a, b) {
            (Value::Num(c), o) | (o, Value::Num(c)) => o.scaled(&self.s, c),
            (Value::Elem(p), Value::Elem(q)) => self.clifford(p, q),
            _ => Err(Halt::Not),
        }
    }

    /// 式のままの塊のある数が、簡約すると有理数なら（$\cos^2a+\sin^2a=1$）、その数に
    fn settled(&self, c: C) -> C {
        if !self.s.opaque(&c) || c.letters().iter().any(|v| self.s.moves(*v)) {
            return c;
        }
        let simple = crate::exact::vanish::term(&Style::Engine.coef(&self.s, &c), self.sheet.params).ok().map(|(t, a)| crate::exact::vanish::simple(&t, &a));
        simple.and_then(|t| self.s.number(t.as_rat()?)).unwrap_or(c)
    }

    /// 0 でない数の逆数。文字の入った式は「掛けて 1 になる文字」（[`Letter::Inverse`]）にする
    pub fn reciprocal(&self, c: &C) -> Got<C> {
        match self.s.rational(c) {
            Some(q) if q.is_zero() => say("0 では割れません"),
            Some(q) => self.s.number(&(Rat::ONE / q)).ok_or(Halt::Big),
            None if self.field.p().is_some() => say("𝔽_p の上では、文字で割る式はまだ使えません"),
            None => {
                if let Some(k) = &self.cliff {
                    k.divided.borrow_mut().insert(Style::Plain.coef(&self.s, c));
                }
                Ok(self.s.letter(Letter::Inverse(Box::new(c.clone()))))
            }
        }
    }

    /// 逆元 $x^{-1}$: $x\tilde x$ か $x\bar x$ が数ならそれで割る。どちらも数でなければ、係数が数のときだけ連立方程式で
    fn inverted(&self, e: &Elem) -> Got<Value> {
        let form = self.form()?;
        self.inside(e)?;
        let r = &self.s.ring;
        let vector = e.is_degree(1);
        for turned in [reversed(r, &e.x), conjugate(r, &e.x)] {
            let p = form.product(r, &e.x, &turned).ok_or(Halt::Big)?;
            if !p.terms.keys().all(Vec::is_empty) {
                continue;
            }
            let c = self.settled(p.at(r, &[]));
            if r.is_zero(&c) {
                let shown = self.plain(e);
                return say(if e.x.is_zero() {
                    "0 の逆元はありません".to_string()
                } else if vector {
                    let g = self.cliff.as_ref().and_then(|k| k.metric.clone()).map_or("g".into(), |n| screen_name(&n));
                    format!("v = {shown} は {g}(v, v) = v² = 0 なので、逆元 v⁻¹ はありません")
                } else {
                    format!("{shown} は、0 でない元と掛けて 0 になるので、逆元はありません")
                });
            }
            return Ok(self.lowered(Elem { x: turned.scale(r, &self.reciprocal(&c)?), ..e.clone() }));
        }
        // x y = 1 を、2^n 個の係数の連立方程式として
        let Some((keys, rows)) = form.table(r, &e.x, 64) else { return Err(Halt::Big) };
        let cells: Option<Vec<Rat>> = rows.iter().enumerate().flat_map(|(i, row)| row.iter().map(|c| self.s.rational(c)).chain([Some(if i == 0 { Rat::ONE } else { Rat::ZERO })])).collect();
        let Some(a) = cells else { return say("文字の入ったこの元の逆元は、まだ計算できません（ベクトルの積か、係数が数の元なら計算できます）") };
        let m = keys.len();
        let (solved, pivots) = fieldnum::canonical::rref(&self.s.ring.base, &fieldnum::canonical::Mat { rows: m, cols: m + 1, a });
        if pivots.len() < m || pivots.contains(&m) {
            return say(format!("{} は、0 でない元と掛けて 0 になるので、逆元はありません", self.plain(e)));
        }
        let mut x = Ext::zero();
        keys.into_iter().enumerate().for_each(|(i, k)| x.put(r, k, r.number(solved.at(i, m).clone())));
        Ok(self.lowered(Elem { x, ..e.clone() }))
    }

    /// 見せる項: クリフォードの行では、並べて書いた積 $e_{i_1}\cdots e_{i_k}$ の係数に直す
    pub fn terms(&self, e: &Elem) -> (Ext<C>, Sign) {
        let plain = || (e.x.clone(), if e.dual { Sign::Dual } else { Sign::Wedge });
        let (Some(c), false) = (&self.cliff, e.dual) else { return plain() };
        let Ok(form) = self.form() else { return plain() };
        if e.top().is_some_and(|k| k >= c.n) {
            return plain();
        }
        let Some(x) = form.to_products(&self.s.ring, &e.x) else { return plain() };
        let x = Ext { terms: x.terms.into_iter().map(|(k, q)| if k.len() == 2 && c.names.triple.is_some() && c.names.minus { let q = self.s.ring.neg(&q); (k, q) } else { (k, q) }).collect_tree() };
        (x, Sign::Product(c.names))
    }

    /// 元の文
    pub fn plain(&self, e: &Elem) -> String {
        let (x, sign) = self.terms(e);
        Style::Plain.terms(&self.s, x.terms.iter(), sign)
    }

    // ---- 計量 ----

    /// 計量の値 $g(u,v)$（2 次形式 $q(v)$ なら引数は 1 つ）
    fn measure_by(&self, name: &str, args: &[Value]) -> Got<C> {
        let Some(c) = &self.cliff else { return Err(Halt::Not) };
        let vectors: Vec<Elem> = args.iter().map(|v| match v {
            Value::Elem(e) if e.is_degree(1) && !e.dual => Ok(e.clone()),
            Value::Num(z) if self.s.ring.is_zero(z) => Ok(Elem::new(None, Ext::zero())),
            _ => say(format!("{}(…) には、ベクトルを渡してください", screen_name(name))),
        }).collect::<Got<_>>()?;
        vectors.iter().try_for_each(|v| self.inside(v))?;
        let bilinear = |rows: &[Vec<C>]| -> Got<C> {
            let (u, v) = match vectors.as_slice() {
                [u, v] => (u, v),
                [v] => (v, v),
                _ => return say(format!("{} には、ベクトルを 2 つ渡してください", screen_name(name))),
            };
            let r = &self.s.ring;
            let mut out = r.zero();
            for (i, a) in &u.x.terms {
                for (j, b) in &v.x.terms {
                    if let Some(g) = rows.get(i[0]).and_then(|row| row.get(j[0])) {
                        out = r.add(&out, &r.mul(&r.mul(a, b), g));
                    }
                }
            }
            Ok(out)
        };
        // 計量の式は、テンソルを読む間も、ふつうの値として計算する
        let (free, dotted) = (self.free.replace(false), c.dotted.get());
        let out = (|| match self.sheet.defs.get(name) {
            Some(d @ Def::Function(p, _)) => {
                self.note(name);
                if p.len() != vectors.len() {
                    return say(format!("{} の引数の数が違います", screen_name(name)));
                }
                let v = self.call(name, d, vectors.iter().cloned().map(Value::Elem).collect())?;
                self.single(v).map_or_else(|| say(format!("{} の値が数になりません", screen_name(name))), Ok)
            }
            Some(Def::Value(_)) => {
                let v = self.name(name, &Env::new())?;
                match v {
                    Value::Map(m) => {
                        let Some(m) = m.matrix().filter(|m| m.cols == m.rows.len()) else { return say(format!("計量 {} は、正方行列にしてください", screen_name(name))) };
                        if m.cols != c.n {
                            return say(format!("計量 {} は {} 次の行列ですが、空間は {} 次元です", screen_name(name), m.cols, c.n));
                        }
                        bilinear(&m.rows)
                    }
                    Value::Num(z) if self.s.ring.is_zero(&z) => Ok(z),
                    Value::Elem(e) if c.n == 1 && e.is_degree(1) => bilinear(&[e.components(&self.s, 1)]),
                    _ => say(format!("計量 {} は、行列か、{}(u,v)=… の形で決めてください", screen_name(name), screen_name(name))),
                }
            }
            Some(_) => Err(Halt::Not),
            None if self.sheet.params.contains_key(name) => match self.sheet.params.get(name) {
                Some(v) if v.re == 0.0 && v.im == 0.0 => {
                    self.note(name);
                    Ok(self.s.ring.zero())
                }
                _ => say(format!("計量 {} が数になっています。行列か、{}(u,v)=… の形で決めてください", screen_name(name), screen_name(name))),
            },
            None => match c.unnamed {
                Unnamed::Standard => bilinear(&self.standard(c.n)),
                Unnamed::Rules => {
                    let f = self.form()?;
                    bilinear(&f.rows)
                }
                Unnamed::Missing => say(format!("計量 {0} が決まっていません。{0}=diag(1,−1,−1,−1) のような行か、{0}(u,v)=… の行を足してください", screen_name(name))),
            },
        })();
        self.free.set(free);
        c.dotted.set(dotted);
        out
    }

    pub fn standard(&self, n: usize) -> Vec<Vec<C>> {
        (0..n).map(|i| (0..n).map(|j| if i == j { self.s.ring.one() } else { self.s.ring.zero() }).collect()).collect()
    }

    /// 数か、成分 1 つの行列・組
    fn single(&self, v: Value) -> Option<C> {
        match v {
            Value::Num(c) => Some(c),
            Value::Elem(e) if e.dim == Some(1) && e.is_degree(1) => Some(e.x.at(&self.s.ring, &[0])),
            Value::Map(Map { how: How::Induced(m) | How::Table(m), .. }) if m.cols == 1 && m.rows.len() == 1 => Some(m.rows[0][0].clone()),
            _ => None,
        }
    }

    /// 計量の行列の成分 $g_{ij}$（番号は 0 から）
    pub fn metric_entry(&self, name: &str, i: usize, j: usize) -> Got<C> {
        let one = |k: usize| Value::Elem(Elem::new(self.cliff.as_ref().map(|c| c.n), Ext::term(&self.s.ring, vec![k], self.s.ring.one())));
        if matches!(self.sheet.defs.get(name), Some(Def::Function(p, _)) if p.len() == 1) {
            return Err(Halt::Not);
        }
        self.measure_by(name, &[one(i), one(j)])
    }

    /// 計量の名前か（決まりの行に出た名前。決まりが生成元の行だけなら、決めていない名前にベクトル 2 つを渡した `g(u,v)`）
    fn is_metric(&self, name: &str) -> bool {
        let Some(c) = &self.cliff else { return false };
        c.metric.as_deref().map_or_else(|| name.chars().count() == 1 && c.unnamed == Unnamed::Rules && !self.sheet.defs.contains_key(name) && !self.sheet.params.contains_key(name), |m| m == name)
    }

    // ---- 式の読み ----

    /// クリフォードの行だけの読み。ちがう字句なら None（字句は進めない）
    pub fn clifford_atom(&self, t: &Scan, at: &mut usize, end: usize, env: &Env) -> Got<Option<Value>> {
        let Some(c) = &self.cliff else { return Ok(None) };
        let k = *at;
        let group = |open: usize| t.close(open).filter(|e| *e < end && t.tok(open) == Some(&Tok::LParen));
        match t.tok(k) {
            Some(Tok::Var(v)) => {
                if env.contains_key(v) {
                    return Ok(None);
                }
                // 逆順 \tilde R・共役 \bar q
                if let Some((sign, name)) = [("tilde_", false), ("bar_", true), ("overline_", true)].iter().find_map(|(h, bar)| v.strip_prefix(h).map(|n| (*bar, n))).filter(|_| !self.sheet.defs.contains_key(v) && !self.sheet.params.contains_key(v)) {
                    let inner = Scan::new(&crate::views::written(name)).ok_or(Halt::Not)?;
                    let x = self.range(&inner, 0, inner.len_tokens(), env)?;
                    *at += 1;
                    return self.turned(x, sign).map(Some);
                }
                let own = !self.sheet.defs.contains_key(v) && !self.sheet.params.contains_key(v);
                if own && v == "diag" {
                    let Some(close) = group(k + 1) else { return Ok(None) };
                    let items: Vec<C> = t.arguments(k + 1, close).iter().map(|a| if let Value::Num(c) = self.text(a, env)? { Ok(c) } else { Err(Halt::Not) }).collect::<Got<_>>()?;
                    let zero = self.s.ring.zero();
                    let rows = (0..items.len()).map(|i| (0..items.len()).map(|j| if i == j { items[i].clone() } else { zero.clone() }).collect()).collect();
                    *at = close + 1;
                    return Ok(Some(Value::Map(Map::plain(Matrix::new(rows, items.len())))));
                }
                // 次数 k の部分 ⟨R⟩_k
                if own && v == "gen" && t.tok(k + 1) == Some(&Tok::Sub) {
                    let (Some(sub), true) = (group(k + 2), true) else { return Ok(None) };
                    let Some(close) = group(sub + 1) else { return Ok(None) };
                    let grade = self.size_at(t, (k + 3, sub), env, "次数")?;
                    let x = self.range(t, sub + 2, close, env)?;
                    let Some(e) = x.element(&self.s) else { return Err(Halt::Not) };
                    self.touch();
                    *at = close + 1;
                    return Ok(Some(self.lowered(Elem { x: e.x.grade(grade), ..e })));
                }
                if self.is_metric(v) {
                    if let Some(close) = group(k + 1) {
                        let args = t.arguments(k + 1, close);
                        let given: Vec<Value> = args.iter().map(|a| self.tensorless(a, env)).collect::<Got<_>>()?;
                        // 決めていない文字 g と括弧の積 g(a+b) は、計量でない
                        if c.metric.is_some() || given.len() == 2 && given.iter().all(|v| matches!(v, Value::Elem(_))) {
                            *at = close + 1;
                            if own {
                                self.touch();
                            }
                            return self.measure_by(v, &given).map(|x| Some(Value::Num(x)));
                        }
                    }
                    if let (Some(Tok::Sub), Some(close)) = (t.tok(k + 1), group(k + 2)) {
                        let inner: Vec<usize> = (k + 3..close).filter(|j| t.tok(*j) != Some(&Tok::Comma)).collect();
                        if let [i, j] = inner[..] {
                            let index = |p: usize| -> Got<usize> {
                                let at = self.size_at(t, (p, p + 1), env, "番号")?;
                                (1..=c.n).contains(&at).then(|| at - 1).map_or_else(|| say(format!("計量の成分の番号は 1 から {} までです", c.n)), Ok)
                            };
                            let (i, j) = (index(i)?, index(j)?);
                            *at = close + 1;
                            return self.metric_entry(v, i, j).map(|x| Some(Value::Num(x)));
                        }
                    }
                }
                if c.algebras.iter().any(|n| n == v) {
                    self.touch();
                    self.note(v);
                    *at += 1;
                    return Ok(Some(self.algebra(c.n)));
                }
                // 生成元
                let generator = unit(v).is_some() && own || v == "vec_e" && t.tok(k + 1) == Some(&Tok::Sub);
                if generator {
                    if !self.free.get() {
                        self.touch();
                    }
                }
                Ok(None)
            }
            // e^{−(θ/2) e_1e_2}
            Some(Tok::Const(Constant::E)) if t.tok(k + 1) == Some(&Tok::Caret) => {
                let Some(close) = group(k + 2) else { return Ok(None) };
                self.exponential(t, (k + 3, close), at, env)
            }
            Some(Tok::Func(Func::Exp)) => {
                let Some(close) = group(k + 1) else { return Ok(None) };
                self.exponential(t, (k + 2, close), at, env)
            }
            Some(Tok::Func(f @ (Func::Conj | Func::Abs))) => {
                let Some(close) = group(k + 1) else { return Ok(None) };
                let Ok(Value::Elem(e)) = self.range(t, k + 2, close, env) else { return Ok(None) };
                *at = close + 1;
                if *f == Func::Conj {
                    return self.turned(Value::Elem(e), true).map(Some);
                }
                // |v|: ベクトルは標準の長さ、四元数は √(q q̄)
                let square = if e.is_degree(1) && c.names.triple.is_none() {
                    let Value::Num(x) = self.dot(&e, &e)? else { return Err(Halt::Not) };
                    x
                } else {
                    let bar = Elem { x: conjugate(&self.s.ring, &e.x), ..e.clone() };
                    let Value::Num(x) = self.clifford(&e, &bar)? else { return say("|x| は、x x̄ が数になる元（四元数など）と、ベクトルに使えます") };
                    x
                };
                // |v|^2
                if let (Some(Tok::Caret), Some(stop)) = (t.tok(*at), group(*at + 1)) {
                    if stop == *at + 3 && t.tok(*at + 2) == Some(&Tok::Num(2.0)) {
                        *at = stop + 1;
                        return Ok(Some(Value::Num(square)));
                    }
                }
                self.root(&square).map(|x| Some(Value::Num(x)))
            }
            Some(Tok::Func(f @ (Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Ln | Func::Sqrt))) => {
                let Some(close) = group(k + 1) else { return Ok(None) };
                self.expanded(*f, t, (k + 2, close), at, env)
            }
            // Cl(V,g)・Cl(ℝ^3)
            Some(Tok::Op(o)) if o == "cl" => {
                let Some(close) = group(k + 1) else { return Ok(None) };
                let args = t.arguments(k + 1, close);
                if args.len() > 2 {
                    return Ok(None);
                }
                let space = self.text(&args[0], env)?;
                if let Some(g) = args.get(1) {
                    if c.metric.as_ref().is_some_and(|m| crate::views::written(m) != g.trim()) {
                        return say(format!("Cl(V, {}) の計量が、決まりの行のものと違います。計量は 1 つにしてください", g.trim()));
                    }
                }
                self.touch();
                *at = close + 1;
                let asked = k > 0 && matches!(t.tok(k - 1), Some(Tok::Op(o)) if o == "dim");
                match space {
                    Value::Space(s) if s.kind == Kind::Base && s.n == c.n && !asked => Ok(Some(self.algebra(s.n))),
                    // 次元は、計量によらない
                    Value::Space(s) if s.kind == Kind::Base && asked => Ok(Some(Value::Space(Space { kind: Kind::Clifford(None), ..s }))),
                    Value::General(g) if g.sort == super::super::general::Sort::Base && asked => Ok(Some(Value::General(super::super::general::General { sort: super::super::general::Sort::Whole, ..g }))),
                    Value::Space(s) if s.kind == Kind::Base => say(format!("Cl の空間は {} 次元ですが、決まりの行は {} 次元の空間のものです", s.n, c.n)),
                    _ => say("Cl(V, g) の V を、V=ℝ^3 のように決めてください"),
                }
            }
            _ => Ok(None),
        }
    }

    /// テンソルを読む間も、ふつうの値として読む
    fn tensorless(&self, text: &str, env: &Env) -> Got<Value> {
        let old = self.free.replace(false);
        let v = self.text(text, env);
        self.free.set(old);
        v
    }

    fn algebra(&self, n: usize) -> Value {
        let form = self.form().ok().map(|f| Matrix::new(f.rows.clone(), n));
        Value::Space(Space { field: self.field, n, kind: Kind::Clifford(form), dual: false })
    }

    /// 逆順（`bar` なら共役）
    fn turned(&self, x: Value, bar: bool) -> Got<Value> {
        match x {
            Value::Num(c) => Ok(Value::Num(c)),
            Value::Elem(e) if !e.dual => {
                self.touch();
                let r = &self.s.ring;
                Ok(Value::Elem(Elem { x: if bar { conjugate(r, &e.x) } else { reversed(r, &e.x) }, ..e }))
            }
            _ => Err(Halt::Not),
        }
    }

    /// $\sqrt c$
    fn root(&self, c: &C) -> Got<C> {
        if let Some(q) = self.s.rational(c) {
            let exact = |n: &num::Int| -> Option<Rat> {
                let n = i64::try_from(n.clone()).ok().filter(|n| *n >= 0)?;
                let m = (n as f64).sqrt().round() as i64;
                (m * m == n).then(|| Rat::from(num::Int::from(m)))
            };
            if let (Some(a), Some(b)) = (exact(&q.numerator().clone()), exact(&q.denominator().clone().into())) {
                return self.s.number(&(a / b)).ok_or(Halt::Big);
            }
        }
        if c.letters().iter().any(|v| self.s.moves(*v)) {
            return say("動く文字のベクトルの長さは、2 乗の形 |v|² で書いてください");
        }
        Ok(self.s.letter(Letter::Text(format!("sqrt({})", Style::Engine.coef(&self.s, c)))))
    }

    /// $f(a+N)=\sum_k\frac{f^{(k)}(a)}{k!}N^k$（$N$ は、何乗かで 0 になる部分。$\varepsilon^2=0$ なら $f(a)+f'(a)\varepsilon$）
    fn expanded(&self, f: Func, t: &Scan, (a, b): (usize, usize), at: &mut usize, env: &Env) -> Got<Option<Value>> {
        let x = match self.range(t, a, b, env) {
            Ok(Value::Elem(e)) => e,
            Ok(_) | Err(Halt::Not) => return Ok(None),
            Err(e) => return Err(e),
        };
        let r = &self.s.ring;
        let name = f.names()[0];
        self.touch();
        *at = b + 1;
        let rest = Ext { terms: x.x.terms.iter().filter(|(k, _)| !k.is_empty()).map(|(k, c)| (k.clone(), c.clone())).collect_tree() };
        let Some(base) = self.s.rational(&x.x.at(r, &[])) else {
            return say(format!("{name}(a + N)（N は何乗かで 0 になる元）は、a が分数のときに計算できます"));
        };
        let form = self.form()?;
        let mut out = Ext::zero();
        let mut power = Ext::zero();
        power.put(r, Vec::new(), r.one());
        for k in 0..=16u32 {
            let text = format!("(@at((@diff(x,{}) {name}(x)),x,({base})))/({k}!)", k.max(1));
            let text = if k == 0 { format!("{name}({base})") } else { text };
            let value = crate::exact::evaluate_term(&text, self.sheet.params).ok().map(|t| t.0).filter(|t| t.is_number() && !t.has_division_by_zero());
            let Some(value) = value else { return say(format!("{name} は {base} のまわりで展開できません")) };
            let c = match value.as_rat() {
                Some(q) => self.s.number(q).ok_or(Halt::Big)?,
                None => self.s.letter(Letter::Text(crate::exact::latex::to_engine(&value))),
            };
            for (key, v) in &power.terms {
                out.put(r, key.clone(), r.mul(&c, v));
            }
            power = form.product(r, &power, &rest).ok_or(Halt::Big)?;
            if power.terms.values().all(|c| r.is_zero(c)) {
                return Ok(Some(Value::Elem(Elem { x: out, ..x })));
            }
        }
        say(format!("{name}(…) の中は、数と、何乗かで 0 になる元の和にしてください"))
    }

    /// $e^x$: $x$ の数でない部分 $c\,b$ の $b^2$ が数のとき、cos・sin（$b^2<0$）か cosh・sinh（$b^2>0$）か $1+x$（$b^2=0$）
    fn exponential(&self, t: &Scan, (a, b): (usize, usize), at: &mut usize, env: &Env) -> Got<Option<Value>> {
        let x = match self.range(t, a, b, env) {
            Ok(Value::Elem(e)) => e,
            // 数のべきは、いつもの読み
            Ok(_) | Err(Halt::Not) => return Ok(None),
            Err(e) => return Err(e),
        };
        let r = &self.s.ring;
        self.touch();
        *at = b + 1;
        let scalar = x.x.at(r, &[]);
        let rest = Ext { terms: x.x.terms.iter().filter(|(k, _)| !k.is_empty()).map(|(k, c)| (k.clone(), c.clone())).collect_tree() };
        if x.x.terms.values().any(|c| c.letters().iter().any(|v| self.s.moves(*v))) {
            return say("動く文字の元の指数は、まだ計算できません");
        }
        // 係数が、1 つの式 c の数の倍か
        let Some(first) = rest.terms.values().next().cloned() else { return Err(Halt::Not) };
        let lead = |c: &C| c.terms.iter().next().map(|(m, q)| (m.clone(), q.clone()));
        let mut unit = Ext::zero();
        for (key, c) in &rest.terms {
            let ratio = lead(&first).zip(lead(c)).filter(|((m, _), (n, _))| m == n).map(|((_, p), (_, q))| q / p).and_then(|q| self.s.number(&q));
            let Some(q) = ratio.filter(|q| r.mul(q, &first) == *c) else { return say("この元の指数は、まだ計算できません（1 つの数 × 決まった元の形にしてください）") };
            unit.put(r, key.clone(), q);
        }
        let square = self.form()?.product(r, &unit, &unit).ok_or(Halt::Big)?;
        let Some(q) = square.terms.keys().all(Vec::is_empty).then(|| self.s.rational(&square.at(r, &[]))).flatten() else {
            return say("この元の指数は、まだ計算できません（2 乗が数になる元に使えます）");
        };
        let sign = num::sign(&q);
        let (even, odd) = if sign == 0 {
            (r.one(), first)
        } else {
            let size = self.root(&self.s.number(&if sign < 0 { -q } else { q }).ok_or(Halt::Big)?)?;
            let angle = Style::Engine.coef(&self.s, &r.mul(&size, &first));
            let call = |f: &str| self.s.letter(Letter::Text(format!("{f}({angle})")));
            let (c, s) = if sign < 0 { ("cos", "sin") } else { ("cosh", "sinh") };
            (call(c), r.mul(&call(s), &self.reciprocal(&size)?))
        };
        let mut out = unit.scale(r, &odd);
        out.put(r, Vec::new(), even);
        if !r.is_zero(&scalar) {
            out = out.scale(r, &self.s.letter(Letter::Text(format!("exp({})", Style::Engine.coef(&self.s, &scalar)))));
        }
        Ok(Some(Value::Elem(Elem { x: out, ..x })))
    }
}
