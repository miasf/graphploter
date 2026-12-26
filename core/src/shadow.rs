//! 4 次元以上の不等式の「範囲で重ねる」影 $\{p\mid\exists h\in[h_0,h_1]\ (p,h)\in X\}$（文書 44 の CN9・CN10 の残り）。
//!
//! $X=\{G_1\le0,\dots,G_m\le0\}$ の影は $\min_h\max_iG_i(p,h)\le0$ の立体。重ねる文字を 1 つずつ [`crate::sweep::sharp_minimum`] で消し、
//! 残った式を、範囲も回転も無い空間の不等式として今までの道で描く（回転は、消す前に式に入れてある）。
//!
//! - 重ねる文字を使わない不等式は $h$ を動かしても同じなので、そのまま残す
//! - 重ねる文字を使う等式がある連立は、$\min$・$\max$ では消せない（等式と不等式が同じ $h$ で成り立つかを見る必要がある）ので、断る

use crate::diff::sub;
use crate::equation::{rotate_coords, Plot, Space};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{Expr, Rel};

pub(crate) type Relation = (Expr, Rel, Expr);

/// 影の不等式の並びと、それを描く空間
pub(crate) struct Shadow {
    pub rels: Vec<Relation>,
    pub space: Space,
}

/// 連立の関係が重ねる文字（回した後の、表示していない座標かスライダー）を使っていれば、消した関係。使っていなければ None
pub(crate) fn of(rels: &[Relation], params: &Params, space: &Space) -> Result<Option<Shadow>, String> {
    let ranged = space.ranged();
    if ranged.is_empty() {
        return Ok(None);
    }
    let rot = space.rotation_matrix();
    let turned = |e: &Expr| rot.as_ref().map_or_else(|| e.clone(), |m| rotate_coords(e, m, space));
    let (moving, mut out): (Vec<Relation>, Vec<Relation>) =
        rels.iter().map(|(l, rel, r)| (turned(l), *rel, turned(r))).partition(|(l, _, r)| ranged.iter().any(|(n, _, _)| l.uses_var(n) || r.uses_var(n)));
    if moving.is_empty() {
        return Ok(None);
    }
    if moving.iter().any(|r| r.1 == Rel::Eq) {
        return Err("等式のある連立方程式では、範囲で重ねられません（断面にしてください。等式 1 本だけか、不等式だけなら影を描けます）".into());
    }
    let strict = moving.iter().all(|r| matches!(r.1, Rel::Lt | Rel::Gt));
    let wrap = moving.len() > 1;
    let sides = moving.into_iter().map(|(l, rel, r)| {
        let g = if matches!(rel, Rel::Lt | Rel::Le) { sub(l, r) } else { sub(r, l) };
        // 値の無い所は外（max でまとめると、値の無い条件が捨てられるため）
        if wrap { crate::diff::nan_outside(g, true) } else { g }
    });
    let Some(mut g) = sides.reduce(|a, b| Expr::Call(Func::Max, vec![a, b])) else { return Ok(None) };
    // 消す文字のほかの、表示していない座標の値
    let mut consts = space.with_hidden(params);
    for (n, _, _) in &ranged {
        consts.remove(n);
    }
    let mut rough = Vec::new();
    for (n, lo, hi) in &ranged {
        if !(lo.is_finite() && hi.is_finite() && lo <= hi) {
            return Err(format!("{} を重ねる範囲は、小さいほうから大きいほうへ、有限の数で書いてください", crate::expand::screen_name(n)));
        }
        let m = crate::sweep::sharp_minimum(&g, n, (*lo, *hi), space.samples, &consts);
        g = m.expr;
        if !m.exact {
            rough.push(crate::expand::screen_name(n).to_string());
        }
    }
    if !rough.is_empty() {
        crate::expand::add_note(&format!("{} の範囲を {} 等分した点と、その間の放物線での近似", rough.join("・"), space.samples));
    }
    out.push((g, if strict { Rel::Lt } else { Rel::Le }, Expr::Num(0.0)));
    let mut plain = space.clone();
    plain.rotation.iter_mut().for_each(|a| *a = 0.0);
    plain.ranges.iter_mut().for_each(|r| *r = None);
    plain.param_ranges.clear();
    Ok(Some(Shadow { rels: out, space: plain }))
}

/// 影の図は、回転を式に入れてある。回す前の形・元の座標の式で描く道（画面が回転をもう一度かける）を外す
pub(crate) fn settled(plot: Plot) -> Plot {
    match plot {
        Plot::System { base, eqs, cuts, strict, faces, exact, scene, subst, .. } => {
            Plot::System { base, eqs, cuts, strict, faces, exact, gpu: None, local: None, scene, subst }
        }
        Plot::Multi(parts) => Plot::Multi(parts.into_iter().map(settled).collect()),
        p => p,
    }
}
