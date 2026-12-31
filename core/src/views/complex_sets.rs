//! 複素数の集合（文書 26 の SN19）: $\{z \in \mathbb C \mid \text{条件}\}$ を、複素平面（横が実部・縦が虚部）の点の集合
//! $\{(x, y) \mid \text{条件}\}$ に読み替える。読み替えた後は平面の集合なので、∂・閉包・∪・∈・⊆・面積・像は、今までの道がそのまま使える。
//!
//! - [`lift`]: 読んだ論理式の中の複素数の集合を平面の集合に直す（[`crate::parser::parse_formula`]・`parse_set` と、名前の定義を引く
//!   [`crate::expand::set_def`] が呼ぶ）。$z$ を ` Re z` + i ` Im z` に替え、条件を実部と虚部の式に分ける（[`crate::set_image::complex`]）
//!   - $\lvert u\rvert < \lvert v\rvert$ は両辺の 2 乗、$\alpha<\arg u<\beta$ は 1 次の不等式の扇（枝の切れ目に縁の線が出ない）、
//!     $u = v$ は実部と虚部のどちらも等しい、大小は両辺が実数の所だけ
//!   - 複素数の集合と一緒に使った数直線の集合（$A\setminus\{0\}$・$\mathbb C\setminus\mathbb R$・$A\cup\{1+i\}$）は、実軸の上の点の集合
//!   - 数だけの所属 $1+i\in A$・$2\in A$ は、点 $(1,1)$・$(2,0)$ の所属
//! - [`points`]: 方程式 $f(z)=0$ の入る集合を、解の点に直す（描くとき）。多項式・分数式の解は全部（[`zeros`]）、ほかの関数は見えている範囲。
//!   所属は、解の近似値でなく、元の条件から決める
//!
//! $\mathbb C$ を書かない $\{z\mid z^4=1\}$ は、今までどおり実数の集合（画面が「複素数として読む」のボタンを出す）。
//! $\{f(z)\mid z\in\mathbb C,\ \dots\}$・$\{e^{it}\mid\dots\}$ だけの行も、今までの像の道（SN9）のまま

mod condition;
pub(crate) mod counted;
mod homogeneous;
mod ideals;
mod moduli;
pub(crate) mod region;
pub(crate) mod statement;
pub(crate) mod textbook;
pub(crate) mod zeros;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::expand::{set_def, sliders};
use crate::functions::Func;
use crate::logic::{arity, conjuncts};
use crate::parser::{uses_i, BinOp, Constant, Expr, Formula, SetE, Tok, Token};
use crate::set_image::complex::parts;

pub(crate) use zeros::{points, preimages, roots};

/// 平面に直した集合の条件の印（いつも真）の左辺か
pub(crate) fn is_mark(p: &Expr) -> bool {
    matches!(p, Expr::Op { op, .. } if op == ROOT || op == IMAGE || op == PLANE)
}

/// 平面に直した集合の印の命令の名前
pub(crate) const PLANE: &str = "complexplane";
/// 方程式の印 `In(Op{ROOT, [f(z)]}, ℂ)` の命令の名前（いつも真。[`points`] が元の方程式を読むのに使う）
pub(crate) const ROOT: &str = "complexroot";
/// 像の印 `In(Op{IMAGE, [f(z)]}, ℂ)` の命令の名前（いつも真。[`preimages`] が、所属を f(z) = w の解で決めるのに使う）
pub(crate) const IMAGE: &str = "compleximage";
/// 名前の定義をたどる深さ
const DEPTH: usize = 16;

thread_local! {
    /// 定義の表を作っている間は直さない（関数の定義がまだ引けない。使うときに `set_def` が直す）。中身は、行の文から分かる
    /// 複素数の集合の名前（[`beside`] が使う）
    static LATER: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static NESTED: Cell<usize> = const { Cell::new(0) };
    /// 書いたままの文を読んでいるか（[`written`]）
    static WRITTEN: Cell<bool> = const { Cell::new(false) };
    /// 今の問い（[`is_complex`]）で見た名前の答え
    static SEEN: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// [`later`] の間だけ印を立てる
pub(crate) struct Later(Option<Vec<String>>);

impl Drop for Later {
    fn drop(&mut self) {
        LATER.with(|c| *c.borrow_mut() = self.0.take());
    }
}

/// `f` の間に読んだ文は、平面の集合に直さず、書いたままにする（[`statement`] が自分で直す）
pub(crate) fn written<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            WRITTEN.with(|c| c.set(self.0));
        }
    }
    let _back = Back(WRITTEN.with(|c| c.replace(true)));
    f()
}

/// 戻り値を持っている間、[`lift`] は何もしない（[`crate::expand::Defs::parse`]。`src` は定義を集める行の全部）
pub(crate) fn later(src: &str) -> Later {
    // 右辺に ℂ か、複素数の集合の名前がある定義の名前
    let mut names: Vec<String> = Vec::new();
    if src.contains('ℂ') {
        let rows: Vec<(String, &str)> = src.lines().filter_map(|l| l.split_once('=')).map(|(n, right)| (crate::expand::set_def_name(n), right)).collect();
        loop {
            let before = names.len();
            for (name, right) in &rows {
                let used = |n: &String| crate::parser::tokenize(right).is_ok_and(|t| t.iter().any(|t| matches!(&t.tok, Tok::Var(v) if v == n)));
                if !names.contains(name) && (right.contains('ℂ') || names.iter().any(used)) {
                    names.push(name.clone());
                }
            }
            if names.len() == before {
                break;
            }
        }
    }
    Later(LATER.with(|c| c.replace(Some(names))))
}

pub(super) fn is_later() -> bool {
    LATER.with(|c| c.borrow().is_some())
}

fn var(n: String) -> Expr {
    Expr::Var(n)
}

fn re_name(z: &str) -> String {
    format!(" Re {z}")
}

fn im_name(z: &str) -> String {
    format!(" Im {z}")
}

/// 平面に直した集合の印（いつも真）
fn mark() -> Formula {
    Formula::In(Expr::Op { op: PLANE.into(), args: Vec::new() }, SetE::Numbers('ℂ'))
}

/// 名前の値が実数か（決めていない名前は、座標などの実数の変数）
pub(super) fn real_name(n: &str) -> bool {
    sliders().get(n).is_none_or(|v| v.im == 0.0)
}

/// 定義した関数・数の名前を開いた式（開けなければそのまま）
fn open(e: &Expr) -> Expr {
    let needs = Cell::new(false);
    e.rewrite(&|x| {
        let named = match x {
            Expr::Apply { .. } | Expr::Op { .. } | Expr::Prime { .. } | Expr::Index { .. } | Expr::Binder { .. } => true,
            Expr::Var(n) => crate::expand::is_defined(n),
            _ => false,
        };
        needs.set(needs.get() || named);
        None
    });
    let e = if needs.get() { crate::expand::expand(e, &sliders()).unwrap_or_else(|_| e.clone()) } else { e.clone() };
    // 複素数の式の n 乗根は主値（読むときと同じ。計画の #165）
    norms(&e.rewrite(&crate::parser::principal_root))
}

/// $u\overline u$ を $\lvert u\rvert^2$ に（いつも実数と分かる形）
fn norms(e: &Expr) -> Expr {
    let conjugate = |a: &Expr, b: &Expr| matches!(b, Expr::Call(Func::Conj, v) if v.len() == 1 && v[0] == *a);
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Mul, a, b) if conjugate(a, b) || conjugate(b, a) => {
            let u = if conjugate(a, b) { a } else { b };
            Some(Expr::Bin(BinOp::Pow, Box::new(Expr::Call(Func::Abs, vec![norms(u)])), Box::new(Expr::Num(2.0))))
        }
        _ => None,
    })
}

fn both(z: &Expr) -> Expr {
    let (re, im) = parts(&open(z), &real_name);
    Expr::Tuple(vec![re, im])
}

/// 集合が複素数の集合か（名前は定義をたどる）。$\mathbb C$ そのものも
pub(crate) fn is_complex(s: &SetE) -> bool {
    match s {
        SetE::Numbers(c) => *c == 'ℂ',
        // 要素の名前の i（{i² − i ∣ i ∈ (0, 3)}）は、虚数単位でない
        SetE::Builder { point, cond } if uses_i(point) && crate::bound::imaginary_element(point, cond).is_some() => false,
        SetE::Builder { point, cond } => {
            let given = conjuncts(cond);
            if given.contains(&&mark()) {
                return true;
            }
            // 要素が z か、z・i の入った式（値がいつも実数の |z| は、数直線の集合）
            let inputs: Vec<&String> = given.iter().filter_map(|f| if let Formula::In(Expr::Var(v), s) = f { is_complex(s).then_some(v) } else { None }).collect();
            let shown = !matches!(point, Expr::Tuple(_)) && (uses_i(point) || inputs.iter().any(|z| point.uses_var(z)));
            shown && !crate::set_image::complex::always_real(&norms(point), &|n| !inputs.iter().any(|z| *z == n) && real_name(n))
        }
        SetE::Finite(items) => items.iter().any(|e| !matches!(e, Expr::Tuple(_)) && uses_i(e)),
        SetE::Named(n) => {
            // 1 回の問いで、名前ごとに 1 度だけ定義を見る（同じ名前を何度も使う定義の重なりで、時間が倍々に増えないように）
            if let Some(known) = SEEN.with(|m| m.borrow().get(n).copied()) {
                return known;
            }
            let depth = NESTED.with(|c| c.replace(c.get() + 1));
            SEEN.with(|m| m.borrow_mut().insert(n.clone(), false));
            let found = crate::expand::set_def_written(n).is_some_and(|d| is_complex(&d));
            SEEN.with(|m| m.borrow_mut().insert(n.clone(), found));
            NESTED.with(|c| c.set(depth));
            if depth == 0 {
                SEEN.with(|m| m.borrow_mut().clear());
            }
            found
        }
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => is_complex(a) || is_complex(b),
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => is_complex(a),
        SetE::Image(f, a) | SetE::Preimage(f, a) => one_to_one(f) && is_complex(a),
        _ => false,
    }
}

/// 点が組の集合の、座標ごとに複素数を動くか（$\{(z,w)\in\mathbb C^2\mid\dots\}$・$\mathbb C\times\mathbb R$・名前）。複素数の座標が無ければ None
pub(crate) fn complex_axes(s: &SetE) -> Option<Vec<bool>> {
    fn axes(s: &SetE, depth: usize) -> Option<Vec<bool>> {
        if depth > 8 {
            return None;
        }
        let either = |a: &SetE, b: &SetE| match (axes(a, depth + 1), axes(b, depth + 1)) {
            (Some(p), Some(q)) if p.len() == q.len() => Some(p.iter().zip(&q).map(|(x, y)| *x || *y).collect()),
            (p, q) => p.or(q),
        };
        match s {
            SetE::Product(v) => Some(v.iter().map(is_complex).collect()),
            SetE::Named(n) => axes(&crate::expand::set_def_written(n)?, depth + 1),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => either(a, b),
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => axes(a, depth + 1),
            SetE::Finite(v) => {
                let mut rows = v.iter().map(|e| if let Expr::Tuple(p) = e { Some(p.iter().map(uses_i).collect::<Vec<bool>>()) } else { None });
                let first = rows.next()??;
                rows.try_fold(first, |a, b| b.filter(|b| b.len() == a.len()).map(|b| a.iter().zip(&b).map(|(x, y)| *x || *y).collect()))
            }
            SetE::Builder { point: Expr::Tuple(items), cond } => {
                let mut moving: Vec<&String> = Vec::new();
                for f in conjuncts(cond) {
                    match f {
                        Formula::In(Expr::Var(v), s) if is_complex(s) => moving.push(v),
                        Formula::In(Expr::Tuple(p), s) => {
                            let Some(flags) = axes(s, depth + 1).filter(|a| a.len() == p.len()) else { continue };
                            moving.extend(p.iter().zip(flags).filter_map(|(e, c)| if let (Expr::Var(v), true) = (e, c) { Some(v) } else { None }));
                        }
                        _ => {}
                    }
                }
                Some(items.iter().map(|e| uses_i(e) || moving.iter().any(|z| e.uses_var(z))).collect())
            }
            _ => None,
        }
    }
    axes(s, 0).filter(|v| v.iter().any(|c| *c))
}

/// 組 (e₁, …, eₙ) ∈ S を、座標の条件に開いたもの（$\{(x,y)\mid\varphi\}$ なら φ に入れる）。開けない形は None
fn opened(items: &[Expr], s: &SetE, depth: usize) -> Option<Formula> {
    if depth > 8 {
        return None;
    }
    let go = |s: &SetE| opened(items, s, depth + 1);
    Some(match s {
        SetE::Empty => Formula::False,
        SetE::Named(n) => go(&crate::expand::set_def_written(n)?)?,
        SetE::Product(v) if v.len() == items.len() => Formula::And(items.iter().zip(v).map(|(e, s)| Formula::In(e.clone(), s.clone())).collect()),
        SetE::Union(a, b) => Formula::Or(vec![go(a)?, go(b)?]),
        SetE::Inter(a, b) => Formula::And(vec![go(a)?, go(b)?]),
        SetE::Diff(a, b) => Formula::And(vec![go(a)?, Formula::Not(Box::new(go(b)?))]),
        SetE::SymDiff(a, b) => Formula::Xor(Box::new(go(a)?), Box::new(go(b)?)),
        SetE::Finite(v) => Formula::Or(
            v.iter()
                .map(|e| match e {
                    Expr::Tuple(p) if p.len() == items.len() => {
                        Some(Formula::And(items.iter().zip(p).map(|(a, b)| condition::chain(a.clone(), crate::parser::Rel::Eq, b.clone())).collect()))
                    }
                    _ => None,
                })
                .collect::<Option<_>>()?,
        ),
        SetE::Builder { point: Expr::Tuple(names), cond } if names.len() == items.len() => {
            let names: Vec<&String> = names.iter().map(|e| if let Expr::Var(n) = e { Some(n) } else { None }).collect::<Option<_>>()?;
            if names.iter().enumerate().any(|(k, n)| names[..k].contains(n)) {
                return None;
            }
            let flags = complex_axes(s).unwrap_or_else(|| vec![false; items.len()]);
            // ℂ と書いていない座標は実数
            let mut all: Vec<Formula> = items.iter().zip(&flags).filter(|(_, c)| !**c).map(|(e, _)| Formula::In(e.clone(), SetE::Numbers('ℝ'))).collect();
            all.push(crate::logic::substitute(cond, &|n: &str| names.iter().position(|m| *m == n).map(|k| items[k].clone())));
            Formula::And(all)
        }
        _ => return None,
    })
}

/// 数 1 つから数 1 つへの関数の名前か
fn one_to_one(f: &str) -> bool {
    crate::expand::set_def_written(f).is_none() && crate::expand::function_sides(f) == Some((1, 1))
}

/// どの複素数でも 0 にならない式か（値の無い所は、等式も成り立たない）: $e^u$・0 でない数・その積と商と整数乗
fn never_zero(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v != 0.0,
        Expr::Const(_) => true,
        Expr::Neg(a) => never_zero(a),
        Expr::Bin(BinOp::Mul, a, b) => never_zero(a) && never_zero(b),
        // 割る数は、値があれば 0 でない
        Expr::Bin(BinOp::Div, a, _) => never_zero(a),
        Expr::Bin(BinOp::Pow, a, _) => never_zero(a),
        Expr::Call(Func::Exp, _) => true,
        _ => false,
    }
}

/// 「かつ」の中に、どこでも成り立たない等式 $e^x=0$ があるか。$y=0$ のように決まった文字は、ほかの条件に入れて見る（$e^x=y,\ y=0$）
fn nowhere(cond: &Formula) -> bool {
    use crate::parser::Rel;
    let parts = conjuncts(cond);
    let equations: Vec<(&Expr, &Expr)> = parts
        .iter()
        .filter_map(|f| if let Formula::Chain(c) = f { Some(c) } else { None })
        .flat_map(|c| c.rels.iter().enumerate().filter(|(_, r)| **r == Rel::Eq).map(|(k, _)| (&c.exprs[k], &c.exprs[k + 1])))
        .collect();
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let fixed: Vec<&String> = equations.iter().flat_map(|(a, b)| [(a, b), (b, a)]).filter_map(|(a, b)| if let (Expr::Var(n), true) = (a, zero(b)) { Some(n) } else { None }).collect();
    // e の冪のある式だけ（1/z = 0 などは、解の道がわけを言う）
    let powered = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Call(Func::Exp, _)) || matches!(x, Expr::Bin(BinOp::Pow, b, _) if **b == Expr::Const(Constant::E)));
            None
        });
        found.get()
    };
    let put = |e: &Expr| e.substitute(&|n| fixed.iter().any(|m| *m == n).then_some(Expr::Num(0.0)));
    equations.iter().any(|(a, b)| {
        let (a, b) = (put(a), put(b));
        zero(&a) && powered(&b) && never_zero(&b) || zero(&b) && powered(&a) && never_zero(&a)
    })
}

/// 複素数を動く文字のある内包の条件が、どこでも成り立たない等式を含むか
pub(crate) fn vacant(cond: &Formula) -> bool {
    let complex = |s: &SetE| matches!(s, SetE::Numbers('ℂ')) || matches!(s, SetE::Product(v) if v.contains(&SetE::Numbers('ℂ')));
    if !conjuncts(cond).iter().any(|f| matches!(f, Formula::In(_, s) if complex(s))) || !nowhere(cond) {
        return false;
    }
    crate::expand::add_note("e の何乗も、どの複素数でも 0 にならないので、条件をみたす点はありません");
    true
}

/// 書いたまま読む間か（集合を直さない）
pub(crate) fn as_written() -> bool {
    is_later() || WRITTEN.with(Cell::get)
}

/// 論理式の中の複素数の集合を、平面の集合に直す。無ければ None
pub(crate) fn lift(f: &Formula) -> Option<Formula> {
    if is_later() || WRITTEN.with(Cell::get) || !mentions(f) {
        return None;
    }
    let out = match row_member(f) {
        Some(set) => set,
        None => lifted(f, true),
    };
    (out != *f).then_some(out)
}

/// 行の全体が z ∈ A・z ∉ A（z・w・ζ は決めていない名前、A は複素数の集合）なら、その点の全部
fn row_member(f: &Formula) -> Option<Formula> {
    match f {
        Formula::In(Expr::Var(n), s) if matches!(n.as_str(), "z" | "w" | "zeta") && !crate::expand::is_slider(n) && !crate::expand::is_defined(n) => {
            (!matches!(s, SetE::Numbers(_)) && is_complex(s)).then(|| Formula::Set(plane(s)))
        }
        Formula::Not(g) => row_member(g).map(|g| Formula::Not(Box::new(g))),
        _ => None,
    }
}

/// [`lift`] の集合 1 つ（∈ の右・⊆ の両辺・名前の定義）
pub(crate) fn lift_set(s: &SetE) -> Option<SetE> {
    if is_later() || WRITTEN.with(Cell::get) || !mentions(&Formula::Set(s.clone())) {
        return None;
    }
    let out = set(s, false);
    (out != *s).then_some(out)
}

/// 複素数の集合が出てくるか（ほかの行を遅くしないように、木を 1 度見るだけで決める）
pub(crate) fn mentions(f: &Formula) -> bool {
    let two = |a: &Formula, b: &Formula| mentions(a) || mentions(b);
    match f {
        Formula::In(_, s) => is_complex(s) || inside(s),
        Formula::Set(s) => is_complex(s) || inside(s),
        Formula::Not(a) => mentions(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(mentions),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => two(a, b),
        Formula::Big { cond, body, .. } => two(cond, body),
        Formula::Quant { body, range, .. } => mentions(body) || range.as_ref().is_some_and(|r| inside(r) || written_items(r).is_some()),
        _ => false,
    }
}

/// 集合の中（条件・直積の成分など）に、複素数の集合が出てくるか
fn inside(s: &SetE) -> bool {
    match s {
        SetE::Builder { cond, .. } => mentions(cond),
        SetE::Product(v) => v.iter().any(|p| !matches!(p, SetE::Numbers(_)) && (is_complex(p) || inside(p))),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) | SetE::Compose(a, b) => inside(a) || inside(b),
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => inside(a),
        SetE::Inverse(a) | SetE::Image(_, a) | SetE::Preimage(_, a) | SetE::Order(_, a, _) => inside(a),
        _ => false,
    }
}

/// `top` は、行の全体か ∪ の項（$\{f(z)\mid z\in\mathbb C\}$ を今までの像の道に任せる所）
fn lifted(f: &Formula, top: bool) -> Formula {
    // 集合だけの演算 A ∖ {0}・A ∪ [0, 1]: 数直線の集合は実軸の上に
    if !matches!(f, Formula::Set(_) | Formula::Big { .. }) {
        if let Some(whole) = crate::logic::as_set(f) {
            return if is_complex(&whole) { on_plane(f) } else { each(f, top) };
        }
    }
    each(f, top)
}

/// 集合だけの論理式の、集合の全部を平面の集合に
fn on_plane(f: &Formula) -> Formula {
    let go = |g: &Formula| Box::new(on_plane(g));
    match f {
        Formula::Set(s) => Formula::Set(plane(s)),
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::And(v) => Formula::And(v.iter().map(on_plane).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(on_plane).collect()),
        Formula::Xor(a, b) => Formula::Xor(go(a), go(b)),
        Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.clone(), cond: cond.clone(), body: go(body) },
        _ => f.clone(),
    }
}

fn each(f: &Formula, top: bool) -> Formula {
    let go = |g: &Formula| Box::new(lifted(g, false));
    match f {
        Formula::Set(s) => Formula::Set(set(s, top)),
        Formula::In(p, s) => member(p, s),
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| lifted(g, false)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| lifted(g, top)).collect()),
        Formula::Xor(a, b) => Formula::Xor(go(a), go(b)),
        Formula::Iff(a, b) => Formula::Iff(go(a), go(b)),
        Formula::Implies(a, b) => Formula::Implies(go(a), go(b)),
        Formula::Nand(a, b) => Formula::Nand(go(a), go(b)),
        Formula::Nor(a, b) => Formula::Nor(go(a), go(b)),
        Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.clone(), cond: go(cond), body: go(body) },
        // 複素数を並べた集合 G = {1, −1, i, −i} の上の ∀・∃: 要素を 1 つずつ入れる（平面の点に直すと、積 zw が複素数の積でなくなる）
        Formula::Quant { exists, var, range: Some(range), body } if written_items(range).is_some() => {
            let each = |e: &Expr| {
                let put = crate::logic::substitute(body, &|v: &str| (v == var).then(|| e.clone()));
                condition::real(&lifted(&put, false))
            };
            let parts = written_items(range).unwrap_or_default().iter().map(each).collect();
            if *exists { Formula::Or(parts) } else { Formula::And(parts) }
        }
        Formula::Quant { exists, var, range, body } => {
            Formula::Quant { exists: *exists, var: var.clone(), range: range.as_ref().map(|r| Box::new(set(r, false))), body: go(body) }
        }
        _ => f.clone(),
    }
}

/// 頭の ∀・∃ の範囲が、複素数を並べた集合か（[`written_items`]）
pub(crate) fn over_listed(source: &str) -> bool {
    let range = source.split_once('∈').and_then(|(_, r)| {
        let mut depth = 0i32;
        let end = r.char_indices().find(|(_, c)| {
            depth += i32::from("([{⟦⦃".contains(*c)) - i32::from(")]}⟧⦄".contains(*c));
            depth < 0
        })?;
        Some(&r[..end.0])
    });
    let _later = Later(LATER.with(|c| c.replace(Some(Vec::new()))));
    range.is_some_and(|r| crate::parser::parse_set(r, &crate::expand::names()).is_ok_and(|s| written_items(&s).is_some()))
}

/// 複素数を並べた集合（名前は定義をたどる）の、書いたままの要素。虚数単位の入る要素が無い集合・ほかの集合なら None
fn written_items(s: &SetE) -> Option<Vec<Expr>> {
    let mut s = s.clone();
    for _ in 0..DEPTH {
        match s {
            SetE::Named(n) => s = crate::expand::set_def_written(&n)?,
            SetE::Finite(items) => return (items.iter().any(uses_i) && !items.iter().any(|e| matches!(e, Expr::Tuple(_)))).then_some(items),
            _ => return None,
        }
    }
    None
}

/// 所属 p ∈ S。S が複素数の集合で p が数 1 つなら、点 (Re p, Im p) の所属
fn member(p: &Expr, s: &SetE) -> Formula {
    if matches!(s, SetE::Numbers(_)) || !is_complex(s) {
        return Formula::In(p.clone(), set(s, false));
    }
    let point = match p {
        Expr::Tuple(_) => p.clone(),
        Expr::Var(n) if crate::expand::defined_point(n).is_some() => p.clone(),
        _ => both(p),
    };
    Formula::In(point, closed(s).unwrap_or_else(|| plane(s)))
}

/// 式の集合 {f(t) ∣ 条件} の入った集合 s を、実部と虚部だけの条件（∃ の無い条件）の平面の集合に（文書 34 の NS4）。
/// 式の集合が無いか、f(t) = w が解けなければ None（今までの道）
fn closed(s: &SetE) -> Option<SetE> {
    has_image(s, 0).then(|| condition_set(s))?
}

fn condition_set(s: &SetE) -> Option<SetE> {
    let (x, y) = (var(re_name("z")), var(im_name("z")));
    // 条件の中に複素数を動く ∃・∀ があるなら、実数の ∃・∀ が残ってもよい（今までの道は、実数だけを動かす）
    let f = region::region(s, &x, &y).filter(|f| region::is_closed(f) || has_complex_quantifier(s, 0))?;
    Some(on_condition(x, y, f))
}

/// 複素数の集合の文が、実部と虚部のそれぞれ別の数の集合への所属だけで決まるなら、その 2 つの文字（$\{a+bi\mid a,b\in\mathbb Q\}$ は ℚ と ℚ）
pub(crate) fn number_sides(text: &str) -> Option<[char; 2]> {
    let s = written(|| crate::parser::parse_set(text, &crate::expand::names())).ok()?;
    if !is_complex(&s) {
        return None;
    }
    let (x, y) = (re_name("z"), im_name("z"));
    let f = region::region(&s, &var(x.clone()), &var(y.clone()))?;
    let mut out = ['ℝ', 'ℝ'];
    for g in conjuncts(&f) {
        match g {
            Formula::True => {}
            Formula::In(Expr::Var(n), SetE::Numbers(c)) if *n == x && out[0] == 'ℝ' => out[0] = *c,
            Formula::In(Expr::Var(n), SetE::Numbers(c)) if *n == y && out[1] == 'ℝ' => out[1] = *c,
            _ => return None,
        }
    }
    Some(out)
}

/// 平面の点 (x, y) の条件 f の集合
fn on_condition(x: Expr, y: Expr, f: Formula) -> SetE {
    let real = |v: &Expr| Formula::In(v.clone(), SetE::Numbers('ℝ'));
    let cond = condition::and(vec![mark(), real(&x), real(&y), f]);
    match cond {
        Formula::False => SetE::Diff(Box::new(plane(&SetE::Numbers('ℂ'))), Box::new(plane(&SetE::Numbers('ℂ')))),
        cond => SetE::Builder { point: Expr::Tuple(vec![x, y]), cond: Box::new(cond) },
    }
}

/// 条件の中に、複素数を動く ∃・∀ があるか（名前の定義もたどる）
fn has_complex_quantifier(s: &SetE, depth: usize) -> bool {
    let go = |s: &SetE| has_complex_quantifier(s, depth + 1);
    match s {
        SetE::Builder { cond, .. } => statement::over_complex(cond),
        SetE::Named(n) => depth < DEPTH && crate::expand::set_def_written(n).is_some_and(|d| go(&d)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
        SetE::Complement(a) => go(a),
        _ => false,
    }
}

/// 要素が式の、複素数の集合があるか
fn has_image(s: &SetE, depth: usize) -> bool {
    let go = |s: &SetE| has_image(s, depth + 1);
    match s {
        SetE::Builder { point, cond } => is_complex(s) && (!matches!(point, Expr::Var(_) | Expr::Tuple(_)) || statement::over_complex(cond)),
        SetE::Named(n) => depth < DEPTH && crate::expand::set_def_written(n).is_some_and(|d| go(&d)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
        SetE::Complement(a) => go(a),
        SetE::Image(..) => is_complex(s),
        _ => false,
    }
}

/// 終わりの無い ⋃・⋂ を極限の条件に直した平面の集合 `s` に、もとが複素数の集合 `each` なら印を付ける
pub(crate) fn marked(s: SetE, each: &SetE) -> SetE {
    match s {
        // ℂ² の集合なら、点の成分は複素数（書かないと、実数の点だけの集合になる）
        SetE::Builder { point, cond } if tuples(each).is_some() => {
            let own = tuples(each).map(|s| Formula::In(point.clone(), s));
            let cond = match own { Some(o) if !conjuncts(&cond).contains(&&o) => condition::and(vec![o, *cond]), _ => *cond };
            SetE::Builder { point, cond: Box::new(cond) }
        }
        SetE::Builder { point, cond } if is_complex(each) && !conjuncts(&cond).contains(&&mark()) => SetE::Builder { point, cond: Box::new(condition::and(vec![mark(), *cond])) },
        s => s,
    }
}

/// 条件に $(z,w)\in\mathbb C^2$ のある集合なら、その $\mathbb C^2$
fn tuples(s: &SetE) -> Option<SetE> {
    let whole = |s: &SetE| matches!(s, SetE::Product(v) if v.len() > 1 && v.iter().all(|x| *x == SetE::Numbers('ℂ')));
    match s {
        SetE::Builder { point: point @ Expr::Tuple(_), cond } => conjuncts(cond).into_iter().find_map(|f| match f { Formula::In(p, d) if p == point && whole(d) => Some(d.clone()), _ => None }),
        SetE::Named(n) => tuples(&crate::expand::set_def_written(n).filter(|d| !matches!(d, SetE::Named(_)))?),
        _ => None,
    }
}

/// ⋃・⋂ の条件の、番号ごとの集合
pub(crate) fn each_of(f: &Formula) -> Option<SetE> {
    match f {
        Formula::In(Expr::Tuple(_), s) => Some(s.clone()),
        Formula::Big { body, .. } | Formula::Quant { body, .. } => each_of(body),
        Formula::And(v) => v.last().and_then(each_of),
        Formula::Implies(_, b) => each_of(b),
        _ => None,
    }
}

/// 複素数の集合の終わりの無い ⋃・⋂ `big`（点 `point` の条件）を、番号の無い条件に。直せなければ None
pub(crate) fn endless(point: &Expr, big: &Formula) -> Option<SetE> {
    let Formula::Big { body, .. } = big else { return None };
    let (Formula::In(_, each), Expr::Tuple(at)) = (&**body, point) else { return None };
    let [x, y] = at.as_slice() else { return None };
    if !is_complex(each) {
        return None;
    }
    let s = SetE::Builder { point: point.clone(), cond: Box::new(condition::and(vec![mark(), big.clone()])) };
    let f = region::region(&s, x, y).filter(region::is_closed)?;
    Some(SetE::Builder { point: point.clone(), cond: Box::new(condition::and(vec![mark(), f])) })
}

/// 名前の定義が ℂ そのものか（名前の名前もたどる）
fn names_plane(name: &str) -> bool {
    let mut name = name.to_string();
    for _ in 0..DEPTH {
        match crate::expand::set_def_written(&name) {
            Some(SetE::Numbers('ℂ')) => return true,
            Some(SetE::Named(next)) => name = next,
            _ => return false,
        }
    }
    false
}

/// 複素数の集合と並ぶ集合を、平面の集合に（数直線の集合は実軸の上に置く）
fn plane(s: &SetE) -> SetE {
    let bx = |a: &SetE| Box::new(plane(a));
    match s {
        SetE::Union(a, b) => SetE::Union(bx(a), bx(b)),
        SetE::Inter(a, b) => SetE::Inter(bx(a), bx(b)),
        SetE::Diff(a, b) => SetE::Diff(bx(a), bx(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(bx(a), bx(b)),
        SetE::Complement(a) => SetE::Complement(bx(a)),
        SetE::Boundary(a) => SetE::Boundary(bx(a)),
        SetE::Closure(a) => SetE::Closure(bx(a)),
        SetE::Interior(a) => SetE::Interior(bx(a)),
        SetE::Exterior(a) => SetE::Exterior(bx(a)),
        SetE::Empty => SetE::Empty,
        SetE::Numbers('ℂ') => {
            let (a, b) = (var(re_name("z")), var(im_name("z")));
            let real = |v: &Expr| Formula::In(v.clone(), SetE::Numbers('ℝ'));
            let cond = Formula::And(vec![mark(), real(&a), real(&b)]);
            SetE::Builder { point: Expr::Tuple(vec![a, b]), cond: Box::new(cond) }
        }
        SetE::Finite(items) => SetE::Finite(items.iter().map(|e| if matches!(e, Expr::Tuple(_)) { e.clone() } else { both(e) }).collect()),
        // ℂ に付けた名前（A = ℂ、B = A）も、実軸でなく平面の全体（文書 34 の NS1）
        SetE::Named(n) if names_plane(n) => plane(&SetE::Numbers('ℂ')),
        _ => {
            let t = set(s, false);
            match arity(&t, &set_def) {
                Ok(1) => SetE::Product(vec![t, SetE::Finite(vec![Expr::Num(0.0)])]),
                _ => t,
            }
        }
    }
}

fn set(s: &SetE, top: bool) -> SetE {
    let bx = |a: &SetE| Box::new(set(a, false));
    match s {
        SetE::Builder { point, cond } => builder(point, cond, top),
        SetE::Finite(items) if is_complex(s) && !items.is_empty() => plane(s),
        SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..) if is_complex(s) => plane(s),
        SetE::Complement(_) | SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_) if is_complex(s) => plane(s),
        SetE::Union(a, b) => SetE::Union(Box::new(set(a, top)), Box::new(set(b, top))),
        SetE::Inter(a, b) => SetE::Inter(bx(a), bx(b)),
        SetE::Diff(a, b) => SetE::Diff(bx(a), bx(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(bx(a), bx(b)),
        SetE::Complement(a) => SetE::Complement(bx(a)),
        SetE::Boundary(a) => SetE::Boundary(bx(a)),
        SetE::Closure(a) => SetE::Closure(bx(a)),
        SetE::Interior(a) => SetE::Interior(bx(a)),
        SetE::Exterior(a) => SetE::Exterior(bx(a)),
        SetE::Product(v) => SetE::Product(v.iter().map(|p| set(p, false)).collect()),
        // f(A) = {f(z) ∣ z ∈ A}・f⁻¹(B) = {z ∣ f(z) ∈ B}
        SetE::Image(f, a) if is_complex(s) => {
            let z = var("z".into());
            let value = Expr::Apply { name: f.clone(), primes: 0, args: vec![z.clone()] };
            builder(&value, &Formula::In(z, (**a).clone()), false)
        }
        SetE::Preimage(f, b) if is_complex(s) => {
            let z = var("z".into());
            let value = Expr::Apply { name: f.clone(), primes: 0, args: vec![z.clone()] };
            builder(&z.clone(), &Formula::And(vec![Formula::In(z, SetE::Numbers('ℂ')), Formula::In(value, (**b).clone())]), false)
        }
        _ => s.clone(),
    }
}

/// 条件が複素数を動くと決めた文字
pub(crate) fn moving(cond: &Formula) -> Vec<String> {
    conjuncts(cond).into_iter().filter_map(|f| match f {
        Formula::In(Expr::Var(z), s) if is_complex(s) => Some(z.clone()),
        _ => None,
    }).collect()
}

/// 内包 {要素 ∣ 条件}
fn builder(point: &Expr, cond: &Formula, top: bool) -> SetE {
    if uses_i(point) && crate::bound::imaginary_element(point, cond).is_some() {
        return SetE::Builder { point: point.clone(), cond: Box::new(cond.clone()) };
    }
    // 数列の項の番号を動かす量化は、項の中の z が見えるように、先に番号ごとに開く
    let moving = moving(cond);
    let settled = crate::recurrence_rule::settled(cond, &moving);
    let cond = settled.as_ref().unwrap_or(cond);
    let unrolled = |f: &Formula| match f {
        Formula::Quant { exists, var, range: Some(range), body } => crate::logic::term_by_term(*exists, var, range, body, &moving),
        _ => None,
    };
    let opened = Formula::And(conjuncts(cond).into_iter().flat_map(|f| match unrolled(f) {
        Some(Formula::And(v)) => v,
        Some(g) => vec![g],
        None => vec![f.clone()],
    }).collect());
    let cond = if conjuncts(cond).into_iter().any(|f| matches!(f, Formula::Quant { .. })) { &opened } else { cond };
    let given = conjuncts(cond);
    let plain = || SetE::Builder { point: point.clone(), cond: Box::new(lifted(cond, false)) };
    if given.contains(&&mark()) {
        return SetE::Builder { point: point.clone(), cond: Box::new(cond.clone()) };
    }
    // 文字が限り無く動く式の集合（re^{iθ}・e^w・a + bi）は、像の標本では画面の隅・縁・抜けた点が出ないので、平面の条件に（文書 34 の NS4）
    if let Some(s) = region::endless_image(point, cond) {
        return s;
    }
    // 条件が z ∈ S（S は複素数の集合）と宣言した名前
    let mut inputs: Vec<&String> = Vec::new();
    let mut only_numbers = true;
    for f in &given {
        match f {
            Formula::In(Expr::Var(z), s) if is_complex(s) => {
                only_numbers &= matches!(s, SetE::Numbers(_));
                if !inputs.contains(&z) {
                    inputs.push(z);
                }
            }
            f => only_numbers &= !mentions(f),
        }
    }
    let named = matches!(point, Expr::Var(z) if inputs.contains(&z));
    let single = !matches!(point, Expr::Tuple(_));
    // 要素が式の像は、行の全体なら今までの道（SN9）
    if (inputs.is_empty() && !(single && uses_i(point))) || (top && only_numbers && !named) {
        return plain();
    }
    let put = |n: &str| {
        inputs.iter().any(|z| *z == n).then(|| {
            let im = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(var(im_name(n))));
            Expr::Bin(BinOp::Add, Box::new(var(re_name(n))), Box::new(im))
        })
    };
    // 名前 ζ の集合の中の ζ(ζ − 1) は、ゼータ関数でなく積
    let zeta = inputs.iter().any(|z| *z == "zeta");
    let open = |e: &Expr| {
        let product = |x: &Expr| match x {
            Expr::Call(Func::Zeta, args) if zeta && args.len() == 1 => Some(Expr::Bin(BinOp::Mul, Box::new(var("zeta".into())), Box::new(args[0].clone()))),
            _ => None,
        };
        open(&e.rewrite(&product))
    };
    let value = open(point).substitute(&put);
    let point = match &value {
        Expr::Tuple(items) => {
            let split: Vec<(Expr, Expr)> = items.iter().map(|e| parts(e, &real_name)).collect();
            // 組の成分は実数だけ（(z, t) は 3 成分。今までの道の誤りのまま）
            if !split.iter().all(|(_, im)| condition::vanishes(im)) {
                return plain();
            }
            Expr::Tuple(split.into_iter().map(|(re, _)| re).collect())
        }
        e => {
            let (re, im) = parts(e, &real_name);
            // |z| のような実数の像は、数直線の集合
            if !named && !uses_i(e) || condition::vanishes(&im) && condition::plainly_real(e) {
                re
            } else {
                Expr::Tuple(vec![re, im])
            }
        }
    };
    let rest: Vec<Formula> = given.iter().map(|f| crate::logic::substitute(&f.rewrite_exprs(&|e| Some(open(e))), &put)).collect();
    let mut all = Vec::new();
    if matches!(point, Expr::Tuple(_)) {
        all.push(mark());
        if single && !named && inputs.len() == 1 {
            all.push(Formula::In(Expr::Op { op: IMAGE.into(), args: vec![value.clone()] }, SetE::Numbers('ℂ')));
        }
    }
    all.extend(inputs.iter().flat_map(|z| [re_name(z), im_name(z)]).map(|n| Formula::In(var(n), SetE::Numbers('ℝ'))));
    // $\{\operatorname{Re}z\mid|z|=1\}$ の要素は、文字 1 つでも条件の点でなく、式の値（虚部は動く）
    let point = match point {
        Expr::Var(n) => Expr::Bin(BinOp::Add, Box::new(Expr::Num(0.0)), Box::new(var(n))),
        p => p,
    };
    match condition::real(&Formula::And(rest)) {
        Formula::True => {}
        Formula::And(v) => all.extend(v),
        f => all.push(f),
    }
    SetE::Builder { point, cond: Box::new(Formula::And(all)) }
}

/// 比べる 2 つの集合 A ⊆ B の、どちらかが複素数の集合なら、両方を平面の集合に（方程式の集合は解の点に）。ℂ そのものと数の集合の比べは None
pub(crate) fn pair(a: &SetE, b: &SetE, params: &crate::eval::Params) -> Option<(SetE, SetE)> {
    let whole = |s: &SetE| matches!(s, SetE::Numbers(_));
    let complex = |s: &SetE| !whole(s) && is_complex(s);
    if !complex(a) && !complex(b) {
        return None;
    }
    let ready = |s: &SetE| zeros::set(&plane(s), params);
    Some((ready(a), ready(b)))
}

/// 比べる 2 つの集合のどちらかが、見えている範囲の解だけを並べたものか（範囲の外の点を、反例にしない）
pub(crate) fn only_in_view(a: &SetE, b: &SetE, params: &crate::eval::Params) -> bool {
    [a, b].into_iter().any(|s| !matches!(s, SetE::Numbers(_)) && is_complex(s) && zeros::partial(&plane(s), params))
}

/// 式の中に書いたままの複素数の集合（$\lambda(\{z\in\mathbb C\mid\dots\})$ の引数）なら、平面の集合に直したもの
pub(crate) fn planar(s: &SetE) -> Option<SetE> {
    let t = (!matches!(s, SetE::Numbers(_)) && is_complex(s)).then(|| plane(s))?;
    (t != *s).then_some(t)
}

/// 字句の `at` の括弧が、∪・∩・∖・△ のとなりにあって、行に複素数の集合があるか（区間として読む所）
pub(crate) fn beside(toks: &[Token], at: usize) -> bool {
    let sign = |t: Option<&Token>| matches!(t.map(|t| &t.tok), Some(Tok::Sym('∪' | '∩' | '∖' | '△')));
    let mut depth = 0;
    let end = (at..toks.len()).find(|&k| {
        match toks[k].tok {
            Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            _ => {}
        }
        depth == 0
    });
    if !(at > 0 && sign(toks.get(at - 1)) || end.is_some_and(|k| sign(toks.get(k + 1)))) {
        return false;
    }
    toks.iter().any(|t| match &t.tok {
        Tok::Sym('ℂ') => true,
        Tok::Var(n) => LATER.with(|c| c.borrow().as_ref().map(|names| names.contains(n))).unwrap_or_else(|| is_complex(&SetE::Named(n.clone()))),
        _ => false,
    })
}

/// 行の説明: 平面に直した集合を描く行なら「複素平面」（要素が式の像の行は、今までの道が自分の説明を出す）
pub(crate) fn note(f: &Formula) {
    let shown = match f {
        Formula::In(..) | Formula::Set(SetE::Numbers(_)) => false,
        Formula::Not(g) if matches!(**g, Formula::In(..)) => false,
        Formula::Set(SetE::Builder { cond, .. }) => conjuncts(cond).contains(&&mark()),
        f => mentions(f),
    };
    if shown {
        crate::expand::add_note("複素平面の集合（横が実部・縦が虚部）");
    }
}
