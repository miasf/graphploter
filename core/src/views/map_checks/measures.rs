//! 式の行（$\operatorname{Area}(F(D))$・$\iint_{F(D)}g\,dA$・$\partial F(D)=F(\partial D)$）のための、像の数値。
//!
//! 領域 D は、行の図と同じ道で三角形にする。表示範囲は D の大きさに合わせて自分で決める（画面の範囲では答えが変わらない）。

use super::cover::Cover;
use super::sheet::Sheet;
use super::{distance, fine, split, Path, P};
use crate::equation::Space;
use crate::eval::Params;
use crate::views::image_pane::{curve, outline_of, PlaneMap, Shape, Window};
use crate::views::{Row, Settings};

/// $\iint_{F(D)}g\,dA$ の近似
#[derive(Debug, Clone, Copy)]
pub(crate) struct Image {
    pub value: f64,
    /// 細かさを変えて計算し直した差からの、誤差の見積もり
    pub error: f64,
    /// 重なりも、裏返る所も無い
    pub simple: bool,
    /// 1 次の写像（$DF$ がどこでも同じ）
    pub affine: bool,
}

fn with_row<T>(source: &str, params: &Params, f: impl FnOnce(&Row, &PlaneMap) -> Result<T, String>) -> Result<T, String> {
    let (space, settings) = (Space::standard(), Settings::default());
    let row = Row { source, params, space: &space, view: [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], flat: true, coarse: false, draw: true, settings: &settings };
    let map = PlaneMap::read(&row)?;
    f(&row, &map)
}

/// 領域の文（名前か、集合の書き方）
pub(in crate::views) fn set_text(set: &str) -> String {
    let t = set.trim();
    if t.contains('⦃') || crate::views::set_of_sets::name_of(t).is_some() { t.into() } else { format!("⦃(x,y)∣(x,y)∈{t}⦄") }
}

/// 領域を囲む長方形
pub(in crate::views) fn bounds(row: &Row, set: &str) -> Result<[f64; 4], String> {
    let look = |r: f64| -> Result<Option<[f64; 4]>, String> {
        let s = Shape::read(row, set, "", &[-r, r, -r, r])?;
        let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for p in s.fills.iter().flatten() {
            b = [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])];
        }
        Ok((b[0] < b[1] && b[2] < b[3]).then_some(b))
    };
    let mut best: Option<[f64; 4]> = None;
    let mut missed = None;
    // 大きい範囲では小さい領域を見落とすので、いろいろな大きさで見て、全部を合わせる
    for r in [0.1, 1.07, 10.3, 101.0, 1003.0] {
        // 小さい範囲では、領域がまだ見えない
        let b = match look(r) {
            Ok(Some(b)) => b,
            Ok(None) => continue,
            Err(e) => {
                missed = Some(e);
                continue;
            }
        };
        let near = 1e-9 * r;
        let cut = [b[0] + r, r - b[1], b[2] + r, r - b[3]].iter().any(|v| *v <= near);
        if cut && r > 1e3 {
            return Err("領域 D が、有界と分かりません（とても遠くまで続きます）".into());
        }
        best = Some(best.map_or(b, |a| [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])]));
    }
    best.ok_or_else(|| missed.unwrap_or_else(|| "領域 D に、面積がありません（見つかりません）".into()))
}

/// 余白 `margin` を付けた範囲で読んだ領域
fn shape(row: &Row, set: &str, b: &[f64; 4], margin: f64) -> Result<Shape, String> {
    let m = margin * (b[1] - b[0]).max(b[3] - b[2]);
    Shape::read(row, set, "", &[b[0] - m, b[1] + m, b[2] - m, b[3] + m])
}

const POLE: &str = "写像に、領域の中で値の無い所か、限りなく大きくなる所（極）があるので、像の面積を計算できません";

pub(crate) fn image(source: &str, set: &str, g: &str, params: &Params) -> Result<Image, String> {
    with_row(source, params, |row, map| {
        let set = set_text(set);
        let b = bounds(row, &set)?;
        let one = g.trim_matches(|c| matches!(c, '(' | ')' | ' ')) == "1";
        let weight = if one {
            None
        } else {
            let e = crate::parser::parse_with(g, &crate::expand::names()).map_err(|e| e.to_string())?;
            let [e] = <[_; 1]>::try_from(row.expanded(&e)?).map_err(|_| "被積分関数は、数の式で書いてください".to_string())?;
            Some(row.compile(&e, &["x", "y"])?)
        };
        let affine = std::cell::Cell::new(false);
        let go = |margin: f64, lines: usize| -> Result<(f64, bool), String> {
            let s = shape(row, &set, &b, margin)?;
            let sheet = Sheet::new(map, &s.fills).ok_or("領域 D に面積がありません")?;
            if sheet.broken {
                return Err(POLE.into());
            }
            let first = sheet.bend[0].0;
            let top = first.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
            affine.set(sheet.bend.iter().all(|b| (0..4).all(|k| (b.0[k / 2][k % 2] - first[k / 2][k % 2]).abs() <= 1e-12 * top)));
            let pairs = sheet.pairs();
            let Some(cover) = Cover::new(pairs.iter().map(|c| (&c.0, &c.1)), lines) else { return Ok((0.0, false)) };
            let whole = cover.area();
            let simple = cover.sum(|r| if r.count == 1 && r.degree == 1 { 1.0 } else { 0.0 }) >= (1.0 - 1e-4) * whole;
            let Some(p) = &weight else { return Ok((whole, simple)) };
            // 走査線の区間ごとに、3 点の公式を 8 つ
            let (mut xs, mut ys, mut ws) = (Vec::new(), Vec::new(), Vec::new());
            for (j, runs) in cover.lines.iter().enumerate() {
                let y = cover.height(j);
                for r in runs {
                    let h = (r.to - r.from) / 8.0;
                    for k in 0..8 {
                        let mid = r.from + (k as f64 + 0.5) * h;
                        for (d, w) in [(-0.6f64.sqrt(), 5.0 / 18.0), (0.0, 8.0 / 18.0), (0.6f64.sqrt(), 5.0 / 18.0)] {
                            xs.push(mid + 0.5 * h * d);
                            ys.push(y);
                            ws.push(w * h * cover.step());
                        }
                    }
                }
            }
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
            p.eval_batch(&[&xs, &ys], &mut out);
            let sum: f64 = out.iter().zip(&ws).map(|(v, w)| crate::eval::as_real(*v) * w).sum();
            if sum.is_finite() { Ok((sum, simple)) } else { Err("像の上に、被積分関数の値の無い所があります".into()) }
        };
        let (value, simple) = go(0.031, 1601)?;
        let (other, _) = go(0.137, 1117)?;
        Ok(Image { value, error: 3.0 * (value - other).abs() + 2e-5 * value.abs(), simple, affine: affine.get() })
    })
}

/// 領域 `set` の中の、写像 `source` が 0 になる点（異なる点。数値で探した）の数。縁の上にあれば、数を言わない
pub(crate) fn zeros(source: &str, set: &str, params: &Params) -> Result<usize, String> {
    with_row(source, params, |row, map| {
        let set = set_text(set);
        let b = bounds(row, &set)?;
        let s = shape(row, &set, &b, 0.031)?;
        let sheet = Sheet::new(map, &s.fills).ok_or("領域に面積がありません")?;
        let lines: Vec<Vec<P>> = outline_of(s).iter().map(|r| r.at(&fine(r))).collect();
        match super::roots::back(map, &sheet, &lines, [0.0; 2]) {
            super::Back::Points(list) if list.iter().all(|r| !r.edge) => Ok(list.len()),
            super::Back::Points(_) => Err("解が領域の縁の上にあるので、数値では個数を決められません".into()),
            super::Back::Many => Err("解が線か面になって並ぶので、数えられません".into()),
            super::Back::Unknown => Err("数値では個数を決められません".into()),
        }
    })
}

/// $\partial F(D)=F(\partial D)$ の判定の文
pub(crate) fn rims(source: &str, set: &str, params: &Params) -> Result<String, String> {
    with_row(source, params, |row, map| {
        let set = set_text(set);
        let b = bounds(row, &set)?;
        let s = shape(row, &set, &b, 0.031)?;
        let sheet = Sheet::new(map, &s.fills).ok_or("領域 D に面積がありません")?;
        if sheet.broken {
            return Err("写像に、領域の中で値の無い所か、限りなく大きくなる所（極）があるので、像の縁を調べられません".into());
        }
        let pairs = sheet.pairs();
        let Some(cover) = Cover::new(pairs.iter().map(|c| (&c.0, &c.1)), super::LINES) else {
            return Ok("数値では決められません（像に面積がありません）".into());
        };
        let pane = Window::new(cover.rect);
        let trace = |path: &Path| split(&curve(map, &|s| path.at(s), fine(path), &pane), &cover);
        // 相手の線・縁から、像の大きさの 1% より離れた点だけを、反例にする
        let far = 0.01 * sheet.reach;
        let rim: Vec<P> = outline_of(s).iter().map(trace).flat_map(|s| s.edge.into_iter().chain(s.inner)).filter(|p| p[0].is_finite()).collect();
        // 1: 折り目の像が縁になっている所で、縁の像から離れた点
        let folds: Vec<P> = sheet.folds(map).into_iter().map(Path::Line).map(|l| trace(&l)).flat_map(|s| s.edge).filter(|p| p[0].is_finite()).collect();
        let apart = |p: &P| rim.iter().map(|q| distance(*p, *q)).fold(f64::INFINITY, f64::min);
        let show = |p: &P| format!("({}, {})", super::figure(p[0], 1e-9 * sheet.reach), super::figure(p[1], 1e-9 * sheet.reach));
        let pick = |list: &[P], of: &dyn Fn(&P) -> f64| list.iter().step_by((list.len() / 400).max(1)).map(|p| (of(p), *p)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|m| m.0 > far).map(|m| m.1);
        if let Some(p) = pick(&folds, &apart) {
            return Ok(format!("成り立たない（偽）。およそ {} は像の縁の点ですが、D の縁の像ではなく、折り目（det DF = 0）の像です（数値で探した）", show(&p)));
        }
        // 2: 縁の像が、像の中を通る所。まわりの円が全部、像の中
        let deep = |p: &P| -> f64 {
            let around = |r: f64| (0..32).map(|k| (std::f64::consts::TAU * k as f64 / 32.0).sin_cos()).all(|(s, c)| cover.at([p[0] + r * c, p[1] + r * s]) > 0);
            [0.08, 0.04, 0.02, 0.011].into_iter().map(|r| r * sheet.reach).find(|r| around(*r)).unwrap_or(0.0)
        };
        if let Some(p) = pick(&rim, &deep) {
            return Ok(format!("成り立たない（偽）。およそ {} は D の縁の像ですが、像の中の点で、像の縁ではありません（数値で探した）", show(&p)));
        }
        Ok("近似では一致します。数値で見た所では、像の縁は D の縁の像と同じです（証明ではありません）".into())
    })
}
