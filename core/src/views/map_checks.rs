//! 写像 $F(u,v)$ の像の図の検査: 重なりの枚数・像の縁・等角の破れ・3 つの面積を、定義から数えて見せる。
//!
//! 写した先の小窓（[`super::image_pane`]）の頼みの 2 つ。頼みの形は `仕事;本体の範囲;小窓の範囲;点 u,v;色` で、2 行目から領域の行の
//! 媒介変数の範囲と文（`figure` と同じ。文が空なら、本体の範囲の長方形を領域にする）。
//!
//! | 仕事 | 答え |
//! |---|---|
//! | `checks` | 小窓に重ねる絵。枚数（か等角の破れ）の色・領域の縁の像・折り目の像・調べる点。`notes` はいつも [`NOTES`] 行 |
//! | `checksfrom` | 本体に重ねる絵。$\det DF=0$ の線・調べる点に戻る点 |
//!
//! - 重なりの枚数 $N(p)=\#\{q\in D\mid F(q)=p\}$: 領域の三角形を細かくして写し（[`sheet`]）、横の線ごとに数える（[`cover`]）
//! - 点 1 つでは、異なる点の数・重複度・向きを付けた数を分けて言う（[`roots`]）
//! - 像の本当の縁: 領域の縁の像と折り目の像を細かい線にして、片側だけが枚数 0 の所
//! - $F_z=\frac12(\partial_x-i\partial_y)F$・$F_{\bar z}=\frac12(\partial_x+i\partial_y)F$ は $DF$ の成分から、定義の式のとおりに
//!
//! 数値の近似なので、文には ≈ か「数値で探した」を付ける。決められないものは、そう書く。

mod cover;
pub(crate) mod measures;
mod roots;
mod sheet;

use super::image_pane::{curve, outline_of, Bend, Path, PlaneMap, Shape, Window};
use super::Row;
use crate::scene::{Layer, Palette, Role, Scene, BREAK, P3};
use cover::Cover;
pub(super) use roots::Back;
use roots::Root;
pub(super) use sheet::{diagonal, Sheet};
use std::cell::RefCell;
use std::rc::Rc;

pub(super) type P = [f64; 2];

/// 説明の行の数（スライダーを動かしても変わらない）
pub const NOTES: usize = 5;
/// 走査線の数
const LINES: usize = 1200;
/// 枚数ごとの色の番号（1 枚・2 枚・…。線の色と重ならない番号だけを回す）
const COUNT_TONES: [u8; 6] = [3, 5, 4, 6, 7, 8];
/// 領域の縁の像・折り目の像の色の番号
const RIM_TONE: u8 = 2;
const FOLD_TONE: u8 = 1;
/// この割合より狭い所の枚数は、つなぎ目の誤差と見て言わない
const SLIGHT: f64 = 1e-4;

pub(super) fn distance(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub(super) fn middle(a: P, b: P) -> P {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}

/// $(F_z,\ F_{\bar z})$（実部と虚部）: $\frac12(F_x\mp iF_y)$
pub fn wirtinger(b: &Bend) -> (P, P) {
    let [[ux, uy], [vx, vy]] = b.0;
    ([0.5 * (ux + vy), 0.5 * (vx - uy)], [0.5 * (ux - vy), 0.5 * (vx + uy)])
}

/// 等角の破れ $\lvert F_{\bar z}/F_z\rvert$
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ratio {
    Value(f64),
    /// $F_z=0$ で $F_{\bar z}\ne0$（裏返しの等角）
    Infinite,
    /// どちらも 0（0/0）
    Undefined,
}

/// `scale` は、まわりの $DF$ の大きさ（これに比べて丸めの誤差ほどなら 0 と見る。分からなければ 0）
pub fn ratio(b: &Bend, scale: f64) -> Ratio {
    let (z, bar) = wirtinger(b);
    let (z, bar) = (z[0].hypot(z[1]), bar[0].hypot(bar[1]));
    let top = z.max(bar);
    if top <= 1e-14 * scale || top == 0.0 {
        Ratio::Undefined
    } else if z <= 4e-15 * top {
        Ratio::Infinite
    } else if bar <= 4e-15 * top {
        Ratio::Value(0.0)
    } else {
        Ratio::Value(bar / z)
    }
}

/// 有効数字 4 桁ほど（`tiny` 以下は 0）
pub(super) fn figure(v: f64, tiny: f64) -> String {
    if v.abs() <= tiny {
        return "0".into();
    }
    if v.abs() >= 1e6 || v.abs() < 1e-3 {
        return format!("{v:.2e}").replace('-', "−");
    }
    let digits = (3 - v.abs().log10().floor() as i32).clamp(0, 6) as usize;
    let s = format!("{v:.digits$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    s.replace('-', "−")
}

pub(super) fn complex(v: P) -> String {
    let tiny = 1e-12 * v[0].hypot(v[1]);
    let (re, im) = (figure(v[0], tiny), figure(v[1].abs(), tiny));
    match (re.as_str(), im.as_str()) {
        (_, "0") => re,
        ("0", _) => format!("{}{im}i", if v[1] < 0.0 { "−" } else { "" }),
        _ => format!("{re} {} {im}i", if v[1] < 0.0 { "−" } else { "+" }),
    }
}

/// 点 1 つの等角の破れの文（カーソルの点）
pub fn point_text(b: &Bend) -> String {
    if !b.finite() {
        return "F_z・F_z̄ の値がありません".into();
    }
    let (z, bar) = wirtinger(b);
    let what = match ratio(b, 0.0) {
        Ratio::Value(v) => format!("= {}", figure(v, 0.0)),
        Ratio::Infinite => "= ∞（分母だけが 0）".into(),
        Ratio::Undefined => "は決まらない（0/0）".into(),
    };
    let top = z[0].hypot(z[1]).max(bar[0].hypot(bar[1]));
    let clean = |v: P| v.map(|x| if x.abs() <= 4e-15 * top { 0.0 } else { x });
    format!("F_z = {}・F_z̄ = {}・|F_z̄/F_z| {what}", complex(clean(z)), complex(clean(bar)))
}

/// 領域
pub(super) struct Region {
    pub(super) cells: Vec<[P; 3]>,
    rim: Vec<Path>,
    /// 画面の範囲で切れているか（式が無い・画面の外へ続く）
    pub(super) cut: bool,
}

/// 細かい線の数
const FINE: usize = 2048;

/// 領域を囲む長方形に、読むときの余白を付けたもの
pub(super) fn roomy(b: &[f64; 4]) -> [f64; 4] {
    let m = 0.031 * (b[1] - b[0]).max(b[3] - b[2]);
    [b[0] - m, b[1] + m, b[2] - m, b[3] + m]
}

pub(super) fn region(row: &Row, ranges: &str, source: &str, area: &[f64; 4]) -> Result<Region, String> {
    if source.is_empty() {
        let [x0, x1, y0, y1] = *area;
        let (a, b, c, d) = ([x0, y0], [x1, y0], [x1, y1], [x0, y1]);
        return Ok(Region { cells: vec![[a, b, c], [a, c, d]], rim: vec![Path::Line(vec![a, b, c, d, a])], cut: true });
    }
    let first = Shape::read(row, source, ranges, area)?;
    if first.fills.is_empty() {
        return Err("領域には、塗られる形の行（x²+y² ≤ 1・三角形・{(u,v) ∣ …} など）を選んでください".into());
    }
    // 画面より小さい領域は、その大きさに合わせて読み直す（縁の線が細かくなる）
    let all = || first.fills.iter().flatten();
    let span = |j: usize| all().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[j]), b.max(p[j])));
    let ((x0, x1), (y0, y1)) = (span(0), span(1));
    let (w, h) = (area[1] - area[0], area[3] - area[2]);
    let cut = x0 <= area[0] + 1e-9 * w || x1 >= area[1] - 1e-9 * w || y0 <= area[2] + 1e-9 * h || y1 >= area[3] - 1e-9 * h;
    let shape = if cut || (x1 - x0 > 0.8 * w && y1 - y0 > 0.8 * h) {
        first
    } else {
        let m = 0.03 * (x1 - x0).max(y1 - y0);
        let near = [x0 - m, x1 + m, y0 - m, y1 + m];
        match Shape::read(row, source, ranges, &near) {
            Ok(s) if !s.fills.is_empty() => s,
            _ => first,
        }
    };
    Ok(Region { cells: shape.fills.clone(), rim: outline_of(shape), cut })
}

/// 折れ線を、像の線と縁の判定に足りる細かさに分ける
fn fine(path: &Path) -> Vec<f64> {
    match path {
        Path::Line(p) => {
            let each = (FINE / (p.len() - 1).max(1)).max(1);
            (0..=(p.len() - 1) * each).map(|k| k as f64 / each as f64).collect()
        }
        Path::Exact { range, .. } => (0..=FINE).map(|k| range.0 + (range.1 - range.0) * k as f64 / FINE as f64).collect(),
    }
}

/// 像の線 1 本を、本当の縁の部分と、像の中を通る部分に分ける: 線の両側へ少し動いて、片側だけが像の外か
struct Split {
    edge: Vec<P>,
    inner: Vec<P>,
    /// 長さ
    long: [f64; 2],
}

const NONE: P = [f64::NAN; 2];

fn split(line: &[P], cover: &Cover) -> Split {
    let gap = 2.0 * cover.step().max((cover.rect[1] - cover.rect[0]) / LINES as f64);
    let pairs: Vec<Option<bool>> = line
        .windows(2)
        .map(|w| {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let n = d[0].hypot(d[1]);
            if !(n > 0.0) {
                return None;
            }
            let (m, side) = (middle(w[0], w[1]), [-d[1] / n * gap, d[0] / n * gap]);
            let on = |s: f64| cover.at([m[0] + s * side[0], m[1] + s * side[1]]) > 0;
            Some(on(1.0) != on(-1.0))
        })
        .collect();
    let mut out = Split { edge: Vec::new(), inner: Vec::new(), long: [0.0; 2] };
    let mut last = None;
    for (k, w) in line.windows(2).enumerate() {
        let Some(mut on) = pairs[k] else { continue };
        // 1 つだけ違う判定は、まわりに合わせる
        let around: Vec<bool> = (k.saturating_sub(2)..(k + 3).min(pairs.len())).filter_map(|j| pairs[j]).collect();
        if around.iter().filter(|v| **v == on).count() == 1 && around.len() > 2 {
            on = !on;
        }
        let list = if on { &mut out.edge } else { &mut out.inner };
        out.long[usize::from(!on)] += distance(w[0], w[1]);
        if last != Some(on) || list.last().is_none_or(|p| distance(*p, w[0]) > 0.0) {
            if !list.is_empty() {
                list.push(NONE);
            }
            list.push(w[0]);
        }
        list.push(w[1]);
        last = Some(on);
    }
    out
}

/// 本当の縁の線の長さ [領域の縁の像, 折り目の像]。同じ所を何度も通る線（$u$ と $-u$ が同じ縁へ写る）は、1 回分に数える
fn shares(kinds: [&[Split]; 2], cell: f64) -> [f64; 2] {
    // マスごとに、線が通った回数。続けて通っている間は 1 回
    let mut passes: std::collections::HashMap<[i64; 2], (u32, usize)> = Default::default();
    let mut parts: Vec<(usize, [i64; 2], f64)> = Vec::new();
    let mut at = 0;
    for (kind, list) in kinds.into_iter().enumerate() {
        for line in list {
            at += 1000;
            for w in line.edge.windows(2).filter(|w| w.iter().all(|p| p[0].is_finite())) {
                let long = distance(w[0], w[1]);
                let n = (2.0 * long / cell).ceil().max(1.0) as usize;
                for k in 0..n {
                    let t = (k as f64 + 0.5) / n as f64;
                    let key = [0, 1].map(|j| ((w[0][j] + t * (w[1][j] - w[0][j])) / cell + 0.123).floor() as i64);
                    let seen = passes.entry(key).or_insert((0, 0));
                    if seen.0 == 0 || at > seen.1 + 40 {
                        seen.0 += 1;
                    }
                    seen.1 = at;
                    at += 1;
                    parts.push((kind, key, long / n as f64));
                }
            }
        }
    }
    let mut out = [0.0; 2];
    for (kind, key, long) in parts {
        out[kind] += long / passes[&key].0 as f64;
    }
    out
}

/// 調べた結果
pub(super) struct Checked {
    sheet: Sheet,
    cover: Option<Cover>,
    /// 折り目の線（写す前）と、符号の変わらない臨界点
    pub(super) folds: Vec<Vec<P>>,
    /// 領域の外まで続けた折り目の線（本体の絵に薄く。領域が見えている範囲そのものなら無し）
    beyond: Vec<Vec<P>>,
    touches: Vec<(P, Bend)>,
    rim: Vec<Split>,
    fold_image: Vec<Split>,
    /// どこでも det DF = 0
    pub(super) flat: bool,
    back: Back,
    about: P,
    pub(super) notes: Vec<String>,
    /// 領域の縁の線（写す前）
    lines: Vec<Vec<P>>,
    /// 極があるので、この範囲（像の側）に写る所だけを調べたか
    within: Option<[f64; 4]>,
}

impl Checked {
    /// 領域の中ほどの 1 点の像（`view` に入る、いちばん真ん中に近い頂点）
    pub(super) fn some_image(&self, view: [f64; 4]) -> P {
        let s = &self.sheet;
        let n = s.from.len() as f64;
        let mid = s.from.iter().fold([0.0; 2], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
        // 真ん中（多くの例で臨界点）を避けて、領域の大きさの 1/6 だけずらした所
        let near = [mid[0] + s.size / 6.0, mid[1] + s.size / 11.0];
        let seen = |p: &P| view[0] < p[0] && p[0] < view[1] && view[2] < p[1] && p[1] < view[3];
        (0..s.from.len()).filter(|&k| seen(&s.to[k])).min_by(|&a, &b| distance(s.from[a], near).total_cmp(&distance(s.from[b], near))).map_or([0.0; 2], |k| s.to[k])
    }

    /// 符号を変えない臨界点ごとの (点, 像, 像へ戻る点)
    pub(super) fn critical(&self, map: &PlaneMap) -> Vec<(P, P, Back)> {
        let job = crate::timing::job();
        self.touches
            .iter()
            .map(|(z, _)| {
                // 数値で詰めた点の、丸めの分を落とす
                let z = z.map(|v| if v.abs() < 1e-7 * self.sheet.size { 0.0 } else { v });
                let w = map.at(&[z])[0];
                (z, w, if job.out_of_time() { Back::Unknown } else { roots::back(map, &self.sheet, &self.lines, w) })
            })
            // 領域の外へ外れた点（自分の像へ戻る点が、領域の中に無い）は、臨界点に数えない
            .filter(|(_, _, back)| !matches!(back, Back::Points(p) if p.is_empty()))
            .collect()
    }
}

/// 調べる頼み
pub(super) struct Asked<'a> {
    pub ranges: &'a str,
    /// 領域の行の文（空なら `area` の長方形）
    pub source: &'a str,
    pub area: &'a [f64; 4],
    /// 戻る点を数える点
    pub about: P,
    /// 極が領域にあるとき、像のこの範囲に写る所だけを調べる（無ければ、数えない）
    pub window: Option<[f64; 4]>,
}

thread_local! {
    /// 最後に調べたもの（小窓と本体の 2 つの頼みが、同じ計算を使う）
    static LAST: RefCell<Option<(String, Rc<Checked>)>> = const { RefCell::new(None) };
}

pub(super) fn check(row: &Row, map: &PlaneMap, asked: Asked) -> Result<Rc<Checked>, String> {
    let Asked { ranges, source, area, about, window } = asked;
    let key = crate::timing::digest(&[&row.key("map_checks"), &ranges, &source, area, &about, &window]);
    if let Some(c) = LAST.with(|l| l.borrow().as_ref().filter(|(k, _)| *k == key).map(|l| l.1.clone())) {
        return Ok(c);
    }
    let region = region(row, ranges, source, area)?;
    let mut sheet = Sheet::new(map, &region.cells).ok_or("この領域には面積がありません")?;
    let within = window.filter(|_| sheet.broken);
    if let Some(w) = &within {
        sheet = Sheet::within(map, &region.cells, w).ok_or("領域の像が、見えている範囲にありません")?;
    }
    let pairs = sheet.pairs();
    if pairs.is_empty() {
        return Err("領域の中に、写像の値のある所がありません".into());
    }
    let tiny = sheet.tiny();
    let flat = sheet.bend.iter().map(|b| b.det()).filter(|v| v.is_finite()).all(|v| v.abs() <= tiny);
    let cover = match &within {
        _ if flat => None,
        Some(w) if sheet.sure => Cover::within(pairs.iter().map(|c| (&c.0, &c.1)), LINES, *w),
        None if !sheet.broken => Cover::new(pairs.iter().map(|c| (&c.0, &c.1)), LINES),
        _ => None,
    };
    let (folds, touches) = if flat { (Vec::new(), Vec::new()) } else { (sheet.folds(map), sheet.touches(map)) };
    let beyond = if flat || source.is_empty() {
        Vec::new()
    } else {
        let [x0, x1, y0, y1] = *area;
        let (a, b, c, d) = ([x0, y0], [x1, y0], [x1, y1], [x0, y1]);
        Sheet::new(map, &[[a, b, c], [a, c, d]]).map_or(Vec::new(), |s| s.folds(map))
    };
    let mut rect = within.unwrap_or([f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY]);
    for p in pairs.iter().flat_map(|c| c.1).filter(|_| within.is_none()) {
        rect = [rect[0].min(p[0]), rect[1].max(p[0]), rect[2].min(p[1]), rect[3].max(p[1])];
    }
    let pane = Window::new(rect);
    let trace = |path: &Path| -> Split {
        let mut line = curve(map, &|s| path.at(s), fine(path), &pane);
        if let Some([a, b, c, d]) = within {
            // 調べた範囲の外の線は、縁かを決められないので出さない
            line.iter_mut().filter(|p| !(a <= p[0] && p[0] <= b && c <= p[1] && p[1] <= d)).for_each(|p| *p = NONE);
        }
        match &cover {
            Some(c) => split(&line, c),
            None => Split { edge: Vec::new(), inner: line, long: [0.0; 2] },
        }
    };
    let rim: Vec<Split> = region.rim.iter().map(trace).collect();
    let fold_image: Vec<Split> = folds.iter().cloned().map(|l| trace(&Path::Line(l))).collect();
    let lines: Vec<Vec<P>> = region.rim.iter().map(|r| r.at(&fine(r))).collect();
    let back = roots::back(map, &sheet, &lines, about);
    let mut out = Checked { sheet, cover, folds, beyond, touches, rim, fold_image, flat, back, about, notes: Vec::new(), lines, within };
    out.notes = notes(&out, map, region.cut);
    let out = Rc::new(out);
    LAST.with(|l| *l.borrow_mut() = Some((key, out.clone())));
    Ok(out)
}

fn percent(v: f64) -> String {
    match 100.0 * v {
        p if p < 0.1 => "0.1% 未満".into(),
        p if p < 10.0 || (p > 99.0 && p < 99.95) => format!("{p:.1}%"),
        p => format!("{p:.0}%"),
    }
}

/// 説明の行（いつも [`NOTES`] 行）
fn notes(c: &Checked, map: &PlaneMap, cut: bool) -> Vec<String> {
    let inside = match (c.within.is_some(), cut) {
        (true, _) => "（像の、見えている範囲の中）",
        (_, true) => "（本体に見えている範囲の中）",
        _ => "",
    };
    let pole = "値の無い所か、限りなく大きくなる所（極）が領域にあるので";
    let sheets = match &c.cover {
        _ if c.flat => format!("重なりの枚数: どこでも det DF = 0 で、像は線か点につぶれています{inside}"),
        None => format!("重なりの枚数: {pole}、像の全体では数えません（点ごとには、下の行で数えます）"),
        Some(cover) => {
            let whole = cover.area();
            let list: Vec<String> = cover.by_count().iter().filter(|(_, a)| *a > SLIGHT * whole).map(|(n, a)| format!("{n} 枚が {}", percent(a / whole))).collect();
            format!("重なりの枚数 ≈ {}{inside}。折り目の線の上では、重なって 1 つになる点があるので、両側と違います", list.join("・"))
        }
    };
    let edge = {
        let gap = c.cover.as_ref().map_or(1.0, Cover::step);
        let [rim, fold] = shares([&c.rim, &c.fold_image], 4.0 * gap);
        let whole = rim + fold;
        let [out, inner] = c.rim.iter().fold([0.0; 2], |a, s| [a[0] + s.long[0], a[1] + s.long[1]]);
        let hidden = inner > 0.01 * (out + inner);
        match &c.cover {
            Some(_) if whole > 0.0 => {
                let first = if fold <= 0.002 * whole {
                    "像の本当の縁は、全部が領域の縁の像です".to_string()
                } else if rim <= 0.002 * whole {
                    "像の本当の縁は、全部が折り目（det DF = 0）の像です".to_string()
                } else {
                    format!("像の本当の縁 ≈ 領域の縁の像 {} + 折り目（det DF = 0）の像 {}", percent(rim / whole), percent(fold / whole))
                };
                let more = if hidden { "。領域の縁の像の細い線の所は、像の中を通り、縁ではありません" } else { "" };
                format!("{first}{more}")
            }
            Some(_) => "像の縁: 決められません".into(),
            None => format!("像の縁: {}、決めません", if c.flat { "像に面積が無いので" } else { pole }),
        }
    };
    let areas = match &c.cover {
        None if !c.flat => format!("面積: {pole}、数えません"),
        Some(cover) if c.within.is_some() => format!("面積: {pole}、∬|det DF| は数を出しません・像そのものの、見えている範囲の中の面積 ≈ {}", figure(cover.area(), 0.0)),
        cover => {
            let (whole, signed) = if c.flat { (0.0, 0.0) } else { c.sheet.integrals(map) };
            let image = cover.as_ref().map_or(0.0, Cover::area);
            let tiny = 1e-6 * whole;
            let same = |a: f64, b: f64| (a - b).abs() <= 2e-3 * whole;
            let why = match (same(whole, signed.abs()), same(whole, image)) {
                _ if c.flat => "",
                (true, true) => "。折り返しも重なりも無く、大きさは同じです",
                (true, false) => "。裏返る所は無く、重なった分だけ像の面積が小さくなります",
                (false, true) => "。裏返る所はありますが、重なりません",
                (false, false) => "。裏返る所の分が 2 つ目で打ち消し合い、重なった分だけ 3 つ目が小さくなります",
            };
            format!("∬|det DF| ≈ {}・∬det DF ≈ {}・像そのものの面積 ≈ {}{why}", figure(whole, tiny), figure(signed, tiny), figure(image, tiny))
        }
    };
    vec![sheets, edge, areas, back_text(c), bends(c)]
}

/// 調べる点に戻る点の文
fn back_text(c: &Checked) -> String {
    let p = format!("点 ({}, {})", figure(c.about[0], 1e-12), figure(c.about[1], 1e-12));
    match &c.back {
        Back::Many => format!("{p} に戻る点: 線か面になって並ぶので、数えられません"),
        Back::Unknown => format!("{p} に戻る点の数は、数値では決められません"),
        Back::Points(list) if list.is_empty() => format!("{p} に戻る点は、見つかりません（数値で探した）"),
        Back::Points(list) => {
            let n = list.len();
            let (critical, edge) = (list.iter().filter(|r| r.critical).count(), list.iter().filter(|r| r.edge).count());
            let whole = list.iter().map(|r| r.multiplicity).sum::<Option<u32>>();
            let signed = list.iter().map(|r| r.degree).sum::<Option<i32>>();
            let mut out = format!("{p} に戻る点（数値で探した）: 異なる点 {n} 個");
            if critical > 0 {
                out += &format!("（うち臨界点 {critical} 個）");
            }
            out += &match whole {
                Some(m) => format!("・重複度を足して {m}"),
                None => "・重複度は決められません".into(),
            };
            if edge > 0 {
                out += &format!("。{edge} 個は領域の縁の上で、縁を含むときだけ数えます");
            } else {
                out += &match signed {
                    Some(d) => format!("・向きを付けて {}", d.to_string().replace('-', "−")),
                    None => "・向きを付けた数は決められません".into(),
                };
            }
            // 元の側が一様なときの、像の側の濃さ（個数だけでは決まらない）
            if critical == 0 {
                out += &format!("・1/|det DF| の和 ≈ {}", figure(list.iter().map(|r| 1.0 / r.bend.det().abs()).sum(), 1e-12));
            }
            out
        }
    }
}

/// 等角の破れの文
fn bends(c: &Checked) -> String {
    let scale = c.sheet.slope();
    let (mut low, mut high, mut none) = (f64::INFINITY, 0.0f64, false);
    for b in c.sheet.bend.iter().filter(|b| b.finite()) {
        match ratio(b, scale) {
            Ratio::Value(v) => (low, high) = (low.min(v), high.max(v)),
            Ratio::Infinite => (low, high) = (low.min(f64::INFINITY), f64::INFINITY),
            Ratio::Undefined => none = true,
        }
    }
    none |= c.touches.iter().any(|(_, b)| b.axes()[0] <= 1e-3 * scale);
    let word = |v: f64| if v == f64::INFINITY { "∞".to_string() } else { figure(v, 1e-9) };
    let all = low == f64::INFINITY && high == f64::INFINITY;
    let mut out = if low == f64::INFINITY && high == 0.0 {
        "等角の破れ |F_z̄/F_z| は、どこでも決まりません（0/0）".to_string()
    } else if high <= 1e-9 {
        "等角の破れ |F_z̄/F_z| = 0: 調べた点では等角です".into()
    } else if all {
        "等角の破れ |F_z̄/F_z| = ∞: 調べた点では F_z = 0 で、裏返しの等角です".into()
    } else if high.is_finite() && high - low <= 1e-9 * high {
        format!("等角の破れ |F_z̄/F_z| ≈ {}（どこでも同じ）", word(high))
    } else {
        format!("等角の破れ |F_z̄/F_z| ≈ {}〜{}（0 が等角、1 が折り目、1 より大きいと裏返し）", word(low), word(high))
    };
    if none && !(low == f64::INFINITY && high == 0.0) {
        out += "。F_z も F_z̄ も 0 で、決まらない（0/0）点があります";
    }
    out
}

fn lift(list: &[P]) -> Vec<P3> {
    list.iter().map(|p| if p[0].is_finite() { [p[0], p[1], 0.0] } else { BREAK }).collect()
}

fn chain<'a>(list: impl Iterator<Item = &'a Vec<P>>) -> Vec<P> {
    let mut out: Vec<P> = Vec::new();
    for l in list.filter(|l| !l.is_empty()) {
        if !out.is_empty() {
            out.push(NONE);
        }
        out.extend(l);
    }
    out
}

/// 小窓の絵
pub(super) fn image(c: &Checked, bent: bool) -> Scene {
    let mut out = Scene::new("写像の検査");
    if bent {
        fill_bends(&mut out, c);
    } else if let Some(cover) = &c.cover {
        let half = 0.5 * cover.step();
        let whole = cover.area();
        for (n, _) in cover.by_count().into_iter().filter(|(_, a)| *a > SLIGHT * whole) {
            let mut points: Vec<P3> = Vec::new();
            for (j, runs) in cover.lines.iter().enumerate() {
                let (a, b) = (cover.height(j) - half, cover.height(j) + half);
                for r in runs.iter().filter(|r| r.count == n) {
                    let (p, q) = (r.from, r.to);
                    points.extend([[p, a, 0.0], [q, a, 0.0], [q, b, 0.0], [p, a, 0.0], [q, b, 0.0], [p, b, 0.0]]);
                }
            }
            out.fill(Layer::new(Role::Main, &points).tone(COUNT_TONES[(n as usize - 1) % COUNT_TONES.len()]).named(&format!("{n} 枚")));
        }
    }
    for (list, tone, name) in [(&c.rim, RIM_TONE, "領域の縁の像"), (&c.fold_image, FOLD_TONE, "折り目の像")] {
        for (role, line, more) in [(Role::Aux, chain(list.iter().map(|s| &s.inner)), "（像の中）"), (Role::Result, chain(list.iter().map(|s| &s.edge)), "（本当の縁）")] {
            if !line.is_empty() {
                out.line(Layer::new(role, &lift(&line)).tone(tone).named(&format!("{name}{}", if c.cover.is_some() { more } else { "" })));
            }
        }
    }
    out.point(Layer::new(Role::Result, &lift(&[c.about])).named("調べる点"));
    out.notes = c.notes.clone();
    debug_assert_eq!(out.notes.len(), NOTES);
    out
}

/// 等角の破れの色: $\lvert F_{\bar z}\rvert/(\lvert F_z\rvert+\lvert F_{\bar z}\rvert)$。0 が等角、½ が折り目（比 1）、1 が裏返しの等角（比 ∞ も色になる）
fn fill_bends(out: &mut Scene, c: &Checked) {
    let share: Vec<f32> = c
        .sheet
        .bend
        .iter()
        .map(|b| {
            let (z, bar) = wirtinger(b);
            let (z, bar) = (z[0].hypot(z[1]), bar[0].hypot(bar[1]));
            if z + bar > 0.0 { (bar / (z + bar)) as f32 } else { f32::NAN }
        })
        .collect();
    let (mut points, mut values) = (Vec::new(), Vec::new());
    for t in &c.sheet.cells {
        let to = t.map(|k| c.sheet.to[k as usize]);
        if to.iter().all(|p| p[0].is_finite() && p[1].is_finite()) && t.iter().all(|k| share[*k as usize].is_finite()) {
            points.extend(to.map(|p| [p[0], p[1], 0.0]));
            values.extend(t.map(|k| share[k as usize]));
        }
    }
    if !points.is_empty() {
        let mut layer = Layer::new(Role::Main, &points).colored(values, Palette::Value).named("等角の破れ（紫が 0、緑が 1、黄が ∞）");
        layer.range = Some((0.0, 1.0));
        out.fill(layer);
    }
}

/// 本体の絵: 折り目の線と、調べる点に戻る点
pub(super) fn origin(c: &Checked) -> Scene {
    let mut out = Scene::new("写像の検査");
    if !c.beyond.is_empty() {
        out.line(Layer::new(Role::Aux, &lift(&chain(c.beyond.iter()))).tone(FOLD_TONE).named("det DF = 0（領域の外も）"));
    }
    if !c.folds.is_empty() {
        out.line(Layer::new(Role::Main, &lift(&chain(c.folds.iter()))).tone(FOLD_TONE).named("det DF = 0"));
    }
    if !c.touches.is_empty() {
        out.point(Layer::new(Role::Aux, &lift(&c.touches.iter().map(|t| t.0).collect::<Vec<_>>())).tone(FOLD_TONE).named("det DF = 0（符号は変わらない）"));
    }
    if let Back::Points(list) = &c.back {
        for (role, critical, name) in [(Role::Result, false, "戻る点"), (Role::Warn, true, "戻る点（臨界点）")] {
            let own: Vec<&Root> = list.iter().filter(|r| r.critical == critical).collect();
            if !own.is_empty() {
                out.point(Layer::new(role, &lift(&own.iter().map(|r| r.at).collect::<Vec<_>>())).named(name));
            }
        }
    }
    out
}

/// 頼みに答える（[`super::image_pane::answer`] から）
pub(super) fn scene(row: &Row, map: &PlaneMap, area: &[f64; 4], about: P, rest: &str, from: bool, bent: bool) -> Result<Scene, String> {
    let (ranges, source) = rest.split_once('\n').unwrap_or(("", ""));
    let c = check(row, map, Asked { ranges, source: source.trim(), area, about, window: None })?;
    Ok(if from { origin(&c) } else { image(&c, bent) })
}
