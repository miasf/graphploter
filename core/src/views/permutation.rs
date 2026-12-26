//! 置換と、行列式の項の図（文書 35 の DT1）。
//!
//! - 置換 1 つの行（`sigma=⟦1,2,3;2,1,3⟧`・$\sigma\circ\tau$）: 上の番号 k から下の番号 σ(k) への矢印の図。矢印の交わりが転倒（交わりの数の偶奇が符号）
//! - 置換の集合の行（$S_3$・$\{\sigma\in S_4\mid\dots\}$）: 1 つずつの小さな図の並び。偶置換と奇置換で色を分ける
//! - $\sum_{\sigma\in S_n}\dots\prod_iA_{i,\sigma(i)}$ の行: マス目に、どの行・列にも 1 つずつ置いた駒。▶ で項が 1 つずつ進み、足した途中の値を小さなグラフに描く。
//!   ⚙「サラスの線」（3 次だけ）は、右に 2 列を書き足して、駒を斜めの線で結ぶ
//!
//! 書き方の読みは `textbook/permutations.rs`、計算は [`crate::permutation`]

use super::{Claim, Known, Row, Shaped};
use crate::diff::{add, mul};
use crate::equation::format_number;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::permutation::{self as group, What};
use crate::scene::{Arrow, Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};

const LABEL: &str = "置換";

/// 集合の行で、小さな図を並べる数の上限（個数は、いつも全部を数える）
const SHOWN: usize = 120;

/// 置換を決めた行（`sigma=⟦1,2,3;2,1,3⟧`・`rho=sigma∘tau`）
pub fn claim(line: &str, _: &Known) -> Option<Claim> {
    if let Some(name) = crate::textbook::entries::list_of(line) {
        return Some(Claim::new("番号の式", line, &[&name]));
    }
    let (name, _) = crate::textbook::permutations::constant_of(line)?;
    Some(Claim::new(LABEL, line, &[&name]))
}

/// 置換だけの行 `{permutation}(n, 番号)`（[`crate::textbook`] が作る）
pub fn single(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let numbers: Vec<f64> = args.iter().filter_map(|a| a.text.parse().ok()).collect();
    // 等しいかを聞く行 σ∘τ = τ∘σ: 番号でなく、置換で答える
    if let [n, a, b, same] = numbers.as_slice() {
        let shown = |r: f64| group::unrank(*n as usize, r as u64).map(|p| group::cycles(&p)).unwrap_or_default();
        let holds = (a == b) == (*same == 1.0);
        let mut s = Scene::new(if holds { "成り立つ（真）" } else { "成り立たない（偽）" });
        s.kind += &format!("（左 {}、右 {}）", shown(*a), shown(*b));
        return Ok(Shaped::Scene(s));
    }
    let [n, rank] = numbers.as_slice() else { return Ok(Shaped::No) };
    let Some(p) = group::unrank(*n as usize, *rank as u64) else { return Ok(Shaped::No) };
    Ok(Shaped::Scene(arrows(row, &p)))
}

pub fn shape(row: &Row) -> Result<Shaped, String> {
    if let Some((_, p)) = crate::textbook::permutations::constant_of(row.source) {
        return Ok(Shaped::Scene(arrows(row, &p)));
    }
    if let Some(n) = crate::textbook::permutations::set_of(row.source) {
        return listing(row, n);
    }
    if let Some(name) = crate::textbook::entries::list_of(row.source) {
        let mut s = Scene::new("番号の式");
        s.note(format!("{} に番号を入れた値を、行列の成分に使います", crate::expand::pretty_name(&name)));
        return Ok(Shaped::Scene(s));
    }
    Ok(match terms(row)? {
        Some(scene) => Shaped::Over(scene),
        None => Shaped::No,
    })
}

/// 元に戻るまでの回数
fn order(p: &[usize]) -> usize {
    (1..).find(|k| group::power(p, *k).iter().enumerate().all(|(i, v)| *v == i + 1)).unwrap_or(1) as usize
}

// 図はどれも第 1 象限の 0〜10 に置く（座標軸の線と目盛りの数が、行列の数・矢印に重ならないように）

/// 番号 k（1 から n）の横の位置（間隔 `step`）
fn column(k: usize, step: f64) -> f64 {
    (k as f64 - 0.5) * step
}

/// 置換 1 つの、矢印の図
fn arrows(row: &Row, p: &[usize]) -> Scene {
    let n = p.len();
    let count = group::inversions(p);
    let sign = if count % 2 == 0 { "1（偶置換）" } else { "−1（奇置換）" };
    let mut s = Scene::new(format!("置換 {}。符号 {sign}、転倒 {count} 個", group::shown(p)));
    let back = order(p);
    s.note(if back == 1 { "恒等置換（どの番号も動かさない）".to_string() } else { format!("{back} 回くり返すと、元の並びに戻ります") });
    s.note("上の k から下の σ(k) へ矢印を引いた図。矢印の交わりの 1 つ 1 つが転倒（i < j なのに σ(i) > σ(j) の組）です");
    if !row.draw {
        return s;
    }
    let step = (10.0 / n as f64).min(2.0);
    const LOW: f64 = 1.0;
    const HIGH: f64 = 5.0;
    let at = |k: usize, y: f64| row.place(&[column(k, step), y]);
    for (k, v) in p.iter().enumerate() {
        s.arrows.push(Arrow { role: Role::Main, tone: if *v == k + 1 { 0 } else { 1 + (k % 6) as u8 }, from: at(k + 1, HIGH), to: at(*v, LOW), tag: String::new() });
        s.labels.push(Label { at: at(k + 1, HIGH + 0.4), text: (k + 1).to_string(), role: Role::Main });
        s.labels.push(Label { at: at(k + 1, LOW - 0.4), text: (k + 1).to_string(), role: Role::Main });
    }
    let mut cross: Vec<P3> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            if p[i] > p[j] {
                // 上の幅 j − i と、下の幅 p_i − p_j の比で分ける所
                let (a, b) = ((j - i) as f64, (p[i] - p[j]) as f64);
                let t = a / (a + b);
                let x = column(i + 1, step) * (1.0 - t) + column(p[i], step) * t;
                cross.push(row.place(&[x, HIGH + (LOW - HIGH) * t]));
            }
        }
    }
    if !cross.is_empty() {
        s.point(Layer::new(Role::Result, &cross).named("転倒"));
    }
    s
}

/// 番号の集合 `ℤ∩[1,n!]` か（$S_n$ の全部）
pub(super) fn whole(set: &crate::parser::SetE, n: usize) -> bool {
    use crate::parser::{Expr, Formula, SetE};
    // {σ ∣ σ ∈ S_n} は、S_n そのもの
    if let SetE::Builder { point, cond } = set {
        return matches!((&**cond, point), (Formula::In(e, s), Expr::Var(_)) if e == point && whole(s, n));
    }
    let is = |e: &Expr, v: u64| matches!(e, Expr::Num(x) if *x == v as f64);
    let run = |r: &SetE| matches!(r, SetE::Interval { lo, hi, lo_open: false, hi_open: false } if is(lo, 1) && is(hi, group::factorial(n)));
    matches!(set, SetE::Inter(a, b) if matches!((&**a, &**b), (SetE::Numbers('ℤ'), r) | (r, SetE::Numbers('ℤ')) if run(r)))
}

/// 置換の集合の行
fn listing(row: &Row, n: usize) -> Result<Shaped, String> {
    let (left, body) = match row.source.split_once('=') {
        Some((l, b)) if b.trim_start().starts_with('⦃') && !l.contains(['⦃', '(']) => (Some(l.trim()), b.trim()),
        _ => (None, row.source),
    };
    let Ok(formula) = crate::parser::parse_formula(body, &crate::expand::names()) else { return Ok(Shaped::No) };
    let crate::parser::Formula::Set(set) = formula else { return Ok(Shaped::No) };
    // S_n の全部なら、並べなくても数が分かる（10! = 3,628,800 個）。図に使う始めの分だけ作る
    let (all, count, even): (Vec<Vec<usize>>, u64, u64) = if n > 7 && whole(&set, n) {
        let total = group::factorial(n);
        ((1..=SHOWN as u64 + 1).filter_map(|r| group::unrank(n, r)).collect(), total, total / 2)
    } else {
        let Some(ranks) = crate::value_logic::finite::whole_numbers(&set, row.params) else { return Ok(Shaped::No) };
        let all: Vec<Vec<usize>> = ranks.iter().filter_map(|r| group::unrank(n, u64::try_from(*r).ok()?)).collect();
        let even = all.iter().filter(|p| group::inversions(p) % 2 == 0).count() as u64;
        let count = all.len() as u64;
        (all, count, even)
    };
    let mut s = Scene::new(format!("S_{n} の置換 {count} 個（偶置換 {even} 個・奇置換 {} 個）", count - even));
    if let Some(name) = left {
        crate::expand::mark_def_line(&super::unwritten(name), Some(s.kind.clone()));
    }
    let list: Vec<String> = all.iter().take(24).map(|p| group::cycles(p)).collect();
    if !list.is_empty() {
        s.note(format!("{}{}", list.join("、"), if all.len() > 24 { "、…" } else { "" }));
    }
    if all.len() > SHOWN {
        s.note(format!("図は、はじめの {SHOWN} 個です"));
    }
    if !row.draw || all.is_empty() {
        return Ok(Shaped::Scene(s));
    }
    // 小さな図の並び: 横長の画面に収まる列の数
    let shown = &all[..all.len().min(SHOWN)];
    let per = [1, 1, 2, 3, 6, 12, 12][n.min(6)].min(shown.len());
    let rows = shown.len().div_ceil(per);
    let wide = (n as f64 - 1.0).max(1.0) + 1.4;
    let tall = 3.0;
    let scale = (10.0 / (per as f64 * wide)).min(10.0 / (rows as f64 * tall)).min(2.0);
    let mut layers = [Vec::new(), Vec::new()];
    let mut dots = [Vec::new(), Vec::new()];
    for (k, p) in shown.iter().enumerate() {
        let (c, r) = (k % per, k / per);
        let (left, middle) = (c as f64 * wide * scale, (rows as f64 - 0.5 - r as f64) * tall * scale);
        let odd = group::inversions(p) % 2;
        for (i, v) in p.iter().enumerate() {
            let at = |k: usize, y: f64| row.place(&[left + scale * (k as f64 - 0.3), middle + y * scale]);
            let (a, b) = (at(i + 1, 1.1), at(*v, -0.4));
            layers[odd].extend([a, b, BREAK]);
            dots[odd].extend([a, b]);
        }
        if shown.len() <= 24 {
            s.labels.push(Label { at: row.place(&[left + scale * (wide / 2.0 - 0.3), middle - 1.0 * scale]), text: group::cycles(p), role: Role::Aux });
        }
    }
    for (odd, name) in [(0, "偶置換"), (1, "奇置換")] {
        if !layers[odd].is_empty() {
            s.line(Layer::new(Role::Main, &layers[odd]).tone(1 + odd as u8).named(name));
            s.point(Layer::new(Role::Main, &dots[odd]).tone(1 + odd as u8));
        }
    }
    Ok(Shaped::Scene(s))
}

// ---------------------------------------------------------------------------
// 小行列・パーマネント
// ---------------------------------------------------------------------------

/// 正方行列でなくてもよい、行列の引数
fn matrix(x: &mut Expander, e: &Expr, what: &str) -> Result<Mat, String> {
    let v = x.scalar(e)?;
    Mat::of(&v).ok_or_else(|| format!("{what}には、行列を書いてください"))
}

/// i 行と j 列を除いた小行列 `@minor(A,i,j)`
pub(crate) fn minor(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a, i, j] = args else { return Err("小行列の引数は、行列と、除く行・列の番号です".into()) };
    let m = matrix(x, a, "小行列")?;
    let (i, j) = (x.integer(i, "除く行の番号")?, x.integer(j, "除く列の番号")?);
    let inside = |k: i64, n: usize| usize::try_from(k).ok().filter(|k| (1..=n).contains(k)).map(|k| k - 1);
    let (Some(i), Some(j)) = (inside(i, m.rows), inside(j, m.cols)) else { return Err(format!("{}なので、{i} 行と {j} 列は除けません", m.describe())) };
    if m.rows < 2 || m.cols < 2 {
        return Err("1 行か 1 列だけの行列からは、行と列を除けません".into());
    }
    let items = (0..m.rows).filter(|r| *r != i).flat_map(|r| (0..m.cols).filter(|c| *c != j).map(move |c| (r, c))).map(|(r, c)| m.at(r, c).clone()).collect();
    Ok(Val::S(Mat { rows: m.rows - 1, cols: m.cols - 1, items }.into_expr()))
}

/// 符号を付けない置換の和（パーマネント）`{perm}(A)`
pub(crate) fn permanent(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a] = args else { return Err("perm(A) の引数は、行列 1 つです".into()) };
    let m = matrix(x, a, "perm(A) ")?;
    if m.rows != m.cols {
        return Err(format!("パーマネントは正方行列で使えます（{}です）", m.describe()));
    }
    // 使った列の組ごとに、上から何行分かの値を覚える
    let n = m.rows;
    let mut now = vec![Expr::Num(0.0); 1 << n];
    now[0] = Expr::Num(1.0);
    for set in 1usize..1 << n {
        let row = set.count_ones() as usize - 1;
        now[set] = (0..n).filter(|c| set >> c & 1 == 1).fold(Expr::Num(0.0), |s, c| add(s, mul(m.at(row, c).clone(), now[set & !(1 << c)].clone())));
    }
    Ok(Val::S(now.pop().unwrap_or(Expr::Num(1.0))))
}

// ---------------------------------------------------------------------------
// 行列式の項
// ---------------------------------------------------------------------------

/// 和の行の読み
struct Sum {
    n: usize,
    /// 動く置換の字と、項の字句の範囲
    letter: String,
    body: (usize, usize),
    matrix: String,
    /// $A_{\sigma(i),i}$ の順か
    turned: bool,
}

fn same_letter(t: Option<&Tok>, v: &str) -> bool {
    matches!(t, Some(Tok::Var(n)) if n == v)
}

/// 行の中の `@sumset(sigma; 1<=sigma<=n!) … A_(i, @permute(0,n,sigma,i)) …`
fn sum(s: &Scan) -> Option<Sum> {
    let start = (0..s.len_tokens()).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "sumset"))?;
    if start > 0 && s.tok(start - 1) != Some(&Tok::Rel(Rel::Eq)) || !s.around(start).is_empty() {
        return None;
    }
    let Tok::Var(letter) = s.tok(start + 2)? else { return None };
    let open = s.close(start + 1)? + 1;
    let mut end = open;
    while end < s.len_tokens() && !matches!(s.tok(end), Some(Tok::Plus | Tok::Minus | Tok::Rel(_))) {
        end = if matches!(s.tok(end), Some(Tok::LParen | Tok::LMat | Tok::LBracket)) { s.close(end)? + 1 } else { end + 1 };
    }
    if !matches!(s.tok(end), None | Some(Tok::Rel(_))) {
        return None;
    }
    // 置換の値 @permute(0, n, σ, i) を引く成分
    let at = What::At as u8 as f64;
    let call = (open..end).find(|&k| {
        matches!(s.tok(k), Some(Tok::Op(o)) if o == group::NAME) && s.tok(k + 2) == Some(&Tok::Num(at)) && same_letter(s.tok(k + 6), letter)
    })?;
    let Some(Tok::Num(n)) = s.tok(call + 4) else { return None };
    let bracket = *s.around(call).first()?;
    let Some(Tok::Var(matrix)) = bracket.checked_sub(2).and_then(|k| s.tok(k)) else { return None };
    (s.tok(bracket - 1) == Some(&Tok::Sub)).then(|| Sum { n: *n as usize, letter: letter.clone(), body: (open, end), matrix: matrix.clone(), turned: call == bracket + 1 })
}

/// 動く置換を番号 `rank` にした項の文
fn term(s: &Scan, sum: &Sum, rank: u64) -> String {
    let mut out = String::from("(");
    let (mut from, end) = sum.body;
    let stop = |k: usize| if k < s.len_tokens() { s.start(k) } else { s.len() };
    for k in s.uses(&sum.letter).filter(|k| (from..end).contains(k)).collect::<Vec<_>>() {
        out += &s.chars(s.start(from), s.start(k));
        out += &format!("({rank})");
        from = k + 1;
    }
    out + &s.chars(stop(from), stop(end)) + ")"
}

/// 行列の駒の図（読めない行・成分が数でない行列は None）
fn terms(row: &Row) -> Result<Option<Scene>, String> {
    if !row.source.contains("@sumset") || !row.source.contains(group::NAME) {
        return Ok(None);
    }
    let Some(s) = Scan::new(row.source) else { return Ok(None) };
    let Some(sum) = sum(&s).filter(|x| (2..=crate::expand::linalg::MAX_SIZE).contains(&x.n)) else { return Ok(None) };
    let n = sum.n;
    let name = super::written(&sum.matrix);
    let read = |text: &str| crate::expand::isolated(|| row.number(text, "項")).ok();
    let mut entries = Vec::new();
    for i in 1..=n {
        for j in 1..=n {
            let Some(v) = read(&format!("{name}_({i},{j})")) else { return Ok(None) };
            entries.push(v);
        }
    }
    let mut out = Scene::new("");
    out.value_only = true;
    out.note(format!("▶ で、{n}! = {} 個の項が 1 つずつ進みます。駒は、どの行・どの列にも 1 つずつ（置換 σ）", group::factorial(n)));
    if !row.draw {
        return Ok(Some(out));
    }
    let all: Vec<Vec<usize>> = (1..=group::factorial(n)).filter_map(|r| group::unrank(n, r)).collect();
    let mut values = Vec::with_capacity(all.len());
    for r in 1..=all.len() as u64 {
        let Some(v) = read(&term(&s, &sum, r)) else { return Ok(None) };
        values.push(v);
    }
    let sarrus = n == 3 && row.settings.on("sarrus", false);
    board(row, &sum, &entries, &all, &values, sarrus, &mut out);
    Ok(Some(out))
}

/// 図の中の短い数
fn short(v: f64) -> String {
    let t = format_number(v);
    if t.chars().count() > 6 { format!("{v:.2}").replace('-', "−") } else { t }
}

/// 項を 1 つずつ足した途中の和と、項ごとの文。`turned` なら、k 番目の因子は行 σ(k)・列 k（外積の行の 3 次の図も使う。`views/unfold.rs`）
pub(super) fn progress(all: &[Vec<usize>], entries: &[f64], n: usize, turned: bool, values: &[f64]) -> (Vec<f64>, Vec<String>) {
    let mut partial = Vec::with_capacity(values.len());
    let mut texts = Vec::with_capacity(values.len());
    let mut total = 0.0;
    for (p, v) in all.iter().zip(values) {
        total += v;
        // 足し引きの丸めで 0 が 1e-17 に見えないように
        let shown = if total.abs() < 1e-12 { 0.0 } else { total };
        partial.push(shown);
        let factors: Vec<String> = p
            .iter()
            .enumerate()
            .map(|(i, v)| if turned { entries[(v - 1) * n + i] } else { entries[i * n + v - 1] })
            .map(|x| if x < 0.0 { format!("({})", short(x)) } else { short(x) })
            .collect();
        let sign = if group::inversions(p) % 2 == 0 { "+" } else { "−" };
        texts.push(format!("σ = ({})、符号 {sign}、積 {}。項 {}、ここまでの和 {}", p.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "), factors.join("·"), format_number(*v), format_number(shown)));
    }
    (partial, texts)
}

/// マス目・駒・▶・途中の和
fn board(row: &Row, sum: &Sum, entries: &[f64], all: &[Vec<usize>], values: &[f64], sarrus: bool, out: &mut Scene) {
    let n = sum.n;
    let side = (9.0 / n as f64).min(2.0);
    let whole = n as f64 * side;
    // 書き足した列も、同じ間隔で右へ（もとのマス目は動かさない）
    let corner = |i: usize, j: usize| [j as f64 * side, whole - i as f64 * side];
    let columns = if sarrus { 2 * n - 1 } else { n };
    let mut grid: Vec<P3> = Vec::new();
    for k in 0..=n {
        let [x, y] = corner(k, k);
        grid.extend([row.place(&[0.0, y]), row.place(&[whole, y]), BREAK, row.place(&[x, whole]), row.place(&[x, 0.0]), BREAK]);
    }
    for i in 0..n {
        for j in 0..columns {
            let [x, y] = corner(i, j);
            out.labels.push(Label { at: row.place(&[x + side / 2.0, y - side / 2.0]), text: short(entries[i * n + j % n]), role: if j < n { Role::Main } else { Role::Aux } });
        }
    }
    // 行 i の駒の列（書き足した列も使うなら、斜めに並ぶほう）
    let cells = |p: &[usize]| -> Vec<(usize, usize)> {
        let p = if sum.turned { group::inverse(p) } else { p.to_vec() };
        let cols: Vec<usize> = p.iter().map(|v| v - 1).collect();
        if !sarrus {
            return cols.into_iter().enumerate().collect();
        }
        if group::inversions(&p) % 2 == 0 {
            (0..n).map(|i| (i, cols[0] + i)).collect()
        } else {
            let first = if cols[0] >= n - 1 { cols[0] } else { cols[0] + n };
            (0..n).map(|i| (i, first - i)).collect()
        }
    };
    // 偶の項と奇の項で色を分ける。出ていないほうは、1 点につぶす
    let squares = |p: &[usize], odd: usize| -> Vec<P3> {
        let on = group::inversions(p) % 2 == odd;
        cells(p)
            .into_iter()
            .flat_map(|(i, j)| {
                let [x, y] = corner(i, j);
                let (m, w) = if on { (0.12, side - 0.24) } else { (side / 2.0, 0.0) };
                let at = |a: f64, b: f64| row.place(&[x + m + a * w, y - m - b * w]);
                [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)]
            })
            .collect()
    };
    // 斜めの線は、マスの真ん中の数字に重ならないように、マスとマスの間だけに引く
    let diagonal = |p: &[usize]| -> Vec<P3> {
        let middles: Vec<[f64; 2]> = cells(p).into_iter().map(|(i, j)| corner(i, j)).map(|[x, y]| [x + side / 2.0, y - side / 2.0]).collect();
        let between = |a: [f64; 2], b: [f64; 2], t: f64| row.place(&[a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        middles.windows(2).flat_map(|w| [between(w[0], w[1], 0.28), between(w[0], w[1], 0.72), BREAK]).collect()
    };
    let first = &all[0];
    let mut tracks = Vec::new();
    for (odd, name) in [(0, "符号 +"), (1, "符号 −")] {
        let k = out.fill(Layer::new(Role::Main, &squares(first, odd)).tone(1 + odd as u8).named(name));
        tracks.push(Track { target: Target::Fills(k), part: Part::All, data: all.iter().flat_map(|p| squares(p, odd)).flatten().collect() });
    }
    out.line(Layer::new(Role::Aux, &grid));
    if sarrus {
        let k = out.line(Layer::new(Role::Result, &diagonal(first)).named("サラスの線"));
        tracks.push(Track { target: Target::Lines(k), part: Part::All, data: all.iter().flat_map(|p| diagonal(p)).flatten().collect() });
    }
    let (partial, texts) = progress(all, entries, n, sum.turned, values);
    let steps: Vec<f64> = (1..=all.len()).map(|k| k as f64).collect();
    out.graphs.push(MiniSeries { title: "ここまでの和".into(), xs: steps.clone(), series: vec![Series { name: "和".into(), ys: partial }], log: [false; 2], follow: Follow::Frames });
    out.frames = Some(Frames { name: "項".into(), times: steps, at: 0, tracks, texts });
}
