//! 割る側が詰まった商 ℝ/ℚ・ℝ/(ℤ+√2ℤ)（文書 27 の NQ5）と、実数の生成元の並びが作る群の計算（`numbers/scaled.rs`・`lines/steps.rs` も使う）。
//!
//! - **詰まるかは、式の形で決める**: 数を「有理数 × （根号・π の積）」の和に分ける（[`monomials`]）。$1,\sqrt2,\sqrt3,\sqrt6,\dots$ は有理数の上で 1 次独立で、
//!   π は代数的な数の上で超越的なので、この形だけでできた数なら、有理数の比か・整数の係数で書けるかが正確に決まる。ほかの形（sin 1・log 2）が
//!   混ざって決められないときは、断定しない（[`Line::Unknown`]・`None`）
//! - 詰まった商には、基本の領域も貼った形も無い。数直線の上に類を 2 つ、違う色で出し、▶ で分母・係数の上限を増やす

use super::*;
use crate::exact::algebraic::QRad;
use crate::exact::num::exact_root;
use crate::views::numbers::grow::{self, Grown};

/// 係数の上限を増やして点を探すときの、調べる組の数（それでも足りなければ、そこまでの上限にする）
const LOOPS: usize = 2_000_000;

// ---------------------------------------------------------------------------
// 形で決める計算
// ---------------------------------------------------------------------------

/// 積に開いた和（積は因子の並び）。大きすぎれば `None`
fn expanded(t: &Term) -> Option<Vec<Vec<Term>>> {
    Some(match t {
        Term::Add(v) => v.iter().map(expanded).collect::<Option<Vec<_>>>()?.concat(),
        Term::Mul(v) => {
            let mut out: Vec<Vec<Term>> = vec![Vec::new()];
            for f in v {
                let parts = expanded(f)?;
                if out.len() * parts.len() > 256 {
                    return None;
                }
                out = out.iter().flat_map(|a| parts.iter().map(move |b| [a.as_slice(), b.as_slice()].concat())).collect();
            }
            out
        }
        t => vec![vec![t.clone()]],
    })
}

/// 有理数の係数と、文字の部分（1・√n・π・√n·π・…）の和。同じ部分は 1 つにまとめる
fn monomials(t: &Term) -> Vec<(Term, Rat)> {
    let mut out: Vec<(Term, Rat)> = Vec::new();
    let mut put = |key: Term, c: Rat| match out.iter_mut().find(|m| m.0 == key) {
        Some(m) => m.1 = &m.1 + &c,
        None => out.push((key, c)),
    };
    for product in expanded(t).unwrap_or_else(|| vec![vec![t.clone()]]) {
        let mut roots = QRad::rational(Rat::ONE);
        let mut rest = vec![Term::one()];
        for f in product {
            match of_term(&f) {
                Some(q) => roots = roots.mul(&q),
                None => rest.push(f),
            }
        }
        let sum = match roots.to_term() {
            Term::Add(v) => v,
            t => vec![t],
        };
        for part in sum {
            let (c, root) = split_coeff(&part);
            put(mul([vec![root], rest.clone()].concat()), c);
        }
    }
    out.retain(|m| m.1 != Rat::ZERO);
    out
}

/// 文字の部分が全部、有理数の上で 1 次独立と分かっている形（√n と、π か e の一方のべきとの積）か
fn independent<'a>(keys: impl Iterator<Item = &'a Term>) -> bool {
    let mut letter: Option<Atom> = None;
    let mut known = |f: &Term| {
        let atom = match f {
            Term::Atom(a @ (Atom::Pi | Atom::E)) => a,
            Term::Pow(b, e) => match (&**b, &**e) {
                (Term::Atom(a @ (Atom::Pi | Atom::E)), Term::Num(n)) if *n.denominator() == Nat::ONE => a,
                _ => return of_term(f).is_some(),
            },
            _ => return of_term(f).is_some(),
        };
        // π と e のあいだの関係は、分かっていない
        letter.get_or_insert_with(|| atom.clone()) == atom
    };
    keys.into_iter().all(|k| match k {
        Term::Mul(v) => v.iter().all(&mut known),
        k => known(k),
    })
}

/// 有理数でない根 $n^{p/q}$（有理数の足し算・掛け算が付いてもよい）
fn proper_root(m: &[(Term, Rat)]) -> bool {
    let mut roots = m.iter().filter(|(k, _)| !k.is_one());
    let (Some((Term::Pow(b, e), _)), None) = (roots.next(), roots.next()) else { return false };
    let (Term::Num(b), Term::Num(e)) = (&**b, &**e) else { return false };
    let (Some(n), Ok(q)) = (crate::exact::num::as_int(b), usize::try_from(e.denominator())) else { return false };
    q > 1 && n > Int::ONE && exact_root(&n, q).is_none()
}

/// 有理数ならその値、有理数でなければ `Some(None)`。式の形から決められなければ `None`
pub(in crate::views) fn ratio(t: &Term) -> Option<Option<Rat>> {
    let m = monomials(t);
    match m.as_slice() {
        [] => Some(Some(Rat::ZERO)),
        [(k, c)] if k.is_one() => Some(Some(c.clone())),
        _ if independent(m.iter().map(|m| &m.0)) || proper_root(&m) => Some(None),
        _ => None,
    }
}

/// 実数の生成元の並びが作る群
#[derive(Debug, Clone)]
pub(in crate::views) enum Line {
    /// 0 だけ
    Zero,
    /// 正の数 1 つの整数倍
    Step(Term),
    /// どんな区間にも入る（2 つ以上の、有理数の上で 1 次独立な生成元）
    Dense(Vec<Term>),
    /// 詰まっているかを、式の形から決められない
    Unknown(Vec<Term>),
}

/// 文字の部分をそろえた係数の表
fn table(list: &[Term]) -> (Vec<Term>, Vec<Vec<Rat>>) {
    let rows: Vec<Vec<(Term, Rat)>> = list.iter().map(monomials).collect();
    let mut keys: Vec<Term> = Vec::new();
    for (k, _) in rows.iter().flatten() {
        if !keys.contains(k) {
            keys.push(k.clone());
        }
    }
    let of = |r: &Vec<(Term, Rat)>| keys.iter().map(|k| r.iter().find(|m| m.0 == *k).map_or(Rat::ZERO, |m| m.1.clone())).collect();
    let table = rows.iter().map(of).collect();
    (keys, table)
}

/// 群を、基底にする
pub(in crate::views) fn reduce(gens: &[Term]) -> Line {
    let gens: Vec<Term> = gens.iter().filter(|g| !zero(g)).cloned().collect();
    if gens.is_empty() {
        return Line::Zero;
    }
    let (keys, rows) = table(&gens);
    // 整数の行にそろえて、行の足し引きで段の形に（互除法）
    let den = rows.iter().flatten().fold(Int::ONE, |l, q| crate::exact::num::lcm(&l, &Int::from(q.denominator().clone())));
    let mut m: Vec<Vec<Int>> = rows.iter().map(|r| r.iter().map(|q| q.numerator() * (&den / Int::from(q.denominator().clone()))).collect()).collect();
    let mut rank = 0;
    for c in 0..keys.len() {
        loop {
            let least = (rank..m.len()).filter(|&r| m[r][c] != Int::ZERO).min_by_key(|&r| if m[r][c] < Int::ZERO { -&m[r][c] } else { m[r][c].clone() });
            let Some(least) = least else { break };
            m.swap(rank, least);
            let top = m[rank].clone();
            let mut done = true;
            for row in m.iter_mut().skip(rank + 1) {
                let n = &row[c] / &top[c];
                row.iter_mut().zip(&top).for_each(|(x, y)| *x = &*x - &n * y);
                done &= row[c] == Int::ZERO;
            }
            if done {
                rank += 1;
                break;
            }
        }
    }
    let den = Nat::try_from(den).unwrap_or(Nat::ONE);
    let term = |r: &Vec<Int>| add(r.iter().zip(&keys).map(|(n, k)| mul(vec![Term::Num(Rat::from_parts(n.clone(), den.clone())), k.clone()])).collect());
    if rank == 1 {
        let l = term(&m[0]);
        return Line::Step(if negative(&l) { neg(l) } else { l });
    }
    // 1 次独立なら、書いた生成元のまま（係数の上限の意味が、書いたとおりになる）
    let basis = if rank == gens.len() { gens } else { m[..rank].iter().map(term).collect() };
    let sure = independent(keys.iter()) || basis.iter().skip(1).any(|g| matches!(ratio(&div(g.clone(), basis[0].clone())), Some(None)));
    if sure { Line::Dense(basis) } else { Line::Unknown(basis) }
}

/// d が、（形の上で 1 次独立な）生成元の整数の係数の和か。`Some(Some(係数))`・`Some(None)`（入らない）・`None`（決められない）
pub(in crate::views) fn member(gens: &[Term], d: &Term) -> Option<Option<Vec<Int>>> {
    let list: Vec<Term> = gens.iter().chain([d]).cloned().collect();
    let (keys, rows) = table(&list);
    let n = gens.len();
    // 文字の部分ごとの方程式 Σ c_i g_i = d を、掃き出す
    let mut m: Vec<Vec<Rat>> = (0..keys.len()).map(|k| rows.iter().map(|r| r[k].clone()).collect()).collect();
    let mut rank = 0;
    for c in 0..n {
        let Some(p) = (rank..m.len()).find(|&r| m[r][c] != Rat::ZERO) else { return None };
        m.swap(rank, p);
        let top = m[rank].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != rank && row[c] != Rat::ZERO {
                let k = &row[c] / &top[c];
                row.iter_mut().zip(&top).for_each(|(x, y)| *x = &*x - &k * y);
            }
        }
        rank += 1;
    }
    let solved = m[rank..].iter().all(|r| r[n] == Rat::ZERO);
    let whole = |r: usize| {
        let q = &m[r][n] / &m[r][r];
        (*q.denominator() == Nat::ONE).then(|| q.numerator().clone())
    };
    // 係数が見つかれば、独立かどうかによらず等しい
    if let (true, Some(c)) = (solved, (0..n).map(whole).collect::<Option<Vec<_>>>()) {
        return Some(Some(c));
    }
    let sure = independent(keys.iter()) || (n == 1 && ratio(&div(d.clone(), gens[0].clone())).is_some());
    sure.then_some(None)
}

/// 有理数の並びを、1 つの単位の整数倍に: （整数, 単位）
pub(in crate::views) fn common(list: &[Rat]) -> Option<(Vec<i128>, Rat)> {
    let (n, d) = over_one(list)?;
    let g = n.iter().fold(0, |g, v| lattice::gcd_ext(g, *v).0).max(1);
    Some((n.iter().map(|v| v / g).collect(), Rat::from_parts(Int::from(g), Nat::try_from(d).ok()?)))
}

// ---------------------------------------------------------------------------
// `numbers/scaled.rs`・`lines/steps.rs` に貸す道具
// ---------------------------------------------------------------------------

/// 式の文の値（組なら成分ごと。実部と虚部）と、小数で代えたものがあるか
pub(in crate::views) fn read_values(row: &Row, text: &str, what: &str) -> Result<(Vec<(Term, Term)>, bool), String> {
    values(row, text, what)
}

pub(in crate::views) fn near(t: &Term) -> f64 {
    float(t)
}

pub(in crate::views) fn vanishes(t: &Term) -> bool {
    zero(t)
}

pub(in crate::views) fn shown(t: &Term) -> String {
    roots(&term_text(t, false))
}

pub(in crate::views) fn readable(text: &str) -> String {
    // 角括弧は @gauss(…) と渡ってくる
    let square = |t: String| t.find("@gauss(").and_then(|k| Some((k, k + 6 + crate::views::set_of_sets::matching(&t[k + 6..])?))).map_or(t.clone(), |(k, e)| format!("{}[{}]{}", &t[..k], &t[k + 7..e], &t[e + 1..]));
    square(roots(&pretty(text)))
}

/// 数の書き方をそろえる: `√(2)`・`2^(1/2)` → `√2`、`(√2+(1/2))` → `√2+1/2`
fn roots(text: &str) -> String {
    let mut out = text.to_string();
    // 和の中の分数の括弧
    for at in out.match_indices("+(").map(|m| m.0).collect::<Vec<_>>().into_iter().rev() {
        let inside: String = out[at + 2..].chars().take_while(|c| c.is_ascii_digit() || *c == '/').collect();
        let end = at + 2 + inside.len();
        if inside.contains('/') && out[end..].starts_with(')') && !out[end + 1..].starts_with(|c: char| c == '^' || c.is_alphanumeric()) {
            out = format!("{}+{inside}{}", &out[..at], &out[end + 1..]);
        }
    }
    if let Some(inner) = unwrapped(&out).filter(|t| t.contains('+') && !t.contains(',')) {
        out = inner.to_string();
    }
    while let Some(at) = out.find("^(1/2)") {
        let from = out[..at].rfind(|c: char| !c.is_ascii_digit()).map_or(0, |k| k + out[k..].chars().next().map_or(1, char::len_utf8));
        if from == at {
            return out;
        }
        out = format!("{}√{}{}", &out[..from], &out[from..at], &out[at + "^(1/2)".len()..]);
    }
    let mut from = 0;
    while let Some(at) = out[from..].find("√(").map(|k| k + from) {
        let digits = out[at + "√(".len()..].bytes().take_while(u8::is_ascii_digit).count();
        let end = at + "√(".len() + digits;
        if digits > 0 && out[end..].starts_with(')') {
            out = format!("{}√{}{}", &out[..at], &out[at + "√(".len()..end], &out[end + 1..]);
        }
        from = at + "√".len();
    }
    // 根号だけ・組の成分だけの括弧: (1/2, ((√3)/2)) → (1/2, √3/2)
    for _ in 0..2 {
        let c: Vec<char> = out.chars().collect();
        let mut keep = vec![true; c.len()];
        for k in 0..c.len() {
            let Some(end) = (k + 1..c.len()).find(|&j| !(c[j].is_ascii_digit() || matches!(c[j], '√' | '/'))) else { continue };
            let inside = &c[k + 1..end];
            if c[k] != '(' || c[end] != ')' || !inside.contains(&'√') {
                continue;
            }
            let (before, after) = (k.checked_sub(1).map(|j| c[j]), c.get(end + 1));
            let part = before.is_some_and(|b| matches!(b, '(' | ' ' | ',')) && after.is_some_and(|a| matches!(a, ')' | ','));
            if part || (!inside.contains(&'/') && !before.is_some_and(char::is_alphanumeric)) {
                (keep[k], keep[end]) = (false, false);
            }
        }
        out = c.iter().zip(keep).filter(|p| p.1).map(|p| p.0).collect();
    }
    out
}

/// 平面の生成元の並び（すべて 0 でない）
pub(in crate::views) enum Plane {
    /// 1 方向だけ（向き・その向きの群）
    Row([Term; 2], Line),
    /// 格子（基底 2 本）
    Lattice([Term; 2], [Term; 2]),
    /// 離れた点にならない（詰まっているか決められなければ偽）
    Crowded(Vec<[Term; 2]>, bool),
}

pub(in crate::views) fn plane(gens: &[[Term; 2]]) -> Result<Plane, String> {
    let a = &gens[0];
    let along = usize::from(zero(&a[0]));
    let Some(b) = gens.iter().find(|v| !zero(&cross(a, *v))) else {
        let ratios: Vec<Term> = gens.iter().map(|v| div(v[along].clone(), a[along].clone())).collect();
        return Ok(Plane::Row(a.clone(), reduce(&ratios)));
    };
    if gens.len() == 2 {
        return Ok(Plane::Lattice(a.clone(), b.clone()));
    }
    let d = cross(a, b);
    let coords: Vec<Option<Option<Rat>>> = gens.iter().flat_map(|v| [div(cross(v, b), d.clone()), div(cross(a, v), d.clone())]).map(|c| ratio(&c)).collect();
    if coords.iter().all(|c| matches!(c, Some(Some(_)))) {
        let list: Vec<Vec<Term>> = gens.iter().map(|v| v.to_vec()).collect();
        let basis = plane_basis(&list, "", false)?;
        let [p, q] = basis.as_slice() else { return Err("格子の基底を決められません".into()) };
        return Ok(Plane::Lattice([p[0].clone(), p[1].clone()], [q[0].clone(), q[1].clone()]));
    }
    Ok(Plane::Crowded(gens.to_vec(), coords.contains(&Some(None))))
}

/// 平面の格子（1 本なら点の列）の、表示範囲の中の点（詰まりすぎなら `None`）と、隣の点までのおよその間隔
pub(in crate::views) fn lattice_points(row: &Row, basis: &[V2], at: V2) -> (Option<Vec<V2>>, f64) {
    let terms = basis.iter().map(|v| v.iter().map(|x| whole_term(*x)).collect()).collect();
    let g = Quot { label: String::new(), axes: vec![Axis::Real; 2], complex: false, basis: terms, near: basis.to_vec(), int: Vec::new(), rough: false };
    let gap = if g.torus() { g.area().sqrt() } else { g.around() };
    (translates(row, &g, at), gap)
}

/// p − at が、格子の点か
pub(in crate::views) fn on_lattice(basis: &[[Term; 2]], d: &[Term; 2]) -> bool {
    let terms = basis.iter().map(|v| v.to_vec()).collect();
    let near = basis.iter().map(|v| [float(&v[0]), float(&v[1])]).collect();
    let g = Quot { label: String::new(), axes: vec![Axis::Real; 2], complex: false, basis: terms, near, int: Vec::new(), rough: false };
    g.same(d, &[Term::zero(), Term::zero()])
}

/// 平面の格子の点の座標（基底の何倍か）を、x, y の式の文にしたもの（`A=ℤ+iℤ` を条件で書いた集合にする）
pub(in crate::views) fn lattice_condition(a: &[Term; 2], b: &[Term; 2], at: &[Term; 2]) -> String {
    let t = |t: &Term| crate::exact::latex::to_engine(t);
    let d = t(&cross(a, b));
    let (x, y) = (format!("(x-({}))", t(&at[0])), format!("(y-({}))", t(&at[1])));
    format!("((({x}*{}-{y}*{})/{d})∈ℤ)∧((({y}*{}-{x}*{})/{d})∈ℤ)", t(&b[1]), t(&b[0]), t(&a[0]), t(&a[1]))
}

// ---------------------------------------------------------------------------
// 上限を増やしながら集める点
// ---------------------------------------------------------------------------

/// 数直線の範囲 [lo, hi] の、at + scale·p/q（上限は分母 q）。`upto` が無ければ、点が `enough` 個になるまで。1 画素に 4 個より多くは集めない
pub(in crate::views) fn rational_coset(at: f64, scale: f64, (lo, hi): (f64, f64), px: f64, upto: Option<i64>, enough: usize) -> (i64, Vec<(i64, f64)>) {
    let most = ((hi - lo) / (0.25 * px)).max(64.0) as usize;
    let ends = [(lo - at) / scale, (hi - at) / scale];
    let (a, b) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
    let mut out = Vec::new();
    let mut q = 0;
    while upto.map_or(out.len() < enough, |n| q < n) && (q == 0 || out.len() <= most) {
        q += 1;
        let d = q as f64;
        for p in ((a * d - 1e-9).ceil() as i64)..=((b * d + 1e-9).floor() as i64) {
            if lattice::gcd_ext(i128::from(p), i128::from(q)).0 == 1 {
                out.push((q, at + scale * (p as f64 / d)));
            }
        }
        // 点がほとんど無い（深く拡大した）とき
        if q as usize > LOOPS {
            break;
        }
    }
    (q, out)
}

/// at + Σ c_i g_i（上限は |c_i| の最大）で、範囲の中の点。範囲は座標ごと（数直線なら y は 0 だけ）。`upto`・`enough` は [`rational_coset`] と同じ
pub(in crate::views) fn combinations(at: V2, gens: &[V2], range: [(f64, f64); 2], px: f64, upto: Option<i64>, enough: usize) -> (i64, Vec<(i64, V2)>) {
    let wide = |r: (f64, f64)| ((r.1 - r.0) / px).max(1.0);
    let most = (4.0 * wide(range[0]) * wide(range[1])).clamp(64.0, 1e6) as usize;
    let mut out: Vec<(i64, V2)> = Vec::new();
    let (first, rest) = (gens[0], &gens[1..]);
    let (mut n, mut loops) = (0i64, 0usize);
    let inside = |p: &V2| (0..2).all(|k| p[k] >= range[k].0 - 1e-9 && p[k] <= range[k].1 + 1e-9);
    out.extend(Some((1, at)).filter(|p| inside(&p.1)));
    while upto.map_or(out.len() < enough, |u| n < u) && out.len() <= most && loops < LOOPS {
        n += 1;
        // 後ろの生成元の係数の組を全部。大きさの最大が n の組では、初めの係数も全部、ほかは ±n だけ
        let width = 2 * n + 1;
        for code in 0..(width as i128).pow(rest.len() as u32) {
            let (mut c, mut base, mut top) = (code, at, 0);
            for g in rest {
                let k = (c % width as i128) as i64 - n;
                c /= width as i128;
                top = top.max(k.abs());
                base = [base[0] + k as f64 * g[0], base[1] + k as f64 * g[1]];
            }
            loops += 1;
            let mut put = |k: i64| {
                let p = [base[0] + k as f64 * first[0], base[1] + k as f64 * first[1]];
                if inside(&p) {
                    out.push((n, p));
                }
            };
            if top < n {
                put(-n);
                put(n);
            } else {
                // 範囲に入る係数だけ
                let axis = usize::from(first[0].abs() < first[1].abs());
                let ends = [range[axis].0, range[axis].1].map(|v| (v - base[axis]) / first[axis]);
                let (a, b) = (ends[0].min(ends[1]) - 1e-9, ends[0].max(ends[1]) + 1e-9);
                (a.ceil().max(-n as f64) as i64..=b.floor().min(n as f64) as i64).for_each(put);
            }
        }
    }
    (n.max(1), out)
}

// ---------------------------------------------------------------------------
// 詰まった商の行
// ---------------------------------------------------------------------------

/// 割る側
enum Side {
    /// aℚ（a ≠ 0）。a が有理数なら ℚ と同じ集合なので、a = 1 にそろえる
    Rational(Term),
    Gens(Vec<Term>),
}

impl Side {
    /// ℝ を割る、詰まった群か
    fn read(row: &Row, w: &Written) -> Option<Result<Side, String>> {
        let [Factor { left, right: Some(right) }] = w.factors.as_slice() else { return None };
        if left != &['ℝ'] {
            return None;
        }
        let mut text = right.as_str();
        while let Some(inner) = unwrapped(text) {
            text = inner;
        }
        let mut r = Reader { row, complex: false, rough: false };
        // aℚ（文書 27 の NQ6）
        if let Some(front) = text.strip_suffix('ℚ').map(|t| t.trim().trim_end_matches(['*', '·']).trim()).filter(|t| !t.contains(['ℝ', 'ℤ', 'ℚ', 'ℂ', 'ℕ', '×', '⟨'])) {
            if front.is_empty() {
                return Some(Ok(Side::Rational(Term::one())));
            }
            let v = r.vector(front).ok().filter(|v| v.len() == 1 && !r.rough)?.remove(0);
            return Some(match ratio(&v) {
                Some(Some(q)) if q == Rat::ZERO => Err(format!("{} は 0 だけの集合 {{0}} なので、割っても何も重なりません（ℝ のまま）。0 でない数を掛けてください", pretty(text))),
                Some(Some(_)) => Ok(Side::Rational(Term::one())),
                _ => Ok(Side::Rational(v)),
            });
        }
        let block = r.group(text).ok().filter(|b| b.size == 1 && !r.rough && b.list.len() > 1)?;
        match reduce(&block.list.into_iter().map(|mut v| v.remove(0)).collect::<Vec<_>>()) {
            Line::Dense(g) => Some(Ok(Side::Gens(g))),
            _ => None,
        }
    }

    /// 差 d が割る側に入るか（決められなければ `None`）
    fn has(&self, d: &Term) -> Option<bool> {
        match self {
            Side::Rational(a) => ratio(&div(d.clone(), a.clone())).map(|r| r.is_some()),
            Side::Gens(g) => member(g, d).map(|c| c.is_some()),
        }
    }

    /// 0 と違う類の代表: aℚ なら a√2、生成元があれば 1 つ目の半分（1 次独立なので、整数の係数では書けない）
    fn other(&self) -> Term {
        match self {
            Side::Rational(a) => mul(vec![a.clone(), crate::exact::term::pow(Term::int(2), Term::rat(1, 2))]),
            Side::Gens(g) => mul(vec![Term::rat(1, 2), g[0].clone()]),
        }
    }

    fn unit(&self) -> &'static str {
        if matches!(self, Side::Rational(_)) { "分母" } else { "係数の大きさ" }
    }
}

/// 割る側が詰まった商の行・その類の行（ほかの行は `None`。今までの道へ）
pub(super) fn row(row: &Row, line: &super::Line) -> Option<Result<Scene, String>> {
    match line {
        super::Line::Space(Quotient::Group(w)) => Side::read(row, w).map(|side| space(row, w, &side?)),
        super::Line::Class(list) => {
            let [(_, Quotient::Group(w)), more @ ..] = list.as_slice() else { return None };
            let side = match Side::read(row, w)? {
                Ok(side) => side,
                Err(e) => return Some(Err(e)),
            };
            let same = more.iter().all(|(_, q)| matches!(q, Quotient::Group(v) if v.factors == w.factors));
            let texts: Vec<&str> = list.iter().map(|c| c.0.as_str()).collect();
            Some(if same { class(row, w, &side, &texts) } else { Err("違う商の類どうしは比べられません。下付きを同じ商にしてください".into()) })
        }
        _ => None,
    }
}

fn point(row: &Row, text: &str) -> Result<(Term, bool), String> {
    let (v, rough) = values(row, text, "類の点")?;
    match v.as_slice() {
        [(re, im)] if zero(im) => Ok((re.clone(), rough)),
        _ => Err("類の点は、実数 1 つで書いてください".into()),
    }
}

fn space(row: &Row, w: &Written, side: &Side) -> Result<Scene, String> {
    let label = readable(&w.text);
    let mut s = Scene::new(format!("{label}（割る側が詰まっている商）"));
    if !row.draw {
        return Ok(s);
    }
    let name = |t: &Term, dec: bool| format!("[{}]", roots(&term_text(t, dec)));
    let mut classes = vec![(Term::zero(), name(&Term::zero(), false))];
    let mut second = Some(side.other());
    if let Some(text) = row.settings.text("a").map(str::trim).filter(|t| !t.is_empty()) {
        match point(row, text) {
            Ok((a, rough)) => match side.has(&a).filter(|_| !rough) {
                Some(true) => s.note(format!("点 a = {} は [0] と同じ類です", roots(&term_text(&a, decimal(row, text))))),
                Some(false) => second = Some(a),
                None => s.note(format!("点 a = {} が [0] と同じ類かは、式の形からは判定できません", term_text(&a, decimal(row, text)))),
            },
            Err(e) => s.note(format!("点 a: {e}")),
        }
    }
    classes.extend(second.map(|t| (t.clone(), name(&t, false))));
    draw(row, &mut s, side, &classes);
    let right = label.split_once('/').map_or("割る側", |p| p.1);
    s.note(format!("割る側 {right} が数直線に詰まっているので、どんなに短い区間にも、どの類の点も入っています。類の点を 1 つずつ選んだ区間（基本の領域）も、それを貼った形もありません"));
    Ok(s)
}

fn class(row: &Row, w: &Written, side: &Side, texts: &[&str]) -> Result<Scene, String> {
    let label = readable(&w.text);
    let dec = texts.iter().any(|t| decimal(row, t));
    let points = texts.iter().map(|t| point(row, t)).collect::<Result<Vec<_>, _>>()?;
    let rough = points.iter().any(|p| p.1);
    let name = |t: &Term| format!("[{}]", roots(&term_text(t, dec)));
    let mut classes: Vec<(Term, String)> = points.iter().map(|(p, _)| (p.clone(), name(p))).collect();
    let kind = match classes.as_slice() {
        [(p, a), (q, b)] => match side.has(&sub(p.clone(), q.clone())).filter(|_| !rough) {
            Some(true) => {
                let kind = format!("同じ類（{a} = {b}。差が割る側に入る）");
                classes.truncate(1);
                kind
            }
            Some(false) => format!("違う類（{a} ≠ {b}。差が割る側に入らない）"),
            None => format!("{a} と {b} が同じ類かは、式の形からは判定できません"),
        },
        _ => format!("{} の類（{label} の点。数直線に詰まっている）", classes[0].1),
    };
    let mut s = Scene::new(kind);
    if row.draw {
        draw(row, &mut s, side, &classes);
    }
    Ok(s)
}

/// 類の点を、数直線の上に（類ごとに違う色）
fn draw(row: &Row, s: &mut Scene, side: &Side, classes: &[(Term, String)]) {
    let (px, _) = pixel(row);
    let v = &row.view;
    let (lo, hi) = (v[0], v[1]);
    let q = row.settings.number("q", 0.0);
    let mut upto = (q >= 1.0).then_some(q as i64);
    let enough = ((hi - lo) / (10.0 * px)).clamp(24.0, 400.0) as usize;
    let mut list = Vec::new();
    for (k, (p, name)) in classes.iter().enumerate() {
        let at = float(p);
        let (n, points) = match side {
            Side::Rational(a) => rational_coset(at, float(a), (lo, hi), px, upto, enough),
            Side::Gens(g) => {
                let gens: Vec<V2> = g.iter().map(|g| [float(g), 0.0]).collect();
                let (n, points) = combinations([at, 0.0], &gens, [(lo, hi), (0.0, 0.0)], px, upto, enough);
                (n, points.into_iter().map(|(n, p)| (n, p[0])).collect())
            }
        };
        // 2 つ目の類も、1 つ目と同じ上限まで
        upto = Some(n);
        let points = points.into_iter().map(|(n, x)| (n, row.place(&[x, 0.0, 0.0]))).collect();
        // どちらも同じ大きさの小さい印（結果の役目の点は、数が多くても大きいまま）
        list.push(Grown { layer: Layer { tone: k as u8, name: if classes.len() > 1 { name.clone() } else { String::new() }, ..Default::default() }, points });
    }
    let n = upto.unwrap_or(1);
    let line: Vec<P3> = [lo, hi].iter().map(|x| row.place(&[*x, 0.0, 0.0])).collect();
    s.line(Layer::new(Role::Faint, &line).named("閉包"));
    let added = match side {
        Side::Rational(a) if !a.is_one() => format!("代表に足す数 {}·p/q の分母 q が", roots(&term_text(a, false))),
        _ => format!("代表に足す数の{}", side.unit()),
    };
    s.note(format!("描いたのは、{added} {n} まで"));
    grow::finish(s, list, n, side.unit(), true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::term::pow;

    fn root(n: i64) -> Term {
        pow(Term::int(n), Term::rat(1, 2))
    }

    #[test]
    fn ratios_are_decided_from_the_form() {
        let pi = Term::Atom(Atom::Pi);
        assert_eq!(ratio(&div(root(8), root(2))), Some(Some(Rat::from(2))));
        assert_eq!(ratio(&root(6)), Some(None));
        assert_eq!(ratio(&add(vec![pi.clone(), root(2)])), Some(None));
        assert_eq!(ratio(&mul(vec![pi.clone(), root(2)])), Some(None));
        assert_eq!(ratio(&pow(Term::int(2), Term::rat(1, 3))), Some(None));
        assert_eq!(ratio(&add(vec![pi, Term::Atom(Atom::E)])), None);
        assert_eq!(ratio(&Term::Fn(crate::functions::Func::Sin, vec![Term::one()])), None);
    }

    #[test]
    fn roots_are_easy_to_read() {
        assert_eq!(roots("ℤ+√(2)ℤ"), "ℤ+√2ℤ");
        assert_eq!(roots("[1/3+12^(1/2)]"), "[1/3+√12]");
        assert_eq!(roots("√(a+1)·√(3)"), "√(a+1)·√3");
        assert_eq!(roots("x^(1/2)"), "x^(1/2)");
        assert_eq!(roots("(2^(1/2)+(1/2))"), "√2+1/2");
        assert_eq!(roots("(1, 0)ℤ+(1/2, ((√3)/2))ℤ"), "(1, 0)ℤ+(1/2, √3/2)ℤ");
    }

    #[test]
    fn groups_on_the_line() {
        let step = |g: &[Term]| match reduce(g) {
            Line::Step(t) => t,
            l => panic!("{l:?}"),
        };
        assert_eq!(step(&[Term::rat(1, 2), Term::rat(1, 3)]), Term::rat(1, 6));
        assert_eq!(step(&[Term::int(-4), Term::int(6)]), Term::int(2));
        assert_eq!(float(&step(&[root(8), root(18)])), 2f64.sqrt());
        assert!(matches!(reduce(&[Term::one(), root(2)]), Line::Dense(g) if g.len() == 2));
        // 1 + √2 は、1 と √2 で書ける
        assert!(matches!(reduce(&[Term::one(), root(2), add(vec![Term::one(), root(2)])]), Line::Dense(g) if g.len() == 2));
        assert!(matches!(reduce(&[Term::zero()]), Line::Zero));
    }

    #[test]
    fn members_have_whole_coefficients() {
        let g = [Term::one(), root(2)];
        let v = |a: Term, b: Term| add(vec![a, mul(vec![b, root(2)])]);
        assert_eq!(member(&g, &v(Term::int(3), Term::int(-2))), Some(Some(vec![Int::from(3), Int::from(-2)])));
        assert_eq!(member(&g, &v(Term::int(3), Term::rat(1, 2))), Some(None));
        assert_eq!(member(&g, &root(3)), Some(None));
        assert_eq!(member(&g, &Term::Fn(crate::functions::Func::Sin, vec![Term::one()])), None);
    }
}
