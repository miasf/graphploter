//! 零点の集合のまわりの管 $\lvert F(z,w)\rvert=\varepsilon$・$\lvert F(z,w)\rvert\le\varepsilon$（文字 2 つの正則な式）。
//!
//! 管は実 3 次元なので、偏角ごとの面 $F=\varepsilon e^{i\varphi}$（実 2 次元）を $\varphi=0,\frac\pi4,\dots$ の 8 枚重ねて、今の軸へ写す。
//! 色は $F$ の偏角（1 周で同じ色に戻る輪。[`Palette::Phase`]）、$F=0$ の面は行の色。断面にしないので、中の $F=0$ が見える
//!
//! - 行に書いた管（`⦃(z,w)∈ℂ²∣|F|=ε⦄`）は初めからこの図。$F=0$ の行では、見せ方の並びから選び、$\varepsilon$ は ⚙
//! - 網の三角形の真ん中での $\lvert F\rvert$ と $\varepsilon$ の差を測り、$\varepsilon$ に近ければ、管と $F=0$ を見分けられないと書く
//! - 文の数は、$\varepsilon$ の値で変わらない

use super::draw::{faces, meshed, runs, Board};
use super::field::{solved, Written};
use super::local::SHRINK_AT;
use super::{decimal, number, ports, tuple, Target, AGAIN, SHRINK};
use crate::exact::mpoly::MPoly;
use crate::parser::Expr;
use crate::scene::{Layer, Palette, Role, Scene};
use crate::views::set_of_sets::{bare, matching, split};
use crate::views::singular::numbers;
use crate::views::Row;
use fieldnum::complex_zeros::poly::Poly;
use fieldnum::complex_zeros::sheets::{self, Point, Solve};
use fieldnum::complex_zeros::{settled, z, Field, Slopes, Z};

/// 偏角ごとの面の枚数（スライダーを動かしている間は半分）
const LEAVES: usize = 8;
/// 三角形の真ん中での F のずれが、ε のこの割合を超えたら、管の太さが決まらない所と数える
const LOOSE: f64 = 0.2;

/// 行に書いてある管
pub(super) struct Tube {
    /// `=` でなく `≤`・`<`
    pub filled: bool,
    strict: bool,
    eps: f64,
    gap: Expr,
    poly: Option<Poly>,
    exact: Option<MPoly>,
    written: Written,
}

/// `abs(F)=ε`・`abs(F)<=ε`・`ε>=abs(F)` の、F の文・ε の文・`≤` か・等号が無いか
pub(super) fn parts(text: &str) -> Option<(String, String, bool, bool)> {
    let t = bare(text.trim()).trim();
    if t.contains(['∧', '∨', '≠', '∈', '⇒']) {
        return None;
    }
    let sign = |s: &str| match s { "=" => Some((false, false, false)), "<=" | "≤" => Some((true, false, false)), "<" => Some((true, true, false)), ">=" | "≥" => Some((true, false, true)), ">" => Some((true, true, true)), _ => None };
    // |F|² = c は、|F| = √c
    let squared = ["^(2)", "^2"].iter().any(|p| t.contains(&format!("){p}")));
    let whole = |s: &str| {
        let s = bare(s.trim()).trim();
        let s = if squared { s.strip_suffix("^(2)").or_else(|| s.strip_suffix("^2"))?.trim() } else { s };
        let inner = s.strip_prefix("abs")?.trim_start();
        (inner.starts_with('(') && matching(inner) == Some(inner.len() - 1)).then(|| inner[1..inner.len() - 1].trim().to_string())
    };
    let v: Vec<&str> = split(t, |c| matches!(c, '=' | '<' | '>' | '≤' | '≥')).into_iter().collect();
    let (a, b) = match v[..] { [a, b] => (a, b), [a, e, b] if e.trim().is_empty() => (a, b), _ => return None };
    let (from, to) = (a.as_ptr() as usize - t.as_ptr() as usize + a.len(), b.as_ptr() as usize - t.as_ptr() as usize);
    let (filled, strict, flipped) = sign(t[from..to].trim())?;
    let (left, right) = (whole(a), whole(b));
    let (f, e) = match (left, right) {
        (Some(f), None) if !flipped => (f, b),
        (None, Some(f)) if flipped || !filled => (f, a),
        _ => return None,
    };
    let e = e.trim();
    Some((f, if squared { format!("sqrt({e})") } else { e.to_string() }, filled, strict))
}

impl Tube {
    pub(super) fn read(row: &Row, text: &str, vars: &[String]) -> Option<Tube> {
        let (f, e, filled, strict) = parts(text)?;
        if vars.len() != 2 {
            return None;
        }
        let gap = <[Expr; 1]>::try_from(ports::gaps(row, &format!("{f}=0"))?).ok()?.into_iter().next()?;
        let eps = crate::equation::eval_constant_with(&e, row.params).ok()?.0;
        if !eps.is_finite() {
            return None;
        }
        let written = Written::new(&gap, vars, row.params)?;
        if !written.holomorphic() {
            return None;
        }
        let poly = super::field::polynomial(&gap, vars, row.params);
        if poly.as_ref().is_some_and(|p| p.degree() == 0) {
            return None;
        }
        let exact = poly.as_ref().and_then(|_| ports::with_values(&gap, vars, row.params));
        Some(Tube { filled, strict, eps, gap, poly, exact, written })
    }

    /// 使う文字を調べる式
    pub(super) fn gap(&self) -> &Expr {
        &self.gap
    }
}

/// $F-c$
struct Moved<'a> {
    f: &'a dyn Solve,
    c: Z,
}

impl Field for Moved<'_> {
    fn n(&self) -> usize {
        self.f.n()
    }
    fn value(&self, at: &[Z]) -> Z {
        self.f.value(at) - self.c
    }
    fn slopes(&self, at: &[Z]) -> Slopes {
        self.f.slopes(at)
    }
}

impl Solve for Moved<'_> {
    fn solve(&self, k: usize, at: Z, reach: f64) -> Vec<Z> {
        solved(self, k, at, reach)
    }
}

/// 面 F = c。多項式でない式は、点ごとに解を探すので、網を粗くする
fn leaf(b: &Board, poly: Option<&Poly>, written: &Written, c: Z) -> Vec<[Point; 3]> {
    match poly {
        Some(p) => meshed(b, &Poly::new(2, p.terms.iter().cloned().chain([(vec![0, 0], -c)])), if b.row.coarse { 30 } else { 64 }).parts.concat(),
        None => meshed(b, &Moved { f: written, c }, if b.row.coarse { 12 } else { 20 }).parts.concat(),
    }
}

fn middle(t: &[Point; 3]) -> Point {
    [0, 1].map(|j| (t[0][j] + t[1][j] + t[2][j]).scale(1.0 / 3.0))
}

/// 三角形を 4 つに割り、新しい角を面 F = c の上に置き直す
fn halved(f: &Moved, t: &[Point; 3]) -> Vec<[Point; 3]> {
    let between = |a: &Point, b: &Point| -> Point {
        let m = [0, 1].map(|j| (a[j] + b[j]).scale(0.5));
        settled(f, &m).and_then(|v| <[Z; 2]>::try_from(v).ok()).unwrap_or(m)
    };
    let [p, q, r] = *t;
    let (a, b, c) = (between(&p, &q), between(&q, &r), between(&r, &p));
    vec![[p, a, c], [a, q, b], [c, b, r], [a, b, c]]
}

/// $dF=0$ の点での $F$ の値（有理数の係数の多項式で、有限個のとき）
fn critical(f: &MPoly) -> Option<Vec<(Vec<Z>, Z)>> {
    let own = crate::varieties::factor::from_exact(f);
    let sys: Vec<MPoly> = (0..2).map(|k| crate::varieties::pieces::rational(&own.slope(k).map(&|q: &crate::exact::num::Rat| numbers::Cx::rational(q.clone())))).collect::<Option<_>>()?;
    // 微分の片方が 0 でない定数なら、点は無い
    if sys.iter().any(|p| p.as_constant().is_some_and(|c| !c.is_zero())) {
        return Some(Vec::new());
    }
    let sys: Vec<MPoly> = sys.into_iter().filter(|p| p.as_constant().is_none()).collect();
    if sys.len() < 2 {
        return None;
    }
    let poly = Poly::new(2, f.t.iter().map(|(e, c)| (e.to_vec(), z(c.to_f64().value(), 0.0))));
    Some(numbers::finite_points(&sys, 2)?.into_iter().map(|p| {
        let p: Vec<Z> = p.iter().map(|c| { let (a, b) = c.approx(); z(a, b) }).collect();
        let v = poly.value(&p);
        (p, v)
    }).collect())
}

pub(super) fn scene(b: &Board, t: &Target) -> Scene {
    let chosen = b.row.settings.number(SHRINK, SHRINK_AT);
    let (eps, poly, exact, written, filled, strict) = match &t.tube {
        Some(x) => (x.eps, x.poly.as_ref(), x.exact.as_ref(), &x.written, x.filled, x.strict),
        None => (if chosen.is_finite() && chosen >= 0.0 { chosen } else { SHRINK_AT }, t.poly.as_ref(), t.exact.as_ref(), &t.written, false, false),
    };
    let mut out = Scene::new(if filled { "零点の集合のまわりの管 |F| ≤ ε" } else { "零点の集合のまわりの管 |F| = ε" });
    let blank = |out: &mut Scene, why: String| {
        out.note(why);
        ["色: なし", "ε を動かすと: なし", "誤差: なし", "調べ直し: なし"].iter().for_each(|w| out.note(*w));
    };
    if t.n() != 2 || !written.holomorphic() {
        blank(&mut out, "管: 複素数 2 つの、z̄ を使わない等式で使えます".into());
        return out;
    }
    if eps < 0.0 || eps == 0.0 && strict {
        blank(&mut out, format!("管: |F| は 0 以上なので、ε = {} では空集合です", decimal(eps)));
        return out;
    }
    // F = 0 の面
    let zero = leaf(b, poly, written, Z::ZERO);
    let core = eps == 0.0 || filled || t.tube.is_none();
    let name = if core { "F = 0" } else { "F = 0（比べるための面。集合には入らない）" };
    if eps > 0.0 {
        // 偏角の色が見えるように、面を塗らずに Re z・Im z・Re w・Im w の網で
        let ways: [fn(&Point) -> f64; 4] = [|p| p[0].re, |p| p[0].im, |p| p[1].re, |p| p[1].im];
        let net = ways.iter().flat_map(|f| sheets::lines(&zero, f, b.step())).map(|[p, q]| [b.at(&p), b.at(&q)]);
        out.line(Layer::new(Role::Main, &runs(net)).named(name));
    } else {
        out.fill(Layer::new(Role::Main, &faces(b, &zero)).sheets(4).named(name));
    }
    let leaves = if b.row.coarse || poly.is_none() { LEAVES / 2 } else { LEAVES };
    let again = b.row.settings.on(AGAIN, false);
    let (mut off, mut count, mut most) = (0.0f64, 0usize, 0.0f64);
    // ずれの大きい三角形の数と、調べ直した後もずれの大きい三角形の数
    let (mut loose, mut left) = (0usize, 0usize);
    if eps > 0.0 {
        let (mut points, mut values) = (Vec::new(), Vec::new());
        for k in 0..leaves {
            let turn = k as f64 / leaves as f64;
            let c = z(eps * (std::f64::consts::TAU * turn).cos(), eps * (std::f64::consts::TAU * turn).sin());
            let made = leaf(b, poly, written, c);
            let near = Moved { f: written, c };
            let gap = |t: &[Point; 3]| (written.value(&middle(t)) - c).abs();
            let mut out = Vec::with_capacity(made.len());
            for t in made {
                if gap(&t) <= LOOSE * eps {
                    out.push(t);
                    continue;
                }
                loose += 1;
                if again {
                    let fine = halved(&near, &t);
                    left += usize::from(fine.iter().any(|t| gap(t) > LOOSE * eps));
                    out.extend(fine);
                } else {
                    out.push(t);
                }
            }
            let made = out;
            for t in &made {
                let g = gap(t);
                off += g;
                most = most.max(g);
                count += 1;
            }
            points.extend(faces(b, &made));
            values.resize(points.len(), turn as f32);
        }
        let mut layer = Layer::new(Role::Main, &points).colored(values, Palette::Phase).sheets(leaves / 2).named("F = εe^{iφ} の面（色は F の偏角 φ）");
        layer.range = Some((0.0, 1.0));
        out.fill(layer);
    }
    let shown = decimal(eps);
    out.note(match (filled, eps > 0.0) {
        (_, false) => "管: ε = 0 なので、|F| = 0、つまり F = 0 の面そのものです".to_string(),
        (true, _) => format!("管: |F| {} {shown} は実 4 次元の厚みのある集合。その縁 |F| = {shown} を、偏角ごとの面 F = {shown}·e^{{iφ}} で描き、中の F = 0 の面を網で重ねました", if strict { "<" } else { "≤" }),
        (false, _) => format!("管: |F| = {shown} は実 3 次元の集合。偏角ごとの面 F = {shown}·e^{{iφ}}（実 2 次元）を等間隔に重ねて描きました。間の偏角の面も集合に入ります"),
    });
    out.note(format!("色: F の偏角 φ = 0, π/{0}, …（{leaves} 枚。1 周で同じ色に戻ります）。行の色の網は F = 0", leaves / 2));
    // 臨界値
    let points = exact.and_then(critical);
    out.note(match &points {
        Some(v) if v.is_empty() => "ε を動かすと: dF = 0 の点が無いので、どの ε > 0 でも管の縁はなめらかです。ε → 0 で F = 0 の面に近づきます".to_string(),
        Some(v) => {
            let mut v: Vec<&(Vec<Z>, Z)> = v.iter().collect();
            v.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
            let list = v.iter().take(3).map(|(p, c)| format!("{} で F = {}", tuple(p.iter().map(|x| number(*x))), number(*c))).collect::<Vec<_>>().join("、");
            format!("ε を動かすと: dF = 0 の点は {list}{}。ε がその |F| と等しいとき、管の縁に尖った点ができ、形が変わります。ε → 0 で F = 0 の面に近づきます", if v.len() > 3 { " など" } else { "" })
        }
        None => "ε を動かすと: ε → 0 で F = 0 の面に近づきます（管の形が変わる ε は、この式では求めていません）".to_string(),
    });
    let mean = if count == 0 { 0.0 } else { off / count as f64 };
    out.note(if eps == 0.0 {
        "誤差: 管は描いていません".to_string()
    } else if count == 0 {
        "誤差: 表示範囲の中に、管の面が見つかりませんでした（空とは限りません）".into()
    } else if mean > LOOSE * eps {
        format!("誤差: 網の三角形の真ん中で、F の値が平均 {} ずれています。ε = {shown} に近い大きさなので、この図では管と F = 0 の面を見分けられません（ε を大きくするか、表示範囲を狭めてください）", decimal(mean))
    } else {
        format!("誤差: 網の三角形の真ん中で、F の値のずれは平均 {}（ε の {} 倍）、最大 {}", decimal(mean), decimal((mean / eps * 1e4).round() / 1e4), decimal(most))
    });
    out.note(if eps == 0.0 || count == 0 {
        "調べ直し: なし".to_string()
    } else {
        match (loose, again) {
            (0, _) => "調べ直し: 太さの決まらない所（ずれが ε の 0.2 倍を超える三角形）はありません".into(),
            (n, false) => format!("調べ直し: 太さの決まらない所（ずれが ε の 0.2 倍を超える三角形）が {n} 枚あります。⚙ の「決まらない所を調べ直す」で、そこだけを 2 倍の細かさにします"),
            (n, true) => format!("調べ直し: 太さの決まらなかった {n} 枚の三角形だけを 2 倍の細かさにし、{} 枚で決まりました（残り {left} 枚）", n - left),
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_condition() {
        let p = |t: &str| parts(t).map(|x| (x.0, x.1, x.2, x.3));
        assert_eq!(p("(abs(F(z,w))= {varepsilon})"), Some(("F(z,w)".into(), "{varepsilon}".into(), false, false)));
        assert_eq!(p("abs(zw-1)<=0.3"), Some(("zw-1".into(), "0.3".into(), true, false)));
        assert_eq!(p("0.3>abs(zw-1)"), Some(("zw-1".into(), "0.3".into(), true, true)));
        assert_eq!(p("abs(zw-1)^(2)=0.09"), Some(("zw-1".into(), "sqrt(0.09)".into(), false, false)));
        // 外側と、和の中の絶対値は、管でない
        assert_eq!(p("abs(z)>=1"), None);
        assert_eq!(p("abs(z)+abs(w)=1"), None);
        assert_eq!(p("abs(z)=abs(w)"), None);
    }
}
