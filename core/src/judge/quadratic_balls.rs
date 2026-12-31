//! 楕円体の上の 2 次形式の範囲: $x^2+y^2+z^2\le1\Rightarrow-\frac12\le xy+yz+zx\le1$・$\exists x,y,z\ (x^2+y^2+z^2=1\land xy+yz+zx=1)$。
//!
//! $q$ が正定値の 2 次形式で $c>0$ のとき、$q\le c$ の上で $g\le h$（$h\ge0$）になるのは、$\frac hcq-g$ が半正定値のときで、そのときだけ
//! （$g$ も 2 次形式。大きさをそろえると、$q=c$ の上の話になる）。$q=c$ の上なら $h$ の符号によらない。2 次元以上では $q=c$ の点の集まりが
//! つながっているので、最小と最大の間の値はどれも取る。符号は、対称行列の掃き出し（分数の計算）で決まる

use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "2 次形式の差が半正定値かを、対称行列の掃き出しで確かめた";

/// 2 次形式の対称行列と、定数項。1 次の項・3 次以上があれば None
fn split(p: &MPoly) -> Option<(Vec<Vec<Rat>>, Rat)> {
    let n = p.n;
    let mut m = vec![vec![Rat::ZERO; n]; n];
    let mut constant = Rat::ZERO;
    for (e, c) in &p.t {
        let at: Vec<usize> = e.iter().enumerate().flat_map(|(i, k)| std::iter::repeat_n(i, *k as usize)).collect();
        match at.as_slice() {
            [] => constant = c.clone(),
            [i, j] if i == j => m[*i][*i] = c.clone(),
            [i, j] => {
                m[*i][*j] = c.clone() / Rat::from(2);
                m[*j][*i] = m[*i][*j].clone();
            }
            _ => return None,
        }
    }
    Some((m, constant))
}

/// 正定値なら Some(true)、半正定値（0 になる向きがある）なら Some(false)、どちらでもなければ None
fn positive(mut m: Vec<Vec<Rat>>) -> Option<bool> {
    let n = m.len();
    let mut strict = true;
    for k in 0..n {
        if m[k][k] < Rat::ZERO {
            return None;
        }
        if m[k][k] == Rat::ZERO {
            if (k..n).any(|j| m[k][j] != Rat::ZERO) {
                return None;
            }
            strict = false;
            continue;
        }
        for i in k + 1..n {
            let f = m[i][k].clone() / m[k][k].clone();
            for j in k..n {
                let v = f.clone() * m[k][j].clone();
                m[i][j] = m[i][j].clone() - v;
            }
        }
    }
    Some(strict)
}

/// 条件 $q\le c$・$q=c$・$q<c$
struct Ball {
    q: Vec<Vec<Rat>>,
    c: Rat,
    rel: Rel,
}

fn difference(a: &Expr, b: &Expr, names: &[String]) -> Option<(Vec<Vec<Rat>>, Rat)> {
    split(&super::polynomial_of(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())), names)?)
}

/// 不等式の連なりの、隣どうし（小さい側・大きい側・関係）
fn links(f: &Formula) -> Option<Vec<(Expr, Expr, Rel)>> {
    match f {
        Formula::Chain(c) => Some(c.exprs.windows(2).zip(&c.rels).map(|(w, r)| match r {
            Rel::Ge => (w[1].clone(), w[0].clone(), Rel::Le),
            Rel::Gt => (w[1].clone(), w[0].clone(), Rel::Lt),
            r => (w[0].clone(), w[1].clone(), *r),
        }).collect()),
        Formula::And(v) => v.iter().map(links).collect::<Option<Vec<_>>>().map(|v| v.concat()),
        _ => None,
    }
}

impl Ball {
    fn read(link: &(Expr, Expr, Rel), names: &[String]) -> Option<Ball> {
        let (mut q, mut c) = difference(&link.0, &link.1, names)?;
        c = -c;
        if link.2 == Rel::Eq && c < Rat::ZERO {
            c = -c;
            q.iter_mut().flatten().for_each(|v| *v = -v.clone());
        }
        (c > Rat::ZERO && positive(q.clone()) == Some(true)).then(|| Ball { q, c, rel: link.2 })
    }

    /// 条件の点のどれでも $g\le h$（`strict` なら $<$）か
    fn below(&self, g: &[Vec<Rat>], h: &Rat, strict: bool) -> bool {
        if self.rel != Rel::Eq && *h < Rat::ZERO {
            return false;
        }
        // 中心では g = 0
        if self.rel != Rel::Eq && strict && *h == Rat::ZERO {
            return false;
        }
        let k = h.clone() / self.c.clone();
        let m = self.q.iter().zip(g).map(|(a, b)| a.iter().zip(b).map(|(x, y)| k.clone() * x.clone() - y.clone()).collect()).collect();
        match positive(m) {
            // 縁の無い条件なら、ちょうど h になる点は入らない
            Some(definite) => !strict || definite || self.rel == Rel::Lt,
            None => false,
        }
    }
}

fn whole(range: Option<&SetE>) -> bool {
    match range {
        None | Some(SetE::Numbers('ℝ')) => true,
        Some(SetE::Interval { lo, hi, .. }) => lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1),
        _ => false,
    }
}

fn turned(g: &[Vec<Rat>]) -> Vec<Vec<Rat>> {
    g.iter().map(|r| r.iter().map(|v| -v.clone()).collect()).collect()
}

/// 文の真偽。形が違えば None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let mut names: Vec<String> = Vec::new();
    let mut now = f;
    let Formula::Quant { exists: some, .. } = f else { return None };
    while let Formula::Quant { exists, var, range, body } = now {
        if exists != some || !whole(range.as_deref()) || names.contains(var) || params.contains_key(var) {
            return None;
        }
        names.push(var.clone());
        now = body;
    }
    if !(2..=6).contains(&names.len()) {
        return None;
    }
    if *some {
        let Formula::And(v) = now else { return None };
        let list = links(&Formula::And(v.clone()))?;
        let [a, b] = list.as_slice() else { return None };
        return [(a, b), (b, a)].into_iter().find_map(|(ball, level)| {
            let ball = Ball::read(ball, &names)?;
            (level.2 == Rel::Eq).then_some(())?;
            let (g, h) = difference(&level.0, &level.1, &names)?;
            let h = -h;
            // 最小 ≤ h ≤ 最大: どの点でも g < h でも、どの点でも g > h でもない
            Some(!ball.below(&g, &h, true) && !ball.below(&turned(&g), &-h, true))
        });
    }
    let Formula::Implies(a, b) = now else { return None };
    let given = links(a)?;
    let [given] = given.as_slice() else { return None };
    let ball = Ball::read(given, &names)?;
    let mut all = true;
    for (small, large, rel) in links(b)? {
        if rel == Rel::Eq {
            return None;
        }
        let (g, h) = difference(&small, &large, &names)?;
        all &= ball.below(&g, &-h, rel == Rel::Lt);
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(src: &str) -> Option<bool> {
        decide(&crate::parser::parse_formula(src, &[]).unwrap(), &Params::new())
    }

    #[test]
    fn forms_on_balls_and_spheres() {
        let all = "@forall(x) @forall(y) @forall(z) ";
        let some = "@exists(x) @exists(y) @exists(z) ";
        for (src, want) in [
            (format!("{all}(x^2+y^2+z^2<=1⇒x*y+y*z+z*x<=1)"), Some(true)),
            (format!("{all}(x^2+y^2+z^2<=1⇒x*y+y*z+z*x<1)"), Some(false)),
            (format!("{all}(x^2+y^2+z^2<1⇒x*y+y*z+z*x<1)"), Some(true)),
            (format!("{all}(x^2+y^2+z^2<=1⇒-1/2<=x*y+y*z+z*x<=1)"), Some(true)),
            (format!("{all}(x^2+y^2+z^2<=1⇒x*y+y*z+z*x>=-1/3)"), Some(false)),
            // 球面の上なら、0 を通らない範囲も
            (format!("{all}(x^2+y^2+z^2=1⇒x^2+2*y^2+3*z^2>=1)"), Some(true)),
            (format!("{all}(x^2+y^2+z^2<=1⇒x^2+2*y^2+3*z^2>=1)"), Some(false)),
            (format!("{some}(x^2+y^2+z^2<=1∧x*y+y*z+z*x=-1/2)"), Some(true)),
            (format!("{some}(x^2+y^2+z^2<1∧x*y+y*z+z*x=-1/2)"), Some(false)),
            (format!("{some}(x^2+y^2+z^2<=1∧x*y+y*z+z*x=-1)"), Some(false)),
            (format!("{some}(x^2+y^2+z^2=1∧x^2+2*y^2+3*z^2=1/2)"), Some(false)),
            // 1 次の項のある条件は、読まない
            (format!("{all}(x^2+y^2+z^2+x<=1⇒x*y<=1)"), None),
        ] {
            assert_eq!(says(&src), want, "{src}");
        }
    }
}
