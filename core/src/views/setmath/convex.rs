//! 集合の計算（文書 26 の SN18）の芯: 数（有理数なら丸める前の値も）と、凸多角形を円板の幅だけ太らせた形 [`Body`]。
//!
//! 形は「頂点（反時計回り）・頂点と辺ごとの、入るか・半径・円周が入るか」。点は頂点 1 つ、線分は頂点 2 つ、円板は点を太らせたもの。
//! この形どうしのミンコフスキー和は、またこの形になる。向き $u$ の縁の点の集まりは $F_{A+B}(u)=F_A(u)+F_B(u)$ なので、
//! 縁の点が入るかも頂点・辺ごとに決まる（両方の点が入るときだけ入る）

use std::cmp::Ordering;

use crate::diff;
use crate::groebner::Rat;
use crate::parser::Expr;

/// 数。`e` は値の式（有理数なら分数、√2 などは式のまま。所属を丸める前の値で比べるため）
#[derive(Debug, Clone)]
pub struct Num {
    pub v: f64,
    pub q: Option<Rat>,
    e: Expr,
}

/// 有理数の式（倍精度で表せる分子と分母なら分数）
fn fraction(q: &Rat) -> Option<Expr> {
    let whole = |v: f64| v.is_finite() && v.fract() == 0.0 && v.abs() < 9e15;
    let v = q.f();
    if whole(v) && Rat::new(v as i128, 1).as_ref() == Some(q) {
        return Some(Expr::Num(v));
    }
    let n = i128::try_from(q.0.numerator().clone()).ok()?;
    let d = u128::try_from(q.0.denominator().clone()).ok()?;
    (whole(n as f64) && whole(d as f64)).then(|| Expr::Bin(crate::parser::BinOp::Div, Box::new(Expr::Num(n as f64)), Box::new(Expr::Num(d as f64))))
}

impl Num {
    /// 式と値から（有理数で読めれば、式は分数にそろえる）
    pub fn new(e: Expr, v: f64, q: Option<Rat>) -> Num {
        let e = q.as_ref().and_then(fraction).unwrap_or(e);
        Num { v, q, e }
    }

    pub fn whole(k: i32) -> Num {
        Num { v: k.into(), q: Rat::new(k.into(), 1), e: Expr::Num(k.into()) }
    }

    /// 数の値だけ
    pub fn of(v: f64) -> Num {
        Num::new(Expr::Num(v), v, Rat::from_f64(v))
    }

    pub fn expr(&self) -> Expr {
        self.e.clone()
    }

    fn both(&self, o: &Num, v: f64, q: impl Fn(&Rat, &Rat) -> Option<Rat>, e: fn(Expr, Expr) -> Expr) -> Num {
        let q = self.q.as_ref().zip(o.q.as_ref()).and_then(|(a, b)| q(a, b));
        match q.as_ref().and_then(fraction) {
            Some(e) => Num { v: q.as_ref().map_or(v, Rat::f), q, e },
            None => Num { v, q, e: e(self.e.clone(), o.e.clone()) },
        }
    }

    pub fn add(&self, o: &Num) -> Num {
        self.both(o, self.v + o.v, |a, b| a.add(b), diff::add)
    }

    pub fn sub(&self, o: &Num) -> Num {
        self.both(o, self.v - o.v, |a, b| a.add(&b.neg()), diff::sub)
    }

    pub fn mul(&self, o: &Num) -> Num {
        self.both(o, self.v * o.v, |a, b| a.mul(b), diff::mul)
    }

    pub fn div(&self, o: &Num) -> Num {
        self.both(o, self.v / o.v, |a, b| a.div(b), diff::div)
    }

    pub fn neg(&self) -> Num {
        Num::whole(0).sub(self)
    }

    /// 0 以上の数の平方根（有理数の 2 乗なら、その有理数）
    pub fn sqrt(&self) -> Num {
        let v = self.v.max(0.0).sqrt();
        let q = Rat::from_f64(v).filter(|r| self.q.is_some() && r.mul(r) == self.q);
        Num::new(Expr::Call(crate::functions::Func::Sqrt, vec![self.expr()]), v, q)
    }

    /// 0 との比べ。有理数でなければ、丸めの大きさ（`scale` に対して）を 0 とみなす
    pub fn sign_at(&self, scale: f64) -> Ordering {
        match &self.q {
            Some(q) if q.is_zero() => Ordering::Equal,
            None if self.v.abs() <= 1e-12 * scale.max(1e-300) => Ordering::Equal,
            // 倍精度では 0 になる差（1 と 1 + 10⁻²⁰）も、分数の符号で
            Some(q) => q.0.cmp(&crate::exact::num::Rat::ZERO),
            None => self.v.total_cmp(&0.0),
        }
    }

    pub fn cmp(&self, o: &Num) -> Ordering {
        // はっきり違えば、丸めた値で分かる（たくさんの点を並べるとき、分数の計算をしない）
        if (self.v - o.v).abs() > 1e-9 * self.v.abs().max(o.v.abs()) {
            return self.v.total_cmp(&o.v);
        }
        self.sub(o).sign_at(self.v.abs().max(o.v.abs()))
    }

    pub fn is_zero(&self) -> bool {
        self.sign_at(1.0) == Ordering::Equal
    }
}

pub type P2 = [Num; 2];

fn plus(a: &P2, b: &P2) -> P2 {
    [a[0].add(&b[0]), a[1].add(&b[1])]
}

pub fn minus(a: &P2, b: &P2) -> P2 {
    [a[0].sub(&b[0]), a[1].sub(&b[1])]
}

fn cross(a: &P2, b: &P2) -> Ordering {
    let (l, r) = (a[0].mul(&b[1]), a[1].mul(&b[0]));
    l.sub(&r).sign_at(l.v.abs().max(r.v.abs()))
}

fn order(a: &P2, b: &P2, first: usize) -> Ordering {
    a[first].cmp(&b[first]).then_with(|| a[1 - first].cmp(&b[1 - first]))
}

/// 直線 $n\cdot p\le c$（`strict` なら $<$）
#[derive(Debug, Clone)]
pub struct Half {
    pub n: P2,
    pub c: Num,
    pub strict: bool,
}

impl Half {
    /// $n\cdot p-c$ の符号
    pub fn side(&self, p: &P2) -> Ordering {
        let (a, b) = (self.n[0].mul(&p[0]), self.n[1].mul(&p[1]));
        a.add(&b).sub(&self.c).sign_at(a.v.abs().max(b.v.abs()).max(self.c.v.abs()))
    }
}

/// 凸多角形（点・線分も）を、半径 `r` の円板で太らせた形
#[derive(Debug, Clone)]
pub struct Body {
    /// 頂点（反時計回り。点は 1 つ、線分は 2 つ）
    pub v: Vec<P2>,
    /// 頂点が入るか・k 番の頂点から次の頂点への辺（端を除く）が入るか
    pub vin: Vec<bool>,
    pub ein: Vec<bool>,
    pub r: Num,
    /// 円周が入るか（半径 0 なら真）
    pub rim: bool,
}

impl Body {
    pub fn point(p: P2) -> Body {
        Body { v: vec![p], vin: vec![true], ein: vec![true], r: Num::whole(0), rim: true }
    }

    pub fn disk(p: P2, r: Num, rim: bool) -> Body {
        Body { r, rim, ..Body::point(p) }
    }

    /// 線分（端が入るか）
    pub fn segment(a: P2, b: P2, a_in: bool, b_in: bool) -> Option<Body> {
        if order(&a, &b, 0) == Ordering::Equal {
            return (a_in && b_in).then(|| Body::point(a));
        }
        Some(Body { v: vec![a, b], vin: vec![a_in, b_in], ein: vec![true, true], r: Num::whole(0), rim: true })
    }

    /// 点の凸包（全部入る）。点が無ければ None
    pub fn hull(mut points: Vec<P2>) -> Option<Body> {
        points.sort_by(|a, b| order(a, b, 0));
        points.dedup_by(|a, b| order(a, b, 0) == Ordering::Equal);
        let half = |points: &mut dyn Iterator<Item = &P2>| {
            let mut out: Vec<P2> = Vec::new();
            for p in points {
                while out.len() >= 2 && cross(&minus(&out[out.len() - 1], &out[out.len() - 2]), &minus(p, &out[out.len() - 1])) != Ordering::Greater {
                    out.pop();
                }
                out.push(p.clone());
            }
            out
        };
        let v = if points.len() < 3 {
            points
        } else {
            let (mut low, mut up) = (half(&mut points.iter()), half(&mut points.iter().rev()));
            low.pop();
            up.pop();
            low.extend(up);
            low
        };
        let n = v.len();
        (n > 0).then(|| Body { v, vin: vec![true; n], ein: vec![true; n], r: Num::whole(0), rim: true })
    }

    /// 半平面の共通部分（有界なとき）。有界でなければ None、空なら `Some(None)`
    pub fn of_halves(halves: &[Half]) -> Option<Option<Body>> {
        // 数 0 = n の式（0 ≤ c）は、真偽だけ
        let zero = |h: &Half| h.n.iter().all(Num::is_zero);
        if halves.iter().filter(|h| zero(h)).any(|h| h.c.sign_at(1.0) == Ordering::Less || h.strict && h.c.is_zero()) {
            return Some(None);
        }
        let halves: Vec<&Half> = halves.iter().filter(|h| !zero(h)).collect();
        // どの向きへも限りがあるか: 縁の直線の 2 つの向きのどちらにも、行けなくする半平面がある
        let dot = |a: &P2, b: &P2| {
            let (l, r) = (a[0].mul(&b[0]), a[1].mul(&b[1]));
            l.add(&r).sign_at(l.v.abs().max(r.v.abs()))
        };
        let blocked = |d: &P2| halves.iter().any(|h| dot(&h.n, d) == Ordering::Greater);
        if halves.is_empty() || !halves.iter().all(|h| blocked(&[h.n[1].neg(), h.n[0].clone()]) && blocked(&[h.n[1].clone(), h.n[0].neg()])) {
            return None;
        }
        let mut points: Vec<P2> = Vec::new();
        for (i, a) in halves.iter().enumerate() {
            for b in &halves[..i] {
                if cross(&a.n, &b.n) == Ordering::Equal {
                    continue;
                }
                let det = a.n[0].mul(&b.n[1]).sub(&a.n[1].mul(&b.n[0]));
                let p = [a.c.mul(&b.n[1]).sub(&b.c.mul(&a.n[1])).div(&det), a.n[0].mul(&b.c).sub(&b.n[0].mul(&a.c)).div(&det)];
                if halves.iter().all(|h| h.side(&p) != Ordering::Greater) {
                    points.push(p);
                }
            }
        }
        let Some(mut b) = Body::hull(points) else { return Some(None) };
        let on = |h: &Half, p: &P2| h.side(p) == Ordering::Equal;
        let strict: Vec<&&Half> = halves.iter().filter(|h| h.strict).collect();
        let n = b.v.len();
        if strict.iter().any(|h| b.v.iter().all(|p| on(h, p))) {
            return Some(None);
        }
        for k in 0..n {
            b.vin[k] = !strict.iter().any(|h| on(h, &b.v[k]));
            b.ein[k] = !strict.iter().any(|h| on(h, &b.v[k]) && on(h, &b.v[(k + 1) % n]));
        }
        Some(Some(b))
    }

    /// k 番の辺の向き
    fn edge(&self, k: usize) -> P2 {
        minus(&self.v[(k + 1) % self.v.len()], &self.v[k])
    }

    /// 辺を外向きの半平面 $n\cdot p\le c$ に（多角形のとき）
    pub fn halves(&self) -> Vec<Half> {
        (0..self.v.len())
            .map(|k| {
                let d = self.edge(k);
                let n = [d[1].clone(), d[0].neg()];
                let c = n[0].mul(&self.v[k][0]).add(&n[1].mul(&self.v[k][1]));
                Half { n, c, strict: !self.ein[k] }
            })
            .collect()
    }

    /// 縁の全部が入るか・全部入らないか（どちらでもなければ None）
    pub fn uniform(&self) -> Option<bool> {
        let (all, none) = if self.v.len() == 1 {
            (self.rim, !self.rim)
        } else {
            let on = |x: &bool| *x && self.rim;
            (self.ein.iter().chain(&self.vin).all(on), !self.ein.iter().chain(&self.vin).any(on))
        };
        if all { Some(true) } else if none { Some(false) } else { None }
    }

    /// ミンコフスキー和
    pub fn sum(&self, o: &Body) -> Body {
        let r = self.r.add(&o.r);
        let rim = self.rim && o.rim;
        // いちばん下（同じなら左）の頂点から、辺を向きの順に並べる
        let start = |b: &Body| (0..b.v.len()).min_by(|&i, &j| order(&b.v[i], &b.v[j], 1)).unwrap_or(0);
        let (sa, sb) = (start(self), start(o));
        let edges = |b: &Body| if b.v.len() == 1 { 0 } else { b.v.len() };
        let (na, nb) = (edges(self), edges(o));
        let (mut i, mut j) = (0, 0);
        let mut out = Body { v: Vec::new(), vin: Vec::new(), ein: Vec::new(), r, rim };
        let half = |d: &P2| match d[1].sign_at(d[0].v.abs()) {
            Ordering::Greater => 0,
            Ordering::Equal if d[0].v > 0.0 => 0,
            _ => 1,
        };
        while i < na || j < nb {
            let (a, b) = ((sa + i) % self.v.len(), (sb + j) % o.v.len());
            out.v.push(plus(&self.v[a], &o.v[b]));
            out.vin.push(self.vin[a] && o.vin[b]);
            let turn = if i == na {
                Ordering::Greater
            } else if j == nb {
                Ordering::Less
            } else {
                let (d, e) = (self.edge(a), o.edge(b));
                half(&d).cmp(&half(&e)).then_with(|| cross(&d, &e).reverse())
            };
            out.ein.push(match turn {
                Ordering::Less => self.ein[a] && o.vin[b],
                Ordering::Greater => self.vin[a] && o.ein[b],
                Ordering::Equal => self.ein[a] && o.ein[b],
            });
            i += usize::from(turn != Ordering::Greater);
            j += usize::from(turn != Ordering::Less);
        }
        if out.v.is_empty() {
            out.v.push(plus(&self.v[0], &o.v[0]));
            out.vin.push(self.vin[0] && o.vin[0]);
            out.ein.push(true);
        }
        out
    }

    /// 倍率（0 でない）
    pub fn scale(&self, c: &Num) -> Body {
        // −1 倍は 180° の回転なので、頂点の順は変わらない
        let r = if c.v < 0.0 { self.r.mul(c).neg() } else { self.r.mul(c) };
        Body { v: self.v.iter().map(|p| [p[0].mul(c), p[1].mul(c)]).collect(), r, ..self.clone() }
    }

    pub fn is_point(&self) -> bool {
        self.v.len() == 1 && self.r.is_zero()
    }

    /// 軸に平行な長方形なら、(左下, 右上)
    pub fn axis_box(&self) -> Option<(P2, P2)> {
        if self.v.len() != 4 || !(0..4).all(|k| self.edge(k).iter().any(Num::is_zero)) {
            return None;
        }
        let end = |k: usize, up: bool| {
            let least = self.v.iter().map(|p| &p[k]).reduce(|a, b| if (a.cmp(b) == Ordering::Less) != up { a } else { b });
            least.cloned().unwrap_or_else(|| Num::whole(0))
        };
        Some(([end(0, false), end(1, false)], [end(0, true), end(1, true)]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> P2 {
        [Num::whole(x), Num::whole(y)]
    }

    fn corners(b: &Body) -> Vec<(f64, f64)> {
        let mut v: Vec<(f64, f64)> = b.v.iter().map(|p| (p[0].v, p[1].v)).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v
    }

    fn half(a: i32, b: i32, c: i32, strict: bool) -> Half {
        Half { n: p(a, b), c: Num::whole(c), strict }
    }

    #[test]
    fn hulls() {
        let b = Body::hull(vec![p(0, 0), p(2, 0), p(1, 0), p(2, 2), p(1, 1), p(0, 2), p(1, 2)]).unwrap();
        assert_eq!(corners(&b), [(0.0, 0.0), (0.0, 2.0), (2.0, 0.0), (2.0, 2.0)]);
        assert_eq!(Body::hull(vec![p(0, 0), p(1, 1), p(3, 3)]).unwrap().v.len(), 2);
        assert!(b.axis_box().is_some());
    }

    #[test]
    fn half_planes() {
        // 三角形 x ≥ 0, y > 0, x + y ≤ 1
        let t = Body::of_halves(&[half(-1, 0, 0, false), half(0, -1, 0, true), half(1, 1, 1, false)]).unwrap().unwrap();
        assert_eq!(corners(&t), [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
        assert_eq!(t.vin.iter().filter(|v| **v).count(), 1);
        assert_eq!(t.ein.iter().filter(|v| **v).count(), 2);
        // 有界でない・空
        assert!(Body::of_halves(&[half(-1, 0, 0, false), half(0, -1, 0, false)]).is_none());
        assert!(Body::of_halves(&[half(1, 0, 0, true), half(-1, 0, 0, false), half(0, 1, 1, false), half(0, -1, 0, false)]).unwrap().is_none());
    }

    #[test]
    fn sums() {
        let square = Body::hull(vec![p(0, 0), p(1, 0), p(1, 1), p(0, 1)]).unwrap();
        let triangle = Body::hull(vec![p(0, 0), p(1, 0), p(0, 1)]).unwrap();
        // 正方形 + 三角形は五角形
        assert_eq!(corners(&square.sum(&triangle)), [(0.0, 0.0), (0.0, 2.0), (1.0, 2.0), (2.0, 0.0), (2.0, 1.0)]);
        // 線分 + 線分（平行・垂直・逆向き）
        let s = |a, b, u, v| Body::segment(a, b, u, v).unwrap();
        let line = s(p(0, 0), p(1, 0), true, false).sum(&s(p(5, 0), p(2, 0), true, false));
        assert_eq!(corners(&line), [(2.0, 0.0), (6.0, 0.0)]);
        assert_eq!(line.vin, [false, false]);
        let open_box = s(p(0, 0), p(1, 0), true, false).sum(&s(p(0, 0), p(0, 1), true, false));
        assert_eq!(open_box.v.len(), 4);
        assert_eq!((open_box.vin.iter().filter(|v| **v).count(), open_box.ein.iter().filter(|v| **v).count()), (1, 2));
        // 円板を足すと半径だけ増える
        let round = triangle.sum(&Body::disk(p(1, 1), Num::of(0.5), false));
        assert_eq!((round.v.len(), round.r.v, round.uniform()), (3, 0.5, Some(false)));
        assert_eq!(corners(&triangle.scale(&Num::whole(-2))), [(-2.0, 0.0), (0.0, -2.0), (0.0, 0.0)]);
    }
}
