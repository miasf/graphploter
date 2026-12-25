//! 直交する部分空間 $A\perp B$（文書 42 の ST10）: 定義は $\forall a\in A\ \forall b\in B\ a\cdot b=0$。
//! 内積は 1 本ずつに線型なので、張る向きの組の全部で 0 かを、分数のまま調べる。1 組でも 0 でなければ、その組が反例。
//!
//! 両側が部分空間として読める行だけ（ベクトル $u\perp v$・測度 $\nu\perp\mu$・束の補元は、今までの道）

use fieldnum::multilinear::Rat;

use super::read::{big, cuts};
use super::say::{cleared, element_text, flat, number, Picture, Shown};
use super::{plain, unify, World};

impl World<'_> {
    pub(super) fn upright(&self, line: &str, t: &str) -> Result<Option<Shown>, String> {
        let sides = cuts(t, &['⟂']);
        let [(_, a), (_, b)] = sides.as_slice() else { return Ok(None) };
        if a.ends_with(['^', '(']) || !super::read::cuts(t, &['=', '≠', '∈', '⊆', '<', '>', '≤', '≥', '⇔', '⇒', '∧', '∨']).len().eq(&1) {
            return Ok(None);
        }
        // 読めない集合・ほかの種類の名前は、この行の話ではない
        let (Ok(Some(x)), Ok(Some(y))) = (self.space(a), self.space(b)) else { return Ok(None) };
        for (s, t) in [(&x, a), (&y, b)] {
            if !s.plain() {
                return Err(format!("{} は原点を通らないので、部分空間ではありません。向きどうしの直交なら、原点を通る平行な部分空間で書いてください", plain(t)));
            }
        }
        let (x, y) = unify(&x, &y)?;
        let dot = |u: &[Rat], v: &[Rat]| u.iter().zip(v).try_fold(Rat::ZERO, |s, (p, q)| s.add(p.mul(*q)?));
        let mut found = None;
        for u in &x.span.basis {
            for v in &y.span.basis {
                let (u, v) = (cleared(u, x.field), cleared(v, y.field));
                let d = big(dot(&u, &v))?;
                if !d.is_zero() && found.is_none() {
                    found = Some(format!("a = {}、b = {} で a·b = {}", element_text(&x.kind, &u), element_text(&y.kind, &v), number(&d)));
                }
            }
        }
        let mut out = Shown { uses: self.uses(line), ..Default::default() };
        out.kind = match &found {
            None => format!("成り立つ（真）: {} の元と {} の元の内積は、いつも 0", plain(a), plain(b)),
            Some(t) => format!("成り立たない（偽）。反例: {t}"),
        };
        if found.is_none() {
            let (p, q, n) = (x.dim(), y.dim(), x.kind.dim());
            out.notes.push(if p + q == n { format!("次元の和 {p} + {q} が全体の {n} なので、{} は {} の直交補空間", plain(b), plain(a)) } else { format!("次元の和 {p} + {q} は全体の {n} より小さいので、{} は {} の直交補空間の一部", plain(b), plain(a)) });
        }
        if let (Some(p), Some(q)) = (flat(&x, &plain(a), false), flat(&y, &plain(b), true)) {
            out.picture = Some(Picture::Flats(vec![p, q]));
        }
        Ok(Some(out))
    }
}
