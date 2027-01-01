//! 番号の文字の入った点での留数 $\operatorname{Res}_{z=n\pi}\cot z=1$・$\operatorname{Res}_{z=n\pi}\frac1{\sin z}=(-1)^n$。
//!
//! 因子ごとに、$z=p+w$ の $w$ のべき級数を、微分して $w=0$ を入れて求める。$p$ に整数の文字 $n$ があっても、
//! $e^{i\pi n}=(-1)^n$・$e^{2\pi in}=1$ でそろえれば、分母が何次で 0 になるかが文字のまま決まる

use super::*;

/// 分母が 0 になる次数の目安
const ORDER: usize = 8;

/// 三角関数の商を、$\sin,\cos$ の分数に
pub(super) fn quotients(x: &Expr) -> Expr {
    x.rewrite(&|x| {
        let Expr::Call(f, v) = x else { return None };
        let u = quotients(&v[0]);
        let c = |f: Func| Expr::Call(f, vec![u.clone()]);
        let over = |a: Expr, b: Expr| Some(Expr::Bin(BinOp::Div, Box::new(a), Box::new(b)));
        match f {
            Func::Tan => over(c(Func::Sin), c(Func::Cos)),
            Func::Cot => over(c(Func::Cos), c(Func::Sin)),
            Func::Sec => over(Expr::Num(1.0), c(Func::Cos)),
            Func::Csc => over(Expr::Num(1.0), c(Func::Sin)),
            Func::Tanh => over(c(Func::Sinh), c(Func::Cosh)),
            _ => None,
        }
    })
}

impl Page<'_> {
    /// 番号の文字の入った累乗 $z^ne^{1/z}$・$\frac{e^{az}}{z^{n+1}}$ の留数（真性特異点は級数の係数）
    pub(super) fn residue_by_powers(&self, f: &Term, z: &str, p: &Term) -> Option<Term> {
        let mut sum = Vec::new();
        for t in summands(f) {
            let s = self.split(&t, z, None)?;
            let k = s.powers.iter().position(|q| zero(&sub(q.0.clone(), p.clone())))?;
            for (j, (q, _)) in s.powers.iter().enumerate() {
                if j != k {
                    self.need(&expand(&sub(p.clone(), q.clone())))?;
                }
            }
            sum.push(self.residue_at(&s, k, z)?);
        }
        Some(expand(&add(sum)))
    }

    /// $z=p$ の近くで正則な式か。番号の文字の累乗 $z^n$ は、底が 0 でなければ
    fn regular(&self, t: &Term, z: &str, p: &Term) -> bool {
        entire(t, z) || match t {
            Term::Add(v) | Term::Mul(v) => v.iter().all(|t| self.regular(t, z, p)),
            Term::Pow(b, k) => self.whole(k) && self.regular(b, z, p) && number(&subst(b, z, p)).is_some_and(|v| v.norm() > 1e-9),
            _ => false,
        }
    }

    /// 整数の文字の 1 次式 $\sum c_jn_j+q$ の、番号ごとの係数と数
    fn steps(&self, t: &Term) -> Option<(Vec<(String, i64)>, num::Rat)> {
        let mut out = (Vec::new(), num::Rat::ZERO);
        for s in summands(&expand(t)) {
            if let Some(r) = s.as_rat() {
                out.1 += r.clone();
                continue;
            }
            let (mut c, mut name) = (1i64, None);
            for f in factors(&s) {
                match &f {
                    Term::Sym(n) if name.is_none() && self.letter(n).is_some_and(|l| matches!(l.kind, Kind::Whole(_))) => name = Some(n.clone()),
                    f => c = c.checked_mul(integer(f)?)?,
                }
            }
            out.0.push((name?, c));
        }
        Some(out)
    }

    /// $e^{i\pi(\cdots)}$ と $(-1)^{(\cdots)}$ を、$(-1)^n$ と数の積に
    fn parity(&self, t: &Term) -> Term {
        let go = |v: &[Term]| v.iter().map(|t| self.parity(t)).collect::<Vec<_>>();
        match t {
            Term::Add(v) => add(go(v)),
            Term::Mul(v) => mul(go(v)),
            // e^{λn+iπn} は、iπ の整数倍の項だけを分ける
            Term::Pow(b, k) if **b == Term::Atom(Atom::E) && summands(&expand(k)).len() > 1 => {
                let turn = |s: &Term| expand(&mul(vec![s.clone(), neg(i()), inv(Term::Atom(Atom::Pi))]));
                let (round, rest): (Vec<Term>, Vec<Term>) = summands(&expand(k)).into_iter().partition(|s| self.steps(&turn(s)).is_some());
                mul(round.iter().map(|s| self.parity(&e(s.clone()))).chain([e(add(rest))]).collect())
            }
            Term::Pow(b, k) => {
                let half = if **b == Term::Atom(Atom::E) { Some(expand(&mul(vec![(**k).clone(), neg(i()), inv(Term::Atom(Atom::Pi))]))) } else { (integer(b) == Some(-1)).then(|| expand(k)) };
                let Some((all, rest)) = half.filter(|h| !h.is_number() || integer(h).is_none()).and_then(|h| self.steps(&h)) else {
                    let b = self.parity(b);
                    // ((−1)ⁿ r)⁻¹ = (−1)ⁿ r⁻¹
                    return match (&b, integer(k)) {
                        (Term::Mul(v), Some(_)) => mul(v.iter().map(|f| self.parity(&pow(f.clone(), (**k).clone()))).collect()),
                        (Term::Pow(c, n), Some(j)) if integer(c) == Some(-1) => self.parity(&pow((**c).clone(), mul(vec![(**n).clone(), Term::int(j)]))),
                        _ => pow(b, (**k).clone()),
                    };
                };
                let signs = all.iter().filter(|(_, c)| c % 2 != 0).map(|(n, _)| pow(Term::int(-1), sym(n)));
                // e^{iπq}: q が 1/2 の倍数なら i の累乗
                let twice = rest.clone() * num::Rat::from(2);
                let left = match num::as_int(&twice).and_then(|q| i64::try_from(q).ok()) {
                    Some(q) => match q.rem_euclid(4) {
                        0 => Term::one(),
                        1 => i(),
                        2 => Term::int(-1),
                        _ => neg(i()),
                    },
                    None => e(mul(vec![i(), Term::Atom(Atom::Pi), Term::Num(rest)])),
                };
                mul(signs.chain([left]).collect())
            }
            Term::Fn(f, v) => call(*f, go(v)),
            t => t.clone(),
        }
    }

    /// $0$ でない数と $(-1)^n$ の積か
    fn plain_unit(t: &Term) -> bool {
        factors(t).iter().all(|f| f.is_number() && number(f).is_some_and(|v| v.norm() > 1e-12) || matches!(f, Term::Pow(b, _) if integer(b) == Some(-1)))
    }

    /// $z=p$ のまわりの、どこでも正則な式の係数 $c_0,\dots,c_{m-1}$
    fn taylor(&self, f: &Term, z: &str, p: &Term, m: usize) -> Option<Vec<Term>> {
        let (mut f, mut size, mut out) = (f.clone(), 1i64, Vec::new());
        for j in 0..m {
            if j > 0 {
                f = expand(&diff(&f, z).ok()?);
                size = size.checked_mul(j as i64)?;
            }
            out.push(expand(&self.parity(&mul(vec![Term::rat(1, size as u64), subst(&f, z, p)]))));
        }
        Some(out)
    }

    /// 留数。`f` は指数関数に直した式
    pub(super) fn residue_by_series(&self, f: &Term, z: &str, p: &Term) -> Option<Term> {
        let times = |a: &[Term], b: &[Term], m: usize| -> Vec<Term> { (0..m).map(|k| expand(&add((0..=k).filter_map(|j| Some(mul(vec![a.get(j)?.clone(), b.get(k - j)?.clone()]))).collect()))).collect() };
        // 分母が和の分数は、1 つずつ
        let mut sum = Vec::new();
        for t in summands(f) {
            let (mut constant, mut above, mut below, mut depth) = (Vec::new(), Vec::new(), Vec::new(), 0usize);
            for f in factors(&t) {
                if !contains(&f, z) {
                    constant.push(f);
                } else if self.regular(&f, z, p) {
                    above.push(f);
                } else {
                    let Term::Pow(b, k) = &f else { return None };
                    let k = integer(k).filter(|k| *k < 0 && self.regular(b, z, p))?;
                    // 0 になる次数
                    let c = self.taylor(b, z, p, ORDER)?;
                    let low = c.iter().position(|a| !zero(a))?;
                    if !Self::plain_unit(&c[low]) {
                        self.need(&c[low])?;
                    }
                    depth += low * k.unsigned_abs() as usize;
                    below.push(((**b).clone(), low, k.unsigned_abs()));
                }
            }
            if depth == 0 {
                continue;
            }
            if depth > 2 * ORDER {
                return None;
            }
            let mut all = vec![Term::one()];
            for f in &above {
                all = times(&all, &self.taylor(f, z, p, depth)?, depth);
            }
            for (b, low, k) in &below {
                let c = self.taylor(b, z, p, low + depth)?;
                let c = &c[*low..];
                // 逆数の級数 d: d₀ = 1/c₀、d_j = −d₀ Σ c_i d_{j−i}
                let first = self.parity(&inv(c[0].clone()));
                let mut d = vec![first.clone()];
                for j in 1..depth {
                    let s = add((1..=j).map(|i| mul(vec![c[i].clone(), d[j - i].clone()])).collect());
                    d.push(expand(&self.parity(&expand(&neg(mul(vec![first.clone(), s]))))));
                }
                for _ in 0..*k {
                    all = times(&all, &d, depth);
                }
            }
            constant.push(all.get(depth - 1).cloned().unwrap_or_else(Term::zero));
            sum.push(mul(constant));
        }
        Some(self.squares(&expand(&self.parity(&add(sum)))))
    }

    /// $((-1)^n)^2=1$
    fn squares(&self, t: &Term) -> Term {
        add(summands(t).iter().map(|s| {
            let (mut up, mut rest) = (Term::zero(), Vec::new());
            for f in factors(s) {
                match &f {
                    Term::Pow(b, k) if integer(b) == Some(-1) => up = add(vec![up, (**k).clone()]),
                    _ => rest.push(f),
                }
            }
            rest.push(if up.is_zero() { Term::one() } else { self.parity(&pow(Term::int(-1), expand(&up))) });
            mul(rest)
        }).collect())
    }
}
