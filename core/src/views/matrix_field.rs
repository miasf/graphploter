//! 対称行列の場 $S(x,y)=\begin{pmatrix}a&b\\b&c\end{pmatrix}$ の図: 点ごとの主軸の十字と、正定値の所の楕円。
//!
//! - 十字の 2 本は固有ベクトルの向き。長さは固有値の**大きさ**で、符号は色と線の種類で分ける（正は行の色の実線、負は注意の色の破線）。
//!   負の固有値を負の長さにしない
//! - 楕円は $\{Su\mid|u|=1\}$（半径が固有値）。正定値の所だけ
//! - 固有値の重なる点では、どの向きも固有ベクトルなので、主軸を描かない。$\left(\frac{a-c}2,b\right)$ が 0 になる点を、周りを一周したときの
//!   向きの回転（巻き数）で探し、一周で主軸が何回転するかを印で示す（巻き数 1 で半回転）
//! - 固有値は $\frac{a+c}2\pm\sqrt{\left(\frac{a-c}2\right)^2+b^2}$、主軸の角は $\frac12\operatorname{atan2}\left(b,\frac{a-c}2\right)$

use super::{Row, Shaped};
use crate::derivatives::show;
use crate::eval::Program;
use crate::exact::term::{sub, Term};
use crate::exact::vanish;
use crate::generic::Scan;
use crate::parser::{definition_head, Tok};
use crate::scene::{Label, Layer, Role, Scene};

type P = [f64; 2];

/// 十字の、マスに対する大きさ・破線の数
const FILL: f64 = 0.42;
const DASHES: usize = 5;
/// 重なる点を探す格子（1 辺）
const SEARCH: usize = 36;

/// 行 `S(x,y)=⟦a,b;b,c⟧`・`S=⟦…⟧`・`⟦…⟧` の、名前・横と縦の文字・成分の文
struct Field {
    name: Option<String>,
    letters: [String; 2],
    cells: [String; 4],
}

fn read(row: &Row) -> Option<Field> {
    let source = row.source;
    let at = source.find('⟦')?;
    let head = source[..at].trim();
    let body = source[at..].trim();
    let s = Scan::new(body)?;
    let last = s.len_tokens().checked_sub(1)?;
    (s.close(0) == Some(last)).then_some(())?;
    let mut cells = Vec::new();
    let (mut from, mut depth, mut semis) = (1, 0i32, Vec::new());
    for k in 1..=last {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => depth += 1,
            Some(Tok::RParen | Tok::RBracket) => depth -= 1,
            Some(Tok::RMat) if k < last => depth -= 1,
            _ => {}
        }
        if k == last || depth == 0 && matches!(s.tok(k), Some(Tok::Comma | Tok::Semi)) {
            (k > from).then_some(())?;
            cells.push(s.chars(s.start(from), s.end(k - 1)));
            if s.tok(k) == Some(&Tok::Semi) {
                semis.push(cells.len());
            }
            from = k + 1;
        }
    }
    let cells: [String; 4] = cells.try_into().ok().filter(|_| semis == [2])?;
    let (name, args) = if head.is_empty() {
        (None, Vec::new())
    } else {
        let head = head.strip_suffix('=')?.trim();
        match definition_head(&format!("{head}=0")) {
            Some((n, a)) => (Some(n), a.iter().map(|a| super::unwritten(a)).collect()),
            None => {
                let h = Scan::new(head)?;
                let Some(Tok::Var(v)) = h.tok(0).filter(|_| h.len_tokens() == 1) else { return None };
                (Some(v.clone()), Vec::new())
            }
        }
    };
    // g は計量の行
    if name.as_deref() == Some("g") {
        return None;
    }
    let mut used: Vec<String> = cells.iter().filter_map(|c| Scan::new(c)).flat_map(|s| s.names()).filter(|n| !row.params.contains_key(n)).collect();
    used.sort();
    used.dedup();
    let pair = |v: &[String]| <[String; 2]>::try_from(v.to_vec()).ok();
    let letters = if args.is_empty() { ["x".to_string(), "y".to_string()] } else { pair(&args)? };
    // 動く文字のある行だけ（数だけの行列は、今までの行）
    (used.iter().any(|v| letters.contains(v)) && used.iter().all(|v| letters.contains(v) || !["z", "t", "u", "v", "r", "theta", "phi"].contains(&v.as_str()))).then_some(())?;
    Some(Field { name, letters, cells })
}

/// 計算した場
struct Drawn {
    a: Program,
    b: Program,
    c: Program,
}

fn batch(p: &Program, at: &[P]) -> Vec<f64> {
    let (x, y): (Vec<f64>, Vec<f64>) = at.iter().map(|p| (p[0], p[1])).unzip();
    let mut out = vec![0.0; at.len()];
    p.eval_batch_real(&[&x, &y], &mut out);
    out
}

impl Drawn {
    /// $(\frac{a+c}2,\frac{a-c}2,b)$
    fn parts(&self, at: &[P]) -> Vec<[f64; 3]> {
        let (a, b, c) = (batch(&self.a, at), batch(&self.b, at), batch(&self.c, at));
        (0..at.len()).map(|k| [(a[k] + c[k]) / 2.0, (a[k] - c[k]) / 2.0, b[k]]).collect()
    }

    /// 四角 [x0, x1] × [y0, y1] の縁を左回りに一周したときの、$(\frac{a-c}2,b)$ の巻き数
    fn winding(&self, r: [f64; 4]) -> Option<i64> {
        const N: usize = 16;
        let path: Vec<P> = (0..=4 * N).map(|k| {
            let (side, t) = ((k / N) % 4, (k % N) as f64 / N as f64);
            let (w, h) = (r[1] - r[0], r[3] - r[2]);
            match side {
                0 => [r[0] + t * w, r[2]],
                1 => [r[1], r[2] + t * h],
                2 => [r[1] - t * w, r[3]],
                _ => [r[0], r[3] - t * h],
            }
        }).collect();
        turns(&self.parts(&path))
    }
}

/// 道に沿った $(p,q)$ の回転の数。0 か決まらない所を通れば None
fn turns(v: &[[f64; 3]]) -> Option<i64> {
    let mut sum = 0.0;
    for w in v.windows(2) {
        let ([_, p, q], [_, r, s]) = (w[0], w[1]);
        let (cross, dot) = (p * s - q * r, p * r + q * s);
        let step = cross.atan2(dot);
        // 半周近く飛ぶ所は、間の動きが分からない
        if !step.is_finite() || p.hypot(q) == 0.0 || r.hypot(s) == 0.0 || step.abs() > 2.8 {
            return None;
        }
        sum += step;
    }
    Some((sum / std::f64::consts::TAU).round() as i64)
}

/// 固有値の重なる孤立した点と、その巻き数
fn meeting(d: &Drawn, view: [f64; 4]) -> Vec<(P, i64)> {
    let (w, h) = ((view[1] - view[0]) / SEARCH as f64, (view[3] - view[2]) / SEARCH as f64);
    let mut out: Vec<(P, i64)> = Vec::new();
    // きりのよい点が格子の線に乗らないように、少しずらす
    for j in 0..=SEARCH {
        for i in 0..=SEARCH {
            let (x, y) = (view[0] + (i as f64 - 0.3719) * w, view[2] + (j as f64 - 0.4271) * h);
            let mut r = [x, x + w, y, y + h];
            let Some(n) = d.winding(r).filter(|n| *n != 0) else { continue };
            // 巻き数の残る 4 分の 1 をたどる
            let mut ok = true;
            for _ in 0..40 {
                let (mx, my) = (r[0] + 0.4871 * (r[1] - r[0]), r[2] + 0.5113 * (r[3] - r[2]));
                let quarters = [[r[0], mx, r[2], my], [mx, r[1], r[2], my], [r[0], mx, my, r[3]], [mx, r[1], my, r[3]]];
                match quarters.into_iter().find(|q| d.winding(*q) == Some(n)) {
                    Some(q) => r = q,
                    None => {
                        ok = r[1] - r[0] < 1e-3 * w;
                        break;
                    }
                }
            }
            let p = [(r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0];
            // 値の飛び（連続でない所）は、重なる点でない
            let near = d.parts(&[p])[0];
            let edge = d.parts(&[[x, y]])[0];
            if ok && near[1].hypot(near[2]) <= 1e-2 * edge[1].hypot(edge[2]).max(1e-300) && p[0] >= view[0] && p[0] <= view[1] && p[1] >= view[2] && p[1] <= view[3] {
                out.push((p, n));
            }
        }
    }
    out
}

/// 近いきりのよい数。式の値がちょうど 0 なら、それを使う
fn settled(d: &Drawn, p: P) -> (P, bool) {
    for k in 0..=4 {
        let ten = 10f64.powi(k);
        let q = p.map(|v| (v * ten).round() / ten + 0.0);
        if (q[0] - p[0]).abs().max((q[1] - p[1]).abs()) < 1e-6 {
            let v = d.parts(&[q])[0];
            if v[1] == 0.0 && v[2] == 0.0 {
                return (q, true);
            }
        }
    }
    (p, false)
}

fn line(row: &Row, role: Role, runs: &[Vec<P>]) -> Layer {
    let mut points = Vec::new();
    for r in runs {
        points.extend(r.iter().flat_map(|p| row.place(p)));
        points.extend([f64::NAN; 3]);
    }
    Layer { role, points, ..Default::default() }
}

/// 真ん中 `at`・向き `u`・半分の長さ `r` の線（`dashed` なら破線）
fn bar(at: P, u: P, r: f64, dashed: bool) -> Vec<Vec<P>> {
    let on = |t: f64| [at[0] + t * r * u[0], at[1] + t * r * u[1]];
    if !dashed {
        return vec![vec![on(-1.0), on(1.0)]];
    }
    let n = (2 * DASHES - 1) as f64;
    (0..DASHES).map(|k| vec![on(-1.0 + 4.0 * k as f64 / n), on(-1.0 + (4.0 * k as f64 + 2.0) / n)]).collect()
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains('⟦') {
        return Ok(Shaped::No);
    }
    let Some(f) = read(row) else { return Ok(Shaped::No) };
    // 対称か、式のまま確かめる
    let term = |t: &str| vanish::term(t, row.params).ok().map(|t| t.0);
    let (Some(b), Some(b2)) = (term(&f.cells[1]), term(&f.cells[2])) else { return Ok(Shaped::No) };
    if !vanish::simple(&sub(b, b2), &Default::default()).is_zero() {
        return Ok(Shaped::No);
    }
    let vars: Vec<&str> = f.letters.iter().map(String::as_str).collect();
    let one = |t: &str| row.program(t, &vars).ok().filter(|p| p.len() == 1).map(|mut p| p.remove(0));
    let (Some(a), Some(b), Some(c)) = (one(&f.cells[0]), one(&f.cells[1]), one(&f.cells[3])) else { return Ok(Shaped::No) };
    let field = Drawn { a, b, c };
    let name = f.name.as_deref().map(crate::expand::screen_name).unwrap_or_else(|| "S".into());
    let letters: Vec<String> = f.letters.iter().map(|l| crate::expand::screen_name(l)).collect();
    let kind = format!("対称行列の場 {name}({}): 点ごとの固有ベクトルの向き（主軸）と固有値", letters.join(", "));
    if let Some(n) = &f.name {
        crate::expand::mark_def_line(n, Some(kind.clone()));
    }
    let mut out = Scene::new(kind);
    // 固有値の式
    let half = |sign: &str| format!("(({0})+({2}))/2{sign}sqrt((({0})-({2}))^(2)/4+({1})^(2))", f.cells[0], f.cells[1], f.cells[3]);
    let shown = |t: Option<Term>| t.and_then(|t| show::term_text(&vanish::simple(&t, &Default::default())));
    if let (Some(p), Some(m)) = (shown(term(&half("+"))), shown(term(&half("-")))) {
        if p.chars().count() + m.chars().count() <= 90 {
            out.note(format!("固有値は {p} と {m}"));
        }
    }
    super::form_pictures::offer(&mut out, &["axes", super::form_pictures::NONE]);
    if !super::form_pictures::on(row) {
        return Ok(Shaped::Scene(out));
    }
    picture(row, &field, &letters, &mut out);
    Ok(Shaped::Scene(out))
}

fn picture(row: &Row, d: &Drawn, letters: &[String], out: &mut Scene) {
    let v = [row.view[0], row.view[1], row.view[2], row.view[3]];
    let n = row.settings.number("fpn", 13.0).round().clamp(1.0, 200.0);
    let cell = ((v[1] - v[0]) / n).min(v[3] - v[2]);
    let (across, up) = (((v[1] - v[0]) / cell).round().max(1.0) as usize, ((v[3] - v[2]) / cell).round().max(1.0) as usize);
    let at: Vec<P> = (0..up).flat_map(|j| (0..across).map(move |i| (i, j))).map(|(i, j)| [v[0] + (i as f64 + 0.5) * (v[1] - v[0]) / across as f64, v[2] + (j as f64 + 0.5) * (v[3] - v[2]) / up as f64]).collect();
    let parts = d.parts(&at);
    // 大きさ: 大きいほうの固有値の、小さい順の 8 割の所がマスに収まる倍率
    let mut sizes: Vec<f64> = parts.iter().map(|[m, p, q]| m.abs() + p.hypot(*q)).filter(|x| x.is_finite() && *x > 0.0).collect();
    sizes.sort_by(f64::total_cmp);
    let usual = sizes.get(sizes.len() * 8 / 10).copied().unwrap_or(1.0);
    let scale = FILL * cell / usual;
    let far = 0.48 * cell;
    let (mut plus, mut minus, mut rings, mut same, mut cut) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), false);
    for (p, [m, h, q]) in at.iter().zip(&parts) {
        let r = h.hypot(*q);
        if !(m.is_finite() && r.is_finite()) {
            continue;
        }
        let (big, small) = (m + r, m - r);
        if big > 0.0 && small > 0.0 {
            let (s, c) = (q.atan2(*h) / 2.0).sin_cos();
            let (a, b) = (big * scale, small * scale);
            if a <= far {
                rings.push((0..=48).map(|k| {
                    let (y, x) = (std::f64::consts::TAU * k as f64 / 48.0).sin_cos();
                    [p[0] + a * x * c - b * y * s, p[1] + a * x * s + b * y * c]
                }).collect::<Vec<P>>());
            }
        }
        // 固有値が重なる所では、主軸は決まらない
        if r <= 1e-12 * (m.abs() + r) || r == 0.0 {
            same.push(*p);
            continue;
        }
        let (s, c) = (q.atan2(*h) / 2.0).sin_cos();
        for (value, u) in [(big, [c, s]), (small, [-s, c])] {
            let long = value.abs() * scale;
            cut |= long > far;
            if value > 0.0 {
                plus.extend(bar(*p, u, long.min(far), false));
            } else if value < 0.0 {
                minus.extend(bar(*p, u, long.min(far), true));
            }
        }
    }
    if !rings.is_empty() {
        out.line(line(row, Role::Aux, &rings).named("長さ 1 のベクトル u を写した S u の楕円（正定値の所）"));
    }
    if !plus.is_empty() {
        out.line(line(row, Role::Main, &plus).named("正の固有値の主軸（実線。長さは固有値）"));
    }
    if !minus.is_empty() {
        out.line(line(row, Role::Warn, &minus).named("負の固有値の主軸（破線。長さは固有値の絶対値）"));
    }
    if !same.is_empty() {
        let points: Vec<[f64; 3]> = same.iter().map(|p| row.place(p)).collect();
        out.point(Layer::new(Role::Open, &points).named("固有値が重なる点（主軸は決まらない）"));
    }
    if scale > 0.0 && scale.is_finite() {
        out.note(format!("主軸の長さは、固有値の大きさの {} 倍で描いています{}", crate::limit::number_text((scale * 1e3).round() / 1e3), if cut { "（マスに収まらない長いものは、マスの大きさで切りました）" } else { "" }));
    }
    if letters != ["x", "y"] {
        out.note(format!("図は、横が {}、縦が {}", letters[0], letters[1]));
    }
    let found = meeting(d, v);
    // 点の数はスライダーで変わるので、注はいつも 1 つにまとめる（下の行の位置を揺らさない）
    let mut told: Vec<String> = Vec::new();
    for (k, (p, turn)) in found.iter().enumerate() {
        let (p, exact) = settled(d, *p);
        // ほかの点を囲まない半径の輪
        let gap = found.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (q, _))| (q[0] - p[0]).hypot(q[1] - p[1])).fold(f64::INFINITY, f64::min);
        let r = (1.3 * cell).min(0.4 * gap);
        let on = |t: f64| [p[0] + r * t.cos(), p[1] + r * t.sin()];
        let ring: Vec<P> = (0..=96).map(|k| on(std::f64::consts::TAU * k as f64 / 96.0)).collect();
        // 輪の上で、大きいほうの固有値の主軸
        let steps: Vec<P> = (0..12).map(|k| on(std::f64::consts::TAU * k as f64 / 12.0)).collect();
        let bars: Vec<Vec<P>> = steps.iter().zip(d.parts(&steps)).filter(|(_, x)| x[1].hypot(x[2]) > 0.0).flat_map(|(q, x)| {
            let (s, c) = (x[2].atan2(x[1]) / 2.0).sin_cos();
            bar(*q, [c, s], 0.22 * r, false)
        }).collect();
        out.line(line(row, Role::Faint, &[ring]).named("固有値の重なる点を回る道"));
        out.line(line(row, Role::Result, &bars).named("道の上の、大きいほうの固有値の主軸"));
        out.point(Layer::new(Role::Open, &[row.place(&p)]).named("固有値が重なる点（主軸は決まらない）"));
        let half = match turn {
            1 => "主軸が半回転".to_string(),
            -1 => "主軸が逆向きに半回転".to_string(),
            t if t % 2 == 0 => format!("主軸が{} {} 回転", if *t < 0 { "逆向きに" } else { "" }, t.abs() / 2),
            t => format!("主軸が{} {}/2 回転", if *t < 0 { "逆向きに" } else { "" }, t.abs()),
        };
        out.labels.push(Label { at: row.place(&[p[0], p[1] + 1.25 * r]), text: format!("1 周で{half}"), role: Role::Result });
        let number = |x: f64| if exact { crate::limit::number_text(x) } else { crate::limit::number_text((x * 1e4).round() / 1e4) };
        told.push(format!("{}({}, {})（1 周で{half}）", if exact { "" } else { "約 " }, number(p[0]), number(p[1])));
    }
    out.note(if told.is_empty() { "周りを 1 周すると主軸が回るような、固有値の重なる点は、表示範囲には見つかりません".to_string() } else { format!("固有値が重なり、主軸が決まらない点: {}。向きは、左回りに 1 周したとき", told.join("、")) });
}
