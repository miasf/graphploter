//! 決めていない関数の導関数を文字とみなす計算（ジェット）: 条件の行 $mx''=-kx$ を満たす関数の $\frac{dE}{dt}$、正準変数のポアソン括弧
//! $\{f,H\}$、座標変換の連鎖律 $u_r=u_x\cos\theta+u_y\sin\theta$、時刻で変わる場の $\nabla\times\mathbf E=-\frac{\partial\mathbf B}{\partial t}$。
//! 行の読み分けと答えの文は [`super::motions`]。
//!
//! - 動く文字（[`Ring::axes`]）の関数の値と導関数 $x,x',x''$・$E_1,\partial_yE_3$ を、互いに関係の無い文字 [`Jet`] にする
//! - 決めていない関数の値 $V(q)$・$u(x(r,\theta),y(r,\theta))$ は、導関数の番号と引数の組 [`Outer`]。微分は連鎖律
//! - 積分 $\int_{x-ct}^{x+ct}\psi(s)\,ds$ は原始関数の値の差、$\int p\,dx$ は微分すると $p$ になる関数
//! - 条件の等式は、いちばん高い導関数について解いて [`Rule`] にする（1 次のときだけ）。その導関数の先の導関数も、両辺を微分して書き直す
//! - 導関数の無い条件 $\omega^2=\frac km$ は、1 次の文字 1 つについて解く

use std::cell::{Cell, RefCell};

use crate::eval::Params;
use crate::exact::diff::diff;
use crate::exact::solve::collect_syms;
use crate::exact::term::{add, call, mul, neg, pow, sub, Term};
use crate::exact::vanish;
use crate::parser::{BinOp, Expr, Formula, Rel};

/// 1 変数の関数の、どれでもよい引数
const GENERIC: &str = "#a";
pub(super) const POISSON: &str = "poisson";
/// 式の大きさの上限（超えたら答えない）
const LARGE: usize = 6000;
/// 定義・書き直しの入れ子の深さ
const DEEP: usize = 40;

#[derive(Clone, Debug)]
pub(super) enum Val {
    S(Term),
    V([Term; 3]),
    /// 行列（行の数・列の数・成分）
    M(usize, usize, Vec<Term>),
}
use Val::{M, S, V};

/// 動く文字の関数の導関数 1 つ: 名前・成分（スカラーは 0）・動く文字ごとの回数・文字
#[derive(Clone)]
pub(super) struct Jet {
    pub name: String,
    pub part: usize,
    pub order: Vec<u8>,
    pub symbol: String,
}

/// 決めていない関数の、引数の式での値
#[derive(Clone)]
pub(super) struct Outer {
    pub name: String,
    pub order: Vec<u8>,
    pub args: Vec<Term>,
    pub symbol: String,
}

/// 端か中身が動く文字を使う積分 $\int_{lo}^{hi}F(x,s)\,ds$（中身のまま。微分はライプニッツの規則）
#[derive(Clone)]
struct Kernel {
    var: String,
    lo: Term,
    hi: Term,
    body: Term,
    symbol: String,
}

/// 書き直しの決まり: この導関数は `to` に等しい
struct Rule {
    name: String,
    part: usize,
    order: Vec<u8>,
    to: Term,
}

/// 式で決めた行 `E=…`・`H(q,p)=…`
#[derive(Clone)]
pub(super) struct Given {
    pub name: String,
    pub args: Vec<String>,
    pub body: Expr,
}

pub(super) struct Ring<'a> {
    pub params: &'a Params,
    pub axes: Vec<String>,
    pub scalars: Vec<String>,
    pub vectors: Vec<String>,
    /// 引数を書いて使う、決めていない関数
    pub open: Vec<String>,
    /// 引数を書かずに使う、決めていない関数と、その引数（$u(x,y)$ の x, y・括弧 $\{f,g\}$ の正準変数）
    pub hidden: Vec<(String, Vec<String>)>,
    pub given: Vec<Given>,
    /// 点によらないベクトル
    pub still: Vec<String>,
    /// 引数を書かない条件の行 $X''=-\lambda X$ を読む間の、その関数
    pub generic: RefCell<Option<String>>,
    /// $X''=-\lambda X$ の、関数・階数・書き直した式（引数は [`GENERIC`]）
    outer_rules: RefCell<Vec<(String, u8, Term)>>,
    /// $\frac{\partial L}{\partial\dot x}$ の $\dot x$: 渡す名前・関数・階数
    pub slots: Vec<(String, String, u8)>,
    /// 正準変数の組 $(q,p)$
    pub pairs: Vec<(String, String)>,
    /// 行で決めた括弧 $\{f,g\}=\dots$: 2 つの名前と右辺
    pub bracket: Option<(String, String, Expr)>,
    /// 場の計算（∇ が $x,y,z$ の微分）
    pub space: bool,
    /// 平面の場（ベクトルの 3 番目の成分は 0）
    pub flat: bool,
    jets: RefCell<Vec<Jet>>,
    outers: RefCell<Vec<Outer>>,
    kernels: RefCell<Vec<Kernel>>,
    /// 場合分けを読む間の大小: 積分の文字と、それが動く文字より小さいか
    split: RefCell<Option<(String, bool)>>,
    /// 原始関数の名前・積分の文字・中身
    primitives: RefCell<Vec<(String, String, Term)>>,
    rules: RefCell<Vec<Rule>>,
    constants: RefCell<Vec<(String, Term)>>,
    /// 2 乗の決まった文字 $\omega_0^2=\omega^2+\gamma^2$
    squares: RefCell<Vec<(String, Term)>>,
    /// 解いたときに割った式（0 でないとした）
    pub divided: RefCell<Vec<Term>>,
    /// 条件どうしが合わない（0 でない数 = 0 になった）
    pub contradictory: Cell<bool>,
    /// 値の間の関係を、微分した形だけで使っている（値を自由に選べない）
    related: Cell<bool>,
    env: RefCell<Vec<(String, Val)>>,
    depth: Cell<usize>,
}

/// 条件の等式を読んだ結果
#[derive(PartialEq, Debug)]
pub(super) enum Learned {
    /// 書き直しの決まりになった
    Rule,
    /// 文字の間の関係
    Constant,
    /// もう成り立っている
    Nothing,
    Unread,
}

fn digits(k: usize) -> String {
    k.to_string().bytes().map(|b| char::from(b - b'0' + b'a')).collect()
}

pub(super) fn symbols(t: &Term) -> Vec<String> {
    let mut out = Vec::new();
    collect_syms(t, &mut out);
    out.sort();
    out.dedup();
    out
}

fn inverse(t: Term) -> Term {
    pow(t, Term::int(-1))
}

fn expanded(t: &Term) -> Term {
    crate::exact::commands::expand(t)
}

fn dot(a: &[Term; 3], b: &[Term; 3]) -> Term {
    add((0..3).map(|k| mul(vec![a[k].clone(), b[k].clone()])).collect())
}

fn each(v: &[Term; 3], f: impl Fn(&Term) -> Option<Term>) -> Option<[Term; 3]> {
    Some([f(&v[0])?, f(&v[1])?, f(&v[2])?])
}

/// `t` が文字 `s` の 1 次式か
fn solvable(t: &Term, s: &str) -> bool {
    diff(t, s).is_ok_and(|d| !symbols(&expanded(&d)).iter().any(|n| n == s))
}

/// 文字 `s` の 2 乗以上の累乗を $s^2=$ `to` で下げる
fn lowered(t: &Term, s: &str, to: &Term) -> Term {
    let all = |v: &[Term]| v.iter().map(|t| lowered(t, s, to)).collect::<Vec<_>>();
    match t {
        Term::Pow(b, e) if matches!(&**b, Term::Sym(n) if n == s) => match e.as_rat().and_then(crate::exact::num::as_int).and_then(|n| i64::try_from(&n).ok()) {
            Some(n) if n.abs() > 1 => mul(vec![pow(to.clone(), Term::int(n.div_euclid(2))), pow(Term::Sym(s.into()), Term::int(n.rem_euclid(2)))]),
            _ => t.clone(),
        },
        Term::Pow(b, e) => pow(lowered(b, s, to), lowered(e, s, to)),
        Term::Add(v) => add(all(v)),
        Term::Mul(v) => mul(all(v)),
        Term::Fn(f, v) => call(*f, all(v)),
        _ => t.clone(),
    }
}

impl<'a> Ring<'a> {
    pub fn new(params: &'a Params) -> Ring<'a> {
        Ring {
            params,
            axes: Vec::new(),
            scalars: Vec::new(),
            vectors: Vec::new(),
            open: Vec::new(),
            hidden: Vec::new(),
            given: Vec::new(),
            still: Vec::new(),
            generic: RefCell::default(),
            outer_rules: RefCell::default(),
            slots: Vec::new(),
            pairs: Vec::new(),
            bracket: None,
            space: false,
            flat: false,
            jets: RefCell::default(),
            outers: RefCell::default(),
            primitives: RefCell::default(),
            kernels: RefCell::default(),
            split: RefCell::default(),
            rules: RefCell::default(),
            constants: RefCell::default(),
            squares: RefCell::default(),
            divided: RefCell::default(),
            contradictory: Cell::new(false),
            related: Cell::new(false),
            env: RefCell::default(),
            depth: Cell::new(0),
        }
    }

    /// 同じ読み方で、条件をまだ 1 つも入れていない計算
    pub fn blank(&self) -> Ring<'a> {
        Ring {
            axes: self.axes.clone(),
            scalars: self.scalars.clone(),
            vectors: self.vectors.clone(),
            open: self.open.clone(),
            hidden: self.hidden.clone(),
            given: self.given.clone(),
            still: self.still.clone(),
            slots: self.slots.clone(),
            pairs: self.pairs.clone(),
            bracket: self.bracket.clone(),
            space: self.space,
            flat: self.flat,
            ..Ring::new(self.params)
        }
    }

    pub fn jet_of(&self, symbol: &str) -> Option<Jet> {
        self.jets.borrow().iter().find(|j| j.symbol == symbol).cloned()
    }

    pub fn outer_of(&self, symbol: &str) -> Option<Outer> {
        self.outers.borrow().iter().find(|j| j.symbol == symbol).cloned()
    }

    /// 条件を入れずに計算した値 `v`（`plain` の中の値）に、条件の行で書き直す導関数があるか
    pub fn rewrites(&self, plain: &Ring, v: &Val) -> bool {
        let terms: Vec<&Term> = match v {
            S(t) => vec![t],
            V(t) => t.iter().collect(),
            M(_, _, t) => t.iter().collect(),
        };
        let rules = self.rules.borrow();
        terms.iter().flat_map(|t| symbols(t)).filter_map(|s| plain.jet_of(&s)).any(|j| rules.iter().any(|r| r.name == j.name && r.part == j.part && r.order.iter().zip(&j.order).all(|(a, b)| a <= b)))
    }

    /// 値の間の関係（$|\mathbf u|=1$）を条件にしたか
    pub fn relates(&self) -> bool {
        self.related.get()
    }

    /// 関数ごとに、条件が 2 つ以上あるか、値そのものを決める条件か（初期値を自由に選べるとは言えない）
    pub fn tangled(&self) -> bool {
        let rules = self.rules.borrow();
        self.related.get() || rules.iter().enumerate().any(|(k, r)| r.order.iter().all(|o| *o == 0) || rules[..k].iter().any(|s| s.name == r.name && s.part == r.part))
    }

    /// 条件の行が決めている、関数 `name` の導関数の階数
    pub fn solved_order(&self, name: &str) -> Option<u8> {
        self.rules.borrow().iter().filter(|r| r.name == name).map(|r| r.order.iter().sum()).max()
    }

    /// どの条件も、同じ 1 つの軸（時刻）のいちばん高い導関数について解いた形か。初めの値を自由に選べるので、1 点での導関数の値も自由に選べる
    pub fn evolves(&self) -> bool {
        let rules = self.rules.borrow();
        let Some(axis) = rules.first().and_then(|r| r.order.iter().position(|o| *o > 0)) else { return false };
        !self.tangled() && self.constants.borrow().is_empty() && self.squares.borrow().is_empty() && rules.iter().all(|r| {
            let own = r.order[axis];
            own > 0 && r.order.iter().enumerate().all(|(k, o)| k == axis || *o == 0) && symbols(&r.to).iter().filter_map(|s| self.jet_of(s)).all(|j| {
                let top = rules.iter().find(|q| q.name == j.name && q.part == j.part).map(|q| q.order[axis]);
                j.order.iter().sum::<u8>() <= own && top.is_none_or(|t| j.order[axis] < t)
            })
        })
    }

    /// 条件の行 $X''=-\lambda X$ を、どの引数でも使う決まりに
    pub fn learn_outer(&self, t: &Term) -> bool {
        let t = expanded(t);
        let mut all: Vec<Outer> = symbols(&t).iter().filter_map(|s| self.outer_of(s)).filter(|o| o.args == [Term::Sym(GENERIC.into())]).collect();
        all.sort_by_key(|o| o.order[0]);
        let Some(top) = all.pop() else { return false };
        let solved = (|| {
            let c = expanded(&diff(&t, &top.symbol).ok()?);
            if c.is_zero() || symbols(&c).contains(&top.symbol) {
                return None;
            }
            if !c.is_number() {
                self.divided.borrow_mut().push(c.clone());
            }
            let rest = crate::exact::diff::subst_checked(&t, &top.symbol, &Term::zero()).ok()?;
            Some(expanded(&neg(mul(vec![rest, inverse(c)]))))
        })();
        let Some(to) = solved.filter(|_| !self.outer_rules.borrow().iter().any(|r| r.0 == top.name)) else { return false };
        self.outer_rules.borrow_mut().push((top.name, top.order[0], to));
        true
    }

    fn deeper<T>(&self, f: impl FnOnce() -> Option<T>) -> Option<T> {
        if self.depth.get() >= DEEP {
            return None;
        }
        self.depth.set(self.depth.get() + 1);
        let out = f();
        self.depth.set(self.depth.get() - 1);
        out
    }

    fn letter(&self, name: &str, part: usize, order: &[u8]) -> Term {
        let mut jets = self.jets.borrow_mut();
        if let Some(j) = jets.iter().find(|j| j.name == name && j.part == part && j.order == order) {
            return Term::Sym(j.symbol.clone());
        }
        let symbol = format!("fǀj{}", digits(jets.len()));
        jets.push(Jet { name: name.into(), part, order: order.to_vec(), symbol: symbol.clone() });
        Term::Sym(symbol)
    }

    /// 場の値を決める条件 $f=\nabla\cdot\mathbf F$ を、逆向きに（いちばん高い導関数を $f$ で）入れた式
    pub fn turned(&self, t: &Term) -> Option<Term> {
        let rules: Vec<(String, usize, Vec<u8>, Term)> = self.rules.borrow().iter().filter(|r| r.order.iter().all(|o| *o == 0)).map(|r| (r.name.clone(), r.part, r.order.clone(), r.to.clone())).collect();
        let mut now = t.clone();
        for (name, part, order, to) in rules {
            let top = symbols(&to).into_iter().filter_map(|s| self.jet_of(&s)).max_by_key(|j| (j.order.iter().sum::<u8>(), j.order.clone()))?.symbol;
            let c = expanded(&diff(&to, &top).ok()?);
            let rest = expanded(&crate::exact::diff::subst_checked(&to, &top, &Term::zero()).ok()?);
            if c.is_zero() || [&c, &rest].iter().any(|t| symbols(t).contains(&top)) {
                return None;
            }
            let value = mul(vec![sub(self.letter(&name, part, &order), rest), inverse(c)]);
            now = expanded(&crate::exact::diff::subst_checked(&now, &top, &value).ok()?);
        }
        Some(now)
    }

    /// 導関数。条件の行で決まるものは、書き直した式
    pub fn jet(&self, name: &str, part: usize, order: &[u8]) -> Option<Term> {
        let found = self.rules.borrow().iter().find(|r| r.name == name && r.part == part && r.order.iter().zip(order).all(|(a, b)| a <= b)).map(|r| (r.to.clone(), r.order.clone()));
        let Some((to, from)) = found else { return Some(self.letter(name, part, order)) };
        self.deeper(|| {
            let mut t = to;
            for (axis, (a, b)) in from.iter().zip(order).enumerate() {
                for _ in *a..*b {
                    t = self.slope(&t, axis)?;
                }
            }
            self.settle(&t)
        })
    }

    fn outer(&self, name: &str, order: &[u8], args: &[Term]) -> Option<Term> {
        // 原始関数の微分は、積分の中身
        if let Some((_, s, body)) = self.primitives.borrow().iter().find(|p| p.0 == name).cloned() {
            if order[0] > 0 {
                let mut t = body;
                for _ in 1..order[0] {
                    t = self.partial(&t, &s)?;
                }
                return self.put(&t, &[(s, args[0].clone())]);
            }
        }
        let held = self.outer_rules.borrow().iter().find(|r| r.0 == name && args.len() == 1 && order[0] >= r.1).cloned();
        if let Some((_, from, to)) = held {
            return self.deeper(|| {
                let mut t = to;
                for _ in from..order[0] {
                    t = self.partial(&t, GENERIC)?;
                }
                self.put(&t, &[(GENERIC.into(), args[0].clone())])
            });
        }
        let mut all = self.outers.borrow_mut();
        if let Some(o) = all.iter().find(|o| o.name == name && o.order == order && o.args == args) {
            return Some(Term::Sym(o.symbol.clone()));
        }
        let symbol = format!("fǀo{}", digits(all.len()));
        all.push(Outer { name: name.into(), order: order.to_vec(), args: args.to_vec(), symbol: symbol.clone() });
        Some(Term::Sym(symbol))
    }

    /// 動く文字での微分（関数の値も動く）
    pub fn slope(&self, t: &Term, axis: usize) -> Option<Term> {
        if t.size() > LARGE {
            return None;
        }
        let mut out = vec![diff(t, &self.axes[axis]).ok()?];
        for s in symbols(t) {
            let inner = if let Some(mut j) = self.jet_of(&s) {
                j.order[axis] += 1;
                self.jet(&j.name, j.part, &j.order)?
            } else if let Some(o) = self.outer_of(&s) {
                self.chain(&o, |a| self.slope(a, axis))?
            } else if let Some(k) = self.kernel_of(&s) {
                let end = |at: &Term| Some(mul(vec![self.put(&k.body, &[(k.var.clone(), at.clone())])?, self.slope(at, axis)?]));
                let edge = |at: &Term| if self.slope(at, axis)?.is_zero() { Some(Term::zero()) } else { end(at) };
                add(vec![edge(&k.hi)?, neg(edge(&k.lo)?), self.kernel(&k.var, &k.lo, &k.hi, &self.slope(&k.body, axis)?)?])
            } else {
                continue;
            };
            out.push(mul(vec![diff(t, &s).ok()?, inner]));
        }
        Some(add(out))
    }

    fn kernel(&self, var: &str, lo: &Term, hi: &Term, body: &Term) -> Option<Term> {
        let body = expanded(body);
        if body.is_zero() || lo == hi {
            return Some(Term::zero());
        }
        let mut all = self.kernels.borrow_mut();
        if let Some(k) = all.iter().find(|k| k.var == var && k.lo == *lo && k.hi == *hi && k.body == body) {
            return Some(Term::Sym(k.symbol.clone()));
        }
        if body.size() > LARGE {
            return None;
        }
        let symbol = format!("fǀk{}", digits(all.len()));
        all.push(Kernel { var: var.into(), lo: lo.clone(), hi: hi.clone(), body, symbol: symbol.clone() });
        Some(Term::Sym(symbol))
    }

    fn kernel_of(&self, symbol: &str) -> Option<Kernel> {
        self.kernels.borrow().iter().find(|k| k.symbol == symbol).cloned()
    }

    /// まだ積分の残る式か（文字の値で 0 でないとは言えない）
    pub fn unsummed(&self, t: &Term) -> bool {
        symbols(t).iter().any(|s| self.kernel_of(s).is_some() || self.outer_of(s).is_some_and(|o| self.primitives.borrow().iter().any(|p| p.0 == o.name && !symbols(&p.2).iter().any(|s| self.outer_of(s).is_some() || self.jet_of(s).is_some()))))
    }

    /// 端の同じ積分の 1 次式を 1 つの積分にまとめ、中身が 0 なら消す
    pub fn gathered(&self, t: &Term) -> Option<Term> {
        let mut now = t.clone();
        let mut done: Vec<String> = Vec::new();
        loop {
            let all: Vec<Kernel> = symbols(&now).iter().filter_map(|s| self.kernel_of(s)).collect();
            let Some(first) = all.iter().find(|k| !done.contains(&k.symbol)) else { return Some(now) };
            let (mut sum, mut rest) = (Vec::new(), expanded(&now));
            for k in all.iter().filter(|k| k.var == first.var && k.lo == first.lo && k.hi == first.hi) {
                let c = expanded(&diff(&rest, &k.symbol).ok()?);
                if self.unsummed(&c) || symbols(&c).contains(&k.var) {
                    return Some(now);
                }
                sum.push(mul(vec![c, k.body.clone()]));
                rest = crate::exact::diff::subst_checked(&rest, &k.symbol, &Term::zero()).ok()?;
            }
            let body = add(sum);
            let zero = matches!(vanish::decide(&expanded(&body), &Default::default(), &[], self.params), vanish::Zero::Always(_));
            let whole = if zero { Term::zero() } else { self.kernel(&first.var, &first.lo, &first.hi, &body)? };
            done.extend(symbols(&whole).into_iter().filter(|s| self.kernel_of(s).is_some()));
            now = expanded(&add(vec![rest, whole]));
        }
    }

    fn chain(&self, o: &Outer, d: impl Fn(&Term) -> Option<Term>) -> Option<Term> {
        let mut out = Vec::new();
        for (k, a) in o.args.iter().enumerate() {
            let inner = d(a)?;
            if inner.is_zero() {
                continue;
            }
            let mut order = o.order.clone();
            order[k] += 1;
            out.push(mul(vec![self.outer(&o.name, &order, &o.args)?, inner]));
        }
        Some(add(out))
    }

    /// 1 つの文字での偏微分（ほかの文字・関数の値は止める）
    pub fn partial(&self, t: &Term, symbol: &str) -> Option<Term> {
        let mut out = vec![diff(t, symbol).ok()?];
        for s in symbols(t) {
            if let Some(o) = self.outer_of(&s) {
                out.push(mul(vec![diff(t, &s).ok()?, self.chain(&o, |a| self.partial(a, symbol))?]));
            }
        }
        Some(add(out))
    }

    /// 文字に式を入れる（関数の引数の中も）
    pub fn put(&self, t: &Term, with: &[(String, Term)]) -> Option<Term> {
        // 同時に入れるため、一度別の文字に
        let mut out = t.clone();
        for s in symbols(t) {
            if let Some(k) = self.kernel_of(&s) {
                let inner: Vec<(String, Term)> = with.iter().filter(|w| w.0 != k.var).cloned().collect();
                let new = self.kernel(&k.var, &self.put(&k.lo, with)?, &self.put(&k.hi, with)?, &self.put(&k.body, &inner)?)?;
                out = crate::exact::diff::subst_checked(&out, &s, &new).ok()?;
                continue;
            }
            let Some(o) = self.outer_of(&s) else { continue };
            let args: Vec<Term> = o.args.iter().map(|a| self.put(a, with)).collect::<Option<_>>()?;
            if args != o.args {
                let new = self.outer(&o.name, &o.order, &args)?;
                out = crate::exact::diff::subst_checked(&out, &s, &new).ok()?;
            }
        }
        for (k, (n, _)) in with.iter().enumerate() {
            out = crate::exact::diff::subst_checked(&out, n, &Term::Sym(format!("#p{k}"))).ok()?;
        }
        for (k, (_, v)) in with.iter().enumerate() {
            out = crate::exact::diff::subst_checked(&out, &format!("#p{k}"), v).ok()?;
        }
        (!out.has_division_by_zero()).then_some(out)
    }

    /// 条件の行で、書き直せるだけ書き直した式
    pub fn settle(&self, t: &Term) -> Option<Term> {
        let mut now = t.clone();
        for _ in 0..DEEP {
            let mut hit = false;
            for s in symbols(&now) {
                let to = if let Some(j) = self.jet_of(&s) {
                    let held = self.rules.borrow().iter().any(|r| r.name == j.name && r.part == j.part && r.order.iter().zip(&j.order).all(|(a, b)| a <= b));
                    if held { Some(self.jet(&j.name, j.part, &j.order)?) } else { None }
                } else if let Some(o) = self.outer_of(&s) {
                    let args: Vec<Term> = o.args.iter().map(|a| self.settle(a)).collect::<Option<_>>()?;
                    let ruled = self.outer_rules.borrow().iter().any(|r| r.0 == o.name && o.order[0] >= r.1);
                    if args != o.args || ruled { Some(self.outer(&o.name, &o.order, &args)?) } else { None }
                } else {
                    self.constants.borrow().iter().find(|c| c.0 == s).map(|c| c.1.clone())
                };
                if let Some(to) = to {
                    now = crate::exact::diff::subst_checked(&now, &s, &to).ok()?;
                    hit = true;
                }
            }
            if now.size() > LARGE {
                return None;
            }
            if !hit {
                let squares = self.squares.borrow();
                return Some(squares.iter().fold(now, |t, (s, to)| if symbols(&t).contains(s) { lowered(&expanded(&t), s, to) } else { t }));
            }
        }
        None
    }

    /// 条件の等式 `t = 0` を、書き直しの決まりにする
    pub fn learn(&self, t: &Term) -> Learned {
        self.learned(t).unwrap_or(Learned::Unread)
    }

    fn learned(&self, t: &Term) -> Option<Learned> {
        let t = expanded(&self.settle(t)?);
        if t.is_zero() || vanish::vanishes(&t) {
            return Some(Learned::Nothing);
        }
        let all = symbols(&t);
        if all.is_empty() {
            self.contradictory.set(true);
            return None;
        }
        // 関数の引数の中にある文字について解くと、書き直しが終わらない
        let inside: Vec<String> = all.iter().filter_map(|s| self.outer_of(s)).flat_map(|o| o.args.iter().flat_map(symbols).collect::<Vec<_>>()).collect();
        let mut jets: Vec<Jet> = all.iter().filter_map(|s| self.jet_of(s)).collect();
        let solved = |s: &str| -> Option<Term> {
            let c = expanded(&diff(&t, s).ok()?);
            if inside.iter().any(|n| n == s) || c.is_zero() || symbols(&c).iter().any(|n| n == s) {
                return None;
            }
            let rest = expanded(&crate::exact::diff::subst_checked(&t, s, &Term::zero()).ok()?);
            if !c.is_number() {
                self.divided.borrow_mut().push(c.clone());
            }
            let to = expanded(&neg(mul(vec![rest, inverse(c)])));
            (!symbols(&to).iter().any(|n| n == s)).then_some(to)
        };
        if jets.is_empty() {
            // 文字の間の関係。1 文字だけの行 ω≠… は来ない。短い名前より、後ろの名前から
            let free: Vec<&String> = all.iter().filter(|s| self.outer_of(s).is_none() && !self.axes.contains(s) && !self.params.contains_key(*s)).collect();
            for s in free {
                if let Some(to) = solved(s) {
                    self.constants.borrow_mut().push((s.clone(), to));
                    return Some(Learned::Constant);
                }
            }
            for s in all.iter().filter(|s| self.outer_of(s).is_none() && !self.axes.contains(s) && !self.params.contains_key(*s)) {
                let Some(parts) = crate::exact::solve::poly_in(&t, s).filter(|p| p.len() == 3 && p[1].is_zero()) else { continue };
                if parts.iter().any(|p| symbols(p).contains(s)) {
                    continue;
                }
                let to = expanded(&neg(mul(vec![parts[0].clone(), inverse(parts[2].clone())])));
                // その 2 乗が負になる値は、条件に合わない
                self.divided.borrow_mut().push(pow(to.clone(), Term::rat(-1, 2)));
                self.squares.borrow_mut().push((s.clone(), to));
                return Some(Learned::Constant);
            }
            return None;
        }
        if self.space {
            let alone = |j: &Jet| j.order.iter().all(|o| *o == 0) && jets.iter().filter(|k| k.name == j.name).count() == 1 && !self.rules.borrow().iter().any(|r| r.name == j.name && r.part == j.part);
            if let Some(j) = jets.iter().find(|j| alone(j)) {
                if let Some(to) = solved(&j.symbol) {
                    self.rules.borrow_mut().push(Rule { name: j.name.clone(), part: j.part, order: j.order.clone(), to });
                    return Some(Learned::Rule);
                }
            }
        }
        // |u|=1・x²+y²=C: 値の間の関係は、両辺を微分して使う
        if !self.space && self.axes.len() == 1 && jets.iter().all(|j| j.order[0] == 0) && !jets.iter().any(|j| solvable(&t, &j.symbol)) {
            self.related.set(true);
            return self.learned(&self.slope(&t, 0)?);
        }
        // 時刻での微分 → 階数 → 後ろの軸 → 成分 の順に高いもの
        let last = self.axes.len() - 1;
        let time = self.axes.iter().position(|a| a == "t").unwrap_or(last);
        jets.sort_by_key(|j| {
            let total: u8 = j.order.iter().sum();
            let mut key = vec![if self.space { j.order[time] } else { 0 }, total];
            key.extend(j.order.iter().rev());
            key.push(j.part as u8);
            key
        });
        let top = jets.pop()?;
        let to = solved(&top.symbol)?;
        // いちばん高いものが 2 つの関数にあるときは、どちらでもよい
        self.rules.borrow_mut().push(Rule { name: top.name, part: top.part, order: top.order, to });
        Some(Learned::Rule)
    }

    fn given(&self, name: &str) -> Option<&Given> {
        self.given.iter().find(|g| g.name == name)
    }

    fn with<T>(&self, names: Vec<(String, Val)>, f: impl FnOnce() -> Option<T>) -> Option<T> {
        let before = self.env.borrow().len();
        self.env.borrow_mut().extend(names);
        let out = self.deeper(f);
        self.env.borrow_mut().truncate(before);
        out
    }

    fn name(&self, n: &str) -> Option<Val> {
        if let Some(v) = self.env.borrow().iter().rev().find(|e| e.0 == n) {
            return Some(v.1.clone());
        }
        if self.axes.iter().any(|a| a == n) {
            return Some(S(Term::Sym(n.into())));
        }
        let none = vec![0u8; self.axes.len()];
        if let Some(g) = self.given(n) {
            let body = g.body.clone();
            // 前から読んでいる行の名前に隠れないように
            let own = self.env.replace(Vec::new());
            let out = self.deeper(|| self.eval(&body));
            self.env.replace(own);
            return out;
        }
        if self.scalars.iter().any(|a| a == n) {
            return self.jet(n, 0, &none).map(S);
        }
        if self.vectors.iter().any(|a| a == n) {
            return Some(V([self.jet(n, 0, &none)?, self.jet(n, 1, &none)?, if self.flat { Term::zero() } else { self.jet(n, 2, &none)? }]));
        }
        if self.still.iter().any(|a| a == n) {
            return Some(V(["₁", "₂", "₃"].map(|k| Term::Sym(format!("{}{k}", crate::expand::screen_name(n))))));
        }
        if self.generic.borrow().as_deref() == Some(n) {
            return self.outer(n, &[0], &[Term::Sym(GENERIC.into())]).map(S);
        }
        if let Some((_, args)) = self.hidden.iter().find(|h| h.0 == n) {
            let args: Vec<Term> = args.iter().map(|a| self.scalar(&Expr::Var(a.clone()))).collect::<Option<_>>()?;
            return self.outer(n, &vec![0; args.len()], &args).map(S);
        }
        if self.open.iter().any(|a| a == n) {
            return None;
        }
        Some(S(Term::Sym(n.into())))
    }

    pub fn scalar(&self, e: &Expr) -> Option<Term> {
        match self.eval(e)? {
            S(t) => Some(t),
            _ => None,
        }
    }

    fn map(&self, v: Val, f: impl Fn(&Term) -> Option<Term>) -> Option<Val> {
        Some(match v {
            S(t) => S(f(&t)?),
            V(v) => V(each(&v, f)?),
            M(r, c, v) => M(r, c, v.iter().map(f).collect::<Option<_>>()?),
        })
    }

    /// 動く文字 `axis` での微分。軸でない名前なら、その値を持つ文字での偏微分
    fn by(&self, v: Val, var: &str, times: u8) -> Option<Val> {
        if let Some(axis) = self.axes.iter().position(|a| a == var) {
            let mut v = v;
            for _ in 0..times {
                v = self.map(v, |t| self.slope(t, axis))?;
            }
            return Some(v);
        }
        // ∂/∂x（x=r cosθ の行がある座標）
        if let Some(k) = self.hidden.first().and_then(|h| h.1.iter().position(|a| a == var)).filter(|_| self.given(var).is_some()) {
            let mut v = v;
            for _ in 0..times {
                v = self.map(v, |t| self.across(t, k))?;
            }
            return Some(v);
        }
        let symbol = match self.slots.iter().find(|s| s.0 == var) {
            Some((_, name, order)) => {
                let mut at = vec![0; self.axes.len()];
                at[0] = *order;
                self.letter(name, 0, &at)
            }
            None => match self.name(var)? {
                S(t) => t,
                _ => return None,
            },
        };
        let Term::Sym(s) = symbol else { return None };
        let mut v = v;
        for _ in 0..times {
            v = self.map(v, |t| self.partial(t, &s))?;
        }
        Some(v)
    }

    /// 座標 $x=x(r,\theta),\dots$ の `k` 番目での偏微分: $u(x,y)$ の導関数だけの式なら番号を 1 つ上げ、ほかは $\frac{\partial r}{\partial x}=J^{-1}$ で
    fn across(&self, t: &Term, k: usize) -> Option<Term> {
        let all = symbols(t);
        let coordinates = &self.hidden.first()?.1;
        let size = self.axes.len();
        if all.iter().all(|s| !self.axes.contains(s)) {
            let mut out = Vec::new();
            for s in &all {
                let Some(mut o) = self.outer_of(s).filter(|o| o.args.len() == coordinates.len()) else { continue };
                o.order[k] += 1;
                out.push(mul(vec![diff(t, s).ok()?, self.outer(&o.name, &o.order, &o.args)?]));
            }
            return Some(add(out));
        }
        if coordinates.len() != size || size > 3 {
            return None;
        }
        // J_{ij} = ∂x_i/∂r_j、∂r_j/∂x_k は J の余因子 / det
        let j: Vec<Vec<Term>> = coordinates.iter().map(|c| {
            let x = self.scalar(&Expr::Var(c.clone()))?;
            (0..size).map(|a| self.slope(&x, a)).collect::<Option<Vec<_>>>()
        }).collect::<Option<_>>()?;
        fn det(m: &[Vec<Term>]) -> Term {
            if m.is_empty() {
                return Term::one();
            }
            add((0..m.len()).map(|c| {
                let rest: Vec<Vec<Term>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(i, _)| *i != c).map(|(_, t)| t.clone()).collect()).collect();
                mul(vec![Term::int(if c % 2 == 0 { 1 } else { -1 }), m[0][c].clone(), det(&rest)])
            }).collect())
        }
        let whole = vanish::simple(&det(&j), &Default::default());
        let mut out = Vec::new();
        for a in 0..size {
            let minor: Vec<Vec<Term>> = j.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, r)| r.iter().enumerate().filter(|(c, _)| *c != a).map(|(_, t)| t.clone()).collect()).collect();
            let sign = Term::int(if (a + k) % 2 == 0 { 1 } else { -1 });
            out.push(mul(vec![sign, det(&minor), inverse(whole.clone()), self.slope(t, a)?]));
        }
        Some(add(out))
    }

    fn bracketed(&self, a: &Expr, b: &Expr) -> Option<Term> {
        let (a, b) = (self.scalar(a)?, self.scalar(b)?);
        if let Some((f, g, body)) = &self.bracket {
            let body = body.clone();
            let t = self.with(vec![(f.clone(), S(a)), (g.clone(), S(b))], || self.eval(&body))?;
            return if let S(t) = t { Some(t) } else { None };
        }
        let mut out = Vec::new();
        for (q, p) in &self.pairs {
            let d = |t: &Term, v: &str| if let S(t) = self.by(S(t.clone()), v, 1)? { Some(t) } else { None };
            out.push(mul(vec![d(&a, q)?, d(&b, p)?]));
            out.push(neg(mul(vec![d(&a, p)?, d(&b, q)?])));
        }
        Some(add(out))
    }

    /// 場の微分 ∇・∇·・∇×・Δ
    fn nabla(&self, op: &str, a: Val) -> Option<Val> {
        let axis = |k: usize| self.axes.iter().position(|a| a == ["x", "y", "z"][k]);
        let d = |t: &Term, k: usize| match axis(k) {
            Some(a) => self.slope(t, a),
            None => Some(Term::zero()),
        };
        if !self.space {
            return None;
        }
        let lap = |t: &Term| Some(add((0..3).map(|k| d(&d(t, k)?, k)).collect::<Option<_>>()?));
        Some(match (op, a) {
            ("grad", S(t)) => V([d(&t, 0)?, d(&t, 1)?, d(&t, 2)?]),
            ("lap", v) => self.map(v, lap)?,
            ("div", V(v)) => S(add((0..3).map(|k| d(&v[k], k)).collect::<Option<_>>()?)),
            ("rot" | "curl", V(v)) => {
                let part = |i: usize, j: usize| Some(sub(d(&v[j], i)?, d(&v[i], j)?));
                V([part(1, 2)?, part(2, 0)?, part(0, 1)?])
            }
            _ => return None,
        })
    }

    /// 決めていない動く関数 f(x) の値が、合成 h(f(x)) や積分の中にでもあるか（点を入れると、別の点での値になる）
    fn mobile(&self, t: &Term) -> bool {
        symbols(t).iter().any(|s| {
            self.jet_of(s).is_some() || self.outer_of(s).is_some_and(|o| o.args.iter().any(|a| self.mobile(a))) || self.kernel_of(s).is_some_and(|k| [&k.lo, &k.hi, &k.body].iter().any(|t| self.mobile(t)))
        })
    }

    fn applied(&self, name: &str, primes: u8, args: &[Expr]) -> Option<Val> {
        if name == POISSON {
            let [a, b] = args else { return None };
            return self.bracketed(a, b).map(S);
        }
        // (u·∇)G
        if name == "along" {
            let [u, g] = args else { return None };
            let V(u) = self.eval(u)? else { return None };
            let g = self.eval(g)?;
            return self.map(g, |t| {
                let V(d) = self.nabla("grad", S(t.clone()))? else { return None };
                Some(dot(&u, &d))
            });
        }
        let plain = args.len() == self.axes.len() && args.iter().zip(&self.axes).all(|(a, x)| matches!(a, Expr::Var(v) if v == x));
        let moving = self.scalars.iter().chain(&self.vectors).any(|n| n == name);
        if let Some(g) = self.given(name) {
            // y=… の y(0)
            if g.args.is_empty() && args.len() == 1 && self.axes.len() == 1 && primes == 0 {
                let S(at) = self.eval(&args[0])? else { return self.field_at(name, &args[0]) };
                let body = self.name(name)?;
                let still = at == Term::Sym(self.axes[0].clone());
                let with = [(self.axes[0].clone(), at)];
                return self.map(body, |t| (still || !self.mobile(t)).then(|| self.put(t, &with)).flatten());
            }
            // F(r(t)): ベクトル 1 つを、成分の引数に
            if g.args.len() != args.len() && args.len() == 1 && g.args.len() < 4 {
                let V(at) = self.eval(&args[0])? else { return None };
                if g.args.is_empty() {
                    return if primes == 0 { self.field_at(name, &args[0]) } else { None };
                }
                let body = self.name(name)?;
                let with: Vec<(String, Term)> = g.args.iter().zip(at).map(|(n, v)| if let S(Term::Sym(s)) = self.name(n)? { Some((s, v)) } else { None }).collect::<Option<_>>()?;
                return if primes == 0 { self.map(body, |t| self.put(t, &with)) } else { None };
            }
            if g.args.len() != args.len() {
                return None;
            }
            let same = args.iter().zip(&g.args).all(|(a, n)| matches!(a, Expr::Var(v) if v == n));
            if same {
                let v = self.name(name)?;
                return if primes == 0 { Some(v) } else if args.len() == 1 { self.by(v, &g.args[0], primes) } else { None };
            }
            let body = self.name(name)?;
            let body = if primes == 0 { body } else if args.len() == 1 { self.by(body, &g.args[0], primes)? } else { return None };
            // 仮引数が動く関数の名前なら、その値の文字に入れる
            let mut with = Vec::new();
            for (n, a) in g.args.iter().zip(args) {
                let S(Term::Sym(s)) = self.name(n)? else { return None };
                with.push((s, self.scalar(a)?));
            }
            // 点を入れた後の、動く関数 f(x) の導関数は読まない
            let bound: Vec<&String> = g.args.iter().filter(|a| self.axes.contains(a)).collect();
            let fixed = |t: &Term| bound.is_empty() || !self.mobile(t);
            return self.map(body, |t| fixed(t).then(|| self.put(t, &with)).flatten());
        }
        if moving {
            if !plain {
                return None;
            }
            let v = self.name(name)?;
            return if primes == 0 { Some(v) } else if self.axes.len() == 1 { self.by(v, &self.axes[0], primes) } else { None };
        }
        if !self.open.iter().any(|n| n == name) && !self.hidden.iter().any(|h| h.0 == name && h.1.len() == args.len()) {
            return None;
        }
        let args: Vec<Term> = args.iter().map(|a| self.scalar(a)).collect::<Option<_>>()?;
        let mut order = vec![0; args.len()];
        if primes > 0 {
            if args.len() != 1 {
                return None;
            }
            order[0] = primes;
        }
        self.outer(name, &order, &args).map(S)
    }

    /// 引数を書かずに決めた場 $\mathbf F=(x,y)$ の、点 `at` での値
    fn field_at(&self, name: &str, at: &Expr) -> Option<Val> {
        let V(at) = self.eval(at)? else { return None };
        let here = |n: &str| match self.name(n) {
            Some(S(Term::Sym(s))) => s,
            _ => n.to_string(),
        };
        let with: Vec<(String, Term)> = ["x", "y", "z"].iter().map(|n| here(n)).zip(at).collect();
        let body = self.name(name)?;
        self.map(body, |t| self.put(t, &with))
    }

    fn integral(&self, var: &str, args: &[Expr], body: &Expr) -> Option<Val> {
        match args {
            // ∫_0^{2π}…dt: 文字を動かして積分した値
            [lo, hi] if self.axes.len() == 1 && self.axes[0] == var => {
                let (t, lo, hi) = (self.scalar(body)?, self.scalar(lo)?, self.scalar(hi)?);
                if [&t, &lo, &hi].iter().any(|t| symbols(t).iter().any(|s| self.jet_of(s).is_some() || self.outer_of(s).is_some())) || [&lo, &hi].iter().any(|t| symbols(t).iter().any(|s| s == var)) {
                    return None;
                }
                use crate::exact::{definite::definite, limit::Point};
                let (v, _) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || definite(&t, var, &Point::Finite(lo), &Point::Finite(hi), &Default::default()));
                Some(S(v.ok()?))
            }
            // ∫p dx: 微分すると p になる関数
            [] if self.axes.len() == 1 && self.axes[0] == var => {
                let t = self.scalar(body)?;
                let name = format!("∫{t:?}");
                if !self.rules.borrow().iter().any(|r| r.name == name) {
                    self.rules.borrow_mut().push(Rule { name: name.clone(), part: 0, order: vec![1], to: t });
                }
                Some(S(self.letter(&name, 0, &[0])))
            }
            [lo, hi] if !self.axes.iter().any(|a| a == var) => {
                let inner = || self.with(vec![(var.into(), S(Term::Sym(var.into())))], || self.scalar(body));
                let whole = inner();
                // 場合分けのある核 G(x,s) は、s=x で分ける
                let Some(t) = whole else {
                    if self.axes.len() != 1 || self.split.borrow().is_some() {
                        return None;
                    }
                    let here = Term::Sym(self.axes[0].clone());
                    let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
                    if [&lo, &hi].iter().any(|t| symbols(t).contains(&self.axes[0])) {
                        return None;
                    }
                    let half = |less: bool| {
                        self.split.replace(Some((var.to_string(), less)));
                        let t = inner();
                        self.split.replace(None);
                        t
                    };
                    let (below, above) = (half(true)?, half(false)?);
                    return Some(S(add(vec![self.kernel(var, &lo, &here, &below)?, self.kernel(var, &here, &hi, &above)?])));
                };
                // 中身が動く文字を使うと、端だけの式にならない
                if symbols(&t).iter().any(|s| self.axes.contains(s) || self.jet_of(s).is_some()) || symbols(&t).iter().filter_map(|s| self.outer_of(s)).any(|o| o.args.iter().any(|a| symbols(a).iter().any(|s| self.axes.contains(s) || self.jet_of(s).is_some()))) {
                    return self.kernel(var, &self.scalar(lo)?, &self.scalar(hi)?, &t).map(S);
                }
                // 文字と数だけの積分は、計算した値
                let (from, to) = (self.scalar(lo)?, self.scalar(hi)?);
                if [&t, &from, &to].iter().all(|t| symbols(t).iter().all(|s| self.outer_of(s).is_none())) && [&from, &to].iter().all(|t| !symbols(t).iter().any(|s| s == var)) {
                    use crate::exact::{definite::definite, limit::Point};
                    let (v, _) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || definite(&t, var, &Point::Finite(from.clone()), &Point::Finite(to.clone()), &Default::default()));
                    if let Ok(v) = v {
                        return Some(S(v));
                    }
                }
                let name = format!("∫{var}{t:?}");
                if !self.primitives.borrow().iter().any(|p| p.0 == name) {
                    self.primitives.borrow_mut().push((name.clone(), var.into(), t));
                }
                let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
                if lo == hi {
                    return Some(S(Term::zero()));
                }
                Some(S(sub(self.outer(&name, &[0], &[hi])?, self.outer(&name, &[0], &[lo])?)))
            }
            _ => None,
        }
    }

    pub fn eval(&self, e: &Expr) -> Option<Val> {
        Some(match e {
            Expr::Var(n) => self.name(n)?,
            Expr::Num(_) | Expr::Const(_) => S(vanish::expr_with(e, self.params, &[]).ok()?.0),
            Expr::Prime { name, order } if self.generic.borrow().as_deref() == Some(name) => S(self.outer(name, &[*order], &[Term::Sym(GENERIC.into())])?),
            Expr::Prime { name, order } => {
                let v = self.name(name)?;
                // 引数を略した V' は、引数の文字で
                let var = match self.given(name) {
                    Some(g) if g.args.len() == 1 => g.args[0].clone(),
                    _ => self.axes.first()?.clone(),
                };
                if self.axes.len() > 1 && !(self.space && var == "t") {
                    return None;
                }
                self.by(v, &var, *order)?
            }
            Expr::Apply { name, primes, args } => self.applied(name, *primes, args)?,
            Expr::Neg(a) => self.map(self.eval(a)?, |t| Some(neg(t.clone())))?,
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let times = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(n)] if (1.0..=6.0).contains(n) && n.fract() == 0.0 => *n as u8,
                    _ => return None,
                };
                let v = self.eval(body)?;
                // dv/dx（v も x も t で動く）は v'/x'。∂L/∂x も同じ書き方で来るので、速さ v=x' そのもののときだけ
                if args.is_empty() && self.axes.len() == 1 && self.scalars.contains(var) {
                    let moved = |t: &Term| matches!(t, Term::Sym(s) if self.jet_of(s).is_some_and(|j| j.name == *var && j.order[0] > 0));
                    if matches!(&v, S(t) if moved(t)) {
                        let S(pace) = self.by(self.name(var)?, &self.axes[0], 1)? else { return None };
                        if pace.is_zero() {
                            return None;
                        }
                        self.divided.borrow_mut().push(pace.clone());
                        return self.map(self.by(v, &self.axes[0], 1)?, |t| Some(mul(vec![t.clone(), inverse(pace.clone())])));
                    }
                }
                self.by(v, var, times)?
            }
            Expr::Binder { op, var, args, body } if op == "int" => self.integral(var, args, body)?,
            // r × m v は r × (m v)
            Expr::Bin(BinOp::Mul, a, b) if matches!(&**a, Expr::Op { op, args } if op == "cross" && args.len() == 2 && matches!(self.eval(&args[1]), Some(S(_))) && matches!(self.eval(&args[0]), Some(V(_)))) => {
                let Expr::Op { op, args } = &**a else { return None };
                self.eval(&Expr::Op { op: op.clone(), args: vec![args[0].clone(), Expr::Bin(BinOp::Mul, Box::new(args[1].clone()), b.clone())] })?
            }
            // ∇r^n は ∇(r^n)
            Expr::Bin(BinOp::Pow, a, b) if matches!(&**a, Expr::Op { op, args } if (op == "grad" || op == "lap") && args.len() == 1) => {
                let Expr::Op { op, args } = &**a else { return None };
                self.eval(&Expr::Op { op: op.clone(), args: vec![Expr::Bin(BinOp::Pow, Box::new(args[0].clone()), b.clone())] })?
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.eval(a)?, self.eval(b)?);
                match (op, a, b) {
                    (BinOp::Add, S(a), S(b)) => S(add(vec![a, b])),
                    (BinOp::Add, S(a), V(b)) if a.is_zero() => V(b),
                    (BinOp::Sub, S(a), S(b)) => S(sub(a, b)),
                    (BinOp::Add, V(a), V(b)) => V([0, 1, 2].map(|k| add(vec![a[k].clone(), b[k].clone()]))),
                    (BinOp::Sub, V(a), V(b)) => V([0, 1, 2].map(|k| sub(a[k].clone(), b[k].clone()))),
                    (BinOp::Mul, S(a), S(b)) => S(mul(vec![a, b])),
                    (BinOp::Mul, S(a), V(b)) | (BinOp::Mul, V(b), S(a)) => V(b.map(|t| mul(vec![a.clone(), t]))),
                    (BinOp::Mul, V(a), V(b)) => S(dot(&a, &b)),
                    (BinOp::Div, S(a), S(b)) => S(mul(vec![a, inverse(b)])),
                    (BinOp::Div, V(a), S(b)) => V(a.map(|t| mul(vec![t, inverse(b.clone())]))),
                    (BinOp::Pow, S(a), S(b)) => S(pow(a, b)),
                    (BinOp::Mul, M(r, c, m), V(v)) if c <= 3 && r <= 3 => {
                        let mut out = [Term::zero(), Term::zero(), Term::zero()];
                        for (i, o) in out.iter_mut().enumerate().take(r) {
                            *o = add((0..c).map(|j| mul(vec![m[i * c + j].clone(), v[j].clone()])).collect());
                        }
                        V(out)
                    }
                    (BinOp::Mul, S(a), M(r, c, m)) | (BinOp::Mul, M(r, c, m), S(a)) => M(r, c, m.into_iter().map(|t| mul(vec![a.clone(), t])).collect()),
                    (BinOp::Mul, M(r, n, a), M(m, c, b)) if n == m => M(r, c, (0..r * c).map(|k| add((0..n).map(|j| mul(vec![a[k / c * n + j].clone(), b[j * c + k % c].clone()])).collect())).collect()),
                    (BinOp::Add, M(r, c, a), M(p, q, b)) if (r, c) == (p, q) => M(r, c, a.into_iter().zip(b).map(|(a, b)| add(vec![a, b])).collect()),
                    (BinOp::Sub, M(r, c, a), M(p, q, b)) if (r, c) == (p, q) => M(r, c, a.into_iter().zip(b).map(|(a, b)| sub(a, b)).collect()),
                    (BinOp::Pow, V(a), S(b)) if b == Term::int(2) => S(dot(&a, &a)),
                    _ => return None,
                }
            }
            Expr::Call(f, args) => match args.as_slice() {
                [a] => match self.eval(a)? {
                    S(t) => S(call(*f, vec![t])),
                    V(v) if *f == crate::functions::Func::Abs => S(pow(dot(&v, &v), Term::rat(1, 2))),
                    _ => return None,
                },
                _ => S(call(*f, args.iter().map(|a| self.scalar(a)).collect::<Option<_>>()?)),
            },
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("at", [Expr::Op { op, args: inner }, Expr::Var(_), at]) if matches!(op.as_str(), "grad" | "lap") && self.space => {
                    let [Expr::Apply { name, primes, args }] = inner.as_slice() else { return None };
                    if !self.open.contains(name) || args.len() != 1 {
                        return None;
                    }
                    let t = self.outer(name, &[*primes], &[self.scalar(at)?])?;
                    self.nabla(op, S(t))?
                }
                // ∇·(a⊗b) の j 番目は Σ_i ∂_i(a_i b_j)
                ("div", [Expr::Op { op, args }]) if op == "#kron" => {
                    let [a, b] = args.as_slice() else { return None };
                    let (V(a), V(b)) = (self.eval(a)?, self.eval(b)?) else { return None };
                    let row = |j: usize| if let S(t) = self.nabla("div", V(a.clone().map(|t| mul(vec![t, b[j].clone()]))))? { Some(t) } else { None };
                    V([row(0)?, row(1)?, row(2)?])
                }
                ("grad" | "div" | "rot" | "curl" | "lap", [a]) => self.nabla(op, self.eval(a)?)?,
                ("cases", cases) => {
                    let (var, less) = self.split.borrow().clone()?;
                    let here = self.axes.first()?;
                    let holds = |c: &Expr| -> Option<bool> {
                        // 括弧を付けた条件 (x ≤ s) は、論理式で来る
                        let (sign, args) = match c {
                            Expr::Op { op, args } => (op.strip_prefix("rel:")?, args),
                            Expr::Cond(f) => match &**f {
                                Formula::Chain(c) => match c.rels.as_slice() {
                                    [Rel::Lt] => ("<", &c.exprs),
                                    [Rel::Le] => ("≤", &c.exprs),
                                    [Rel::Gt] => (">", &c.exprs),
                                    [Rel::Ge] => ("≥", &c.exprs),
                                    _ => return None,
                                },
                                _ => return None,
                            },
                            _ => return None,
                        };
                        let [Expr::Var(a), Expr::Var(b)] = args.as_slice() else { return None };
                        let name = |n: &String| match self.eval(&Expr::Var(n.clone())) {
                            Some(S(Term::Sym(s))) => Some(s),
                            _ => None,
                        };
                        let (a, b) = (name(a)?, name(b)?);
                        // a < b か
                        let first = if a == var && b == *here { less } else if a == *here && b == var { !less } else { return None };
                        match sign { "<" | "≤" => Some(first), ">" | "≥" => Some(!first), _ => None }
                    };
                    for case in cases {
                        let Expr::Op { args, .. } = case else { return None };
                        let (value, rules) = args.split_first()?;
                        if rules.iter().map(holds).collect::<Option<Vec<_>>>()?.iter().all(|v| *v) {
                            return self.eval(value);
                        }
                    }
                    return None;
                }
                ("norm", [a]) => match self.eval(a)? {
                    V(v) => S(pow(dot(&v, &v), Term::rat(1, 2))),
                    _ => return None,
                },
                ("dot", [a, b]) => match (self.eval(a)?, self.eval(b)?) {
                    (V(a), V(b)) => S(dot(&a, &b)),
                    _ => return None,
                },
                ("cross", [a, b]) => match (self.eval(a)?, self.eval(b)?) {
                    (V(a), V(b)) => {
                        let part = |i: usize, j: usize| sub(mul(vec![a[i].clone(), b[j].clone()]), mul(vec![a[j].clone(), b[i].clone()]));
                        V([part(1, 2), part(2, 0), part(0, 1)])
                    }
                    (S(a), S(b)) => S(mul(vec![a, b])),
                    _ => return None,
                },
                _ => return None,
            },
            Expr::Tuple(v) if v.iter().all(|x| matches!(x, Expr::Num(k) if *k == 0.0)) => S(Term::zero()),
            Expr::Tuple(v) if v.len() == 2 || v.len() == 3 => {
                let mut out = [Term::zero(), Term::zero(), Term::zero()];
                for (k, a) in v.iter().enumerate() {
                    out[k] = self.scalar(a)?;
                }
                V(out)
            }
            Expr::Matrix { rows, cols: 1, items } if *rows == 2 || *rows == 3 => self.eval(&Expr::Tuple(items.clone()))?,
            Expr::Matrix { rows, cols, items } => M(*rows, *cols, items.iter().map(|t| self.scalar(t)).collect::<Option<_>>()?),
            _ => return None,
        })
    }
}
