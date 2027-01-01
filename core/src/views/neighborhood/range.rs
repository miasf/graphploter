//! 近づく先のすぐ近くまで使える区間演算（文書 30 の DF3）。
//!
//! ふつうの区間演算（`interval.rs`）は、$\frac{x^2-4}{x-2}$ の $x=2$・$\frac{\sin x}{x}$ の $x=0$・$x\to\infty$ のように、近づく先で
//! 分母が 0 になる・箱が無限に延びる所で「分からない」になる。δ を確かめたいのはちょうどそこなので、次の 3 つを足した計算を持つ:
//!
//! - 端が $\pm\infty$ の区間のまま計算する（$\frac1{(0,v]}=[\frac1v,\infty)$・$e^{(-\infty,-\frac1v]}\subset[0,e^{-1/v}]$）
//! - 有理式の部分は、近づく先からの離れ $t$ の多項式に直し、共通の $t^k$ を約して計算する（$x\to\pm\infty$ は $x=\pm\frac1t$）
//! - $\frac00$ になる割り算は、コーシーの平均値の定理 $\frac{N(t)}{D(t)}=\frac{N^{(m)}(\xi)}{D^{(m)}(\xi)}$（$0<\xi<t$）で囲む
//!
//! 値は「箱の中の、式が定義される点での値」を全部含む区間。式の中の数は、倍精度の数として扱う（近づく先で分子・分母がちょうど 0 に
//! 計算されたら、0 とみなす）。

use fieldnum::trees::CollectTree as _;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::Interval;
use crate::parser::{BinOp, Constant, Expr};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// 値の区間（端は ±∞ でもよい）。`lo > hi` は空（どこでも定義されない）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::views) struct Span {
    pub lo: f64,
    pub hi: f64,
    /// 箱の全部で定義されていて連続か
    pub full: bool,
    /// 下・上の端の値は取らないと分かっているか（近づく先そのもの t = 0 は入らない。⌊x⌋ の x → 2⁻ が 1 と言えるように）
    pub open: [bool; 2],
}

const SHUT: [bool; 2] = [false; 2];

const ENTIRE: Span = Span { lo: f64::NEG_INFINITY, hi: f64::INFINITY, full: false, open: SHUT };
const EMPTY: Span = Span { lo: f64::INFINITY, hi: f64::NEG_INFINITY, full: false, open: SHUT };

/// 丸めの分（1 回の計算で 1 ulp、初等関数で 2 ulp ほど。広めに取る）
fn pad(v: f64) -> f64 {
    if v.is_finite() { 2e-15 * v.abs() } else { 0.0 }
}

impl Span {
    pub fn point(v: f64) -> Span {
        Span { lo: v, hi: v, full: true, open: SHUT }
    }

    pub fn new(lo: f64, hi: f64) -> Span {
        Span { lo, hi, full: true, open: SHUT }
    }

    /// 近づく先からの離れ $0<t\le b$（$a=0$ のとき。ほかは [a, b]）
    pub fn away(a: f64, b: f64) -> Span {
        Span { open: [a == 0.0, false], ..Span::new(a, b) }
    }

    /// 計算した端を、丸めの分だけ広げる。数でなければ「分からない」
    fn of(lo: f64, hi: f64, full: bool) -> Span {
        if lo.is_nan() || hi.is_nan() {
            return ENTIRE;
        }
        // あふれて ∞ になった下の端は、いちばん大きい数まで下げる（上の端も同じ）
        let (lo, hi) = (lo.min(f64::MAX), hi.max(f64::MIN));
        Span { lo: lo - pad(lo), hi: hi + pad(hi), full, open: SHUT }
    }

    pub fn is_empty(&self) -> bool {
        self.lo > self.hi
    }

    fn has(&self, v: f64) -> bool {
        self.lo <= v && v <= self.hi
    }

    fn bounded(&self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }

    /// 両方に入る所（同じ値を 2 通りに囲んだとき）
    pub fn and(self, o: Span) -> Span {
        if self.is_empty() || o.is_empty() {
            return EMPTY;
        }
        // 同じ端なら、どちらかで取らないと分かっていればよい
        let lo_open = (self.open[0] && self.lo >= o.lo) || (o.open[0] && o.lo >= self.lo);
        let hi_open = (self.open[1] && self.hi <= o.hi) || (o.open[1] && o.hi <= self.hi);
        Span { lo: self.lo.max(o.lo), hi: self.hi.min(o.hi), full: self.full || o.full, open: [lo_open, hi_open] }
    }

    fn hull(self, o: Span) -> Span {
        if self.is_empty() {
            return o;
        }
        if o.is_empty() {
            return self;
        }
        Span { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi), full: self.full && o.full, open: SHUT }
    }

    fn neg(self) -> Span {
        Span { lo: -self.hi, hi: -self.lo, full: self.full, open: [self.open[1], self.open[0]] }
    }

    pub fn add(self, o: Span) -> Span {
        if self.is_empty() || o.is_empty() {
            return EMPTY;
        }
        let s = Span::of(self.lo + o.lo, self.hi + o.hi, self.full && o.full);
        // 誤差なく足せた端は広げず、取らない端もそのまま
        let exact = |x: f64, y: f64| {
            let v = x + y;
            v.is_finite() && v - x == y && v - y == x
        };
        let (l, h) = (exact(self.lo, o.lo), exact(self.hi, o.hi));
        Span {
            lo: if l { self.lo + o.lo } else { s.lo },
            hi: if h { self.hi + o.hi } else { s.hi },
            open: [l && (self.open[0] || o.open[0]), h && (self.open[1] || o.open[1])],
            ..s
        }
    }

    pub fn sub(self, o: Span) -> Span {
        self.add(o.neg())
    }

    pub fn mul(self, o: Span) -> Span {
        if self.is_empty() || o.is_empty() {
            return EMPTY;
        }
        // ±1 倍は、端をそのままに
        for (a, b) in [(self, o), (o, self)] {
            if a.lo == a.hi && a.lo.abs() == 1.0 {
                let s = if a.lo > 0.0 { b } else { b.neg() };
                return Span { full: a.full && b.full, ..s };
            }
        }
        // 0 × ∞ の角は 0（有限の点の積の極限は、ほかの角が押さえる）
        let p = |a: f64, b: f64| if a == 0.0 || b == 0.0 { 0.0 } else { a * b };
        let c = [p(self.lo, o.lo), p(self.lo, o.hi), p(self.hi, o.lo), p(self.hi, o.hi)];
        Span::of(c.iter().copied().fold(f64::INFINITY, f64::min), c.iter().copied().fold(f64::NEG_INFINITY, f64::max), self.full && o.full)
    }

    fn recip(self) -> Span {
        if self.is_empty() || (self.lo == 0.0 && self.hi == 0.0) {
            return EMPTY;
        }
        if self.lo < 0.0 && self.hi > 0.0 {
            return ENTIRE;
        }
        if self.has(0.0) {
            return if self.lo == 0.0 { Span { lo: Span::of(1.0 / self.hi, 0.0, false).lo, ..ENTIRE } } else { self.neg().recip().neg() };
        }
        Span::of(1.0 / self.hi, 1.0 / self.lo, self.full)
    }

    fn div(self, o: Span) -> Span {
        if o.lo == 1.0 && o.hi == 1.0 {
            return Span { full: self.full && o.full, ..self };
        }
        self.mul(o.recip())
    }

    fn powi(self, e: i32) -> Span {
        if self.is_empty() {
            return EMPTY;
        }
        if e == 0 {
            return Span { full: self.full, ..Span::point(1.0) };
        }
        if e < 0 {
            return self.powi(-e).recip();
        }
        let (a, b) = (self.lo.powi(e), self.hi.powi(e));
        // 累乗の丸めは、指数に比例して大きくなる
        let k = f64::from(e);
        let wide = |lo: f64, hi: f64| {
            let s = Span::of(lo, hi, self.full);
            Span { lo: s.lo - k * pad(s.lo), hi: s.hi + k * pad(s.hi), ..s }
        };
        if e % 2 == 1 {
            wide(a, b)
        } else if self.has(0.0) {
            let s = wide(0.0, a.max(b));
            Span { lo: 0.0, ..s }
        } else {
            wide(a.min(b), a.max(b))
        }
    }

    /// 定義域 [a, b] で切って、増える関数を当てる
    fn rising(self, a: f64, b: f64, f: impl Fn(f64) -> f64) -> Span {
        let (lo, hi) = (self.lo.max(a), self.hi.min(b));
        if self.is_empty() || lo > hi {
            return EMPTY;
        }
        Span::of(f(lo), f(hi), self.full && lo == self.lo && hi == self.hi)
    }

    /// 0 で最小になる偶関数
    fn even(self, f: impl Fn(f64) -> f64) -> Span {
        let (a, b) = (f(self.lo), f(self.hi));
        if self.is_empty() {
            EMPTY
        } else if self.has(0.0) {
            Span { lo: f(0.0), ..Span::of(f(0.0), a.max(b), self.full) }
        } else {
            Span::of(a.min(b), a.max(b), self.full)
        }
    }

    /// c + 2πk の形の点が入るかもしれないか
    fn passes(self, c: f64, period: f64) -> bool {
        let slack = 1e-15 * (self.lo.abs().max(self.hi.abs()) + 1.0);
        ((self.lo - slack - c) / period).ceil() <= ((self.hi + slack - c) / period).floor()
    }

    fn sin(self) -> Span {
        if self.is_empty() {
            return EMPTY;
        }
        if !self.bounded() || self.hi - self.lo >= TAU || self.lo.abs().max(self.hi.abs()) > 1e15 {
            return Span { lo: -1.0, hi: 1.0, full: self.full, open: SHUT };
        }
        let (a, b) = (self.lo.sin(), self.hi.sin());
        let s = Span::of(a.min(b), a.max(b), self.full);
        Span { lo: if self.passes(-FRAC_PI_2, TAU) { -1.0 } else { s.lo.max(-1.0) }, hi: if self.passes(FRAC_PI_2, TAU) { 1.0 } else { s.hi.min(1.0) }, ..s }
    }

    fn cos(self) -> Span {
        if self.is_empty() {
            return EMPTY;
        }
        if !self.bounded() || self.hi - self.lo >= TAU || self.lo.abs().max(self.hi.abs()) > 1e15 {
            return Span { lo: -1.0, hi: 1.0, full: self.full, open: SHUT };
        }
        let (a, b) = (self.lo.cos(), self.hi.cos());
        let s = Span::of(a.min(b), a.max(b), self.full);
        Span { lo: if self.passes(PI, TAU) { -1.0 } else { s.lo.max(-1.0) }, hi: if self.passes(0.0, TAU) { 1.0 } else { s.hi.min(1.0) }, ..s }
    }

    fn tan(self) -> Span {
        if self.is_empty() {
            return EMPTY;
        }
        if !self.bounded() || self.passes(FRAC_PI_2, PI) {
            return ENTIRE;
        }
        Span::of(self.lo.tan(), self.hi.tan(), self.full)
    }

    /// 段のある関数: 両端の値が同じなら連続
    fn step(self, f: impl Fn(f64) -> f64) -> Span {
        if self.is_empty() {
            return EMPTY;
        }
        // 取らない端の値は、すぐ内側の値で
        let inner = |v: f64, up: bool| if v == 0.0 { if up { f64::MIN_POSITIVE } else { -f64::MIN_POSITIVE } } else if up { v.next_up() } else { v.next_down() };
        let a = f(if self.open[0] && self.lo.is_finite() { inner(self.lo, true) } else { self.lo });
        let b = f(if self.open[1] && self.hi.is_finite() { inner(self.hi, false) } else { self.hi });
        if a > b {
            return ENTIRE;
        }
        Span { lo: a, hi: b, full: self.full && a == b, open: SHUT }
    }

    /// $a^b$。底が負の所（$(-1)^n$）は、大きさ $|a|^b$ の両方の符号
    fn pow(self, b: Span) -> Span {
        if self.is_empty() || b.is_empty() {
            return EMPTY;
        }
        if self.lo < 0.0 {
            let size = Span { lo: if self.hi >= 0.0 { 0.0 } else { -self.hi }, hi: (-self.lo).max(self.hi), full: false, open: SHUT }.pow(b);
            return Span { full: false, ..size.hull(size.neg()) };
        }
        // 底についても指数についても単調なので、角の値で決まる
        let c = [self.lo.powf(b.lo), self.lo.powf(b.hi), self.hi.powf(b.lo), self.hi.powf(b.hi)];
        // 1 をまたぐ底・0 をまたぐ指数では、値 1 も通る（角だけでは落ちる）
        let one = if self.has(1.0) || b.has(0.0) { 1.0 } else { c[0] };
        let lo = c.iter().copied().fold(one, f64::min);
        let hi = c.iter().copied().fold(one, f64::max);
        let s = Span::of(lo, hi, self.full && b.full && self.lo > 0.0);
        // 指数の丸めは e·ln(a) 倍になる
        let k = 1.0 + [self.lo, self.hi].iter().filter(|v| **v > 0.0 && v.is_finite()).map(|v| v.ln().abs()).fold(0.0, f64::max);
        Span { lo: (s.lo - k * pad(s.lo)).max(0.0), hi: s.hi + k * pad(s.hi), ..s }
    }
}

/// 近づき方: 変数 $x$ を、離れ $t>0$ で書く
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::views) enum Way {
    /// $x=a+\sigma t$
    At(f64, f64),
    /// $x=\sigma/t$
    Far(f64),
}

impl Way {
    pub fn x(self, t: f64) -> f64 {
        match self {
            Way::At(a, s) => a + s * t,
            Way::Far(s) => s / t,
        }
    }

    /// $x$ を $t$ の式にしたもの
    fn expr(self) -> Expr {
        let t = || Box::new(Expr::Var(T.into()));
        let signed = |s: f64, e: Expr| if s < 0.0 { Expr::Neg(Box::new(e)) } else { e };
        match self {
            Way::At(0.0, s) => signed(s, *t()),
            Way::At(a, s) => Expr::Bin(if s < 0.0 { BinOp::Sub } else { BinOp::Add }, Box::new(Expr::Num(a)), t()),
            Way::Far(s) => signed(s, Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), t())),
        }
    }
}

const T: &str = "#t";

/// 計算の木
enum Node {
    Num(Span),
    Var(usize),
    Neg(Box<Node>),
    Add(Box<Node>, Box<Node>),
    Sub(Box<Node>, Box<Node>),
    Mul(Box<Node>, Box<Node>),
    Div(Box<Node>, Box<Node>),
    Powi(Box<Node>, i32),
    Pow(Box<Node>, Box<Node>),
    /// n 乗根（n は正の奇数）
    Root(Box<Node>, f64),
    Call(Func, Box<Node>),
    Least(Vec<Node>),
    Most(Vec<Node>),
    /// $t^k\,n(t)/d(t)$（係数は低い次数から。$n(0),d(0)\ne0$）
    Rational { k: i32, n: Vec<Span>, d: Vec<Span> },
    /// $\frac00$ の形の割り算: 分子・分母と、その $m$ 階の導関数
    Ratio { top: Box<Node>, bottom: Box<Node>, top_m: Box<Node>, bottom_m: Box<Node> },
    /// 2 通りの囲み
    Both(Box<Node>, Box<Node>),
    /// ほかの関数（計算エンジンの区間演算に任せる）と、値に付ける相対の幅
    Other(Program, f64),
}

/// 式 1 つの、値の囲み
pub(in crate::views) struct Range {
    node: Node,
    /// 区間演算の使えない部分があるか（あれば、囲みはいつも「分からない」）
    pub blind: bool,
    /// 倍精度での値（変数は `node` と同じ並び）
    pub value: Program,
    /// 変数 1 つの式で、見る範囲（外は「定義されない」と同じに扱う。∀x∈(0,1) と書いた文）
    pub window: Option<Window>,
}

/// 変数 1 つの範囲
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::views) struct Window {
    pub lo: f64,
    pub hi: f64,
    /// 端が入らないか
    pub open: [bool; 2],
}

impl Window {
    /// 箱と重なる所（無ければ None）
    fn cut(&self, b: Span) -> Option<Span> {
        let (lo, hi) = (b.lo.max(self.lo), b.hi.min(self.hi));
        let open = [b.open[0] && lo == b.lo || self.open[0] && lo == self.lo, b.open[1] && hi == b.hi || self.open[1] && hi == self.hi];
        (lo < hi || lo == hi && !open[0] && !open[1]).then_some(Span { lo, hi, open, ..b })
    }
}

impl Range {
    /// 変数 `x` の式 `e` を、近づき方 `way` の離れ $t$ の式として囲む
    pub fn toward(e: &Expr, x: &str, way: Way, params: &Params) -> Result<Range, String> {
        let e = settled(e, &[x], params);
        let place = way.expr();
        let inside = e.substitute(&|v| (v == x).then(|| place.clone()));
        let value = Program::compile_with(&inside, &[T], params)?;
        let mut b = Builder { vars: vec![T.into()], params, blind: false, way: Some((x, way, place)) };
        let node = b.build(&e);
        Ok(Range { node, blind: b.blind, value, window: None })
    }

    /// 変数 `vars` の式 `e` を囲む
    pub fn plain(e: &Expr, vars: &[&str], params: &Params) -> Result<Range, String> {
        let e = settled(e, vars, params);
        let value = Program::compile_with(&e, vars, params)?;
        let mut b = Builder { vars: vars.iter().map(|v| v.to_string()).collect(), params, blind: false, way: None };
        let node = b.build(&e);
        Ok(Range { node, blind: b.blind, value, window: None })
    }

    /// 箱の上の値の区間
    pub fn over(&self, boxes: &[Span]) -> Span {
        match (&self.window, boxes) {
            (Some(w), [b]) => w.cut(*b).map_or(EMPTY, |b| eval(&self.node, &[b])),
            _ => eval(&self.node, boxes),
        }
    }

    /// 点での値（桁落ちの分だけ広がった、幅のある値）
    pub fn at(&self, t: f64) -> Span {
        self.over(&[Span::point(t)])
    }

    /// 倍精度での値（囲みが細ければその中心。定義されなければ `None`）
    pub fn number(&self, t: f64) -> Option<f64> {
        let s = self.at(t);
        if s.is_empty() {
            return None;
        }
        if s.bounded() && s.hi - s.lo <= 1e-9 * (s.lo.abs() + s.hi.abs()) {
            return Some(0.5 * (s.lo + s.hi));
        }
        let v = self.direct(&[t]);
        v.is_finite().then_some(v)
    }

    /// 倍精度で計算した値（定義されなければ NaN）
    pub fn direct(&self, at: &[f64]) -> f64 {
        if let (Some(w), [t]) = (&self.window, at) {
            if w.cut(Span::point(*t)).is_none() {
                return f64::NAN;
            }
        }
        let cols: Vec<&[f64]> = at.iter().map(std::slice::from_ref).collect();
        let mut out = [0.0];
        self.value.eval_batch_real(&cols, &mut out);
        out[0]
    }
}

/// スライダーを今の値の数にしたもの（変数と同じ名前のものは、変数のまま）
fn settled(e: &Expr, vars: &[&str], params: &Params) -> Expr {
    e.substitute(&|v| params.get(v).filter(|c| !vars.contains(&v) && c.im == 0.0).map(|c| Expr::Num(c.re)))
}

struct Builder<'a> {
    vars: Vec<String>,
    params: &'a Params,
    blind: bool,
    way: Option<(&'a str, Way, Expr)>,
}

impl Builder<'_> {
    fn build(&mut self, e: &Expr) -> Node {
        // 近づく変数の有理式は、離れ t の多項式の商にして約す
        if let Some((x, way, _)) = &self.way {
            if !matches!(e, Expr::Num(_) | Expr::Const(_)) && e.uses_var(x) {
                if let Some(r) = rational(e, x).and_then(|r| r.toward(*way)) {
                    let direct = self.plain(e);
                    return Node::Both(Box::new(direct), Box::new(r));
                }
            }
        }
        self.plain(e)
    }

    fn sub(&mut self, e: &Expr) -> Box<Node> {
        Box::new(self.build(e))
    }

    fn plain(&mut self, e: &Expr) -> Node {
        match e {
            Expr::Num(v) => Node::Num(Span::point(*v)),
            Expr::Const(Constant::Pi) => Node::Num(Span::of(PI, PI, true)),
            Expr::Const(Constant::E) => Node::Num(Span::of(std::f64::consts::E, std::f64::consts::E, true)),
            Expr::Var(v) => match (self.vars.iter().position(|w| w == v), &self.way) {
                (Some(k), _) => Node::Var(k),
                (None, Some((x, _, place))) if v == x => {
                    let place = place.clone();
                    self.plain(&place)
                }
                _ => self.other(e),
            },
            Expr::Neg(a) => Node::Neg(self.sub(a)),
            Expr::Bin(BinOp::Add, a, b) => Node::Add(self.sub(a), self.sub(b)),
            Expr::Bin(BinOp::Sub, a, b) => Node::Sub(self.sub(a), self.sub(b)),
            Expr::Bin(BinOp::Mul, a, b) => Node::Mul(self.sub(a), self.sub(b)),
            Expr::Bin(BinOp::Div, a, b) => {
                let plain = Node::Div(self.sub(a), self.sub(b));
                match self.ratio(a, b) {
                    Some(r) => Node::Both(Box::new(plain), Box::new(r)),
                    None => plain,
                }
            }
            Expr::Bin(BinOp::Pow, a, b) => match constant(b) {
                Some(n) if n.fract() == 0.0 && n.abs() <= 1024.0 => Node::Powi(self.sub(a), n as i32),
                _ if matches!(**a, Expr::Const(Constant::E)) => Node::Call(Func::Exp, self.sub(b)),
                _ => Node::Pow(self.sub(a), self.sub(b)),
            },
            Expr::Call(Func::Surd, args) if args.len() == 2 => match constant(&args[1]) {
                Some(n) if n > 0.0 && n.rem_euclid(2.0) == 1.0 => Node::Root(self.sub(&args[0]), n),
                _ => self.other(e),
            },
            Expr::Call(f, args) if args.len() == 1 && known(*f) => Node::Call(*f, self.sub(&args[0])),
            Expr::Call(Func::Min, args) if !args.is_empty() => Node::Least(args.iter().map(|a| self.build(a)).collect()),
            Expr::Call(Func::Max, args) if !args.is_empty() => Node::Most(args.iter().map(|a| self.build(a)).collect()),
            _ => self.other(e),
        }
    }

    /// 計算エンジンの区間演算に任せる節
    fn other(&mut self, e: &Expr) -> Node {
        let inside = match &self.way {
            Some((x, _, place)) => e.substitute(&|v| (v == *x).then(|| place.clone())),
            None => e.clone(),
        };
        let vars: Vec<&str> = self.vars.iter().map(String::as_str).collect();
        match Program::compile_with(&inside, &vars, self.params) {
            Ok(p) if p.supports_interval() => {
                // 特殊関数の値は、数だけの引数なら先に小数 1 つにまとめられる。丸めた値なので、幅を付ける
                let special = std::cell::Cell::new(false);
                inside.rewrite(&|e| {
                    if let Expr::Call(f, _) = e {
                        special.set(special.get() || !known(*f) && !matches!(f, Func::Min | Func::Max | Func::Mod | Func::Piece | Func::Guard));
                    }
                    None
                });
                Node::Other(p, if special.get() { SLACK } else { 0.0 })
            }
            _ => {
                self.blind = true;
                Node::Num(ENTIRE)
            }
        }
    }

    /// 近づく先で分子・分母がちょうど 0 になる割り算
    fn ratio(&mut self, a: &Expr, b: &Expr) -> Option<Node> {
        let (x, _, place) = self.way.as_ref()?;
        if !b.uses_var(x) {
            return None;
        }
        let put = |e: &Expr| e.substitute(&|v| (v == *x).then(|| place.clone()));
        let (top, bottom) = (put(a), put(b));
        let params = self.params;
        let zero = |e: &Expr| -> Option<f64> {
            let p = Program::compile_with(e, &[T], params).ok()?;
            let mut out = [0.0];
            p.eval_batch_real(&[&[0.0]], &mut out);
            out[0].is_finite().then_some(out[0])
        };
        let (mut n, mut d) = (top.clone(), bottom.clone());
        let mut m = 0;
        loop {
            if zero(&d)? != 0.0 {
                break;
            }
            if zero(&n)? != 0.0 || m == 6 || n.node_count() + d.node_count() > 4000 {
                return None;
            }
            n = crate::diff::diff(&n, T).ok()?;
            d = crate::diff::diff(&d, T).ok()?;
            m += 1;
        }
        if m == 0 {
            return None;
        }
        // 中身は t の式になったので、近づき方の無い組み立てで
        let mut inner = Builder { vars: self.vars.clone(), params, blind: false, way: None };
        let nodes = [&top, &bottom, &n, &d].map(|e| Box::new(inner.build(e)));
        if inner.blind {
            return None;
        }
        let [top, bottom, top_m, bottom_m] = nodes;
        Some(Node::Ratio { top, bottom, top_m, bottom_m })
    }
}

/// 特殊関数の値に付ける、相対の幅
const SLACK: f64 = 1e-10;

/// 数だけの式の値
fn constant(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => constant(a).map(|v| -v),
        _ => None,
    }
}

/// 自分で囲める 1 引数の関数
fn known(f: Func) -> bool {
    use Func::*;
    matches!(f, Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Exp | Ln | Log10 | Sqrt | Abs | Floor | Ceil | Round | Sign)
}

fn horner(c: &[Span], t: Span) -> Span {
    let Some((last, rest)) = c.split_last() else { return Span::point(0.0) };
    rest.iter().rev().fold(*last, |s, c| s.mul(t).add(*c))
}

fn eval(node: &Node, b: &[Span]) -> Span {
    match node {
        Node::Num(s) => *s,
        Node::Var(k) => b[*k],
        Node::Neg(a) => eval(a, b).neg(),
        Node::Add(x, y) => eval(x, b).add(eval(y, b)),
        Node::Sub(x, y) => eval(x, b).sub(eval(y, b)),
        Node::Mul(x, y) => eval(x, b).mul(eval(y, b)),
        Node::Div(x, y) => eval(x, b).div(eval(y, b)),
        Node::Powi(x, e) => eval(x, b).powi(*e),
        Node::Pow(x, y) => eval(x, b).pow(eval(y, b)),
        Node::Root(x, n) => eval(x, b).rising(f64::NEG_INFINITY, f64::INFINITY, |v| v.signum() * v.abs().powf(1.0 / n)),
        Node::Call(f, x) => call(*f, eval(x, b)),
        Node::Least(v) => pick(v, b, f64::min),
        Node::Most(v) => pick(v, b, f64::max),
        Node::Rational { k, n, d } => {
            let t = b[0];
            let q = horner(n, t).div(horner(d, t));
            match k {
                0 => q,
                1 => t.mul(q),
                k => t.powi(*k).mul(q),
            }
        }
        Node::Ratio { top, bottom, top_m, bottom_m } => {
            // 0 からこの箱の終わりまでの全部で、導関数の比を見る
            let mut near = b.to_vec();
            near[0] = Span::new(0.0, b[0].hi);
            let (n, d) = (eval(top_m, &near), eval(bottom_m, &near));
            let smooth = n.full && d.full && eval(top, &near).full && eval(bottom, &near).full;
            if !smooth || d.is_empty() || d.has(0.0) {
                return ENTIRE;
            }
            Span { full: b[0].lo > 0.0, ..n.div(d) }
        }
        Node::Both(x, y) => eval(x, b).and(eval(y, b)),
        Node::Other(p, slack) => {
            if b.iter().any(|s| !s.bounded()) {
                return ENTIRE;
            }
            let boxes: Vec<Interval> = b.iter().map(|s| Interval::new(s.lo, s.hi)).collect();
            let r = p.eval_interval_dec(&boxes);
            // 囲めないとき（±∞）は、そのまま（0 × ∞ の NaN を端にすると、どの比べ方でも「外れない」になる）
            let wide = |v: f64| if v.is_finite() { slack * (1.0 + v.abs()) } else { 0.0 };
            if r.lo.is_nan() || r.hi.is_nan() {
                return ENTIRE;
            }
            if r.is_empty() { EMPTY } else { Span { lo: r.lo - wide(r.lo), hi: r.hi + wide(r.hi), full: r.dec >= crate::interval::Dec::Dac, open: SHUT } }
        }
    }
}

fn pick(v: &[Node], b: &[Span], f: fn(f64, f64) -> f64) -> Span {
    let all: Vec<Span> = v.iter().map(|n| eval(n, b)).collect();
    // 定義されない引数があるときの値は、計算エンジンの決まり（残りから選ぶ・NaN）によるので、決めない
    if all.iter().any(Span::is_empty) {
        return ENTIRE;
    }
    let s = all[1..].iter().fold(all[0], |a, s| Span { lo: f(a.lo, s.lo), hi: f(a.hi, s.hi), full: a.full && s.full, open: SHUT });
    if s.full { s } else { all.iter().fold(s, |a, x| Span { full: false, ..a.hull(*x) }) }
}

fn call(f: Func, a: Span) -> Span {
    use Func::*;
    if a.is_empty() {
        return EMPTY;
    }
    let inf = f64::INFINITY;
    match f {
        Sin => a.sin(),
        Cos => a.cos(),
        Tan => a.tan(),
        Sec => a.cos().recip(),
        Csc => a.sin().recip(),
        Cot => a.cos().div(a.sin()),
        Asin => a.rising(-1.0, 1.0, f64::asin),
        Acos => a.neg().rising(-1.0, 1.0, |v| (-v).acos()),
        Atan => a.rising(-inf, inf, f64::atan),
        Sinh => a.rising(-inf, inf, f64::sinh),
        Tanh => a.rising(-inf, inf, f64::tanh),
        Asinh => a.rising(-inf, inf, f64::asinh),
        Exp => a.rising(-inf, inf, f64::exp),
        Cosh => a.even(f64::cosh),
        Abs => a.even(f64::abs),
        Acosh => a.rising(1.0, inf, f64::acosh),
        Atanh if a.lo >= 1.0 || a.hi <= -1.0 => EMPTY,
        Atanh => a.rising(-1.0, 1.0, f64::atanh),
        Ln | Log10 if a.hi <= 0.0 => EMPTY,
        Ln | Log10 => {
            let s = a.rising(0.0, inf, |v| if v == 0.0 { -inf } else if f == Ln { v.ln() } else { v.log10() });
            Span { full: s.full && a.lo > 0.0, ..s }
        }
        Sqrt => a.rising(0.0, inf, f64::sqrt),
        Floor => a.step(f64::floor),
        Ceil => a.step(f64::ceil),
        Round => a.step(|v| (v - 0.5).ceil()).hull(a.step(|v| (v + 0.5).floor())),
        Sign => a.step(|v| if v == 0.0 { 0.0 } else { v.signum() }),
        _ => ENTIRE,
    }
}

/// 有理式 $N(x)/D(x)$（係数は低い次数から）
struct Rational {
    n: Vec<Span>,
    d: Vec<Span>,
}

/// 多項式の次数の上限（これより高い有理式は、式のまま囲む）
const DEGREE: usize = 60;

fn trim(mut p: Vec<Span>) -> Vec<Span> {
    while p.last().is_some_and(|c| c.lo == 0.0 && c.hi == 0.0) {
        p.pop();
    }
    p
}

fn times(a: &[Span], b: &[Span]) -> Vec<Span> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![Span::point(0.0); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = sum(out[i + j], product(*x, *y));
        }
    }
    trim(out)
}

fn plus(a: &[Span], b: &[Span]) -> Vec<Span> {
    let zero = Span::point(0.0);
    trim((0..a.len().max(b.len())).map(|k| sum(a.get(k).copied().unwrap_or(zero), b.get(k).copied().unwrap_or(zero))).collect())
}

/// 係数の計算。整数のように誤差なく計算できたとき・ちょうど 0 になったときは、幅を付けない
fn sum(a: Span, b: Span) -> Span {
    if let (Some(x), Some(y)) = (exact(a), exact(b)) {
        let s = x + y;
        if s == 0.0 || (s - x == y && s - y == x) {
            return Span::point(s);
        }
    }
    a.add(b)
}

fn product(a: Span, b: Span) -> Span {
    if let (Some(x), Some(y)) = (exact(a), exact(b)) {
        let p = x * y;
        if x.mul_add(y, -p) == 0.0 {
            return Span::point(p);
        }
    }
    a.mul(b)
}

fn exact(a: Span) -> Option<f64> {
    (a.lo == a.hi).then_some(a.lo)
}

fn rational(e: &Expr, x: &str) -> Option<Rational> {
    let one = || vec![Span::point(1.0)];
    let r = match e {
        Expr::Num(v) if v.is_finite() => Rational { n: trim(vec![Span::point(*v)]), d: one() },
        Expr::Const(Constant::Pi) => Rational { n: vec![Span::of(PI, PI, true)], d: one() },
        Expr::Const(Constant::E) => Rational { n: vec![Span::of(std::f64::consts::E, std::f64::consts::E, true)], d: one() },
        Expr::Var(v) if v == x => Rational { n: vec![Span::point(0.0), Span::point(1.0)], d: one() },
        Expr::Neg(a) => {
            let a = rational(a, x)?;
            Rational { n: a.n.iter().map(|c| c.neg()).collect(), d: a.d }
        }
        Expr::Bin(op, a, b) => {
            if *op == BinOp::Pow {
                let k = constant(b).filter(|k| k.fract() == 0.0 && k.abs() <= DEGREE as f64)? as i32;
                let a = rational(a, x)?;
                let (mut n, mut d) = (one(), one());
                for _ in 0..k.abs() {
                    (n, d) = (times(&n, &a.n), times(&d, &a.d));
                    if n.len().max(d.len()) > DEGREE + 1 {
                        return None;
                    }
                }
                return if k >= 0 { Some(Rational { n, d }) } else if n.is_empty() { None } else { Some(Rational { n: d, d: n }) };
            }
            let (a, b) = (rational(a, x)?, rational(b, x)?);
            let same = a.d == b.d;
            match op {
                BinOp::Mul => Rational { n: times(&a.n, &b.n), d: times(&a.d, &b.d) },
                BinOp::Div => Rational { n: times(&a.n, &b.d), d: times(&a.d, &b.n) },
                _ => {
                    let minus: Vec<Span> = if *op == BinOp::Sub { b.n.iter().map(|c| c.neg()).collect() } else { b.n.clone() };
                    if same {
                        Rational { n: plus(&a.n, &minus), d: a.d }
                    } else {
                        Rational { n: plus(&times(&a.n, &b.d), &times(&minus, &a.d)), d: times(&a.d, &b.d) }
                    }
                }
            }
        }
        _ => return None,
    };
    (!r.d.is_empty() && r.n.len().max(r.d.len()) <= DEGREE + 1).then_some(r)
}

/// $p(a+st)$ の係数
fn shifted(p: &[Span], a: f64, s: f64) -> Vec<Span> {
    let step = [Span::point(a), Span::point(s)];
    p.iter().rev().fold(Vec::new(), |out, c| plus(&times(&out, &step), &[*c]))
}

impl Rational {
    /// 離れ $t$ の式 $t^k\,n(t)/d(t)$
    fn toward(self, way: Way) -> Option<Node> {
        let zero = |c: &Span| c.lo == 0.0 && c.hi == 0.0;
        if self.n.is_empty() {
            return None;
        }
        let (mut k, n, d) = match way {
            Way::At(a, s) => (0, shifted(&self.n, a, s), shifted(&self.d, a, s)),
            // N(s/t) = t^{-deg N}·(係数を逆に並べた多項式)
            Way::Far(s) => {
                let turned = |p: &[Span]| -> Vec<Span> { p.iter().enumerate().rev().map(|(i, c)| if s < 0.0 && i % 2 == 1 { c.neg() } else { *c }).collect() };
                (self.d.len() as i32 - self.n.len() as i32, turned(&self.n), turned(&self.d))
            }
        };
        let lowest = |p: &[Span]| p.iter().position(|c| !zero(c));
        let (i, j) = (lowest(&n)?, lowest(&d)?);
        k += i as i32 - j as i32;
        Some(Node::Rational { k, n: trim(n[i..].to_vec()), d: trim(d[j..].to_vec()) })
    }
}

/// 2 変数の有理式を、極座標 $(a+rc,\,b+rs)$ の $r^k\,n/d$ にしたもの
pub(super) struct Polar {
    k: i32,
    n: Vec<(u32, u32, Span)>,
    d: Vec<(u32, u32, Span)>,
}

type Two = std::collections::BTreeMap<(u32, u32), Span>;

fn two_times(a: &Two, b: &Two) -> Two {
    let mut out = Two::new();
    for (p, x) in a {
        for (q, y) in b {
            let c = out.entry((p.0 + q.0, p.1 + q.1)).or_insert(Span::point(0.0));
            *c = sum(*c, product(*x, *y));
        }
    }
    out.retain(|_, c| !(c.lo == 0.0 && c.hi == 0.0));
    out
}

fn two_plus(a: &Two, b: &Two) -> Two {
    let mut out = a.clone();
    for (p, y) in b {
        let c = out.entry(*p).or_insert(Span::point(0.0));
        *c = sum(*c, *y);
    }
    out.retain(|_, c| !(c.lo == 0.0 && c.hi == 0.0));
    out
}

fn two_neg(a: &Two) -> Two {
    a.iter().map(|(k, c)| (*k, c.neg())).collect_tree()
}

/// 変数 `x` を $a+x$・`y` を $b+y$ にした、2 変数の有理式
fn two(e: &Expr, vars: &[String; 2], at: [f64; 2]) -> Option<(Two, Two)> {
    let number = |v: Span| Two::from_iter((!(v.lo == 0.0 && v.hi == 0.0)).then_some(((0, 0), v)));
    let one = || number(Span::point(1.0));
    let whole = |n: Two| Some((n, one()));
    let small = |t: &Two| t.keys().all(|(i, j)| i + j <= DEGREE as u32);
    let r = match e {
        Expr::Num(v) if v.is_finite() => return whole(number(Span::point(*v))),
        Expr::Const(Constant::Pi) => return whole(number(Span::of(PI, PI, true))),
        Expr::Var(v) => {
            let k = vars.iter().position(|w| w == v)?;
            let mut p = number(Span::point(at[k]));
            p.insert(if k == 0 { (1, 0) } else { (0, 1) }, Span::point(1.0));
            return whole(p);
        }
        Expr::Neg(a) => {
            let (n, d) = two(a, vars, at)?;
            (two_neg(&n), d)
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let k = constant(b).filter(|k| k.fract() == 0.0 && (0.0..=20.0).contains(k))? as i32;
            let a = two(a, vars, at)?;
            let (mut n, mut d) = (one(), one());
            for _ in 0..k {
                (n, d) = (two_times(&n, &a.0), two_times(&d, &a.1));
                if !small(&n) || !small(&d) {
                    return None;
                }
            }
            (n, d)
        }
        Expr::Bin(op, a, b) => {
            let (a, b) = (two(a, vars, at)?, two(b, vars, at)?);
            match op {
                BinOp::Mul => (two_times(&a.0, &b.0), two_times(&a.1, &b.1)),
                BinOp::Div => (two_times(&a.0, &b.1), two_times(&a.1, &b.0)),
                _ => {
                    let m = if *op == BinOp::Sub { two_neg(&b.0) } else { b.0 };
                    if a.1 == b.1 { (two_plus(&a.0, &m), a.1) } else { (two_plus(&two_times(&a.0, &b.1), &two_times(&m, &a.1)), two_times(&a.1, &b.1)) }
                }
            }
        }
        _ => return None,
    };
    (!r.1.is_empty() && small(&r.0) && small(&r.1)).then_some(r)
}

impl Polar {
    pub fn of(e: &Expr, vars: &[String; 2], at: [f64; 2], params: &Params) -> Option<Polar> {
        let e = settled(e, &[&vars[0], &vars[1]], params);
        let (n, d) = two(&e, vars, at)?;
        let low = |t: &Two| t.keys().map(|(i, j)| i + j).min();
        let (i, j) = (low(&n).unwrap_or(0), low(&d)?);
        // 何乗の r が残っているかは、項ごとに (次数 − いちばん低い次数)
        let list = |t: &Two| t.iter().map(|(k, c)| (k.0, k.1, *c)).collect();
        Some(Polar { k: i as i32 - j as i32, n: list(&n), d: list(&d) })
    }

    /// $r$ と、向き $c=\cos\theta$・$s=\sin\theta$ の箱の上の値
    pub fn over(&self, r: Span, c: Span, s: Span) -> Span {
        let poly = |list: &[(u32, u32, Span)]| {
            let low = list.iter().map(|(i, j, _)| i + j).min().unwrap_or(0);
            list.iter().fold(Span::point(0.0), |sum, (i, j, a)| sum.add(a.mul(r.powi((i + j - low) as i32)).mul(c.powi(*i as i32)).mul(s.powi(*j as i32))))
        };
        let q = poly(&self.n).div(poly(&self.d));
        if self.k == 0 { q } else { r.powi(self.k).mul(q) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(text: &str, way: Way) -> Range {
        Range::toward(&crate::parser::parse(text).unwrap(), "x", way, &Params::new()).unwrap()
    }

    fn near(text: &str, way: Way, v: f64) -> Span {
        range(text, way).over(&[Span::new(0.0, v)])
    }

    #[test]
    fn boxes_that_touch_the_target_are_bounded() {
        // (式, 近づき方, 0 < t ≤ 0.01 での値の範囲（外側）)
        for (f, way, lo, hi) in [
            ("sin(x)/x", Way::At(0.0, 1.0), 0.9998, 1.0001),
            ("(1-cos(x))/x^2", Way::At(0.0, -1.0), 0.49, 0.51),
            ("(x^2-4)/(x-2)", Way::At(2.0, 1.0), 3.999, 4.011),
            ("(x^2-4)/(x-2)", Way::At(2.0, -1.0), 3.989, 4.001),
            ("x*sin(1/x)", Way::At(0.0, 1.0), -0.0101, 0.0101),
            ("(2x^2+1)/(x^2+3)", Way::Far(1.0), 1.99, 2.01),
            ("exp(-x)", Way::Far(1.0), 0.0, 1e-43),
            ("atan(x)", Way::Far(-1.0), -1.571, -1.56),
            ("sin(x)/x", Way::Far(1.0), -0.0101, 0.0101),
            ("exp(-1/x^2)", Way::At(0.0, 1.0), 0.0, 1e-300),
        ] {
            let s = near(f, way, 0.01);
            assert!(lo <= s.lo && s.hi <= hi, "{f}: {s:?}");
        }
        let s = near("1/(x-2)^2", Way::At(2.0, -1.0), 0.1);
        assert!(s.lo > 99.9 && s.hi == f64::INFINITY, "{s:?}");
        let s = near("x^3-x", Way::Far(-1.0), 0.1);
        assert!(s.hi < -900.0 && s.lo == f64::NEG_INFINITY, "{s:?}");
        assert!(near("ln(x)", Way::At(0.0, 1.0), 0.1).hi < -2.3);
        // 近づく先そのものは入らないので、跳びの片側の値が決まる
        for (f, a, d, want) in [("floor(x)", 2.0, -1.0, 1.0), ("floor(x)", 2.0, 1.0, 2.0), ("ceil(x)", 2.0, 1.0, 3.0), ("sign(x)", 0.0, -1.0, -1.0), ("sign(x-3)", 3.0, 1.0, 1.0)] {
            let s = range(f, Way::At(a, d)).over(&[Span::away(0.0, 0.5)]);
            assert!(s.lo == want && s.hi == want, "{f}: {s:?}");
        }
        assert!(near("sqrt(x)", Way::At(0.0, -1.0), 0.1).hi <= 0.0);
    }

    /// 箱の中の点での値は、必ず囲みに入る
    #[test]
    fn every_value_is_inside() {
        let texts = [
            "x^3-2x+1", "sin(3x)/(x+2)", "abs(x-1)^(1/3)", "exp(sin(x))", "floor(2x)+x", "max(x,1-x)", "tan(x/2)", "ln(x^2+1)-x", "(x+1)^x", "cos(x)^3",
            "(sin(x)-x)/x^3", "(exp(x)-1)/x", "x/(1+abs(x))", "sqrt(x+3)", "asin(x/4)", "sign(x-1)", "(-2)^3 x", "cosh(x)-sinh(x)", "acos(x/5)", "round(x)",
        ];
        for text in texts {
            for way in [Way::At(0.0, 1.0), Way::At(1.0, -1.0), Way::At(0.7, 1.0), Way::Far(1.0), Way::Far(-1.0)] {
                let r = range(text, way);
                for i in 0..60 {
                    let (a, b) = (0.05 * f64::from(i), 0.05 * f64::from(i) + [0.0, 0.01, 0.2, 1.0][i as usize % 4]);
                    let s = r.over(&[Span::new(a, b)]);
                    for j in 0..=8 {
                        let t = a + (b - a) * f64::from(j) / 8.0;
                        let v = r.direct(&[t]);
                        if t > 0.0 && v.is_finite() {
                            let slack = 1e-9 * (1.0 + v.abs());
                            assert!(s.lo - slack <= v && v <= s.hi + slack, "{text} {way:?} t = {t}: {v} ∉ {s:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn polar_form_cancels_the_radius() {
        let e = crate::parser::parse("x^2 y/(x^2+y^2)").unwrap();
        let p = Polar::of(&e, &["x".into(), "y".into()], [0.0, 0.0], &Params::new()).unwrap();
        let s = p.over(Span::new(0.0, 0.1), Span::new(0.6, 0.61), Span::new(0.79, 0.8));
        assert!(s.lo >= -1e-9 && s.hi < 0.035, "{s:?}");
    }
}
