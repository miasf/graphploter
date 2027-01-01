//! 鎖の上の積分と、ストークスの等式の行 $\int_{\partial M}\omega=\int_Md\omega$（文書 39 の WF3・D3・D4）。
//!
//! - 積分は、片ごとに引き戻して累次積分にする。式のまま計算できなければ、箱の上の数値の積分（誤差の見積もりつき）
//! - 等式の行は、左右を**別々に**計算する。片方からもう片方を作らない。縁の片ごとの寄与を、行の下に並べる
//! - 「等しい」と「定理が使える」は別に言う: 範囲の中に決まらない点がある・縁の点を含まない・向きが付かない・$d\omega$ でない、を調べる
//! - 端の ∞ は N で切り、全部の片を足してから N → ∞ の極限を取る。式で書けなければ、N を大きくしていった数値の落ち着き先。
//!   $\int|\omega|$ が大きくなり続ける積分（中の範囲と、もとからある縁）は、打ち消しで落ち着いて見えても「発散」と言う
//! - 複素の係数は、片ごとに実部と虚部を積分して、1 つの複素数にまとめる
//! - 等しいことを数値だけでは言わない。定理の仮定（係数が範囲のどの点でもなめらか・範囲が有界・中身が $d\omega$）を全部確かめられた等式は、定理から真
//! - 縁の無い鎖 $\partial\partial M=0$ の等式（[`Book::chain_equation`]）も、ここ

use fieldnum::trees::CollectTree as _;
use super::algebra::{ordered, Coord, Form};
use super::chains::{map_of, Arg, number, plainly, put, tidy, uses, Cell, Chain, CUT};
use super::integral::bare;
use super::operate::engine_text;
use super::picture::{drawn, keep, Drawn, Share};
use super::read::{Book, Text};
use crate::eval::{Params, Program};
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::term::{self, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::Outcome;
use crate::functions::Func;
use crate::interval::{Interval, Range};
use num_complex::Complex64;
use crate::parser::{Expr, Rel, Tok};
use std::rc::Rc;

/// 積分の値
#[derive(Debug, Clone)]
enum Size {
    Exact(Term),
    /// 数値の値と、誤差の見積もり
    Near(Complex64, f64),
    /// 端の ∞ を [`FAR`] の N で切った数値の値の並びと、誤差の見積もり
    Tends([Complex64; 4], f64),
}

/// 数値の極限を見るときの N
const FAR: [i64; 4] = [100, 1000, 10_000, 100_000];

/// 数の式の値（複素数も）
fn both(t: &Term) -> Option<Complex64> {
    if !t.is_number() || t.has_division_by_zero() {
        return None;
    }
    let v = crate::exact::ball::eval(t, 80).ok()?.to_f64();
    (v.0.is_finite() && v.1.is_finite()).then(|| Complex64::new(v.0, v.1))
}

/// 切った端 N に数を入れた値の並び
fn tending(s: &Size) -> Option<([Complex64; 4], f64)> {
    match s {
        Size::Near(v, e) => Some(([*v; 4], *e)),
        Size::Tends(v, e) => Some((*v, *e)),
        Size::Exact(t) => {
            let mut out = [Complex64::new(0.0, 0.0); 4];
            for (o, n) in out.iter_mut().zip(FAR) {
                *o = both(&put(t, &[(CUT.into(), Term::int(n))]))?;
            }
            Some((out, 0.0))
        }
    }
}

/// 片 1 つの寄与（重みを掛けた値）
pub(super) struct Part {
    label: String,
    size: Size,
}

/// 等式の片側の、積分 1 つ
struct Piece {
    by: Term,
    chain: Chain,
    /// 縁 ∂X の積分なら、X
    whole: Option<Chain>,
    form: Form,
    parts: Vec<Part>,
}

/// 等式の片側
struct Side {
    pieces: Vec<Piece>,
    /// 積分でない項の和
    rest: Term,
    total: Size,
}

/// 等式の行の答え
#[derive(Clone)]
pub(crate) struct Answer {
    pub kind: String,
    pub notes: Vec<String>,
    /// 図に描くもの（文書 39 の WF5）
    pub picture: Option<Rc<Drawn>>,
}

/// 等式の片側が読めない理由
enum Trouble {
    /// 範囲・中身の形（今までの道でも読めなければ、そのまま誤り）
    Shape(String),
    /// 範囲は読めたが、値が無いか、出せない。端の ∞ を切った範囲か
    Value(String, bool),
}

impl From<String> for Trouble {
    fn from(why: String) -> Trouble {
        Trouble::Shape(why)
    }
}

/// 決まらない点
enum Defined {
    Everywhere,
    /// 決まるが、折れる所がある（|x|・√x）
    Bent,
    /// 決まらない点（正確な座標か、符号の変わり目で見つけた、およその座標）
    Fails(Vec<Term>, bool),
    Unknown,
}

/// 文を、文字 `names` の関数にコンパイルする
pub(super) fn program(text: &str, names: &[String], params: &Params) -> Option<Program> {
    let e = crate::parser::parse_with(text, &crate::expand::current_defs().names()).ok()?;
    let e = crate::expand::expand(&e, params).ok()?;
    let vars: Vec<&str> = names.iter().map(String::as_str).collect();
    Program::compile_with(&e, &vars, params).ok()
}

fn sum(sizes: &[&Size]) -> Size {
    if let Some(all) = sizes.iter().map(|s| if let Size::Exact(t) = s { Some(t.clone()) } else { None }).collect::<Option<Vec<_>>>() {
        return Size::Exact(tidy(&term::add(all)));
    }
    let zero = Complex64::new(0.0, 0.0);
    let none = Complex64::new(f64::NAN, 0.0);
    if sizes.iter().any(|s| matches!(s, Size::Tends(..)) || matches!(s, Size::Exact(t) if uses(t, CUT))) {
        let (mut out, mut gap) = ([zero; 4], 0.0);
        for s in sizes {
            let (v, e) = tending(s).unwrap_or(([none; 4], 0.0));
            out.iter_mut().zip(v).for_each(|(o, v)| *o += v);
            gap += e;
        }
        return Size::Tends(out, gap);
    }
    let near = sizes.iter().map(|s| match s {
        Size::Near(v, e) => (*v, *e),
        Size::Exact(t) => (both(t).unwrap_or(none), 0.0),
        Size::Tends(..) => (none, 0.0),
    });
    let (v, e) = near.fold((zero, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    Size::Near(v, e)
}

fn scaled(s: &Size, by: &Term) -> Size {
    match s {
        Size::Exact(t) => Size::Exact(tidy(&term::mul(vec![by.clone(), t.clone()]))),
        Size::Near(v, e) => {
            let k = both(by).unwrap_or(Complex64::new(f64::NAN, 0.0));
            Size::Near(v * k, e * k.norm())
        }
        Size::Tends(v, e) => {
            let k = both(by).unwrap_or(Complex64::new(f64::NAN, 0.0));
            Size::Tends(v.map(|v| v * k), e * k.norm())
        }
    }
}

/// N → ∞ の極限（N の無い式は、そのまま）
fn settled(s: &Size) -> Result<Size, String> {
    let t = match s {
        Size::Near(..) => return Ok(s.clone()),
        Size::Tends(v, e) => return tail(v, *e),
        Size::Exact(t) => t,
    };
    if !uses(t, CUT) {
        return Ok(s.clone());
    }
    match limit(t, CUT, &Point::PlusInf, 0) {
        Ok(Lim::Value(v)) => Ok(Size::Exact(tidy(&v))),
        Ok(Lim::PlusInf) => Err("+∞ に発散します".into()),
        Ok(Lim::MinusInf) => Err("−∞ に発散します".into()),
        Err(_) => Err("切った範囲の極限が決まりません".into()),
    }
}

/// N を 10 倍ずつ大きくした値の落ち着き先。差が同じ割合で縮んでいくときだけ
fn tail(v: &[Complex64; 4], e: f64) -> Result<Size, String> {
    let gaps: Vec<f64> = v.windows(2).map(|w| (w[1] - w[0]).norm()).collect();
    let floor = 20.0 * e + 1e-12 * (1.0 + v[3].norm());
    if !v.iter().all(|v| v.is_finite()) || gaps.iter().any(|g| !g.is_finite()) {
        return Err("切った範囲の極限が決まりません".into());
    }
    if gaps[2] <= floor && gaps[1] <= floor {
        return Ok(Size::Near(v[3], floor + gaps[2]));
    }
    if gaps[2] > floor && gaps[2] >= gaps[1] && gaps[1] >= gaps[0] {
        return Err("範囲を広げるほど大きくなり、発散します".into());
    }
    let q = gaps[2] / gaps[1];
    if q > 0.5 || gaps[1] > 0.5 * gaps[0] + floor {
        return Err("範囲を広げていっても、値が落ち着くことを確かめられません".into());
    }
    let more = (v[3] - v[2]) * (q / (1.0 - q));
    // 縮み方の割合が変わっていれば、その分も誤差に
    Ok(Size::Near(v[3] + more, floor + 2.0 * more.norm() * (gaps[1] / gaps[0].max(1e-300) - q).abs().max(1e-3)))
}

/// 複素数の数値の文
fn value_words(v: Complex64, e: f64) -> String {
    let num = crate::critical::num_text;
    // 誤差より小さい部分は 0 と見る
    let small = |x: f64| x.abs() <= e.max(1e-13 * (1.0 + v.norm()));
    match (small(v.re), small(v.im)) {
        (true, true) => num(0.0),
        (_, true) => num(v.re),
        (true, _) => format!("{}i", num(v.im)),
        _ => format!("{} {} {}i", num(v.re), if v.im < 0.0 { "−" } else { "+" }, num(v.im.abs())),
    }
}

fn shown(s: &Size) -> String {
    match s {
        Size::Exact(t) => plainly(t).filter(|w| !long_decimal(w)).unwrap_or_else(|| match both(t) {
            Some(v) if v.im == 0.0 => format!("{}…", crate::critical::num_text(v.re)),
            Some(v) => value_words(v, 0.0),
            None => "…".into(),
        }),
        Size::Near(v, e) => format!("約 {}", value_words(*v, *e)),
        Size::Tends(v, e) => format!("約 {}", value_words(v[3], *e)),
    }
}

/// 小数の桁が長すぎるか（▶ で動くスライダーの値から出る −3.5286400000000028π など）。式のままより、丸めた値のほうが読める
fn long_decimal(text: &str) -> bool {
    text.split('.').skip(1).any(|t| t.bytes().take_while(u8::is_ascii_digit).count() > 6)
}

/// ガウスの積分の点と重み（区間 [0, 1]）
fn nodes(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let mut slope = 1.0;
            for _ in 0..60 {
                let (mut a, mut b) = (1.0, x);
                for k in 2..=n {
                    (a, b) = (b, ((2 * k - 1) as f64 * x * b - (k - 1) as f64 * a) / k as f64);
                }
                slope = n as f64 * (x * b - a) / (x * x - 1.0);
                let step = b / slope;
                x -= step;
                if step.abs() < 1e-15 {
                    break;
                }
            }
            ((x + 1.0) / 2.0, 1.0 / ((1.0 - x * x) * slope * slope))
        })
        .collect()
}

/// これより広い範囲の数値の積分は、対数の目盛りで
const WIDE: f64 = 90.0;

/// 積の因子に分ける（指数の和 $e^{a+b}$ も）
fn factors(t: &Term, out: &mut Vec<Term>) {
    match t {
        Term::Mul(v) => v.iter().for_each(|t| factors(t, out)),
        Term::Pow(b, e) if b.is_number() => match &**e {
            Term::Add(v) => v.iter().for_each(|e| out.push(term::pow((**b).clone(), e.clone()))),
            _ => out.push(t.clone()),
        },
        Term::Pow(b, e) if matches!(&**b, Term::Mul(_)) => {
            let mut inner = Vec::new();
            factors(b, &mut inner);
            out.extend(inner.into_iter().map(|b| term::pow(b, (**e).clone())));
        }
        Term::Fn(Func::Exp, v) => match &v[..] {
            [Term::Add(v)] => v.iter().for_each(|e| out.push(term::call(Func::Exp, vec![e.clone()]))),
            _ => out.push(t.clone()),
        },
        _ => out.push(t.clone()),
    }
}

/// 端に点を集めた積分の点と重み（区間 [0, 1] を $x=s^2(3-2s)$ と置く）。端で縦に向く曲線 $\sqrt{1-x^2}$ が、$s$ ではなめらかになる
fn ends_heavy(n: usize) -> Vec<(f64, f64)> {
    nodes(n).into_iter().map(|(s, w)| (s * s * (3.0 - 2.0 * s), w * 6.0 * s * (1.0 - s))).collect()
}

/// 片 1 つの積分の厳密値と、計算が足した注
type Known = (String, Option<Term>, Vec<String>);

thread_local! {
    /// 近ごろ計算した片の積分（[`exact_value`]）。新しいものが後ろ
    static KNOWN: std::cell::RefCell<Vec<Known>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 片の積分 `text` の厳密値（数になるときだけ）。同じ片は、定義の行の読み・値・図・ストークスの定理の左右で何度も積分するので、
/// 文だけで値の決まるもの（スライダー・ほかの行の名前を使わないもの）は、答えを覚える
fn exact_value(text: &str, params: &crate::eval::Params) -> Option<Term> {
    let evaluate = || match crate::exact::without_guess(|| crate::exact::evaluate(text, params)).outcome {
        Outcome::Found(t) => Some(tidy(&t)).filter(|t| number(t).is_some()),
        _ => None,
    };
    let alone = crate::parser::parse_with(text, &crate::expand::names()).is_ok_and(|e| {
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        let named = std::cell::Cell::new(!free.is_empty());
        e.rewrite(&|e| {
            named.set(named.get() || matches!(e, Expr::Apply { .. } | Expr::Index { .. } | Expr::Prime { .. }));
            None
        });
        !named.get()
    });
    if !alone {
        return evaluate();
    }
    if let Some((_, v, notes)) = KNOWN.with(|k| k.borrow().iter().find(|k| k.0 == text).cloned()) {
        notes.iter().for_each(|n| crate::expand::add_note(n));
        return v;
    }
    let before = crate::expand::notes();
    let v = evaluate();
    if !crate::exact::timed_out() {
        let notes = crate::expand::notes().into_iter().filter(|n| !before.contains(n)).collect();
        KNOWN.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= 64 {
                k.remove(0);
            }
            k.push((text.to_string(), v.clone(), notes));
        });
    }
    v
}

impl Book<'_> {
    // ---- 片の上の積分 ----

    /// 片の上に引き戻した形式の係数の文（媒介変数を書いた順の向き）
    fn density(&self, form: &Form, target: &[Coord], cell: &Cell) -> Result<String, String> {
        let m = map_of(cell).ok_or("範囲の写像を、式のまま書けません")?;
        let order: Vec<Coord> = m.args.iter().map(|a| Coord::named(a)).collect();
        let pulled = self.pulled_to(form, &m, target)?;
        let (key, odd) = ordered(&order, &[]).ok_or("範囲の媒介変数の名前が重なっています")?;
        let c = pulled.terms.get(&key).map_or("0".into(), |c| if odd { format!("-({c})") } else { c.clone() });
        // 球座標の x² + y² + z² を r² に: 割り算・根号・指数の中の sin・cos の多項式を、標準形に
        let names: Vec<String> = m.args.iter().cloned().chain([CUT.to_string()]).collect();
        let round = self.value(&c, &names).map(|t| (rounded(&t), t)).filter(|(r, t)| r != t).and_then(|(r, _)| engine_text(&tidy(&r)));
        Ok(round.unwrap_or(c))
    }

    /// 片 1 つの上の積分（重みを掛けた値）。`real` は、もとからある範囲・縁か（切った端の N の面は、遠くで打ち消し合うことがある）
    fn size(&self, form: &Form, target: &[Coord], cell: &Cell) -> Result<Size, String> {
        // 複素の係数は、実部と虚部を別々に
        if let Some((re, im)) = self.halves(form)? {
            let one = |f: &Form| if f.terms.is_empty() { Ok(Size::Exact(Term::zero())) } else { self.size(f, target, cell) };
            let (a, b) = (one(&re)?, one(&im)?);
            return Ok(sum(&[&a, &scaled(&b, &Term::Atom(term::Atom::I))]));
        }
        let c = self.density(form, target, cell)?;
        if c == "0" {
            return Ok(Size::Exact(Term::zero()));
        }
        if let Some(p) = self.unbounded(&c, cell) {
            return Err(no_value(&p));
        }
        let ends = cell.args.iter().map(|a| Some((crate::views::written(&a.name), engine_text(&a.lo)?, engine_text(&a.hi)?))).collect::<Option<Vec<_>>>().ok_or("範囲の端を、式のまま書けません")?;
        let text = ends.iter().rev().fold(format!("({c})"), |inner, (v, a, b)| format!("(@int({v},{a},{b}){inner})"));
        let far = cell.comps.iter().any(|t| uses(t, CUT));
        let cut = cell.args.iter().any(|a| uses(&a.lo, CUT) || uses(&a.hi, CUT)) || far;
        // もとからある範囲・縁の上では、|中身| の積分も落ち着くこと。x を −N から N まで足した 0 を、値と言わない
        if cut && !far {
            let size = self.faraway(&format!("abs({c})"), cell);
            if let Some(Err(e)) = size.map(|s| settled(&s)) {
                return Err(e);
            }
        }
        // 端が近い分数の片は、値も数値だけ
        let turn = self.full_turn(&c, cell);
        let quick = if cell.rough || turn.is_some() { None } else { self.value(&text, &[CUT.to_string()]).filter(|t| cut || number(t).is_some()) };
        // 原始関数から出した値を、箱の上の数値の積分と照らし合わせる。合わなければ、照らし合わせつきの厳密値の道
        let near = if cut || cell.args.is_empty() { None } else { self.numerical(&c, cell, 1) };
        let agrees = |t: &Term| match (&near, number(t)) {
            (Some(Size::Near(v, e)), Some(w)) => (v.re - w).abs() <= 100.0 * e + 1e-9 * (1.0 + v.norm()),
            _ => cut || cell.args.is_empty(),
        };
        let quick = turn.or(quick).filter(agrees).or_else(|| self.separated(&c, cell));
        // 端が近い分数の片は、厳密値を使わないので計算しない（桁の長い端を入れた根号の式の約分に何分もかかっていた。issue 391）
        let found = quick.or_else(|| if cut || cell.rough { None } else { exact_value(&text, self.params) });
        // 切った端 N のままで原始関数に入れられなければ、はじめから端を ∞ にした広義積分
        let found = found.or_else(|| {
            if !cut {
                return None;
            }
            let far = |s: &str, t: &Term| if *t == Term::Sym(CUT.into()) { "∞".to_string() } else if uses(t, CUT) { "-∞".to_string() } else { s.to_string() };
            let text = ends.iter().zip(&cell.args).rev().fold(format!("({c})"), |inner, ((v, a, b), arg)| format!("(@int({v},{},{}){inner})", far(a, &arg.lo), far(b, &arg.hi)));
            if !cell.comps.iter().any(|t| uses(t, CUT)) {
                return exact_value(&text, self.params);
            }
            // 遠くの面 y = N の上の、x の端も N の積分: 先に x の端を ∞ にした値が、同じ N で切った値と合うときだけ
            let whole = self.value(&text, &[CUT.to_string()])?;
            let at = [(CUT.to_string(), Term::int(8))];
            let near = Cell { args: cell.args.iter().map(|a| Arg { name: a.name.clone(), lo: put(&a.lo, &at), hi: put(&a.hi, &at) }).collect(), comps: cell.comps.iter().map(|t| put(t, &at)).collect(), ..cell.clone() };
            let Size::Near(v, _) = self.numerical(&self.density(form, target, &near).ok()?, &near, 1)? else { return None };
            number(&put(&whole, &at)).filter(|w| (v.re - w).abs() < 1e-7 * (1.0 + v.norm())).map(|_| whole)
        });
        let size = match found {
            Some(t) => Size::Exact(t),
            None if cut => self.faraway(&c, cell).ok_or("この中身の積分は、式のままでも数値でも計算できません")?,
            None => near.ok_or("この中身の積分は、式のままでも数値でも計算できません")?,
        };
        Ok(scaled(&size, &cell.weight))
    }

    /// 片 1 つの上の積分: 式のままの値（出せたとき）と、数値（文書 39 の WF8 の、穴を回る積分）
    pub(super) fn period(&self, form: &Form, target: &[Coord], cell: &Cell) -> Option<(Option<Term>, f64)> {
        match self.size(form, target, cell).ok()? {
            Size::Exact(t) => number(&t).map(|v| (Some(t), v)),
            Size::Near(v, _) if v.im == 0.0 => Some((None, v.re)),
            _ => None,
        }
    }

    /// [`Self::period`] の数値だけ
    pub(super) fn near_period(&self, form: &Form, target: &[Coord], cell: &Cell) -> Option<f64> {
        let c = self.density(form, target, cell).ok()?;
        if c == "0" {
            return Some(0.0);
        }
        match self.numerical(&c, cell, 1)? {
            Size::Near(v, _) if v.im == 0.0 => Some(v.re * number(&cell.weight)?),
            Size::Exact(t) => number(&t),
            _ => None,
        }
    }

    /// 角 θ の 1 周 $\int_0^{2\pi}\frac{\alpha\,d\theta}{A\cos^2\theta+2B\cos\theta\sin\theta+D\sin^2\theta}=\frac{2\pi\alpha}{\pm\sqrt{AD-B^2}}$
    /// （斜めの楕円の縁の上の、原点のまわりの角。原始関数の arctan は途中で飛ぶので、値の公式から）。分母が 0 にならないときだけ
    fn full_turn(&self, c: &str, cell: &Cell) -> Option<Term> {
        let [a] = &cell.args[..] else { return None };
        let whole = tidy(&term::sub(a.hi.clone(), a.lo.clone())) == tidy(&term::mul(vec![Term::int(2), Term::Atom(term::Atom::Pi)]));
        if !whole || cell.rough {
            return None;
        }
        let t = self.value(c, std::slice::from_ref(&a.name))?;
        let mut over: Option<Term> = None;
        let mut tops = Vec::new();
        for part in if let Term::Add(v) = &t { v.clone() } else { vec![t.clone()] } {
            let mut own = Vec::new();
            factors(&part, &mut own);
            let (low, top): (Vec<Term>, Vec<Term>) = own.into_iter().partition(|f| matches!(f, Term::Pow(b, e) if uses(b, &a.name) && **e == Term::int(-1)));
            let low = term::mul(low.into_iter().map(|f| term::pow(f, Term::int(-1))).collect());
            if over.get_or_insert(low.clone()) != &low {
                return None;
            }
            tops.push(term::mul(top));
        }
        let ([p, q, r], [k, l, m]) = (round_form(&over?, &a.name)?, round_form(&term::add(tops), &a.name)?);
        // 分子は定数 α（= α cos² + α sin²）だけ
        if !tidy(&l).is_zero() || !tidy(&term::sub(k.clone(), m)).is_zero() {
            return None;
        }
        let det = tidy(&term::sub(term::mul(vec![p.clone(), r]), term::mul(vec![Term::rat(1, 4), q.clone(), q])));
        if number(&det)? <= 0.0 {
            return None;
        }
        let sign = if number(&p)? > 0.0 { 2 } else { -2 };
        Some(tidy(&term::mul(vec![Term::int(sign), Term::Atom(term::Atom::Pi), k, term::pow(det, Term::rat(-1, 2))]))).filter(|t| number(t).is_some())
    }

    /// 文字ごとの式の積に分かれ、端も数（か ∞）の積分は、1 重の積分の積（$\int_{\mathbb R^4}e^{-|x|^2}$）
    fn separated(&self, c: &str, cell: &Cell) -> Option<Term> {
        let names: Vec<String> = cell.args.iter().map(|a| a.name.clone()).collect();
        let only = |t: &Term| -> bool { number(t).is_some() || *t == Term::Sym(CUT.into()) || *t == term::neg(Term::Sym(CUT.into())) };
        if names.len() < 2 || cell.rough || cell.comps.iter().any(|t| uses(t, CUT)) || !cell.args.iter().all(|a| only(&a.lo) && only(&a.hi)) {
            return None;
        }
        let mut parts = Vec::new();
        factors(&self.value(c, &names)?, &mut parts);
        let mut groups: Vec<Vec<Term>> = vec![Vec::new(); names.len()];
        let mut rest = Vec::new();
        for f in parts {
            let own: Vec<usize> = (0..names.len()).filter(|k| uses(&f, &names[*k])).collect();
            match own[..] {
                [] => rest.push(f),
                [k] => groups[k].push(f),
                _ => return None,
            }
        }
        for (g, a) in groups.into_iter().zip(&cell.args) {
            let end = |t: &Term| if uses(t, CUT) { Some(if *t == Term::Sym(CUT.into()) { "∞".to_string() } else { "-∞".into() }) } else { engine_text(t) };
            let text = format!("@int({},{},{})({})", crate::views::written(&a.name), end(&a.lo)?, end(&a.hi)?, engine_text(&term::mul(g))?);
            let Outcome::Found(t) = crate::exact::evaluate(&text, self.params).outcome else { return None };
            rest.push(tidy(&t));
        }
        Some(tidy(&term::mul(rest))).filter(|t| number(t).is_some())
    }

    /// 端の ∞ を切った片の、[`FAR`] の N ごとの数値の積分
    fn faraway(&self, c: &str, cell: &Cell) -> Option<Size> {
        if cell.args.len() > 3 {
            return None;
        }
        let orders: [usize; 2] = match cell.args.len() {
            0 => [1, 1],
            1 => [200, 300],
            2 => [70, 100],
            _ => [24, 32],
        };
        let mut out = [Complex64::new(0.0, 0.0); 4];
        let mut gap = 0.0f64;
        for (o, n) in out.iter_mut().zip(FAR) {
            let at = [(CUT.to_string(), Term::int(n))];
            let here = Cell { args: cell.args.iter().map(|a| Arg { name: a.name.clone(), lo: put(&a.lo, &at), hi: put(&a.hi, &at) }).collect(), comps: cell.comps.iter().map(|t| put(t, &at)).collect(), ..cell.clone() };
            let c = engine_text(&put(&self.value(c, &here.args.iter().map(|a| a.name.clone()).chain([CUT.to_string()]).collect::<Vec<_>>())?, &at))?;
            if here.args.is_empty() {
                *o = both(&self.constant(&c)?)?;
                continue;
            }
            let (a, b) = (self.gauss(&c, &here, orders[0])?, self.gauss(&c, &here, orders[1])?);
            if !b.is_finite() {
                return None;
            }
            gap = gap.max((a - b).abs() * 2.0);
            *o = Complex64::new(b, 0.0);
        }
        let size = out.iter().map(|v| v.norm()).fold(0.0, f64::max);
        (gap < 1e-2 * (1.0 + size)).then_some(Size::Tends(out, gap + 1e-13 * (1.0 + size)))
    }

    /// 箱の上の数値の積分。点の数を変えた 2 つの値の差を、誤差の見積もりにする
    fn numerical(&self, c: &str, cell: &Cell, coarse: usize) -> Option<Size> {
        let k = cell.args.len();
        let orders: [usize; 2] = match k {
            0 => return None,
            1 => [120, 200],
            2 => [40, 60],
            3 => [20, 28],
            4 => [10, 14],
            5 => [6, 8],
            6 => [5, 6],
            7 | 8 => [3, 4],
            _ => return None,
        };
        let orders = if k > 4 { orders } else { orders.map(|n| (n / coarse).max(6)) };
        let (a, mut b) = (self.gauss(c, cell, orders[0])?, self.gauss(c, cell, orders[1])?);
        let mut gap = (a - b).abs();
        // まだ落ち着いていなければ、点を増やす（細長い楕円の角など）
        for n in [[400, 800], [100, 160]].get(k - 1).filter(|_| coarse == 1).into_iter().flatten() {
            if gap <= 1e-12 * (1.0 + b.abs()) {
                break;
            }
            let next = self.gauss(c, cell, *n)?;
            gap = (next - b).abs();
            b = next;
        }
        (b.is_finite() && gap < 1e-3 * (1.0 + b.abs())).then_some(Size::Near(Complex64::new(b, 0.0), gap * 2.0 + 1e-13 * (1.0 + b.abs())))
    }

    /// 文字ごとに n 点のガウスの積分
    fn gauss(&self, c: &str, cell: &Cell, n: usize) -> Option<f64> {
        let names: Vec<String> = cell.args.iter().map(|a| a.name.clone()).collect();
        let body = program(c, &names, self.params)?;
        let k = names.len();
        let ends = cell.args.iter().enumerate().map(|(i, a)| Some([program(&engine_text(&a.lo)?, &names[..i], self.params)?, program(&engine_text(&a.hi)?, &names[..i], self.params)?])).collect::<Option<Vec<_>>>()?;
        let one = |p: &Program, at: &[f64]| {
            let cols: Vec<[f64; 1]> = at.iter().map(|x| [*x]).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
            let mut out = [0.0];
            p.eval_batch_real(&inputs, &mut out);
            out[0]
        };
        let smooth = nodes(n);
        let gathered = if cell.bent { ends_heavy(n) } else { Vec::new() };
        let total = {
            let mut columns: Vec<Vec<f64>> = vec![Vec::new(); k];
            let mut weights = Vec::new();
            let mut todo: Vec<(Vec<f64>, f64)> = vec![(Vec::new(), 1.0)];
            while let Some((at, w)) = todo.pop() {
                if at.len() == k {
                    at.iter().enumerate().for_each(|(i, x)| columns[i].push(*x));
                    weights.push(w);
                    continue;
                }
                let (a, b) = (one(&ends[at.len()][0], &at), one(&ends[at.len()][1], &at));
                // 広い範囲は、x = sinh u と置いて、大きさの違う所を同じ細かさで見る
                if b - a > WIDE {
                    let (p, q) = (a.asinh(), b.asinh());
                    for (x, h) in &smooth {
                        let u = p + (q - p) * x;
                        todo.push(([at.as_slice(), &[u.sinh()]].concat(), w * h * (q - p) * u.cosh()));
                    }
                    continue;
                }
                for (x, h) in if cell.bent && at.is_empty() { &gathered } else { &smooth } {
                    todo.push(([at.as_slice(), &[a + (b - a) * x]].concat(), w * h * (b - a)));
                }
            }
            let inputs: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
            let mut out = vec![0.0; weights.len()];
            body.eval_batch_real(&inputs, &mut out);
            out.iter().zip(&weights).map(|(v, w)| v * w).sum::<f64>()
        };
        Some(total)
    }

    /// 鎖の上の積分の、片ごとの値
    fn parts(&self, form: &Form, chain: &Chain) -> Result<Vec<Part>, String> {
        let target = self.target(form, chain)?;
        chain.cells.iter().map(|c| Ok(Part { label: c.label.clone(), size: self.size(form, &target, c)? })).collect()
    }

    /// 積む中身 `c`（媒介変数の式）が、範囲の中で大きくなりすぎて、積分できない点（あれば、その点の座標）。
    /// 1/x を −1 から 1 まで足した 0 のような、打ち消しで出たにせの値を出さないため
    fn unbounded(&self, c: &str, cell: &Cell) -> Option<String> {
        let names: Vec<String> = cell.args.iter().map(|a| a.name.clone()).collect();
        let t = self.value(c, &names)?;
        let mut guards = Vec::new();
        watch(&t, &mut guards);
        let own = Cell { comps: names.iter().map(|v| Term::Sym(v.clone())).collect(), bent: false, ..cell.clone() };
        let cell = &Cell { bent: false, ..cell.clone() };
        let mut unsure = false;
        let found = guards.iter().filter(|g| g.pole && !g.of.is_number() && !positive(&g.of)).find_map(|g| match vanishing(&g.of, &names, &own) {
            Defined::Fails(p, sure) => Some((p, sure)),
            Defined::Unknown => {
                unsure = true;
                None
            }
            _ => None,
        });
        if found.is_none() && !unsure {
            return None;
        }
        // 点の数を倍にしていったときの ∫|c| の増え方。増え方が縮まなければ、積分は無い（1/√x の形なら縮む）
        let size = format!("abs({c})");
        let steps: &[usize] = match names.len() {
            1 => &[40, 80, 160, 320],
            2 => &[20, 40, 80, 160],
            3 => &[6, 12, 24, 48],
            _ => &[],
        };
        let sums: Option<Vec<f64>> = steps.iter().map(|n| self.gauss(&size, cell, *n)).collect();
        let settles = sums.is_some_and(|s| s.len() == 4 && {
            let gaps: Vec<f64> = s.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
            let near = |k: usize| gaps[k] < 0.02 * s[3].abs() + 1e-9;
            near(1) && near(2) || gaps[1] < 0.9 * gaps[0] && gaps[2] < 0.9 * gaps[1]
        });
        let Some((at, sure)) = found else { return (!settles).then(String::new) };
        (!settles).then(|| place(&cell.comps.iter().map(|t| put(t, &names.iter().cloned().zip(at.iter().cloned()).collect::<Vec<_>>())).collect::<Vec<_>>(), sure))
    }

    fn fits(&self, form: &Form, chain: &Chain) -> Result<(), String> {
        if form.tensor {
            return Err("⊗ でできた式は、向きが決まらないので積分できません（∧ で書いた微分形式にしてください）".into());
        }
        if form.mixed {
            return Err("次数の混じった形式は積分できません。範囲の次元と同じ次数の項だけにしてください".into());
        }
        if form.degree != chain.dims && !(form.terms.is_empty() && form.degree > 0) {
            return Err(format!("範囲は {} 次元なので、{} 次の形式を積分します（中身は {} 次の形式です）", chain.dims, chain.dims, form.degree));
        }
        Ok(())
    }

    // ---- 積分の印と範囲 ----

    /// 積分の頭 `範囲; 印` の、範囲の集合の文。点と条件で書いた範囲は `⦃点∣条件⦄` に
    fn set_text(&self, region: &str) -> Option<String> {
        let region = region.trim();
        if self.boxes(region, 0).is_some() {
            return Some(region.to_string());
        }
        let parts = crate::views::split_args(region)?;
        let point = parts.first()?.text.trim().to_string();
        let tight = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        if let [_, cond] = &parts[..] {
            let own = cond.text.trim();
            if let Some(set) = tight(own).starts_with(&format!("{}∈", tight(&point))).then(|| own.split_once('∈')).flatten() {
                return Some(set.1.trim().to_string());
            }
        }
        (parts.len() > 1).then(|| format!("⦃{point}∣{}⦄", parts[1..].iter().map(|p| p.text.trim()).collect::<Vec<_>>().join(",")))
    }

    /// 印と中身の形式。`dims`・`n` は範囲の次元と点の成分の数（形式の積分でなければ None）
    fn integrand(&self, marks: &[&str], body: &str, chain: &Chain) -> Result<Option<Form>, String> {
        let names: Vec<&str> = marks.iter().filter_map(|m| m.strip_prefix("{d_")?.strip_suffix('}')).collect();
        if marks.contains(&"{form}") {
            return if chain.dims == 0 || self.is_form(body) { self.read(body).map(Some) } else { Ok(None) };
        }
        // 平面の範囲の上の dz は、複素の線積分（[`super::complex`] の道）。空間の座標の z ではない
        if let [v] = names[..] {
            if chain.n == 2 && self.candidate(v) && chain.coords.as_ref().is_none_or(|c| !c.iter().any(|n| n == v)) {
                return Ok(None);
            }
        }
        let full = |degree: usize| -> Option<Form> {
            // 面積・体積の要素とくり返しの積分は、向きが座標の順の範囲でだけ、同じ値の形式に
            let plain = chain.n == degree && chain.dims == degree && chain.cells.iter().all(|c| number(&c.weight).is_some_and(|w| w > 0.0));
            let own = chain.coords.clone().unwrap_or_else(|| ["x", "y", "z", "w"][..degree.min(4)].iter().map(|s| s.to_string()).collect());
            plain.then(|| Form { degree, terms: [(own.iter().map(|v| Coord::named(v)).collect::<std::collections::BTreeSet<_>>().into_iter().collect(), body.to_string())].into(), ..Default::default() })
        };
        if marks.contains(&"{vec}") {
            let Some(p) = self.flux_field(body, chain.n) else { return Ok(None) };
            let own = ["x", "y", "z"].map(Coord::named);
            let text = match (names.first(), chain.n) {
                (Some(&"r"), 2 | 3) => p.iter().zip(&own).map(|(c, v)| format!("({c}) d{}", v.name())).collect::<Vec<_>>().join("+"),
                (Some(&"S"), 3) => format!("({}) dy∧dz+({}) dz∧dx+({}) dx∧dy", p[0], p[1], p[2]),
                _ => return Ok(None),
            };
            return self.read(&text).map(Some);
        }
        match names[..] {
            ["A"] if self.named("A", 0).is_none() => Ok(full(2)),
            ["V"] if self.named("V", 0).is_none() => Ok(full(chain.dims)),
            ["s" | "l" | "S" | "sigma"] if self.named(names[0], 0).is_none() => Ok(None),
            [v] => {
                let right = match (self.named(v, 0), self.sides(v)) {
                    (Some(right), _) => right.to_string(),
                    (None, Some((args, _))) if !args.is_empty() => format!("{}({})", crate::views::written(v), args.join(",")),
                    _ => return Ok(self.coord(v).map(|c| Form::single(c).scaled(body))),
                };
                Ok(Some(self.derivative(&self.read(&right)?)?.scaled(body)))
            }
            [_, _] | [_, _, _] => Ok(full(names.len())),
            _ => Ok(None),
        }
    }

    /// ベクトル場の成分
    fn flux_field(&self, body: &str, n: usize) -> Option<Vec<String>> {
        let inner = body.trim().strip_prefix('(').and_then(|s| s.strip_suffix(')'));
        let parts: Vec<String> = inner.and_then(crate::views::split_args).map(|v| v.into_iter().map(|a| a.text).collect()).unwrap_or_default();
        if parts.len() == n {
            return Some(parts);
        }
        // 名前だけの場 F と、点を書いた場 F(x,y)
        let text = bare(body);
        if let Some((name, at)) = text.split_once('(').and_then(|(f, rest)| Some((f, crate::views::split_args(rest.strip_suffix(')')?)?))) {
            let m = self.map(&crate::views::unwritten(name.trim()), 0).filter(|m| m.args.len() == at.len() && m.comps.len() == n)?;
            let put = m.args.iter().cloned().zip(at.into_iter().map(|a| a.text)).collect_tree();
            return m.comps.iter().map(|c| self.substitute(c, &put).ok()).collect();
        }
        self.map(&crate::views::unwritten(text), 0).map(|m| m.comps).filter(|c| c.len() == n)
    }

    /// 形式に出る文字に合わせた、区間の直積の座標の名前
    fn box_names(&self, set: &str, body: &str) -> Option<Vec<String>> {
        let inner = bare(set.trim_start_matches(['∂', '-', ' ']));
        let n = self.boxes(inner, 1)?.len();
        let f = if self.is_form(body) { self.read(body).ok()? } else { Form::scalar(body) };
        self.ambient(&f, n).ok().map(|v| v.iter().map(Coord::name).collect())
    }

    /// 鎖でなければ読めない範囲の上の積分を、値の文に。ほかの範囲なら None（今までの道）
    pub(super) fn over_chain(&self, region: &str, marks: &[&str], body: &str) -> Result<Option<String>, String> {
        let Some(set) = self.set_text(region) else { return Ok(None) };
        if !self.needs_chain(&set, 0) {
            return self.finer(&set, marks, body);
        }
        // 曲線の縁 ∂C だけなら、読めない印・範囲の誤りは今までの道の文（「曲線の端は点なので…」）のまま
        let edge = bare(&set).strip_prefix('∂').is_some_and(|inner| !bare(inner).starts_with('∂') && !self.needs_chain(inner, 0));
        let names = self.box_names(&set, body);
        let chain = match self.chain(&set, names.as_deref(), 0) {
            Ok(Some(c)) => c,
            Err(e) => return Err(e),
            Ok(None) if edge => return Ok(None),
            Ok(None) => {
                if let Some(terms) = self.spread(&set, 0) {
                    crate::expand::add_note("範囲の和は、鎖の和（範囲ごとの積分の和。重なりは 2 度数える）と読みました");
                    let marks = marks.join(",");
                    let sum: Vec<String> = terms.iter().map(|(by, s)| format!("({by})*(@intset((x,y),(x,y)∈{s}; {marks})({body}))")).collect();
                    let text = format!("({})", sum.join("+"));
                    return Ok(Some(self.integrals(&text)?.unwrap_or(text)));
                }
                return Err("この範囲は、写像の並び（鎖）に直せません（区間の直積・単体・円板・球・帯・写像の像か、その和で書いてください）".into());
            }
        };
        let chain = if marks.contains(&"{rev}") { chain.times(&Term::int(-1)) } else { chain };
        let form = match self.integrand(marks, body, &chain)? {
            Some(f) => f,
            None if edge => return Ok(None),
            None => return Err("鎖の上では、向きのある微分形式を積分します（ds・dS は、範囲ごとに分けて書いてください）".into()),
        };
        self.fits(&form, &chain)?;
        let (chain, parts, total) = self.cut_well(&set, names.as_deref(), marks.contains(&"{rev}"), chain, &form)?;
        if parts.len() != 1 || !parts[0].label.is_empty() {
            crate::expand::add_note(&described(&set, &chain, &parts));
        }
        crate::expand::add_note(&format!("向き: {}", chain.sense.join("。")));
        if let Some(n) = turned(&chain) {
            crate::expand::add_note(&n);
        }
        let whole = match bare(&set).strip_prefix('∂') {
            Some(inner) => self.chain(inner, names.as_deref(), 0)?,
            None => None,
        };
        keep(Some(drawn(&chain, whole.as_ref(), &parts)));
        match total? {
            Size::Exact(t) => Ok(Some(format!("({})", engine_text(&t).ok_or("積分の値を書けません")?))),
            s if chain.fine || chain.cut || chain.dims > 3 || !matches!(&s, Size::Near(v, _) if v.im == 0.0) => numeral(&s, chain.dims).map(Some),
            _ => self.reopened(&form, &chain).map(Some),
        }
    }

    /// 鎖の上の積分の、片ごとの値と合計。端の ∞ を箱で切った値が式で書けなければ、球で切ってみる
    fn cut_well(&self, set: &str, names: Option<&[String]>, rev: bool, chain: Chain, form: &Form) -> Result<(Chain, Vec<Part>, Result<Size, String>), String> {
        let total = |p: &[Part]| settled(&sum(&p.iter().map(|p| &p.size).collect::<Vec<_>>()));
        // 空間で、球座標にすると角が割り算・指数の中に残らない中身は、先に球で切る（箱の 3 重の積分は遠回り）
        if chain.cut && chain.n == 3 {
            self.round_cut.set(true);
            let other = self.chain(set, names, 0);
            self.round_cut.set(false);
            if let Ok(Some(c)) = other {
                let c = if rev { c.times(&Term::int(-1)) } else { c };
                let target = self.target(form, &c)?;
                let calm = c.cells.iter().all(|cell| self.density(form, &target, cell).ok().and_then(|d| self.value(&d, &cell.args.iter().map(|a| a.name.clone()).chain([CUT.to_string()]).collect::<Vec<_>>())).is_some_and(|t| calm(&t, cell)));
                if let Some(p) = if calm { self.parts(form, &c).ok() } else { None } {
                    let t = total(&p);
                    if matches!(t, Ok(Size::Exact(_))) {
                        return Ok((c, p, t));
                    }
                }
            }
        }
        let first = self.parts(form, &chain).map(|p| {
            let t = total(&p);
            (p, t)
        });
        // もとからある所の |中身| の積分が発散するなら、切り方を替えても値は無い
        let lost = matches!(&first, Err(e) if e.contains("発散") || e.contains("落ち着く"));
        if chain.cut && !lost && !matches!(&first, Ok((_, Ok(Size::Exact(_))))) {
            self.round_cut.set(true);
            let other = self.chain(set, names, 0);
            self.round_cut.set(false);
            if let Ok(Some(c)) = other {
                let c = if rev { c.times(&Term::int(-1)) } else { c };
                if let Ok(p) = self.parts(form, &c) {
                    let t = total(&p);
                    if matches!(t, Ok(Size::Exact(_))) {
                        return Ok((c, p, t));
                    }
                }
            }
        }
        let (parts, t) = first?;
        Ok((chain, parts, t))
    }

    /// 今までの道でも読める範囲の上の、微分形式の積分のうち、鎖の道のほうがよく分かるもの: 斜めの楕円・∪∩∖ の範囲・複素の形式・
    /// 端が ∞ の範囲・4 次元以上。ほかの範囲では、発散する積分だけを断る（値は今までの道のまま）
    fn finer(&self, set: &str, marks: &[&str], body: &str) -> Result<Option<String>, String> {
        let exact = super::exactly();
        let several = marks.iter().filter(|m| m.starts_with("{d_")).count() > 1;
        let vector = marks.contains(&"{vec}");
        // ベクトル場の縁の積分 ∮_{∂D} F·dr・∯_{∂V} F·dS は、図と近似の値は今までの道のまま、式で書ける値だけをここで
        if several || vector && !(exact && bare(set).starts_with('∂')) || !marks.contains(&"{form}") && !bare(set).starts_with('∂') && self.joined_sets(set).is_none() {
            return Ok(None);
        }
        let names = self.box_names(set, body);
        let Ok(Some(chain)) = self.chain(set, names.as_deref(), 0) else { return Ok(None) };
        let rev = marks.contains(&"{rev}");
        let chain = if rev { chain.times(&Term::int(-1)) } else { chain };
        let Ok(Some(form)) = self.integrand(marks, body, &chain) else { return Ok(None) };
        if self.fits(&form, &chain).is_err() || self.target(&form, &chain).is_err() {
            return Ok(None);
        }
        let complex = self.halves(&form)?.is_some();
        let wide = chain.n > 3 && self.boxes(set, 1).is_none();
        if !(exact || chain.fine || complex || chain.cut || wide) {
            // 値は今までの道のまま。範囲の中で中身が大きくなりすぎて、値の無い積分だけを断る
            let Ok(target) = self.target(&form, &chain) else { return Ok(None) };
            for cell in &chain.cells {
                if let Some(p) = self.density(&form, &target, cell).ok().filter(|c| c != "0").and_then(|c| self.unbounded(&c, cell)) {
                    return Err(no_value(&p));
                }
            }
            return Ok(None);
        }
        let done = self.cut_well(set, names.as_deref(), rev, chain, &form);
        let lost = |e: &str| e.contains("決まらないので") || e.contains("発散");
        let (chain, parts, total) = match done {
            Ok(d) => d,
            Err(e) if wide || lost(&e) => return Err(e),
            Err(_) => return Ok(None),
        };
        let total = match total {
            Ok(t) => t,
            Err(e) if wide || lost(&e) => return Err(e),
            Err(_) => return Ok(None),
        };
        let text = match &total {
            Size::Exact(t) => engine_text(t).map(|t| format!("({t})")),
            _ if exact => None,
            s => numeral(s, chain.dims).ok(),
        };
        let Some(text) = text else { return if wide { numeral(&total, chain.dims).map(Some) } else { Ok(None) } };
        if parts.len() != 1 || !parts[0].label.is_empty() {
            crate::expand::add_note(&described(set, &chain, &parts));
        }
        if bare(set).starts_with('∂') || wide {
            let whole = bare(set).strip_prefix('∂').and_then(|inner| self.chain(inner, names.as_deref(), 0).ok().flatten());
            crate::expand::add_note(&format!("向き: {}{}", chain.sense.join("。"), whole.as_ref().map_or("", facing)));
        }
        Ok(Some(text))
    }

    /// 4 重以上の積分で、式のまま計算できなかったときの、区間の直積の上の数値の値
    pub(super) fn over_box(&self, form: &Form, set: &str) -> Result<Option<String>, String> {
        let names: Vec<String> = match self.boxes(set, 0) {
            Some(s) => self.ambient(form, s.len())?.iter().map(Coord::name).collect(),
            None => return Ok(None),
        };
        let Some(chain) = self.chain(set, Some(&names), 0)? else { return Ok(None) };
        let parts = self.parts(form, &chain)?;
        numeral(&settled(&sum(&parts.iter().map(|p| &p.size).collect::<Vec<_>>()))?, chain.dims).map(Some)
    }

    /// 式のまま計算できなかった鎖の積分を、今までの重積分の和の文に（誤差の守りは、今までの道のもの）
    fn reopened(&self, form: &Form, chain: &Chain) -> Result<String, String> {
        let target = self.target(form, chain)?;
        let mut out = Vec::new();
        for cell in &chain.cells {
            if cell.args.len() > 3 {
                return Err(format!("{} 重の積分は、式のまま計算できる中身だけです（この中身の原始関数が見つかりません）", cell.args.len()));
            }
            let c = self.density(form, &target, cell)?;
            let by = engine_text(&cell.weight).ok_or("鎖の重みを書けません")?;
            let names: Vec<String> = cell.args.iter().map(|a| crate::views::written(&a.name)).collect();
            let conds = cell.args.iter().zip(&names).map(|(a, v)| Some(format!("{}<={v}<={}", engine_text(&a.lo)?, engine_text(&a.hi)?))).collect::<Option<Vec<_>>>().ok_or("範囲の端を書けません")?;
            let point = if let [v] = &names[..] { v.clone() } else { format!("({})", names.join(",")) };
            let marks: Vec<String> = cell.args.iter().map(|a| format!("{{d_{}}}", a.name)).collect();
            out.push(if cell.args.is_empty() { format!("({by})*({c})") } else { format!("({by})*(@intset({point},{}; {})({c}))", conds.join(","), marks.join(",")) });
        }
        Ok(format!("({})", out.join("+")))
    }

    // ---- 等式の行 ----

    /// 等式の行の、左右の文
    fn equation_halves(&self, source: &str) -> Option<(Text, usize)> {
        let t = Text::read(source)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        match cuts[..] {
            [k] if t.toks[k].tok == Tok::Rel(Rel::Eq) && k > 0 && k + 1 < n => Some((t, k)),
            _ => None,
        }
    }

    /// 境界か、鎖でなければ読めない範囲の積分がある等式の行か（早く帰るための目安も）
    fn about_chains(&self, source: &str) -> bool {
        if !source.contains("@intset(") || !source.contains('=') {
            return false;
        }
        let Some((t, _)) = self.equation_halves(source) else { return false };
        self.regions(&t).iter().any(|(s, marks)| (bare(s).starts_with('∂') && (marks.contains("{vec}") || !["{d_s}", "{d_S}"].iter().any(|m| marks.contains(m)))) || self.needs_chain(s, 0))
    }

    /// 文の中の積分の、範囲の集合と印
    fn regions(&self, t: &Text) -> Vec<(String, String)> {
        let one = |k: usize| {
            let head = t.slice(k + 2, t.close(k + 1)?);
            let (region, marks) = head.rsplit_once(';')?;
            Some((self.set_text(region)?, marks.to_string()))
        };
        (0..t.toks.len()).filter(|k| matches!(t.tok(*k), Some(Tok::Op(o)) if o == "intset")).filter_map(one).collect()
    }

    /// 片側を読む。鎖に直せない範囲・形式でない中身があれば None
    fn side(&self, t: &Text, a: usize, b: usize) -> Result<Option<Side>, Trouble> {
        let mut pieces = Vec::new();
        let mut rest = Vec::new();
        for (minus, p, q) in t.terms(a, b) {
            let ops = t.outside(p, q, |k| matches!(&t.toks[k].tok, Tok::Op(o) if o == "intset" || o == "lebint"));
            let [k] = ops[..] else {
                let Some(v) = self.constant(&t.slice(p, q)).filter(|_| ops.is_empty()) else { return Ok(None) };
                rest.push(if minus { term::neg(v) } else { v });
                continue;
            };
            let Some(e) = t.close(k + 1) else { return Ok(None) };
            let Some(end) = t.close(e + 1).filter(|j| t.tok(e + 1) == Some(&Tok::LParen) && *j < q) else { return Ok(None) };
            let (head, body) = (t.slice(k + 2, e), t.slice(e + 2, end));
            let Some(by) = self.constant(&format!("{}(1){}", t.slice(p, k), if end + 1 < q { t.slice(end + 1, q) } else { String::new() })) else { return Ok(None) };
            let by = if minus { term::neg(by) } else { by };
            let line = matches!(&t.toks[k].tok, Tok::Op(o) if o == "lebint");
            let Some(piece) = self.piece(&head, &body, line, by)? else { return Ok(None) };
            pieces.push(piece);
        }
        let sizes: Vec<Size> = pieces.iter().map(|p| scaled(&sum(&p.parts.iter().map(|x| &x.size).collect::<Vec<_>>()), &p.by)).chain([Size::Exact(tidy(&term::add(rest.clone())))]).collect();
        let total = settled(&sum(&sizes.iter().collect::<Vec<_>>())).map_err(|e| Trouble::Value(e, true))?;
        Ok(Some(Side { pieces, rest: tidy(&term::add(rest)), total }))
    }

    fn piece(&self, head: &str, body: &str, line: bool, by: Term) -> Result<Option<Piece>, Trouble> {
        let (region, marks, body) = if line {
            // ∫_ℝ df: `ℝ; {dx}; f`
            let parts: Vec<&str> = head.split(';').map(str::trim).collect();
            let [set, "{dx}", v] = parts[..] else { return Ok(None) };
            let v = crate::views::unwritten(v);
            (set.to_string(), if v == "auto" { "{form}".to_string() } else { format!("{{d_{v}}}") }, body.to_string())
        } else {
            let Some((region, marks)) = head.rsplit_once(';') else { return Ok(None) };
            (region.to_string(), marks.to_string(), body.to_string())
        };
        // 複素の形式: z で書いた範囲と f dz
        if !line {
            if let Some((head, body)) = self.planar(head, &body)? {
                return self.piece(&head, &body, false, by);
            }
        }
        let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
        // ∫_{[a,b]}df は `f,a<=f<=b` で届く
        let own = marks.iter().find_map(|m| m.strip_prefix("{d_")?.strip_suffix('}')).and_then(|v| self.function_of(v, &region)).and_then(|f| f.1);
        let region = own.unwrap_or(region);
        let Some(set) = (if line { Some(region.clone()) } else { self.set_text(&region) }) else { return Ok(None) };
        let names = self.box_names(&set, &body);
        let Some(chain) = self.chain(&set, names.as_deref(), 0)? else { return Ok(None) };
        let turned = |c: Chain| if marks.contains(&"{rev}") { c.times(&Term::int(-1)) } else { c };
        let whole = match bare(&set).strip_prefix('∂') {
            Some(inner) => self.chain(inner, names.as_deref(), 0)?.map(turned),
            None => None,
        };
        let chain = turned(chain);
        let Some(form) = self.integrand(&marks, &body, &chain)? else { return Ok(None) };
        self.fits(&form, &chain)?;
        let cut = chain.cut;
        let (now, parts, _) = self.cut_well(&set, names.as_deref(), marks.contains(&"{rev}"), chain, &form).map_err(|e| Trouble::Value(e, cut))?;
        Ok(Some(Piece { by, chain: now, whole, form, parts }))
    }

    /// ストークスの等式の行の答え。その形でない・鎖に直せない範囲なら None
    pub(crate) fn stokes(&self, source: &str) -> Result<Option<Answer>, String> {
        if !self.about_chains(source) {
            return Ok(None);
        }
        let Some((t, k)) = self.equation_halves(source) else { return Ok(None) };
        let chained = self.regions(&t).iter().any(|(s, _)| self.needs_chain(s, 0));
        // 左が鎖の積分でなければ、右は計算しない
        let left = self.side(&t, 0, k);
        if matches!(left, Ok(None)) || !chained && matches!(left, Err(Trouble::Shape(_))) {
            return Ok(None);
        }
        let (l, r) = match (left, self.side(&t, k + 1, t.toks.len())) {
            (Ok(Some(l)), Ok(Some(r))) => (l, r),
            (Ok(None), _) | (_, Ok(None)) => return Ok(None),
            // 今までの道でも読める範囲だけの行は、そちらに任せる
            (Err(Trouble::Shape(e)), _) | (_, Err(Trouble::Shape(e))) => return if chained { Err(e) } else { Ok(None) },
            (l, r) => {
                let far = [&l, &r].iter().any(|s| matches!(s, Err(Trouble::Value(_, true))));
                let why = |s: Result<Option<Side>, Trouble>| match s {
                    Err(Trouble::Value(e, _)) => Err(e),
                    Ok(Some(s)) => Ok(shown(&s.total)),
                    _ => Ok(String::new()),
                };
                let (a, b) = (why(l), why(r));
                let sure = [&a, &b].iter().any(|s| s.as_ref().is_err_and(|e| e.contains("決まらないので") || e.contains("発散") || e.contains("落ち着く")));
                if !sure && !chained && !far {
                    return Ok(None);
                }
                let told = |s: &Result<String, String>| s.clone().unwrap_or_else(|e| format!("値なし（{e}）"));
                return Ok(Some(Answer { kind: format!("真か偽かを言えません。左 = {}、右 = {}{}", told(&a), told(&b), self.when(source)), notes: vec!["左右の両方の値が決まるときだけ、等式を比べます。ストークスの定理は使えません".into()], picture: None }));
            }
        };
        let mut notes = Vec::new();
        for s in [&l, &r] {
            for p in s.pieces.iter().filter(|p| p.whole.is_some() || p.chain.cells.len() > 1) {
                // 切り分けた中の片には、名前が無い
                if p.chain.edge.is_some() {
                    notes.push(format!("中の積分は、範囲を {} 個の片に切り分けて足しました（重なりは 1 度だけ）", p.chain.cells.len()));
                    continue;
                }
                notes.push(described(if p.whole.is_some() { "∂" } else { "" }, &p.chain, &p.parts));
            }
        }
        let (reason, proved) = self.theorem(&l, &r)?;
        let when = self.when(source);
        let (a, b) = (shown(&l.total), shown(&r.total));
        let kind = match (&l.total, &r.total) {
            (Size::Exact(x), Size::Exact(y)) => match self.equal(x, y) {
                Zero::Always(_) => format!("成り立つ（真）。左 = {a}、右 = {b}（左右を別々に計算）{when}"),
                Zero::Never(_, v) => format!("成り立たない（偽）。左 = {a}、右 = {b}（差 {}）{when}", crate::critical::num_text(v)),
                Zero::Unknown => format!("真か偽か、この方法では決められません。左 = {a}、右 = {b}{when}"),
            },
            (x, y) => {
                let at = |s: &Size| match s {
                    Size::Exact(t) => (both(t).unwrap_or(Complex64::new(f64::NAN, 0.0)), 0.0),
                    Size::Near(v, e) => (*v, *e),
                    Size::Tends(v, e) => (v[3], *e),
                };
                let ((v, e), (w, f)) = (at(x), at(y));
                let gap = (v - w).norm();
                if gap > 100.0 * (e + f) + 1e-9 * (1.0 + v.norm()) {
                    format!("成り立たない（偽）。左 = {a}、右 = {b}（差 {}）{when}", value_words(v - w, 0.0))
                } else if proved {
                    format!("成り立つ（真）。左 = {a}、右 = {b}（左右を別々に計算した数値が合い、等しいことはストークスの定理から）{when}")
                } else {
                    format!("真か偽か、数値では決められません（左 = {a}、右 = {b}。差は誤差の見積もりより小さい）{when}")
                }
            }
        };
        let senses: Vec<String> = [&l, &r].iter().flat_map(|s| &s.pieces).flat_map(|p| p.chain.sense.clone()).fold(Vec::new(), |mut out, s| {
            if !out.contains(&s) {
                out.push(s);
            }
            out
        });
        if !senses.is_empty() {
            // 縁の向き（外向きが先頭）を、次元ごとの言葉で
            let whole = [&l, &r].iter().flat_map(|s| &s.pieces).find_map(|p| p.whole.as_ref());
            let edge = whole.map(facing);
            notes.push(format!("向き: {}{}", senses.join("。"), edge.unwrap_or_default()));
        }
        notes.extend(reason);
        Ok(Some(Answer { kind, notes, picture: edge_picture(&l, &r).map(Rc::new) }))
    }

    /// 右下の式の欄を出さない行か（同じ計算を 2 度しない）
    pub(crate) fn owns_stokes(&self, source: &str) -> bool {
        self.about_chains(source)
    }

    /// 使ったスライダーと、その値
    pub(crate) fn when(&self, source: &str) -> String {
        let mut seen: Vec<String> = Vec::new();
        let mut todo = vec![source.to_string()];
        let mut used: Vec<String> = Vec::new();
        while let Some(s) = todo.pop() {
            let Some(t) = Text::read(&s) else { continue };
            for k in 0..t.toks.len() {
                let Some(v) = t.var(k).map(|v| v.strip_prefix("d_").unwrap_or(v).to_string()) else { continue };
                if seen.contains(&v) {
                    continue;
                }
                seen.push(v.clone());
                if self.params.contains_key(&v) {
                    used.push(v);
                } else if let Some((_, right)) = self.sides(&v) {
                    todo.push(right.to_string());
                }
            }
        }
        used.sort();
        let list: Vec<String> = used.iter().filter_map(|v| Some(format!("{} = {}", crate::expand::screen_name(v), crate::critical::num_text(self.params.get(v)?.re)))).collect();
        if list.is_empty() { String::new() } else { format!("（{} のとき）", list.join("、")) }
    }

    /// 片側が $\int_{\partial M}\omega$、もう片側が $\int_Md\omega$ のとき、定理が使えるか
    /// 定理の話と、仮定を全部確かめられて、等式が定理から成り立つか
    fn theorem(&self, l: &Side, r: &Side) -> Result<(Option<String>, bool), String> {
        let mut proved = false;
        let said = self.reasons(l, r, &mut proved)?;
        Ok((said, proved))
    }

    fn reasons(&self, l: &Side, r: &Side, proved: &mut bool) -> Result<Option<String>, String> {
        let one = |s: &Side| s.pieces.len() == 1 && s.rest.is_zero();
        if !one(l) || !one(r) {
            return Ok(None);
        }
        let (p, q) = (&l.pieces[0], &r.pieces[0]);
        let (edge, inside) = match (&p.whole, &q.whole) {
            (Some(_), None) => (p, q),
            (None, Some(_)) => (q, p),
            _ => return Ok(None),
        };
        let Some(m) = &edge.whole else { return Ok(None) };
        if !tidy(&term::sub(p.by.clone(), q.by.clone())).is_zero() {
            return Ok(None);
        }
        if m.minus(&inside.chain).is_none_or(|c| !c.cells.is_empty()) {
            // 別の面でも、縁が同じなら、dω の積分は同じ
            let shared = inside.chain.boundary().ok().and_then(|b| b.minus(&edge.chain)).is_some_and(|c| c.cells.is_empty());
            return Ok(Some(if shared { "左右の範囲は違いますが、縁が同じです。ストークスの定理を両方に使うと、dω の積分は縁だけで決まります" } else { "左右の範囲が違うので、ストークスの定理の形ではありません" }.into()));
        }
        let d = self.derivative(&edge.form)?;
        let gap = d.minus(inside.form.clone())?;
        let mut same = true;
        for c in gap.terms.values() {
            same &= self.term(c).is_ok_and(|(t, a)| vanish::simple(&t, &a).is_zero());
        }
        if !same {
            return Ok(Some("面の側の中身が、縁の側の形式の外微分 d と同じでない（か、確かめられない）ので、ストークスの定理の形ではありません".into()));
        }
        let mut reasons = Vec::new();
        match self.defined(&edge.form, m)? {
            Defined::Fails(p, sure) => {
                reasons.push(format!("範囲の中の{} で形式の係数が決まらない", place(&p, sure)));
            }
            Defined::Unknown => return Ok(Some("範囲の中に、形式の係数が決まらない点があるかを確かめられませんでした。定理が使えるかは分かりません".into())),
            Defined::Bent => return Ok(Some("形式の係数に折れる所があるので、なめらかな形式のストークスの定理は、そのままでは使えません（折れ目で範囲を分ければ使えます）".into())),
            Defined::Everywhere => {}
        }
        if m.cut {
            return Ok(Some(match reasons.is_empty() {
                true => "範囲が閉じて（有界で）いないので、ストークスの定理はそのままでは使えません。N で切った範囲で縁の項も足し、N → ∞ の極限を取りました".into(),
                false => format!("{}ので、ストークスの定理は使えません", reasons.join("、")),
            }));
        }
        if !reasons.is_empty() {
            return Ok(Some(format!("{}ので、ストークスの定理は使えません", reasons.join("、"))));
        }
        let mut said = "形式の係数は範囲のどの点でも決まるので、ストークスの定理が使えます".to_string();
        if m.open {
            said = "範囲が縁の点を含まない（閉じていない）ので、縁を足した範囲でストークスの定理を使います".into();
        }
        *proved = true;
        if let Some(n) = turned(&edge.chain) {
            said = n;
            *proved = false;
        }
        if !m.collapsed.is_empty() {
            said.push_str(&format!("。穴の大きさは 0 で、内の縁（{}）は 1 点に縮み、寄与はありません", m.collapsed.join("、")));
        }
        Ok(Some(said))
    }

    /// 数の式 2 つが等しいか。複素数は、実部と虚部を別々に
    fn equal(&self, x: &Term, y: &Term) -> Zero {
        let gap = term::sub(x.clone(), y.clone());
        let one = |t: &Term| vanish::decide(t, &Default::default(), &[], self.params);
        if !term::has_i(&gap) {
            return one(&gap);
        }
        let Some((re, im)) = self.real_and_imaginary(&gap, &Default::default()) else { return Zero::Unknown };
        match (one(&re), one(&im)) {
            (Zero::Always(a), Zero::Always(_)) => Zero::Always(a),
            (Zero::Never(p, v), _) | (_, Zero::Never(p, v)) => Zero::Never(p, v),
            _ => Zero::Unknown,
        }
    }

    // ---- 決まらない点 ----

    /// 形式の係数が、範囲のどの点でも決まって、なめらかか
    fn defined(&self, form: &Form, chain: &Chain) -> Result<Defined, String> {
        // 複素の係数は、実部と虚部のどちらも
        if let Some((re, im)) = self.halves(form)? {
            let mut out = Defined::Everywhere;
            for f in [re, im] {
                match self.defined(&f, chain)? {
                    Defined::Everywhere => {}
                    Defined::Bent => out = Defined::Bent,
                    other => return Ok(other),
                }
            }
            return Ok(out);
        }
        let target = self.target(form, chain)?;
        let names: Vec<String> = target.iter().map(Coord::name).collect();
        let mut guards: Vec<Guard> = Vec::new();
        for c in form.terms.values() {
            let Some(t) = self.value(c, &names) else { return Ok(Defined::Unknown) };
            if !watch(&t, &mut guards) {
                return Ok(Defined::Unknown);
            }
        }
        guards.retain(|g| !g.of.is_number() && !positive(&g.of));
        guards.sort_by_key(|g| !g.pole);
        let mut out = Defined::Everywhere;
        for g in &guards {
            for cell in &chain.cells {
                match vanishing(&g.of, &names, cell) {
                    Defined::Everywhere => {}
                    Defined::Fails(..) if !g.pole => out = Defined::Bent,
                    other => return Ok(other),
                }
            }
        }
        Ok(out)
    }

    // ---- 鎖どうしの等式 ----

    /// 鎖の等式の行 $\partial\partial M=0$・$\partial(S-T)=0$・$\partial(C_1+C_2)=\partial C_1+\partial C_2$ の答え。
    /// 右辺（か左辺）が 0 か、左右のどちらかが鎖の和で、∂ があるときだけ。集合の等式 $\partial D=C$・$\partial D=\emptyset$ は今までどおり
    pub(crate) fn chain_equation(&self, source: &str) -> Result<Option<Answer>, String> {
        if !source.contains('∂') || source.contains("@int") || source.contains(['∅', '∈', '⊂', '⊆', '/']) {
            return Ok(None);
        }
        let Some((t, k)) = self.equation_halves(source) else { return Ok(None) };
        // 集合の記号のある行は、片側が 0 の鎖の等式 ∂∂(D∪E) = 0 だけ（ほかは集合の等式）
        if source.contains(['∪', '∩', '∖']) && ![t.slice(0, k), t.slice(k + 1, t.toks.len())].iter().any(|s| bare(s) == "0") {
            return Ok(None);
        }
        // 関数・形式に働く ∂f・∂̄f（文書 39 の WF6）は、鎖の境界でない
        if self.has_dolbeault(&t) {
            return Ok(None);
        }
        let (l, r) = (t.slice(0, k), t.slice(k + 1, t.toks.len()));
        let zero = |s: &str| bare(s) == "0";
        let edge = |s: &str| Text::read(bare(s)).is_some_and(|t| t.terms(0, t.toks.len()).iter().any(|(_, a, _)| t.tok(*a) == Some(&Tok::Sym('∂'))));
        let summed = |s: &str| Text::read(bare(s)).is_some_and(|t| !t.signs(0, t.toks.len()).is_empty());
        if !(edge(&l) || edge(&r)) || !(zero(&l) || zero(&r) || summed(&l) || summed(&r)) {
            return Ok(None);
        }
        let read = |s: &str| if zero(s) { Ok(Some(None)) } else { self.chain(s, None, 0).map(|c| c.map(Some)) };
        let (Some(a), Some(b)) = (read(&l)?, read(&r)?) else { return Ok(None) };
        let left = match (a, b) {
            (Some(a), Some(b)) => a.minus(&b).ok_or("左右の範囲の次元か、点の成分の数が違うので、比べられません")?,
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => return Ok(None),
        };
        let when = self.when(source);
        let mut notes = vec!["鎖の境界（向きと重みのついた縁の和）と読みました。集合としての境界（位相の境界）とは別のものです".to_string()];
        let kind = if left.cells.is_empty() {
            let how = if left.cancelled > 0 { format!("向きが逆の {} 組が打ち消し合い、", left.cancelled) } else { String::new() };
            format!("成り立つ（真）。{how}片が 1 つも残りません{when}")
        } else {
            let list: Vec<String> = left.cells.iter().take(8).map(|c| c.label.clone()).filter(|s| !s.is_empty()).collect();
            // 残った片どうしが同じ集合の別の書き方かもしれないときは、偽と言わない
            if self.apart(&left) {
                format!("成り立たない（偽）。打ち消されない片が {} 個残ります（{}）{when}", left.cells.len(), list.join("、"))
            } else {
                format!("真か偽か、この方法では決められません（{} 個の片が、打ち消し合うかを確かめられません）{when}", left.cells.len())
            }
        };
        if !left.twisted.is_empty() {
            notes.push(format!("同じ辺を同じ向きに 2 度通ります（{}）", left.twisted.join("、")));
        }
        // ∂(S+T) = 0: 貼って作った面に向きが付くか
        for s in [&l, &r] {
            if let Some(g) = bare(s).strip_prefix('∂').and_then(|inner| self.chain(inner, None, 0).ok().flatten()).and_then(|c| c.glued()) {
                notes.push(g);
            }
        }
        Ok(Some(Answer { kind, notes, picture: None }))
    }

    /// 残った片が、0 でない鎖か: 多項式の形式を 1 つ積分して 0 でない値が出れば、0 でない
    fn apart(&self, chain: &Chain) -> bool {
        let names: Vec<String> = match &chain.coords {
            Some(v) => v.clone(),
            None if chain.n <= 4 => ["x", "y", "z", "w"][..chain.n].iter().map(|s| s.to_string()).collect(),
            None => (1..=chain.n).map(|k| format!("x{k}")).collect(),
        };
        let coords: Vec<Coord> = names.iter().map(|v| Coord::named(v)).collect();
        let Some(keys) = fieldnum::exterior::keys(chain.n, chain.dims, 64) else { return false };
        let written: Vec<String> = coords.iter().map(Coord::written).collect();
        let mut tests: Vec<String> = vec!["1".into()];
        tests.extend(written.iter().cloned());
        tests.extend(written.iter().map(|v| format!("{v}^(2)")));
        // 閉じた鎖では定数の形式の積分は 0 なので、後に回す
        tests.rotate_left(1);
        tests.iter().any(|c| {
            keys.iter().any(|key| {
                let Some((own, _)) = ordered(&key.iter().map(|k| coords[*k].clone()).collect::<Vec<_>>(), &[]) else { return false };
                let form = Form { degree: chain.dims, terms: [(own, c.clone())].into(), ..Default::default() };
                let one = |cell: &Cell| {
                    let c = self.density(&form, &coords, cell).ok()?;
                    let size = if c == "0" { Size::Exact(Term::zero()) } else if cell.args.is_empty() { Size::Exact(self.value(&c, &[])?) } else { self.numerical(&c, cell, 3)? };
                    Some(scaled(&size, &cell.weight))
                };
                let sizes = chain.cells.iter().map(one).collect::<Option<Vec<_>>>();
                sizes.map(|v| sum(&v.iter().collect::<Vec<_>>())).is_some_and(|s| match s {
                    Size::Exact(t) => number(&t).is_some_and(|v| v.abs() > 1e-9),
                    Size::Near(v, e) => v.norm() > 100.0 * e + 1e-6,
                    Size::Tends(..) => false,
                })
            })
        })
    }
}

impl Chain {
    /// 鎖の差
    fn minus(&self, other: &Chain) -> Option<Chain> {
        // 同じ片の並びなら、比べるまでもない
        if self.cells == other.cells && self.dims == other.dims {
            return Some(Chain { cells: Vec::new(), edge: None, ..self.clone() });
        }
        self.clone().plus(other.clone().times(&Term::int(-1))).ok()
    }
}

/// 「原点 (0, 0)」「点 (1, 2)」。およその座標なら「点 (約 0.707, 0)」
fn place(p: &[Term], sure: bool) -> String {
    if !sure {
        let at = p.iter().map(|t| number(t).map_or("…".into(), |v| crate::critical::num_text((v * 1e3).round() / 1e3))).collect::<Vec<_>>().join(", ");
        return format!("点 (約 {at})");
    }
    let at = p.iter().map(|t| plainly(t).unwrap_or_else(|| "…".into())).collect::<Vec<_>>().join(", ");
    format!("{} ({at})", if p.iter().all(Term::is_zero) { "原点" } else { "点" })
}

/// 片ごとの寄与の名前・値の文・値と、その合計。つぶれた縁も並べておく（スライダーで穴を開くと、ここに寄与が出る）
pub(super) fn tagged(edge: bool, chain: &Chain, parts: &[Part]) -> (Vec<Share>, Option<Share>) {
    let share = |label: String, size: &Size| {
        let size = settled(size);
        let value = match &size {
            Ok(Size::Exact(t)) => both(t).filter(|v| v.im == 0.0).map_or(f64::NAN, |v| v.re),
            Ok(Size::Near(v, e)) if v.im.abs() <= *e => v.re,
            _ => f64::NAN,
        };
        Share { label, text: size.map_or_else(|e| e, |s| shown(&s)), value }
    };
    if parts.is_empty() {
        return (Vec::new(), None);
    }
    let mut list: Vec<Share> = parts
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let label = if p.label.is_empty() { format!("{} 番目", k + 1) } else { p.label.replace(&format!("= {CUT}"), "= ∞").replace(&format!("= −{CUT}"), "= −∞") };
            share(label, &p.size)
        })
        .collect();
    if edge {
        list.extend(chain.collapsed.iter().map(|c| Share { label: c.clone(), text: "0".into(), value: 0.0 }));
    }
    (list, Some(share("合計".into(), &sum(&parts.iter().map(|p| &p.size).collect::<Vec<_>>()))))
}

/// 等式の行の図: 縁の積分の側の、片ごとの寄与と、もう片方の側の値
fn edge_picture(l: &Side, r: &Side) -> Option<Drawn> {
    let (own, other) = if l.pieces.iter().any(|p| p.whole.is_some()) { (l, r) } else { (r, l) };
    let p = own.pieces.iter().find(|p| p.whole.is_some())?;
    let mut out = drawn(&p.chain, p.whole.as_ref(), &p.parts);
    // 縁の積分 1 つと、中の積分 1 つを、同じ倍で比べる行だけ、もう片方の値も並べる
    if let ([_], [q]) = (&own.pieces[..], &other.pieces[..]) {
        if own.rest.is_zero() && other.rest.is_zero() && q.whole.is_none() && tidy(&term::sub(p.by.clone(), q.by.clone())).is_zero() {
            out.other = tagged(false, &q.chain, &q.parts).1.map(|s| Share { label: "中".into(), ..s });
        }
    }
    Some(out)
}

fn no_value(p: &str) -> String {
    if p.is_empty() {
        return "範囲の中に、中身が大きくなりすぎて決まらないので、積分できない所があります（積分の値はありません）".into();
    }
    format!("範囲の中の{p} で中身が決まらないので、積分の値を出せません")
}

/// 縁の向き（外向きが先頭）を、次元ごとの言葉で
fn facing(m: &Chain) -> &'static str {
    match (m.dims, m.n) {
        (1, _) => "。縁は、終わりの端が +、始めの端が −",
        (2, 2) => "。縁は、範囲を左に見て進む向き",
        (2, _) => "。縁は、面を左に見て進む向き",
        (3, 3) => "。縁の面は、外へ向く向き",
        _ => "。縁は、外へ向く方向を先頭に置いた向き",
    }
}

/// 数値の値の文（計算エンジンの式）。誤差の見積もりが大きければ、値を言わない
fn numeral(s: &Size, dims: usize) -> Result<String, String> {
    let (v, e) = match s {
        Size::Exact(t) => return Ok(format!("({})", engine_text(t).ok_or("積分の値を書けません")?)),
        // 数値の値を、式で書いた値として見せない
        _ if super::exactly() => return Err("式で書ける値が見つかりません（値は数値の積分です）".into()),
        Size::Near(v, e) => (*v, *e),
        Size::Tends(..) => return Err("切った範囲の極限が決まりません".into()),
    };
    // 3 重までは今までの道があるので、よく合った値だけ
    let least = if dims > 3 { 1e-6 } else { 1e-9 };
    if e > least * (1.0 + v.norm()) {
        return Err(format!("{dims} 重の数値の積分の誤差が 10⁻⁶ より小さくならないので、値を言えません（1 秒ほどで終わる点の数で止めました）"));
    }
    if dims > 3 {
        crate::expand::add_note(&format!("{dims} 重の数値の積分（ガウスの点。誤差の見積もり {}）", crate::critical::num_text(e)));
    }
    let clean = |x: f64| if x.abs() <= e.max(1e-15) { 0.0 } else { x };
    let (a, b) = (clean(v.re), clean(v.im));
    Ok(match (a == 0.0, b == 0.0) {
        (_, true) => format!("({a})"),
        (true, _) => format!("(({b})*i)"),
        _ => format!("({a}+({b})*i)"),
    })
}

/// 縁の片ごとの寄与の文
fn described(set: &str, chain: &Chain, parts: &[Part]) -> String {
    let edge = bare(set).starts_with('∂');
    let what = if edge { "縁の片ごとの寄与" } else { "片ごとの寄与" };
    let gone = if chain.cancelled > 0 { format!("。逆向きに 2 度通る辺 {} 組は、打ち消し合います", chain.cancelled) } else { String::new() };
    let (shares, Some(total)) = tagged(edge, chain, parts) else {
        return format!("{}（空の鎖）。値は 0{gone}", if edge { "縁の片は残りません" } else { "片は残りません" });
    };
    const MOST: usize = 12;
    let list: Vec<String> = shares.iter().take(parts.len().min(MOST)).map(|s| format!("{} → {}", s.label, s.text)).collect();
    let gone_flat: String = shares[parts.len()..].iter().map(|s| format!("、{} → {}（1 点に縮んだ縁）", s.label, s.text)).collect();
    let more = if parts.len() > MOST { format!("、ほか {} 片", parts.len() - MOST) } else { String::new() };
    format!("{what}: {}{gone_flat}{more}（合計 {}）{gone}", list.join("、"), total.text)
}

/// 向きの付かない面の説明
fn turned(chain: &Chain) -> Option<String> {
    if chain.twisted.is_empty() {
        return chain.glued();
    }
    (!chain.twisted.is_empty()).then(|| {
        format!("{} の辺は、向かいの辺と同じ向きに重なります。写した面には向きが付かない（メビウスの帯など）ので、面そのものにはストークスの定理は使えません。値は、媒介変数の向きで、この辺を 2 度数えたもの", chain.twisted.join("、"))
    })
}

/// 係数がなめらかであるために 0 であってはいけない式
struct Guard {
    of: Term,
    /// 0 の所で値が無い（割る数・ln の中。ちがえば、折れるだけ）
    pole: bool,
}

/// [`Guard`] を集める。分からない関数があれば false
fn watch(t: &Term, out: &mut Vec<Guard>) -> bool {
    let mut add = |g: &Term, pole: bool| {
        if let Some(old) = out.iter_mut().find(|o| o.of == *g) {
            old.pole |= pole;
        } else {
            out.push(Guard { of: g.clone(), pole });
        }
    };
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| watch(t, out)),
        Term::Pow(b, e) => {
            let whole = e.as_rat().is_some_and(|q| *q.denominator() == crate::exact::num::Nat::ONE);
            let negative = e.as_rat().is_some_and(|q| crate::exact::num::sign(q) < 0);
            if !(whole && !negative) && !b.is_number() {
                add(b, negative);
            }
            watch(b, out) && watch(e, out)
        }
        Term::Fn(f, v) => {
            match f {
                Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh => {}
                Func::Abs | Func::Ln if v.len() == 1 => add(&v[0], *f == Func::Ln),
                _ => return false,
            }
            v.iter().all(|t| watch(t, out))
        }
        _ => false,
    }
}

/// θ の式を $a\cos^2\theta+b\cos\theta\sin\theta+d\sin^2\theta$ と見た係数（定数 e は $e\cos^2\theta+e\sin^2\theta$）。その形でなければ None
fn round_form(t: &Term, theta: &str) -> Option<[Term; 3]> {
    fn marked(t: &Term, theta: &str) -> Term {
        let all = |v: &[Term]| v.iter().map(|t| marked(t, theta)).collect::<Vec<_>>();
        match t {
            Term::Fn(f @ (Func::Sin | Func::Cos), v) if v[..] == [Term::Sym(theta.into())] => Term::Sym(if *f == Func::Cos { "#cos" } else { "#sin" }.into()),
            Term::Add(v) => term::add(all(v)),
            Term::Mul(v) => term::mul(all(v)),
            Term::Pow(b, e) => term::pow(marked(b, theta), (**e).clone()),
            _ => t.clone(),
        }
    }
    let t = marked(t, theta);
    let mut out = [Term::zero(), Term::zero(), Term::zero()];
    let mut plus = |k: usize, c: &Term| out[k] = term::add(vec![out[k].clone(), c.clone()]);
    for (i, row) in crate::exact::solve::poly_in(&t, "#cos")?.iter().enumerate() {
        for (j, c) in crate::exact::solve::poly_in(row, "#sin")?.iter().map(tidy).enumerate().filter(|c| !c.1.is_zero()) {
            number(&c)?;
            match (i, j) {
                (0, 0) => [0, 2].into_iter().for_each(|k| plus(k, &c)),
                (2, 0) => plus(0, &c),
                (1, 1) => plus(1, &c),
                (0, 2) => plus(2, &c),
                _ => return None,
            }
        }
    }
    Some(out)
}

/// 割り算・根号・指数の中の、sin・cos の多項式を標準形にした式（短くなるときだけ）
fn rounded(t: &Term) -> Term {
    let all = |v: &[Term]| v.iter().map(rounded).collect::<Vec<_>>();
    let short = |t: &Term| match t {
        Term::Add(_) => super::normal::polynomial(t).filter(|p| p.size() < t.size()).unwrap_or_else(|| rounded(t)),
        _ => rounded(t),
    };
    match t {
        Term::Pow(b, e) => term::pow(short(b), short(e)),
        Term::Fn(f, v) if !matches!(f, Func::Sin | Func::Cos) => term::call(*f, v.iter().map(short).collect()),
        Term::Add(v) => term::add(all(v)),
        Term::Mul(v) => term::mul(all(v)),
        _ => t.clone(),
    }
}

/// 角（端に切った端 N の無い文字）が、割り算・根号・指数の中に出てこない式か
fn calm(t: &Term, cell: &Cell) -> bool {
    let angle = |t: &Term| cell.args.iter().any(|a| !uses(&a.lo, CUT) && !uses(&a.hi, CUT) && uses(t, &a.name));
    match t {
        Term::Pow(b, e) => (e.as_rat().is_some_and(|q| *q.denominator() == crate::exact::num::Nat::ONE && crate::exact::num::sign(q) > 0) || !angle(b) && !angle(e)) && calm(b, cell),
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| calm(t, cell)),
        Term::Fn(Func::Sin | Func::Cos, _) => true,
        Term::Fn(_, v) => !v.iter().any(angle),
        _ => true,
    }
}

/// 文字の入った √ があるか
fn has_root(t: &Term) -> bool {
    match t {
        Term::Pow(b, e) => !b.is_number() && e.as_rat().is_some_and(|q| *q.denominator() != crate::exact::num::Nat::ONE) || has_root(b) || has_root(e),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(has_root),
        _ => false,
    }
}

/// √u を √|u| に替えた式
fn steady(t: &Term) -> Term {
    let all = |v: &[Term]| v.iter().map(steady).collect::<Vec<_>>();
    match t {
        Term::Pow(b, e) if !b.is_number() && e.as_rat().is_some_and(|q| *q.denominator() != crate::exact::num::Nat::ONE) => Term::Pow(Box::new(Term::Fn(Func::Abs, vec![steady(b)])), e.clone()),
        Term::Pow(b, e) => term::pow(steady(b), steady(e)),
        Term::Add(v) => term::add(all(v)),
        Term::Mul(v) => term::mul(all(v)),
        Term::Fn(f, v) => term::call(*f, all(v)),
        _ => t.clone(),
    }
}

/// どの点でも正と、形から分かる式（1 + x² など）
fn positive(t: &Term) -> bool {
    fn square(t: &Term) -> bool {
        match t {
            Term::Num(q) => crate::exact::num::sign(q) >= 0,
            Term::Atom(a) => *a != term::Atom::I,
            Term::Pow(b, e) => e.as_rat().is_some_and(|q| *q.denominator() == crate::exact::num::Nat::ONE && q.numerator() % crate::exact::num::Int::from(2) == crate::exact::num::Int::ZERO) || **b == Term::Atom(term::Atom::E),
            Term::Mul(v) | Term::Add(v) => v.iter().all(square),
            Term::Fn(Func::Exp | Func::Abs, _) => true,
            _ => false,
        }
    }
    match t {
        Term::Add(v) => v.iter().all(square) && v.iter().any(|t| number(t).is_some_and(|x| x > 0.0) || positive(t)),
        Term::Pow(b, _) => **b == Term::Atom(term::Atom::E),
        Term::Fn(Func::Exp, _) => true,
        t => number(t).is_some_and(|x| x > 0.0),
    }
}

/// 式 `g`（座標 `names`）が、片の上のどこかで 0 になるか。0 にならないことは区間の計算で、0 になる点は正確な値で確かめる
fn vanishing(g: &Term, names: &[String], cell: &Cell) -> Defined {
    let k = cell.args.len();
    let letters: Vec<String> = ["x", "y", "z", "w"].iter().map(|s| s.to_string()).chain((5..20).map(|k| format!("x{k}"))).take(k).collect();
    if letters.len() < k {
        return Defined::Unknown;
    }
    let point: Vec<Term> = cell.straight().iter().map(|t| letters.iter().enumerate().fold(t.clone(), |t, (i, v)| put(&t, &[(format!("#{i}"), Term::Sym(v.clone()))]))).collect();
    if point.iter().any(|c| uses(c, CUT)) {
        return Defined::Unknown;
    }
    let on = put(g, &names.iter().cloned().zip(point.iter().cloned()).collect::<Vec<_>>());
    if on.is_number() && !on.is_zero() {
        return Defined::Everywhere;
    }
    let none = Params::new();
    // √ の中は範囲の上で 0 以上なので、絶対値にしても同じ。区間の計算が、丸めで負の数を見て止まらない
    let (on, point): (Term, Vec<Term>) = if cell.bent || cell.args.iter().any(|a| has_root(&a.lo) || has_root(&a.hi)) { (steady(&on), point.iter().map(steady).collect()) } else { (on, point) };
    let Some(p) = engine_text(&on).and_then(|t| program(&t, &letters, &none)) else { return Defined::Unknown };
    // もとの座標のままの式でも確かめる（極座標に直すと、区間が広がることがある）
    let comps: Option<Vec<Program>> = point.iter().map(|c| engine_text(c).and_then(|t| program(&t, &letters, &none))).collect();
    let direct = engine_text(g).and_then(|t| program(&t, names, &none));
    let apart = |b: &[Interval]| {
        let away = |r: Range| matches!(r, Range::Known(i) if i.lo > 0.0 || i.hi < 0.0);
        away(p.eval_interval(b)) || comps.as_ref().zip(direct.as_ref()).is_some_and(|(c, d)| {
            let at: Option<Vec<Interval>> = c.iter().map(|c| if let Range::Known(i) = c.eval_interval(b) { Some(i) } else { None }).collect();
            at.is_some_and(|at| away(d.eval_interval(&at)))
        })
    };
    let mut todo = std::collections::VecDeque::from([vec![Interval::new(0.0, 1.0); k]]);
    let mut tried = 0;
    let mut near: Vec<Vec<f64>> = Vec::new();
    while let Some(b) = todo.pop_front() {
        tried += 1;
        if apart(&b) {
            continue;
        }
        if tried > 3000 {
            near.push(b.iter().map(|i| (i.lo + i.hi) / 2.0).collect());
            if near.len() > 60 {
                break;
            }
            continue;
        }
        let wide = (0..k).max_by(|i, j| (b[*i].hi - b[*i].lo).total_cmp(&(b[*j].hi - b[*j].lo))).unwrap_or(0);
        if k == 0 {
            return Defined::Unknown;
        }
        let mid = (b[wide].lo + b[wide].hi) / 2.0;
        let (mut l, mut h) = (b.clone(), b);
        l[wide].hi = mid;
        h[wide].lo = mid;
        todo.extend([l, h]);
    }
    if near.is_empty() {
        return Defined::Everywhere;
    }
    // 残った箱のそばの、0 になる点を探し、きりのよい座標で正確に確かめる
    let value = |at: &[f64]| {
        let cols: Vec<[f64; 1]> = at.iter().map(|x| [*x]).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let mut out = [0.0];
        p.eval_batch_real(&inputs, &mut out);
        out[0].abs()
    };
    for start in near.iter().step_by((near.len() / 6).max(1)) {
        let mut at = start.clone();
        let mut best = value(&at);
        let mut step = 0.1;
        while step > 1e-12 {
            let mut moved = false;
            for i in 0..k {
                for s in [-step, step] {
                    let mut next = at.clone();
                    next[i] = (next[i] + s).clamp(0.0, 1.0);
                    let v = value(&next);
                    if v < best {
                        (at, best, moved) = (next, v, true);
                    }
                }
            }
            if !moved {
                step /= 2.0;
            }
        }
        // 座標を、小さい分母の分数に寄せる
        let round = |x: f64| (1..=60u64).chain([100, 1000]).find_map(|d| {
            let n = (x * d as f64).round();
            ((x - n / d as f64).abs() < 1e-5).then(|| Term::rat(n as i64, d))
        });
        // 範囲の中の割合がきりのよい点（角度 θ = 2π · 1/4 など）
        if let Some(share) = at.iter().map(|x| round(*x)).collect::<Option<Vec<_>>>() {
            let with: Vec<(String, Term)> = letters.iter().cloned().zip(share).collect();
            if put(&on, &with).is_zero() {
                return Defined::Fails(point.iter().map(|c| put(c, &with)).collect(), true);
            }
        }
        let Some(comps) = &comps else { break };
        let place: Vec<f64> = comps.iter().map(|c| {
            let cols: Vec<[f64; 1]> = at.iter().map(|x| [*x]).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
            let mut out = [0.0];
            c.eval_batch_real(&inputs, &mut out);
            out[0]
        }).collect();
        let Some(exact) = place.iter().map(|x| round(*x)).collect::<Option<Vec<_>>>() else { continue };
        if put(g, &names.iter().cloned().zip(exact.iter().cloned()).collect::<Vec<_>>()).is_zero() {
            return Defined::Fails(exact, true);
        }
    }
    // 符号が変われば、間のどこかで 0（式は、1/0 の無い所では続いている）
    let lattice = (0..5usize.pow(k.min(4) as u32)).map(|n| (0..k).map(|i| (n / 5usize.pow(i.min(3) as u32) % 5) as f64 / 4.0 * 0.98 + 0.011).collect::<Vec<f64>>());
    let signed = |at: &[f64]| {
        let cols: Vec<[f64; 1]> = at.iter().map(|x| [*x]).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let mut out = [0.0];
        p.eval_batch_real(&inputs, &mut out);
        out[0]
    };
    let (mut above, mut below) = (None, None);
    for at in near.iter().cloned().chain(lattice) {
        let v = signed(&at);
        if v > 1e-6 && v.is_finite() {
            above.get_or_insert(at);
        } else if v < -1e-6 && v.is_finite() {
            below.get_or_insert(at);
        }
    }
    let whole = watch(&on, &mut Vec::new()) && {
        let mut inner = Vec::new();
        watch(&on, &mut inner);
        inner.iter().all(|g| !g.pole)
    };
    if let (Some(mut a), Some(mut b), Some(comps), true) = (above, below, &comps, whole) {
        for _ in 0..60 {
            let mid: Vec<f64> = a.iter().zip(&b).map(|(x, y)| (x + y) / 2.0).collect();
            if signed(&mid) > 0.0 { a = mid } else { b = mid }
        }
        let cols: Vec<[f64; 1]> = a.iter().map(|x| [*x]).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let found: Option<Vec<Term>> = comps.iter().map(|c| {
            let mut out = [0.0];
            c.eval_batch_real(&inputs, &mut out);
            crate::exact::num::rat_of_literal((out[0] * 1e6).round() / 1e6).map(Term::Num)
        }).collect();
        if let Some(p) = found {
            return Defined::Fails(p, false);
        }
    }
    Defined::Unknown
}
