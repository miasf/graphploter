//! 決めていない数列の、重なった和・積の等式 $\sum_{i=1}^m\sum_{j=1}^na_ib_j=\sum_{i=1}^ma_i\sum_{j=1}^nb_j$・
//! $\sum_{i=1}^n\sum_{j=i}^na_ib_j=\sum_{j=1}^n\sum_{i=1}^ja_ib_j$・$\sum_{k=1}^na_k=\sum_{k=1}^na_{n+1-k}$ を、どの数列でも成り立つと示す。
//!
//! 数列の項 $a_p$ はどれも独立な文字なので、両辺の差は $a_p,b_q,\dots$ の多項式で、等しいのは**どの単項式の係数も 0** のとき。
//!
//! 1. 差を「番号の 1 次不等式の条件・動く番号・項の積・係数」の組の和に開く（和の中の和・積・整数のべきも）
//! 2. 項の番号を $p,q,\dots$ と名付けて、動く番号を消す。項に現れない番号は、多項式の和の公式でたたむ
//! 3. $a_pa_q$ のように同じ数列が 2 つあれば、番号を入れ替えた係数も足す（$a_pa_q=a_qa_p$）
//! 4. $p,q$ と端の番号の大小のどの場合でも、効く条件の係数の和が 0 と示す。起こらない場合は、不等式の消去（整数の丸めつき）で除く
//!
//! 積 $\prod$ は、対数の和に直して同じことをする（$\ln|a_p|$ を独立な文字と見る）。整数でないべき・$\ln$ のある式は、項が正のときだけ使う

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::any_sequence::term;
use super::letters::{number, proved};
use crate::bound::put;
use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel};

/// 場合の数の目安（これを超える文は、示さずに返す）
const CELLS: usize = 60_000;
/// 消去の途中の不等式の数の目安
const ROWS: usize = 3_000;

/// 番号の 1 次式 $\sum c_vv+c$（整数の係数）
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Lin {
    v: BTreeMap<String, i64>,
    c: i64,
}

impl Lin {
    fn number(c: i64) -> Lin {
        Lin { v: BTreeMap::new(), c }
    }

    fn letter(n: &str) -> Lin {
        Lin { v: BTreeMap::from([(n.to_string(), 1)]), c: 0 }
    }

    /// `self`·a + `o`·b
    fn mix(&self, a: i64, o: &Lin, b: i64) -> Option<Lin> {
        let mut v = BTreeMap::new();
        for (n, c) in &self.v {
            v.insert(n.clone(), c.checked_mul(a)?);
        }
        for (n, c) in &o.v {
            let e: &mut i64 = v.entry(n.clone()).or_insert(0);
            *e = e.checked_add(c.checked_mul(b)?)?;
        }
        v.retain(|_, c| *c != 0);
        Some(Lin { v, c: self.c.checked_mul(a)?.checked_add(o.c.checked_mul(b)?)? })
    }

    fn minus(&self, o: &Lin) -> Option<Lin> {
        self.mix(1, o, -1)
    }

    fn plus(&self, c: i64) -> Lin {
        Lin { v: self.v.clone(), c: self.c + c }
    }

    fn of(&self, n: &str) -> i64 {
        self.v.get(n).copied().unwrap_or(0)
    }

    /// 文字 `n` を $l/d$（d > 0）に。全体に d を掛けた式
    fn put(&self, n: &str, l: &Lin, d: i64) -> Option<Lin> {
        let a = self.of(n);
        if a == 0 {
            return Some(self.clone());
        }
        let mut rest = self.clone();
        rest.v.remove(n);
        rest.mix(d, l, a)
    }

    fn expr(&self) -> Expr {
        let num = |c: i64| if c < 0 { Expr::Neg(Box::new(Expr::Num(-c as f64))) } else { Expr::Num(c as f64) };
        let mut out = None;
        for (n, c) in &self.v {
            let one = if *c == 1 { Expr::Var(n.clone()) } else { mul(num(*c), Expr::Var(n.clone())) };
            out = Some(match out {
                None => one,
                Some(e) => add(e, one),
            });
        }
        match out {
            None => num(self.c),
            Some(e) if self.c == 0 => e,
            Some(e) if self.c < 0 => sub(e, Expr::Num(-self.c as f64)),
            Some(e) => add(e, num(self.c)),
        }
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// 不等式 $l\ge0$ の組に、整数の解が無いと言えるか（フーリエ・モツキンの消去）
fn empty(rows: &[Lin]) -> bool {
    let mut all: BTreeMap<BTreeMap<String, i64>, i64> = BTreeMap::new();
    // 係数の最大公約数で割って、定数を切り下げる。同じ左辺なら、きつい方だけ
    fn push(all: &mut BTreeMap<BTreeMap<String, i64>, i64>, l: Lin) -> bool {
        let g = l.v.values().fold(0, |g, c| gcd(g, *c));
        if g == 0 {
            return l.c < 0;
        }
        let v = l.v.into_iter().map(|(n, c)| (n, c / g)).collect_tree();
        let c = l.c.div_euclid(g);
        let old = all.entry(v).or_insert(c);
        *old = (*old).min(c);
        false
    }
    for l in rows {
        if push(&mut all, l.clone()) {
            return true;
        }
    }
    loop {
        // 組み合わせのいちばん少ない文字を消す
        let mut count: BTreeMap<&String, (usize, usize)> = BTreeMap::new();
        for v in all.keys() {
            for (n, c) in v {
                let e = count.entry(n).or_default();
                if *c > 0 { e.0 += 1 } else { e.1 += 1 }
            }
        }
        let Some(n) = count.iter().min_by_key(|(_, (a, b))| a * b).map(|(n, _)| (*n).clone()) else { return false };
        let (with, without): (Vec<_>, Vec<_>) = std::mem::take(&mut all).into_iter().partition(|(v, _)| v.contains_key(&n));
        all = without.into_iter().collect_tree();
        let (up, down): (Vec<Lin>, Vec<Lin>) = with.into_iter().map(|(v, c)| Lin { v, c }).partition(|l| l.of(&n) > 0);
        for a in &up {
            for b in &down {
                let Some(l) = a.mix(-b.of(&n), b, a.of(&n)) else { return false };
                if push(&mut all, l) {
                    return true;
                }
            }
        }
        if all.len() > ROWS {
            return false;
        }
    }
}

/// 数列の項 1 つ（数列でない式を 1 つの文字と見たものも）: 名前と番号
type Atom = (String, Vec<Lin>);

/// $\sum_{\text{動く番号}}[\text{条件}]\cdot\text{係数}\cdot\text{項の積}$
#[derive(Clone, Debug)]
struct Piece {
    conds: Vec<Lin>,
    moving: Vec<String>,
    atoms: Vec<Atom>,
    coef: Expr,
}

struct Reader<'a> {
    params: &'a Params,
    /// 外の番号の文字
    whole: RefCell<Vec<String>>,
    /// 和・積の端が逆順でないこと
    given: RefCell<Vec<Lin>>,
    made: Cell<usize>,
    /// 項が正であることを使ったか
    positive: Cell<bool>,
    /// 絶対値の対数を使ったか
    sizes: Cell<bool>,
}

impl Reader<'_> {
    fn linear(&self, e: &Expr) -> Option<Lin> {
        match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => Some(Lin::number(*v as i64)),
            Expr::Var(n) if self.params.contains_key(n) || crate::expand::is_defined(n) => number(e, self.params).map(|v| v.0).filter(|v| v.fract() == 0.0 && v.abs() < 1e6).map(|v| Lin::number(v as i64)),
            Expr::Var(n) => {
                if !n.starts_with('ǀ') && !self.whole.borrow().contains(n) {
                    self.whole.borrow_mut().push(n.clone());
                }
                Some(Lin::letter(n))
            }
            Expr::Neg(a) => Lin::number(0).minus(&self.linear(a)?),
            Expr::Bin(BinOp::Add, a, b) => self.linear(a)?.mix(1, &self.linear(b)?, 1),
            Expr::Bin(BinOp::Sub, a, b) => self.linear(a)?.minus(&self.linear(b)?),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.linear(a)?, self.linear(b)?);
                let (k, l) = if a.v.is_empty() { (a.c, b) } else if b.v.is_empty() { (b.c, a) } else { return None };
                l.mix(k, &Lin::number(0), 0)
            }
            _ => None,
        }
    }

    fn fresh(&self) -> String {
        self.made.set(self.made.get() + 1);
        format!("ǀi{}", self.made.get())
    }

    /// 決めていない数列の項の、名前と番号
    fn term(&self, e: &Expr) -> Option<(String, Vec<Expr>)> {
        let (n, k) = term(e, self.params)?;
        Some((n, if let Expr::Tuple(v) = k { v } else { vec![k] }))
    }

    /// 数列の項か、それを含む和があるか
    fn moves(&self, e: &Expr) -> bool {
        let hit = Cell::new(false);
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || self.term(x).is_some());
            None
        });
        hit.get()
    }

    /// 和・積の、条件と動く番号を中身の組に付けたもの
    fn ranged(&self, x: &Expr, inner: &dyn Fn(&Expr) -> Option<Vec<Piece>>) -> Option<Vec<Piece>> {
        let (conds, moving, body) = match x {
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (self.linear(lo)?, self.linear(hi)?);
                let v = self.fresh();
                self.order(&lo, &hi)?;
                let at = Lin::letter(&v);
                (vec![at.minus(&lo)?, hi.minus(&at)?], vec![v.clone()], put(body, var, &Expr::Var(v)))
            }
            Expr::Op { op, args } if matches!(op.as_str(), "sumset" | "prodset") => {
                let [_, Expr::Cond(cond), body] = args.as_slice() else { return None };
                let names = summed_letters(x)?;
                let (mut body, mut cond) = (body.clone(), (**cond).clone());
                let mut moving = Vec::new();
                for n in &names {
                    let v = self.fresh();
                    body = put(&body, n, &Expr::Var(v.clone()));
                    cond = cond.rewrite_exprs(&|e| Some(put(e, n, &Expr::Var(v.clone()))));
                    moving.push(v);
                }
                let mut conds = Vec::new();
                self.conditions(&cond, &mut conds)?;
                (conds, moving, body)
            }
            _ => return None,
        };
        let mut out = inner(&body)?;
        for p in &mut out {
            p.conds.extend(conds.iter().cloned());
            p.moving.extend(moving.iter().cloned());
        }
        Some(out)
    }

    /// 外の番号だけの端は、逆順でないとする（空の和はよい）
    fn order(&self, lo: &Lin, hi: &Lin) -> Option<()> {
        let gap = hi.minus(lo)?.plus(1);
        if !gap.v.is_empty() && gap.v.keys().all(|n| !n.starts_with('ǀ')) && !self.given.borrow().contains(&gap) {
            self.given.borrow_mut().push(gap);
        }
        Some(())
    }

    fn conditions(&self, f: &Formula, out: &mut Vec<Lin>) -> Option<()> {
        match f {
            Formula::True => Some(()),
            Formula::And(v) => v.iter().try_for_each(|f| self.conditions(f, out)),
            Formula::Chain(c) => {
                let e = c.exprs.iter().map(|e| self.linear(e)).collect::<Option<Vec<_>>>()?;
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (&e[k], &e[k + 1]);
                    match r {
                        Rel::Le => out.push(b.minus(a)?),
                        Rel::Lt => out.push(b.minus(a)?.plus(-1)),
                        Rel::Ge => out.push(a.minus(b)?),
                        Rel::Gt => out.push(a.minus(b)?.plus(-1)),
                        Rel::Eq => out.extend([a.minus(b)?, b.minus(a)?]),
                    }
                }
                if let (Some(a), Some(b), true) = (e.first(), e.last(), e.len() > 2) {
                    let up = c.rels.iter().all(|r| matches!(r, Rel::Le | Rel::Lt));
                    if up { self.order(a, b)? } else { self.order(b, a)? }
                }
                Some(())
            }
            _ => None,
        }
    }

    /// 式全体を、項の番号の関数 1 つと見る
    fn opaque(&self, head: &str, e: &Expr) -> Option<Vec<Piece>> {
        let (slots, bad) = (RefCell::new(Vec::new()), Cell::new(false));
        let slot = |l: Option<Lin>| match l {
            Some(l) => {
                slots.borrow_mut().push(l);
                Some(Expr::Var(format!("#{}", slots.borrow().len())))
            }
            None => {
                bad.set(true);
                None
            }
        };
        let shape = e.rewrite(&|x| {
            if let Some((n, k)) = self.term(x) {
                let k = k.iter().map(|k| slot(self.linear(k))).collect::<Option<Vec<_>>>()?;
                return Some(Expr::Index { name: n, index: Box::new(Expr::Tuple(k)) });
            }
            match x {
                Expr::Var(n) if n.starts_with('ǀ') || self.whole.borrow().contains(n) => slot(Some(Lin::letter(n))),
                Expr::Binder { .. } => {
                    bad.set(true);
                    None
                }
                Expr::Op { op, .. } if matches!(op.as_str(), "sumset" | "prodset") => {
                    bad.set(true);
                    None
                }
                _ => None,
            }
        });
        (!bad.get()).then(|| vec![Piece { conds: Vec::new(), moving: Vec::new(), atoms: vec![(format!("{head}{shape:?}"), slots.into_inner())], coef: Expr::Num(1.0) }])
    }

    /// 積。動く番号の名前は、組ごとに新しくしてあるものどうし
    fn times(&self, a: &[Piece], b: &[Piece]) -> Vec<Piece> {
        a.iter()
            .flat_map(|p| {
                b.iter().map(move |q| Piece {
                    conds: [p.conds.clone(), q.conds.clone()].concat(),
                    moving: [p.moving.clone(), q.moving.clone()].concat(),
                    atoms: [p.atoms.clone(), q.atoms.clone()].concat(),
                    coef: mul(p.coef.clone(), q.coef.clone()),
                })
            })
            .collect()
    }

    /// 和の組に開く
    fn open(&self, e: &Expr) -> Option<Vec<Piece>> {
        let scaled = |v: Vec<Piece>, f: &dyn Fn(Expr) -> Expr| v.into_iter().map(|p| Piece { coef: f(p.coef.clone()), ..p }).collect::<Vec<_>>();
        if !self.moves(e) {
            return Some(vec![Piece { conds: Vec::new(), moving: Vec::new(), atoms: Vec::new(), coef: e.clone() }]);
        }
        if let Some((n, k)) = self.term(e) {
            let k = k.iter().map(|k| self.linear(k)).collect::<Option<Vec<_>>>()?;
            return Some(vec![Piece { conds: Vec::new(), moving: Vec::new(), atoms: vec![(n, k)], coef: Expr::Num(1.0) }]);
        }
        match e {
            Expr::Neg(a) => Some(scaled(self.open(a)?, &crate::diff::neg)),
            Expr::Bin(BinOp::Add, a, b) => Some([self.open(a)?, self.open(b)?].concat()),
            Expr::Bin(BinOp::Sub, a, b) => Some([self.open(a)?, scaled(self.open(b)?, &crate::diff::neg)].concat()),
            Expr::Bin(BinOp::Mul, a, b) => Some(self.times(&self.open(a)?, &self.open(b)?)),
            Expr::Bin(BinOp::Div, a, b) if !self.moves(b) => Some(scaled(self.open(a)?, &|c| div(c, (**b).clone()))),
            Expr::Bin(BinOp::Div, a, b) => Some(self.times(&self.open(a)?, &self.opaque("1/", b)?)),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (1.0..=6.0).contains(&k)) => {
                let Expr::Num(k) = **k else { return None };
                // 番号の名前が重ならないように、毎回開き直す
                (1..k as u32).try_fold(self.open(a)?, |p, _| Some(self.times(&p, &self.open(a)?)))
            }
            Expr::Binder { op, .. } if op == "sum" => self.ranged(e, &|b| self.open(b)),
            Expr::Op { op, .. } if op == "sumset" => self.ranged(e, &|b| self.open(b)),
            Expr::Call(Func::Ln, v) if v.len() == 1 => {
                self.positive.set(true);
                self.log(&v[0])
            }
            Expr::Call(Func::Log10, v) if v.len() == 1 => {
                self.positive.set(true);
                Some(scaled(self.log(&v[0])?, &|c| div(c, Expr::Call(Func::Ln, vec![Expr::Num(10.0)]))))
            }
            // $|u-v|=|v-u|$ は、2 つの書き方の平均に
            Expr::Call(Func::Abs, v) if matches!(v.as_slice(), [Expr::Bin(BinOp::Sub, ..)]) => {
                let [Expr::Bin(BinOp::Sub, a, b)] = v.as_slice() else { return None };
                let turned = Expr::Call(Func::Abs, vec![Expr::Bin(BinOp::Sub, b.clone(), a.clone())]);
                let mut both = [self.opaque("", e)?, self.opaque("", &turned)?].concat();
                // $|a_i-a_j|$ は、i = j で 0。i < j と i > j に分ける
                let alone = |e: &Expr| self.opaque("", e).and_then(|p| Some((p[0].atoms[0].0.clone(), p[0].atoms[0].1.len())));
                if let (Some(p), Some(q)) = (alone(a), alone(b)) {
                    if p == q && p.1 == 1 {
                        let mut out = Vec::new();
                        for piece in &both {
                            let [i, j] = piece.atoms[0].1.as_slice() else { return None };
                            for gap in [i.minus(j)?, j.minus(i)?] {
                                let mut piece = piece.clone();
                                piece.conds.push(gap.plus(-1));
                                out.push(piece);
                            }
                        }
                        both = out;
                    }
                }
                Some(scaled(both, &|c| div(c, Expr::Num(2.0))))
            }
            e => self.opaque("", e),
        }
    }

    /// $\ln|e|$ の組
    fn log(&self, e: &Expr) -> Option<Vec<Piece>> {
        let scaled = |v: Vec<Piece>, f: &dyn Fn(Expr) -> Expr| v.into_iter().map(|p| Piece { coef: f(p.coef.clone()), ..p }).collect::<Vec<_>>();
        match e {
            Expr::Num(v) if *v == 1.0 => Some(Vec::new()),
            // −1 倍は、文字 $\ln(-1)$ 1 つ分
            Expr::Neg(a) => Some([self.log(a)?, self.opaque("ln ", &Expr::Num(-1.0))?].concat()),
            Expr::Num(v) if *v < 0.0 && *v != -1.0 => self.log(&Expr::Neg(Box::new(Expr::Num(-v)))),
            Expr::Bin(BinOp::Mul, a, b) => Some([self.log(a)?, self.log(b)?].concat()),
            Expr::Bin(BinOp::Div, a, b) => Some([self.log(a)?, scaled(self.log(b)?, &crate::diff::neg)].concat()),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(Constant::E)) => self.open(k),
            Expr::Call(Func::Exp, v) if v.len() == 1 => self.open(&v[0]),
            // a^{b_k}（a > 0）
            Expr::Bin(BinOp::Pow, a, k) if self.moves(k) && !self.moves(a) => {
                self.positive.set(true);
                Some(self.times(&self.open(k)?, &self.log(a)?))
            }
            Expr::Call(Func::Abs, v) if v.len() == 1 => {
                self.sizes.set(true);
                self.log(&v[0])
            }
            Expr::Bin(BinOp::Pow, a, k) if !self.moves(k) => {
                if self.linear(k).is_none() {
                    self.positive.set(true);
                }
                Some(scaled(self.log(a)?, &|c| mul(c, (**k).clone())))
            }
            Expr::Call(Func::Sqrt, v) if v.len() == 1 => {
                self.positive.set(true);
                Some(scaled(self.log(&v[0])?, &|c| div(c, Expr::Num(2.0))))
            }
            Expr::Call(Func::Surd, v) if v.len() == 2 && !self.moves(&v[1]) => {
                self.positive.set(true);
                Some(scaled(self.log(&v[0])?, &|c| div(c, v[1].clone())))
            }
            Expr::Binder { op, .. } if op == "prod" => self.ranged(e, &|b| self.log(b)),
            Expr::Op { op, .. } if op == "prodset" => self.ranged(e, &|b| self.log(b)),
            // (l − 1)! = 1·2·…·(l − 1)
            Expr::Call(Func::Gamma, v) if v.len() == 1 && self.linear(&v[0]).is_some_and(|l| !l.v.is_empty()) => {
                let v = Expr::Binder { op: "prod".into(), var: "ǀj".into(), args: vec![Expr::Num(1.0), sub(v[0].clone(), Expr::Num(1.0))], body: Box::new(Expr::Var("ǀj".into())) };
                self.log(&v)
            }
            // 番号と、数列の項は、番号の付いた 1 つの文字
            e => self.opaque("ln ", e),
        }
    }
}

/// 条件で書いた和 $\sum_{1\le i<j\le n}$ の、動く文字: 書いてある番号と、条件と中身の項の番号の両方に出る、連鎖の端でない文字
pub(super) fn summed_letters(x: &Expr) -> Option<Vec<String>> {
    let Expr::Op { args, .. } = x else { return None };
    let [index, Expr::Cond(cond), body] = args.as_slice() else { return None };
    let mut names = Vec::new();
    index.collect_vars(&mut names);
    let inside = RefCell::new(Vec::new());
    let _ = body.rewrite(&|e| {
        if let Expr::Index { index, .. } = e {
            index.collect_vars(&mut inside.borrow_mut());
        }
        None
    });
    fn walk(f: &Formula, inside: &[String], names: &mut Vec<String>) -> Option<()> {
        match f {
            Formula::True => Some(()),
            Formula::And(v) => v.iter().try_for_each(|f| walk(f, inside, names)),
            Formula::Chain(c) => {
                let edges = if c.exprs.len() > 2 { vec![c.exprs.first()?, c.exprs.last()?] } else { Vec::new() };
                let mut own = Vec::new();
                c.exprs.iter().for_each(|e| e.collect_vars(&mut own));
                own.retain(|v| inside.contains(v) && !names.contains(v) && !edges.iter().any(|e| e.uses_var(v)));
                names.extend(own);
                Some(())
            }
            _ => None,
        }
    }
    walk(cond, &inside.into_inner(), &mut names)?;
    Some(names)
}

/// 動く番号を消した組: 条件・合同式 $l\equiv0\pmod m$・係数
#[derive(Clone, Debug)]
struct Term {
    conds: Vec<Lin>,
    equal: Vec<Lin>,
    cong: Vec<(Lin, i64)>,
    moving: Vec<String>,
    coef: Expr,
}

impl Term {
    fn put(&self, n: &str, l: &Lin, d: i64) -> Option<Term> {
        let all = |v: &[Lin]| v.iter().map(|x| x.put(n, l, d)).collect::<Option<Vec<_>>>();
        let value = if d == 1 { l.expr() } else { div(l.expr(), Expr::Num(d as f64)) };
        Some(Term {
            conds: all(&self.conds)?,
            equal: all(&self.equal)?,
            cong: self.cong.iter().map(|(x, m)| Some(if x.of(n) == 0 { (x.clone(), *m) } else { (x.put(n, l, d)?, m.checked_mul(d)?) })).collect::<Option<_>>()?,
            moving: self.moving.iter().filter(|v| *v != n).cloned().collect(),
            coef: put(&self.coef, n, &value),
        })
    }

    /// 項の番号の等式で、動く番号を消す
    fn solved(mut self) -> Option<Term> {
        loop {
            let found = self.equal.iter().enumerate().flat_map(|(k, l)| self.moving.iter().filter(|v| l.of(v) != 0).map(move |v| (l.of(v).abs(), k, v.clone()))).min();
            let Some((d, k, v)) = found else { break };
            let l = self.equal.remove(k);
            let a = l.of(&v);
            let mut rest = l;
            rest.v.remove(&v);
            // a·v + rest = 0
            let value = rest.mix(-a.signum(), &Lin::number(0), 0)?;
            self = self.put(&v, &value, d)?;
            if d > 1 {
                self.cong.push((value, d));
            }
        }
        for l in std::mem::take(&mut self.equal) {
            self.conds.extend([Lin::number(0).minus(&l)?, l]);
        }
        Some(self)
    }

    /// 残った動く番号の和をたたむ
    fn folded(self) -> Option<Vec<Term>> {
        let Some(v) = self.moving.first().cloned() else { return Some(vec![self]) };
        if self.cong.iter().any(|c| c.0.of(&v) != 0) {
            return None;
        }
        let (own, conds): (Vec<Lin>, Vec<Lin>) = self.conds.iter().cloned().partition(|l| l.of(&v) != 0);
        let (mut low, mut high) = (Vec::new(), Vec::new());
        for l in own {
            let mut rest = l.clone();
            rest.v.remove(&v);
            match l.of(&v) {
                1 => low.push(Lin::number(0).minus(&rest)?),
                -1 => high.push(rest),
                _ => return None,
            }
        }
        low.sort();
        low.dedup();
        high.sort();
        high.dedup();
        let moving: Vec<String> = self.moving[1..].to_vec();
        let closed = |a: &Lin, b: &Lin| -> Option<Expr> {
            match crate::expand::polynomial_coefficients(&self.coef, &v) {
                Some(c) => {
                    let (top, bottom) = (powers(&b.expr(), c.len()), powers(&a.plus(-1).expr(), c.len()));
                    Some(c.into_iter().zip(top.into_iter().zip(bottom)).fold(Expr::Num(0.0), |s, (c, (p, q))| add(s, mul(c, sub(p, q)))))
                }
                // 係数が番号の多項式でなければ、端が 1 通りのときだけ、和のまま
                None => (low.len() == 1 && high.len() == 1).then(|| Expr::Binder { op: "sum".into(), var: v.clone(), args: vec![a.expr(), b.expr()], body: Box::new(self.coef.clone()) }),
            }
        };
        let mut out = Vec::new();
        for (i, a) in low.iter().enumerate() {
            for (j, b) in high.iter().enumerate() {
                let mut conds = conds.clone();
                // いちばん大きい下の端と、いちばん小さい上の端（同じ値なら、番号の若い方）
                for (k, o) in low.iter().enumerate().filter(|(k, _)| *k != i) {
                    conds.push(a.minus(o)?.plus(if k < i { -1 } else { 0 }));
                }
                for (k, o) in high.iter().enumerate().filter(|(k, _)| *k != j) {
                    conds.push(o.minus(b)?.plus(if k < j { -1 } else { 0 }));
                }
                conds.push(b.minus(a)?);
                out.extend(Term { conds, equal: Vec::new(), cong: self.cong.clone(), moving: moving.clone(), coef: closed(a, b)? }.folded()?);
            }
        }
        // 端の無い番号の和は、値が無い
        (!low.is_empty() && !high.is_empty()).then_some(out)
    }
}

/// $S_j(x)=\sum_{t=1}^xt^j$（j = 0, …, n−1。$x\le0$ でも望遠鏡和になる多項式）
fn powers(x: &Expr, n: usize) -> Vec<Expr> {
    let mut out: Vec<Expr> = Vec::new();
    for j in 0..n {
        // (x+1)^{j+1} − 1 = Σ_{i≤j} C(j+1, i) S_i(x)
        let mut e = sub(crate::diff::pow(add(x.clone(), Expr::Num(1.0)), Expr::Num(j as f64 + 1.0)), Expr::Num(1.0));
        let mut choose = 1.0;
        for (i, s) in out.iter().enumerate() {
            e = sub(e, mul(Expr::Num(choose), s.clone()));
            choose = choose * (j as f64 + 1.0 - i as f64) / (i as f64 + 1.0);
        }
        out.push(div(e, Expr::Num(j as f64 + 1.0)));
    }
    out
}

/// 場合分けの仕事
struct Cells<'a> {
    left: Cell<usize>,
    zero: &'a dyn Fn(&Expr) -> bool,
}

impl Cells<'_> {
    /// 条件 `given` の下で、効く係数の和がどこでも 0 か
    fn vanish(&self, given: &[Lin], terms: &[Term]) -> bool {
        if self.left.get() == 0 {
            return false;
        }
        self.left.set(self.left.get() - 1);
        let mut terms = terms.to_vec();
        let mut k = 0;
        while k < terms.len() {
            let Some(g) = terms[k].conds.last().cloned() else {
                k += 1;
                continue;
            };
            let less = Lin::number(-1).minus(&g);
            let Some(less) = less else { return false };
            let with = |l: &Lin| [given, std::slice::from_ref(l)].concat();
            let (yes, no) = (with(&g), with(&less));
            if empty(&yes) {
                terms.remove(k);
            } else if empty(&no) {
                terms[k].conds.pop();
            } else {
                // どちらもあり得る: 分けて調べる
                let drop: Vec<Term> = terms.iter().filter(|t| !t.conds.contains(&g)).cloned().collect();
                let mut keep = terms.clone();
                keep.iter_mut().for_each(|t| t.conds.retain(|c| *c != g));
                return self.vanish(&no, &drop) && self.vanish(&yes, &keep);
            }
        }
        if terms.is_empty() {
            return true;
        }
        let total = terms.into_iter().fold(Expr::Num(0.0), |s, t| add(s, t.coef));
        if (self.zero)(&total) {
            return true;
        }
        // 条件が等式になる文字は、代入してから（$p=q$ の場合だけの係数）
        let mut given = given.to_vec();
        let mut total = total;
        let mut changed = false;
        loop {
            let tight = given.iter().position(|g| !g.v.is_empty() && g.v.values().any(|c| c.abs() == 1) && empty(&[given.as_slice(), &[g.plus(-1)]].concat()));
            let Some(k) = tight else { break };
            let g = given.remove(k);
            let Some((n, c)) = g.v.iter().find(|(_, c)| c.abs() == 1).map(|(n, c)| (n.clone(), *c)) else { break };
            let mut rest = g;
            rest.v.remove(&n);
            let Some(value) = rest.mix(-c, &Lin::number(0), 0) else { return false };
            total = put(&total, &n, &value.expr());
            let Some(next) = given.iter().map(|g| g.put(&n, &value, 1)).collect::<Option<Vec<_>>>() else { return false };
            given = next;
            changed = true;
        }
        changed && (self.zero)(&total)
    }
}

/// 並べ替えの全部（同じ名前の項どうしの番号の入れ替え）
fn orders(names: &[String]) -> Vec<Vec<usize>> {
    fn go(names: &[String], at: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        let k = at.len();
        if k == names.len() {
            out.push(at.clone());
            return;
        }
        for j in 0..names.len() {
            if names[j] == names[k] && !at.contains(&j) {
                at.push(j);
                go(names, at, out);
                at.pop();
            }
        }
    }
    let mut out = Vec::new();
    go(names, &mut Vec::new(), &mut out);
    out
}

/// 形から 0 以上と分かるか
fn sized(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Call(Func::Abs | Func::Exp, _) => true,
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => sized(a) && sized(b),
        Expr::Bin(BinOp::Pow, a, k) => sized(a) || matches!(**k, Expr::Num(k) if k.rem_euclid(2.0) == 0.0),
        Expr::Binder { op, body, .. } if op == "prod" => sized(body),
        _ => false,
    }
}

/// 条件で書いた和 $\sum_{1\le i<j\le n}$ の、連鎖の両端
pub(super) fn edges(x: &Expr) -> Option<(Expr, Expr)> {
    let Expr::Op { op, args } = x else { return None };
    let ("sumset" | "prodset", Some(Expr::Cond(f))) = (op.as_str(), args.get(1)) else { return None };
    let Formula::Chain(c) = &**f else { return None };
    let up = c.exprs.len() > 2 && c.rels.iter().all(|r| matches!(r, Rel::Le | Rel::Lt)) && c.rels.first() == Some(&Rel::Le) && c.rels.last() == Some(&Rel::Le);
    up.then(|| (c.exprs[0].clone(), c.exprs[c.exprs.len() - 1].clone()))
}

/// 条件で書いた和の番号が、どれも上下の端を持つか（外の文字は、どの値でも同じなので 5 と見る）
pub(super) fn bounded(x: &Expr, params: &Params) -> bool {
    let (Some(names), Expr::Op { args, .. }) = (summed_letters(x), x) else { return false };
    let Some(Expr::Cond(cond)) = args.get(1) else { return false };
    let reader = Reader { params, whole: RefCell::default(), given: RefCell::default(), made: Cell::new(0), positive: Cell::new(false), sizes: Cell::new(false) };
    let mut conds = Vec::new();
    if reader.conditions(cond, &mut conds).is_none() {
        return false;
    }
    let outer: Vec<String> = conds.iter().flat_map(|l| l.v.keys().cloned()).filter(|v| !names.contains(v)).collect();
    let Some(conds) = conds.iter().map(|l| outer.iter().try_fold(l.clone(), |l, v| l.put(v, &Lin::number(5), 1))).collect::<Option<Vec<_>>>() else { return false };
    names.iter().all(|v| {
        let far = |sign: i64| Lin { v: BTreeMap::from([(v.clone(), sign)]), c: -1000 };
        [1, -1].into_iter().all(|s| empty(&[conds.as_slice(), &[far(s)]].concat()))
    })
}

/// 端を略した $\sum_{i<j}$・$\sum_i$ の番号に、同じ行のほかの和の端 `ends` を補ったもの
pub(super) fn completed(e: &Expr, ends: &(Expr, Expr), params: &Params, hit: &Cell<bool>) -> Expr {
    e.rewrite(&|x| {
        let Expr::Op { op, args } = x else { return None };
        if !matches!(op.as_str(), "sumset" | "prodset") || bounded(x, params) {
            return None;
        }
        let ([index, Expr::Cond(cond), body], names) = (args.as_slice(), summed_letters(x)?) else { return None };
        hit.set(true);
        let within = |v: &String| Formula::Chain(crate::parser::Chain { exprs: vec![ends.0.clone(), Expr::Var(v.clone()), ends.1.clone()], rels: vec![Rel::Le; 2], pos: vec![0; 3] });
        let mut all: Vec<Formula> = names.iter().map(within).collect();
        if **cond != Formula::True {
            all.push((**cond).clone());
        }
        Some(Expr::Op { op: op.clone(), args: vec![index.clone(), Expr::Cond(Box::new(Formula::And(all))), completed(body, ends, params, hit)] })
    })
}

/// 示せた等式の、使った条件
pub(crate) struct Shown {
    /// どの項も正のとき
    pub positive: bool,
    /// 両辺の対数で比べたか
    pub product: bool,
    /// 使った番号の条件（どれも 0 以上）
    given: Vec<Lin>,
}

/// 番号の文字が、それぞれ `low` の数以上のどの整数でも、[`shown`] の条件（端が逆順でない）を満たすとき
pub(super) fn shown_from(l: &Expr, r: &Expr, low: &[(String, i64)], params: &Params) -> Option<Shown> {
    let found = shown(l, r, params)?;
    let range: Vec<Lin> = low.iter().map(|(n, k)| Lin::letter(n).plus(-k)).collect();
    let safe = found.given.iter().all(|g| Lin::number(-1).minus(g).is_some_and(|less| empty(&[range.as_slice(), &[less]].concat())));
    safe.then_some(found)
}

/// 両辺が、どの数列でも、端が逆順でないどの番号でも等しいと示せるか
pub(crate) fn shown(l: &Expr, r: &Expr, params: &Params) -> Option<Shown> {
    let reader = Reader { params, whole: RefCell::default(), given: RefCell::default(), made: Cell::new(0), positive: Cell::new(false), sizes: Cell::new(false) };
    // 番号の文字を先に集める（中身の n と、端の n を同じ文字に）
    for e in [l, r] {
        index_letters(e, &reader);
    }
    // 積のある等式は、両辺の対数で
    let product = |e: &Expr| {
        let hit = Cell::new(false);
        let _ = e.rewrite(&|x| match x {
            Expr::Call(Func::Ln | Func::Log10, _) => Some(Expr::Num(0.0)),
            Expr::Binder { op, .. } if op == "prod" && reader.moves(x) => {
                hit.set(true);
                None
            }
            Expr::Op { op, .. } if op == "prodset" && reader.moves(x) => {
                hit.set(true);
                None
            }
            _ => None,
        });
        hit.get()
    };
    let product = product(l) || product(r);
    let (a, b) = if product { (reader.log(l)?, reader.log(r)?) } else { (reader.open(l)?, reader.open(r)?) };
    // $\ln|u|$ からは大きさだけが分かるので、どちらの辺も 0 以上と分かるときだけ
    if reader.sizes.get() && !(reader.positive.get() || sized(l) && sized(r)) {
        return None;
    }
    let pieces = a.into_iter().chain(b.into_iter().map(|p| Piece { coef: crate::diff::neg(p.coef.clone()), ..p }));
    // 項の名前の組ごとに
    let mut groups: BTreeMap<Vec<(String, usize)>, Vec<Term>> = BTreeMap::new();
    for mut p in pieces {
        p.atoms.sort();
        let key: Vec<(String, usize)> = p.atoms.iter().map(|a| (a.0.clone(), a.1.len())).collect();
        let mut equal = Vec::new();
        for (j, (_, index)) in p.atoms.iter().enumerate() {
            for (s, l) in index.iter().enumerate() {
                equal.push(l.minus(&Lin::letter(&format!("ǀp{j}ǀ{s}")))?);
            }
        }
        let t = Term { conds: p.conds, equal, cong: Vec::new(), moving: p.moving, coef: p.coef }.solved()?;
        groups.entry(key).or_default().extend(t.folded()?);
    }
    let whole = reader.whole.borrow().clone();
    let zero = |e: &Expr| {
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        free.retain(|v| !params.contains_key(v) && !crate::expand::is_defined(v));
        let ints: Vec<String> = free.iter().filter(|v| v.starts_with('ǀ') || whole.contains(v)).cloned().collect();
        proved(e, &Expr::Num(0.0), &free, &ints, params)
    };
    let cells = Cells { left: Cell::new(CELLS), zero: &zero };
    let mut given = reader.given.borrow().clone();
    // 1/n のある式は、n ≠ 0（n ≧ 0 なら n ≧ 1）
    for e in [l, r] {
        let below = RefCell::new(Vec::new());
        let _ = e.rewrite(&|x| {
            if let Expr::Bin(BinOp::Div, _, b) = x {
                let mut names = Vec::new();
                b.collect_vars(&mut names);
                if !names.is_empty() && names.iter().all(|v| whole.contains(v)) {
                    below.borrow_mut().extend(reader.linear(b));
                }
            }
            None
        });
        for l in below.into_inner() {
            if Lin::number(-1).minus(&l).is_some_and(|less| empty(&[given.as_slice(), &[less]].concat())) {
                given.push(l.plus(-1));
            }
        }
    }
    for (key, terms) in &groups {
        let names: Vec<String> = key.iter().map(|k| k.0.clone()).collect();
        let mut all = Vec::new();
        for order in orders(&names) {
            // 番号の名前を、入れ替えた先の名前に（いったん別の名前を通す）
            for t in terms {
                let mut t = t.clone();
                for (suffix, to) in [("", "′"), ("′", "")] {
                    for (j, (_, n)) in key.iter().enumerate() {
                        for s in 0..*n {
                            let from = if suffix.is_empty() { format!("ǀp{j}ǀ{s}") } else { format!("ǀp{j}ǀ{s}′") };
                            let new = if to.is_empty() { format!("ǀp{j}ǀ{s}") } else { format!("ǀp{}ǀ{s}′", order[j]) };
                            t = t.put(&from, &Lin::letter(&new), 1)?;
                        }
                    }
                }
                all.push(t);
            }
        }
        if !by_remainders(&given, &all, &cells)? {
            return None;
        }
    }
    Some(Shown { positive: reader.positive.get(), product, given })
}

/// 合同式のある文字を、余りごとに分けて
fn by_remainders(given: &[Lin], terms: &[Term], cells: &Cells) -> Option<bool> {
    let m = terms.iter().flat_map(|t| &t.cong).fold(1i64, |m, (_, k)| m / gcd(m, *k) * k);
    let mut names: Vec<String> = terms.iter().flat_map(|t| &t.cong).flat_map(|(l, _)| l.v.keys().cloned()).collect();
    names.sort();
    names.dedup();
    let count = (m as usize).checked_pow(names.len() as u32).filter(|c| *c <= 4096)?;
    for k in 0..count {
        let mut given = given.to_vec();
        let mut terms = terms.to_vec();
        let mut rest = k as i64;
        for n in &names {
            let value = Lin { v: BTreeMap::from([(n.clone(), m)]), c: rest % m };
            rest /= m;
            given = given.iter().map(|g| g.put(n, &value, 1)).collect::<Option<_>>()?;
            terms = terms.iter().map(|t| t.put(n, &value, 1)).collect::<Option<_>>()?;
        }
        // m の倍数の文字だけになった合同式は、定数で決まる
        terms.retain(|t| t.cong.iter().all(|(l, k)| l.c.rem_euclid(*k) == 0));
        if terms.iter().any(|t| t.cong.iter().any(|(l, k)| l.v.values().any(|c| c.rem_euclid(*k) != 0))) {
            return None;
        }
        if !cells.vanish(&given, &terms) {
            return Some(false);
        }
    }
    Some(true)
}

/// 和の端・項の番号の文字を、番号の文字として覚える
fn index_letters(e: &Expr, reader: &Reader) {
    let bound = RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        match x {
            Expr::Binder { var, .. } => bound.borrow_mut().push(var.clone()),
            Expr::Op { op, .. } if matches!(op.as_str(), "sumset" | "prodset") => bound.borrow_mut().extend(summed_letters(x).unwrap_or_default()),
            _ => {}
        }
        None
    });
    let bound = bound.into_inner();
    let mut found = Vec::new();
    let cell = RefCell::new(&mut found);
    let _ = e.rewrite(&|x| {
        match x {
            Expr::Binder { args, .. } => args.iter().for_each(|a| a.collect_vars(&mut cell.borrow_mut())),
            Expr::Index { index, .. } => index.collect_vars(&mut cell.borrow_mut()),
            Expr::Op { op, args } if matches!(op.as_str(), "sumset" | "prodset") => {
                if let Some(Expr::Cond(f)) = args.get(1) {
                    f.collect_vars(&mut cell.borrow_mut());
                }
            }
            _ => {}
        }
        None
    });
    found.retain(|v| !bound.contains(v) && !reader.params.contains_key(v) && !crate::expand::is_defined(v));
    for v in found {
        if !reader.whole.borrow().contains(&v) {
            reader.whole.borrow_mut().push(v);
        }
    }
}
