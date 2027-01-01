//! 2 つの複素数の等式 $f(z,w)=0$ の、対数の絶対値の平面・偏角の平面での像と、最大の項・項の多角形。
//!
//! | 行 | 図 |
//! |---|---|
//! | $(\ln\lvert z\rvert,\ln\lvert w\rvert)$（宣言 $(z,w)\in\mathbb C^2$ と等式の行の下）・`{amoeba}(f)` | 像の領域 |
//! | $(\arg z,\arg w)$・`{coamoeba}(f)` | 偏角の正方形（端どうしがつながるトーラス）の上の像 |
//! | $\{(\ln\lvert z\rvert,\ln\lvert w\rvert)\mid(z,w)\in\mathbb C^2,\ f(z,w)=0\}$・組の後ろに等式を書いた行 | 同じ |
//! | $(\ln\lvert z\rvert,\ln\lvert w\rvert)=(a,b)$ | 像と、その点の上の解の数 |
//! | `{dominant}(f)`・`{dominant}(max(…))` | 大きさが最大の項ごとの塗り分けと、最大が並ぶ折れ線 |
//! | `{termpolygon}(f,(z_0,w_0))`・`{termpolygon}(f(z_0,w_0))`・1 変数の `{termpolygon}(f,z_0)` | 項の値を頭と尾でつないだ矢印 |
//!
//! - 行は、定義の表を作る前に [`open`] が `@amoeba(番号)` に替える。どの行の・どの文字の・どの等式かは [`read`] が決める。
//!   組の成分は、独立な 1 次式ならよい（$\log_{10}$・順番の入れ替え・$\ln\lvert zw\rvert$）
//! - 像は格子で塗らず、縦の列ごとの区間の両端を数で出してつなぐ（`fieldnum::amoeba`）。縁の誤差は画素より小さい
//! - 等式は多項式（分数も可）だけ。ほかの関数は、列の中の解の全体を求められないので、理由を書いて断る

pub(super) mod read;

use fieldnum::trees::CollectTree as _;
use super::{Row, Shaped};
use crate::equation::Space;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::scene::{Arrow, InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::timing;
use fieldnum::amoeba::{regions, Curve, Over, Slab, Solution, Span, Sweep, Term};
use num_complex::Complex64 as C;
use read::{Affine, Book, Kind, Reading, Terms};
use std::cell::RefCell;
use std::f64::consts::PI;

const HEAD: &str = "@amoeba(";
/// 点の設定の鍵（図の横・縦）
const AT: [&str; 2] = ["ampx", "ampy"];
/// 1 変数の式の、使わない 2 つ目の文字
pub(super) const UNUSED: &str = "#w";
/// 対数の像に、最大の項が 2 つ並ぶ折れ線を重ねるか（式の下のボタン）
const BONES: &str = "amptrop";
/// 最大の項の塗り分けで、項ごとに塗るか（切ると、折れ線だけ）
const FILL: &str = "ampfill";

thread_local! {
    static READ: RefCell<Vec<Reading>> = const { RefCell::new(Vec::new()) };
}

/// 自分の行を `@amoeba(番号)` に替える。画面が付けた印の行があれば、それを除いた一覧を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    READ.with(|r| r.borrow_mut().clear());
    let worth = |r: &String| ["amoeba}", "Amoeba}", "{dominant}", "{termpolygon}"].iter().any(|w| r.contains(w)) || r.contains('(') && ["ln", "log", "Log", "arg", "Arg"].iter().any(|w| r.contains(w));
    // 像に名前を付けた集合の所属 (0,1)∈A
    let named = src.contains('∣') && ["ln", "log", "Log", "arg", "Arg"].iter().any(|w| src.contains(w)) || src.contains("moeba}");
    let worth = |r: &String| worth(r) || named && r.contains(['∈', '∉']) && r.trim_start().starts_with('(');
    if rows.iter().any(worth) {
        let book = Book::new(src, params);
        for row in rows.iter_mut().filter(|r| worth(r)) {
            if let Some(found) = book.read(row) {
                *row = READ.with(|r| {
                    let mut r = r.borrow_mut();
                    r.push(found);
                    format!("{HEAD}{})", r.len() - 1)
                });
            }
        }
    }
    let marked = |l: &str| l.trim_start().starts_with(read::UNDER.trim_end());
    src.lines().any(marked).then(|| src.lines().filter(|l| !marked(l)).collect::<Vec<_>>().join("\n"))
}

/// 右下の式（厳密値の道）: 答えは式の下の注に出る
pub(crate) fn report(source: &str) -> Option<crate::exact::Report> {
    source.trim_start().starts_with(HEAD).then(|| crate::exact::Report::new(crate::exact::Outcome::NotFound("答えは式の下に書きました".into())))
}

/// 行を描く（自分の行でなければ、すぐ帰る）
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(k) = row.source.strip_prefix(HEAD).and_then(|r| r.strip_suffix(')')).and_then(|k| k.parse::<usize>().ok()) else { return Ok(folded(row).map_or(Shaped::No, Shaped::Over)) };
    let Some(r) = READ.with(|r| r.borrow().get(k).cloned()) else { return Err("内部エラー: 像の行の読みがありません".into()) };
    r.uses.iter().for_each(|n| crate::expand::note_used(n));
    if let Some(why) = r.wrong {
        return Err(why);
    }
    match r.kind {
        Kind::Log | Kind::Arg => image(row, &r),
        Kind::Dominant => dominant(row, &r),
        Kind::Terms => polygon(row, &r),
    }
    .map(|s| {
        // 名前を使う行が、この行を直したときに計算し直されるように
        r.name.iter().for_each(|n| crate::expand::mark_def_line(n, Some(s.kind.clone())));
        Shaped::Scene(s)
    })
}

/// 数の文（有効数字 4 桁）
pub(super) fn num(v: f64) -> String {
    super::table::number_text(if v.abs() < 1e-12 { 0.0 } else { v })
}

/// 複素数の文 `1.5 − 2i`
pub(super) fn complex(c: C) -> String {
    let small = 1e-9 * c.norm();
    let (re, im) = (if c.re.abs() <= small { 0.0 } else { c.re }, if c.im.abs() <= small { 0.0 } else { c.im });
    let size = if num(im.abs()) == "1" { String::new() } else { num(im.abs()) };
    match (re == 0.0, im == 0.0) {
        (_, true) => num(re),
        (true, _) => format!("{}{size}i", if im < 0.0 { "−" } else { "" }),
        _ => format!("{} {} {size}i", num(re), if im < 0.0 { "−" } else { "+" }),
    }
}

/// 累乗の文 `z²`（0 乗は空）
fn power(name: &str, k: i32) -> String {
    match k {
        0 => String::new(),
        1 => name.into(),
        _ => {
            let up = |c: char| if c == '-' { '⁻' } else { ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize] };
            format!("{name}{}", k.to_string().chars().map(up).collect::<String>())
        }
    }
}

/// 項の文 `3zw`・`−z²`
fn term_text(c: C, k: (i32, i32), names: &[String; 2]) -> String {
    let body = format!("{}{}", power(&names[0], k.0), power(&names[1], k.1));
    let head = complex(c);
    match (body.is_empty(), head.as_str()) {
        (true, _) => head,
        (_, "1") => body,
        (_, "−1") => format!("−{body}"),
        _ if head.contains(' ') => format!("({head}){body}"),
        _ => format!("{head}{body}"),
    }
}

/// 項を、次数の低い順に
fn ordered(t: &Terms) -> Vec<((i32, i32), C)> {
    let mut v: Vec<((i32, i32), C)> = t.iter().map(|(k, c)| (*k, *c)).collect();
    v.sort_by_key(|(k, _)| (k.0 + k.1, k.1));
    v
}

/// 多項式の文 `1 + z + w + 3zw`
fn sum_text(t: &Terms, names: &[String; 2]) -> String {
    let all = ordered(t);
    let shown = if all.len() > 8 { 6 } else { all.len() };
    let mut out = String::new();
    for (k, c) in &all[..shown] {
        let one = term_text(*c, *k, names);
        out += &match (out.is_empty(), one.strip_prefix('−')) {
            (true, _) => one,
            (_, Some(rest)) => format!(" − {rest}"),
            _ => format!(" + {one}"),
        };
    }
    if shown < all.len() {
        out += &format!(" + …（{} 項）", all.len());
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 読んだ等式
struct Equation {
    names: [String; 2],
    /// 分母を払った式
    top: Terms,
    under: Terms,
}

fn equation(row: &Row, r: &Reading) -> Result<Equation, String> {
    let one = |t: &str| -> Result<Expr, String> {
        match row.exprs(t)?.as_slice() {
            [e] => Ok(read::unrolled(e, row.params)),
            _ => Err("2 つの複素数の式は、数 1 つの値にしてください".into()),
        }
    };
    let mut e = one(&r.left)?;
    if let Some(right) = &r.right {
        e = Expr::Bin(BinOp::Sub, Box::new(e), Box::new(one(right)?));
    }
    let mut f = read::fraction(&e, &r.letters, row.params)?;
    if f.under.len() > 1 && !f.top.is_empty() {
        if let Some(q) = read::divided(&f.top, &f.under) {
            f.top = q;
            f.under = Terms::from([((0, 0), C::new(1.0, 0.0))]);
        } else if shared(&f.top, &f.under) {
            return Err("分子と分母に同じ因数があります。約した式を書いてください（分母が 0 の所を解と取り違えないため）".into());
        }
    }
    Ok(Equation { names: [0, 1].map(|k| crate::expand::screen_name(&r.letters[k])), top: f.top, under: f.under })
}

fn curve(t: &Terms) -> Curve {
    Curve::new(&t.iter().map(|((m, n), c)| Term { a: (c.re, c.im), m: *m, n: *n }).collect::<Vec<_>>())
}

/// 分子と分母に共通の因数があるか: 片方の文字を決めたとき、分子の根で分母も 0 になるか
fn shared(top: &Terms, under: &Terms) -> bool {
    let at = C::new(0.731, 0.417);
    [false, true].iter().any(|flip| {
        let cut = |t: &Terms| {
            let mut out = Terms::new();
            for (k, c) in t {
                let (m, n) = if *flip { (k.1, k.0) } else { *k };
                *out.entry((0, n)).or_insert(C::new(0.0, 0.0)) += c * at.powi(m);
            }
            out
        };
        let under = cut(under);
        curve(&cut(top)).swapped().upright().iter().any(|w| {
            let (v, size) = value(&under, C::new(1.0, 0.0), C::new(w.0, w.1));
            v.norm() <= 1e-9 * size
        })
    })
}

fn value(t: &Terms, z: C, w: C) -> (C, f64) {
    t.iter().fold((C::new(0.0, 0.0), 0.0), |(s, size), ((m, n), c)| {
        let v = c * z.powi(*m) * w.powi(*n);
        (s + v, size + v.norm())
    })
}

impl Equation {
    /// $z=0$ か $w=0$ の解の文（図に出ないもの）
    fn at_zero(&self) -> String {
        let [a, b] = &self.names;
        let mut all: Vec<String> = Vec::new();
        for first in [true, false] {
            let key = |k: &(i32, i32)| if first { *k } else { (k.1, k.0) };
            let low = self.top.keys().map(|k| key(k).0).min().unwrap_or(0);
            let base = self.under.keys().map(|k| key(k).0).min().unwrap_or(0);
            // 分母にも残る文字なら、0 は式の値が無い
            if low < base || (self.under.len() > 1 && low == base && self.under.keys().all(|k| key(k).0 > 0)) {
                continue;
            }
            if low > base {
                all.push(format!("{} = 0 の全体", if first { a } else { b }));
                continue;
            }
            let rest: Terms = self.top.iter().filter(|(k, _)| key(k).0 == low).map(|(k, c)| ((0, key(k).1), *c)).collect_tree();
            let under: Terms = self.under.iter().filter(|(k, _)| key(k).0 == base).map(|(k, c)| ((0, key(k).1), *c)).collect_tree();
            let mut roots = curve(&rest).swapped().upright();
            if rest.keys().map(|k| k.1).min().unwrap_or(0) > 0 {
                roots.push((0.0, 0.0));
            }
            for w in roots {
                let w = C::new(w.0, w.1);
                let (v, size) = value(&under, C::new(1.0, 0.0), w);
                if v.norm() <= 1e-9 * size {
                    continue;
                }
                let text = if first { format!("(0, {})", complex(w)) } else { format!("({}, 0)", complex(w)) };
                if !all.contains(&text) {
                    all.push(text);
                }
            }
        }
        let more = if all.len() > 6 { format!(" ほか {} 個", all.len() - 6) } else { String::new() };
        all.truncate(6);
        if all.is_empty() { format!("{a} = 0 や {b} = 0 の解は、ありません") } else { format!("{a} = 0 や {b} = 0 の解 {}{more} は、対数も偏角も無いので、図に出ません", all.join(", ")) }
    }
}

/// 図の平面と、$(\ln\lvert z\rvert,\ln\lvert w\rvert)$（か偏角の組）の平面の間の写し
struct Axes {
    rows: [Affine; 2],
    det: f64,
}

impl Axes {
    fn of(r: &Reading, params: &Params) -> Result<Axes, String> {
        let rows = match &r.axes {
            None => [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            Some(t) => {
                let one = |k: usize| read::axis(&t[k], r.kind, &r.letters, params).ok_or_else(|| "組の成分を、ln|z| と ln|w| の 1 次式として読めません".to_string());
                [one(0)?, one(1)?]
            }
        };
        let det = rows[0][1] * rows[1][2] - rows[0][2] * rows[1][1];
        if det == 0.0 || !det.is_finite() {
            return Err("組の 2 つの成分が、同じ向きの量です。平面に写すには、独立な 2 つの成分が要ります".into());
        }
        Ok(Axes { rows, det })
    }

    fn put(&self, p: [f64; 2]) -> [f64; 2] {
        self.rows.map(|r| r[0] + r[1] * p[0] + r[2] * p[1])
    }

    fn back(&self, q: [f64; 2]) -> [f64; 2] {
        let [a, b] = self.rows;
        let (x, y) = (q[0] - a[0], q[1] - b[0]);
        [(x * b[2] - y * a[2]) / self.det, (y * a[1] - x * b[1]) / self.det]
    }

    /// 表示範囲（余白付き）を含む、元の平面の長方形
    fn window(&self, view: [f64; 6]) -> [Span; 2] {
        let pad = |a: f64, b: f64| (a - 0.03 * (b - a), b + 0.03 * (b - a));
        let ((x0, x1), (y0, y1)) = (pad(view[0], view[1]), pad(view[2], view[3]));
        let all = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|q| self.back(q));
        [0, 1].map(|k| [all.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min), all.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max)])
    }
}

/// 塗り・縁・細い線を集める所
struct Paint<'a> {
    row: &'a Row<'a>,
    axes: Axes,
    /// 元の平面で、残す側（$c+pu+qv\ge0$）
    keep: Vec<Affine>,
    fill: Vec<P3>,
    edge: Vec<P3>,
    thin: Vec<P3>,
}

impl Paint<'_> {
    fn at(&self, p: [f64; 2]) -> P3 {
        let q = self.axes.put(p);
        self.row.place(&[q[0], q[1], 0.0])
    }

    /// 凸多角形を塗る
    fn area(&mut self, poly: &[[f64; 2]], shift: f64) {
        let mut poly: Vec<[f64; 2]> = poly.iter().map(|p| [p[0], p[1] + shift]).collect();
        for h in &self.keep {
            poly = fieldnum::amoeba::half(&poly, *h);
        }
        for k in 1..poly.len().saturating_sub(1) {
            let t = [self.at(poly[0]), self.at(poly[k]), self.at(poly[k + 1])];
            self.fill.extend(t);
        }
    }

    /// 線分（`thin`: 広がりの無い像そのもの）
    fn line(&mut self, a: [f64; 2], b: [f64; 2], shift: f64, thin: bool) {
        let (a, b) = ([a[0], a[1] + shift], [b[0], b[1] + shift]);
        let (mut s, mut t) = (0.0f64, 1.0f64);
        for h in &self.keep {
            // 切り口の上にちょうど乗る線を、丸めで途切れさせない
            let v = |p: [f64; 2]| {
                let v = h[0] + h[1] * p[0] + h[2] * p[1];
                if v.abs() < 1e-7 { 0.0 } else { v }
            };
            let (p, q) = (v(a), v(b));
            if p < 0.0 && q < 0.0 {
                return;
            }
            if p < 0.0 {
                s = s.max(p / (p - q));
            } else if q < 0.0 {
                t = t.min(p / (p - q));
            }
        }
        if s > t {
            return;
        }
        let on = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
        let (p, q) = (self.at(on(s)), self.at(on(t)));
        let to = if thin { &mut self.thin } else { &mut self.edge };
        // 続きなら、切らずにつなぐ
        if to.len() >= 2 && to[to.len() - 2] == p {
            to.pop();
            to.extend([q, BREAK]);
        } else {
            to.extend([p, q, BREAK]);
        }
    }
}

/// 台形の並びを絵にする。`round`: 縦が偏角（1 周ずらした写しも）
fn lay(slabs: &[Slab], clip: Option<Span>, fine: f64, paint: &mut Paint) {
    const FLAT: f64 = 1e-8;
    let shifts: &[f64] = if clip.is_none() { &[0.0, -2.0 * PI, 2.0 * PI] } else { &[0.0] };
    let mut slabs = slabs.to_vec();
    slabs.sort_by(|a, b| a.x[0].total_cmp(&b.x[0]).then(a.left[0].total_cmp(&b.left[0])));
    let cut = |v: f64| clip.is_some_and(|c| v <= c[0] || v >= c[1]);
    let flat = |s: &Slab| s.left[1] - s.left[0] < FLAT && s.right[1] - s.right[0] < FLAT;
    let whole = |s: &Slab| clip.is_none() && s.left == [-PI, PI] && s.right == [-PI, PI];
    let near = |s: &Slab, h: f64| -> bool {
        // 見えない所へずらした写しは作らない
        clip.is_some() || s.left[0].min(s.right[0]) + h <= PI + 1e-6 && s.left[1].max(s.right[1]) + h >= -PI - 1e-6
    };
    for &h in shifts {
        for s in slabs.iter().filter(|s| near(s, h) && !flat(s)) {
            paint.area(&[[s.x[0], s.left[0]], [s.x[1], s.right[0]], [s.x[1], s.right[1]], [s.x[0], s.left[1]]], h);
        }
        // 縁は、下側・上側の順に（隣どうしがつながるように、組の番号ごとに続けて引く）
        for side in 0..2 {
            let mut left: Vec<&Slab> = slabs.iter().filter(|s| near(s, h) && !whole(s) && (side == 0 || !flat(s))).collect();
            // 前の終わりから続くものを先に
            while !left.is_empty() {
                let mut now = left.remove(0);
                loop {
                    let (a, b) = (now.left[side], now.right[side]);
                    if !(cut(a) && cut(b)) {
                        paint.line([now.x[0], a], [now.x[1], b], h, flat(now));
                    }
                    let end = now.x[1];
                    let until = left.partition_point(|s| s.x[0] < end - 1e-12);
                    let next = left[until..].iter().take_while(|s| s.x[0] <= end + 1e-12).position(|s| (s.left[side] - b).abs() < 1e-9);
                    match next {
                        Some(k) => now = left.remove(until + k),
                        None => break,
                    }
                }
            }
        }
        // 区間が現れる・終わる・分かれる所の、縦の縁: 左の列と右の列の、片方だけにある部分
        // 偏角では、左の端の列の手前は右の端の列（つながっている）
        let last = slabs.iter().map(|s| s.x[1]).fold(f64::NEG_INFINITY, f64::max);
        let round = |v: Vec<Span>| -> Vec<Span> { if clip.is_some() { v } else { v.iter().flat_map(|s| [0.0, 2.0 * PI, -2.0 * PI].map(|h| [s[0] + h, s[1] + h])).collect() } };
        let mut from = 0;
        while from < slabs.len() {
            let x = slabs[from].x[0];
            let to = from + slabs[from..].iter().take_while(|s| s.x[0] - x < 1e-12).count();
            let starts: Vec<Span> = slabs[from..to].iter().map(|s| s.left).collect();
            let ends: Vec<Span> = slabs[..from].iter().rev().take_while(|s| x - s.x[0] < paint_reach(&slabs)).filter(|s| (s.x[1] - x).abs() < 1e-12).map(|s| s.right).collect();
            let seam = from == 0;
            let ends = if seam && clip.is_none() { slabs.iter().filter(|s| (s.x[1] - last).abs() < 1e-12).map(|s| s.right).collect() } else { ends };
            // 見えている範囲の左の端は、縁ではない
            if !(seam && clip.is_some()) {
                for (a, b) in [(&starts, &ends), (&ends, &starts)] {
                    for s in only(a, &round(b.clone())) {
                        if s[1] - s[0] > fine {
                            paint.line([x, s[0]], [x, s[1]], h, false);
                            if seam {
                                paint.line([last, s[0]], [last, s[1]], h, false);
                            }
                        }
                    }
                }
            }
            from = to;
        }
    }
}

/// 台形のいちばん広い横幅
fn paint_reach(slabs: &[Slab]) -> f64 {
    slabs.iter().map(|s| s.x[1] - s.x[0]).fold(0.0, f64::max) * 1.5
}

/// 区間の並び `a` の、`b` に無い部分
fn only(a: &[Span], b: &[Span]) -> Vec<Span> {
    let mut out = Vec::new();
    for s in a {
        let mut rest = vec![*s];
        for t in b {
            rest = rest.iter().flat_map(|r| [[r[0], r[1].min(t[0])], [r[0].max(t[1]), r[1]]]).filter(|r| r[1] > r[0]).collect();
        }
        out.extend(rest);
    }
    out
}

/// 列の並びを、覚えた続きから進める
fn swept(what: &dyn std::fmt::Debug, start: &dyn Fn() -> Sweep, column: &dyn Fn(f64) -> Vec<Span>) -> Vec<Slab> {
    let key = timing::digest(&[&"amoebas", what]);
    let mut s = match timing::resume::<Sweep>(&key) {
        timing::Resumed::Done(s) => {
            timing::save(&key, s.clone(), true);
            return s.slabs().to_vec();
        }
        timing::Resumed::Paused(s) => {
            timing::note_unfinished(&format!("像の列（残り {} 組）", s.left()));
            timing::save(&key, s.clone(), false);
            return s.slabs().to_vec();
        }
        timing::Resumed::Continue(s) => s.unwrap_or_else(start),
    };
    let job = timing::job();
    let mut done = false;
    while !done {
        for _ in 0..8 {
            if !s.step(column) {
                done = true;
                break;
            }
        }
        if !done && job.out_of_time() {
            timing::note_unfinished(&format!("像の列（残り {} 組）", s.left()));
            break;
        }
    }
    timing::save(&key, s.clone(), done);
    s.slabs().to_vec()
}

fn image(row: &Row, r: &Reading) -> Result<Scene, String> {
    let e = equation(row, r)?;
    let [a, b] = &e.names;
    let log = r.kind == Kind::Log;
    let (what, plane) = if log { ("対数の像", format!("(ln|{a}|, ln|{b}|)")) } else { ("偏角の像", format!("(arg {a}, arg {b})")) };
    if e.top.is_empty() {
        return Err(format!("等式がいつも成り立つので、{what}は平面の全体です（{a} と {b} を結ぶ等式になっていません）"));
    }
    let c = curve(&e.top);
    let axes = Axes::of(r, row.params)?;
    let keep = r.bounds.iter().map(|t| read::half_planes(t, &r.letters, row.params)).collect::<Result<Vec<_>, String>>().map(|v| v.concat());
    let mut keep = match (log, r.bounds.first()) {
        (false, Some(t)) => return Err(format!("条件 {t} は、偏角の像には掛けられません（偏角の像は、絶対値をすべての値で動かして得た像です）")),
        _ => keep?,
    };
    let at: [f64; 2] = match &r.at {
        Some(t) => [row.number(&t[0], "点の座標")?, row.number(&t[1], "点の座標")?],
        None => {
            let first = if log { [0.0, 0.0] } else { axes.put([1.0, -1.0]) };
            [0, 1].map(|k| row.settings.number(AT[k], first[k]))
        }
    };
    let real_limit = 600.0 / e.top.keys().map(|k| k.0.abs().max(k.1.abs())).max().unwrap_or(1).max(1) as f64;
    if let Some(yes) = r.member {
        return Ok(member(row, &e, &c, log, &axes, &keep, at, yes, real_limit));
    }
    let mut out = Scene::new(format!("{what} {plane}: {} = 0 の解の全体を写したもの", sum_text(&e.top, &e.names)));
    if !row.draw {
        return Ok(out);
    }
    let shown = axes.window(row.view);
    let (u, clip, fine, thin);
    let slabs;
    let grain = if row.coarse { 4.0 } else { 1.0 };
    if log {
        u = [shown[0][0].max(-real_limit), shown[0][1].min(real_limit)];
        let wide = shown[1][1] - shown[1][0];
        clip = Some([shown[1][0] - 0.01 * wide, shown[1][1] + 0.01 * wide]);
        fine = grain * wide / 3000.0;
        thin = grain * (u[1] - u[0]) / 4000.0;
    } else {
        u = [-PI, PI];
        clip = None;
        fine = grain * 2.0 * PI / 3000.0;
        thin = grain * 2.0 * PI / 4000.0;
        keep.extend([[PI, 0.0, 1.0], [PI, 0.0, -1.0]]);
    }
    let column = |x: f64| if log { c.column(x) } else { c.fan(x) };
    if u[1] > u[0] && c.terms.len() > 1 {
        let start = || {
            let n = if row.coarse { 32 } else { 96 };
            let mut xs: Vec<f64> = (0..=n).map(|k| u[0] + (u[1] - u[0]) * k as f64 / n as f64).collect();
            // 脚の伸びる所
            xs.extend(c.ends().iter().map(|z| if log { z.0.hypot(z.1).ln() } else { z.1.atan2(z.0) }).filter(|x| *x > u[0] && *x < u[1]));
            xs.sort_by(f64::total_cmp);
            xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
            Sweep::new(&xs, clip, fine, thin, &column)
        };
        slabs = swept(&(&c, log, u.map(f64::to_bits), clip.map(|c| c.map(f64::to_bits)), row.coarse), &start, &column);
    } else {
        slabs = Vec::new();
    }
    let mut paint = Paint { row, axes, keep, fill: Vec::new(), edge: Vec::new(), thin: Vec::new() };
    lay(&slabs, clip, fine, &mut paint);
    for z in c.upright() {
        let (x, span) = if log { (z.0.hypot(z.1).ln(), clip.unwrap_or_default()) } else { (z.1.atan2(z.0), [-PI, PI]) };
        if u[0] <= x && x <= u[1] {
            paint.line([x, span[0]], [x, span[1]], 0.0, true);
        }
    }
    if !log {
        // つながっている正方形の枠
        let q = [[-PI, -PI], [PI, -PI], [PI, PI], [-PI, PI], [-PI, -PI]].map(|p| paint.at(p));
        out.line(Layer::new(Role::Faint, &q));
    }
    let empty = paint.fill.is_empty() && paint.thin.is_empty();
    if !paint.fill.is_empty() {
        out.fill(Layer::new(Role::Main, &paint.fill));
    }
    if !paint.edge.is_empty() {
        out.line(Layer::new(Role::Main, &paint.edge));
    }
    if !paint.thin.is_empty() {
        out.line(Layer::new(Role::Main, &paint.thin));
    }
    let bones = log && row.settings.on(BONES, false);
    if bones && e.top.len() > 1 {
        paint.edge.clear();
        let forms: Vec<Affine> = e.top.iter().map(|((m, n), c)| [c.norm().ln(), *m as f64, *n as f64]).collect();
        for (p, q, ..) in regions(&forms, [shown[0][0], shown[0][1], shown[1][0], shown[1][1]]).creases {
            paint.line(p, q, 0.0, false);
        }
        if !paint.edge.is_empty() {
            out.line(Layer::new(Role::Result, &paint.edge).named("最大の項が 2 つ並ぶ線"));
        }
    }
    // つかめる点と、その上の解
    let own = paint.axes.back(at);
    let inside = paint.keep.iter().all(|h| h[0] + h[1] * own[0] + h[2] * own[1] >= -1e-9);
    let place = row.place(&[at[0], at[1], 0.0]);
    out.point(Layer::new(Role::Result, &[place]));
    if r.at.is_none() {
        out.handles.push(InputPoint { at: place, write: [Write::Setting(AT[0].into()), Write::Setting(AT[1].into()), Write::None], within: None });
    }
    out.note(over_text(&e, &c, log, at, own, inside, real_limit));
    out.note(e.at_zero());
    if log {
        out.note(holes_text(&c, row));
        if bones {
            out.note(match e.top.len() {
                0 | 1 => "項が 1 つなので、最大の項が 2 つ並ぶ線はありません".to_string(),
                k => format!("重ねた折れ線は、絶対値が最大の項が 2 つ並ぶ所で、像を近似する折れ線です（解の像そのものではありません）。像の点では、絶対値が最大の項が 2 番目の {} 倍以下なので、像は線の近くだけにあり、目盛りを log_t に替えて t を大きくすると線へ縮みます", k - 1),
            });
        }
        out.note(format!("縁は、縦の列ごとに解いた数値の近似です（表示範囲の中{}）", if c.terms.len() < 2 { "。解が無いので空" } else if empty { "には像がありません" } else { "" }));
    } else {
        out.note(format!("左右の端どうし・上下の端どうしは同じ偏角で、つながっています（トーラス）。{}", if empty { "解が無いので、像は空です" } else { "縁の線は、大きさが 0 か ∞ に近づく極限のことがあり、像に入るとは限りません" }));
    }
    Ok(out)
}

/// 点が像に入るか。縁から丸めの分しか離れていなければ、決めない
#[allow(clippy::too_many_arguments)]
fn member(row: &Row, e: &Equation, c: &Curve, log: bool, axes: &Axes, keep: &[Affine], at: [f64; 2], yes: bool, limit: f64) -> Scene {
    const NEAR: f64 = 1e-8;
    let own = axes.back(at);
    let sides: Vec<f64> = keep.iter().map(|h| (h[0] + h[1] * own[0] + h[2] * own[1]) / h[1].hypot(h[2]).max(1e-300)).collect();
    // 偏角は (−π, π] の値だけ
    let turned = !log && own.iter().any(|v| *v <= -PI - NEAR || *v > PI + NEAR);
    let lines = c.upright();
    let on_line = |tol: f64| lines.iter().any(|z| ((if log { z.0.hypot(z.1).ln() } else { z.1.atan2(z.0) }) - own[0]).abs() <= tol);
    // 縁からの距離（中が正）
    let depth = |s: &Span| [0.0, 2.0 * PI, -2.0 * PI].iter().take(if log { 1 } else { 3 }).map(|h| (own[1] + h - s[0]).min(s[1] - own[1] - h)).fold(f64::NEG_INFINITY, f64::max);
    let found = if turned || sides.iter().any(|v| *v < -NEAR) || c.terms.len() < 2 {
        Some(false)
    } else if own.iter().any(|v| !v.is_finite() || log && v.abs() > limit) || e.under.len() > 1 {
        None
    } else {
        let spans = if log { c.column(own[0]) } else { c.fan(own[0]) };
        let best = spans.iter().map(depth).fold(f64::NEG_INFINITY, f64::max);
        // 偏角の列は、1 本の半直線の上の弧なので、全部が像に入る点（端を除く）
        if sides.iter().any(|v| *v < NEAR) {
            (best < -NEAR && !on_line(NEAR)).then_some(false)
        } else if best > NEAR {
            Some(true)
        } else if best < -NEAR && !on_line(NEAR) {
            Some(false)
        } else {
            None
        }
    };
    let kind = match found {
        None => "数値では決められません（像の縁の上か、縁に近すぎる点です）",
        Some(v) if v == yes => "成り立つ（真）",
        Some(_) => "成り立たない（偽）",
    };
    let mut out = Scene::new(kind);
    if row.draw {
        out.point(Layer::new(Role::Main, &[row.place(&[at[0], at[1], 0.0])]));
        out.note(over_text(e, c, log, at, own, !sides.iter().any(|v| *v < -NEAR), limit));
    }
    out
}

/// 点の上の解の文（いつも 1 行）
fn over_text(e: &Equation, c: &Curve, log: bool, at: [f64; 2], own: [f64; 2], inside: bool, limit: f64) -> String {
    let [a, b] = &e.names;
    let head = format!("点 ({}, {}) の上の解: ", num(at[0]), num(at[1]));
    if !inside && log {
        return format!("{head}0 個（範囲の条件の外）");
    }
    if c.terms.len() < 2 {
        return format!("{head}0 個");
    }
    if log && own.iter().any(|v| v.abs() > limit) {
        return format!("{head}大きすぎて、数値では決められません");
    }
    let found = if log { c.over(own[0], own[1]) } else { c.along(own[0], own[1]) };
    let list = match found {
        Over::Endless => return format!("{head}限りなく多くあります（曲線になります）"),
        Over::Points(v) => v,
    };
    // 分母を払ったために混ざった点は除く
    let list: Vec<Solution> = list
        .into_iter()
        .filter(|s| {
            let (v, size) = value(&e.under, C::new(s.z.0, s.z.1), C::new(s.w.0, s.w.1));
            v.norm() > 1e-7 * size
        })
        .collect();
    if list.is_empty() {
        return format!("{head}0 個（像の外）");
    }
    let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 + q.1) <= 1e-6 * p.0.hypot(p.1);
    let how = match list.as_slice() {
        [s] if s.double && log => "（縁の上で、2 つの解が重なっています）",
        [s, t] if near(s.z, t.z) && near(s.w, t.w) => "（たがいに共役）",
        _ => "",
    };
    let shown: Vec<String> = list.iter().take(3).map(|s| format!("{a} ≈ {}, {b} ≈ {}", complex(C::new(s.z.0, s.z.1)), complex(C::new(s.w.0, s.w.1)))).collect();
    format!("{head}{} 個{how}。{}{}", list.len(), shown.join(" ／ "), if list.len() > 3 { " ほか" } else { "" })
}

/// 有限の穴の文（いつも 1 行）
fn holes_text(c: &Curve, row: &Row) -> String {
    let most = c.inner_points();
    if most == 0 {
        return "有限の穴はありません（項の指数を結ぶ多角形の内側に、整数の点が無いため）".into();
    }
    let n = if row.coarse { 60 } else { 240 };
    let found = c.holes(n);
    let shown: Vec<String> = found.iter().take(3).map(|h| format!("{} 〜 {}", num(h.across[0]), num(h.across[1]))).collect();
    if found.is_empty() {
        format!("有限の穴は、{n} 本の列では見つかりません（多くて {most} 個。細い穴は見落とすことがあります）")
    } else {
        format!("有限の穴: {} 個見つかりました（多くて {most} 個。横の範囲 {}）", found.len(), shown.join("、"))
    }
}

/// 式 `max(…)` の中身
fn largest(e: &Expr, out: &mut Vec<Expr>) -> bool {
    match e {
        Expr::Call(Func::Max, v) => v.iter().for_each(|e| {
            if !largest(e, out) {
                out.push(e.clone());
            }
        }),
        _ => return false,
    }
    true
}

/// 塗り分けの項 1 つ: 1 次式と名前
type Form = (Affine, String);

fn dominant(row: &Row, r: &Reading) -> Result<Scene, String> {
    if r.letters[1] == UNUSED {
        return single_dominant(row, r);
    }
    let names = [0, 1].map(|k| crate::expand::screen_name(&r.letters[k]));
    let mut parts = Vec::new();
    let direct = r.right.is_none() && matches!(row.exprs(&r.left)?.as_slice(), [e] if largest(e, &mut parts));
    let (forms, kind): (Vec<Form>, String) = if direct {
        let atom = |e: &Expr| match e {
            Expr::Var(n) if *n == r.letters[0] => Some([0.0, 1.0, 0.0]),
            Expr::Var(n) if *n == r.letters[1] => Some([0.0, 0.0, 1.0]),
            _ => None,
        };
        let all = parts.iter().map(|e| read::affine(e, row.params, &atom).ok_or_else(|| format!("max の中は、{} と {} の 1 次式にしてください", names[0], names[1]))).collect::<Result<Vec<_>, String>>()?;
        let text = |f: &Affine| {
            let t: Terms = [((0, 0), f[0]), ((1, 0), f[1]), ((0, 1), f[2])].into_iter().filter(|(_, v)| *v != 0.0).map(|(k, v)| (k, C::new(v, 0.0))).collect_tree();
            sum_text(&t, &names)
        };
        (all.iter().map(|f| (*f, text(f))).collect(), format!("最大の 1 次式ごとの塗り分けと、最大が 2 つ以上並ぶ折れ線（{} 個の 1 次式）", all.len()))
    } else {
        let e = equation(row, r)?;
        if e.under.len() > 1 {
            return Err("分数の式の項は、大きさの対数が 1 次式になりません。分母を払った多項式を渡してください".into());
        }
        if e.top.is_empty() {
            return Err("項がありません（式がいつも 0 です）".into());
        }
        let forms = ordered(&e.top).into_iter().map(|((m, n), c)| ([c.norm().ln(), m as f64, n as f64], format!("|{}|", term_text(c, (m, n), &names).trim_start_matches('−')))).collect();
        (forms, format!("大きさが最大の項ごとの塗り分け: {} の {} 項。横 ln|{}|、縦 ln|{}|", sum_text(&e.top, &names), e.top.len(), names[0], names[1]))
    };
    let mut out = Scene::new(kind);
    if !row.draw {
        return Ok(out);
    }
    lay_forms(row, &forms, row.settings.on(FILL, true), &mut out);
    let zero = forms.iter().enumerate().filter(|(k, _)| !leads(&forms, *k)).map(|(_, f)| f.1.clone()).collect::<Vec<_>>();
    out.note(if zero.is_empty() { "どの項も、どこかで最大になります".to_string() } else { format!("どこでも単独の最大にならない項: {}", zero.join(", ")) });
    out.note(if direct {
        "折れ線は max の式が折れる所で、最大の 1 次式が 2 つ以上あります".to_string()
    } else {
        format!("折れ線は、max(ln|a| + m ln|{}| + n ln|{}|) が折れる所（最大の項が 2 つ以上）です。対数の像そのものではありません（像はこの線の近くにある、広がりのある領域です）", names[0], names[1])
    });
    Ok(out)
}

/// 項 $k$ が、どこかで単独の最大になるか（大きな正方形で切って、面積が残るか）
fn leads(forms: &[Form], k: usize) -> bool {
    let all: Vec<Affine> = forms.iter().map(|f| f.0).collect();
    // 頂点は 1 次式 3 つの交わりなので、係数から決まる大きさの中にある
    let size = all.iter().map(|f| f[0].abs()).fold(1.0, f64::max) * all.iter().map(|f| f[1].abs() + f[2].abs()).fold(1.0, f64::max) * 100.0;
    area(&regions(&all, [-size, size, -size, size]).cells[k]) > 1e-9
}

fn area(p: &[[f64; 2]]) -> f64 {
    (0..p.len()).map(|k| p[k][0] * p[(k + 1) % p.len()][1] - p[k][1] * p[(k + 1) % p.len()][0]).sum::<f64>().abs() / 2.0
}

/// 1 次式の max だけの行 $\max(0,x,y)$・$z=\max(0,x,y)$ の、折れる線（2D だけ。値の図はそのままで、重ねる）
fn folded(row: &Row) -> Option<Scene> {
    let text = row.source.trim();
    let text = text.strip_prefix('z').and_then(|t| t.trim_start().strip_prefix('=')).unwrap_or(text).trim();
    if !row.flat || !text.starts_with("max") || !text.ends_with(')') || row.space.view_rows() != Space::standard().view_rows() {
        return None;
    }
    let mut parts = Vec::new();
    if !matches!(row.exprs(text).ok()?.as_slice(), [e] if largest(e, &mut parts)) {
        return None;
    }
    let atom = |e: &Expr| match e {
        Expr::Var(n) if n == "x" => Some([0.0, 1.0, 0.0]),
        Expr::Var(n) if n == "y" => Some([0.0, 0.0, 1.0]),
        _ => None,
    };
    let forms: Vec<Form> = parts.iter().map(|e| read::affine(e, row.params, &atom).map(|f| (f, String::new()))).collect::<Option<_>>()?;
    // 数だけの max・1 文字だけの max は、折れ線の図でない
    if !(1..3).all(|k| forms.iter().any(|f| f.0[k] != 0.0)) {
        return None;
    }
    let mut out = Scene::default();
    if row.draw {
        lay_forms(row, &forms, false, &mut out);
        out.note("折れ線は、最大の 1 次式が 2 つ以上並ぶ所（max が折れる所）");
    }
    Some(out)
}

fn lay_forms(row: &Row, forms: &[Form], filled: bool, out: &mut Scene) {
    let all: Vec<Affine> = forms.iter().map(|f| f.0).collect();
    let pad = |a: f64, b: f64| (a - 0.03 * (b - a), b + 0.03 * (b - a));
    let ((x0, x1), (y0, y1)) = (pad(row.view[0], row.view[1]), pad(row.view[2], row.view[3]));
    let found = regions(&all, [x0, x1, y0, y1]);
    let place = |p: [f64; 2]| row.place(&[p[0], p[1], 0.0]);
    if filled {
        for (k, poly) in found.cells.iter().enumerate().filter(|(_, p)| area(p) > 0.0) {
            let t: Vec<P3> = (1..poly.len() - 1).flat_map(|j| [poly[0], poly[j], poly[j + 1]]).map(place).collect();
            out.fill(Layer::new(Role::Main, &t).tone((k % 250) as u8 + 1).named(&forms[k].1));
            let n = poly.len() as f64;
            let middle = poly.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
            out.labels.push(Label { at: place(middle), text: forms[k].1.clone(), role: Role::Main });
        }
    }
    let lines: Vec<P3> = found.creases.iter().flat_map(|c| [place(c.0), place(c.1), BREAK]).collect();
    if !lines.is_empty() {
        // 塗らないときは、行の色の線だけ
        out.line(Layer::new(if filled || out.kind.is_empty() { Role::Result } else { Role::Main }, &lines));
    }
}

/// 足し算の文を、括弧の外の + と − で項に分ける（書いた順。括弧の中はまとめて 1 つの項）
fn summands(text: &str) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    let (mut depth, mut now, mut sign, mut before) = (0i32, String::new(), 1.0, None);
    for c in text.chars() {
        depth += i32::from("([{⦃⟦".contains(c)) - i32::from(")]}⦄⟧".contains(c));
        let joins = matches!(before, Some('*' | '/' | '^' | '·'));
        if depth == 0 && matches!(c, '+' | '-') && !joins {
            if !now.is_empty() {
                out.push((std::mem::take(&mut now), sign));
                sign = 1.0;
            }
            if c == '-' {
                sign = -sign;
            }
        } else {
            now.push(c);
        }
        before = Some(c);
    }
    out.push((now, sign));
    out
}

fn polygon(row: &Row, r: &Reading) -> Result<Scene, String> {
    let number = |e: &Expr, what: &str| read::constant(e, row.params).ok_or_else(|| format!("{what}が、有限の数に決まりません。使っている文字をスライダーか定義の行で決めてください"));
    let steps: Vec<(C, String)> = match &r.at {
        Some(at) => {
            let e = equation(row, r)?;
            if e.under.len() > 1 {
                return Err("分数の式は項の足し算ではありません。分母を払った多項式を渡してください".into());
            }
            let mut p = [C::new(0.0, 0.0); 2];
            for k in 0..2 {
                let v = row.exprs(&at[k])?;
                p[k] = number(v.first().ok_or("点の座標がありません")?, "点の座標")?;
            }
            let single = r.letters[1] == UNUSED;
            let mut out = chain(row, &e.top, &e.names, p, single)?;
            out.handles.extend(if single { held(row, &at[0], p[0]) } else { None });
            return Ok(out);
        }
        None => {
            // 書いた順の足し算
            let parts = summands(&r.left);
            // Σ で書いた足し算は、1 項ずつ
            if let ([(one, sign)], Some((terms, true))) = (parts.as_slice(), read::parsed(&r.left).and_then(|e| read::listed(&e, row.params))) {
                debug_assert!(!one.is_empty() && *sign == 1.0);
                let each = |e: &Expr| -> Result<(C, String), String> {
                    let v = row.expanded(e)?;
                    let [v] = v.as_slice() else { return Err("項は、複素数 1 つの値にしてください".into()) };
                    let c = number(v, "項の値")?;
                    Ok((c, complex(c)))
                };
                let steps = terms.iter().map(each).collect::<Result<Vec<_>, _>>()?;
                return Ok(arrows(row, String::new(), &steps));
            }
            if parts.len() < 2 {
                return Err("足し算の項が 1 つしかありません。式 f(z, w) と点 (z₀, w₀) を渡すか、項の足し算を書いてください".into());
            }
            let mut all = Vec::new();
            for (e, sign) in parts {
                let v = row.exprs(&e)?;
                let [one] = v.as_slice() else { return Err("項は、複素数 1 つの値にしてください".into()) };
                let c = number(one, "項の値")? * sign;
                all.push((c, complex(c)));
            }
            all
        }
    };
    Ok(arrows(row, String::new(), &steps))
}

/// 点 `z` を決める式が、スライダー 2 つの $s+iq$ なら、つかめる点に（書き込む先は、値がちょうど実部・虚部のスライダー）
fn held(row: &Row, text: &str, z: C) -> Option<InputPoint> {
    let e = row.exprs(text).ok()?.first()?.clone();
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    let mut write = [Write::None, Write::None, Write::None];
    for n in used {
        let v = row.params.get(&n).filter(|v| v.im == 0.0)?;
        let mut moved = row.params.clone();
        moved.insert(n.clone(), v + 1.0);
        let step = read::constant(&e, &moved)? - z;
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * (1.0 + b.abs());
        let k = if near(step.re, 1.0) && near(step.im, 0.0) && near(z.re, v.re) { 0 } else if near(step.re, 0.0) && near(step.im, 1.0) && near(z.im, v.re) { 1 } else { return None };
        write[k] = Write::Param(n);
    }
    write.iter().any(|w| *w != Write::None).then(|| InputPoint { at: row.place(&[z.re, z.im, 0.0]), write, within: None })
}

/// 多項式の項を、次数の低い順に点 `p` の値の矢印にしてつなぐ。`single`: 1 変数か（2 つ目の文字は使わない）
pub(super) fn chain(row: &Row, t: &Terms, names: &[String; 2], p: [C; 2], single: bool) -> Result<Scene, String> {
    let all = ordered(t);
    if all.is_empty() {
        return Err("項がありません（式がいつも 0 です）".into());
    }
    let steps: Vec<(C, String)> = all
        .iter()
        .map(|((m, n), c)| {
            let v = c * p[0].powi(*m) * p[1].powi(*n);
            if v.re.is_finite() && v.im.is_finite() { Ok((v, term_text(*c, (*m, *n), names))) } else { Err("この点では、項の値が決まりません（0 の負の累乗）".to_string()) }
        })
        .collect::<Result<_, String>>()?;
    let at = if single { format!("{} = {}", names[0], complex(p[0])) } else { format!("{} = {}, {} = {}", names[0], complex(p[0]), names[1], complex(p[1])) };
    let mut out = arrows(row, format!("{} の {at} での", sum_text(t, names)), &steps);
    if single {
        let z = row.place(&[p[0].re, p[0].im, 0.0]);
        out.point(Layer::new(Role::Main, &[z]));
        out.labels.push(Label { at: z, text: names[0].clone(), role: Role::Main });
    }
    out.note(sizes_text(&steps));
    out.note(closing_text(&all, &steps, names, p, single));
    Ok(out)
}

/// 矢印ごとの大きさと偏角の文（いつも 1 行）
fn sizes_text(steps: &[(C, String)]) -> String {
    let one = |(v, tag): &(C, String)| if v.norm() == 0.0 { format!("{tag}: 大きさ 0") } else { format!("{tag}: 大きさ {}, 偏角 {}°", num(v.norm()), num(if v.im == 0.0 { if v.re < 0.0 { 180.0 } else { 0.0 } } else { v.arg().to_degrees() })) };
    format!("矢印ごとに、{}", steps.iter().map(one).collect::<Vec<_>>().join(" ／ "))
}

/// 大きさだけから、偏角を動かして閉じられるかの文（いつも 1 行）
fn closing_text(all: &[((i32, i32), C)], steps: &[(C, String)], names: &[String; 2], p: [C; 2], single: bool) -> String {
    let sizes: Vec<f64> = steps.iter().map(|s| s.0.norm()).collect();
    let top = (0..sizes.len()).max_by(|a, b| sizes[*a].total_cmp(&sizes[*b])).unwrap_or(0);
    let rest: f64 = sizes.iter().enumerate().filter(|(k, _)| *k != top).map(|x| x.1).sum();
    let (most, tag) = (sizes[top], &steps[top].1);
    // 丸めの範囲で等しいか
    let even = (most - rest).abs() <= 1e-12 * (most + rest);
    let where_ = if single { format!("|{}| = {}", names[0], num(p[0].norm())) } else { format!("(|{}|, |{}|) = ({}, {})", names[0], names[1], num(p[0].norm()), num(p[1].norm())) };
    if most == 0.0 {
        return "どの項も 0 です".into();
    }
    if most > rest && !even {
        let head = format!("絶対値が最大の項 {tag} の大きさ {} が、残りの合計 {} より大きいので、{where_} のままでは、偏角をどう動かしても閉じません", num(most), num(rest));
        if !single {
            return format!("{head}（この大きさの解は無い）");
        }
        // ルーシェの定理: 円の中の零点の数は、絶対値が最大の項と同じ
        let low = all.iter().map(|t| t.0 .0).min().unwrap_or(0).min(0);
        return format!("{head}。円の上に根は無く、円の中の根は {} 個（重複こみ。ルーシェの定理）", all[top].0 .0 - low);
    }
    // 項が 2 つなら、偏角を 1 つ回すだけで向かい合わせにできる
    if let ([_, _], true) = (all, even) {
        return format!("2 本の長さが同じ {} なので、偏角を選べば向かい合って閉じます: {where_} になる解があります", num(most));
    }
    // 項が 3 つで、指数が 1 直線に並ばなければ、2 つの偏角で 3 本の向きを自由に選べる
    if let ([a, b, c], false) = (all, single) {
        let turn = |x: &((i32, i32), C)| (i64::from(x.0 .0 - a.0 .0), i64::from(x.0 .1 - a.0 .1));
        let (u, v) = (turn(b), turn(c));
        if u.0 * v.1 != u.1 * v.0 {
            let list = sizes.iter().map(|s| num(*s)).collect::<Vec<_>>().join(", ");
            return if even {
                format!("3 本の長さ {list} は、退化した三角形になります（いちばん長い辺が残りの 2 つの和）。{where_} は、解の大きさの範囲の縁の上です")
            } else {
                format!("3 本の長さ {list} は三角形の 3 辺になるので（どの辺も残りの 2 つの和より短い）、偏角を選べば閉じます: {where_} になる解があります")
            };
        }
    }
    format!("絶対値が最大の項 {tag} の大きさ {} は、残りの合計 {} 以下なので、大きさだけからは、{where_} になる解があるかは決まりません", num(most), num(rest))
}

/// 値を頭と尾でつないだ矢印の絵
fn arrows(row: &Row, told: String, steps: &[(C, String)]) -> Scene {
    let total: C = steps.iter().map(|s| s.0).sum();
    let size: f64 = steps.iter().map(|s| s.0.norm()).sum();
    let closed = total.norm() <= 1e-12 * size;
    let mut out = Scene::new(format!("項の多角形: {told} {} 項の値を、頭と尾でつないだ矢印", steps.len()).replace("  ", " "));
    let place = |c: C| row.place(&[c.re, c.im, 0.0]);
    let mut now = C::new(0.0, 0.0);
    for (k, (v, tag)) in steps.iter().enumerate() {
        out.arrows.push(Arrow { role: Role::Main, tone: (k % 250) as u8 + 1, from: place(now), to: place(now + v), tag: tag.clone() });
        now += v;
    }
    if !closed {
        out.arrows.push(Arrow { role: Role::Result, from: place(C::new(0.0, 0.0)), to: place(total), ..Default::default() });
        out.labels.push(Label { at: place(total / 2.0), text: "和".into(), role: Role::Result });
    }
    out.point(Layer::new(Role::Aux, &[place(C::new(0.0, 0.0))]));
    out.point(Layer::new(Role::Result, &[place(total)]));
    out.note(if closed { "多角形が閉じました: 項の和は、丸めの範囲で 0 です".to_string() } else { format!("閉じない隙間（始点 0 から終点まで）が、項の和 {} そのものです。大きさ {}", complex(total), num(total.norm())) });
    out
}

/// 1 変数の多項式の、最大の項: $\ln\lvert z\rvert$ の軸を、絶対値が最大の項で縦の帯に分ける。つり合う大きさは、根の大きさのおおよそ
fn single_dominant(row: &Row, r: &Reading) -> Result<Scene, String> {
    let e = equation(row, r)?;
    if e.under.len() > 1 {
        return Err("分数の式の項は、大きさの対数が 1 次式になりません。分母を払った多項式を渡してください".into());
    }
    if e.top.is_empty() {
        return Err("項がありません（式がいつも 0 です）".into());
    }
    let z = &e.names[0];
    let all = ordered(&e.top);
    let mut out = Scene::new(format!("大きさが最大の項ごとの塗り分け: {} の {} 項。横 ln|{z}|（縦には変わりません）", sum_text(&e.top, &e.names), all.len()));
    if !row.draw {
        return Ok(out);
    }
    let forms: Vec<Form> = all.iter().map(|((m, _), c)| ([c.norm().ln(), *m as f64, 0.0], format!("|{}|", term_text(*c, (*m, 0), &e.names).trim_start_matches('−')))).collect();
    lay_forms(row, &forms, row.settings.on(FILL, true), &mut out);
    // 左から順に、次に大きくなる項（傾きの大きい項のうち、いちばん早く追いつくもの）
    let mut now = 0;
    let mut found = Vec::new();
    while let Some((next, x)) = (now + 1..all.len()).map(|k| (k, (forms[now].0[0] - forms[k].0[0]) / (forms[k].0[1] - forms[now].0[1]))).min_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))) {
        found.push(format!("|{z}| ≈ {} に {} 個", num(x.exp()), all[next].0 .0 - all[now].0 .0));
        now = next;
    }
    out.note(if found.is_empty() { "項が 1 つなので、つり合う所はありません".to_string() } else { format!("となりの項とつり合う大きさ（0 でない根の大きさのおおよその見積もり。近似）: {}", found.join("、")) });
    out.note("つり合う線は近似で、根の大きさそのものではありません。線どうしが近いほど、ずれが大きくなります".to_string());
    Ok(out)
}
