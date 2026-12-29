//! 有限和で書いた展開を、1 項ずつ見る（波・直交多項式・ハール・球面調和関数・ベジエと B スプライン）。
//!
//! 自分の行は持たない。番号が 1 つか 2 つの有限和 $\sum_{k}c_kb_k(x)$・$\sum_{k,l}c_{kl}\,b_{kl}(x,y)$・$\sum_{i,j}P_{ij}B_i(u)B_j(v)$ の行の ⚙
//! 「展開として見る」（`exMode`）を入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。題材は見分けない: 項の因子を、座標を使わないもの（係数・
//! 制御点）と使うもの（元になる関数・重み）に分けるだけ。
//!
//! | `exMode` | 本体の図（同じ行の同じ位置） |
//! |---|---|
//! | `sum` | 足した所まで（行のまま。`exShape` があれば、足す範囲を替えた和） |
//! | `term` | 選んだ 1 項（係数が複素数で範囲が対称なら、対の $-k$ の項と足した実数の波） |
//! | `of` | 元の式 |
//! | `rest` | 元の式 − 足した所まで |
//!
//! - どれも、**行の文を書き直して今までの道で描く**（[`Shaped::Recast`]）。和の範囲を 1 点にすれば 1 項なので、同じ計算を作り直さない
//! - 値が点の和（曲線・曲面）なら、制御点の網・選んだ点での重み・選んだ制御点が影響する範囲を重ねる
//! - 係数の大きさ・符号・足した範囲は、小窓の図（[`Image`]）で渡す。画面は `PartialSumsPanel.svelte`（マス・棒を押すと項が選ばれる）
//!
//! ⚙ の鍵: `exMode`・`exK`・`exL`（選んだ項の番号）・`exOf`（元の式。関数の名前か式。空なら係数の積分の中の関数）・`exShape`（2 つの番号の範囲:
//! `disc` $k^2+l^2\le N^2$・`diamond` $|k|+|l|\le N$。無ければ行のまま）・`exPair`（`one` なら、対にしない）・`exT`・`exU`（重みを見る点の媒介変数）
//!
//! テストは `core/tests/expansions.rs`

use num_complex::Complex64 as C;

use super::{Row, Shaped, DEPTH};
use crate::equation::format_number;
use crate::eval::Program;
use crate::generic::body::{written, Scan};
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};
use crate::scene::{Image, InputPoint, Knob, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::textbook::two_indices::replaced;

/// 差を見る格子の、1 つの向きの点の数（1 変数・2 変数）
const LINE: usize = 401;
const PLANE: usize = 41;
/// 係数の図に、足した範囲の外を何番まで足すか
const MARGIN: i64 = 2;
/// 重みの効く所を調べる、1 つの向きの点の数
const REACH: usize = 121;

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.text("exMode").is_some_and(|m| !m.is_empty())
}

/// 行の形 `shaped` に、展開の見方を重ねる。読めないわけは注に書く（行そのものは、前のとおり描く）
pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    // 範囲を後ろに書いた曲線の行は、範囲を外した文に書き直してある（views/ranged_points.rs）
    if !matches!(shaped, Shaped::No | Shaped::Over(_) | Shaped::Rewrite(_)) {
        return shaped;
    }
    let mut mine = Scene::default();
    let read = crate::ellipsis::take_readings();
    let text = match crate::expand::isolated(|| picture(row, &mut mine)) {
        Ok(t) => t,
        Err(why) => {
            mine = Scene::default();
            mine.note(format!("展開として見られません: {why}"));
            None
        }
    };
    let ranged = if let Shaped::Rewrite(t) = &shaped { Some(t.clone()) } else { None };
    crate::ellipsis::put_back(read);
    if let Shaped::Over(s) = shaped {
        mine.notes.splice(0..0, s.notes);
        mine.lines.extend(s.lines);
        mine.points.extend(s.points);
        mine.handles.extend(s.handles);
    }
    match text.or(ranged) {
        Some(t) => Shaped::Recast(t, mine),
        None => Shaped::Over(mine),
    }
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 番号の動く範囲
enum Range {
    /// 番号ごとの両端
    Box(Vec<(i64, i64)>),
    /// 条件 $k^2+l^2\le N^2$ などと、入る番号を囲む箱
    Where(Vec<Condition>, Vec<(i64, i64)>),
}

/// 条件の鎖 1 本 $a\le b\le c$（番号の関数）
struct Condition {
    sides: Vec<Program>,
    rels: Vec<Rel>,
}

/// 番号で動く項 1 つ `前 Σ 中身`
struct Term {
    before: String,
    body: String,
}

/// 読んだ行
struct Sum {
    /// 左辺（`z=`。無ければ空）と、後ろの条件（`,0≤t≤1`）
    left: String,
    tail: String,
    /// 右辺の文の全部
    whole: String,
    /// 和の外の項（$\frac{a_0}2$）
    outside: bool,
    terms: Vec<Term>,
    vars: Vec<String>,
    range: Range,
    /// 和の書き方が `@sum` 2 つで、範囲がどちらも $-N\dots N$ なら、N の文
    square: Option<String>,
    /// 座標か媒介変数
    coords: Vec<String>,
    /// 値が点か（曲線・曲面）
    points: bool,
}

const USABLE: &str = "番号が 1 つか 2 つの有限和の行（y = Σ …・z = Σ Σ …・曲線と曲面 Σ P_i B_i(t)）で使えます";

fn spaced(name: &str) -> String {
    written(name)
}

/// `z=S_N(x,y)`・`y=S(x)` の右辺が定義の名前だけなら、その定義の右辺
fn opened(right: &str) -> Option<String> {
    let s = Scan::new(right)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let (index, at) = if s.tok(1) == Some(&Tok::Sub) { (Some(s.arguments(2, s.close(2)?).join(",")), s.close(2)? + 1) } else { (None, 1) };
    let end = s.close(at).filter(|e| s.tok(at) == Some(&Tok::LParen) && e + 1 == s.len_tokens())?;
    let args = s.arguments(at, end);
    let defs = crate::expand::current_defs();
    let (letters, body) = defs.views.lines().into_iter().find_map(|l| {
        let (head, body) = l.split_once('=')?;
        let h = Scan::new(head)?;
        if h.tok(0) != Some(&Tok::Var(name.clone())) {
            return None;
        }
        let k = if h.tok(1) == Some(&Tok::Sub) { Some(h.close(2)? + 1) } else { None };
        let open = k.unwrap_or(1);
        let close = h.close(open).filter(|e| h.tok(open) == Some(&Tok::LParen) && e + 1 == h.len_tokens())?;
        if k.is_some() != index.is_some() || h.arguments(open, close) != args {
            return None;
        }
        let letter = match k {
            Some(k) => Some(h.arguments(2, k - 1)).filter(|v| v.len() == 1).map(|v| v[0].clone())?,
            None => String::new(),
        };
        Some((letter, body.to_string()))
    })?;
    crate::expand::note_used(name);
    let Some(index) = index else { return Some(body) };
    let scan = Scan::new(&body)?;
    Some(replaced(&scan, |t| (*t == Tok::Var(letters.clone())).then(|| format!("({index})"))))
}

/// 番号の文字 i・e を、名前に
fn renamed(text: &str, vars: &[String]) -> String {
    let (i, e) = (vars.iter().any(|v| v == "arg_i"), vars.iter().any(|v| v == "arg_e"));
    match Scan::new(text) {
        Some(s) if i || e => replaced(&s, |t| match t {
            Tok::Const(Constant::I) if i => Some("{arg_i}".into()),
            Tok::Const(Constant::E) if e => Some("{arg_e}".into()),
            _ => None,
        }),
        _ => text.to_string(),
    }
}

fn variable(text: &str) -> String {
    match text.trim() {
        "i" => "arg_i".into(),
        "e" => "arg_e".into(),
        t => super::unwritten(t),
    }
}

/// 画面に出す番号の名前
fn shown(v: &str) -> String {
    match v {
        "arg_i" => "i".into(),
        "arg_e" => "e".into(),
        v => crate::expand::screen_name(v),
    }
}

/// 和の頭 1 つか 2 つ（番号・範囲の文 [下, 上]・条件の文）と、中身の始まりの字句
struct Heads {
    vars: Vec<String>,
    ends: Vec<[String; 2]>,
    cond: Option<String>,
    body: usize,
}

fn heads(s: &Scan, mut k: usize) -> Option<Heads> {
    let mut out = Heads { vars: Vec::new(), ends: Vec::new(), cond: None, body: k };
    while out.vars.len() < 2 {
        let Some(Tok::Op(op)) = s.tok(k) else { break };
        let end = s.close(k + 1)?;
        match (op.as_str(), out.vars.is_empty()) {
            ("sum", _) => {
                let [v, lo, hi] = <[String; 3]>::try_from(s.arguments(k + 1, end)).ok()?;
                out.vars.push(variable(&v));
                out.ends.push([lo, hi]);
            }
            ("sumset", true) => {
                let inner = s.chars(s.end(k + 1), s.start(end));
                let (names, cond) = inner.split_once(';')?;
                out.vars = names.trim().trim_start_matches('(').trim_end_matches(')').split(',').map(variable).collect();
                out.cond = Some(cond.trim().into());
                out.body = end + 1;
                return (out.vars.len() <= 2).then_some(out);
            }
            _ => break,
        }
        k = end + 1;
        out.body = k;
    }
    (!out.vars.is_empty()).then_some(out)
}

fn reading(row: &Row) -> Result<Sum, String> {
    let usable = || USABLE.to_string();
    let source = Scan::new(row.source).ok_or_else(usable)?;
    // 後ろの条件 0≤t≤1
    let comma = source.find_outside(|t| *t == Tok::Comma);
    let main = Scan::new(source.until(comma.unwrap_or(source.len_tokens())).trim()).ok_or_else(usable)?;
    let tail = comma.map_or(String::new(), |c| source.from(c));
    let equal = main.find_outside(|t| matches!(t, Tok::Rel(_)));
    let (left, right) = match equal {
        Some(k) if main.tok(k) == Some(&Tok::Rel(Rel::Eq)) => (main.until(k).trim().to_string(), main.from(k + 1).trim().to_string()),
        Some(_) => return Err(usable()),
        None => (String::new(), main.from(0).trim().to_string()),
    };
    let (coords, left) = across(&left, &right)?;
    let right = if right.contains("@sum") { right } else { opened(&right).ok_or_else(usable)? };
    let s = Scan::new(&right).ok_or_else(usable)?;
    // 項に分ける（括弧の外の + と −）
    let mut starts = vec![0];
    let mut k = 0;
    while k < s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) && k > 0 && !matches!(s.tok(k - 1), Some(Tok::Star | Tok::Slash | Tok::Caret | Tok::Plus | Tok::Minus)) {
            starts.push(k);
        }
        k = s.close(k).filter(|e| *e > k).map_or(k + 1, |e| e + 1);
    }
    starts.push(s.len_tokens());
    let mut terms = Vec::new();
    let mut found: Option<Heads> = None;
    let mut outside = false;
    for w in starts.windows(2) {
        let sum = (w[0]..w[1]).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "sum" || o == "sumset") && s.around(k).is_empty());
        let Some(at) = sum else {
            outside |= w[1] > w[0];
            continue;
        };
        let h = heads(&s, at).ok_or_else(usable)?;
        let until = if w[1] < s.len_tokens() { s.start(w[1]) } else { s.len() };
        let body = renamed(s.chars(s.start(h.body), until).trim(), &h.vars);
        terms.push(Term { before: s.chars(s.start(w[0]), s.start(at)), body });
        match &found {
            Some(f) if f.vars != h.vars || f.ends != h.ends || f.cond != h.cond => return Err("範囲の違う和が 2 つ以上あります。番号と範囲を同じにすると、項ごとに見られます".into()),
            Some(_) => {}
            None => found = Some(h),
        }
    }
    let h = found.ok_or_else(usable)?;
    // 内側の範囲が外の番号で変わる和 Σ_j Σ_{k=0}^{2^j−1} は、条件で
    let moving = h.ends.len() == 2 && h.ends[1].iter().any(|t| Scan::new(&renamed(t, &h.vars)).is_some_and(|s| s.uses(&h.vars[0]).next().is_some()));
    let cond = h.cond.clone().or_else(|| moving.then(|| h.vars.iter().zip(&h.ends).map(|(v, [lo, hi])| format!("{lo}<={}<={hi}", spaced(v))).collect::<Vec<_>>().join(",")));
    let range = match &cond {
        Some(c) => condition(row, &renamed(c, &h.vars), &h.vars)?,
        None => Range::Box(
            h.ends
                .iter()
                .map(|[lo, hi]| {
                    if [lo, hi].iter().any(|t| t.contains('∞')) {
                        return Err("無限級数です。項の数を決めた有限の和（上の端が N など）で使えます。無限級数が収束するかは、別の問題です".to_string());
                    }
                    let end = |t: &str| {
                        let v = row.number(t, "和の番号の端")?;
                        if (v - v.round()).abs() < 1e-9 { Ok(v.round() as i64) } else { Err("和の番号の端を整数にしてください".to_string()) }
                    };
                    let (lo, hi) = (end(lo)?, end(hi)?);
                    if hi < lo { Err(format!("足す項がありません（{lo} から {hi} まで）")) } else { Ok((lo, hi)) }
                })
                .collect::<Result<_, _>>()?,
        ),
    };
    let square = match (h.ends.as_slice(), h.cond.is_none()) {
        ([[a, b], [c, d]], true) if b == d && a == c && bare(a).strip_prefix('-') == Some(bare(b).as_str()) => Some(b.clone()),
        _ => None,
    };
    let points = coords.iter().all(|c| matches!(c.as_str(), "t" | "u" | "v")) && !left.starts_with(['y', 'z']);
    Ok(Sum { left, tail, whole: right, outside, terms, vars: h.vars, range, square, coords, points })
}

/// 空白と、まとまり 1 つの括弧を落とした文
fn bare(t: &str) -> String {
    t.replace([' ', '(', ')'], "")
}

/// 左辺から、項が使う座標と、描くときの左辺
fn across(left: &str, right: &str) -> Result<(Vec<String>, String), String> {
    let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let uses = |v: &str| Scan::new(right).is_some_and(|s| s.uses(v).next().is_some());
    let params = || if uses("u") || uses("v") { own(&["u", "v"]) } else { own(&["t"]) };
    let bare = left.replace(' ', "");
    match bare.as_str() {
        "y" => return Ok((own(&["x"]), "y=".into())),
        "z" => return Ok((own(&["x", "y"]), "z=".into())),
        "" if uses("x") || uses("y") => return Ok((if uses("y") { own(&["x", "y"]) } else { own(&["x"]) }, if uses("y") { "z=".into() } else { "y=".into() })),
        "" | "(x,y)" | "(x,y,z)" => return Ok((params(), String::new())),
        _ => {}
    }
    // f(x)=…・f(x,y)=…・γ(t)=…
    let s = Scan::new(left).ok_or(USABLE)?;
    let end = s.close(1).filter(|e| s.tok(1) == Some(&Tok::LParen) && e + 1 == s.len_tokens()).ok_or(USABLE)?;
    match s.arguments(1, end).iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["x"] => Ok((own(&["x"]), "y=".into())),
        ["x", "y"] => Ok((own(&["x", "y"]), "z=".into())),
        ["t"] => Ok((own(&["t"]), String::new())),
        ["u", "v"] => Ok((own(&["u", "v"]), String::new())),
        _ => Err("変数が x・(x, y) の関数か、t・(u, v) の曲線・曲面で使えます".into()),
    }
}

/// 比べだけの条件 `k^2+l^2≤N^2`・`-1≤x≤1` を、文字 `vars` の関数の比べに
fn comparisons(row: &Row, text: &str, vars: &[String]) -> Result<Vec<Condition>, String> {
    let bad = || "番号の範囲の条件が読めません（k² + l² ≤ N² のような、比べだけの条件で使えます）".to_string();
    let chains = crate::parser::parse_system_with(text, &crate::expand::names()).map_err(|_| bad())?;
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut list = Vec::new();
    for c in chains {
        let sides = c.exprs.iter().map(|e| row.expanded(e).ok().and_then(|v| <[Expr; 1]>::try_from(v).ok()).ok_or_else(bad).and_then(|[e]| row.compile(&e, &names))).collect::<Result<Vec<_>, _>>()?;
        if c.rels.is_empty() || !c.rels.iter().all(|r| matches!(r, Rel::Eq | Rel::Le | Rel::Lt | Rel::Ge | Rel::Gt)) {
            return Err(bad());
        }
        list.push(Condition { sides, rels: c.rels });
    }
    Ok(list)
}

/// 番号の条件。入る番号を囲む箱は、広げても増えなくなるまで
fn condition(row: &Row, text: &str, vars: &[String]) -> Result<Range, String> {
    let list = comparisons(row, text, vars)?;
    let job = crate::timing::job();
    let (mut size, mut quiet) = (4i64, 0);
    let mut bounds: Option<Vec<(i64, i64)>> = None;
    loop {
        let mut grown = false;
        each(&vec![(-size, size); vars.len()], |k| {
            if holds(&list, k) {
                let b = bounds.get_or_insert_with(|| k.iter().map(|v| (*v, *v)).collect());
                for (b, v) in b.iter_mut().zip(k) {
                    grown |= *v < b.0 || *v > b.1;
                    *b = (b.0.min(*v), b.1.max(*v));
                }
            }
        });
        // 2 倍に広げて増えなければ、そこまで（1 度も見つからなければ、もう少し広く）
        quiet = if grown { 0 } else { quiet + 1 };
        if quiet >= if bounds.is_some() { 1 } else { 4 } {
            break;
        }
        if job.out_of_time() || size > 1 << 12 {
            return Err("番号の範囲が、有限に終わるかを確かめられません".into());
        }
        size *= 2;
    }
    let bounds = bounds.ok_or("足す項がありません")?;
    Ok(Range::Where(list, bounds))
}

/// 箱の中の番号を順に
fn each(bounds: &[(i64, i64)], mut f: impl FnMut(&[i64])) {
    match bounds {
        [a] => (a.0..=a.1).for_each(|k| f(&[k])),
        [a, b] => (b.0..=b.1).for_each(|l| (a.0..=a.1).for_each(|k| f(&[k, l]))),
        _ => {}
    }
}

fn holds(list: &[Condition], k: &[i64]) -> bool {
    meets(list, &k.iter().map(|v| *v as f64).collect::<Vec<_>>())
}

fn meets(list: &[Condition], at: &[f64]) -> bool {
    let at: Vec<[f64; 1]> = at.iter().map(|v| [*v]).collect();
    let cols: Vec<&[f64]> = at.iter().map(|v| v.as_slice()).collect();
    list.iter().all(|c| {
        let v: Vec<f64> = c.sides.iter().map(|p| {
            let mut out = [C::default()];
            p.eval_batch(&cols, &mut out);
            crate::eval::as_real(out[0])
        }).collect();
        c.rels.iter().enumerate().all(|(j, r)| {
            let (a, b) = (v[j], v[j + 1]);
            let near = (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()));
            match r {
                Rel::Eq => near,
                Rel::Le => a < b || near,
                Rel::Ge => a > b || near,
                Rel::Lt => a < b && !near,
                _ => a > b && !near,
            }
        })
    })
}

/// 足す範囲の形（⚙ の `exShape`）
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Own,
    Disc,
    Diamond,
}

impl Sum {
    fn bounds(&self) -> &[(i64, i64)] {
        match &self.range {
            Range::Box(b) | Range::Where(_, b) => b,
        }
    }

    fn inside(&self, k: &[i64], shape: Shape) -> bool {
        let edge = self.bounds()[0].1;
        match (shape, &self.range) {
            (Shape::Disc, _) => k[0] * k[0] + k[1] * k[1] <= edge * edge,
            (Shape::Diamond, _) => k[0].abs() + k[1].abs() <= edge,
            (Shape::Own, Range::Box(b)) => b.iter().zip(k).all(|(b, v)| (b.0..=b.1).contains(v)),
            (Shape::Own, Range::Where(list, _)) => holds(list, k),
        }
    }

    /// 番号を `k` だけにした項の文（`mirror` なら、対の −k の項も足す）
    fn one(&self, k: &[i64], mirror: bool) -> String {
        let at = |k: &[i64]| {
            let heads: String = self.vars.iter().zip(k).map(|(v, k)| format!("@sum({},{k},{k}) ", spaced(v))).collect();
            self.terms.iter().map(|t| format!("{}{heads}{}", t.before, t.body)).collect::<Vec<_>>().join(" ")
        };
        let own = at(k);
        if !mirror {
            return own;
        }
        let other = at(&k.iter().map(|v| -v).collect::<Vec<_>>());
        format!("({own})+({other})")
    }

    /// 足す範囲の形を替えた和の文
    fn shaped(&self, shape: Shape) -> String {
        let Some(n) = self.square.as_ref().filter(|_| shape != Shape::Own) else { return self.whole.clone() };
        let (a, b) = (spaced(&self.vars[0]), spaced(&self.vars[1]));
        let cond = if shape == Shape::Disc { format!("{a}^(2)+{b}^(2)<=({n})^(2)") } else { format!("abs({a})+abs({b})<=({n})") };
        self.terms.iter().map(|t| format!("{}@sumset(({a},{b}); {cond}) {}", t.before, t.body)).collect::<Vec<_>>().join(" ")
    }
}

// ---------------------------------------------------------------------------
// 係数と、元になる関数
// ---------------------------------------------------------------------------

/// 積の因子（割り算は逆数。符号は −1）
fn factors(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Neg(a) => {
            out.push(Expr::Num(-1.0));
            factors(a, out);
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, out);
            out.push(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), b.clone()));
        }
        e => out.push(e.clone()),
    }
}

fn product(v: &[Expr]) -> Expr {
    v.iter().cloned().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(1.0))
}

/// 項 1 つの、座標を使わない因子（係数・制御点）と使う因子（元になる関数・重み）
struct Split {
    coefficient: Expr,
    basis: Expr,
}

fn split(sum: &Sum) -> Result<Vec<Split>, String> {
    sum.terms
        .iter()
        .map(|t| {
            let e = crate::parser::parse_with(&t.body, &crate::expand::names()).map_err(|e| e.to_string())?;
            let mut all = Vec::new();
            factors(&e, &mut all);
            let (basis, coefficient): (Vec<Expr>, Vec<Expr>) = all.into_iter().partition(|f| sum.coords.iter().any(|c| f.uses_var(c)));
            Ok(Split { coefficient: product(&coefficient), basis: product(&basis) })
        })
        .collect()
}

fn put(e: &Expr, vars: &[String], k: &[i64]) -> Expr {
    e.substitute(&|v| vars.iter().position(|x| x == v).map(|j| Expr::Num(k[j] as f64)))
}

/// 係数の値（複素数。点なら成分ごと）
fn value(row: &Row, e: &Expr) -> Result<Vec<C>, String> {
    row.expanded(e)?
        .iter()
        .map(|e| {
            let p = row.compile(e, &[])?;
            let mut out = [C::default()];
            p.eval_batch(&[], &mut out);
            Ok(out[0])
        })
        .collect()
}

fn number(v: f64) -> String {
    format_number(if v.abs() < 1e-12 { 0.0 } else { (v * 1e6).round() / 1e6 }).replace('-', "−")
}

fn complex(c: C) -> String {
    let small = |v: f64| v.abs() < 1e-9 * (1.0 + c.norm());
    match (small(c.re), small(c.im)) {
        (_, true) => number(c.re),
        (true, _) => format!("{} i", number(c.im)),
        _ => format!("{} {} {} i", number(c.re), if c.im < 0.0 { "−" } else { "+" }, number(c.im.abs())),
    }
}

fn tuple(k: &[i64]) -> String {
    let all: Vec<String> = k.iter().map(|v| v.to_string().replace('-', "−")).collect();
    if let [one] = all.as_slice() { one.clone() } else { format!("({})", all.join(", ")) }
}

fn names(vars: &[String]) -> String {
    let all: Vec<String> = vars.iter().map(|v| shown(v)).collect();
    if let [one] = all.as_slice() { one.clone() } else { format!("({})", all.join(", ")) }
}

// ---------------------------------------------------------------------------
// 元の式
// ---------------------------------------------------------------------------

/// 元の式の文。⚙ に書いてあればそれ、無ければ係数を決めた積分の中の、自分で決めた関数
fn origin(row: &Row, sum: &Sum) -> Result<String, String> {
    let call = |n: &str| format!("{}({})", spaced(n), sum.coords.join(","));
    let defs = crate::expand::current_defs();
    let arity = |n: &str| match defs.get(n) {
        Some(crate::expand::Def::Function { args, .. }) => Some(args.len()),
        _ => None,
    };
    if let Some(t) = row.settings.text("exOf").map(str::trim).filter(|t| !t.is_empty()) {
        let name = super::unwritten(t);
        return Ok(match arity(&name) {
            Some(n) if n == sum.coords.len() => call(&name),
            Some(n) => return Err(format!("元の式 {name} の引数は {n} 個ですが、この行の変数は {} 個です", sum.coords.len())),
            None => format!("({t})"),
        });
    }
    // 和の中の名前から、定義の行をたどる
    let lines = defs.views.lines();
    let mut seen: Vec<String> = Vec::new();
    let mut texts: Vec<String> = sum.terms.iter().map(|t| t.body.clone()).collect();
    for _ in 0..3 {
        let mut next = Vec::new();
        for t in &texts {
            let Some(s) = Scan::new(t) else { continue };
            for n in s.names() {
                if seen.contains(&n) {
                    continue;
                }
                // 積分の中で呼んでいる、変数の数の合う関数（番号で決まる基底は、関数の表に無い）
                let own = !n.contains(crate::generic::MARK) && t.contains("@int(") && arity(&n) == Some(sum.coords.len()) && s.uses(&n).any(|k| s.tok(k + 1) == Some(&Tok::LParen));
                let basis = sum.terms.iter().any(|t| Scan::new(&t.body).is_some_and(|b| b.uses(&n).next().is_some()));
                if own && !basis {
                    return Ok(call(&n));
                }
                seen.push(n.clone());
                next.extend(lines.iter().filter(|l| Scan::new(l).is_some_and(|s| s.tok(0) == Some(&Tok::Var(n.clone())))).filter_map(|l| l.split_once('=')).map(|p| p.1.to_string()));
            }
        }
        texts = next;
    }
    Err("元の式がまだ分かりません。⚙ の「元の式」に、関数の名前 f か式を書いてください".into())
}

/// 元の式と和の差の絶対値の、格子で見た最大（と、格子の点の数の文）
fn largest(row: &Row, sum: &Sum, rest: &str) -> Result<(f64, String), String> {
    let vars: Vec<&str> = sum.coords.iter().map(String::as_str).collect();
    let [e] = <[Expr; 1]>::try_from(row.exprs(rest)?).map_err(|_| USABLE.to_string())?;
    let p = row.compile(&e, &vars)?;
    let across = |n: usize, a: f64, b: f64| (0..n).map(move |k| a + (b - a) * k as f64 / (n - 1) as f64);
    let (cols, text) = if vars.len() == 1 {
        (vec![across(LINE, row.view[0], row.view[1]).collect::<Vec<_>>()], format!("{LINE} 点"))
    } else {
        let grid: Vec<(f64, f64)> = across(PLANE, row.view[2], row.view[3]).flat_map(|y| across(PLANE, row.view[0], row.view[1]).map(move |x| (x, y))).collect();
        (vec![grid.iter().map(|p| p.0).collect(), grid.iter().map(|p| p.1).collect()], format!("{PLANE} × {PLANE} 点"))
    };
    let within = comparisons(row, sum.tail.trim_start_matches([',', ' ']), &sum.coords).unwrap_or_default();
    let mut out = vec![C::default(); cols[0].len()];
    p.eval_batch(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    let inside = |j: usize| meets(&within, &cols.iter().map(|c| c[j]).collect::<Vec<_>>());
    let most = out.iter().enumerate().filter(|(j, v)| v.is_finite() && inside(*j)).map(|(_, v)| v.norm()).fold(f64::NAN, f64::max);
    Ok((most, if within.is_empty() { text } else { format!("{text}のうち、書いた範囲の点") }))
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// ⚙ の番号（無ければ `start`）
fn chosen(row: &Row, key: &str, start: i64) -> i64 {
    row.settings.number(key, start as f64).round() as i64
}

/// 小窓の図 1 枚
fn image(name: &'static str, area: &[(i64, i64)], data: Vec<f32>, range: (f64, f64)) -> Image {
    let (w, h) = ((area[0].1 - area[0].0 + 1) as usize, area.get(1).map_or(1, |b| (b.1 - b.0 + 1) as usize));
    let b = area.get(1).copied().unwrap_or((0, 0));
    Image { name, w, h, rect: [area[0].0 as f64 - 0.5, area[0].1 as f64 + 0.5, b.0 as f64 - 0.5, b.1 as f64 + 0.5], range, data }
}

fn knob(key: &'static str, name: &str, value: f64) -> Knob {
    Knob { key, name: name.into(), value, slider: None }
}

/// 絵を `s` に入れ、本体の図の文を返す（行のままなら None）
fn picture(row: &Row, s: &mut Scene) -> Result<Option<String>, String> {
    let sum = reading(row)?;
    let parts = split(&sum)?;
    if sum.points {
        return net(row, &sum, &parts, s);
    }
    let shape = match row.settings.text("exShape") {
        Some("disc") if sum.square.is_some() => Shape::Disc,
        Some("diamond") if sum.square.is_some() => Shape::Diamond,
        _ => Shape::Own,
    };
    // 係数の図の範囲: 足した所より少し広く（書いた範囲の外の係数が決まらなければ、その所は空に）
    let bounds = sum.bounds().to_vec();
    let two = bounds.iter().all(|b| b.0 < 0 && b.1 > 0);
    let area: Vec<(i64, i64)> = bounds.iter().map(|b| (if b.0 < 0 { b.0 - MARGIN } else { b.0 }, b.1 + MARGIN)).collect();
    let mut cells: Vec<(Vec<i64>, Option<C>, bool)> = Vec::new();
    let job = crate::timing::job();
    each(&area, |k| {
        let inside = sum.inside(k, shape);
        // 項が 1 つの積でないとき（a_k cos kx + b_k sin kx）は、係数の大きさ √(Σ|c|²)
        let c = if job.out_of_time() { None } else { size(row, &sum, &parts, k) };
        cells.push((k.to_vec(), c, inside));
    });
    if job.out_of_time() {
        crate::timing::note_unfinished("係数の図の途中まで");
    }
    let norm = |c: &Option<C>| c.map_or(0.0, |c| c.norm());
    // 初めに選んでおく項: 足した所の中で、係数のいちばん大きい、0 番でない項（同じ大きさなら番号の大きい側）
    let start = cells
        .iter()
        .filter(|c| c.2 && c.0.iter().any(|v| *v != 0))
        .fold(None::<&(Vec<i64>, Option<C>, bool)>, |best, c| match best {
            Some(b) if norm(&c.1) < norm(&b.1) * (1.0 - 1e-6) => Some(b),
            _ => Some(c),
        })
        .or_else(|| cells.iter().find(|c| c.2))
        .map_or(vec![0; bounds.len()], |c| c.0.clone());
    let keys: [&'static str; 2] = ["exK", "exL"];
    let pick: Vec<i64> = start.iter().enumerate().map(|(j, v)| chosen(row, keys[j], *v)).collect();
    let coefficient = cells.iter().find(|c| c.0 == pick).map_or_else(|| size(row, &sum, &parts, &pick), |c| c.1);
    let zero = pick.iter().all(|v| *v == 0);
    // 複素数の波は、対の −k の項と足して実数に
    let turning = sum.terms.iter().any(|t| Scan::new(&t.body).is_some_and(|b| (0..b.len_tokens()).any(|k| b.tok(k) == Some(&Tok::Const(Constant::I)))));
    let mirror = turning && two && !zero && row.settings.text("exPair") != Some("one");

    let body = sum.shaped(shape);
    let of = origin(row, &sum);
    let line = |right: &str| format!("{}{right}{}", sum.left, sum.tail);
    let mode = row.settings.text("exMode").unwrap_or("sum").to_string();
    let count = cells.iter().filter(|c| c.2).count();
    let picked = format!("{} = {}", names(&sum.vars), tuple(&pick));
    let (what, text) = match mode.as_str() {
        "term" => (format!("選んだ 1 項（{picked}{}）", if mirror { format!("。対の {} の項と足した実数の波", tuple(&pick.iter().map(|v| -v).collect::<Vec<_>>())) } else { String::new() }), Some(line(&sum.one(&pick, mirror)))),
        "of" => ("元の式".into(), of.as_ref().ok().map(|f| line(f))),
        "rest" => ("元の式 − 足した所まで".into(), of.as_ref().ok().map(|f| line(&format!("({f})-({body})")))),
        _ => {
            let range = match shape {
                Shape::Own => String::new(),
                Shape::Disc => "、円の範囲".into(),
                Shape::Diamond => "、ひし形の範囲".into(),
            };
            ("足した所まで".to_string() + &range, (shape != Shape::Own || !row.source.contains("@sum")).then(|| line(&body)))
        }
    };
    s.note(format!("図: {what}。和は {count} 項の有限和{}", if sum.outside { "と、和の外の項" } else { "" }));
    let pair = if two && !zero {
        let other: Vec<i64> = pick.iter().map(|v| -v).collect();
        let c = cells.iter().find(|c| c.0 == other).map_or_else(|| size(row, &sum, &parts, &other), |c| c.1);
        match (coefficient, c) {
            (Some(a), Some(b)) => format!("、対の {} の係数 {}{}", tuple(&other), complex(b), if (b - a.conj()).norm() < 1e-9 * (1.0 + a.norm()) { "（数値では共役）" } else { "" }),
            _ => String::new(),
        }
    } else {
        String::new()
    };
    let kind = if parts.len() == 1 { "係数" } else { "係数の大きさ" };
    s.note(format!("選んだ項 {picked}: {kind} {}{pair}", coefficient.map_or("（決められません）".into(), complex)));
    match &of {
        Ok(f) => match largest(row, &sum, &format!("({f})-({body})")) {
            Ok((v, points)) if v.is_finite() => s.note(format!("元の式との差の絶対値は、図の範囲の {points}で見て最大 {}（点の間は調べていないので、範囲の全体の上限ではありません）", number(v))),
            Ok(_) => s.note("元の式との差は、図の範囲のどの点でも決まりません"),
            Err(e) => s.note(format!("元の式との差を計算できません: {e}")),
        },
        Err(e) => s.note(e.clone()),
    }

    let most = cells.iter().map(|c| norm(&c.1)).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let missing = |c: &Option<C>, f: fn(C) -> f64| c.map_or(f32::NAN, |c| f(c) as f32);
    s.images.push(image("size", &area, cells.iter().map(|c| missing(&c.1, |c| c.norm())).collect(), (0.0, most)));
    s.images.push(image("real", &area, cells.iter().map(|c| missing(&c.1, |c| c.re)).collect(), (-most, most)));
    s.images.push(image("phase", &area, cells.iter().map(|c| missing(&c.1, |c| c.arg())).collect(), (-std::f64::consts::PI, std::f64::consts::PI)));
    s.images.push(image("inside", &area, cells.iter().map(|c| f32::from(u8::from(c.2))).collect(), (0.0, 1.0)));
    s.knobs = pick.iter().enumerate().map(|(j, v)| knob(keys[j], &shown(&sum.vars[j]), *v as f64)).collect();
    if sum.square.is_some() {
        s.knobs.push(knob("exShape", "", f64::from(shape as u8)));
    }
    if turning && two {
        s.knobs.push(knob("exPair", "", f64::from(u8::from(mirror))));
    }
    Ok(text)
}

/// 番号 `k` の係数（項が 2 つ以上なら、大きさ）
fn size(row: &Row, sum: &Sum, parts: &[Split], k: &[i64]) -> Option<C> {
    let all: Vec<C> = parts.iter().map(|p| value(row, &put(&p.coefficient, &sum.vars, k)).ok().filter(|v| v.len() == 1).map(|v| v[0]).filter(|c| c.is_finite())).collect::<Option<_>>()?;
    Some(if let [one] = all.as_slice() { *one } else { C::new(all.iter().map(|c| c.norm_sqr()).sum::<f64>().sqrt(), 0.0) })
}

/// 制御点 `P_{ij}` の行の成分のうち、スライダー 1 つだけのもの（つまんで動かす書き込み先）
fn held(coefficient: &Expr, sum: &Sum, k: &[i64], row: &Row) -> Option<[Write; 3]> {
    let mut all = Vec::new();
    factors(coefficient, &mut all);
    let (name, index) = all.iter().find_map(|f| if let Expr::Index { name, index } = f { Some((name.clone(), (**index).clone())) } else { None })?;
    let n = value(row, &put(&index, &sum.vars, k)).ok()?.first()?.re.round() as i64;
    let head = Tok::Var(format!("{name}{n}"));
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let line = lines.iter().find_map(|l| Scan::new(l).filter(|s| s.tok(0) == Some(&head) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && s.tok(2) == Some(&Tok::LParen)))?;
    let end = line.close(2).filter(|e| e + 1 == line.len_tokens())?;
    let mut out = [Write::None, Write::None, Write::None];
    for (j, t) in line.arguments(2, end).iter().enumerate().take(3) {
        let name = super::unwritten(t.trim());
        if row.params.contains_key(&name) {
            out[j] = Write::Param(name);
        }
    }
    out.iter().any(|w| *w != Write::None).then_some(out)
}

/// 値が点の和（ベジエ・B スプライン）: 制御点の網、選んだ点での重み、選んだ制御点が影響する範囲
fn net(row: &Row, sum: &Sum, parts: &[Split], s: &mut Scene) -> Result<Option<String>, String> {
    let [part] = parts else { return Err("制御点と重みの積の和を、1 つだけ書いてください".into()) };
    let bounds = sum.bounds().to_vec();
    let mut all: Vec<(Vec<i64>, Vec<f64>)> = Vec::new();
    let mut wrong = None;
    each(&bounds, |k| {
        if !sum.inside(k, Shape::Own) || wrong.is_some() {
            return;
        }
        match value(row, &put(&part.coefficient, &sum.vars, k)) {
            Ok(v) if (2..=3).contains(&v.len()) => all.push((k.to_vec(), v.iter().map(|c| crate::eval::as_real(*c)).collect())),
            Ok(_) => wrong = Some("項を「平面か空間の点 × 重みの関数」の形にしてください".to_string()),
            Err(e) => wrong = Some(e),
        }
    });
    if let Some(e) = wrong {
        return Err(e);
    }
    // 重みの関数（番号ごと）
    let vars: Vec<&str> = sum.coords.iter().map(String::as_str).collect();
    let weights = all
        .iter()
        .map(|(k, _)| {
            let [e] = <[Expr; 1]>::try_from(row.expanded(&put(&part.basis, &sum.vars, k))?).map_err(|_| "重みを数の関数にしてください".to_string())?;
            row.compile(&e, &vars)
        })
        .collect::<Result<Vec<Program>, String>>()?;
    let at = |p: &Program, x: &[Vec<f64>]| -> Vec<f64> {
        let mut out = vec![C::default(); x[0].len()];
        p.eval_batch(&x.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
        out.into_iter().map(crate::eval::as_real).collect()
    };
    let ranges = domain(row, sum);
    let here: Vec<f64> = ["exT", "exU"].iter().take(vars.len()).zip(&ranges).map(|(k, r)| row.settings.number(k, 0.5 * (r.0 + r.1))).collect();
    let now: Vec<f64> = weights.iter().map(|p| at(p, &here.iter().map(|v| vec![*v]).collect::<Vec<_>>())[0]).collect();
    let keys: [&'static str; 2] = ["exK", "exL"];
    // 初めに選んでおくのは、真ん中の制御点。番号が範囲から出ていれば、最も近い制御点
    let want: Vec<i64> = bounds.iter().enumerate().map(|(j, b)| chosen(row, keys[j], (b.0 + b.1) / 2)).collect();
    let far = |k: &[i64]| k.iter().zip(&want).map(|(a, b)| (a - b).abs()).sum::<i64>();
    let pick = (0..all.len()).min_by_key(|&j| far(&all[j].0)).ok_or("制御点がありません")?;
    let chosen_at = all[pick].0.clone();

    let place = |p: &[f64]| -> P3 { row.place(p) };
    let find = |k: &[i64]| all.iter().find(|a| a.0 == k).map(|a| place(&a.1));
    let mut lines: Vec<P3> = Vec::new();
    for (k, p) in &all {
        for j in 0..k.len() {
            let mut next = k.clone();
            next[j] += 1;
            if let Some(q) = find(&next) {
                lines.extend([place(p), q, BREAK]);
            }
        }
    }
    s.line(Layer::new(Role::Aux, &lines).named("制御点の網"));
    s.point(Layer::new(Role::Aux, &all.iter().map(|a| place(&a.1)).collect::<Vec<_>>()));
    s.point(Layer::new(Role::Result, &[place(&all[pick].1)]).named("選んだ制御点"));
    let point = |w: &[f64]| -> Vec<f64> { (0..all[0].1.len()).map(|c| all.iter().zip(w).map(|(a, w)| a.1[c] * w).sum()).collect() };
    s.point(Layer::new(Role::Main, &[place(&point(&now))]).tone(1).named("重みを見る点"));

    // 効く所: 選んだ制御点の重みが 0 でない所
    let steps = |r: &(f64, f64), n: usize| (0..n).map(|j| r.0 + (r.1 - r.0) * j as f64 / (n - 1) as f64).collect::<Vec<f64>>();
    let mut reach: Vec<P3> = Vec::new();
    let (mut live, mut total) = (0usize, 0usize);
    let mut trace = |x: Vec<Vec<f64>>| {
        let w: Vec<Vec<f64>> = weights.iter().map(|p| at(p, &x)).collect();
        for j in 0..x[0].len() {
            let one: Vec<f64> = w.iter().map(|w| w[j]).collect();
            total += 1;
            if one[pick].abs() > 1e-12 {
                live += 1;
                reach.push(place(&point(&one)));
            } else {
                reach.push(BREAK);
            }
        }
        reach.push(BREAK);
    };
    if let [r] = ranges.as_slice() {
        trace(vec![steps(r, 4 * REACH)]);
    } else {
        for v in steps(&ranges[1], 5) {
            trace(vec![steps(&ranges[0], REACH), vec![v; REACH]]);
        }
        for u in steps(&ranges[0], 5) {
            trace(vec![vec![u; REACH], steps(&ranges[1], REACH)]);
        }
    }
    s.line(Layer::new(Role::Result, &reach).named("選んだ制御点が影響する範囲"));
    let share = live as f64 / total.max(1) as f64;
    // 全部の制御点を、書いてあるスライダーでつかめるように
    for (k, p) in &all {
        if let Some(write) = held(&part.coefficient, sum, k, row) {
            s.handles.push(InputPoint { at: place(p), write, within: None });
        }
    }
    s.labels.push(Label { at: place(&all[pick].1), text: tuple(&chosen_at), role: Role::Result });

    let term = row.settings.text("exMode") == Some("term");
    let place_text = vars.iter().zip(&here).map(|(n, v)| format!("{n} = {}", number(*v))).collect::<Vec<_>>().join(", ");
    s.note(format!("図: {}。制御点は {} 個", if term { format!("選んだ 1 項（{} = {}）だけの点の動き", names(&sum.vars), tuple(&chosen_at)) } else { "足した所まで".into() }, all.len()));
    s.note(format!("選んだ制御点 {}: {place_text} での重み {}。重みが 0 でない所は、調べた {total} 点のうち {}%", tuple(&chosen_at), number(now[pick]), (100.0 * share).round()));
    s.note(format!("{place_text} での重みの和は {}", number(now.iter().sum())));
    let mut grid = vec![f32::NAN; bounds.iter().map(|b| (b.1 - b.0 + 1) as usize).product()];
    let width = (bounds[0].1 - bounds[0].0 + 1) as usize;
    for ((k, _), w) in all.iter().zip(&now) {
        grid[(k[0] - bounds[0].0) as usize + width * k.get(1).map_or(0, |l| (l - bounds[1].0) as usize)] = *w as f32;
    }
    let most = now.iter().fold(0.0f64, |a, w| a.max(w.abs()));
    s.images.push(image("weight", &bounds, grid, (0.0, most)));
    s.knobs = chosen_at.iter().enumerate().map(|(j, v)| knob(keys[j], &shown(&sum.vars[j]), *v as f64)).collect();
    for (j, (name, v)) in vars.iter().zip(&here).enumerate() {
        s.knobs.push(knob(["exT", "exU"][j], name, *v));
        s.knobs.push(knob(["exT0", "exU0"][j], name, ranges[j].0));
        s.knobs.push(knob(["exT1", "exU1"][j], name, ranges[j].1));
    }
    Ok(term.then(|| sum.one(&chosen_at, false)))
}

/// 媒介変数の範囲: 行の後ろの条件 `0≤t≤1`、画面の範囲の欄、どちらも無ければ 0〜1
fn domain(row: &Row, sum: &Sum) -> Vec<(f64, f64)> {
    let bound = |v: &str| {
        let chains = crate::parser::parse_system_with(sum.tail.trim_start_matches([',', ' ']), &crate::expand::names()).ok()?;
        chains.iter().find_map(|c| {
            let k = c.exprs.iter().position(|e| *e == Expr::Var(v.into()))?;
            let side = |e: &Expr| value(row, e).ok().map(|v| v[0].re);
            let (a, b) = (side(c.exprs.get(k.checked_sub(1)?)?)?, side(c.exprs.get(k + 1)?)?);
            (a != b).then_some((a.min(b), a.max(b)))
        })
    };
    sum.coords.iter().map(|v| bound(v).or_else(|| super::param_range(v)).unwrap_or((0.0, 1.0))).collect()
}
