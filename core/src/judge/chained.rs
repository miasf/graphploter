//! 端が文字の、同じ中身の積分どうしの等式 $\forall a,b,c\ \int_a^bf+\int_b^cf=\int_a^cf$・$\int_a^bf=-\int_b^af$。
//!
//! 中身 $f$ がどの端の間でも連続なら、$\int_a^bf=F(b)-F(a)$。$F$ の値を、中身と端ごとの文字にして、式の計算で比べる。
//! 等しいと示せたときだけ答える（示せなくても、偽とは言えない）

use super::monotone;
use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::views::leibniz;

pub(super) const WHY: &str = "同じ中身の積分を、不定積分の端での値の差に直して比べました";
const MARK: &str = "τ′";

pub(super) fn proved(f: &Formula, params: &Params) -> bool {
    let (mut letters, mut at): (Vec<(String, Option<&SetE>)>, _) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        letters.push((var.clone(), range.as_deref()));
        at = body;
    }
    let Formula::Chain(c) = at else { return false };
    let ([l, r], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return false };
    let (l, r) = (leibniz::inlined(l, 0), leibniz::inlined(r, 0));
    let moving = |e: &Expr| letters.iter().any(|v| e.uses_var(&v.0));
    // 端の値: 中身の番号と、端の式
    let (inside, ends) = (std::cell::RefCell::new(Vec::<Expr>::new()), std::cell::RefCell::new(Vec::<(usize, Expr)>::new()));
    let failed = std::cell::Cell::new(false);
    let hit = std::cell::Cell::new(false);
    let put = |e: &Expr| {
        e.rewrite(&|x| {
            let Expr::Binder { op, var, args, body } = x else { return None };
            let ([lo, hi], "int") = (&args[..], op.as_str()) else {
                failed.set(true);
                return None;
            };
            let body = body.substitute(&|n| (n == var).then(|| Expr::Var(MARK.into())));
            if leibniz::integral(&body) || [lo, hi].iter().any(|e| e.infinity_sign().is_some()) {
                failed.set(true);
                return None;
            }
            hit.set(hit.get() || moving(lo) || moving(hi));
            let mut inside = inside.borrow_mut();
            let k = inside.iter().position(|b| *b == body).unwrap_or_else(|| {
                inside.push(body.clone());
                inside.len() - 1
            });
            let name = |e: &Expr| {
                let mut ends = ends.borrow_mut();
                let j = ends.iter().position(|x| x.0 == k && x.1 == *e).unwrap_or_else(|| {
                    ends.push((k, e.clone()));
                    ends.len() - 1
                });
                Box::new(Expr::Var(format!("Φ′{j}")))
            };
            Some(Expr::Bin(BinOp::Sub, name(hi), name(lo)))
        })
    };
    let (l, r) = (put(&l), put(&r));
    if failed.get() || !hit.get() {
        return false;
    }
    let (inside, ends) = (inside.into_inner(), ends.into_inner());
    // 端は、いつも値のある実数
    let real = |e: &Expr| if moving(e) { letters.iter().all(|v| monotone::smooth(e, &v.0, None, params)) } else { super::moving_ends::value(e, &[], params).is_some() };
    if !ends.iter().all(|e| real(&e.1)) {
        return false;
    }
    // 中身は、端がどれも同じ区間を動く文字なら、その区間で連続ならよい
    let whole = |k: usize, body: &Expr| {
        if monotone::smooth(body, MARK, None, params) {
            return true;
        }
        let mut own = ends.iter().filter(|e| e.0 == k).map(|e| match &e.1 {
            Expr::Var(n) => letters.iter().find(|v| v.0 == *n).and_then(|v| v.1),
            _ => None,
        });
        let Some(Some(range @ SetE::Interval { lo, hi, .. })) = own.next() else { return false };
        !moving(lo) && !moving(hi) && own.all(|r| r == Some(range)) && monotone::smooth(body, MARK, Some(range), params)
    };
    if !inside.iter().enumerate().all(|(k, b)| whole(k, b)) {
        return false;
    }
    let mut free: Vec<String> = letters.iter().map(|v| v.0.clone()).collect();
    free.extend((0..ends.len()).map(|j| format!("Φ′{j}")));
    crate::discrete::letters::proved(&l, &r, &free, &[], params)
}
