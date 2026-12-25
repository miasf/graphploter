//! 成分の式を、番号の差 $i-j$ の範囲ごとの式に分ける。max・min・絶対値・場合分け・mod は、範囲が決まれば消える。
//!
//! 範囲は 3 つ: 対角の下 $i-j>w$、対角の上 $j-i>w$、対角の近く $j=i+c$（$|c|\le w$。1 本ずつ）。どちらか決まらない条件が残れば None

use super::field::{Lin, Table, F};
use super::{Cmp, C, I, J, P, T};

/// 対角の近くとみなす幅の上限
const WIDTH: i64 = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Region {
    /// $i-j>w$
    Low(i64),
    /// $j-i>w$
    Up(i64),
    /// $j=i+c$（式には i だけが残る）
    Band(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pieces {
    pub w: i64,
    pub low: Option<F>,
    pub up: Option<F>,
    /// $j=i-w,\dots,i+w$ の成分（i の式）
    pub band: Vec<Option<F>>,
}

impl Pieces {
    pub fn band(&self, c: i64) -> Option<&F> {
        self.band.get(usize::try_from(c + self.w).ok()?)?.as_ref()
    }

    /// 対角の成分 $d(i)$
    pub fn diagonal(&self) -> Option<&F> {
        self.band(0)
    }

    pub fn transpose(&self, tab: &Table) -> Option<Pieces> {
        let turn = |f: &F| -> Option<F> {
            let hold = tab.put(f, I, &tab.letter("#t")?)?;
            tab.put(&tab.put(&hold, J, &tab.letter(I)?)?, "#t", &tab.letter(J)?)
        };
        let side = |f: &Option<F>| match f {
            Some(f) => turn(f).map(Some),
            None => Some(None),
        };
        let band = (-self.w..=self.w)
            .map(|c| match self.band(-c) {
                // (i, i+c) の成分は、もとの (i+c, i): 行の番号を i+c に
                Some(f) => tab.shift(f, I, c).map(Some),
                None => Some(None),
            })
            .collect::<Option<_>>()?;
        Some(Pieces { w: self.w, low: side(&self.up)?, up: side(&self.low)?, band })
    }

    /// 外側の 2 本が端の式と同じなら、幅を縮める
    pub fn shrink(&mut self, tab: &Table) {
        while self.w > 0 {
            let same = |tail: &Option<F>, c: i64| {
                let at = tail.as_ref().and_then(|f| tab.put(f, J, &tab.of_lin(&Lin::shifted(I, c))?));
                at.is_some() && at.as_ref() == self.band(c)
            };
            if !same(&self.low, -self.w) || !same(&self.up, self.w) {
                break;
            }
            self.band.pop();
            self.band.remove(0);
            self.w -= 1;
        }
    }

    pub fn is_zero(tab: &Table, f: &Option<F>) -> bool {
        f.as_ref().is_some_and(|f| tab.is_zero(f))
    }
}

pub fn split(tab: &Table, t: &T) -> Option<Pieces> {
    let sides = |w: i64| (resolve(tab, t, Region::Low(w)), resolve(tab, t, Region::Up(w)));
    let w = (0..=WIDTH).find(|w| matches!(sides(*w), (Some(_), Some(_)))).unwrap_or(0);
    let (low, up) = sides(w);
    let mut out = Pieces { w, low, up, band: (-w..=w).map(|c| resolve(tab, t, Region::Band(c))).collect() };
    out.shrink(tab);
    Some(out)
}

/// 1 次式の、範囲の中の下の端と上の端（無ければ None）
fn range(l: &Lin, r: Region) -> (Option<i64>, Option<i64>) {
    let (ci, cj, cp) = (l.get(I), l.get(J), l.get(P));
    if l.of.keys().any(|v| ![I, J, P].contains(&v.as_str())) {
        return (None, None);
    }
    // 0 以上を動く量で書き直す: Low は j=1+a, i=j+w+1+b, N=i+c
    let (rest, parts) = match r {
        Region::Low(w) => (ci * (w + 2) + cj + cp * (w + 2), vec![ci + cj + cp, ci + cp, cp]),
        Region::Up(w) => (ci + cj * (w + 2) + cp * (w + 2), vec![ci + cj + cp, cj + cp, cp]),
        Region::Band(c) => {
            let first = 1.max(1 - c);
            let end = c.max(0);
            (ci * first + cj * (first + c) + cp * (first + end), vec![ci + cj + cp, cp])
        }
    };
    let c = l.c + rest;
    (parts.iter().all(|p| *p >= 0).then_some(c), parts.iter().all(|p| *p <= 0).then_some(c))
}

/// 差 d の符号の範囲から決める
fn compare(tab: &Table, d: &F, rel: Cmp, r: Region) -> Option<bool> {
    let (lo, hi) = match tab.number(d) {
        Some((p, _)) => (Some(p.signum() as i64), Some(p.signum() as i64)),
        None => range(&tab.lin(d)?, r),
    };
    let (pos, neg) = (lo.is_some_and(|v| v > 0), hi.is_some_and(|v| v < 0));
    let (least, most) = (lo.is_some_and(|v| v >= 0), hi.is_some_and(|v| v <= 0));
    let zero = lo == Some(0) && hi == Some(0);
    match rel {
        Cmp::Lt => if neg { Some(true) } else if least { Some(false) } else { None },
        Cmp::Le => if most { Some(true) } else if pos { Some(false) } else { None },
        Cmp::Eq => if zero { Some(true) } else if pos || neg { Some(false) } else { None },
        Cmp::Ne => if zero { Some(false) } else if pos || neg { Some(true) } else { None },
    }
}

fn holds(tab: &Table, c: &C, r: Region) -> Option<bool> {
    let go = |t: &T| resolve(tab, t, r);
    match c {
        C::Cmp(rel, a, b) => compare(tab, &tab.sub(&go(a)?, &go(b)?)?, *rel, r),
        C::Divides(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if tab.is_zero(&b) || tab.is_one(&a) || tab.is_zero(&tab.sub(&a, &b)?) {
                return Some(true);
            }
            if let (Some((x, 1)), Some((y, 1))) = (tab.number(&a), tab.number(&b)) {
                return Some(x != 0 && y % x == 0);
            }
            // 0 < b < a なら割り切れない
            let small = compare(tab, &tab.neg(&b), Cmp::Lt, r)? && compare(tab, &tab.sub(&b, &a)?, Cmp::Lt, r)?;
            small.then_some(false)
        }
        // 決まらない条件があっても、ほかで決まることがある
        C::And(l) => {
            let v: Vec<Option<bool>> = l.iter().map(|c| holds(tab, c, r)).collect();
            if v.contains(&Some(false)) { Some(false) } else { v.into_iter().collect::<Option<Vec<_>>>().map(|_| true) }
        }
        C::Or(l) => {
            let v: Vec<Option<bool>> = l.iter().map(|c| holds(tab, c, r)).collect();
            if v.contains(&Some(true)) { Some(true) } else { v.into_iter().collect::<Option<Vec<_>>>().map(|_| false) }
        }
        C::Not(c) => holds(tab, c, r).map(|v| !v),
    }
}

pub fn resolve(tab: &Table, t: &T, r: Region) -> Option<F> {
    let go = |t: &T| resolve(tab, t, r);
    let all = |l: &[T]| l.iter().map(go).collect::<Option<Vec<F>>>();
    let extreme = |l: &[T], sign: bool| {
        let v = all(l)?;
        let mut best = v.first()?.clone();
        for x in &v[1..] {
            let d = if sign { tab.sub(&best, x)? } else { tab.sub(x, &best)? };
            if compare(tab, &d, Cmp::Le, r) == Some(true) {
                best = x.clone();
            } else if !compare(tab, &tab.neg(&d), Cmp::Le, r)? {
                return None;
            }
        }
        Some(best)
    };
    match t {
        T::Num(a, b) => tab.ratio(*a, *b),
        T::Var(v) => match r {
            Region::Band(c) if v == J => tab.of_lin(&Lin::shifted(I, c)),
            _ => tab.letter(v),
        },
        T::Seq(n, l) => match l.as_slice() {
            [k] => tab.seq(n, tab.lin(&go(k)?)?),
            // 番号が 2 つ以上の数列は、番号の差で決まる式にはできない
            _ => None,
        },
        T::Add(l) => tab.sum(&all(l)?),
        T::Mul(l) => {
            let v = all(l)?;
            v.iter().try_fold(tab.int(1), |s, x| tab.mul(&s, x))
        }
        T::Pow(a, b) => {
            let e = tab.lin(&go(b)?)?;
            let base = go(a)?;
            if tab.is_zero(&base) {
                // 0^0 は 1 とみなさず、指数が正と決まるときだけ
                return (compare(tab, &tab.neg(&tab.of_lin(&e)?), Cmp::Lt, r)?).then(|| tab.int(0));
            }
            tab.power(&base, &e)
        }
        T::Max(l) => extreme(l, true),
        T::Min(l) => extreme(l, false),
        T::Abs(a) => {
            let a = go(a)?;
            if compare(tab, &a, Cmp::Le, r) == Some(true) {
                return Some(tab.neg(&a));
            }
            compare(tab, &tab.neg(&a), Cmp::Le, r)?.then_some(a)
        }
        T::Sign(a) => {
            let a = go(a)?;
            [(Cmp::Lt, -1), (Cmp::Eq, 0)].into_iter().find(|(c, _)| compare(tab, &a, *c, r) == Some(true)).map(|(_, v)| tab.int(v)).or_else(|| compare(tab, &tab.neg(&a), Cmp::Lt, r)?.then(|| tab.int(1)))
        }
        T::Mod(a, m) => {
            let (a, m) = (go(a)?, go(m)?);
            if let (Some((x, 1)), Some((y, 1))) = (tab.number(&a), tab.number(&m)) {
                return (y != 0).then(|| tab.int(x.rem_euclid(y)));
            }
            // a + s·m が 0 以上 m 未満になる s
            for s in [0, 1, -1] {
                let x = tab.add(&a, &tab.mul(&m, &tab.int(s))?)?;
                if compare(tab, &tab.neg(&x), Cmp::Le, r) == Some(true) && compare(tab, &tab.sub(&x, &m)?, Cmp::Lt, r) == Some(true) {
                    return Some(x);
                }
            }
            // 偶奇は (1 − (−1)^a)/2
            if tab.number(&m) == Some((2, 1)) {
                let sign = tab.power(&tab.int(-1), &tab.lin(&a)?)?;
                return tab.div(&tab.sub(&tab.int(1), &sign)?, &tab.int(2));
            }
            None
        }
        T::Gcd(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if let (Some((x, 1)), Some((y, 1))) = (tab.number(&a), tab.number(&b)) {
                return Some(tab.int(super::gcd(x, y)));
            }
            (a == b && compare(tab, &tab.neg(&a), Cmp::Le, r)?).then_some(a)
        }
        T::Lcm(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            (a == b && compare(tab, &tab.neg(&a), Cmp::Le, r)?).then_some(a)
        }
        T::Binom(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            let below = tab.sub(&a, &b)?;
            if !compare(tab, &tab.neg(&a), Cmp::Le, r)? {
                return None;
            }
            if compare(tab, &below, Cmp::Lt, r) == Some(true) || compare(tab, &b, Cmp::Lt, r) == Some(true) {
                return Some(tab.int(0));
            }
            let small = |x: &F| tab.number(x).filter(|(k, d)| *d == 1 && (0..=6).contains(k)).map(|x| x.0);
            // 下の番号が数なら、a(a−1)…(a−k+1)/k! は 0 ≦ a < k でも 0 になるので、そのまま使える
            let k = match small(&b) {
                Some(k) => k,
                None => {
                    let other = compare(tab, &tab.neg(&b), Cmp::Le, r)? && compare(tab, &tab.neg(&below), Cmp::Le, r)?;
                    small(&below).filter(|_| other)?
                }
            };
            (0..k).try_fold(tab.int(1), |s, t| tab.div(&tab.mul(&s, &tab.sub(&a, &tab.int(t))?)?, &tab.int(t + 1)))
        }
        T::Fact(a) => {
            let k = tab.number(&go(a)?).filter(|(k, d)| *d == 1 && (0..=20).contains(k))?.0;
            Some(tab.int((1..=k).product()))
        }
        T::Cases(l, e) => {
            for (c, t) in l {
                if holds(tab, c, r)? {
                    return go(t);
                }
            }
            go(e.as_ref()?)
        }
    }
}
