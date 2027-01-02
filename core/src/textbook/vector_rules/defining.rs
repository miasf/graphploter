//! 主張でなく、文字の決め方と読む等式の行。
//!
//! | 行 | 読み方 |
//! |---|---|
//! | $\cos\beta=\frac br$ の下の $\sin\beta=\frac ar$（$r=\sqrt{a^2+b^2}$） | 2 乗の和がいつも 1 なら、2 行で角 $\beta$ を決める条件。$\cos\beta$ の行だけからは $\sin\beta$ の符号が決まらないが、それを反例と言わない |
//! | $x=r\cos\theta,\ y=r\sin\theta$ の下の $r=\sqrt{x^2+y^2}$ | 根号の値は 0 以上なので、$r\ge0$ のときの文 |

use super::{decided, Case, Pair, Row, Verdict};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// $\cos A=P$・$\sin A=P$ の、関数・角の文字・右辺
fn ratio((l, r): &Pair) -> Option<(Func, &str, &Expr)> {
    [(l, r), (r, l)].into_iter().find_map(|(x, y)| match x {
        Expr::Call(f @ (Func::Sin | Func::Cos), v) => match v.as_slice() {
            [Expr::Var(n)] if !y.uses_var(n) => Some((*f, n.as_str(), y)),
            _ => None,
        },
        _ => None,
    })
}

/// 上の行の $\cos\beta=P$ と合わせて角を決める行 $\sin\beta=Q$ なら、その角の名前
pub(super) fn angle(case: &Case, letters: &[String]) -> Option<String> {
    let [own] = case.goal.equal.as_slice() else { return None };
    let (f, name, q) = ratio(own)?;
    // 角がほかの条件にも出るなら、もう決まっているかもしれない
    let mut of = case.given.iter().flat_map(|r| &r.equal).filter(|(l, r)| l.uses_var(name) || r.uses_var(name));
    let (Some(one), None) = (of.next(), of.next()) else { return None };
    let (g, n, p) = ratio(one)?;
    // 数だけの組 cos θ=3/5, sin θ=4/5 は、今までの答えのまま
    let free = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        !v.is_empty()
    };
    let turning = |e: &Expr| super::any(e, &|x| matches!(x, Expr::Call(Func::Sin | Func::Cos | Func::Tan, _)));
    if g == f || n != name || !free(p) && !free(q) || turning(p) || turning(q) {
        return None;
    }
    let square = |e: &Expr| Box::new(Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(Expr::Num(2.0))));
    let goal = Row { equal: vec![(Expr::Bin(BinOp::Add, square(p), square(q)), Expr::Num(1.0))], ..Row::default() };
    let given = case.given.iter().map(|r| Row { equal: r.equal.iter().filter(|e| *e != one).cloned().collect(), ..r.clone() }).collect();
    matches!(decided(&Case { given, goal }, letters), Some(Verdict::Always)).then(|| name.to_string())
}

/// 反例のある $r=\sqrt E$ が、$r$ が正なら成り立つとき、その文字
pub(super) fn root(case: &Case, letters: &[String]) -> Option<String> {
    let [(l, r)] = case.goal.equal.as_slice() else { return None };
    let name = [(l, r), (r, l)].into_iter().find_map(|(x, y)| match (x, y) {
        (Expr::Var(n), Expr::Call(Func::Sqrt, _)) if !y.uses_var(n) => Some(n.clone()),
        _ => None,
    })?;
    let mut given = case.given.clone();
    given.push(Row { positive: vec![name.clone()], ..Row::default() });
    matches!(decided(&Case { given, goal: case.goal.clone() }, letters), Some(Verdict::Always)).then_some(name)
}
