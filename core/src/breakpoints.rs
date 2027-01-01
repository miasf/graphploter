//! 被積分関数の、値が発散する・飛ぶ・折れる所（積分の区間を分ける点）を、式の形から探す
//! （計画 `docs/plan-stage2b-integrals.md` の 2.1。#110 #159 #109）。
//!
//! 適応型の積分は、誤差の大きい所だけを細かくするので、特異点や場合分けの境目に点が乗らないと気づかない
//! （$\int_0^1 |t - 1/4|^{-1/2} dt$ が 10% ずれる・幅 0.01 のパルスが 0 になる）。そこで、式の中の
//! 分母・負の累乗・ln・tan（発散する所）、√・絶対値・符号・場合分けの条件・min・max（折れる・飛ぶ所）、
//! floor・mod など（整数をまたぐ所）の「もとになる式」 g を集め、区間の中で g = 0 になる点を求める。
//! その点で区間を分けると、特異点・境目が小区間の端に来るので、端の扱い（`quad.rs` の端の検査）で正しく計算できる
//! （QUADPACK の QAGP と同じ考え方。分ける点を、利用者が書く代わりに式から見つける）

use crate::eval::{as_real, Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 区間を分ける点の数の上限
pub const MAX_POINTS: usize = 200;
/// 飛ぶ所だけの中身（⌊x²⌋）の 1 重の積分で、分ける点の上限（[`find_jumps`]）
pub const MAX_JUMPS: usize = 20_000;
/// 集める、もとになる式の数の上限（超えたら残りは集めない）
pub(crate) const MAX_PARTS: usize = 64;
/// 符号の変わり目を探すときの、区間の分け方の数
const SAMPLES: usize = 512;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    /// g = 0 で値が発散しうる（分母・負の累乗・ln・tan）
    Singular,
    /// g = 0 で折れる・飛ぶ（√・絶対値・符号・場合分けの条件・min・max）
    Jump,
    /// g が整数をまたぐ所で飛ぶ（floor・ceil・round（引数 + 1/2）・mod）
    Integer,
}

/// 見つけた点
pub struct Found {
    /// 区間の中（端は除く）の、分ける点（小さい順）
    pub points: Vec<f64>,
    /// 発散しうる点が多すぎて、全部は分けられない（tan t を長い区間で積分したなど）
    pub too_many_singular: bool,
    /// 飛ぶ・折れる所が [`MAX_POINTS`] を超えたので、`points` に入れていない（⌊x²⌋ を長い区間で積分した）
    pub dropped: bool,
}

/// 式 `e` から、区間を分ける点のもとになる式を集める（変数 `var` を使うものだけ）
pub(crate) fn collect(e: &Expr, var: &str, out: &mut Vec<(Expr, Kind)>) {
    if out.len() > MAX_PARTS {
        return;
    }
    let push = |g: Expr, k: Kind, out: &mut Vec<(Expr, Kind)>| {
        if g.uses_var(var) && !out.iter().any(|(h, j)| *j == k && *h == g) {
            out.push((g, k));
        }
    };
    match e {
        Expr::Bin(BinOp::Div, a, b) => {
            push((**b).clone(), Kind::Singular, out);
            collect(a, var, out);
            collect(b, var, out);
        }
        Expr::Bin(BinOp::Pow, a, c) => {
            match &**c {
                // 正の整数乗は、どこでも有限でなめらか
                Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0 => {}
                Expr::Num(n) if *n < 0.0 => push((**a).clone(), Kind::Singular, out),
                // 整数でない正の累乗（√ の形）・式の累乗は、底が 0 の所で折れる・定義の端になる
                _ if a.uses_var(var) => push((**a).clone(), if c.uses_var(var) { Kind::Singular } else { Kind::Jump }, out),
                _ => {}
            }
            collect(a, var, out);
            collect(c, var, out);
        }
        Expr::Bin(_, a, b) => {
            collect(a, var, out);
            collect(b, var, out);
        }
        Expr::Neg(a) => collect(a, var, out),
        Expr::Call(f, args) => {
            let arg = |k: usize| args.get(k).cloned().unwrap_or(Expr::Num(0.0));
            match f {
                Func::Ln | Func::Log10 => push(arg(0), Kind::Singular, out),
                Func::Tan | Func::Sec => push(Expr::Call(Func::Cos, vec![arg(0)]), Kind::Singular, out),
                Func::Cot | Func::Csc => push(Expr::Call(Func::Sin, vec![arg(0)]), Kind::Singular, out),
                Func::Sqrt | Func::Abs | Func::Sign | Func::Heaviside | Func::Dirac => push(arg(0), Kind::Jump, out),
                // n 乗根は中身が 0 の所で傾きが無限大（積分をそこで分ける）
                Func::Surd | Func::Cbrt => push(arg(0), Kind::Jump, out),
                Func::Floor | Func::Ceil | Func::PrimePi => push(arg(0), Kind::Integer, out),
                // 四捨五入は半整数で飛ぶ
                Func::Round => push(crate::diff::add(arg(0), Expr::Num(0.5)), Kind::Integer, out),
                Func::Mod if args.len() == 2 => push(Expr::Bin(BinOp::Div, Box::new(arg(0)), Box::new(arg(1))), Kind::Integer, out),
                Func::Min | Func::Max if args.len() <= 6 => {
                    for i in 0..args.len() {
                        for j in i + 1..args.len() {
                            push(Expr::Bin(BinOp::Sub, Box::new(arg(i)), Box::new(arg(j))), Kind::Jump, out);
                        }
                    }
                }
                Func::Piece => {
                    // [条件の数 k, 厳密の印, 余裕 m₁, …, m_k, 値] の並び。余裕 m = 0 の所が境目
                    let mut pos = 0;
                    while pos + 2 < args.len() {
                        let Expr::Num(k) = args[pos] else { break };
                        let k = k as usize;
                        for m in args.iter().skip(pos + 2).take(k) {
                            push(m.clone(), Kind::Jump, out);
                        }
                        pos += 3 + k;
                    }
                }
                _ => {}
            }
            for a in args {
                collect(a, var, out);
            }
        }
        Expr::Tuple(items) | Expr::List(items, ..) => {
            for a in items {
                collect(a, var, out);
            }
        }
        _ => {}
    }
}

/// 動く跳びを分ける点の上限（文書 22 の D7。小さい順に並べる式を入れ子の min・max で作るので、4 つまで）
pub const MAX_MOVING_JUMPS: usize = 4;
/// 並べる式の要らない分ける点（どれも数・1 つの山の中心と両側）の上限（山 3 つの中心と両側。#365）
pub const MAX_SPLIT_POINTS: usize = 9;

/// 座標を含む積分の、積分の変数 `var` の 1 次式で跳ぶ・折れる所（文書 22 の RC7・D7）。
/// 中身の sign・abs・heaviside の引数・min・max の引数どうしの差（#378）と、場合分けの条件の余裕 $g(t, x)$ のうち、$\partial_t g$ が $t$ を使わず、
/// 座標も使わない（数とパラメータだけで、今の値が 0 でない）もの。その根 $t_0(x) = -g(0, x) / \partial_t g$ を式で返す（見つけた順。重なりは除かない）。
/// floor・ceil・round・mod は整数ごとに跳ぶ（根が無数）ので入れない。√ の中身の 0 は定義の端なので入れない。
/// 入らない折れ目・跳びのある中身は [`needs_pointwise`]
pub fn linear_jump_roots(f: &Expr, var: &str, params: &Params) -> Vec<Expr> {
    jump_arguments(f, var).0.iter().filter_map(|g| linear_root(g, var, params)).collect()
}

/// 中身に、根を式で書いて分けられない折れ目・跳びがあるか（#378）: もとになる式が積分の変数の 1 次式でない
/// （$\mathbf 1_{[0,x]}(s^2)$・$\max(\sin s, 0)$）・整数ごとに跳ぶ（$\lfloor s\rfloor$）・1 次式の根が多すぎる。
/// そういう積分は、座標の値ごとに折れ目を探して積む（[`crate::pointwise::integral`]）
pub fn needs_pointwise(f: &Expr, var: &str, params: &Params) -> bool {
    let (gs, integer) = jump_arguments(f, var);
    let roots: Vec<Expr> = gs.iter().filter_map(|g| linear_root(g, var, params)).collect();
    let fixed = roots.iter().all(|r| {
        let mut used = Vec::new();
        r.collect_vars(&mut used);
        used.is_empty()
    });
    integer || roots.len() < gs.len() || roots.len() > if fixed { MAX_SPLIT_POINTS } else { MAX_MOVING_JUMPS }
}

/// 中身の折れる・跳ぶ所のもとになる式（sign・abs・heaviside の引数、min・max の引数どうしの差、場合分けの条件の余裕）と、
/// 整数ごとに跳ぶ関数（floor・ceil・round・mod）が積分の変数を使うか
fn jump_arguments(f: &Expr, var: &str) -> (Vec<Expr>, bool) {
    fn walk(e: &Expr, var: &str, out: &mut Vec<Expr>, integer: &mut bool) {
        if out.len() > MAX_PARTS {
            return;
        }
        let push = |g: &Expr, out: &mut Vec<Expr>| {
            if g.uses_var(var) && !out.contains(g) {
                out.push(g.clone());
            }
        };
        match e {
            Expr::Bin(_, a, b) => {
                walk(a, var, out, integer);
                walk(b, var, out, integer);
            }
            Expr::Neg(a) => walk(a, var, out, integer),
            Expr::Call(f, args) => {
                match f {
                    Func::Floor | Func::Ceil | Func::Round | Func::Mod => *integer |= args.iter().any(|a| a.uses_var(var)),
                    Func::Min | Func::Max => {
                        for (i, a) in args.iter().enumerate() {
                            for b in &args[i + 1..] {
                                push(&crate::diff::sub(a.clone(), b.clone()), out);
                            }
                        }
                    }
                    Func::Abs | Func::Sign | Func::Heaviside if args.len() == 1 => push(&args[0], out),
                    Func::Piece => {
                        // [条件の数 k, 厳密の印, 余裕 m₁, …, m_k, 値] の並び（`collect` と同じ）
                        let mut pos = 0;
                        while pos + 2 < args.len() {
                            let Expr::Num(k) = args[pos] else { break };
                            let k = k as usize;
                            for m in args.iter().skip(pos + 2).take(k) {
                                push(m, out);
                            }
                            pos += 3 + k;
                        }
                    }
                    _ => {}
                }
                for a in args {
                    walk(a, var, out, integer);
                }
            }
            _ => {}
        }
    }
    let mut gs = Vec::new();
    let mut integer = false;
    walk(f, var, &mut gs, &mut integer);
    (gs, integer)
}

/// `g` が積分の変数の 1 次式（傾きは数とパラメータだけで、今の値が 0 でない）なら、その根の式
fn linear_root(g: &Expr, var: &str, params: &Params) -> Option<Expr> {
    let d = crate::diff::diff(g, var).ok()?;
    let mut used = Vec::new();
    d.collect_vars(&mut used);
    if used.iter().any(|v| !params.contains_key(v.as_str())) {
        return None;
    }
    // 傾きの今の値が 0 でない（パラメータが 0 の所では、跳びが無いか、どこでも跳ぶ）
    let p = Program::compile_with(&d, &[], params).ok()?;
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    let slope = as_real(out[0]);
    if !(slope.is_finite() && slope != 0.0) {
        return None;
    }
    let g0 = g.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
    Some(crate::diff::neg(crate::diff::div(g0, d)))
}

/// 中身の 2 次式が作る山（[`quadratic_peaks`]）
#[derive(Clone, Debug, PartialEq)]
pub struct Peak {
    /// 中心 $c = -\partial_t q(0) / \partial_t^2 q$（数・パラメータの式。座標で動く山 $e^{-(t-x)^2}$ では座標の式 $x$）
    pub center: Expr,
    /// 幅 $h$: 山の値が中心の $1/e$ ほどになる、中心からの距離（今のパラメータの値で計算した数）。
    /// 指数の中の $q$（$e^{q}$）は $\sqrt{2/|q''|}$（$e^{-(t-5)^2/0.01}$ で 0.1）、分母・根・関数の引数の中の $q$ は
    /// $\sqrt{2|q(c)|/|q''|}$（$\frac{1}{0.01 + (t-5)^2}$ で 0.1）。山でない（指数の $q'' > 0$）・分からない
    /// （分母の $q(c)$ が 0 か座標で変わる）ときは None
    pub width: Option<f64>,
    /// 中心が座標を使う（座標で動く山）
    pub moving: bool,
}

/// [`quadratic_peaks`] の 2 次式の置き場所: 山の幅の測り方が違う
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// 指数（$e^{q}$・$a^{q}$・exp(q)）: q が 1 変わると値が e 倍
    Exponent,
    /// 分母・整数でない累乗の底: q が q(c) の分だけ変わると値が大きく変わる
    Base,
    /// そのほかの関数の引数: q(c) が 0 でなければ底と同じ、0 なら指数と同じ測り方
    Argument,
    /// 三角関数の引数: sin((t − 5)²) は山でなく、c から離れるほど速く振れる（両側で分けても良くならない。幅は None）
    Oscillating,
}

/// 座標を含む積分の中身の、積分の変数 `var` の 2 次式 $q(t)$ が作る山・谷（文書 22 の RC15・#364、#365・#366）。
/// 指数・関数の引数・分母・整数でない累乗の底・累乗の指数にある 2 次式 $q$ のうち、$\partial_t^2 q$ が $t$ も座標も使わない
/// （数とパラメータだけで、今の値が 0 でない）もの。中心 $c = -\partial_t q(0) / \partial_t^2 q$ は座標を使ってもよい（[`Peak::moving`]）。
/// 見つけた順、同じ中心は 1 つ（幅は小さいほう）。
/// 多項式の中の 2 乗（$(t - 1)^2$ だけの中身）は山にならないので入れない
pub fn quadratic_peaks(f: &Expr, var: &str, params: &Params) -> Vec<Peak> {
    fn walk(e: &Expr, var: &str, out: &mut Vec<(Expr, Place)>) {
        if out.len() > 64 {
            return;
        }
        let push = |g: &Expr, place: Place, out: &mut Vec<(Expr, Place)>| {
            if g.uses_var(var) && !out.iter().any(|(q, p)| q == g && *p == place) {
                out.push((g.clone(), place));
            }
        };
        match e {
            Expr::Bin(BinOp::Div, a, b) => {
                push(b, Place::Base, out);
                walk(a, var, out);
                walk(b, var, out);
            }
            Expr::Bin(BinOp::Pow, a, c) => {
                if !matches!(&**c, Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0) {
                    push(a, Place::Base, out);
                }
                push(c, Place::Exponent, out);
                walk(a, var, out);
                walk(c, var, out);
            }
            Expr::Bin(_, a, b) => {
                walk(a, var, out);
                walk(b, var, out);
            }
            Expr::Neg(a) => walk(a, var, out),
            Expr::Call(f, args) => {
                let place = match f {
                    Func::Exp => Place::Exponent,
                    Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot => Place::Oscillating,
                    _ => Place::Argument,
                };
                for a in args {
                    push(a, place, out);
                    walk(a, var, out);
                }
            }
            _ => {}
        }
    }
    let mut qs = Vec::new();
    walk(f, var, &mut qs);
    let only_params = |e: &Expr| {
        let mut used = Vec::new();
        e.collect_vars(&mut used);
        used.iter().all(|v| params.contains_key(v.as_str()))
    };
    let mut out: Vec<Peak> = Vec::new();
    for (q, place) in &qs {
        let Ok(d1) = crate::diff::diff(q, var) else { continue };
        let Ok(d2) = crate::diff::diff(&d1, var) else { continue };
        if !only_params(&d2) {
            continue;
        }
        let Some(curve) = probe_constant(&d2, params).filter(|c| c.is_finite() && *c != 0.0) else { continue };
        let slope0 = d1.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
        let center = crate::diff::neg(crate::diff::div(slope0, d2));
        // q(c) = q(0) − q′(0)² / (2q″)（座標で動く中心でも、1/(0.01 + (t − x)²) の q(c) = 0.01 は座標によらない）
        let at_center = || {
            let q0 = q.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
            let s0 = d1.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
            probe_constant(&crate::diff::sub(q0, crate::diff::div(crate::diff::mul(s0.clone(), s0), Expr::Num(2.0 * curve))), params)
        };
        let absolute = (2.0 / curve.abs()).sqrt();
        let width = match place {
            // e^{+(t − c)²} は谷（山ではない）
            Place::Exponent => (curve < 0.0).then_some(absolute),
            Place::Base => at_center().filter(|v| *v != 0.0).map(|v| (2.0 * v.abs() / curve.abs()).sqrt()),
            Place::Argument => match at_center() {
                Some(v) if v != 0.0 => Some((2.0 * v.abs() / curve.abs()).sqrt()),
                Some(_) => Some(absolute),
                None => None,
            },
            Place::Oscillating => None,
        }
        .filter(|h| h.is_finite() && *h > 0.0);
        let moving = !only_params(&center);
        // 座標で動く中心は、微分した式のままだと大きい（∫_0^{10} e^{−(t−x)²/0.01} dt の中心 x が 25 節）。小区間の端に入り、
        // 置き換えの点ごとに写されて展開した式が 13 倍になったので、座標（とパラメータ）の 1 次式（x・2x + 1・x + a など）にまとめる。
        // 1 次式でない中心（x² で動く・a x）は分けない
        // （パラメータだけの中心 e^{−(t−a)²} の a も同じ。数の中心は展開の側で数にする）
        let center = match affine_center(&center) {
            Some(c) => c,
            None if moving => continue,
            None => center,
        };
        match out.iter_mut().find(|p| p.center == center) {
            Some(p) => {
                p.width = match (p.width, width) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                }
            }
            None => out.push(Peak { center, width, moving }),
        }
    }
    out
}

/// 指数の山 $B^{q(t)}$（$e^{q}$・exp(q)）の中心と幅 h（#376）。$q$ が `var` の 2 次式で上に凸、中心と幅がパラメータにも座標にもよらない数
/// （$e^{-(t-5)^2/0.01}$ で (5, 0.1)。$q$ の定数の項は座標・パラメータを使ってよい）のとき。パラメータで動く山は、
/// 決まった数の窓では外れうるので入れない
fn fixed_gaussian(e: &Expr, var: &str) -> Option<(f64, f64)> {
    let none = Params::new();
    let (scale, q) = match e {
        Expr::Bin(BinOp::Pow, base, q) => (constant_only(base, &none)?.ln(), &**q),
        Expr::Call(Func::Exp, args) if args.len() == 1 => (1.0, &args[0]),
        _ => return None,
    };
    if !q.uses_var(var) {
        return None;
    }
    let d1 = crate::diff::diff(q, var).ok()?;
    let curve = constant_only(&crate::diff::diff(&d1, var).ok()?, &none)?;
    let slope0 = constant_only(&d1.substitute(&|v| (v == var).then(|| Expr::Num(0.0))), &none)?;
    let (c, h) = (-slope0 / curve, (2.0 / (scale * curve).abs()).sqrt());
    (scale * curve < 0.0 && c.is_finite() && h.is_finite() && h > 0.0).then_some((c, h))
}

/// 変数を 1 つも使わない式の値（実数で有限のとき）
fn constant_only(e: &Expr, none: &Params) -> Option<f64> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    if !used.is_empty() {
        return None;
    }
    probe_constant(e, none)
}

/// 中身 `f` が 0 とみてよい所の外側の窓 [A, B]（#376）: `f` の項のどれもが指数の山 $e^{-(t-c)^2/h^2}$（[`fixed_gaussian`]）と、
/// 多項式ほどしか大きくならない因子の積なら、山の $c \pm L h$（`reach` = L）を全部含む区間。
/// そうでない項（定数・$\frac{1}{1+t^2}$・$\frac{1}{t-50}$・$e^{t}$ など）があれば None
pub fn vanishing_window(f: &Expr, var: &str, reach: f64) -> Option<(f64, f64)> {
    if let Some((c, h)) = fixed_gaussian(f, var) {
        return Some((c - reach * h, c + reach * h));
    }
    match f {
        Expr::Neg(a) => vanishing_window(a, var, reach),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let (p, q) = (vanishing_window(a, var, reach)?, vanishing_window(b, var, reach)?);
            Some((p.0.min(q.0), p.1.max(q.1)))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            // どちらかの因子が山で、他方がおとなしければよい
            let side = |peak: &Expr, other: &Expr| if tame(other, var) { vanishing_window(peak, var, reach) } else { None };
            side(a, b).or_else(|| side(b, a))
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => vanishing_window(a, var, reach),
        _ => None,
    }
}

/// `var` の多項式と、有界な関数・指数の山の積と和（どこでも値があり、多項式ほどしか大きくならない）
fn tame(e: &Expr, var: &str) -> bool {
    if !e.uses_var(var) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => tame(a, var),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => tame(a, var) && tame(b, var),
        Expr::Bin(BinOp::Div, a, b) => !b.uses_var(var) && tame(a, var),
        Expr::Bin(BinOp::Pow, a, n) if matches!(&**n, Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0) => tame(a, var),
        Expr::Call(Func::Sin | Func::Cos | Func::Abs | Func::Sign | Func::Heaviside | Func::Atan | Func::Tanh | Func::Erf, args) => {
            args.iter().all(|a| tame(a, var))
        }
        _ => fixed_gaussian(e, var).is_some(),
    }
}

/// 中身 `f` が、座標で動く幅 0.5 以上の指数の山 1 つと多項式の積（$e^{-(t-y)^2}$・$t\,e^{-(t-y)^2}$。#376）。
/// どこでもなめらかなので、端に点を集める置き換えは要らない
pub fn smooth_moving_peak(f: &Expr, var: &str, params: &Params) -> bool {
    fn polynomial(e: &Expr, var: &str) -> bool {
        let mut denominators = Vec::new();
        growth(e, var, &mut denominators).is_some() && denominators.is_empty()
    }
    // 多項式の因子を外して、残る 1 つの指数の式
    fn exponential<'a>(e: &'a Expr, var: &str) -> Option<&'a Expr> {
        match e {
            Expr::Neg(a) => exponential(a, var),
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => exponential(a, var),
            Expr::Bin(BinOp::Mul, a, b) if polynomial(a, var) => exponential(b, var),
            Expr::Bin(BinOp::Mul, a, b) if polynomial(b, var) => exponential(a, var),
            Expr::Bin(BinOp::Pow, a, q) if !a.uses_var(var) && polynomial(q, var) => Some(e),
            Expr::Call(Func::Exp, args) if args.len() == 1 && polynomial(&args[0], var) => Some(e),
            _ => None,
        }
    }
    let Some(e) = exponential(f, var) else { return false };
    let peaks = quadratic_peaks(e, var, params);
    peaks.len() == 1 && peaks[0].moving && peaks[0].width.is_some_and(|h| h >= 0.5)
}

/// `var` の多項式・有理式の、$t \to \pm\infty$ での次数（$\frac{t}{(1+t^2)^2}$ は −3）。`var` を使う分母は `denominators` に集める。
/// 多項式と有理式のほか（関数・`var` の入った指数）は None
fn growth<'a>(e: &'a Expr, var: &str, denominators: &mut Vec<&'a Expr>) -> Option<f64> {
    if !e.uses_var(var) {
        return Some(0.0);
    }
    match e {
        Expr::Var(_) => Some(1.0),
        Expr::Neg(a) => growth(a, var, denominators),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => Some(growth(a, var, denominators)?.max(growth(b, var, denominators)?)),
        Expr::Bin(BinOp::Mul, a, b) => Some(growth(a, var, denominators)? + growth(b, var, denominators)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let top = growth(a, var, denominators)?;
            if !b.uses_var(var) {
                return Some(top);
            }
            // 分母は 2 次式か、その正の累乗
            let (base, n) = match &**b {
                Expr::Bin(BinOp::Pow, q, n) => match &**n {
                    Expr::Num(n) if *n > 0.0 => (&**q, *n),
                    _ => return None,
                },
                q => (q, 1.0),
            };
            denominators.push(base);
            Some(top - 2.0 * n)
        }
        Expr::Bin(BinOp::Pow, a, n) => match &**n {
            Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0 => Some(growth(a, var, denominators)? * n),
            _ => None,
        },
        _ => None,
    }
}

/// 裾の長い山（#376）: 中身 `f` が `var` の有理式で、`var` を使う分母がどれも同じ中心 c・同じ幅 h の
/// $k\,(h^2 + (t-c)^2)$（c・h は数。実の根が無い）かその累乗、遠くで $\frac1t$ より速く小さくなるとき (c, h)。
/// $\frac{1}{0.01 + (t-5)^2}$ で (5, 0.1)
pub fn long_tail(f: &Expr, var: &str) -> Option<(f64, f64)> {
    let mut denominators = Vec::new();
    if growth(f, var, &mut denominators)? > -1.0 {
        return None;
    }
    let none = Params::new();
    let mut found: Option<(f64, f64)> = None;
    for q in denominators {
        let d1 = crate::diff::diff(q, var).ok()?;
        let curve = constant_only(&crate::diff::diff(&d1, var).ok()?, &none).filter(|c| *c != 0.0)?;
        let at0 = |e: &Expr| e.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
        // パラメータの入った幅・中心は、値が動くと置き換えが合わなくなるので入れない
        let (slope0, q0) = (constant_only(&at0(&d1), &none)?, constant_only(&at0(q), &none)?);
        let (c, h2) = (-slope0 / curve, 2.0 * (q0 - slope0 * slope0 / (2.0 * curve)) / curve);
        if !(c.is_finite() && h2.is_finite() && h2 > 0.0) {
            return None;
        }
        let h = h2.sqrt();
        match found {
            Some((c1, h1)) if (c1 - c).abs() > 1e-9 * h || (h1 - h).abs() > 1e-9 * h => return None,
            _ => found = Some((c, h)),
        }
    }
    found
}

/// 指数の肩が `var` の 2 次式の山 $e^{-c(t-\mu)^2 + d}$（底は 1 と違う正の数でもよい）の (頂点 $\mu$, 幅 $\frac{1}{\sqrt{2c}}$)。
/// 求積の標本が山に当たらないと 0 になるので、山のまわりで区間を分けるのに使う（$\int_{-\infty}^\infty e^{-(x-1000)^2}dx$）
pub fn peaks(f: &Expr, var: &str, params: &Params) -> Vec<(f64, f64)> {
    let mut found = Vec::new();
    exponents(f, var, params, &mut found);
    let mut out: Vec<(f64, f64)> = Vec::new();
    for g in found {
        // 2 次式か: 2 階微分が変数を含まない数
        let Ok(d1) = crate::diff::diff(&g, var) else { continue };
        let at0 = |e: &Expr| e.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
        let Some(curve) = crate::diff::diff(&d1, var).ok().and_then(|d2| constant_only(&d2, params)) else { continue };
        let Some(slope) = constant_only(&at0(&d1), params) else { continue };
        let peak = (-slope / curve, (-1.0 / curve).sqrt());
        if curve < 0.0 && peak.0.is_finite() && peak.1.is_finite() && !out.contains(&peak) {
            out.push(peak);
        }
    }
    out
}

/// `var` を含む指数の肩（底は 1 と違う正の数。$a^{g}$ は $g\ln a$）
fn exponents(e: &Expr, var: &str, params: &Params, out: &mut Vec<Expr>) {
    if out.len() >= MAX_PARTS {
        return;
    }
    match e {
        Expr::Call(Func::Exp, a) if a.len() == 1 && a[0].uses_var(var) => out.push(a[0].clone()),
        Expr::Bin(BinOp::Pow, a, n) if n.uses_var(var) => {
            if let Some(b) = constant_only(a, params).filter(|b| *b > 0.0 && *b != 1.0) {
                out.push(crate::diff::mul(Expr::Num(b.ln()), (**n).clone()));
            }
        }
        Expr::Neg(a) => exponents(a, var, params, out),
        Expr::Bin(_, a, b) => {
            exponents(a, var, params, out);
            exponents(b, var, params, out);
        }
        Expr::Call(_, v) => v.iter().for_each(|a| exponents(a, var, params, out)),
        _ => {}
    }
}

/// 肩が 2 次以下の式でない指数（$e^{-(x-3000)^4}$）を含むか。山の場所が [`peaks`] で分からないので、標本がすべて 0 でも積分が 0 とは言えない
pub fn hidden_peaks(f: &Expr, var: &str, params: &Params) -> bool {
    let mut found = Vec::new();
    exponents(f, var, params, &mut found);
    found.iter().any(|g| {
        let twice = crate::diff::diff(g, var).and_then(|d| crate::diff::diff(&d, var));
        !twice.is_ok_and(|d| constant_only(&d, params).is_some())
    })
}

/// 区間 [a, b]（端は ±∞ でもよい）の求積で、[`peaks`] の山を見落とさないように足す、分ける点（頂点と、その両側の幅の 10 倍の所）。
/// 山が区間に比べて広い・無限の区間の始まりのすぐそばにあるときは足さない（今までどおりで当たる）
pub fn peak_cuts(f: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Vec<f64> {
    let (a, b) = (a.min(b), a.max(b));
    let base = if a.is_finite() { a } else if b.is_finite() { b } else { 0.0 };
    let sharp = |&(c, w): &(f64, f64)| {
        if a.is_finite() && b.is_finite() { w < 0.02 * (b - a) } else { (c - base).abs() > 6.0 * w || w < 0.05 * base.abs().max(1.0) }
    };
    let near = peaks(f, var, params).into_iter().filter(sharp).take(MAX_PARTS);
    let clear_of_ends = |t: f64| [a, b].iter().all(|e| !e.is_finite() || (t - e).abs() > 1e-9 * (1.0 + e.abs()));
    near.flat_map(|(c, w)| [c - 10.0 * w, c, c + 10.0 * w]).filter(|&t| a < t && t < b)
        // 端のすぐそばの点は足さない（端の扱いは、幅の無い区間を調べられない）
        .filter(|t| clear_of_ends(*t))
        .collect()
}

/// 座標（パラメータでない変数）だけを使う式 `e` が座標の 1 次式 $\alpha + \sum_i \beta_i x_i$ なら、その短い式
/// （係数が整数に 10⁻¹² まで近ければ整数にする）。原点と単位の点で係数を求め、ほかの 3 点で確かめる（相対 10⁻¹²）
fn affine_center(e: &Expr) -> Option<Expr> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    used.sort();
    used.dedup();
    let names: Vec<&str> = used.iter().map(|s| s.as_str()).collect();
    let n = names.len();
    if n == 0 {
        return None;
    }
    let p = Program::compile_with(e, &names, &Params::new()).ok()?;
    // 点: 原点、単位の点 n 個、確かめる 3 点
    let probes = [0.3719, -1.2847, 2.0531];
    let mut pts: Vec<Vec<f64>> = vec![vec![0.0; n]];
    for i in 0..n {
        let mut v = vec![0.0; n];
        v[i] = 1.0;
        pts.push(v);
    }
    for j in 0..3 {
        pts.push((0..n).map(|k| probes[(j + k) % 3] * (1.0 + 0.17 * k as f64)).collect());
    }
    let cols: Vec<Vec<f64>> = (0..n).map(|k| pts.iter().map(|p| p[k]).collect()).collect();
    let args: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = vec![C::new(0.0, 0.0); pts.len()];
    p.eval_batch(&args, &mut out);
    let vs: Vec<f64> = out.iter().map(|v| as_real(*v)).collect();
    if vs.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let snap = |v: f64, scale: f64| if (v - v.round()).abs() <= 1e-12 * scale.max(1.0) { v.round() } else { v };
    let alpha_raw = vs[0];
    let betas_raw: Vec<f64> = (0..n).map(|i| vs[1 + i] - alpha_raw).collect();
    let scale = alpha_raw.abs() + betas_raw.iter().map(|b| b.abs()).sum::<f64>();
    let alpha = snap(alpha_raw, scale);
    let betas: Vec<f64> = betas_raw.iter().map(|&b| snap(b, scale)).collect();
    for (j, pt) in pts.iter().enumerate().skip(1 + n) {
        let lin = alpha + betas.iter().zip(pt).map(|(b, x)| b * x).sum::<f64>();
        let size = scale + pt.iter().map(|x| x.abs()).sum::<f64>() * scale;
        if (vs[j] - lin).abs() > 1e-12 * size.max(1.0) {
            return None;
        }
    }
    let mut sum: Option<Expr> = None;
    for (name, b) in names.iter().zip(&betas) {
        let x = Expr::Var(name.to_string());
        let term = if *b == 1.0 {
            x
        } else if *b == -1.0 {
            Expr::Neg(Box::new(x))
        } else if *b == 0.0 {
            continue;
        } else {
            Expr::Bin(BinOp::Mul, Box::new(Expr::Num(*b)), Box::new(x))
        };
        sum = Some(match sum {
            None => term,
            Some(s) => Expr::Bin(BinOp::Add, Box::new(s), Box::new(term)),
        });
    }
    let sum = sum?;
    Some(if alpha == 0.0 { sum } else { Expr::Bin(BinOp::Add, Box::new(Expr::Num(alpha)), Box::new(sum)) })
}

/// 座標によらない式の値（パラメータは今の値）。座標を使う式は、3 組の座標の値で同じ値（相対 10⁻⁹）になるときだけ
/// （$0.01 + x^2 - (2x)^2/4$ は 0.01）。値が無い・実数でない・座標で変わるなら None
fn probe_constant(e: &Expr, params: &Params) -> Option<f64> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    used.retain(|v| !params.contains_key(v.as_str()));
    used.sort();
    used.dedup();
    let names: Vec<&str> = used.iter().map(|s| s.as_str()).collect();
    let p = Program::compile_with(e, &names, params).ok()?;
    let probes = [0.3719, -1.2847, 2.0531];
    let n = if names.is_empty() { 1 } else { 3 };
    let cols: Vec<Vec<f64>> = (0..names.len()).map(|k| (0..3).map(|j| probes[(j + k) % 3] * (1.0 + 0.17 * k as f64)).collect()).collect();
    let args: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = vec![C::new(0.0, 0.0); n];
    p.eval_batch(&args, &mut out);
    let vs: Vec<f64> = out.iter().map(|v| as_real(*v)).collect();
    let v = vs[0];
    (v.is_finite() && vs.iter().all(|w| (w - v).abs() <= 1e-9 * v.abs().max(1e-300))).then_some(v)
}

/// 標本の点（`n` 等分。有限の区間は等分、∞ の端は t = a + L s/(1 − s) で写す）
fn sample_points(a: f64, b: f64, n: usize) -> Vec<f64> {
    match (a.is_finite(), b.is_finite()) {
        (true, true) => (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect(),
        (true, false) => {
            let l = a.abs().max(1.0);
            (0..n).map(|k| {
                let s = k as f64 / n as f64;
                a + l * s / (1.0 - s)
            }).collect()
        }
        (false, true) => {
            let l = b.abs().max(1.0);
            let mut v: Vec<f64> = (0..n).map(|k| {
                let s = k as f64 / n as f64;
                b - l * s / (1.0 - s)
            }).collect();
            v.reverse();
            v
        }
        (false, false) => {
            let mut v = sample_points(f64::NEG_INFINITY, 0.0, n);
            v.pop();
            v.extend(sample_points(0.0, f64::INFINITY, n));
            v
        }
    }
}

/// 1 変数の式の値（複素数なら NaN）
fn value(p: &Program, t: f64) -> f64 {
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[t]], &mut out);
    as_real(out[0])
}

/// g(m) = 0 で、g(l) ≠ 0・g(r) ≠ 0（l < m < r）のとき、m を含む g = 0 の幅の両端を二分法で詰めて、その真ん中
fn zero_run_center(value: &dyn Fn(f64) -> f64, l: f64, m: f64, r: f64) -> f64 {
    let edge = |mut nonzero: f64, mut zero: f64| {
        for _ in 0..200 {
            let t = 0.5 * (nonzero + zero);
            if t == nonzero || t == zero {
                break;
            }
            if value(t) == 0.0 { zero = t } else { nonzero = t }
        }
        zero
    };
    0.5 * (edge(l, m) + edge(r, m))
}

/// l〜r の中で、標本の符号 `side` と反対の側へ `least` より深く入る点（黄金分割で `side`·g をいちばん小さくする）。無ければ None
fn opposite(value: &dyn Fn(f64) -> f64, l: f64, r: f64, side: f64, least: f64) -> Option<f64> {
    let (mut lo, mut hi) = (l, r);
    let phi = 0.618_033_988_749_895;
    for _ in 0..90 {
        let (m1, m2) = (hi - phi * (hi - lo), lo + phi * (hi - lo));
        let (v1, v2) = (side * value(m1), side * value(m2));
        if let Some(m) = [(m1, v1), (m2, v2)].into_iter().find(|(_, v)| *v < -least) {
            return Some(m.0);
        }
        if v1 <= v2 { hi = m2 } else { lo = m1 }
        if m1 >= m2 {
            break;
        }
    }
    None
}

/// 符号の違う 2 点 from・to の間で、符号の変わる所（二分法）
fn crossing(value: &dyn Fn(f64) -> f64, from: f64, to: f64) -> f64 {
    let side = value(from).signum();
    let (mut a, mut b) = (from, to);
    for _ in 0..80 {
        let m = 0.5 * (a + b);
        if m == a || m == b {
            break;
        }
        if value(m).signum() == side { a = m } else { b = m }
    }
    0.5 * (a + b)
}

/// 被積分関数の山の真ん中の候補: 式の中の、`var` の 1 次式の零点と 2 次式の頂点（$e^{-(x-200)^2}$・$\frac1{\cosh(x-200)}$ の 200）
pub fn centers(f: &Expr, var: &str, params: &Params) -> Vec<f64> {
    fn walk(e: &Expr, var: &str, params: &Params, out: &mut Vec<f64>) {
        if out.len() >= 24 || !e.uses_var(var) {
            return;
        }
        if let Expr::Var(_) = e {
            out.push(0.0);
            return;
        }
        let number = |e: &Expr| if e.uses_var(var) { None } else { crate::expand::numbers(std::slice::from_ref(e), params)?.first().copied() };
        let at_zero = |e: &Expr| number(&e.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0))));
        if matches!(e, Expr::Bin(..) | Expr::Neg(_)) && e.node_count() < 200 {
            if let Ok(d) = crate::diff::diff(e, var) {
                if let Some(slope) = number(&d) {
                    if let Some(c) = at_zero(e).filter(|_| slope != 0.0).map(|v| -v / slope).filter(|c| c.is_finite()) {
                        out.push(c);
                    }
                    return;
                }
                if let Some(bend) = crate::diff::diff(&d, var).ok().and_then(|d| number(&d)).filter(|b| *b != 0.0) {
                    if let Some(c) = at_zero(&d).map(|v| -v / bend).filter(|c| c.is_finite()) {
                        out.push(c);
                    }
                    return;
                }
            }
        }
        match e {
            Expr::Neg(a) => walk(a, var, params, out),
            Expr::Bin(_, a, b) => {
                walk(a, var, params, out);
                walk(b, var, params, out);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| walk(a, var, params, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(f, var, params, &mut out);
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// 区間 [a, b]（端は ±∞ でもよい）の中で、被積分関数 `f`（変数 `var`）の区間を分ける点を探す
pub fn find(f: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Found {
    let mut parts = Vec::new();
    collect(f, var, &mut parts);
    let progs: Vec<(Program, Kind)> = parts.iter().filter_map(|(g, kind)| Program::compile_with(g, &[var], params).ok().map(|p| (p, *kind))).collect();
    search(&progs, a, b, SAMPLES, &|p: &Program, xs: &[f64]| xs.iter().map(|&t| value(p, t)).collect(), &value, false, MAX_POINTS)
}

/// [`find`] が捨てた、多すぎる飛ぶ・折れる所（[`MAX_JUMPS`] 個まで）。発散しうる点があるか、それより多ければ None
pub fn find_jumps(f: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Option<Vec<f64>> {
    let mut parts = Vec::new();
    collect(f, var, &mut parts);
    if parts.iter().any(|(_, kind)| *kind == Kind::Singular) {
        return None;
    }
    let progs: Vec<(Program, Kind)> = parts.iter().map(|(g, kind)| Program::compile_with(g, &[var], params).ok().map(|p| (p, *kind))).collect::<Option<_>>()?;
    let found = search(&progs, a, b, SAMPLES, &|p: &Program, xs: &[f64]| xs.iter().map(|&t| value(p, t)).collect(), &value, false, MAX_JUMPS);
    (!found.dropped && !found.too_many_singular).then_some(found.points)
}

/// 累次積分のいちばん内側の積分の、外側の変数で動く区間を分ける点（#356。$\int_0^1\int_0^1 |x - y|^{-1/2}\,dx\,dy$ の $x = y$）。
/// もとになる式を外側の変数も入れて一度だけ命令列にし、外側の変数の値ごとに [`Moving::find`] で区間の中の点を探す
pub struct Moving {
    parts: Vec<(Program, Kind)>,
    outer: usize,
}

/// [`Moving::find`] の標本の数（外側の変数の値ごとに探すので、1 重の積分の [`SAMPLES`] より少なくする）
const MOVING_SAMPLES: usize = 64;

impl Moving {
    /// 中身 `f`、変数 `names`（外側から。最後が内側の積分の変数）
    pub fn new(f: &Expr, names: &[&str], params: &Params) -> Moving {
        let Some((var, _)) = names.split_last() else { return Moving { parts: Vec::new(), outer: 0 } };
        let mut parts = Vec::new();
        collect(f, var, &mut parts);
        let parts = parts.iter().filter_map(|(g, kind)| Program::compile_with(g, names, params).ok().map(|p| (p, *kind))).collect();
        Moving { parts, outer: names.len() - 1 }
    }

    /// 分ける点のもとになる式が無い（中身がなめらか）
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// 外側の変数が `outer` のときの、区間 [a, b] の中の分ける点
    pub fn find(&self, outer: &[f64], a: f64, b: f64) -> Found {
        self.find_with(outer, a, b, false)
    }

    /// [`Moving::find`]。`fine` なら、内側の端・0 のすぐ近く（区間の幅の 10⁻¹² より近く）の点も、丸めで区別できる限り残す
    /// （外側の変数が分ける点の重なる所・分ける点が端から出ていく所のすぐ近くでは、特異点が端から 10⁻¹³ の所にあることがある。#360）
    pub fn find_with(&self, outer: &[f64], a: f64, b: f64, fine: bool) -> Found {
        let n = self.outer;
        let batch = |p: &Program, ts: &[f64]| -> Vec<f64> {
            let cols: Vec<Vec<f64>> = (0..=n).map(|k| if k == n { ts.to_vec() } else { vec![outer[k]; ts.len()] }).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut vals = vec![C::new(0.0, 0.0); ts.len()];
            p.eval_batch(&inputs, &mut vals);
            vals.into_iter().map(as_real).collect()
        };
        let one = |p: &Program, t: f64| batch(p, &[t])[0];
        search(&self.parts, a, b, MOVING_SAMPLES, &batch, &one, fine, MAX_POINTS)
    }

    /// 外側の変数（いちばん内側のすぐ外。それより外の変数は `fixed` に決めた値）が [lo, hi] を動くとき、
    /// 内側の分ける点の並びが変わる所（#360）: 分ける点どうし・分ける点と内側の端 `ends(t)` が重なる所と、分ける点の数が変わる所。
    /// $\int_{-1}^1\int_{-1}^1 |x^2 - y^2|^{-1/3}\,dx\,dy$ の $x = \pm y$ は $y = 0$ で重なり、内側の積分の値（外側の中身）は
    /// そこで $|y|^{1/3}$ の形に尖る。外側の積分をそこで分けると、尖りが外側の小区間の端に来て、端の扱いで計算できる。
    /// 外側の区間・内側の端が数で決まらない（∞）ときは探さない（空）
    pub fn merges(&self, fixed: &[f64], ends: &dyn Fn(f64) -> (f64, f64), lo: f64, hi: f64) -> Vec<f64> {
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        if self.parts.is_empty() || fixed.len() + 1 != self.outer || !(lo < hi) || !lo.is_finite() || !hi.is_finite() {
            return Vec::new();
        }
        // 外側の変数が t のときの (分ける点の数, 隣り合う点（内側の端を含む）の間のいちばん狭い幅 ÷ 内側の区間の幅)
        let shape = |t: f64| -> Option<(usize, f64)> {
            let (a, b) = ends(t);
            if !(a.is_finite() && b.is_finite()) || a == b {
                return None;
            }
            let mut outer = fixed.to_vec();
            outer.push(t);
            let (a, b) = (a.min(b), a.max(b));
            let points = self.find(&outer, a, b).points;
            let mut all = vec![a];
            all.extend(&points);
            all.push(b);
            let gap = all.windows(2).map(|w| w[1] - w[0]).fold(f64::INFINITY, f64::min);
            Some((points.len(), gap / (b - a)))
        };
        let n = MOVING_SAMPLES;
        let ts: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).collect();
        let shapes: Vec<Option<(usize, f64)>> = ts.iter().map(|&t| shape(t)).collect();
        let mut out = Vec::new();
        for k in 0..n {
            // 分ける点の数が変わる所を二分法で詰める（y = 0 の標本では ±y が 1 点になる・点が内側の端から出ていく）
            let (Some((c0, _)), Some((c1, _))) = (shapes[k], shapes[k + 1]) else { continue };
            if c0 != c1 {
                let (mut l, mut r) = (ts[k], ts[k + 1]);
                for _ in 0..80 {
                    let m = 0.5 * (l + r);
                    if m == l || m == r {
                        break;
                    }
                    if shape(m).is_some_and(|(c, _)| c == c0) { l = m } else { r = m }
                }
                out.push(0.5 * (l + r));
            }
        }
        for k in 1..n {
            // 幅がはっきり小さくなっていく所（標本の間で重なる）: 黄金分割で幅のいちばん狭い所を詰め、0 に近ければ重なる所
            let (Some((_, g0)), Some((_, g1)), Some((_, g2))) = (shapes[k - 1], shapes[k], shapes[k + 1]) else { continue };
            if !(g1 < g0 && g1 < g2 && g1 <= 0.9 * g0.max(g2)) {
                continue;
            }
            let (mut l, mut r) = (ts[k - 1], ts[k + 1]);
            let (mut best, mut best_gap) = (ts[k], g1);
            let gap = |t: f64| shape(t).map_or(f64::INFINITY, |s| s.1);
            let phi = 0.618_033_988_749_895;
            for _ in 0..160 {
                let (m1, m2) = (r - phi * (r - l), l + phi * (r - l));
                let (h1, h2) = (gap(m1), gap(m2));
                for (m, h) in [(m1, h1), (m2, h2)] {
                    if h < best_gap {
                        (best, best_gap) = (m, h);
                    }
                }
                if h1 <= h2 { r = m2 } else { l = m1 }
                if r - l <= 1e-15 * (hi - lo).max(l.abs()) {
                    break;
                }
            }
            if best_gap <= 1e-9 {
                out.push(best);
            }
        }
        // 分ける点が内側の端から出ていく所は、内側の端から 10⁻¹² ほどの所で点が除かれるので、上の探し方ではその分ずれる。
        // もとになる式を内側の端で計算した値 g(a(t), t)（の符号・整数の部分）が近くで変わるなら、その変わり目を二分法で詰める
        let near = 1e-6 * (hi - lo);
        for x in out.iter_mut() {
            let (l0, r0) = ((*x - near).max(lo), (*x + near).min(hi));
            'refine: for (p, kind) in &self.parts {
                for side in [0, 1] {
                    let h = |t: f64| -> f64 {
                        let (a, b) = ends(t);
                        let e = if side == 0 { a.min(b) } else { a.max(b) };
                        let mut cols: Vec<Vec<f64>> = fixed.iter().map(|&v| vec![v]).collect();
                        cols.push(vec![t]);
                        cols.push(vec![e]);
                        let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                        let mut out = [C::new(0.0, 0.0)];
                        p.eval_batch(&inputs, &mut out);
                        let v = as_real(out[0]);
                        if *kind == Kind::Integer { v.floor() } else { v.signum() }
                    };
                    let (hl, hr) = (h(l0), h(r0));
                    if !(hl.is_finite() && hr.is_finite()) || hl == hr {
                        continue;
                    }
                    let (mut l, mut r) = (l0, r0);
                    for _ in 0..80 {
                        let m = 0.5 * (l + r);
                        if m == l || m == r {
                            break;
                        }
                        if h(m) == hl { l = m } else { r = m }
                    }
                    *x = 0.5 * (l + r);
                    break 'refine;
                }
            }
        }
        // 外側の区間の端と、ほぼ同じ所の点を除く（区間の幅に比べてとても小さい点は 0 にそろえる）。内側の分ける点は、
        // 内側の端から 10⁻¹² ほどの所で除かれる（[`search`]）ので、端で重なる点は、黄金分割で端から少し離れた所に見えることがある
        let width = hi - lo;
        let tiny = |x: f64| 1e-9 * width.max(x.abs());
        for x in out.iter_mut() {
            if x.abs() <= 1e-9 * width {
                *x = 0.0;
            }
        }
        out.retain(|&x| x > lo + tiny(lo) && x < hi - tiny(hi));
        out.sort_by(f64::total_cmp);
        out.dedup_by(|x, y| (*x - *y).abs() <= tiny(*y));
        if out.len() > MAX_POINTS {
            out.clear();
        }
        out
    }
}

/// [`find`]・[`Moving::find`] の本体: もとになる式 `parts` の命令列ごとに、`n` 等分の標本の値（`batch`）から g = 0 の所を探す（1 点の値は `one`）
fn search(
    parts: &[(Program, Kind)],
    a: f64,
    b: f64,
    n: usize,
    batch: &dyn Fn(&Program, &[f64]) -> Vec<f64>,
    one: &dyn Fn(&Program, f64) -> f64,
    fine: bool,
    most: usize,
) -> Found {
    let (a, b) = (a.min(b), a.max(b));
    let mut found = Found { points: Vec::new(), too_many_singular: false, dropped: false };
    if !(a < b) {
        return found;
    }
    let xs = sample_points(a, b, n);
    let width = if a.is_finite() && b.is_finite() { b - a } else { 1.0 };
    let mut singular = Vec::new();
    let mut other = Vec::new();
    let mut cut_short = false;
    for (p, kind) in parts {
        let value = |p: &Program, t: f64| one(p, t);
        let ys: Vec<f64> = batch(p, &xs);
        let scale = ys.iter().filter(|y| y.is_finite()).fold(0.0f64, |m, y| m.max(y.abs()));
        let target = if *kind == Kind::Singular { &mut singular } else { &mut other };
        // 上限は、この式の分だけで数える（max(0, ⌊x²⌋) では、もう片方の式の 0 の点が先に入っている）
        let room = target.len() + most;
        for k in 0..xs.len() - 1 {
            let (x0, x1, y0, y1) = (xs[k], xs[k + 1], ys[k], ys[k + 1]);
            if !(y0.is_finite() && y1.is_finite()) {
                continue;
            }
            if *kind == Kind::Integer {
                if y0.floor() != y1.floor() {
                    // 整数をまたぐ所を、二分法で詰める
                    // 標本の 1 歩で整数を 2 つ以上またぐ（x = 30 の近くの x²）なら、x1 と同じ段に着くまで続ける（1 つ目だけで済ませると、残りの段差を黙って見落とす）
                    let (mut from, mut side) = (x0, y0.floor());
                    while side != y1.floor() && target.len() <= room {
                        let (mut lo, mut hi) = (from, x1);
                        for _ in 0..80 {
                            let m = 0.5 * (lo + hi);
                            if m == lo || m == hi {
                                break;
                            }
                            if value(p, m).floor() == side { lo = m } else { hi = m }
                        }
                        target.push(0.5 * (lo + hi));
                        let next = value(p, hi).floor();
                        if !next.is_finite() || next == side || hi <= from {
                            break;
                        }
                        (from, side) = (hi, next);
                    }
                    // 途中でやめたら、重なりを除いた後の数が上限以下でも、捨てたことを知らせる
                    cut_short |= target.len() > room;
                }
                continue;
            }
            if y0 == 0.0 {
                target.push(x0);
                continue;
            }
            if y0.signum() != y1.signum() && y1 != 0.0 {
                // 符号の変わり目を二分法で詰める
                let (mut lo, mut hi) = (x0, x1);
                for _ in 0..80 {
                    let m = 0.5 * (lo + hi);
                    if m == lo || m == hi {
                        break;
                    }
                    let ym = value(p, m);
                    if !ym.is_finite() {
                        break;
                    }
                    if ym.signum() == y0.signum() { lo = m } else { hi = m }
                }
                target.push(0.5 * (lo + hi));
                continue;
            }
            // 符号が変わらずに 0 に触れる所（t² の 0）: |g| の小さい所を黄金分割で詰める
            let valley = k > 0 && ys[k - 1].is_finite() && y0.abs() <= ys[k - 1].abs() && y0.abs() <= y1.abs();
            if valley && ys[k - 1].signum() == y0.signum() && y0.abs() < 0.05 * scale {
                // 標本と標本の間だけで符号が変わって戻る幅（|x − c| < 10⁻⁷ の条件）: 2 つの端の両方で分ける。
                // 片方だけだと、幅の残りの半分を積分が見落とす
                if let Some(dip) = opposite(&|t| value(p, t), xs[k - 1], x1, y0.signum(), 1e-13 * scale) {
                    target.extend([crossing(&|t| value(p, t), xs[k - 1], dip), crossing(&|t| value(p, t), x1, dip)]);
                    continue;
                }
            }
            if valley && y0.abs() < 1e-3 * scale {
                let (mut lo, mut hi) = (xs[k - 1], x1);
                let phi = 0.618_033_988_749_895;
                for _ in 0..120 {
                    let (m1, m2) = (hi - phi * (hi - lo), lo + phi * (hi - lo));
                    if value(p, m1).abs() <= value(p, m2).abs() { hi = m2 } else { lo = m1 }
                    if hi - lo <= 1e-15 * width.max(lo.abs()) {
                        break;
                    }
                }
                let m = 0.5 * (lo + hi);
                if value(p, m).abs() <= 1e-10 * scale.max(f64::MIN_POSITIVE) {
                    // 丸めで g がちょうど 0 になる幅がある（1 − cos x は |x| < 1.05 × 10⁻⁸ で 0）: その幅の真ん中にする。
                    // 幅の端で分けると、点の片側だけで中身が ∞ になり、反対側は有限の大きな値で平らになる（#299）
                    let m = if value(p, m) == 0.0 { zero_run_center(&|t| one(p, t), xs[k - 1], m, x1) } else { m };
                    target.push(m);
                }
            }
        }
        if b.is_finite() && ys.last().is_some_and(|y| *y == 0.0) {
            target.push(b);
        }
    }
    // 端と、ほぼ同じ所の点を除く。区間の幅に比べてとても小さい点は 0 にそろえる（二分法で −1e−17 のようになる）
    // `fine` なら、端の数の ulp の 16 倍・二分法の詰め方（区間の幅の 2⁻⁸⁶ ほど）まで
    let (near, zero) = if fine { (16.0 * f64::EPSILON, 1e-24) } else { (1e-12, 1e-12) };
    let tiny = |x: f64| near * width.max(x.abs());
    // `fine` のとき、x と y が区別できる（間が ulp の 16 倍より広い）か
    let apart = |x: f64, y: f64| (x - y).abs() > near * x.abs().max(y.abs());
    let clean = |mut v: Vec<f64>| -> Vec<f64> {
        for x in v.iter_mut() {
            if x.abs() <= zero * width {
                *x = 0.0;
            }
        }
        if fine {
            v.retain(|&x| x > a && x < b && apart(x, a) && apart(x, b));
            v.sort_by(f64::total_cmp);
            v.dedup_by(|x, y| !apart(*x, *y));
        } else {
            v.retain(|&x| x > a + tiny(a) && x < b - tiny(b));
            v.sort_by(f64::total_cmp);
            v.dedup_by(|x, y| (*x - *y).abs() <= tiny(*y));
        }
        v
    };
    let singular = clean(singular);
    if singular.len() > MAX_POINTS {
        found.too_many_singular = true;
        return found;
    }
    let mut all = singular.clone();
    all.extend(clean(other));
    let mut all = clean(all);
    if all.len() > most || cut_short {
        found.dropped = true;
        // 飛ぶ・折れる所が多すぎる（floor を長い区間で積分した）: 発散しうる点だけで分ける
        all = singular;
    }
    found.points = all;
    found
}
