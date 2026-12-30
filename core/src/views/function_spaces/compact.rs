//! $L^2([a,b])$ の作用素についての言葉の行: $T\text{ はコンパクト}$・$T\text{ は有界}$。
//!
//! 右辺の部品（`bounds.rs` の `Piece`）の形で決める:
//!
//! - 有限の区間で、核が連続な積分の作用素は、核の 2 乗の積分が有限（ヒルベルト–シュミット）なのでコンパクト
//! - 0 でない連続な $m(x)$ を掛ける部分があれば、$m\ne0$ の小さい区間の上で逆が有界なので、コンパクトでない（積分の部分を足しても同じ）
//! - 導関数があれば、有界でない

use super::bounds::{split, Piece};
use super::rows::Out;
use super::sheet::World;
use super::Said;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// どこでも連続な式か
fn tame(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Var(_) | Expr::Const(_) => true,
        Expr::Neg(a) => tame(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => tame(a) && tame(b),
        Expr::Bin(BinOp::Div, a, b) => tame(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        Expr::Bin(BinOp::Pow, a, k) => (tame(a) && matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0)) || matches!(**a, Expr::Const(_)) && tame(k),
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Abs, a) => a.iter().all(tame),
        _ => false,
    }
}

impl World<'_> {
    pub(super) fn worded(&self, line: &str) -> Result<Option<Out>, String> {
        let Some((head, compact, not)) = crate::views::operators::words(line) else { return Ok(None) };
        let name = crate::views::unwritten(head);
        let Some(map) = self.maps.get(&name) else { return Ok(None) };
        let (own, d) = self.space_of(&name)?;
        self.used.borrow_mut().insert(name.clone());
        let mut parts = Vec::new();
        let body = own.parse(&map.body, &[&map.f])?;
        let finite = !d.lo.contains('∞') && !d.hi.contains('∞');
        let answer = |v: Option<bool>, why: String| {
            let kind = match v {
                Some(v) if v != not => "成り立つ（真）".to_string(),
                Some(_) => "成り立たない（偽）".to_string(),
                None => return Ok(Some(Out::Said(Said { kind: format!("真偽は決められません（{why}）"), ..Said::default() }))),
            };
            Ok(Some(Out::Said(Said { kind, notes: vec![why, format!("{} は L²({}) の上の作用素です", crate::expand::screen_name(&name), d.shown())], ..Said::default() })))
        };
        if split(&body, &map.f, &map.var, &Expr::Num(1.0), &mut parts).is_err() {
            return answer(None, "右辺が f について 1 次の、かけ算と積分の和のときだけ決められます".into());
        }
        if parts.iter().any(|p| matches!(p, Piece::Point { k, .. } if *k > 0)) {
            return answer(Some(false), "細かく振動する f で、導関数がいくらでも大きくなるので、有界ではありません".into());
        }
        let points: Vec<(&Expr, &Expr)> = parts.iter().filter_map(|p| if let Piece::Point { m, u, .. } = p { Some((m, u)) } else { None }).collect();
        let kernels = parts.iter().all(|p| match p {
            Piece::Kernel { k, lo, hi } => tame(k) && tame(lo) && tame(hi),
            Piece::Point { .. } => true,
        });
        if !finite || !kernels || !points.iter().all(|(m, u)| tame(m) && matches!(u, Expr::Var(v) if *v == map.var)) {
            return answer(None, "有限の区間の上の、連続な核の積分と、連続な関数を掛ける作用素だけを決められます".into());
        }
        if !compact {
            return answer(Some(true), "有限の区間の上で、掛ける関数も核も有界なので、‖Tf‖ ≤ c‖f‖ となる c があります".into());
        }
        if points.is_empty() {
            return answer(Some(true), "核の 2 乗の積分が有限（ヒルベルト–シュミットの作用素）で、有限階数の作用素でいくらでも近づけられます".into());
        }
        // 掛ける関数の合計が、どこかで 0 でないか
        let (Ok(a), Ok(b)) = (crate::equation::eval_constant_with(&d.lo, self.params), crate::equation::eval_constant_with(&d.hi, self.params)) else {
            return answer(None, "範囲の端の数が決まりません".into());
        };
        let at = |x: f64| -> Option<f64> {
            points.iter().map(|(m, _)| crate::views::measure::number(&m.substitute(&|v| (v == map.var).then_some(Expr::Num(x))), self.params)).sum()
        };
        let values: Option<Vec<f64>> = (1..8).map(|k| at(a.0 + (b.0 - a.0) * f64::from(k) / 8.0)).collect();
        match values {
            Some(v) if v.iter().any(|v| v.abs() > 1e-6) => answer(Some(false), "0 でない関数を掛ける部分があります。その関数が 0 でない小さい区間だけで振動する sin(nx) は 0 に弱収束しますが、写した関数の長さが 0 に近づきません".into()),
            _ => answer(None, "掛ける関数が 0 と同じかが分かりません".into()),
        }
    }
}
