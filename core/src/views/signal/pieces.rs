//! 畳み込みの計算の芯（文書 25 の FV8）。式（`Expr`）も画面も知らない、数だけの純粋な関数。
//!
//! 1. 2 つの関数 $f, g$ を、跳び・折れ目（[`Source::marks`]）で分けた区間ごとの多項式（[`Cell`]。17 点のチェビシェフ補間を、
//!    末尾の係数と確かめの点が合うまで半分に割る）にする。端で発散する関数は、端へ向かって区間が細かくなる
//! 2. $h(x) = \int f(s)\,g(x-s)\,ds$ は、$f$ の区間と、裏返してずらした $g$ の区間を重ねた小区間ごとに、次数に合う点の数の
//!    ガウス・ルジャンドルの和で積む（多項式どうしの積なので、丸めの分しかずれない）
//! 3. $h$ の跳び・折れ目は、$f$ の跳びと $g$ の跳びの位置の和にしか無い。そこで分けて、$h$ も同じ区間ごとの多項式にする
//!
//! ∞ まで続く関数どうしは、範囲を倍々に広げ、足した分が消えるまで積む。消えなければ「収束しません」。
//! どこも途中で止めて続きから進められる（[`Halt::Pause`]。時計は読まない。使う側が `stop` で知らせる）

/// 補間の点の数
const N: usize = 17;
/// 発散する端へ向かう割り方の深さの上限（幅が $2^{-160}$ 倍）
const DEEP: u32 = 160;

/// 区間 $[a, b]$ の多項式 $\sum c_k T_k(t)$（$t \in [-1, 1]$）。空なら 0、`[NaN]` なら値が無い、`[∞]` なら端で発散していて積分できない
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub a: f64,
    pub b: f64,
    pub c: Vec<f64>,
    /// 値のずれの見積もり
    pub err: f64,
}

impl Cell {
    pub fn undefined(&self) -> bool {
        self.c.first().is_some_and(|c| !c.is_finite())
    }

    /// 積分できない所（幅がどんなに小さくても、含めば値が決まらない）
    fn singular(&self) -> bool {
        self.c.first().is_some_and(|c| c.is_infinite())
    }

    /// $t \in [-1, 1]$ での値
    fn local(&self, t: f64) -> f64 {
        let (mut b1, mut b2) = (0.0, 0.0);
        for &c in self.c.iter().skip(1).rev() {
            (b1, b2) = (c + 2.0 * t * b1 - b2, b1);
        }
        self.c.first().map_or(0.0, |c0| c0 + t * b1 - b2)
    }

    pub fn value(&self, x: f64) -> f64 {
        if self.undefined() {
            return f64::NAN;
        }
        self.local((((x - self.a) - (self.b - x)) / (self.b - self.a)).clamp(-1.0, 1.0))
    }

    /// $t$ のべきの係数（低い次数から）。末尾が小さい係数だけなので、直しても桁を失わない
    pub fn powers(&self) -> Vec<f64> {
        let n = self.c.len();
        let mut out = vec![0.0; n];
        let (mut before, mut now) = (vec![0.0; n], vec![0.0; n]);
        for (k, &c) in self.c.iter().enumerate() {
            let next = match k {
                0 => {
                    let mut v = vec![0.0; n];
                    v[0] = 1.0;
                    v
                }
                1 => {
                    let mut v = vec![0.0; n];
                    v[1] = 1.0;
                    v
                }
                _ => {
                    let mut v: Vec<f64> = before.iter().map(|b: &f64| -b).collect();
                    for j in 1..n {
                        v[j] += 2.0 * now[j - 1];
                    }
                    v
                }
            };
            for (o, v) in out.iter_mut().zip(&next) {
                *o += c * v;
            }
            before = std::mem::replace(&mut now, next);
        }
        out
    }
}

/// 目標の細かさ
#[derive(Debug, Clone, Copy)]
pub struct Goal {
    /// 区間の値の最大に対する、多項式の誤差の割合
    tol: f64,
    /// 関数の値のふつうの大きさ（区間ごとの |値| の真ん中の値。平均だと、Γ(x) の遠くの 10¹⁵⁵ に引きずられて、近くの 1 が 0 になる）
    size: f64,
    /// 計算する範囲の幅
    width: f64,
    /// 目に見えない面積の目安を、何倍にゆるめるか（1 からはじめる）
    loose: f64,
    /// 積分する関数か（面積が目に見えない区間は粗くてよい）。偽なら、値がそのまま描かれる
    integrand: bool,
}

/// 0 でない値の、真ん中の値（無ければ 0）
fn middle(mut v: Vec<f64>) -> f64 {
    v.retain(|x| x.is_finite() && *x > 0.0);
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

impl Goal {
    /// 値の最大が `top` の区間で許す誤差。小さい値の区間では割合をゆるめる: 誤差が $\sqrt{値}$ に比例するので、
    /// $e^{-x^2}$ の裾は、$e^{x^2/2}$ のように大きくなる相手と掛けても桁が残る
    fn room(&self, top: f64) -> f64 {
        let faint = if self.integrand { 1e-3 * self.tol * (self.size * top).sqrt() } else { 0.0 };
        (self.tol * top).max(faint)
    }
}

/// 途中で止まった理由
#[derive(Debug, Clone, PartialEq)]
pub enum Halt {
    /// 時間が来た（もう一度呼ぶと、続きから進む）
    Pause,
    /// 区間が多くなりすぎる（この範囲はあきらめる）
    Many,
    /// 計算できない
    Fail(Fail),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    /// 積分が ∞ まで足して収束しない（$x$ はその位置）
    Diverges(f64),
    /// どこにも値が無い（1 つ目の関数か 2 つ目か）
    Undefined(usize),
    /// 広げた区間が細かすぎて、収束を確かめられない
    Unsure,
}

/// 値と、そのずれの見積もり
type Rough = (f64, f64);

fn nodes() -> &'static [f64; N] {
    static T: std::sync::OnceLock<[f64; N]> = std::sync::OnceLock::new();
    T.get_or_init(|| std::array::from_fn(|j| (std::f64::consts::PI * (j as f64 + 0.5) / N as f64).cos()))
}

/// 節点の値から係数へ（$k$ 行 $j$ 列）
fn transform() -> &'static [[f64; N]; N] {
    static M: std::sync::OnceLock<[[f64; N]; N]> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        std::array::from_fn(|k| {
            let w = if k == 0 { 1.0 } else { 2.0 } / N as f64;
            std::array::from_fn(|j| w * (std::f64::consts::PI * k as f64 * (j as f64 + 0.5) / N as f64).cos())
        })
    })
}

/// 確かめの点: 端へ倍々に近づく点（細い山・見落とした跳び）と、中の半端な点。端からの距離は区間の半分を 1 とする
fn probes() -> &'static Vec<f64> {
    static P: std::sync::OnceLock<Vec<f64>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let mut v = vec![-0.7613, -0.4127, -0.0591, 0.2873, 0.6331];
        for k in [2, 4, 6, 9, 12, 16, 21, 27, 34] {
            let t = 1.0 - 1.37 * 0.5f64.powi(k);
            v.extend([t, -t]);
        }
        v
    })
}

/// 割る順番を待つ区間
#[derive(Debug, Clone)]
struct Todo {
    a: f64,
    b: f64,
    depth: u32,
    /// 親の区間の、末尾の係数の割合
    tail: f64,
    /// 親の区間の、値の最大 × 幅
    area: f64,
}

/// 区間を多項式にしていく途中（区間は左から順に終わる）
#[derive(Debug, Clone, Default)]
pub struct Resolver {
    todo: Vec<Todo>,
    pub done: Vec<Cell>,
}

impl Resolver {
    /// 並んだ点 `points` の間を、順に多項式にする
    pub fn new(points: &[f64]) -> Resolver {
        let todo = points.windows(2).rev().filter(|w| w[0] < w[1]).map(|w| Todo { a: w[0], b: w[1], depth: 0, tail: f64::INFINITY, area: f64::INFINITY }).collect();
        Resolver { todo, done: Vec::new() }
    }

    /// 全部の区間が終わるまで進める。`limit` は区間の数の上限（超えたら [`Halt::Many`]）
    pub fn run(&mut self, f: &mut dyn FnMut(&[f64]) -> Result<Vec<Rough>, Halt>, goal: Goal, limit: usize, stop: &dyn Fn() -> bool) -> Result<(), Halt> {
        while let Some(t) = self.todo.last().cloned() {
            if stop() {
                return Err(Halt::Pause);
            }
            if self.done.len() + self.todo.len() > limit {
                return Err(Halt::Many);
            }
            let found = resolve(f, &t, goal)?;
            self.todo.pop();
            match found {
                Ok((c, err)) => self.push(Cell { a: t.a, b: t.b, c, err }),
                Err((tail, area)) => {
                    let m = 0.5 * (t.a + t.b);
                    self.todo.push(Todo { a: m, b: t.b, depth: t.depth + 1, tail, area });
                    self.todo.push(Todo { a: t.a, b: m, depth: t.depth + 1, tail, area });
                }
            }
        }
        Ok(())
    }

    /// 同じ定数の続きなら、前の区間を延ばす（0 の区間・階段の平らな所）
    fn push(&mut self, c: Cell) {
        if let Some(p) = self.done.last_mut() {
            let same = c.c.is_empty() && p.c.is_empty() || (c.undefined() && p.undefined());
            if same && p.b == c.a {
                p.b = c.b;
                p.err = p.err.max(c.err);
                return;
            }
        }
        self.done.push(c);
    }
}

/// 1 つの区間の係数と、ずれの見積もり。まだ粗ければ `Err((末尾の割合, 値の最大 × 幅))`
fn resolve(f: &mut dyn FnMut(&[f64]) -> Result<Vec<Rough>, Halt>, t: &Todo, goal: Goal) -> Result<Result<(Vec<f64>, f64), (f64, f64)>, Halt> {
    let (mid, half) = (0.5 * (t.a + t.b), 0.5 * (t.b - t.a));
    // 近いほうの端から測る（端のすぐそばで桁を失わない）
    let place = |u: f64| if u < 0.0 { t.a + half * (1.0 + u) } else { t.b - half * (1.0 - u) };
    let ulp = 4.0 * f64::EPSILON * t.a.abs().max(t.b.abs());
    let tests: Vec<f64> = probes().iter().copied().filter(|u| half * (1.0 - u.abs()) > ulp).collect();
    let mut xs: Vec<f64> = nodes().iter().map(|&u| place(u)).collect();
    xs.extend(tests.iter().map(|&u| place(u)));
    let mut ys = f(&xs)?;
    // ちょうど 1 点だけの穴（sin x / x の 0）は、すぐ隣の値にする
    let holes: Vec<usize> = (0..ys.len()).filter(|&k| !ys[k].0.is_finite()).collect();
    if !holes.is_empty() && holes.len() < ys.len() / 2 {
        let near: Vec<f64> = holes.iter().map(|&k| xs[k] + 1e-7 * half * if xs[k] < mid { 1.0 } else { -1.0 }).collect();
        for (&k, y) in holes.iter().zip(f(&near)?) {
            ys[k] = y;
        }
    }
    let bad = ys.iter().filter(|y| !y.0.is_finite()).count();
    // 描く値は、画面の幅の 10⁻⁹ より細かい区間には分けない（ln|x| の 0 のまわり）
    let last = half <= ulp || if goal.integrand { t.depth >= DEEP } else { half <= 1e-9 * goal.width };
    if bad == ys.len() {
        return Ok(Ok((vec![f64::NAN], 0.0)));
    }
    if bad > 0 {
        // 値の有る所と無い所の境目。幅が丸めの大きさになったら、面積には数えない（描く値なら、値なしの側に入れる）
        return Ok(if last { Ok((if goal.integrand { Vec::new() } else { vec![f64::NAN] }, 0.0)) } else { Err((1.0, f64::INFINITY)) });
    }
    let top = ys.iter().fold(0.0f64, |m, y| m.max(y.0.abs()));
    // 値の揺れ: 足し算で失う桁と、位置 x の丸めの分のずれ（極のすぐそばでは、x の最後の桁で値が大きく変わる）
    let noise = (ys.iter().fold(0.0f64, |m, y| if y.1 > m { y.1 } else { m })).max(if ulp <= 0.005 * half { 4.0 * ulp / half * top } else { 0.0 });
    if top == 0.0 || goal.integrand && top <= 1e-30 * goal.size {
        return Ok(Ok((Vec::new(), top)));
    }
    let mut c: Vec<f64> = transform().iter().map(|row| row.iter().zip(&ys).map(|(w, y)| w * y.0).sum()).collect();
    let tail = c[N - 4..].iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let miss = {
        let cell = Cell { a: -1.0, b: 1.0, c: c.clone(), err: 0.0 };
        tests.iter().zip(&ys[N..]).fold(0.0f64, |m, (&u, y)| m.max((cell.local(u) - y.0).abs()))
    };
    let rough = tail.max(0.05 * miss);
    // 中に極があると、近くの確かめの点だけが桁違いに大きい。値の揺れとは見なさない
    let noise = if miss > 0.3 * top { 0.0 } else { noise };
    let room = goal.room(top).max(noise);
    let share = rough / top;
    // 値そのものの揺れ（打ち消し合いで桁を失った式）は、割っても減らない
    let stuck = share <= 1e-7 && t.tail <= 4.0 * share && t.depth > 3;
    // 端へ向かって細かくなった、面積も値も目に見えない区間（√x・1/√x の 0 のまわり）
    let area = half * top;
    let tiny = goal.integrand && t.depth >= 10 && area <= 10.0 * goal.tol * goal.loose * goal.size * goal.width || goal.integrand && half <= 1e-8 * goal.width && top <= 1e-7 * goal.size;
    // 片方の端で桁違いに小さい区間（e^{−x²} の [4, 8]）は、小さい側の桁が残るように、もっと分ける（大きくなる相手と掛けるため）
    let side = |ks: std::ops::Range<usize>| ys[ks].iter().fold(0.0f64, |m, y| m.max(y.0.abs()));
    let steep = t.depth < 8 && side(0..5).min(side(N - 5..N)) < 1e-3 * top;
    if !goal.integrand && last && rough > room.max(1e-4 * top) {
        // これ以上分けても値が定まらない（ln|x| の 0 のそば。そこでは積分が発散する）
        return Ok(Ok((vec![f64::NAN], 0.0)));
    }
    if !steep && rough <= room || stuck || tiny || (last && (!goal.integrand || area <= 1e-6 * goal.size * goal.width)) {
        while c.last().is_some_and(|v| v.abs() <= 0.1 * room) {
            c.pop();
        }
        return Ok(Ok((c, rough.max(0.1 * room))));
    }
    // 割っても割っても面積が消えない（1/x の 0 のまわり）: 積分できない
    let endless = goal.integrand && t.depth > 45 && area >= 0.97 * t.area;
    Ok(if last || endless { Ok((vec![f64::INFINITY], 0.0)) } else { Err((share, area)) })
}

/// ガウス・ルジャンドルの節点と重み（$n$ 点）
fn gauss(n: usize) -> &'static [(f64, f64)] {
    static T: std::sync::OnceLock<Vec<Vec<(f64, f64)>>> = std::sync::OnceLock::new();
    &T.get_or_init(|| {
        (0..=N)
            .map(|n| {
                (0..n)
                    .map(|k| {
                        let mut x = (std::f64::consts::PI * (k as f64 + 0.75) / (n as f64 + 0.5)).cos();
                        let mut d = 1.0;
                        for _ in 0..100 {
                            let (mut p0, mut p1) = (1.0, x);
                            for j in 2..=n {
                                (p0, p1) = (p1, ((2 * j - 1) as f64 * x * p1 - (j - 1) as f64 * p0) / j as f64);
                            }
                            d = n as f64 * (x * p1 - p0) / (x * x - 1.0);
                            let step = p1 / d;
                            x -= step;
                            if step.abs() < 1e-16 {
                                break;
                            }
                        }
                        (x, 2.0 / ((1.0 - x * x) * d * d))
                    })
                    .collect()
            })
            .collect()
    })[n]
}

/// 畳み込む関数 1 つ（使う側が用意する）
pub trait Source {
    fn eval(&self, xs: &[f64]) -> Vec<f64>;
    /// 値のずれの見積もり（もとの式で計算するなら 0。前の畳み込みの表なら、その分）
    fn grain(&self, _xs: &[f64]) -> f64 {
        0.0
    }
    /// 区間 $[a, b]$ の中の、跳び・折れ目・発散する所（余分があってもよい。値は同じになる）
    fn marks(&self, a: f64, b: f64) -> Vec<f64>;
    /// 数直線の全部での、くり返しでない跳び・折れ目と、細い山の中心・両側
    fn far_marks(&self) -> Vec<f64>;
}

/// 関数 1 つを、使う範囲だけ多項式にしたもの
pub struct Side {
    source: Box<dyn Source>,
    /// ここより左・右では、いつも 0（無ければ ∓∞）
    pub lo: f64,
    pub hi: f64,
    far: Vec<f64>,
    /// 今までに用意した範囲（空なら `None`）
    ready: Option<(f64, f64)>,
    pub cells: Vec<Cell>,
    /// 用意した範囲の跳び・折れ目
    pub marks: Vec<f64>,
    /// 用意している途中の範囲
    work: Option<(f64, f64, Resolver)>,
    /// 値のふつうの大きさ（初めに用意した範囲で決める。0 なら、まだ分からない）
    size: f64,
    /// 面積の小さい所を粗くした割合（[`Goal::loose`]）
    pub loose: f64,
}

/// 0 から倍々に離れる点と `inner` の点で分けた、$[a, b]$ の分け方
fn grid(a: f64, b: f64, inner: &[f64]) -> Vec<f64> {
    let mut v = vec![a, b];
    v.extend(inner.iter().copied().filter(|m| *m > a && *m < b));
    let top = a.abs().max(b.abs());
    let mut p = 1.0;
    while p < top {
        v.extend([p, -p].into_iter().filter(|m| *m > a && *m < b));
        p *= 2.0;
    }
    if a < 0.0 && b > 0.0 {
        v.push(0.0);
    }
    v.sort_by(f64::total_cmp);
    // 丸めの分だけ違う点は 1 つに（端は残す）
    let mut out: Vec<f64> = Vec::with_capacity(v.len());
    for x in v {
        match out.last() {
            Some(&p) if x - p <= 8.0 * f64::EPSILON * x.abs().max(p.abs()) => {}
            _ => out.push(x),
        }
    }
    if let Some(l) = out.last_mut() {
        *l = b;
    }
    out
}

impl Side {
    pub fn new(source: Box<dyn Source>) -> Side {
        let mut far = source.far_marks();
        far.retain(|m| m.is_finite());
        far.sort_by(f64::total_cmp);
        far.dedup();
        // 端の外がずっと 0 なら、そこを端にする。0 の続く間は内側へ詰める
        let zero = |xs: Vec<f64>| source.eval(&xs).iter().all(|v| *v == 0.0);
        // 外側は、近いほうから 0 が続いた後なら値が無くてもよい（e^{−x} 𝟏(x ≥ 0) は、遠い左で ∞ · 0 になって値が出ない）
        let gone = |xs: Vec<f64>| {
            let ys = source.eval(&xs);
            let near = ys.iter().take_while(|v| **v == 0.0).count();
            near > 40 && ys[near..].iter().all(|v| *v == 0.0 || v.is_nan())
        };
        let out = |m: f64, d: f64| -> Vec<f64> { (-60..200).map(|k| m + d * 1.0137 * 2f64.powf(k as f64 * 0.5) * m.abs().max(1.0)).filter(|x| *x != m).collect() };
        let between = |p: f64, q: f64| -> Vec<f64> { (1..64).map(|k| p + (q - p) * (k as f64 + 0.137) / 64.2).chain((3..40).flat_map(|k| [p + (q - p) * 0.5f64.powi(k), q - (q - p) * 0.5f64.powi(k)])).filter(|x| *x > p && *x < q).collect() };
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        if let (Some(&first), Some(&last)) = (far.first(), far.last()) {
            if gone(out(first, -1.0)) {
                lo = first;
                for w in far.windows(2) {
                    if !zero(between(w[0], w[1])) {
                        break;
                    }
                    lo = w[1];
                }
            }
            if gone(out(last, 1.0)) {
                hi = last;
                for w in far.windows(2).rev() {
                    if w[0] < lo || !zero(between(w[0], w[1])) {
                        break;
                    }
                    hi = w[0];
                }
            }
        }
        Side { source, lo, hi, far, ready: None, cells: Vec::new(), marks: Vec::new(), work: None, size: 0.0, loose: 1.0 }
    }

    /// 0 でない値の出る範囲（裾が消える関数は、消えた所まで。どこまでも続くなら ∓∞）
    pub fn extent(&self) -> (f64, f64) {
        let lo = self.cells.first().filter(|c| c.c.is_empty() && self.lo.is_infinite()).map_or(self.lo, |c| c.b);
        let hi = self.cells.last().filter(|c| c.c.is_empty() && self.hi.is_infinite()).map_or(self.hi, |c| c.a);
        (lo, hi)
    }

    /// くり返しでない跳び・折れ目
    pub fn far_marks(&self) -> &[f64] {
        &self.far
    }

    /// $[a, b]$ を多項式にする（もう用意した分は使い回す）
    pub fn cover(&mut self, a: f64, b: f64, tol: f64, limit: usize, stop: &dyn Fn() -> bool) -> Result<(), Halt> {
        let (a, b) = (a.max(self.lo), b.min(self.hi));
        if !(a < b) {
            return Ok(());
        }
        loop {
            if self.work.is_none() {
                let next = match self.ready {
                    None => (a, b),
                    Some((_, r)) if r < b => (r, b),
                    Some((l, _)) if l > a => (a, l),
                    Some(_) => return Ok(()),
                };
                let mut inner = self.source.marks(next.0, next.1);
                inner.extend(&self.far);
                inner.retain(|m| *m >= next.0 && *m <= next.1);
                let points = grid(next.0, next.1, &inner);
                self.marks.extend(inner);
                self.work = Some((next.0, next.1, Resolver::new(&points)));
            }
            if self.size == 0.0 {
                self.size = self.mean(a, b);
            }
            let goal = Goal { tol, size: self.size, width: b - a, loose: self.loose, integrand: true };
            let source = &self.source;
            let (p, q, r) = self.work.as_mut().expect("用意する範囲");
            let mut f = |xs: &[f64]| {
                let grain = source.grain(xs);
                Ok(source.eval(xs).into_iter().map(|v| (v, 2e-15 * v.abs() + grain)).collect())
            };
            match r.run(&mut f, goal, limit, stop) {
                Err(Halt::Many) => {
                    self.work = None;
                    // 限りなく速く振れる所（sin(1/x) の 0）: 面積の小さい所を粗くして、やり直す
                    if limit >= SIDE_CELLS && self.loose < 1e5 {
                        self.loose *= 100.0;
                        continue;
                    }
                    return Err(Halt::Many);
                }
                other => other?,
            }
            let (p, q, cells) = (*p, *q, std::mem::take(&mut r.done));
            self.work = None;
            match self.ready {
                Some((l, _)) if q == l => {
                    self.cells.splice(0..0, cells);
                }
                _ => self.cells.extend(cells),
            }
            self.marks.sort_by(f64::total_cmp);
            self.marks.dedup();
            self.ready = Some(self.ready.map_or((p, q), |(l, r)| (l.min(p), r.max(q))));
        }
    }

    /// |値| のふつうの大きさ（小さめに見積もる分には、区間が増えるだけ）
    fn mean(&self, a: f64, b: f64) -> f64 {
        let mut points = grid(a, b, &self.far);
        points.retain(|p| p.is_finite());
        // 跳びの間・倍々の区間ごとに同じ数の点を取る（広い範囲の中の細い山を落とさない）
        let mut sizes = Vec::new();
        // 原点と跳びのそばの大きさ（e^{x²/2} は、範囲の端の 10¹⁰⁰ でなく、まん中の 1 を物差しにする）
        let mut near = 0.0f64;
        for w in points.windows(2) {
            let xs: Vec<f64> = (0..7).map(|k| w[0] + (w[1] - w[0]) * (k as f64 + 0.41) / 7.0).collect();
            let ys = self.source.eval(&xs);
            let fine: Vec<f64> = ys.iter().map(|v| v.abs()).filter(|v| v.is_finite()).collect();
            if !fine.is_empty() {
                let m = fine.iter().sum::<f64>() / fine.len() as f64;
                sizes.push(m);
                if w[0].abs().max(w[1].abs()) <= 2.0 || (self.far.contains(&w[0]) && self.far.contains(&w[1])) {
                    near = near.max(m);
                }
            }
        }
        let all = middle(sizes);
        if near > 0.0 { all.min(near) } else { all }
    }

    /// 値の大きさの目安（$[a, b]$ の 48 点）
    fn reach(&self, a: f64, b: f64) -> f64 {
        let (a, b) = (a.max(self.lo), b.min(self.hi));
        if !(a < b) {
            return 0.0;
        }
        let xs: Vec<f64> = (0..48).map(|k| a + (b - a) * (k as f64 + 0.41) / 48.0).collect();
        self.source.eval(&xs).iter().fold(0.0, |m, v| if v.is_finite() { m.max(v.abs()) } else { f64::INFINITY })
    }
}

/// 重なりの小区間 1 つ: $s \in [p, q]$ と、$f$ の区間・$g$ の区間の番号
pub struct Panel {
    pub p: f64,
    pub q: f64,
    i: usize,
    j: usize,
}

/// $\int_{l}^{r} f(s) g(x - s)\,ds$ の小区間（用意した区間どうしの重なり）
pub fn panels(f: &Side, g: &Side, x: f64, l: f64, r: f64) -> Vec<Panel> {
    let (fc, gc) = (&f.cells, &g.cells);
    let l = l.max(f.lo).max(x - g.hi);
    let r = r.min(f.hi).min(x - g.lo);
    let mut out = Vec::new();
    if !(l < r) || fc.is_empty() || gc.is_empty() {
        return out;
    }
    let mut i = fc.partition_point(|c| c.b <= l);
    // s が増えると x − s は減る
    let mut j = gc.partition_point(|c| x - c.a > l).min(gc.len());
    let mut p = l;
    while p < r && i < fc.len() && j > 0 {
        let q = fc[i].b.min(x - gc[j - 1].a).min(r);
        if q > p {
            out.push(Panel { p, q, i, j: j - 1 });
            p = q;
        }
        if fc[i].b <= p {
            i += 1;
        }
        if x - gc[j - 1].a <= p {
            j -= 1;
        }
    }
    out
}

/// 重なりの積分・絶対値の和・多項式のずれの分
fn overlap(f: &Side, g: &Side, x: f64, l: f64, r: f64) -> (f64, f64, f64) {
    let (mut sum, mut lost, mut size, mut err) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let slack = 1e-13 * x.abs().max(1e-3);
    for n in panels(f, g, x, l, r) {
        let (a, b) = (&f.cells[n.i], &g.cells[n.j]);
        if a.c.is_empty() || b.c.is_empty() {
            continue;
        }
        if a.undefined() || b.undefined() {
            // 端の丸めで触れただけなら数えない
            if n.q - n.p <= slack && !a.singular() && !b.singular() {
                continue;
            }
            return (f64::NAN, f64::NAN, f64::NAN);
        }
        let (mid, half) = (0.5 * (n.p + n.q), 0.5 * (n.q - n.p));
        for &(t, w) in gauss((a.c.len() + b.c.len()).div_ceil(2).clamp(1, N)) {
            let s = mid + half * t;
            let (p, q) = (a.value(s), b.value(x - s));
            let v = w * half * p * q;
            err += w * half * (p.abs() * b.err + q.abs() * a.err);
            size += v.abs();
            let y = v - lost;
            let n = sum + y;
            lost = (n - sum) - y;
            sum = n;
        }
    }
    (sum, size, err)
}

/// 結果の片側の外
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Beyond {
    Zero,
    /// 計算していない
    Open,
}

/// 畳み込みの結果（$[lo, hi]$ の区間ごとの多項式）
#[derive(Debug, Clone)]
pub struct Table {
    pub cells: Vec<Cell>,
    pub lo: f64,
    pub hi: f64,
    /// まん中の（画面に余裕を付けた）範囲の幅
    pub width: f64,
    pub below: Beyond,
    pub above: Beyond,
    /// ∞ までの積分を、振動の小さくなった所で打ち切った
    pub cut: bool,
    /// 限りなく速く振れる所を、粗く計算した
    pub rough: bool,
}

impl Table {
    /// 値が分かっている位置か（計算した範囲の中か、ずっと 0 の側）
    pub fn knows(&self, x: f64) -> bool {
        (x >= self.lo || self.below == Beyond::Zero) && (x <= self.hi || self.above == Beyond::Zero)
    }

    pub fn value(&self, x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        if x < self.lo {
            return if self.below == Beyond::Zero { 0.0 } else { f64::NAN };
        }
        if x > self.hi {
            return if self.above == Beyond::Zero { 0.0 } else { f64::NAN };
        }
        let k = self.cells.partition_point(|c| c.b < x);
        self.cells.get(k).map_or(f64::NAN, |c| c.value(x))
    }
}

/// 倍々に広げて確かめる 1 つの向き
#[derive(Clone, Default)]
struct Walk {
    /// 今までに足した所（0 からの距離）
    reach: f64,
    /// 広げた分（位置ごとの大きさの最大）の列
    shells: Vec<f64>,
    done: bool,
}

/// 計算する $x$ の範囲 1 つの、積分の範囲
#[derive(Clone)]
struct Domain {
    x0: f64,
    x1: f64,
    left: Walk,
    right: Walk,
    /// 今までの、絶対値の和（調べる位置ごと）
    sums: Vec<f64>,
    ready: bool,
}

/// 結果を作っている途中
pub struct Convolution {
    pub f: Side,
    pub g: Side,
    tol: f64,
    x0: f64,
    x1: f64,
    domain: Option<Domain>,
    work: Option<Resolver>,
    /// まん中の範囲の結果と、左右に倍々に広げた分
    cells: Vec<Cell>,
    lo: f64,
    hi: f64,
    /// 0: まん中、1: 右へ、2: 左へ、3: 終わり
    stage: u8,
    step: u32,
    quiet: u32,
    below: Beyond,
    above: Beyond,
    cut: bool,
    /// 余裕の付いた範囲か（関数が速く振れていたら、時間をかけずに [`Halt::Many`] を返す）
    spare: bool,
}

/// 関数を用意する区間の数の上限（振動しながらゆっくり小さくなる関数を、∞ まで追わないため）
const SIDE_CELLS: usize = 1 << 13;
/// ∞ まで追うときに、足してよい区間の数
const TAIL_CELLS: usize = 1000;
/// まん中の範囲の、結果の区間の数の上限
const MAIN_CELLS: usize = 1500;
/// 画面の外へ広げる 1 回の、結果の区間の数の上限
const OUTER_CELLS: usize = 24;
/// 画面の外へ広げる回数
const OUTER: u32 = 24;

impl Convolution {
    /// $x \in [x_0, x_1]$（画面の範囲に余裕を付けたもの）で計算する。`tol` は多項式の目標の割合
    /// `spare` は、この範囲が見えている所より広いか（だめなら、使う側が狭い範囲でやり直す）
    pub fn new(f: Box<dyn Source>, g: Box<dyn Source>, x0: f64, x1: f64, tol: f64, spare: bool) -> Convolution {
        let (f, g) = (Side::new(f), Side::new(g));
        // 値の出る範囲が有限で、画面より少し広いだけなら、全部を計算する
        let (lo, hi) = (f.lo + g.lo, f.hi + g.hi);
        let wide = 16.0 * (x1 - x0);
        let x0 = if lo.is_finite() && (lo > x0 || x0 - lo < wide) { lo } else { x0 };
        let x1 = if hi.is_finite() && (hi < x1 || hi - x1 < wide) { hi } else { x1 };
        let (x0, x1) = if x0 < x1 { (x0, x1) } else { (lo, lo) };
        Convolution {
            below: if x0 <= lo { Beyond::Zero } else { Beyond::Open },
            above: if x1 >= hi { Beyond::Zero } else { Beyond::Open },
            f,
            g,
            tol,
            x0,
            x1,
            domain: None,
            work: None,
            cells: Vec::new(),
            lo: x0,
            hi: x1,
            stage: 0,
            step: 0,
            quiet: 0,
            cut: false,
            spare,
        }
    }

    /// 今までにできた結果。計算していない所は「値なし」の区間
    pub fn table(&self) -> Table {
        let mut cells = self.cells.clone();
        if self.stage == 0 {
            if let Some(w) = &self.work {
                cells = w.done.clone();
            }
            let from = cells.last().map_or(self.x0, |c| c.b);
            if from < self.x1 {
                cells.push(Cell { a: from, b: self.x1, c: vec![f64::NAN], err: 0.0 });
            }
        }
        Table { cells, lo: self.lo, hi: self.hi, width: self.x1 - self.x0, below: self.below, above: self.above, cut: self.cut, rough: self.f.loose.max(self.g.loose) > 1.0 }
    }

    /// まん中の範囲のどこまで終わったか（0〜1）
    pub fn progress(&self) -> f64 {
        match (self.stage, &self.work) {
            (0, Some(w)) => w.done.last().map_or(0.0, |c| (c.b - self.x0) / (self.x1 - self.x0)),
            (0, None) => 0.0,
            _ => 1.0,
        }
    }

    /// 最後まで進める（`Halt::Pause` なら、もう一度呼ぶと続きから）
    pub fn run(&mut self, stop: &dyn Fn() -> bool) -> Result<(), Halt> {
        loop {
            let (a, b) = match self.stage {
                0 if self.x0 >= self.x1 => {
                    self.stage = 3;
                    return Ok(());
                }
                0 => (self.x0, self.x1),
                // 1 点の計算が重い（振動を遠くまで追った）ときは、画面の外へ広げない
                1 if self.f.cells.len() + self.g.cells.len() > 1500 => {
                    self.stage = 3;
                    continue;
                }
                1 if self.above == Beyond::Zero || self.step >= OUTER => {
                    (self.stage, self.step, self.quiet) = (2, 0, 0);
                    continue;
                }
                2 if self.below == Beyond::Zero || self.step >= OUTER => {
                    self.stage = 3;
                    continue;
                }
                1 => (self.hi, (self.hi + self.hi.abs().max(self.x1 - self.x0)).min(self.f.hi + self.g.hi)),
                2 => ((self.lo - self.lo.abs().max(self.x1 - self.x0)).max(self.f.lo + self.g.lo), self.lo),
                _ => return Ok(()),
            };
            match self.region(a, b, stop) {
                Ok(cells) => {
                    let zero = cells.iter().all(|c| c.c.is_empty());
                    match self.stage {
                        0 => {
                            self.cells = cells;
                            if self.cells.iter().all(Cell::undefined) {
                                return Err(Halt::Fail(self.undefined()));
                            }
                            self.stage = 1;
                        }
                        side => {
                            // 続けて 3 回 0 なら、その先もずっと 0
                            self.quiet = if zero { self.quiet + 1 } else { 0 };
                            let far = |s: &Side| s.far.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                            let past = a.abs().max(b.abs()) > 4.0 * (far(&self.f) + far(&self.g));
                            self.step += 1;
                            if side == 1 {
                                self.hi = b;
                                self.cells.extend(cells);
                                if (self.quiet >= 3 && past) || b >= self.f.hi + self.g.hi {
                                    self.above = Beyond::Zero;
                                }
                            } else {
                                self.lo = a;
                                self.cells.splice(0..0, cells);
                                if (self.quiet >= 3 && past) || a <= self.f.lo + self.g.lo {
                                    self.below = Beyond::Zero;
                                }
                            }
                        }
                    }
                }
                Err(Halt::Pause) => return Err(Halt::Pause),
                Err(e) if self.stage == 0 => return Err(e),
                // 画面の外は、できる所まで
                Err(_) => {
                    (self.domain, self.work) = (None, None);
                    self.step = OUTER;
                }
            }
        }
    }

    /// どちらの関数の値が無いか
    fn undefined(&self) -> Fail {
        let none = |s: &Side| s.cells.iter().filter(|c| c.undefined()).map(|c| c.b - c.a).sum::<f64>();
        Fail::Undefined(if none(&self.f) >= none(&self.g) { 0 } else { 1 })
    }

    /// $x \in [a, b]$ の結果
    fn region(&mut self, a: f64, b: f64, stop: &dyn Fn() -> bool) -> Result<Vec<Cell>, Halt> {
        self.widen(a, b, stop)?;
        let (l, r) = self.limits();
        let inside = |s: &Side| s.cells.iter().filter(|c| c.b > a && c.a < b).count();
        if self.stage == 0 && self.spare && inside(&self.f).max(inside(&self.g)) > MAIN_CELLS {
            return Err(Halt::Many);
        }
        if self.work.is_none() {
            let mut inner = Vec::new();
            for p in &self.f.marks {
                for q in &self.g.marks {
                    let m = p + q;
                    if m > a && m < b {
                        inner.push(m);
                    }
                }
            }
            if self.stage == 0 {
                inner.extend((1..8).map(|k| a + (b - a) * k as f64 / 8.0));
            }
            self.work = Some(Resolver::new(&grid(a, b, &inner)));
        }
        let (f, g) = (&self.f, &self.g);
        let work = self.work.as_mut().expect("結果の区間");
        let mut h = |xs: &[f64]| {
            let one = |&x: &f64| {
                let (v, size, err) = overlap(f, g, x, l, r);
                (v, 2e-15 * size + err)
            };
            Ok(xs.iter().map(one).collect())
        };
        // 画面の外は、見えないので粗くてよい（値の行の桁には足りる）
        let goal = Goal { tol: if self.stage == 0 { self.tol } else { self.tol.max(1e-8) }, size: 0.0, width: b - a, loose: 1.0, integrand: false };
        work.run(&mut h, goal, if self.stage == 0 { MAIN_CELLS } else { OUTER_CELLS }, stop)?;
        let done = settle(std::mem::take(&mut work.done));
        (self.work, self.domain) = (None, None);
        Ok(done)
    }

    /// 今の範囲で積む $s$ の区間
    fn limits(&self) -> (f64, f64) {
        self.domain.as_ref().map_or((f64::NEG_INFINITY, f64::INFINITY), |d| (-d.left.reach, d.right.reach))
    }

    /// $x \in [x_0, x_1]$ の積分に要る範囲の $f, g$ を用意する
    fn widen(&mut self, x0: f64, x1: f64, stop: &dyn Fn() -> bool) -> Result<(), Halt> {
        // 調べる位置（端と中の 5 つ。半端な所にする）
        let at: [f64; 5] = [0.0, 0.271, 0.503, 0.739, 1.0].map(|t| x0 + (x1 - x0) * t);
        if self.domain.as_ref().is_none_or(|d| (d.x0, d.x1) != (x0, x1)) {
            // 初めの広さ: くり返しでない跳びが全部入る所まで
            let far = |s: &Side| s.far.iter().fold(1.0f64, |m, v| m.max(v.abs()));
            let first = 2.0 * (far(&self.f).max(far(&self.g) + x0.abs().max(x1.abs())));
            let walk = |open: bool| Walk { reach: if open { first } else { f64::INFINITY }, shells: Vec::new(), done: !open };
            // 左の端は max(f.lo, x − g.hi)、右の端は min(f.hi, x − g.lo)
            let left = walk(self.f.lo.is_infinite() && self.g.hi.is_infinite());
            let right = walk(self.f.hi.is_infinite() && self.g.lo.is_infinite());
            self.domain = Some(Domain { x0, x1, left, right, sums: Vec::new(), ready: false });
        }
        let mut d = self.domain.clone().expect("積分の範囲");
        if d.ready {
            return Ok(());
        }
        let tol = self.tol;
        if d.sums.is_empty() {
            let l = self.f.lo.max(x0 - self.g.hi).max(-d.left.reach);
            let r = self.f.hi.min(x1 - self.g.lo).min(d.right.reach);
            self.f.cover(l, r, tol, SIDE_CELLS, stop)?;
            self.g.cover(x0 - r, x1 - l, tol, SIDE_CELLS, stop)?;
            d.sums = at.iter().map(|&x| overlap(&self.f, &self.g, x, l, r).1).collect();
            self.domain = Some(d.clone());
        }
        for right in [true, false] {
            loop {
                let w = if right { &d.right } else { &d.left };
                if w.done {
                    break;
                }
                let (p, q) = (w.reach, 2.0 * w.reach);
                let (l, r) = if right { (p, q) } else { (-q, -p) };
                let size = d.sums.iter().fold(0.0f64, |m, s| m.max(*s));
                // もう消えている尾は、区間にせずに終える（e^{−x²} の相手が速く振れていても追わない）
                let rough = self.f.reach(l, r) * self.g.reach(x0 - r, x1 - l) * (r - l);
                let gone = rough <= 1e-18 * size || rough == 0.0;
                let before = self.f.cells.len() + self.g.cells.len();
                let shell = if gone {
                    Ok(vec![(0.0, 0.0, 0.0); at.len()])
                } else {
                    let ready = self.f.cover(l, r, tol, TAIL_CELLS, stop).and_then(|()| self.g.cover(x0 - r, x1 - l, tol, TAIL_CELLS, stop));
                    match ready {
                        Err(Halt::Pause) => return Err(Halt::Pause),
                        Err(_) => Err(()),
                        Ok(()) => Ok(at.iter().map(|&x| overlap(&self.f, &self.g, x, l, r)).collect::<Vec<_>>()),
                    }
                };
                // 振動を追うのに区間がたくさん要る範囲か
                let dear = self.f.cells.len() + self.g.cells.len() > before + 100;
                let w = if right { &mut d.right } else { &mut d.left };
                match shell {
                    Ok(v) => {
                        w.reach = q;
                        w.shells.push(v.iter().fold(0.0, |m, s| m.max(s.0.abs())));
                        let part = v.iter().fold(0.0f64, |m, s| m.max(s.1));
                        for (s, t) in d.sums.iter_mut().zip(&v) {
                            *s += t.1;
                        }
                        // 1 回で消えたように見えても、もう 1 回広げて確かめる
                        let small = |k: usize| w.shells.len() > k && w.shells[w.shells.len() - 1 - k] <= 1e-15 * size;
                        let faint = w.shells.len() > 2 && w.shells.iter().rev().take(2).all(|t| *t <= 3e-7 * size) && fades(&w.shells);
                        if dear && faint {
                            // 振動が打ち消し合って十分小さい。その先は追わない
                            w.done = true;
                            self.cut = true;
                        } else if small(0) && small(1) && part <= 1e-13 * size.max(f64::MIN_POSITIVE) || part == 0.0 && small(1) {
                            w.done = true;
                        } else if stays(&w.shells) {
                            return Err(Halt::Fail(Fail::Diverges(at[2])));
                        } else if w.shells.len() > 90 {
                            return Err(Halt::Fail(Fail::Unsure));
                        }
                    }
                    Err(()) => {
                        // 区間が多すぎて先へ進めない: 振動が打ち消し合って、もう十分小さければ、そこで打ち切る
                        let last = w.shells.iter().rev().take(2).fold(0.0f64, |m, v| m.max(*v));
                        if w.shells.len() < 3 {
                            return Err(Halt::Fail(Fail::Unsure));
                        }
                        if last > 1e-6 * size {
                            return Err(Halt::Fail(if fades(&w.shells) { Fail::Unsure } else { Fail::Diverges(at[2]) }));
                        }
                        w.done = true;
                        self.cut = true;
                    }
                }
                self.domain = Some(d.clone());
            }
        }
        d.ready = true;
        self.domain = Some(d);
        Ok(())
    }
}

/// 値より、ずれの見積もりのほうが大きい区間を調べる: ずれが、いちばん近い確かな区間の値より小さければ、消えていく裾（そのままでよい）。
/// 大きければ、値が分からない（$e^{-x^2} \ast e^{x^2/2}$ の遠く。黙って 0 と書かずに、値なしにする）
fn settle(mut cells: Vec<Cell>) -> Vec<Cell> {
    let top = |c: &Cell| c.c.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let sure: Vec<Option<f64>> = cells.iter().map(|c| (!c.undefined() && c.err <= 1e-3 * top(c)).then(|| top(c))).collect();
    for k in 0..cells.len() {
        if sure[k].is_some() || cells[k].undefined() {
            continue;
        }
        let near = sure[..k].iter().rev().find_map(|s| *s).into_iter().chain(sure[k..].iter().find_map(|s| *s)).fold(0.0, f64::max);
        if near > 0.0 && cells[k].err > near {
            cells[k].c = vec![f64::NAN];
        }
    }
    cells
}

/// 倍々に広げて足した分が、小さくならない（続けて 8 回）
fn stays(shells: &[f64]) -> bool {
    let n = shells.len();
    n > 9 && shells[n - 9..].windows(2).all(|w| w[1] >= 0.97 * w[0] && w[0] > 0.0)
}

/// 広げた分が、だんだん小さくなっている
fn fades(shells: &[f64]) -> bool {
    let n = shells.len();
    n >= 3 && shells[n - 1] < 0.7 * shells[n - 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Plain<F: Fn(f64) -> f64>(F, Vec<f64>);

    impl<F: Fn(f64) -> f64> Source for Plain<F> {
        fn eval(&self, xs: &[f64]) -> Vec<f64> {
            xs.iter().map(|&x| self.0(x)).collect()
        }
        fn marks(&self, a: f64, b: f64) -> Vec<f64> {
            self.1.iter().copied().filter(|m| *m >= a && *m <= b).collect()
        }
        fn far_marks(&self) -> Vec<f64> {
            self.1.clone()
        }
    }

    fn side(f: impl Fn(f64) -> f64 + 'static, marks: &[f64]) -> Box<dyn Source> {
        Box::new(Plain(f, marks.to_vec()))
    }

    fn run(f: Box<dyn Source>, g: Box<dyn Source>, x0: f64, x1: f64) -> Result<Table, Halt> {
        let mut c = Convolution::new(f, g, x0, x1, 1e-12, true);
        c.run(&|| false)?;
        Ok(c.table())
    }

    fn unit(a: f64, b: f64) -> Box<dyn Source> {
        side(move |x| if x >= a && x <= b { 1.0 } else { 0.0 }, &[a, b])
    }

    fn step(f: impl Fn(f64) -> f64 + 'static) -> Box<dyn Source> {
        side(move |x| if x >= 0.0 { f(x) } else { 0.0 }, &[0.0])
    }

    #[track_caller]
    fn same(t: &Table, want: impl Fn(f64) -> f64, xs: &[f64], tol: f64) {
        for &x in xs {
            let (got, want) = (t.value(x), want(x));
            assert!((got - want).abs() <= tol, "x = {x}: {got} と {want}");
        }
    }

    const XS: [f64; 13] = [-7.3, -3.1, -1.0, -0.2, 0.0, 0.4, 0.99, 1.0, 1.7, 2.0, 2.6, 4.4, 8.8];

    #[test]
    fn boxes_make_a_trapezoid() {
        let t = run(unit(0.0, 2.0), unit(0.0, 1.0), -10.0, 10.0).unwrap();
        same(&t, |x| x.clamp(0.0, 1.0) - (x - 2.0).clamp(0.0, 1.0), &XS, 1e-15);
        assert_eq!((t.lo, t.hi, t.below, t.above), (0.0, 3.0, Beyond::Zero, Beyond::Zero));
        assert!(t.cells.iter().all(|c| c.c.len() <= 2), "直線の区間だけ: {:?}", t.cells);
    }

    #[test]
    fn one_sided_functions() {
        // e^{−x} と e^{−2x} の H(x): e^{−x} − e^{−2x}。階段の入力: 1 − e^{−x}。階段どうし: x
        let t = run(step(|x| (-x).exp()), step(|x| (-2.0 * x).exp()), -10.0, 10.0).unwrap();
        same(&t, |x| if x > 0.0 { (-x).exp() - (-2.0 * x).exp() } else { 0.0 }, &XS, 1e-13);
        let t = run(step(|_| 1.0), step(|x| (-x).exp()), -10.0, 10.0).unwrap();
        same(&t, |x| if x > 0.0 { 1.0 - (-x).exp() } else { 0.0 }, &XS, 1e-13);
        same(&t, |_| 1.0, &[100.0, 1e6], 1e-9);
        let t = run(step(|_| 1.0), step(|_| 1.0), -10.0, 10.0).unwrap();
        same(&t, |x| x.max(0.0), &XS, 1e-13);
    }

    #[test]
    fn long_tails() {
        // コーシー分布どうし: 幅が 2 倍のコーシー分布
        let c = |w: f64| move |x: f64| w / (std::f64::consts::PI * (x * x + w * w));
        let t = run(side(c(1.0), &[]), side(c(1.0), &[]), -10.0, 10.0).unwrap();
        same(&t, c(2.0), &XS, 1e-12);
        same(&t, c(2.0), &[1000.0, -12345.0], 1e-11);
    }

    #[test]
    fn slow_waves_against_a_tail() {
        // sin ∗ 1/(1 + x²) = π e^{−1} sin x
        let t = run(side(f64::sin, &[]), side(|x| 1.0 / (1.0 + x * x), &[]), -10.0, 10.0).unwrap();
        same(&t, |x| std::f64::consts::PI * (-1.0f64).exp() * x.sin(), &XS, 1e-6);
        assert!(t.cut);
    }

    #[test]
    fn singular_ends() {
        // 1/√x ∗ 1/√x（x > 0）= π
        let t = run(step(|x| 1.0 / x.sqrt()), step(|x| 1.0 / x.sqrt()), -10.0, 10.0).unwrap();
        same(&t, |x| if x > 0.0 { std::f64::consts::PI } else { 0.0 }, &[-1.0, 0.3, 1.0, 5.0, 9.0], 1e-6);
        // 1/x は積分できない
        let t = run(side(|x| 1.0 / x, &[0.0]), unit(-1.0, 1.0), -10.0, 10.0).unwrap();
        // 0 に触れるだけの x = 1 でも発散する
        assert!(t.value(0.5).is_nan() && t.value(1.0).is_nan() && t.value(0.0).is_nan());
        // 位置が割り切れない極（tan x の π/2）も見落とさない: [−2, −1] は −π/2 をまたぐ
        let half = std::f64::consts::FRAC_PI_2;
        let g = run(side(f64::tan, &[-3.0 * half, -half, half, 3.0 * half]), unit(0.0, 1.0), -4.0, 4.0).unwrap();
        assert!(g.value(-1.0).is_nan() && g.value(2.0).is_nan() && (g.value(0.5) - 0.0).abs() < 1e-9);
        assert!((t.value(3.0) - 2f64.ln()).abs() < 1e-12);
    }

    #[test]
    fn divergence_is_an_error() {
        for (f, g) in [(side(|_| 1.0, &[]), side(|_| 1.0, &[])), (side(|x| x + 1.0, &[]), side(|x| 2.0 * x, &[])), (side(f64::sin, &[]), side(|_| 1.0, &[])), (side(|_| 1.0, &[]), side(|x: f64| 1.0 / (1.0 + x.abs()), &[0.0]))] {
            assert!(matches!(run(f, g, -10.0, 10.0), Err(Halt::Fail(_))));
        }
    }

    #[test]
    fn a_growing_partner() {
        // ∫ e^{−s²} e^{(x−s)²/2} ds = √(2π) e^{x²}
        let t = run(side(|x| (-x * x).exp(), &[]), side(|x| (x * x / 2.0).exp(), &[]), -20.0, 20.0).unwrap();
        for (x, tol) in [(-2.0, 1e-7), (0.0, 1e-7), (0.7, 1e-7), (2.0, 1e-7), (3.0, 1e-2)] {
            let ratio = t.value(x) / ((2.0 * std::f64::consts::PI).sqrt() * (x * x).exp());
            assert!((ratio - 1.0).abs() < tol, "x = {x}: 比 {ratio}");
        }
        // 桁が足りない遠くは、0 でなく値なし
        assert!([-19.0, 9.0, 12.0].iter().all(|&x| t.value(x).is_nan()));
    }

    #[test]
    fn it_can_stop_and_go_on() {
        let whole = run(side(|x| (-x * x).exp(), &[]), unit(0.0, 1.0), -10.0, 10.0).unwrap();
        let mut c = Convolution::new(side(|x| (-x * x).exp(), &[]), unit(0.0, 1.0), -10.0, 10.0, 1e-12, true);
        let mut rounds = 0;
        loop {
            let left = std::cell::Cell::new(3);
            match c.run(&|| left.replace(left.get() - 1) <= 0) {
                Ok(()) => break,
                Err(Halt::Pause) => rounds += 1,
                Err(e) => panic!("{e:?}"),
            }
        }
        assert!(rounds > 5);
        assert_eq!(c.table().cells, whole.cells);
    }
}
