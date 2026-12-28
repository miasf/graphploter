//! 箱の上での、式の値と、座標ごとの傾きの範囲（区間の計算）。導関数の式は作らず、命令の列を 1 度たどって値と傾きを一緒に求める。
//!
//! 折れ目のある関数（$|u|$・min・max）の傾きは、両側の傾きを含む範囲にする。値が飛ぶ所を含む箱（floor など）・定義されない所を含む箱は
//! 「分からない」（None）

use super::P3;
use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::interval::{self as iv, Interval};
use crate::parser::BinOp;

/// 傾きの範囲（端は ±∞ でもよい）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub lo: f64,
    pub hi: f64,
}

const ZERO: Range = Range { lo: 0.0, hi: 0.0 };
const ALL: Range = Range { lo: f64::NEG_INFINITY, hi: f64::INFINITY };

/// 丸めの分を外へ広げる。ちょうど 0 は 0 のまま（使わない座標の傾き）
fn wide(lo: f64, hi: f64) -> Range {
    if lo == 0.0 && hi == 0.0 {
        return ZERO;
    }
    if lo.is_nan() || hi.is_nan() {
        return ALL;
    }
    Range { lo: lo.next_down(), hi: hi.next_up() }
}

impl Range {
    fn of(i: Interval) -> Range {
        Range { lo: i.lo, hi: i.hi }
    }

    fn add(self, o: Range) -> Range {
        if self == ZERO {
            return o;
        }
        if o == ZERO {
            return self;
        }
        wide(self.lo + o.lo, self.hi + o.hi)
    }

    fn neg(self) -> Range {
        Range { lo: 0.0 - self.hi, hi: 0.0 - self.lo }
    }

    fn mul(self, o: Range) -> Range {
        if self == ZERO || o == ZERO {
            return ZERO;
        }
        // 0 × ∞ は 0（端が ∞ なのは「いくらでも大きい」の意味で、値は有限）
        let m = |a: f64, b: f64| if a == 0.0 || b == 0.0 { 0.0 } else { a * b };
        let all = [m(self.lo, o.lo), m(self.lo, o.hi), m(self.hi, o.lo), m(self.hi, o.hi)];
        wide(all.iter().copied().fold(f64::INFINITY, f64::min), all.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    }

    /// 0 を含まないときの逆数
    fn recip(self) -> Range {
        if self.lo > 0.0 || self.hi < 0.0 {
            wide(1.0 / self.hi, 1.0 / self.lo)
        } else {
            ALL
        }
    }

    fn hull(self, o: Range) -> Range {
        Range { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi) }
    }

    /// 0 をまたがない
    pub fn has_sign(self) -> bool {
        self.lo > 0.0 || self.hi < 0.0
    }
}

/// 命令 1 つの値と傾き
type R = (Interval, [Range; 3]);

thread_local! {
    static REGS: std::cell::Cell<Vec<R>> = const { std::cell::Cell::new(Vec::new()) };
}

/// 値と、3 つの座標の向きの傾き
#[derive(Debug, Clone, Copy)]
pub struct Bound {
    pub value: Range,
    pub slope: [Range; 3],
}

impl Bound {
    /// 向き `u` の傾きの範囲
    pub fn along(&self, u: P3) -> Range {
        let (mut lo, mut hi, mut size) = (0.0f64, 0.0f64, 0.0f64);
        for (s, u) in self.slope.iter().zip(u) {
            if u == 0.0 || *s == ZERO {
                continue;
            }
            let (x, y) = if u > 0.0 { (s.lo * u, s.hi * u) } else { (s.hi * u, s.lo * u) };
            lo += x;
            hi += y;
            size += x.abs().max(y.abs());
        }
        // 掛け算と足し算の丸めの分を外へ広げる
        let pad = 8.0 * f64::EPSILON * size;
        if lo.is_nan() || hi.is_nan() { ALL } else { Range { lo: lo - pad, hi: hi + pad } }
    }
}

/// 3 変数の式の、値と傾きの計算
pub struct Slopes {
    prog: Program,
    ops: Vec<OpView>,
    out: usize,
}

impl Slopes {
    /// 区間の計算が使えない式（特殊関数・複素数・座標が 3 つでない）は None
    pub fn new(prog: &Program) -> Option<Slopes> {
        if prog.vars().len() != 3 || !prog.supports_interval() {
            return None;
        }
        let (ops, out) = prog.view();
        let known = |op: &OpView| match op {
            OpView::Other => false,
            OpView::Const(c) => c.im == 0.0 && !c.re.is_nan(),
            _ => true,
        };
        ops.iter().all(known).then(|| Slopes { prog: prog.clone(), ops, out })
    }

    pub fn cost(&self) -> usize {
        self.ops.len().max(1)
    }

    /// 箱 [lo, hi] の全部で値が `below` なら 0 以下、そうでなければ正か（値だけの区間の計算。傾きより速い）
    pub fn one_side(&self, lo: P3, hi: P3, below: bool) -> bool {
        let v = self.prog.eval_interval_dec(&[0, 1, 2].map(|a| Interval { lo: lo[a], hi: hi[a] }));
        !v.is_empty() && v.dec >= iv::Dec::Def && if below { v.hi <= 0.0 } else { v.lo > 0.0 }
    }

    /// 箱 [lo, hi] の上の範囲。定義されない・飛ぶ所があるかもしれなければ None
    pub fn bound(&self, lo: P3, hi: P3) -> Option<Bound> {
        let b = self.raw(lo, hi)?;
        let v = b.value;
        // 片の付かない箱だけ、真ん中の値と傾きからの見積もり（平均値の定理）で詰める
        if v.lo > 0.0 || v.hi < 0.0 || (0..3).any(|a| b.slope[a].has_sign()) {
            return Some(b);
        }
        let mid = [0, 1, 2].map(|a| 0.5 * (lo[a] + hi[a]));
        let c = self.raw(mid, mid)?.value;
        let mut around = c;
        for a in 0..3 {
            let r = 0.5 * (hi[a] - lo[a]);
            if r > 0.0 {
                around = around.add(b.slope[a].mul(Range { lo: -r, hi: r }));
            }
        }
        Some(Bound { value: Range { lo: v.lo.max(around.lo), hi: v.hi.min(around.hi) }, ..b })
    }

    fn raw(&self, lo: P3, hi: P3) -> Option<Bound> {
        // 命令ごとの置き場は使い回す（1 回の描画に何千回も呼ばれる）
        let mut regs = REGS.with(|r| r.take());
        regs.clear();
        let b = self.fill(lo, hi, &mut regs);
        REGS.with(|r| r.set(regs));
        b
    }

    fn fill(&self, lo: P3, hi: P3, regs: &mut Vec<R>) -> Option<Bound> {
        let infinite = |k: usize| matches!(&self.ops[k], OpView::Const(c) if c.re.is_infinite());
        let none = [ZERO; 3];
        let each = |d: [Range; 3], by: Range| d.map(|x| x.mul(by));
        let plus = |a: [Range; 3], b: [Range; 3]| [a[0].add(b[0]), a[1].add(b[1]), a[2].add(b[2])];
        let flat = |d: &[Range; 3]| d.iter().all(|x| *x == ZERO);
        // 傾きが分からない（使わない座標は 0 のまま）
        let any = |d: [Range; 3]| d.map(|x| if x == ZERO { ZERO } else { ALL });
        for op in &self.ops {
            let r = |k: usize| regs[k];
            let v: R = match op {
                OpView::Other => return None,
                OpView::Const(c) => (Interval { lo: c.re, hi: c.re }, none),
                OpView::Var(k) => {
                    let mut d = none;
                    d[*k] = Range { lo: 1.0, hi: 1.0 };
                    (Interval { lo: lo[*k], hi: hi[*k] }, d)
                }
                OpView::Neg(a) => (iv::neg(r(*a).0)?, r(*a).1.map(Range::neg)),
                OpView::Bin(o, a, b) => {
                    if infinite(*a) || infinite(*b) {
                        return None;
                    }
                    let ((x, dx), (y, dy)) = (r(*a), r(*b));
                    let (rx, ry) = (Range::of(x), Range::of(y));
                    match o {
                        BinOp::Add => (iv::add(x, y)?, plus(dx, dy)),
                        BinOp::Sub => (iv::sub(x, y)?, plus(dx, dy.map(Range::neg))),
                        BinOp::Mul if a == b => (iv::powi(x, 2)?, each(dx, rx.add(rx))),
                        BinOp::Mul => (iv::mul(x, y)?, plus(each(dx, ry), each(dy, rx))),
                        BinOp::Div => {
                            let v = iv::div(x, y)?;
                            let top = plus(dx, each(dy, Range::of(v).neg()));
                            (v, each(top, ry.recip()))
                        }
                        BinOp::Pow => {
                            let v = iv::pow(x, y)?;
                            if y.lo == y.hi && flat(&dy) {
                                let e = y.lo;
                                let less = if e == 1.0 {
                                    Some(Interval { lo: 1.0, hi: 1.0 })
                                } else if e == 2.0 {
                                    Some(x)
                                } else {
                                    iv::pow(x, Interval { lo: e - 1.0, hi: e - 1.0 })
                                };
                                match less {
                                    Some(p) => (v, each(dx, Range::of(p).mul(Range { lo: e, hi: e }))),
                                    // √u の u = 0 など: 傾きは限りなく大きいが、向きは決まる
                                    None if x.lo >= 0.0 && e > 0.0 => (v, each(dx, Range { lo: 0.0, hi: f64::INFINITY })),
                                    None => (v, any(dx)),
                                }
                            } else if x.lo > 0.0 {
                                let from_base = each(dx, ry.mul(rx.recip()));
                                let from_exp = match iv::ln(x) {
                                    Some(l) => each(dy, Range::of(l)),
                                    None => any(dy),
                                };
                                (v, each(plus(from_base, from_exp), Range::of(v)))
                            } else {
                                (v, plus(any(dx), any(dy)))
                            }
                        }
                        #[allow(unreachable_patterns)]
                        _ => return None,
                    }
                }
                OpView::Call(f, args) => match (f, args.as_slice()) {
                    (Func::Min | Func::Max, &[a, b]) => {
                        // 値の無い所を外にする包み（min(+∞, g)・max(−∞, g)）は g そのもの
                        if infinite(a) || infinite(b) {
                            let (inf, g) = if infinite(a) { (a, b) } else { (b, a) };
                            if (r(inf).0.lo > 0.0) != (*f == Func::Min) {
                                return None;
                            }
                            r(g)
                        } else {
                            let ((x, dx), (y, dy)) = (r(a), r(b));
                            let (v, first, second) = if *f == Func::Min { (iv::min(x, y)?, x.hi < y.lo, y.hi < x.lo) } else { (iv::max(x, y)?, x.lo > y.hi, y.lo > x.hi) };
                            let d = if first {
                                dx
                            } else if second {
                                dy
                            } else {
                                [0, 1, 2].map(|k| dx[k].hull(dy[k]))
                            };
                            (v, d)
                        }
                    }
                    (Func::Guard, &[a, _]) => r(a),
                    (_, &[a]) => {
                        if infinite(a) {
                            return None;
                        }
                        let (x, dx) = r(a);
                        let rx = Range::of(x);
                        let one = Range { lo: 1.0, hi: 1.0 };
                        let up = Range { lo: 0.0, hi: f64::INFINITY };
                        match f {
                            Func::Sin => (iv::sin(x)?, each(dx, Range::of(iv::cos(x)?))),
                            Func::Cos => (iv::cos(x)?, each(dx, Range::of(iv::sin(x)?).neg())),
                            Func::Tan => {
                                let v = iv::tan(x)?;
                                (v, each(dx, one.add(Range::of(iv::powi(v, 2)?))))
                            }
                            Func::Asin => (iv::asin(x)?, each(dx, Range { lo: 1.0, hi: f64::INFINITY })),
                            Func::Acos => (iv::acos(x)?, each(dx, Range { lo: f64::NEG_INFINITY, hi: -1.0 })),
                            Func::Atan => (iv::atan(x)?, each(dx, one.add(Range::of(iv::powi(x, 2)?)).recip())),
                            Func::Sinh => (iv::sinh(x)?, each(dx, Range::of(iv::cosh(x)?))),
                            Func::Cosh => (iv::cosh(x)?, each(dx, Range::of(iv::sinh(x)?))),
                            Func::Tanh => (iv::tanh(x)?, each(dx, Range { lo: 0.0, hi: 1.0 })),
                            Func::Asinh => (iv::asinh(x)?, each(dx, Range { lo: 0.0, hi: 1.0 })),
                            Func::Acosh => (iv::acosh(x)?, each(dx, up)),
                            Func::Atanh => (iv::atanh(x)?, each(dx, Range { lo: 1.0, hi: f64::INFINITY })),
                            Func::Exp => {
                                let v = iv::exp(x)?;
                                (v, each(dx, Range::of(v)))
                            }
                            Func::Ln => (iv::ln(x)?, each(dx, rx.recip())),
                            Func::Log10 => (iv::log10(x)?, each(dx, rx.recip().mul(Range { lo: 0.434_294_481_903_251, hi: 0.434_294_481_903_252 }))),
                            Func::Sqrt => {
                                let v = iv::sqrt(x)?;
                                let half = Range { lo: 0.5, hi: 0.5 };
                                let d = if v.lo > 0.0 { half.mul(Range::of(v).recip()) } else { up };
                                (v, each(dx, d))
                            }
                            Func::Abs => {
                                let s = if x.lo >= 0.0 {
                                    one
                                } else if x.hi <= 0.0 {
                                    one.neg()
                                } else {
                                    Range { lo: -1.0, hi: 1.0 }
                                };
                                (iv::abs(x)?, each(dx, s))
                            }
                            Func::Re | Func::Conj => (x, dx),
                            Func::Im => (Interval { lo: 0.0, hi: 0.0 }, none),
                            Func::Floor | Func::Ceil | Func::Round | Func::Sign => {
                                let v = match f {
                                    Func::Floor => iv::floor(x)?,
                                    Func::Ceil => iv::ceil(x)?,
                                    Func::Round => iv::round(x)?,
                                    _ => iv::sign(x)?,
                                };
                                // 端の値の差が 1 に届かなければ、箱の中で一定
                                if v.hi - v.lo >= 0.5 {
                                    return None;
                                }
                                (v, none)
                            }
                            _ => return None,
                        }
                    }
                    _ => return None,
                },
            };
            regs.push(v);
        }
        let (v, d) = regs[self.out];
        (v.lo.is_finite() && v.hi.is_finite()).then_some(Bound { value: Range::of(v), slope: d })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prog(src: &str) -> Program {
        Program::compile(&crate::parser::parse(src).unwrap(), &["x", "y", "z"]).unwrap()
    }

    /// 箱の中の点の値と、差から求めた傾きが、範囲に入る
    #[test]
    fn bounds_hold_inside_the_box() {
        for src in [
            "x^2+y*z-3", "abs(x-0.3)-0.001", "sin(3x)*cos(y)+z", "sqrt(x^2+y^2)-1", "max(abs(x),abs(y),z)-1", "x/(y^2+1)-z^3",
            "exp(-x^2-y^2)-0.1z", "(x^2+y^2+z^2-1)*((x-2)^2+y^2-0.01)", "atan(x*y)-tanh(z)", "min(x,2y)-z^4", "ln(x^2+1)-y",
        ] {
            let p = prog(src);
            let s = Slopes::new(&p).unwrap();
            let mut at = crate::system::values_of(&p);
            for (lo, hi) in [([-1.0, -0.7, 0.2], [0.5, 0.9, 0.8]), ([0.2, 0.2, -0.3], [0.4, 0.3, 0.1])] {
                let Some(b) = s.bound(lo, hi) else { panic!("{src}") };
                for k in 0..125 {
                    let u = [k % 5, k / 5 % 5, k / 25].map(|i| 0.05 + 0.2 * i as f64);
                    let q = [0, 1, 2].map(|a| lo[a] + u[a] * (hi[a] - lo[a]));
                    let v = at(&[q])[0];
                    assert!(b.value.lo <= v && v <= b.value.hi, "{src} {q:?} {v} {b:?}");
                    for a in 0..3 {
                        let (mut l, mut r) = (q, q);
                        l[a] -= 1e-6;
                        r[a] += 1e-6;
                        let w = at(&[l, r]);
                        let d = (w[1] - w[0]) / 2e-6;
                        assert!(b.slope[a].lo - 1e-6 <= d && d <= b.slope[a].hi + 1e-6, "{src} {q:?} {a} {d} {b:?}");
                    }
                }
            }
        }
        assert!(Slopes::new(&prog("floor(x)-y")).unwrap().bound([0.5; 3], [1.5; 3]).is_none());
        assert!(Slopes::new(&prog("floor(x)-y")).unwrap().bound([0.2; 3], [0.7; 3]).is_some());
    }
}
