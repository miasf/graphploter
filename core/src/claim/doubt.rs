//! 標本からの値に付ける印と、その印のある値の比べ（担当 ap1）。
//!
//! 主張の行は両辺を数にして比べるが、その数の出どころは 3 通りある:
//!
//! - 式の計算・誤差の範囲つきの計算・誤差の見積もりのある求積: 印を付けない。差が誤差の見積もりより大きければ、それで決める
//! - 点を並べて探した最大・最小（上限・下限）: **片側**だけ確か。見つけた値は本当に取られるので、最大は「見つけた値以上」と分かる。
//!   間の細い山を落としているかもしれないので、それより小さいとは言えない
//! - 近づけた点の値から見積もった極限・初めの番号の値から見た上極限: どちら側も確かでない。$\lfloor n/10^6\rfloor$ は調べた番号で全部 0
//!
//! 印は、値を作る所が [`mark`] で付け、判定の側が [`within`] で式ごとに受け取る。[`decide`] は、印を入れても決まる比べだけに答える

use super::Rel;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use std::cell::RefCell;

/// 本当の値が、どちら側にあるか
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    /// 見つけた値以上（探した最大・上限）
    Above,
    /// 見つけた値以下（探した最小・下限）
    Below,
    /// 分からない
    Loose,
}

impl Side {
    /// 探した最大（`max` でなければ最小）
    pub(crate) fn of(max: bool) -> Side {
        if max { Side::Above } else { Side::Below }
    }

    fn flip(self) -> Side {
        match self {
            Side::Above => Side::Below,
            Side::Below => Side::Above,
            Side::Loose => Side::Loose,
        }
    }
}

/// 印 1 つ: 向きと、「真か偽か、◯◯ので決められません」の ◯◯
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Doubt {
    pub side: Side,
    pub why: &'static str,
    /// 見つけた値から、離れていても この幅まで（区間演算の上界。分からなければ ∞）
    pub width: f64,
}

/// 探した最大・最小の理由
pub(crate) const SEARCHED: &str = "最大・最小が、点を並べて探した近似の値な";
/// 極限の見積もりの理由
pub(crate) const LIMIT: &str = "極限が、近づけた点の値からの見積もりな";
/// 上極限・下極限の見積もりの理由
pub(crate) const TAIL: &str = "上極限・下極限が、調べた番号までの値からの見積もりな";
/// 途中で値の飛ぶ項の和・積の理由
pub(crate) const SERIES: &str = "和・積の項が途中で変わる式で、足した番号までの値からの見積もりな";
/// 狭い所で大きく変わる式の、領域の積分の理由
pub(crate) const REGION: &str = "領域の積分が、狭い所で大きく変わる式の近似の値な";

thread_local! {
    static MARKS: RefCell<Vec<Doubt>> = const { RefCell::new(Vec::new()) };
}

/// 今計算している値に、印を付ける
pub(crate) fn mark(side: Side, why: &'static str) {
    mark_within(side, why, f64::INFINITY);
}

/// [`mark`] の、本当の値までの離れの上界が分かるもの
pub(crate) fn mark_within(side: Side, why: &'static str, width: f64) {
    let d = Doubt { side, why, width };
    MARKS.with(|m| {
        let mut m = m.borrow_mut();
        if !m.contains(&d) {
            m.push(d);
        }
    });
}

/// `f` の間に付いた印を受け取る（外の印にも足す）
pub(crate) fn within<T>(f: impl FnOnce() -> T) -> (T, Vec<Doubt>) {
    let before = MARKS.take();
    let out = f();
    let found = MARKS.replace(before);
    found.iter().for_each(|d| mark_within(d.side, d.why, d.width));
    (out, found)
}

/// `f` の間に付いた印を受け取り、外には残さない
pub(crate) fn collect<T>(f: impl FnOnce() -> T) -> (T, Vec<Doubt>) {
    let before = MARKS.take();
    let out = f();
    (out, MARKS.replace(before))
}

/// 付いている印を取っておいて空にする（[`put_back`] で戻す）
pub(crate) fn set_aside() -> Vec<Doubt> {
    MARKS.take()
}

/// [`set_aside`] で取っておいた印に戻す
pub(crate) fn put_back(marks: Vec<Doubt>) {
    MARKS.set(marks);
}

/// 値の途中で飛ぶ・折れる関数（調べた範囲の先で値が変わりうる）
fn steps(f: Func) -> bool {
    matches!(
        f,
        Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Mod | Func::Min | Func::Max | Func::Gcd | Func::Lcm | Func::Piece | Func::IsPrime | Func::Mangoldt | Func::DivisorSigma | Func::PrimeOmega | Func::PrimeBigOmega
    )
}

/// 途中で値の飛ぶ・折れる関数を使っているか
pub(crate) fn broken(e: &Expr) -> bool {
    any(e, &|x| matches!(x, Expr::Call(f, _) if steps(*f)))
}

/// 狭い所で大きく変わりうる式か: ふつうでない大きさの数があって、関数・変数の割り算・変数の肩を使う（多項式には細い山は無い）
pub(crate) fn peaked(e: &Expr, far: f64) -> bool {
    let moves = |e: &Expr| any(e, &|x| matches!(x, Expr::Var(_)));
    !ordinary(e, far)
        && any(e, &|x| match x {
            Expr::Call(f, a) => !matches!(f, Func::Abs | Func::Sqrt) && a.iter().any(moves),
            Expr::Bin(BinOp::Div, _, b) => moves(b),
            Expr::Bin(BinOp::Pow, _, k) => moves(k) || matches!(&**k, Expr::Neg(_)) || matches!(&**k, Expr::Num(v) if *v < 0.0),
            Expr::Apply { .. } | Expr::Index { .. } => true,
            _ => false,
        })
}

/// 書いてある数の大きさが、どれも 1/`far`〜`far` か（0 は数えない）。山や段のある場所・幅が、ふつうの標本の届く所に収まる目安
pub(crate) fn ordinary(e: &Expr, far: f64) -> bool {
    let number = |e: &Expr| match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => if let Expr::Num(v) = **a { Some(-v) } else { None },
        _ => None,
    };
    // $10^6$・$10^{-6}$ と書いた数も
    let size = |e: &Expr| match e {
        Expr::Bin(BinOp::Pow, a, k) => Some(number(a)?.powf(number(k)?)),
        e => number(e),
    };
    !any(e, &|x| size(x).is_some_and(|v| v.is_finite() && v != 0.0 && !(1.0 / far..=far).contains(&v.abs())))
}

/// 中身が細かく動く・狭い所で変わる積分や和が入っているか。計算の丸めで出た小さい数（$10^{-17}$ など）は数えない
pub(crate) fn fine(e: &Expr) -> bool {
    let size = |v: f64| v.is_finite() && (v.abs() > 1e2 || (1e-9..1e-2).contains(&v.abs()));
    let sized = |x: &Expr| match x {
        Expr::Num(v) => size(*v),
        Expr::Bin(BinOp::Pow, a, k) => matches!((&**a, &**k), (Expr::Num(a), Expr::Num(k)) if size(a.powf(*k))),
        _ => false,
    };
    let inner = |e: &Expr| any(e, &|x| matches!(x, Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::Mod | Func::Gcd | Func::Lcm, _))) || any(e, &sized) && peaked(e, 1e2);
    any(e, &|x| match x {
        Expr::Binder { body, .. } => inner(body),
        Expr::Op { op, args } => op == "intset" && args.iter().any(inner),
        _ => false,
    })
}

fn any(e: &Expr, hit: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || hit(x));
        None
    });
    found.get()
}

/// 探した最大・最小の値の入った式の、本当の値の向き: 最大そのもの・その符号を変えたもの・ほかの値を足したもの・数を掛けたもの
fn side_of(e: &Expr) -> Option<Side> {
    let plain = |e: &Expr| !any(e, &|x| matches!(x, Expr::Binder { .. } | Expr::Op { .. } | Expr::Var(_) | Expr::Apply { .. } | Expr::Index { .. }));
    match e {
        Expr::Binder { op, .. } | Expr::Op { op, .. } => match op.as_str() {
            "max" | "sup" | "maxof" | "supof" => Some(Side::Above),
            "min" | "inf" | "minof" | "infof" => Some(Side::Below),
            _ => None,
        },
        Expr::Neg(a) => side_of(a).map(Side::flip),
        Expr::Bin(BinOp::Add, a, b) if plain(b) => side_of(a),
        Expr::Bin(BinOp::Add, a, b) if plain(a) => side_of(b),
        Expr::Bin(BinOp::Sub, a, b) if plain(b) => side_of(a),
        Expr::Bin(BinOp::Sub, a, b) if plain(a) => side_of(b).map(Side::flip),
        Expr::Bin(BinOp::Mul, k, a) | Expr::Bin(BinOp::Mul | BinOp::Div, a, k) if matches!(**k, Expr::Num(v) if v > 0.0) => side_of(a),
        _ => None,
    }
}

/// 片側の値の、印を入れた向き（印が無ければ None）
fn whole(doubts: &[Doubt], written: Option<&Expr>) -> Option<Side> {
    let first = doubts.first()?;
    let way = written.and_then(side_of);
    Some(if first.side != Side::Loose && doubts.iter().all(|d| d.side == first.side) && way == Some(first.side) { first.side } else { Side::Loose })
}

/// 印のある値の比べ: 左 `a`・右 `b` の本当の値がどこにあっても同じ答えなら、その答え。決まらなければ理由
pub(crate) fn decide(rel: Rel, [a, b]: [f64; 2], doubts: [&[Doubt]; 2], written: [Option<&Expr>; 2]) -> Result<bool, &'static str> {
    let why = doubts.iter().flat_map(|d| d.iter()).map(|d| d.why).next().unwrap_or(LIMIT);
    let span = |v: f64, k: usize| {
        // 印が 1 つで、式の全体がその最大・最小なら、離れの上界も使える
        let width = match (doubts[k], written[k]) {
            ([d], Some(Expr::Binder { .. })) => d.width,
            _ => f64::INFINITY,
        };
        match whole(doubts[k], written[k]) {
            None => (v, v),
            Some(Side::Above) => (v, v + width),
            Some(Side::Below) => (v - width, v),
            Some(Side::Loose) => (f64::NEG_INFINITY, f64::INFINITY),
        }
    };
    let ((a0, a1), (b0, b1)) = (span(a, 0), span(b, 1));
    let close = 1e-9 * (1.0 + a.abs().max(b.abs()));
    // 左 − 右 が必ず正・必ず負か（向きの決まる片側だけを使うので、∞ − ∞ は出ない）
    let above = a0.is_finite() && b1.is_finite() && a0 - b1 > close;
    let below = a1.is_finite() && b0.is_finite() && a1 - b0 < -close;
    match rel {
        Rel::Eq if above || below => Ok(false),
        Rel::Ne if above || below => Ok(true),
        Rel::Gt | Rel::Ge if above || below => Ok(above),
        Rel::Lt | Rel::Le if above || below => Ok(below),
        _ => Err(why),
    }
}
