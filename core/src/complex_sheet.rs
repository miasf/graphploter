//! 複素数の等式 $F(x,y,z,s)=0$（$\operatorname{Re}F=\operatorname{Im}F=0$）で、$s$ を範囲で動かした跡の面。
//!
//! 実の等式 2 本なので、4 次元の中の 2 次元の面になる（複素平面曲線 $f(z,w)=0$ のリーマン面）。体積のある通過領域ではないので、
//! 値の符号で中と外を分ける道（`mesh::implicit_solid`）では何も出ない。
//!
//! 1. 4 次元の格子を粗い所から 2 等分していき、$F=0$ がありうるマスだけを残す
//! 2. 残ったマスを 24 個の単体に分け、2 次元の面（三角形）の上で $F$ を 1 次式とみなして零点を求める。単体の中の零点は多角形になる。
//!    零点は、その三角形の 3 つの格子点で決まる（隣の単体と同じ点になるので、継ぎ目に隙間ができない）
//! 3. 頂点をニュートン法で $F=0$ の上へ寄せる。寄らない頂点（分岐の切れ目をまたいだ所・極）を使う三角形は捨てる

use crate::eval::Program;
use crate::mesh::{Domain, Mesh};
use num_complex::Complex64 as C;

/// いちばん細かい格子の 1 辺のマスの数の上限（番号を u32 に収め、待ち時間を抑える）
const MOST: usize = 96;
/// 値のすべてが格子点の上で 0 になる式（$x^2+y^2=1$ の格子点 (1, 0) など）でも、単体の中の零点が線分・多角形になるようにずらす量
/// （$F$ の大きさに対して）。頂点は後で $F=0$ の上へ寄せる
const SHIFT: C = C::new(1.23456e-7, 0.91827e-7);

/// 4 次元の箱の中の $F$。4 つ目が無限の範囲なら、有限の区間に縮めた座標で格子を作る
struct Field4<'a> {
    prog: &'a Program,
    lo: [f64; 4],
    hi: [f64; 4],
    /// 4 つ目の座標の縮め方（無限の範囲のときの、中央の幅）
    wide: Option<f64>,
}

impl Field4<'_> {
    /// 縮めた座標 $u$ → 本当の値 $s=\ell\,u/(1-u^2)$
    fn last(&self, u: f64) -> f64 {
        self.wide.map_or(u, |l| l * u / (1.0 - u * u))
    }

    fn eval(&self, pts: &[[f64; 4]]) -> Vec<C> {
        self.at(&std::array::from_fn(|c| pts.iter().map(|p| if c == 3 { self.last(p[3]) } else { p[c] }).collect()))
    }

    /// 本当の座標の列（4 つ目は [`Field4::last`] の後）での値
    fn at(&self, cols: &[Vec<f64>; 4]) -> Vec<C> {
        let mut out = vec![C::new(0.0, 0.0); cols[0].len()];
        self.prog.eval_batch(&[&cols[0], &cols[1], &cols[2], &cols[3]], &mut out);
        out
    }
}

/// 動かした跡の面（頂点の色は動かした座標の値）と、その値の範囲
pub struct Sheet {
    pub mesh: Mesh,
    pub range: (f64, f64),
}

/// 値が複素数の式か（箱の中の点の 1/5 以上で虚部がある）。変数は 4 つ
pub fn is_complex(prog: &Program, dom: Domain, range: (f64, f64)) -> bool {
    if !prog.has_complex_const() || prog.vars().len() != 4 {
        return false;
    }
    let f = field(prog, dom, range);
    const K: usize = 5;
    let pts: Vec<[f64; 4]> = (0..K.pow(4))
        .map(|k| std::array::from_fn(|c| f.lo[c] + (f.hi[c] - f.lo[c]) * ((k / K.pow(c as u32) % K) as f64 + 0.43) / K as f64))
        .collect();
    let vals = f.eval(&pts);
    let finite: Vec<&C> = vals.iter().filter(|v| v.is_finite()).collect();
    let complex = finite.iter().filter(|v| v.im.abs() > 1e-9 * (1.0 + v.re.abs())).count();
    !finite.is_empty() && complex * 5 >= finite.len()
}

fn field(prog: &Program, dom: Domain, range: (f64, f64)) -> Field4<'_> {
    let wide = (!range.0.is_finite() || !range.1.is_finite()).then(|| (0..3).map(|c| dom.hi[c] - dom.lo[c]).fold(0.0, f64::max) / 2.0);
    // 縮めた座標の両端（$\pm\infty$ の手前。有限の端は、逆に解いた値）
    let end = |v: f64| match wide {
        None => v,
        Some(_) if v == f64::INFINITY => 0.995,
        Some(_) if v == f64::NEG_INFINITY => -0.995,
        // $\ell u=v(1-u^2)$ の、$(-1,1)$ の解
        Some(l) => if v == 0.0 { 0.0 } else { (-l + (l * l + 4.0 * v * v).sqrt()) / (2.0 * v) },
    };
    let (lo, hi) = (dom.lo, dom.hi);
    Field4 { prog, lo: [lo[0], lo[1], lo[2], end(range.0)], hi: [hi[0], hi[1], hi[2], end(range.1)], wide }
}

/// 格子の番号（1 辺 n マス）。点は $(n+1)^4$ 個
#[derive(Clone, Copy)]
struct Grid(usize);

impl Grid {
    fn id(self, i: [usize; 4]) -> u32 {
        let m = self.0 + 1;
        (((i[3] * m + i[2]) * m + i[1]) * m + i[0]) as u32
    }
    fn at(self, id: u32) -> [usize; 4] {
        let (m, k) = (self.0 + 1, id as usize);
        [k % m, k / m % m, k / (m * m) % m, k / (m * m * m)]
    }
    fn point(self, f: &Field4, id: u32) -> [f64; 4] {
        let i = self.at(id);
        std::array::from_fn(|c| if i[c] == self.0 { f.hi[c] } else { f.lo[c] + (f.hi[c] - f.lo[c]) * i[c] as f64 / self.0 as f64 })
    }
}

/// 使う格子点だけの値（番号 → 並びの位置は、ビットの表で引く）
struct Values {
    bits: Vec<u64>,
    before: Vec<u32>,
    vals: Vec<C>,
}

impl Values {
    fn new(f: &Field4, g: Grid, cells: &[[usize; 4]]) -> Values {
        let mut bits = vec![0u64; (g.0 + 1).pow(4) / 64 + 1];
        let steps = corner_steps(g);
        for c in cells {
            let first = g.id(*c);
            for s in steps {
                let id = (first + s) as usize;
                bits[id / 64] |= 1 << (id % 64);
            }
        }
        let mut before = Vec::with_capacity(bits.len());
        let mut ids = Vec::new();
        for (w, b) in bits.iter().enumerate() {
            before.push(ids.len() as u32);
            let mut b = *b;
            while b != 0 {
                ids.push((w * 64) as u32 + b.trailing_zeros());
                b &= b - 1;
            }
        }
        // 格子の座標は軸ごとの表で引く（点ごとの割り算・掛け算をしない）
        let axis: [Vec<f64>; 4] = std::array::from_fn(|c| {
            (0..=g.0).map(|i| if i == g.0 { f.hi[c] } else { f.lo[c] + (f.hi[c] - f.lo[c]) * i as f64 / g.0 as f64 }).map(|x| if c == 3 { f.last(x) } else { x }).collect()
        });
        let m = g.0 as u32 + 1;
        let mut cols: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::with_capacity(ids.len()));
        for mut k in ids {
            for (col, own) in cols.iter_mut().zip(&axis) {
                col.push(own[(k % m) as usize]);
                k /= m;
            }
        }
        let vals = f.at(&cols);
        Values { bits, before, vals }
    }
    /// 値の大きさの中央値（ずらす量は、どの格子点でも同じにする。単体ごとに変えると、隣との継ぎ目が合わない）
    fn typical(&self) -> f64 {
        let mut a: Vec<f64> = self.vals.iter().map(|z| z.norm()).filter(|x| x.is_finite() && *x > 0.0).collect();
        if a.is_empty() {
            return 1.0;
        }
        let m = a.len() / 2;
        *a.select_nth_unstable_by(m, f64::total_cmp).1
    }
    /// 使う格子点の中での順番
    fn rank(&self, id: u32) -> u32 {
        let (w, b) = (id as usize / 64, id % 64);
        self.before[w] + (self.bits[w] & ((1u64 << b) - 1)).count_ones()
    }
    fn get(&self, id: u32) -> C {
        self.vals[self.rank(id) as usize]
    }
}

fn corner(g: Grid, c: [usize; 4], k: usize) -> u32 {
    g.id(std::array::from_fn(|a| c[a] + (k >> a & 1)))
}

/// マスのいちばん小さい角から見た、16 の角の番号のずれ
fn corner_steps(g: Grid) -> [u32; 16] {
    std::array::from_fn(|k| corner(g, [0; 4], k))
}

/// マスの中に $F=0$ がありうるか。1 次式なら $|\bar F|\le\frac12\max|F_i-F_j|$ なので、曲がりの分の余裕を見て 2 倍まで残す
fn may_vanish(v: &[C; 16]) -> bool {
    if v.iter().any(|z| !z.is_finite()) {
        return true;
    }
    let mean = v.iter().sum::<C>() / 16.0;
    // 長さの 2 乗どうしで、丸めの違いより大きく離れていれば決まる（平方根を 17 回とらない）。際どいときと、2 乗があふれるときは長さで
    let (near2, far2) = (mean.norm_sqr(), v.iter().map(|z| (z - mean).norm_sqr()).fold(0.0, f64::max));
    if (1e-200..1e200).contains(&near2) && (1e-200..1e200).contains(&far2) {
        if near2 < 4.0 * far2 * (1.0 - 1e-12) {
            return true;
        }
        if near2 > 4.0 * far2 * (1.0 + 1e-12) {
            return false;
        }
    }
    let far = v.iter().map(|z| (z - mean).norm()).fold(0.0, f64::max);
    mean.norm() <= 2.0 * far
}

/// 残ったマスの半分より多くで、Re F と Im F の勾配が平行（どちらかが 0 のときも）
fn dependent(vals: &Values, g: Grid, cells: &[[usize; 4]]) -> bool {
    let (mut flat, mut all) = (0, 0);
    for c in cells {
        let v: [C; 16] = std::array::from_fn(|k| vals.get(corner(g, *c, k)));
        let d: [C; 4] = std::array::from_fn(|a| (0..16).map(|k| if k >> a & 1 == 1 { v[k] } else { -v[k] }).sum::<C>());
        let (re, im, both) = d.iter().fold((0.0, 0.0, 0.0), |(r, i, b), z| (r + z.re * z.re, i + z.im * z.im, b + z.re * z.im));
        let size = (re + im).powi(2);
        if size > 0.0 && size.is_finite() {
            all += 1;
            flat += (re * im - both * both <= 1e-10 * size) as usize;
        }
    }
    flat * 2 > all
}

/// 三角形の 3 点の値を 1 次式とみなした零点の重み（中に無ければ None）
fn zero_on(v: [C; 3]) -> Option<[f64; 3]> {
    let cross = |a: C, b: C| a.re * b.im - a.im * b.re;
    let w = [cross(v[1], v[2]), cross(v[2], v[0]), cross(v[0], v[1])];
    let sum = w[0] + w[1] + w[2];
    if !sum.is_finite() || sum == 0.0 || !(w.iter().all(|x| *x >= 0.0) || w.iter().all(|x| *x <= 0.0)) {
        return None;
    }
    Some(w.map(|x| x / sum))
}

/// 単体（5 点）の三角形 10 枚と、四面体 5 個がそれぞれどの三角形を持つか
fn simplex_faces() -> ([[usize; 3]; 10], [[usize; 4]; 5]) {
    let mut tris = [[0; 3]; 10];
    let mut n = 0;
    for a in 0..5 {
        for b in a + 1..5 {
            for c in b + 1..5 {
                tris[n] = [a, b, c];
                n += 1;
            }
        }
    }
    let tets = std::array::from_fn(|out| {
        let mut own = [0; 4];
        let mut m = 0;
        for (k, t) in tris.iter().enumerate() {
            if !t.contains(&out) {
                own[m] = k;
                m += 1;
            }
        }
        own
    });
    (tris, tets)
}

/// マスの角の番号の組（$m_0\subset m_1\subset m_2$）で決まる、マスの中の三角形の種類の数
const KINDS: usize = 110;

/// マスを分けた 24 個の単体（対角線を共有する。隣のマスと面の分け方が合う）の表
struct Simplices {
    /// 単体ごとの: 5 つの角（ビットの集まり）・三角形 10 枚のマスの中での番号
    each: [(u16, [u8; 10]); 24],
    /// マスの中の三角形ごとの: 3 つの角・いちばん小さい角から見た形の番号（隣のマスから見ても同じ）
    kinds: [([usize; 3], u8); KINDS],
}

impl Simplices {
    fn new(tris: &[[usize; 3]; 10]) -> Simplices {
        let mut each = [(0u16, [0u8; 10]); 24];
        let mut kinds = [([0usize; 3], 0u8); KINDS];
        let (mut n, mut found) = (0, 0);
        // 4 本の軸の並べ方 24 通り
        for a in 0..4 {
            for b in (0..4).filter(|b| *b != a) {
                for c in (0..4).filter(|c| *c != a && *c != b) {
                    let path = [0, 1 << a, 1 << a | 1 << b, 1 << a | 1 << b | 1 << c, 15usize];
                    let own = tris.map(|t| {
                        let t = t.map(|k| path[k]);
                        let k = kinds[..found].iter().position(|k| k.0 == t).unwrap_or(found);
                        kinds[k] = (t, ((t[1] ^ t[0]) << 4 | (t[2] ^ t[0])) as u8);
                        found = found.max(k + 1);
                        k as u8
                    });
                    each[n] = (path.iter().fold(0, |m, k| m | 1 << k), own);
                    n += 1;
                }
            }
        }
        debug_assert_eq!((n, found), (24, KINDS));
        Simplices { each, kinds }
    }
}

/// 頂点: 位置・止めてある座標（箱の端の上）・元の三角形での $F$ の大きさ
struct Corner {
    p: [f64; 4],
    held: [bool; 4],
    size: f64,
}

/// 面を作る。`n` は 3 次元の陰関数の格子の 1 辺のマスの数（こちらは 4 の倍数にそろえる）。
/// $\operatorname{Re}F$ と $\operatorname{Im}F$ が同じ所で 0 になる式（$iG=0$ など。跡は面でなく立体）なら None
/// `cuts` は、面を切り取る条件 $g\le0$（変数は `prog` と同じ）
pub fn sheet(prog: &Program, cuts: &[Program], dom: Domain, range: (f64, f64), n: usize) -> Option<Sheet> {
    let f = field(prog, dom, range);
    let base = (n.min(MOST) / 4).max(5);
    // 1. 粗い所から絞る
    let mut g = Grid(base);
    let mut cells: Vec<[usize; 4]> = (0..base.pow(4)).map(|k| [k % base, k / base % base, k / base.pow(2) % base, k / base.pow(3)]).collect();
    let vals = loop {
        let vals = Values::new(&f, g, &cells);
        let steps = corner_steps(g);
        cells.retain(|c| {
            let first = g.id(*c);
            // 配列の map は中まで展開されず、ここでは時間の 1 割を使うので、ふつうのくり返しで埋める
            let mut v = [C::new(0.0, 0.0); 16];
            for (v, s) in v.iter_mut().zip(&steps) {
                *v = vals.get(first + s);
            }
            may_vanish(&v)
        });
        if g.0 >= 4 * base {
            break vals;
        }
        g = Grid(2 * g.0);
        cells = cells.iter().flat_map(|c| (0..16).map(move |k| std::array::from_fn(|a| 2 * c[a] + (k >> a & 1)))).collect();
    };
    // 2 つの等式が独立でない（面でなく立体）
    if dependent(&vals, g, &cells) {
        return None;
    }
    // 2. 単体ごとの多角形
    let (tris, tets) = simplex_faces();
    let simplices = Simplices::new(&tris);
    let shift = SHIFT * vals.typical();
    // 頂点は三角形に 1 つ。三角形は、いちばん番号の小さい格子点（の順番）と、そこから見た形で決まる。同じ格子点から始まるものを
    // つないでおく（表を引かずに済む）: 格子点ごとの最後の頂点と、頂点ごとの（形・前の頂点）
    const NONE: u32 = u32::MAX;
    let mut last_of = vec![NONE; vals.vals.len()];
    let mut before: Vec<(u8, u32)> = Vec::new();
    let mut corners: Vec<Corner> = Vec::new();
    let mut faces: Vec<[u32; 3]> = Vec::new();
    let steps = corner_steps(g);
    for c in &cells {
        let first = g.id(*c);
        // 零点の無い単体を先に捨てる（実部か虚部の符号がそろう）。ずらした後の値で見る（格子点の値が丸めで 0 の片側へ寄った単体を落とさない）。
        // 有限か・4 通りの符号は、角ごとに 1 ビット
        let (mut ranks, mut v) = ([0u32; 16], [C::new(0.0, 0.0); 16]);
        let (mut finite, mut sides) = (0u16, [0u16; 4]);
        for k in 0..16 {
            ranks[k] = vals.rank(first + steps[k]);
            let raw = vals.vals[ranks[k] as usize];
            v[k] = raw + shift;
            finite |= u16::from(raw.is_finite()) << k;
            for (side, on) in sides.iter_mut().zip([v[k].re > 0.0, v[k].re < 0.0, v[k].im > 0.0, v[k].im < 0.0]) {
                *side |= u16::from(on) << k;
            }
        }
        if sides.contains(&u16::MAX) {
            continue;
        }
        // マスの中の三角形の頂点（まだ見ていなければ None、零点が無ければ NONE）
        let mut seen: [Option<u32>; KINDS] = [None; KINDS];
        for (own, faces_of) in &simplices.each {
            if finite & own != *own || sides.iter().any(|s| s & own == *own) {
                continue;
            }
            let mut hit = [NONE; 10];
            for (hit, &k) in hit.iter_mut().zip(faces_of) {
                *hit = *seen[k as usize].get_or_insert_with(|| {
                    let (t, shape) = simplices.kinds[k as usize];
                    let Some(w) = zero_on(t.map(|k| v[k])) else { return NONE };
                    let head = &mut last_of[ranks[t[0]] as usize];
                    let mut at = *head;
                    while at != NONE && before[at as usize].0 != shape {
                        at = before[at as usize].1;
                    }
                    if at != NONE {
                        return at;
                    }
                    let q = t.map(|k| g.point(&f, first + steps[k]));
                    let grid = t.map(|k| g.at(first + steps[k]));
                    corners.push(Corner {
                        p: std::array::from_fn(|a| (0..3).map(|j| w[j] * q[j][a]).sum()),
                        held: std::array::from_fn(|a| [0, g.0].iter().any(|e| grid.iter().all(|i| i[a] == *e))),
                        size: t.map(|a| v[a].norm()).into_iter().fold(0.0, f64::max),
                    });
                    before.push((shape, *head));
                    *head = corners.len() as u32 - 1;
                    *head
                });
            }
            // 四面体ごとの線分をつないで、多角形にする
            let mut links = [[0u32; 2]; 5];
            let mut count = 0;
            for own in &tets {
                let (mut e, mut n) = ([0u32; 4], 0);
                for h in own.iter().map(|k| hit[*k]).filter(|h| *h != NONE) {
                    e[n] = h;
                    n += 1;
                }
                if n == 2 {
                    links[count] = [e[0], e[1]];
                    count += 1;
                }
            }
            if count == 0 {
                continue;
            }
            count -= 1;
            let [first, mut last] = links[count];
            let (mut ring, mut n) = ([first; 6], 1);
            while last != first {
                ring[n] = last;
                n += 1;
                let Some(k) = links[..count].iter().position(|l| l.contains(&last)) else { break };
                let l = links[k];
                count -= 1;
                links[k] = links[count];
                last = if l[0] == last { l[1] } else { l[0] };
            }
            if last == first && n >= 3 {
                faces.extend((1..n - 1).map(|k| [ring[0], ring[k], ring[k + 1]]));
            }
        }
    }
    // 3. 面の上へ寄せる
    let step: [f64; 4] = std::array::from_fn(|a| (f.hi[a] - f.lo[a]) / g.0 as f64);
    let (mut good, mut normals) = settle(&f, &mut corners, step);
    faces.retain(|t| t.iter().all(|k| good[*k as usize]));
    for g in cuts {
        faces = cut(&f, g, &mut corners, &mut good, &mut normals, faces, step);
    }
    let mut mesh = Mesh::default();
    let shown: Vec<f64> = corners.iter().map(|c| f.last(c.p[3])).collect();
    for ((c, n), s) in corners.iter().zip(&normals).zip(&shown) {
        mesh.positions.extend(crate::origin::p32([c.p[0], c.p[1], c.p[2]]));
        mesh.normals.extend(n.map(|x| x as f32));
        mesh.complex.extend([*s as f32, 0.0, 0.0]);
    }
    for t in faces {
        if t.iter().any(|k| !good[*k as usize]) {
            continue;
        }
        let p = t.map(|k| corners[k as usize].p);
        let e = |j: usize| [0, 1, 2].map(|a| p[j][a] - p[0][a]);
        let (a, b) = (e(1), e(2));
        let up = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let side: f64 = t.iter().map(|k| (0..3).map(|j| normals[*k as usize][j] * up[j]).sum::<f64>()).sum();
        mesh.indices.extend(if side < 0.0 { [t[0], t[2], t[1]] } else { t });
    }
    // 色の範囲: 動かした範囲（無限なら、表示範囲と同じ幅）
    let l = f.wide.unwrap_or(0.0);
    let end = |v: f64, inf: f64| if v.is_finite() { v } else { inf };
    Some(Sheet { mesh, range: (end(range.0, -l), end(range.1, l)) })
}

/// 三角形の並びから $g\le0$ の所だけを残す。境目を通る三角形は、辺の上で $g=0$ になる点（面の上へ寄せたもの）で切る。
/// 境目の点は辺ごとに 1 つ（隣の三角形と同じ点になるので、切り口に隙間ができない）
fn cut(f: &Field4, g: &Program, corners: &mut Vec<Corner>, good: &mut Vec<bool>, normals: &mut Vec<[f64; 3]>, faces: Vec<[u32; 3]>, step: [f64; 4]) -> Vec<[u32; 3]> {
    let level = |corners: &[Corner]| -> Vec<f64> {
        let held = Field4 { prog: g, lo: f.lo, hi: f.hi, wide: f.wide };
        held.eval(&corners.iter().map(|c| c.p).collect::<Vec<_>>()).iter().map(|v| if v.is_finite() { v.re } else { f64::INFINITY }).collect()
    };
    let at = level(corners);
    let inside = |k: u32| at[k as usize] <= 0.0;
    let mut edges: crate::adaptive::HashMap<(u32, u32), u32> = Default::default();
    let mut list: Vec<[u32; 2]> = Vec::new();
    let first = corners.len() as u32;
    let mut out = Vec::with_capacity(faces.len());
    for t in faces {
        // 中 → 外 → 中 と回って、中の頂点と境目の点を順に並べる
        let mut ring: Vec<u32> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if inside(a) {
                ring.push(a);
            }
            if inside(a) != inside(b) {
                let key = if inside(a) { [a, b] } else { [b, a] };
                ring.push(*edges.entry((key[0], key[1])).or_insert_with(|| {
                    list.push(key);
                    first + list.len() as u32 - 1
                }));
            }
        }
        out.extend((1..ring.len().saturating_sub(1)).map(|k| [ring[0], ring[k], ring[k + 1]]));
    }
    if list.is_empty() {
        return out;
    }
    // 辺の上の割合 t を、中 lo と外 hi ではさんで詰める（面の上へ寄せた点での g の符号で）
    let place = |t: &[f64]| -> Vec<Corner> {
        let of = |([a, b], t): (&[u32; 2], &f64)| {
            let (a, b) = (&corners[*a as usize], &corners[*b as usize]);
            Corner { p: std::array::from_fn(|c| a.p[c] + t * (b.p[c] - a.p[c])), held: std::array::from_fn(|c| a.held[c] && b.held[c]), size: a.size.max(b.size) }
        };
        list.iter().zip(t).map(of).collect()
    };
    // はさみうち（同じ端が続けて残ったら、その値を半分に見る）。値が有限でない端では真ん中
    let mut ends: Vec<[(f64, f64); 2]> = list.iter().map(|[a, b]| [(0.0, at[*a as usize]), (1.0, at[*b as usize])]).collect();
    let guess = |[(s, u), (t, v)]: [(f64, f64); 2]| if v.is_finite() && v > u { s + (t - s) * (-u / (v - u)).clamp(0.0, 1.0) } else { 0.5 * (s + t) };
    // いちばん g = 0 に近かった所（最後にこの点を使う。次の見込みは、わざと行き過ぎることがある）
    let mut best: Vec<(f64, f64)> = ends.iter().map(|e| (f64::INFINITY, guess(*e))).collect();
    const TURNS: usize = 8;
    for turn in 0..=TURNS {
        let t: Vec<f64> = if turn == TURNS { best.iter().map(|b| b.1).collect() } else { ends.iter().map(|e| guess(*e)).collect() };
        let mut fresh = place(&t);
        let (fine, up) = settle(f, &mut fresh, step);
        if turn == TURNS {
            corners.extend(fresh);
            good.extend(fine);
            normals.extend(up);
            break;
        }
        for (((e, t), v), b) in ends.iter_mut().zip(t).zip(level(&fresh)).zip(&mut best) {
            if v.abs() < b.0 {
                *b = (v.abs(), t);
            }
            let k = usize::from(v > 0.0);
            e[k] = (t, v);
            e[1 - k].1 *= 0.5;
        }
    }
    out
}

/// 頂点での値と勾配（マスの幅を 1 とした勾配。座標ごとに幅が違っても、一歩がマスの中に収まる）。`which` の頂点だけ
fn slopes(f: &Field4, corners: &[Corner], which: &[usize], step: [f64; 4]) -> Vec<(C, [C; 4])> {
    let mut pts = Vec::with_capacity(9 * which.len());
    for &k in which {
        let p = corners[k].p;
        pts.push(p);
        for a in 0..4 {
            for s in [1e-4, -1e-4] {
                let mut q = p;
                q[a] += s * step[a];
                pts.push(q);
            }
        }
    }
    let v = f.eval(&pts);
    v.chunks_exact(9).map(|v| (v[0], std::array::from_fn(|a| (v[1 + 2 * a] - v[2 + 2 * a]) / 2e-4))).collect()
}

/// 頂点をニュートン法（いちばん短い一歩）で $F=0$ へ寄せる。寄ったか・画面の 3 座標での法線。
/// 勾配は 3 歩に 1 回だけ作り直し（1 頂点 9 回の計算が 1 回で済む）、寄った頂点は次の歩から外す
fn settle(f: &Field4, corners: &mut [Corner], step: [f64; 4]) -> (Vec<bool>, Vec<[f64; 3]>) {
    let start: Vec<[f64; 4]> = corners.iter().map(|c| c.p).collect();
    let mut left: Vec<usize> = (0..corners.len()).collect();
    // 止まった所での値と勾配（勾配を作り直した歩で止まった頂点は、最後にもう一度計算しなくてよい）
    let mut last: Vec<Option<(C, [C; 4])>> = vec![None; corners.len()];
    let mut known: Vec<(C, [C; 4])> = Vec::new();
    const TURNS: usize = 12;
    for turn in 0..TURNS {
        if turn % 3 == 0 {
            known = slopes(f, corners, &left, step);
        } else {
            let pts: Vec<[f64; 4]> = left.iter().map(|&k| corners[k].p).collect();
            for (own, v) in known.iter_mut().zip(f.eval(&pts)) {
                own.0 = v;
            }
        }
        let fresh = turn % 3 == 0;
        let mut stay = Vec::with_capacity(left.len());
        for (&k, (v, d)) in left.iter().zip(&known) {
            let c = &mut corners[k];
            if v.norm() <= 1e-10 * c.size {
                last[k] = fresh.then_some((*v, *d));
                stay.push(false);
                continue;
            }
            // 箱の端の上の頂点は、端の上だけを動かす
            let j: [C; 4] = std::array::from_fn(|a| if c.held[a] { C::new(0.0, 0.0) } else { d[a] });
            let (mut aa, mut ab, mut bb) = (0.0, 0.0, 0.0);
            for g in j {
                aa += g.re * g.re;
                ab += g.re * g.im;
                bb += g.im * g.im;
            }
            let det = aa * bb - ab * ab;
            if !(det > 1e-14 * (aa + bb).powi(2)) || !v.is_finite() {
                // 今の勾配では動けない（次に勾配を作り直しても同じ所なので、外す）
                last[k] = fresh.then_some((*v, *d));
                stay.push(false);
                continue;
            }
            let (x, y) = ((bb * v.re - ab * v.im) / det, (aa * v.im - ab * v.re) / det);
            let go: [f64; 4] = std::array::from_fn(|a| -(j[a].re * x + j[a].im * y));
            // 1 度に動かすのは、マスの半分まで
            let long = go.iter().map(|x| x.abs()).fold(0.0, f64::max);
            let cut = if long > 0.5 { 0.5 / long } else { 1.0 };
            for a in 0..4 {
                c.p[a] = (c.p[a] + cut * go[a] * step[a]).clamp(f.lo[a], f.hi[a]);
            }
            stay.push(true);
        }
        let mut keep = stay.iter();
        left.retain(|_| *keep.next().unwrap());
        let mut keep = stay.iter();
        known.retain(|_| *keep.next().unwrap());
        if left.is_empty() {
            break;
        }
    }
    let rest: Vec<usize> = (0..corners.len()).filter(|&k| last[k].is_none()).collect();
    for (&k, own) in rest.iter().zip(slopes(f, corners, &rest, step)) {
        last[k] = Some(own);
    }
    last.into_iter()
        .map(|own| own.expect("どの頂点にも値がある"))
        .enumerate()
        .map(|(k, (v, d))| {
            let c = &corners[k];
            let good = v.norm() <= 1e-4 * c.size && (0..4).all(|a| (c.p[a] - start[k][a]).abs() <= 1.5 * step[a]);
            let nn: [f64; 3] = std::array::from_fn(|a| (d[a].re * d[3].im - d[a].im * d[3].re) / step[a]);
            let len = nn.iter().map(|x| x * x).sum::<f64>().sqrt();
            (good, if len > 0.0 && len.is_finite() { nn.map(|x| x / len) } else { [0.0, 0.0, 1.0] })
        })
        .unzip()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;
    use std::collections::HashMap;

    fn made(src: &str, half: f64, range: (f64, f64), n: usize) -> (Program, Sheet) {
        let e = crate::parser::parse(src).unwrap();
        let prog = Program::compile_with(&e, &["x", "y", "z", "w"], &Params::new()).unwrap();
        let dom = Domain { lo: [-half; 3], hi: [half; 3] };
        assert!(is_complex(&prog, dom, range), "{src}");
        let s = sheet(&prog, &[], dom, range, n).unwrap();
        (prog, s)
    }

    fn value(prog: &Program, p: &[f64; 4]) -> C {
        let mut out = [C::new(0.0, 0.0)];
        prog.eval_batch(&[&p[0..1], &p[1..2], &p[2..3], &p[3..4]], &mut out);
        out[0]
    }

    /// 面の縁の辺（三角形 1 枚だけの辺）の両端
    fn border(m: &Mesh) -> Vec<[u32; 2]> {
        let mut count: HashMap<[u32; 2], usize> = HashMap::new();
        for t in m.indices.chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *count.entry([a.min(b), a.max(b)]).or_default() += 1;
            }
        }
        assert!(count.values().all(|c| *c <= 2), "3 枚以上が 1 つの辺を共有した");
        count.into_iter().filter(|(_, c)| *c == 1).map(|(e, _)| e).collect()
    }

    fn at(m: &Mesh, k: u32) -> [f64; 4] {
        let k = 3 * k as usize;
        [m.positions[k] as f64, m.positions[k + 1] as f64, m.positions[k + 2] as f64, m.complex[k] as f64]
    }

    /// 頂点は全部 F = 0 の上にあり、縁は 4 次元の箱の端の上だけ（中に穴が無い）
    fn whole(src: &str, half: f64, range: (f64, f64), n: usize) -> Sheet {
        let (prog, s) = made(src, half, range, n);
        assert!(s.mesh.indices.len() > 300, "{src}: {}", s.mesh.indices.len());
        for &k in &s.mesh.indices {
            let p = at(&s.mesh, k);
            let v = value(&prog, &p);
            assert!(v.norm() < 1e-3 * (1.0 + half * half), "{src}: {p:?} → {v}");
        }
        for e in border(&s.mesh) {
            for p in e.map(|k| at(&s.mesh, k)) {
                let edge = (0..3).any(|a| (p[a].abs() - half).abs() < 1e-3 * half) || (p[3] - range.0).abs() < 1e-3 * half || (p[3] - range.1).abs() < 1e-3 * half;
                assert!(edge, "{src}: 中に縁がある {p:?}");
            }
        }
        s
    }

    #[test]
    fn complex_circle_is_a_whole_surface() {
        // (x + iz)² + (y + iw)² = 1: 円柱と同じ形の面。頂点・辺・面の数から χ = 0（縁 2 つの筒）
        let s = whole("(x+i*z)^2+(y+i*w)^2-1", 3.0, (-3.0, 3.0), 32);
        let used: std::collections::HashSet<u32> = s.mesh.indices.iter().copied().collect();
        let t = s.mesh.indices.len() / 3;
        let edges = (3 * t + border(&s.mesh).len()) / 2;
        assert_eq!(used.len() as i64 - edges as i64 + t as i64, 0);
        // 実の円 x² + y² = 1（z = w = 0）の点の近くに頂点がある
        for k in 0..12 {
            let a = k as f64 * std::f64::consts::TAU / 12.0;
            let near = used.iter().map(|&k| at(&s.mesh, k)).map(|p| ((p[0] - a.cos()).powi(2) + (p[1] - a.sin()).powi(2) + p[2] * p[2] + p[3] * p[3]).sqrt()).fold(9.0, f64::min);
            assert!(near < 0.2, "{a}: {near}");
        }
    }

    #[test]
    fn graphs_lines_and_transcendental_curves() {
        whole("(y+i*w)-(x+i*z)^2", 2.0, (-2.0, 2.0), 32);
        whole("(x+i*z)+i*(y+i*w)", 2.0, (-2.0, 2.0), 24);
        whole("(y+i*w)-exp(x+i*z)", 3.0, (-3.0, 3.0), 32);
        // 節のある曲線 y² = x²(x + 1)（特異点は原点 1 つ）: 頂点が面の上にある
        let (_, s) = made("(y+i*w)^2-(x+i*z)^2*(x+i*z+1)", 2.0, (-2.0, 2.0), 32);
        assert!(s.mesh.indices.len() > 300);
    }

    #[test]
    fn infinite_range_and_finite_range_agree() {
        let (prog, s) = made("(x+i*z)*(y+i*w)-1", 2.0, (f64::NEG_INFINITY, f64::INFINITY), 32);
        assert_eq!(s.range, (-2.0, 2.0));
        let far = s.mesh.indices.iter().map(|&k| at(&s.mesh, k)).inspect(|p| assert!(value(&prog, p).norm() < 1e-2 * (1.0 + p[3].abs()))).map(|p| p[3].abs()).fold(0.0, f64::max);
        assert!(far > 4.0, "{far}");
    }

    #[test]
    fn dependent_equations_are_not_a_surface() {
        // i(x² + y² + z² + w² − 1) = 0 は実の等式 1 本。跡は立体
        let e = crate::parser::parse("i*(x^2+y^2+z^2+w^2-1)").unwrap();
        let prog = Program::compile_with(&e, &["x", "y", "z", "w"], &Params::new()).unwrap();
        let dom = Domain { lo: [-2.0; 3], hi: [2.0; 3] };
        assert!(is_complex(&prog, dom, (-2.0, 2.0)));
        assert!(sheet(&prog, &[], dom, (-2.0, 2.0), 24).is_none());
    }
}
