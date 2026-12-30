//! f64 の値が飽和・あふれ・桁の消えで 0 や ∞ になる所の線を、桁を増やした計算で確かめる
//! （$\tanh(50x)\tanh(50y)=1$・$\tanh(50x)+\frac{\tanh(50y)}2=\frac12$。両辺の関数を外せる形は [`crate::injective`] が先に直す）。
//!
//! なめらかな式の値が、散らした点でちょうど 0（か ∞）になるのは、f64 の桁が足りないとき。その縁の線は嘘で、0 の平らな所の中の線は見えない。
//! 点での $l-r$ の符号を、誤差の範囲が 0 を含まなくなるまで桁を増やして求め（[`crate::exact::ball`]）、
//! 両側の符号が同じ線を捨て、符号の変わる升に線を足す。桁を増やしても決まらない所は、決まらないと書く。

use crate::eval::{Params, Program};
use crate::exact::ball::{self, Ball};
use crate::exact::term::Term;
use crate::functions::Func;
use crate::mesh::{Domain, Mesh};
use crate::parser::{BinOp, Expr};
use crate::system::values_of;

type P3 = [f64; 3];

/// 順に試す精度（ビット）
const BITS: [usize; 4] = [96, 384, 1536, 6144];
/// 足りない線を探す升の数（1 辺）
const CELLS: usize = 48;

const CHECKED: &str = "（f64 では値が飽和・あふれる所があるので、桁を増やして確かめた線）";
const UNSURE: &str = "（値が飽和・あふれる所があり、そこの形は数値では決められません）";

/// l − r の符号を求める道具
struct Signs {
    left: Term,
    right: Term,
    vars: Vec<String>,
    /// f64 の l − r と、|l| + |r|
    diff: Program,
    size: Program,
    /// 高い精度の計算に使ってよい時間の区切り
    job: crate::timing::Job,
}

impl Signs {
    fn new(sides: &[Expr; 2], vars: &[&str], params: &Params) -> Option<Signs> {
        let [l, r] = sides;
        let defs = crate::expand::current_defs();
        let (left, right) = crate::exact::with_work_limit(20_000, || {
            let mut c = crate::exact::convert::Converter::new(&defs, params);
            let bound = || vars.iter().map(|v| (v.to_string(), Term::Sym(v.to_string()))).collect::<Vec<_>>();
            Some((c.term_with(bound(), l).ok()?, c.term_with(bound(), r).ok()?))
        })
        .0?;
        let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
        let abs = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
        Some(Signs {
            left,
            right,
            vars: vars.iter().map(|v| v.to_string()).collect(),
            diff: Program::compile_with(&bin(BinOp::Sub, l.clone(), r.clone()), vars, params).ok()?,
            size: Program::compile_with(&bin(BinOp::Add, abs(l), abs(r)), vars, params).ok()?,
            job: crate::timing::job(),
        })
    }

    /// 点ごとの符号（±1）。決められなければ 0
    fn at(&self, pts: &[P3]) -> Vec<i8> {
        let (d, s) = (values_of(&self.diff)(pts), values_of(&self.size)(pts));
        pts.iter()
            .zip(d.iter().zip(&s))
            .map(|(p, (d, s))| if d.is_finite() && s.is_finite() && d.abs() > 1e-9 * s { if *d < 0.0 { -1 } else { 1 } } else { self.careful(*p) })
            .collect()
    }

    fn careful(&self, p: P3) -> i8 {
        for (k, bits) in BITS.into_iter().enumerate() {
            // 1536・6144 ビットの対数は 1 点に何十 ms もかかる。持ち時間を過ぎたら、残りの点は低い精度だけで見る（決まらない所は 0 で、「決められません」と書く）
            if k > 1 && self.job.out_of_time() {
                return 0;
            }
            let values: Option<Vec<(String, Ball)>> =
                self.vars.iter().zip(p).map(|(v, x)| Some((v.clone(), Ball::rat(&crate::exact::num::rat_of_literal(x)?, bits + 32)))).collect();
            let Some(values) = values else { return 0 };
            let Some((a, b)) = ball::with_values(values, || Some((ball::eval(&self.left, bits).ok()?, ball::eval(&self.right, bits).ok()?))) else { continue };
            if !a.is_real() || !b.is_real() {
                return 0;
            }
            let d = ball::add(&a, &ball::neg(&b));
            if !d.contains_zero() {
                return if d.re.sign() == dashu::base::Sign::Negative { -1 } else { 1 };
            }
        }
        0
    }
}

/// 桁の足りない所がありそうな式か: 飽和・あふれのある関数を使うなめらかな式で、`pts` のうち 3 つ以上で値がちょうど 0 か ∞
fn suspicious(prog: &Program, sides: &[Expr; 2], params: &Params, pts: &[P3]) -> bool {
    if !sides.iter().any(|s| crate::injective::saturates(s, params)) || sides.iter().any(crate::crease_regions::has_crease) || prog.branch_sites() > 0 {
        return false;
    }
    values_of(prog)(pts).iter().filter(|v| **v == 0.0 || !v.is_finite()).count() >= 3
}

/// 線分の両側の点（法線の向きに `e` だけ離れた所）
fn both_sides(a: P3, b: P3, e: f64) -> [P3; 2] {
    let (d, len) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-300));
    [e, -e].map(|s| [0.5 * (a[0] + b[0]) - s * d[1] / len, 0.5 * (a[1] + b[1]) + s * d[0] / len, 0.0])
}

/// 2D の曲線 `line`（2 点と NaN の組の列。格子 `n`）を確かめて直す。確かめたら、説明に足す文
pub(crate) fn mend_2d(prog: &Program, sides: &[Expr; 2], vars: &[&str], params: &Params, dom: Domain, n: usize, refine: bool, line: &mut Vec<f32>) -> Option<&'static str> {
    let k = 21;
    let at = |a: usize, i: usize, s: f64| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * (i as f64 + s) / k as f64;
    let pts: Vec<P3> = (0..k * k).map(|i| [at(0, i % k, 0.37), at(1, i / k, 0.61), 0.0]).collect();
    if !suspicious(prog, sides, params, &pts) {
        return None;
    }
    // 桁を増やしても点での値が無い式（定義域の外で ∞ になるだけ）は、今までの線のまま
    let signs = Signs::new(sides, vars, params)?;
    let bad: Vec<P3> = pts.iter().zip(values_of(prog)(&pts)).filter(|(_, v)| *v == 0.0 || !v.is_finite()).map(|(p, _)| *p).collect();
    if bad.iter().step_by((bad.len() / 5).max(1)).all(|p| signs.careful(*p) == 0) {
        return (!line.is_empty() && bad.iter().zip(values_of(prog)(&bad)).any(|(_, v)| v == 0.0)).then_some(UNSURE);
    }
    let h = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min);
    let mut unsure = false;
    // 今ある線: 両側の符号が違うものだけ
    // 桁を増やした計算は重いので、続きの 2 マスの線分は 1 回で決める
    let segs: Vec<[f32; 9]> = crate::system::segments(line);
    let mut place: std::collections::BTreeMap<[i64; 2], usize> = Default::default();
    let mut around: Vec<P3> = Vec::new();
    let own: Vec<usize> = segs
        .iter()
        .map(|s| {
            let (a, b) = (crate::origin::abs3(&s[..3]), crate::origin::abs3(&s[3..6]));
            *place.entry([0, 1].map(|c| ((0.5 * (a[c] + b[c]) - dom.lo[c]) / (2.0 * h)).floor() as i64)).or_insert_with(|| {
                around.extend(both_sides(a, b, 0.3 * h));
                around.len() / 2 - 1
            })
        })
        .collect();
    let found = signs.at(&around);
    let mut out: Vec<f32> = Vec::new();
    for (s, v) in segs.iter().zip(own.iter().map(|&k| &found[2 * k..2 * k + 2])) {
        unsure |= v[0] == 0 || v[1] == 0;
        if v[0] * v[1] < 0 {
            out.extend(s);
        }
    }
    // 動かしている間は、嘘の線を捨てるだけ
    if !refine {
        *line = out;
        return Some(UNSURE);
    }
    // 足りない線: 粗い升の角の符号から
    let m = CELLS + 1;
    let step = [0, 1].map(|a| (dom.hi[a] - dom.lo[a]) / CELLS as f64);
    let node = |k: usize| [dom.lo[0] + step[0] * (k % m) as f64, dom.lo[1] + step[1] * (k / m) as f64, 0.0];
    // 角がちょうど線の上に乗る（x = y の対角線）と符号が決まらないので、少しずらす
    let off = [0.0131 * step[0], 0.0077 * step[1]];
    let nodes: Vec<P3> = (0..m * m).map(node).map(|p| [(p[0] + off[0]).min(dom.hi[0]), (p[1] + off[1]).min(dom.hi[1]), 0.0]).collect();
    // 1 つおきの角で符号がそろっている所（まわりも）は、間の角も同じとみなす
    let half = CELLS / 2;
    let coarse: Vec<usize> = (0..(half + 1) * (half + 1)).map(|k| 2 * (k / (half + 1)) * m + 2 * (k % (half + 1))).collect();
    let first = signs.at(&coarse.iter().map(|&k| nodes[k]).collect::<Vec<_>>());
    let mut sign = vec![0i8; m * m];
    let mut rest: Vec<usize> = Vec::new();
    for k in 0..m * m {
        let (i, j) = (k % m, k / m);
        if i % 2 == 0 && j % 2 == 0 {
            sign[k] = first[j / 2 * (half + 1) + i / 2];
            continue;
        }
        let near = |t: usize| (t / 2).saturating_sub(1)..=(t.div_ceil(2) + 1).min(half);
        let mut ring = near(j).flat_map(|b| near(i).map(move |a| b * (half + 1) + a)).map(|q| first[q]);
        let s = ring.next().unwrap_or(0);
        if s != 0 && ring.all(|t| t == s) {
            sign[k] = s;
        } else {
            rest.push(k);
        }
    }
    for (&k, s) in rest.iter().zip(signs.at(&rest.iter().map(|&k| nodes[k]).collect::<Vec<_>>())) {
        sign[k] = s;
    }
    unsure |= sign.iter().filter(|s| **s == 0).count() * 50 > sign.len();
    let mut have = vec![false; CELLS * CELLS];
    let cell_of = |p: P3| {
        let c = [0, 1].map(|a| (((p[a] - off[a] - dom.lo[a]) / step[a]).max(0.0) as usize).min(CELLS - 1));
        c[1] * CELLS + c[0]
    };
    for s in out.chunks_exact(9) {
        have[cell_of(crate::origin::abs3(&s[..3]))] = true;
        have[cell_of(crate::origin::abs3(&s[3..6]))] = true;
    }
    let mut cuts: std::collections::BTreeMap<(usize, usize), P3> = Default::default();
    let mut cross = |a: usize, b: usize| -> P3 {
        *cuts.entry((a.min(b), a.max(b))).or_insert_with(|| {
            let (mut p, mut q) = (nodes[a], nodes[b]);
            for _ in 0..14 {
                let mid = [0, 1, 2].map(|c| 0.5 * (p[c] + q[c]));
                match signs.at(&[mid])[0] {
                    0 => return mid,
                    s if s == sign[a] => p = mid,
                    _ => q = mid,
                }
            }
            [0, 1, 2].map(|c| 0.5 * (p[c] + q[c]))
        })
    };
    for c in (0..CELLS * CELLS).filter(|&c| !have[c]) {
        let k = c / CELLS * m + c % CELLS;
        let ring = [k, k + 1, k + m + 1, k + m];
        if ring.iter().any(|&k| sign[k] == 0) {
            continue;
        }
        let ends: Vec<P3> = (0..4).filter(|&e| sign[ring[e]] != sign[ring[(e + 1) % 4]]).map(|e| (ring[e], ring[(e + 1) % 4])).map(|(a, b)| cross(a, b)).collect();
        for pair in ends.chunks_exact(2) {
            let s = crate::origin::seg2([pair[0][0], pair[0][1]], [pair[1][0], pair[1][1]]);
            if s[..3] != s[3..6] {
                out.extend(s);
            }
        }
    }
    *line = out;
    Some(if unsure { UNSURE } else { CHECKED })
}

/// 3D の面から、両側の符号が同じ三角形（飽和した所の縁の嘘の面）を捨てる。升ごとに 1 枚で決める。確かめたら、説明に足す文
pub(crate) fn mend_3d(prog: &Program, sides: &[Expr; 2], vars: &[&str], params: &Params, dom: Domain, pts: &[P3], mesh: &mut Mesh) -> Option<&'static str> {
    const BLOCKS: f64 = 24.0;
    if mesh.indices.is_empty() || !suspicious(prog, sides, params, pts) {
        return None;
    }
    let signs = Signs::new(sides, vars, params)?;
    let size = [0, 1, 2].map(|c| (dom.hi[c] - dom.lo[c]) / BLOCKS);
    let e = 0.1 * size.iter().copied().fold(f64::INFINITY, f64::min);
    let corner = |k: u32| crate::origin::abs3(&mesh.positions[3 * k as usize..3 * k as usize + 3]);
    let mut seen: std::collections::BTreeMap<[i32; 3], bool> = Default::default();
    let mut kept = Vec::with_capacity(mesh.indices.len());
    for t in mesh.indices.chunks_exact(3) {
        let (a, b, c) = (corner(t[0]), corner(t[1]), corner(t[2]));
        let mid = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
        let key = [0, 1, 2].map(|k| ((mid[k] - dom.lo[k]) / size[k]).floor() as i32);
        let good = *seen.entry(key).or_insert_with(|| {
            let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
            let w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let len = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt().max(1e-300);
            let s = signs.at(&[e, -e].map(|s| [0, 1, 2].map(|k| mid[k] + s * w[k] / len)));
            s[0] * s[1] < 0
        });
        if good {
            kept.extend_from_slice(t);
        }
    }
    let changed = kept.len() != mesh.indices.len();
    if changed {
        *mesh = if kept.is_empty() { Mesh::default() } else { Mesh { indices: kept, lod_mesh: None, lod: Vec::new(), ..std::mem::take(mesh) } };
    }
    // 平らな所の中の面は探していない
    Some(UNSURE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOM: Domain = Domain { lo: [-5.0; 3], hi: [5.0; 3] };

    fn curve(l: &str, r: &str) -> (Vec<f32>, Option<&'static str>) {
        let s = [crate::parser::parse(l).unwrap(), crate::parser::parse(r).unwrap()];
        let vars = ["x", "y", "z"];
        let f = Expr::Bin(BinOp::Sub, Box::new(s[0].clone()), Box::new(s[1].clone()));
        let p = Program::compile(&f, &vars).unwrap();
        let mut line = crate::mesh::implicit_curve_2d(&p, DOM, 320).positions;
        let note = mend_2d(&p, &s, &vars, &Params::new(), DOM, 320, true, &mut line);
        (line, note)
    }

    fn off(line: &[f32], f: impl Fn(f64, f64) -> f64) -> f64 {
        line.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| f(p[0] as f64, p[1] as f64).abs()).fold(0.0, f64::max)
    }

    #[test]
    fn false_lines_go_and_hidden_lines_come() {
        // 積はいつも 1 より小さい
        let (line, note) = curve("tanh(50x)tanh(50y)", "1");
        assert!(line.is_empty() && note == Some(CHECKED), "{} {note:?}", line.len());
        // 指数関数の和があふれる所の中の円: e^(x²+y²) (1 + e^(−x²−y²)) = e^(16) + 1
        let (line, _) = curve("e^(60(x^2+y^2))+1", "e^(960)+1");
        assert!(!line.is_empty() && off(&line, |x, y| x.hypot(y) - 4.0) < 0.01);
        // tanh が 1 に貼り付いた所の中の直線 x = y（片方の係数が 2 なので外せない形）
        let (line, _) = curve("tanh(20x)+tanh(20y)^3", "tanh(20y)+tanh(20x)^3");
        assert!(crate::system::curve_length(&line) > 14.0, "{}", crate::system::curve_length(&line));
    }

    #[test]
    fn plain_rows_stay() {
        for (l, r) in [("tanh(x)", "y^2"), ("e^x+e^y", "5"), ("x^2+y^2", "1"), ("tanh(x)tanh(y)", "0.5")] {
            assert_eq!(curve(l, r).1, None, "{l}={r}");
        }
    }
}
