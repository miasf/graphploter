//! 多項式の零点の集合 $f=0$ の、特異点の様子（接錐・2 次の部分・型）・判別式・ほどき・リンク。
//!
//! 自分の行は持たず、今ある行の図に、分かったことの文と点を重ねる（[`attach`]。[`super::row`] が呼ぶ）:
//!
//! | 行 | 重ねるもの |
//! |---|---|
//! | $f(x,y)=0$・$f(x,y,z)=0$（スライダー無し） | 特異点があれば、一覧・接錐・階数と符号・型 |
//! | 宣言のある $f(z,w)=0$ | 同じ（複素数の点。符号は無い） |
//! | $\{(x,y)\mid f=0,f_x=0,f_y=0\}$・$\operatorname{Sing}(f)$ | 同じ（特異点が無いときも書く） |
//! | $\operatorname{disc}_x(f)$・$\operatorname{Res}_x(f,f_x)$ の入った行 | 根が重なる $s$ と、根が無限遠へ行く $s$（[`family`]） |
//! | $f=0$ の行と並べた $f=\delta$ | つながり方の変化と、消える輪の長さ（[`smoothing`]） |
//! | $f(z,w)=0$ と球面 | 立体射影した絡み目（[`link`]。3D の図そのもの） |
//! | $\arg f=\theta$（$f/\lvert f\rvert=e^{i\theta}$）と球面 | ミルナーファイバー（[`around`]。この行の図そのもの） |
//! | 行の下の「特異点のまわりを見る」 | 特異点の絡み目・消滅サイクル・ブローアップ（[`blowup`]）・ミルナーファイバー（[`around`]） |
//!
//! - 行の文は、ほかの段に書き直される（宣言の行は実の座標の式になる）ので、[`open`] が元の文を覚え、[`remember`] が書き直した後の文と組にする
//! - 係数が有理数の多項式だけを、グレブナー基底と平方根の数で厳密に調べる（[`zeros`]・[`germ`]）。スライダーの値は、書いてある小数の分数
//! - 全部の特異点だと言うのは厳密に解けたときだけ。孤立していなければ数を言わない。計算が長ければ、そう書く
//! - スライダーのある行の文は、行の数がスライダーの値で変わらない

mod around;
mod blowup;
mod family;
mod germ;
mod link;
pub(crate) mod numbers;
pub(crate) mod ports;
mod smoothing;
mod words;
mod zeros;

pub(crate) use family::remember as discriminant;
pub(crate) use words::named;
pub(crate) use zeros::partial;

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;

use super::set_of_sets::{bare, braced, split};
use super::{Row, Shaped, DEPTH};
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::parser::Expr;
use crate::scene::{Layer, Role, Scene, P3};
use germ::{Cx, Germ};
use words::{functions, gaps, plain, point, shown, Function};
use zeros::Zeros;

/// 一覧に書き並べる点の数（残りは個数だけ書く）
const LISTED: usize = 12;
/// 覚えておく答えの数
const REMEMBERED: usize = 64;

#[derive(Default)]
struct Memory {
    /// 書き直した後の文と、元の文（特異点の集合・名前だけの f を開いた後）
    rows: Vec<(String, String)>,
    /// 式に開いた行（開いた後の文, 行が決める名前, 式に替えた関数の名前）
    used: Vec<(String, Option<String>, Vec<String>)>,
    /// 一覧の行の全部
    lines: Vec<String>,
}

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::new(Memory::default());
    static SOLVED: RefCell<Vec<(MPoly, bool, Zeros)>> = const { RefCell::new(Vec::new()) };
}

/// 覚えている行。落とすと、[`kept`] を呼んだときの中身に戻る
pub(crate) struct Kept(Option<Memory>);

impl Drop for Kept {
    fn drop(&mut self) {
        if let Some(m) = self.0.take() {
            MEMORY.with(|x| *x.borrow_mut() = m);
        }
    }
}

/// 一覧をもう一度開く間（[`crate::complex_rows::Page::with`]）、今の一覧の行をよけておく
pub(crate) fn kept() -> Kept {
    Kept(Some(MEMORY.with(|m| std::mem::take(&mut *m.borrow_mut()))))
}

/// 一覧 `src` とこれから読む行 `rows` の、名前だけで書いた関数・特異点の集合を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    family::forget();
    let mut m = Memory { lines: src.lines().map(String::from).collect(), ..Memory::default() };
    let mut out = None;
    let sings = |t: &str| t.contains("{Sing}") || t.contains("{sing}") || t.contains("{disc}") || t.contains("{Disc}") || t.contains("@resultant(");
    let fs: Vec<Function> = functions(src.lines().chain(rows.iter().map(String::as_str))).into_iter().filter(|f| !params.contains_key(&f.name)).collect();
    let own = rows.to_vec();
    if !fs.is_empty() || src.lines().any(sings) || rows.iter().any(|r| sings(r)) {
        // 自分で決めた Sing(x)=…・Sing=… があれば、そちら。Sing(f)={(0,0)} は、関数 f の特異点についての文
        let taken = |n: &str| {
            params.contains_key(n)
                || src.lines().chain(own.iter().map(String::as_str)).any(|l| {
                    crate::parser::definition_head(l).is_some_and(|(h, args)| h == n && l.contains('=') && !args.iter().any(|a| fs.iter().any(|f| f.name == *a)))
                        || l.split_once('=').is_some_and(|(h, _)| h.trim().trim_matches(['{', '}']) == n)
                })
        };
        let mut one = |l: &str| -> Option<String> {
            // 関数の定義の行は、そのまま
            if functions(std::iter::once(l)).iter().any(|f| fs.iter().any(|g| g.name == f.name)) {
                return None;
            }
            let t = words::open(l, &fs, &taken)?;
            m.used.push((t.trim().into(), crate::generic::left_name(l), fs.iter().filter(|f| l.contains(f.name.as_str())).map(|f| f.name.clone()).collect()));
            Some(t)
        };
        let new: Vec<Option<String>> = src.lines().map(&mut one).collect();
        for r in rows.iter_mut() {
            if let Some(t) = one(r) {
                *r = t;
            }
        }
        if new.iter().any(Option::is_some) {
            out = Some(src.lines().zip(new).map(|(l, n)| n.unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n"));
        }
    }
    MEMORY.with(|x| *x.borrow_mut() = m);
    out
}

/// 書き直しが全部済んだ行 `rows` と、元の文 `given` を組にする
pub(crate) fn remember(given: &[String], rows: &[String]) {
    MEMORY.with(|m| m.borrow_mut().rows = rows.iter().zip(given).map(|(r, g)| (r.trim().to_string(), g.trim().to_string())).collect());
}

/// 特異点の説明に使う仕事の量（[`crate::effort`]）。$(x^2+y^2-1)^{128}=0$ は、展開すると 8 千項になる
const STUDY_WORK: u64 = 30_000_000;

/// 4 次元が要る誤りになる、宣言した複素数の曲線と球面の行を、立体射影の絡み目に
pub(crate) fn alone(source: &str, params: &Params, space: &crate::equation::Space) -> Option<crate::equation::Plot> {
    let given = MEMORY.with(|m| m.borrow().rows.iter().find(|(r, _)| r == source.trim()).map(|r| r.1.clone()))?;
    let (view, flat, coarse) = super::CONTEXT.with(|c| c.borrow().as_ref().map(|c| (c.view, c.flat, c.coarse)))?;
    let settings = super::settings();
    let row = Row { source, params, space, view, flat, coarse, draw: true, settings: &settings };
    around::forget();
    let found = crate::effort::portion(&[&"特異点", &source, &given, params], STUDY_WORK, || crate::expand::isolated(|| study(&row, &given)));
    let s = match crate::expand::isolated(|| around::alone(&row)) {
        Some(s) => s,
        None => match found? {
            Found::Own(s) => s,
            _ => return None,
        },
    };
    super::note_sliders(&given, params);
    Some(crate::equation::Plot::Scene(Box::new(Scene { feature: "singular", ..s })))
}

/// 書き直しの済んだ行 `source` の、画面から届いた元の文
pub(super) fn given(source: &str) -> Option<String> {
    MEMORY.with(|m| m.borrow().rows.iter().find(|(r, _)| r == source.trim()).map(|r| r.1.clone()))
}

/// 行の図に、特異点の文と点を重ねる
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    // 積分定数を決める条件を並べた行 F(0)=1, F(2)=3 は、図形の連立ではない
    if feature == "antiderivatives" {
        return (feature, shaped);
    }
    let Some(given) = MEMORY.with(|m| m.borrow().rows.iter().find(|(r, _)| r == row.source).map(|r| r.1.clone())) else { return (feature, shaped) };
    // 式に開いた関数を直したら、この行も計算し直す
    let words = crate::generic::Scan::new(&given).map_or(Vec::new(), |s| s.names());
    let used: Vec<String> = MEMORY.with(|m| m.borrow().used.iter().filter(|u| u.0 == given || u.1.as_ref().is_some_and(|h| words.contains(h))).flat_map(|u| u.2.clone()).collect());
    used.iter().for_each(|n| crate::expand::note_used(n));
    // 絵の要らない頼み・図形として使うときは、図が替わる行だけ（2D で等式が 3 本以上の行）
    let plain = !row.draw || DEPTH.with(|d| d.get()) > 0;
    if plain && !(row.flat && given.matches('=').count() > 2) || matches!(shaped, Shaped::Each(_)) {
        return (feature, shaped);
    }
    around::forget();
    let found = crate::effort::portion(&[&"特異点", &row.source, &given, row.params], STUDY_WORK, || crate::expand::isolated(|| study(row, &given)));
    if plain {
        return match found {
            Some(Found::Own(_) | Found::Fewer(..)) => merged(&given, found, feature, shaped),
            _ => (feature, shaped),
        };
    }
    let (feature, shaped) = merged(&given, found, feature, shaped);
    around::attach(row, feature, shaped)
}

/// 分かったことを、行の絵に合わせる
fn merged(given: &str, found: Option<Found>, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    let Some(found) = found else { return (feature, shaped) };
    match (found, shaped) {
        (Found::Own(s), Shaped::No) => {
            // 名前を付けた集合の行 S = {…} は、定義の行のまま
            if let Some(n) = head_of(given).0.strip_suffix('=').and_then(super::set_of_sets::name_of) {
                crate::expand::mark_def_line(&n, Some(s.kind.clone()));
            }
            ("singular", Shaped::Scene(s))
        }
        (Found::Fewer(t, s), Shaped::No) => ("singular", Shaped::Recast(t, s)),
        (Found::Fewer(_, s), shaped) => (feature, match shaped {
            Shaped::Over(o) => Shaped::Over(joined(o, s)),
            other => other,
        }),
        (Found::Own(s) | Found::Over(s), shaped) => match shaped {
            Shaped::No => ("singular", Shaped::Over(s)),
            Shaped::Over(o) => (feature, Shaped::Over(joined(o, s))),
            Shaped::Scene(o) => (feature, Shaped::Scene(joined(o, s))),
            Shaped::Recast(t, o) => (feature, Shaped::Recast(t, joined(o, s))),
            Shaped::Rewrite(t) => (feature, Shaped::Recast(t, s)),
            other => (feature, other),
        },
    }
}

/// 名前を付けた集合の行 `S=⦃…⦄` の、頭 `S=` と右辺（ほかの行は、空と全体）
fn head_of(given: &str) -> (&str, &str) {
    match given.split_once('=') {
        Some((h, b)) if b.trim_start().starts_with('⦃') && super::set_of_sets::name_of(h).is_some() => (&given[..=h.len()], b.trim()),
        _ => ("", given),
    }
}

fn joined(mut a: Scene, b: Scene) -> Scene {
    a.lines.extend(b.lines);
    a.points.extend(b.points);
    b.notes.into_iter().for_each(|n| a.note(n));
    a
}

enum Found {
    /// 今までの図に重ねる
    Over(Scene),
    /// この行の図そのもの
    Own(Scene),
    /// 同じ集合を少ない等式で書いた文を今までの道で描いて、その上に重ねる
    Fewer(String, Scene),
}

/// f と、その偏微分の全部
fn system(f: &MPoly) -> Vec<MPoly> {
    std::iter::once(f.clone()).chain((0..f.n).map(|k| zeros::partial(f, k))).collect()
}

/// 特異点の全部。表示範囲を動かすたびに同じ式を解き直さないように、少し前の答えを覚える
fn singular_zeros(f: &MPoly, real: bool) -> Zeros {
    if let Some(z) = SOLVED.with(|s| s.borrow().iter().find(|(g, r, _)| *r == real && g == f).map(|x| x.2.clone())) {
        return z;
    }
    let z = zeros::zeros(&system(f), f.n, real);
    if crate::effort::over() {
        return z;
    }
    SOLVED.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= REMEMBERED {
            s.remove(0);
        }
        s.push((f.clone(), real, z.clone()));
    });
    z
}

/// 括弧の外の「,」「∧」で分けた条件（「∨」があれば None）
fn conditions(text: &str) -> Option<Vec<String>> {
    // (f = 0, g = 0) の外の括弧（点の組 (x, y) = (0, 0) の括弧ではない）
    let mut t = text.trim();
    while t.starts_with('(') && super::set_of_sets::matching(t) == Some(t.len() - 1) {
        t = t[1..t.len() - 1].trim();
    }
    if split(t, |c| c == '∨').len() > 1 {
        return None;
    }
    let parts = split(t, |c| matches!(c, ',' | '∧'));
    if parts.len() == 1 {
        return Some(vec![parts[0].to_string()]);
    }
    Some(parts.into_iter().map(conditions).collect::<Option<Vec<_>>>()?.concat())
}

/// 等式を「左 − 右」に展開した式。`a = b = 0` は 2 つ
fn gaps_of(row: &Row, text: &str) -> Option<Vec<Expr>> {
    let sides = split(text, |c| c == '=');
    if sides.len() < 2 || text.contains(['<', '>', '≤', '≥', '≠', '∣', '⦃', '∈']) {
        return None;
    }
    // 番号つきの関数 F_10(x)・偏微分 u_(t) は展開しない。
    // 段を重ねた値は 1 度だけ計算して覚えるので、ここで先に開くと、行が使った名前が数えられなくなる
    let numbered = |t: &str| t.contains("_(") || t.match_indices('_').any(|(k, _)| t[k + 1..].trim_start_matches(|c: char| c.is_ascii_digit()).starts_with('('));
    if numbered(text) {
        return None;
    }
    let one = |t: &str| row.exprs(t).ok().and_then(|v| <[Expr; 1]>::try_from(v).ok()).map(|[e]| e);
    let each: Vec<Expr> = sides.into_iter().map(one).collect::<Option<_>>()?;
    let minus = |a: &Expr, b: &Expr| Expr::Bin(crate::parser::BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    // f = f_x = f_y = 0 は、どれも 0
    if let Some(k) = each.iter().position(|e| matches!(e, Expr::Num(_))) {
        return Some(each.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, e)| minus(e, &each[k])).collect());
    }
    Some(each.windows(2).map(|w| minus(&w[0], &w[1])).collect())
}

/// グラフの行 y = …（右辺に y が無い）。特異点が無いので、展開しない
fn graph(text: &str) -> bool {
    let sides = split(text, |c| c == '=');
    let one = |a: &str, b: &str| matches!(a, "x" | "y" | "z") && !b.contains(a) && b != "0";
    matches!(sides[..], [a, b] if one(a, b) || one(b, a))
}

fn letters(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 複素数 2 つと宣言した文字の組（$(z,w)\in\mathbb C^2$・$z,w\in\mathbb C$・$z\in\mathbb C$ の 2 行）
fn complex_pair(lines: &[String]) -> Option<[String; 2]> {
    let mut out: Vec<String> = Vec::new();
    for l in lines {
        let Some((names, field)) = l.split_once('∈') else { continue };
        let field = field.replace(' ', "");
        // 画面がまとまりを選んだときの頭は、文字に入れない
        let names = names.trim();
        let names = names.strip_prefix("@declared(").and_then(|r| r.split_once(')')).map_or(names, |r| r.1).trim();
        let inner = names.strip_prefix('(').and_then(|r| r.strip_suffix(')'));
        if !(field == "ℂ^(2)" && inner.is_some() || field == "ℂ" && inner.is_none()) {
            continue;
        }
        let list: Vec<String> = inner.unwrap_or(names).split(',').map(|n| super::unwritten(n.trim())).collect();
        if list.iter().all(|n| !n.is_empty() && n.chars().all(char::is_alphanumeric)) {
            out.extend(list.into_iter().filter(|n| !out.contains(n)).collect::<Vec<_>>());
        }
    }
    <[String; 2]>::try_from(out).ok()
}

/// 集合 `⦃(z,w)∣((z,w)∈ℂ^(2))∧(…)⦄`・`⦃(x,y)∣…⦄` の、点の文字・複素数か・条件の文
fn set_parts(text: &str) -> Option<(Vec<String>, bool, String)> {
    let (point, cond) = braced(text.trim())?.split_once('∣')?;
    let inner = point.trim().strip_prefix('(')?.strip_suffix(')')?;
    let vars: Vec<String> = split(inner, |c| c == ',').into_iter().map(super::unwritten).collect();
    let cond = bare(cond);
    let parts = split(cond, |c| c == '∧');
    let home = |t: &str| {
        let t = bare(t);
        let (p, field) = t.split_once('∈')?;
        (p.replace(' ', "") == point.replace(' ', "")).then(|| field.replace(' ', ""))
    };
    match parts.first().and_then(|p| home(p)) {
        Some(f) => {
            let complex = f == format!("ℂ^({})", vars.len());
            (complex || f == format!("ℝ^({})", vars.len())).then(|| (vars, complex, parts[1..].iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧")))
        }
        None => (!cond.contains('∈')).then(|| (vars, false, cond.to_string())),
    }
}

/// 所属を書いていない集合 `⦃(z,w)∣…⦄` の文字を複素数と読むわけ（読まないなら None）: 一覧の宣言か、
/// 文字が z, w で、どちらも絶対値の 2 乗で書いてある（実数なら z² + w² で足りる）
fn meant_complex(vars: &[String], cond: &str, lines: &[String]) -> Option<String> {
    let [a, b] = vars else { return None };
    if complex_pair(lines).is_some_and(|p| p[0] == *a && p[1] == *b) {
        return Some(format!("（{a}, {b} は、一覧の宣言のとおり複素数）"));
    }
    let text = cond.replace(' ', "");
    let spoken = lines.iter().any(|l| l.split_once('∈').is_some_and(|(h, _)| !h.contains(['∣', '⦃']) && (h.contains(a.as_str()) || h.contains(b.as_str()))));
    let sized = |v: &str| text.contains(&format!("abs({v})^(2)"));
    (a == "z" && b == "w" && !spoken && sized(a) && sized(b)).then(|| "（z, w は複素数として扱います）".into())
}

/// 名前の行 `V=⦃…⦄` なら、その右辺
fn resolved(text: &str, lines: &[String]) -> String {
    let t = bare(text);
    if let Some(n) = super::set_of_sets::name_of(t) {
        for l in lines {
            if let Some((h, b)) = l.split_once('=') {
                if super::set_of_sets::name_of(h).is_some_and(|m| m == n) && b.trim().starts_with('⦃') {
                    return b.trim().to_string();
                }
            }
        }
    }
    t.to_string()
}

fn study(row: &Row, given: &str) -> Option<Found> {
    let lines = MEMORY.with(|m| m.borrow().lines.clone());
    // 判別式・終結式
    if ["{disc}", "{Disc}", "@resultant("].iter().any(|w| given.contains(w)) {
        let notes = family::notes(&[given]);
        return (!notes.is_empty()).then(|| Found::Over(Scene { notes, ..Scene::default() }));
    }
    if !given.contains(['=', '∩']) || given.len() > 4000 {
        return None;
    }
    // 名前を付けた集合の行 S = {…} は、右辺を見る
    let (head, body) = head_of(given);
    if let Some((vars, complex, cond)) = set_parts(body) {
        if complex {
            return of_set(row, &vars, true, &cond, head);
        }
        // ∈ ℂ² を書いていない {(z,w) ∣ f = 0, |z|² + |w|² = r²}
        if let Some(why) = meant_complex(&vars, &cond, &lines) {
            if let Some(Found::Own(mut s)) = of_set(row, &vars, true, &cond, head) {
                s.kind.push_str(&why);
                return Some(Found::Own(s));
            }
        }
        around::forget();
        return of_set(row, &vars, false, &cond, head);
    }
    // V ∩ S（どちらも ℂ² の集合）
    let sides = split(body, |c| c == '∩');
    if let [a, b] = sides[..] {
        let (a, b) = (set_parts(&resolved(a, &lines))?, set_parts(&resolved(b, &lines))?);
        if a.1 && b.1 && a.0 == b.0 {
            return of_set(row, &a.0, true, &format!("({})∧({})", a.2, b.2), head);
        }
        return None;
    }
    if given.contains(['⦃', '∣', '∈', '⇒', '⇔', '∀', '∃', '⟦', '[', ';', '\'']) || given.contains("@") && !given.contains("@grad") {
        return None;
    }
    let parts = conditions(given)?;
    // 宣言した複素数の行
    if let Some(vars) = complex_pair(&lines).filter(|_| row.source != given) {
        if let [a, b] = parts.as_slice() {
            let (a, b) = (gaps_of(row, a)?, gaps_of(row, b)?);
            let ([a], [b]) = (a.as_slice(), b.as_slice()) else { return None };
            return cut(row, &[a.clone(), b.clone()], &vars);
        }
        let [one] = parts.as_slice() else { return None };
        let e = gaps_of(row, one)?;
        let [e] = e.as_slice() else { return None };
        around::remember(row, &vars, e, true, None);
        let names = vars.to_vec();
        let f = polynomial(row, e, &names)?;
        if sliding(row, e, &names) {
            return None;
        }
        return report(row, &f, &names, false, false).map(Found::Over);
    }
    let [one] = parts.as_slice() else { return singular_system(row, &parts, given) };
    if graph(one) {
        return None;
    }
    let e = gaps_of(row, one)?;
    let [e] = e.as_slice() else { return None };
    let used = letters(e);
    let names: Vec<String> = ["x", "y", "z"].iter().filter(|n| used.iter().any(|v| v == *n)).map(|n| n.to_string()).collect();
    // 1 文字だけの式 x² = 1・ほかの文字の入った式は見ない
    if names.len() < 2 || used.iter().any(|v| !names.contains(v) && !row.params.contains_key(v)) {
        return None;
    }
    if names != ["x", "y"] && names.len() < 3 {
        return None;
    }
    let f = polynomial(row, e, &names)?;
    // 定数の係数で 1 次に入る文字があれば、グラフなので特異点は無い
    if (0..f.n).any(|k| zeros::partial(&f, k).as_constant().is_some_and(|c| !c.is_zero())) {
        return None;
    }
    if let [x, y] = names.as_slice() {
        around::remember(row, &[x.clone(), y.clone()], e, false, None);
    }
    // 並べた行 f = 0 のほどき
    for l in lines.iter().map(|l| l.trim()).filter(|l| *l != given && l.contains('=') && !graph(l) && !l.contains(['∈', '⦃', ';', '\'', ','])) {
        let Some(g) = gaps_of(row, l).filter(|g| g.len() == 1 && letters(&g[0]).iter().all(|v| names.contains(v))).and_then(|g| polynomial(row, &g[0], &names)) else { continue };
        if let Some(delta) = smoothing::shift(&f, &g).filter(|d| *d != 0.0 || sliding(row, e, &names)) {
            if let Some(s) = smoothing::scene(row, &g, delta) {
                return Some(Found::Over(s));
            }
        }
    }
    if sliding(row, e, &names) {
        return None;
    }
    let mut s = report(row, &f, &names, true, false)?;
    if names.len() == 2 && !row.flat {
        // z の向きには、そのまま延びる
        if let Some(first) = s.notes.first_mut() {
            *first = format!("(x, y) 平面の曲線として見ると、{first}");
        }
    }
    Some(Found::Over(s))
}

/// 曲線と球面の行の絵: 偏角をそろえた条件なら面、f = 0 なら絡み目
fn page_or_link(row: &Row, eqs: &[Expr; 2], vars: &[String; 2]) -> Option<Scene> {
    if let Some(s) = around::page_row(row, eqs, vars) {
        return Some(s);
    }
    for (a, b) in [(0, 1), (1, 0)] {
        if let Some(r) = link::radius(&eqs[b], vars, row.params) {
            around::remember(row, vars, &eqs[a], true, Some(r));
            break;
        }
    }
    link::scene(row, eqs, vars)
}

/// 宣言した文字で書いた、曲線と球面の行
fn cut(row: &Row, eqs: &[Expr; 2], vars: &[String; 2]) -> Option<Found> {
    // ミルナーファイバーは、4 次元でもこの行の図そのもの（今までは描けなかった）
    if let Some(s) = around::page_row(row, eqs, vars) {
        around::placed(row);
        return Some(Found::Own(s));
    }
    let s = page_or_link(row, eqs, vars)?;
    // 4 次元の図では、今までの図（実の 4 つの座標）に文だけを足す
    Some(if row.space.dims < 4 { Found::Own(s) } else { Found::Over(Scene { notes: s.notes, ..Scene::default() }) })
}

/// スライダーを使う式か
fn sliding(row: &Row, e: &Expr, names: &[String]) -> bool {
    letters(e).iter().any(|v| !names.contains(v) && row.params.contains_key(v))
}

fn polynomial(row: &Row, e: &Expr, names: &[String]) -> Option<MPoly> {
    words::with_values(e, names, row.params).filter(|p| p.as_constant().is_none())
}

/// 連立の行 f = 0, f_x = 0, f_y = 0
fn singular_system(row: &Row, parts: &[String], given: &str) -> Option<Found> {
    let sys: Vec<Expr> = parts.iter().map(|p| gaps_of(row, p)).collect::<Option<Vec<_>>>()?.concat();
    let names: &[&str] = if given.contains('z') { &["x", "y", "z"] } else { &["x", "y"] };
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    let ps: Vec<MPoly> = sys.iter().map(|e| words::with_values(e, &names, row.params)).collect::<Option<_>>()?;
    // 座標の無い文 2+2=4 ∧ 1+1=3 ∧ … は、図形の連立でない
    if ps.iter().all(|p| p.as_constant().is_some()) {
        return None;
    }
    let notes = whose(&ps, names.len()).and_then(|f| report(row, &f, &names, true, true)).map(quiet);
    crowded(row, &names, &ps, notes.clone().unwrap_or_default(), None).or(notes.map(Found::Over))
}

/// 2D 表示の、2 文字の多項式の等式が 3 本以上ある行（今までの道は 2 本まで）: 有限個なら点を、無限個なら同じ集合の少ない等式を。
/// `set` は集合の行の頭（`S=` か空）。連立の行なら None
fn crowded(row: &Row, vars: &[String], ps: &[MPoly], mut s: Scene, set: Option<&str>) -> Option<Found> {
    if !row.flat || vars.len() != 2 || ps.len() < 3 {
        return None;
    }
    // 連立の中の恒等式 x+0=x は、今までの道が名前を挙げて外す
    if set.is_none() && s.notes.is_empty() && ps.iter().any(MPoly::is_zero) {
        return None;
    }
    let at: Vec<P3> = match zeros::zeros(ps, 2, true) {
        Zeros::Points(p) => {
            s.kind = match (set.is_some(), p.len()) {
                (_, 0) => "空集合".into(),
                (true, n) => format!("有限集合（{n} 個: {}）", listed(&p)),
                (false, n) => format!("連立方程式の点（{n} 個: {}）", listed(&p)),
            };
            p.iter().map(|q| row.place(&q.iter().map(|c| c.approx().0).collect::<Vec<_>>())).collect()
        }
        Zeros::Near(p) if !p.is_empty() => {
            s.kind = format!("点（近似で {} 個）", p.len());
            p.iter().map(|q| row.place(q)).collect()
        }
        Zeros::Many(eqs, _) if eqs.len() < 3 => {
            let rows = eqs.iter().map(|e| format!("{}=0", words::engine(e, vars))).collect::<Vec<_>>().join(", ");
            return Some(Found::Fewer(set.map_or(rows.clone(), |head| format!("{head}⦃({})∣{rows}⦄", vars.join(","))), s));
        }
        _ => return None,
    };
    s.point(Layer::new(Role::Main, &at));
    Some(Found::Own(s))
}

/// 点は今までの図が描くので、重ねない
fn quiet(s: Scene) -> Scene {
    Scene { notes: s.notes, ..Scene::default() }
}

/// 連立の式が、f と f の偏微分の全部（定数倍・順番は自由）なら、その f
fn whose(sys: &[MPoly], n: usize) -> Option<MPoly> {
    let same = |a: &MPoly, b: &MPoly| {
        a.t.len() == b.t.len()
            && match (a.t.iter().next_back(), b.t.iter().next_back()) {
                (Some((e, c)), Some((f, d))) => e == f && a.scale(d) == b.scale(c),
                _ => true,
            }
    };
    let f = sys.iter().max_by_key(|p| p.t.keys().map(|e| e.iter().sum::<u32>()).max().unwrap_or(0))?;
    let slopes: Vec<MPoly> = (0..n).map(|k| zeros::partial(f, k)).collect();
    let all = slopes.iter().filter(|p| !p.is_zero()).all(|p| sys.iter().any(|q| same(p, q)));
    (sys.len() > 1 && all && sys.iter().all(|q| same(q, f) || slopes.iter().any(|p| same(p, q)))).then(|| f.clone())
}

/// 集合の行
fn of_set(row: &Row, vars: &[String], complex: bool, cond: &str, head: &str) -> Option<Found> {
    let parts = conditions(cond)?;
    if complex {
        let pair = <[String; 2]>::try_from(vars.to_vec()).ok()?;
        let sys: Vec<Expr> = parts.iter().map(|p| gaps_of(row, p)).collect::<Option<Vec<_>>>()?.concat();
        if let [a, b] = sys.as_slice() {
            if let Some(s) = page_or_link(row, &[a.clone(), b.clone()], &pair) {
                around::placed(row);
                return Some(Found::Own(s));
            }
        }
        if let [e] = sys.as_slice() {
            around::remember(row, &pair, e, true, None);
        }
        let ps: Vec<MPoly> = sys.iter().map(|e| words::with_values(e, vars, row.params)).collect::<Option<_>>()?;
        if ps.len() < 2 {
            let f = ps.first().filter(|p| p.as_constant().is_none())?;
            return if sys.iter().any(|e| sliding(row, e, vars)) { None } else { report(row, f, vars, false, false).map(|s| Found::Over(quiet(s))) };
        }
        let whole = whose(&ps, vars.len());
        let mut s = match &whole {
            Some(f) => quiet(report(row, f, vars, false, true)?),
            None => Scene::default(),
        };
        // 有限個だと厳密に分かれば、近似の像でなく、点の一覧を答える
        let Zeros::Points(p) = zeros::zeros(&ps, vars.len(), false) else { return whole.map(|_| Found::Over(s)) };
        s.kind = if p.is_empty() { "空集合".into() } else { format!("有限集合（{} 個: {}）", p.len(), listed(&p)) };
        if row.space.dims >= 4 {
            let at: Vec<P3> = p.iter().map(|q| row.place(&q.iter().flat_map(|c| { let (a, b) = c.approx(); [a, b] }).collect::<Vec<_>>())).collect();
            s.point(Layer::new(Role::Main, &at));
        }
        return Some(Found::Own(s));
    }
    if !(vars == ["x", "y"] || vars == ["x", "y", "z"] || vars.len() == 2 || vars.len() == 3) {
        return None;
    }
    let sys: Vec<Expr> = parts.iter().map(|p| gaps_of(row, p)).collect::<Option<Vec<_>>>()?.concat();
    let ps: Vec<MPoly> = sys.iter().map(|e| words::with_values(e, vars, row.params)).collect::<Option<_>>()?;
    let slides = sys.iter().any(|e| sliding(row, e, vars));
    if let ([e], [x, y]) = (sys.as_slice(), vars) {
        around::remember(row, &[x.clone(), y.clone()], e, false, None);
    }
    let notes = whose(&ps, vars.len()).and_then(|f| report(row, &f, vars, true, true)).map(|mut s| {
        if slides && s.notes.len() > 1 {
            s.notes = vec![s.notes.join(" ／ ")];
        }
        quiet(s)
    });
    crowded(row, vars, &ps, notes.clone().unwrap_or_default(), Some(head)).or(notes.map(Found::Over))
}

fn listed(p: &[Vec<Cx>]) -> String {
    let mut t = p.iter().take(LISTED).map(|q| point(q)).collect::<Vec<_>>().join(", ");
    if p.len() > LISTED {
        t.push_str(&format!(", …（ほか {} 個）", p.len() - LISTED));
    }
    t
}

/// 特異点の報告。`always` でなければ、特異点が無いときは None
fn report(row: &Row, f: &MPoly, names: &[String], real: bool, always: bool) -> Option<Scene> {
    let n = f.n;
    let mut s = Scene::default();
    let what = if real { "特異点" } else { "複素数の特異点" };
    match singular_zeros(f, real) {
        Zeros::Points(p) if p.is_empty() => {
            if !always {
                return None;
            }
            s.note(format!("{what}は無い（f = 0 と偏微分 = 0 を同時に満たす{}点が無いことを、厳密に確かめました）", if real { "実数の" } else { "" }));
        }
        Zeros::Points(p) => {
            s.note(format!("{what}は {} 個: {}（厳密に解いたので、これがすべて）", p.len(), listed(&p)));
            // 実数の点だけが孤立していることもあるので、複素数でも有限個かを見る
            let isolated = !real || !matches!(singular_zeros(f, false), Zeros::Many(..));
            let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
            for at in &p {
                let Some(g) = germ::germ(&germ::moved(f, at), n, isolated) else { continue };
                let cone = shown(&g.cone, &gaps(names, at));
                let kind = kind(&g, n, real);
                match groups.iter_mut().find(|(k, _)| *k == kind) {
                    Some((_, list)) => list.push((point(at), cone)),
                    None => groups.push((kind, vec![(point(at), cone)])),
                }
            }
            for (kind, list) in groups {
                let where_ = list.iter().take(LISTED).map(|x| x.0.clone()).collect::<Vec<_>>().join(", ");
                let cones = list.iter().take(LISTED).map(|x| format!("{} = 0", x.1)).collect::<Vec<_>>().join("、");
                let rest = if list.len() > LISTED { format!(" など {} 個", list.len()) } else { String::new() };
                s.note(format!("{where_}{rest}: {kind}。接錐{}は {cones}", if list.len() > 1 { "（最低次の部分 = 0。点の順）" } else { "（最低次の部分 = 0）" }));
            }
            if real {
                marks(row, &mut s, &p.iter().map(|q| q.iter().map(|c| c.approx().0).collect()).collect::<Vec<_>>(), names);
            }
        }
        Zeros::Near(p) => {
            if p.is_empty() && !always {
                return None;
            }
            // 2 次の部分が退化する特異点が 1 つも無いか（複素数まで）
            let mut more = system(f);
            more.extend(hessian(f));
            let plain_ = more.len() > n + 1 && matches!(zeros::zeros(&more, n, false), Zeros::Points(q) if q.is_empty());
            let list: Vec<String> = p.iter().take(LISTED).map(|q| format!("({})", q.iter().map(|v| words::decimal(*v)).collect::<Vec<_>>().join(", "))).collect();
            let rest = if p.len() > LISTED { format!(", …（ほか {} 個）", p.len() - LISTED) } else { String::new() };
            s.note(format!("{what}は、近似で {} 個: {}{rest}（座標が平方根では書けないので近似の値です。有限個だということだけは厳密です）", p.len(), list.join(", ")));
            s.note(if plain_ { "どの点でも、2 次の部分の階数は変数の数と同じです（退化した特異点が無いことを、厳密に確かめました）" } else { "2 次の部分の階数と符号は、近似の座標では決められません" });
            marks(row, &mut s, &p, names);
        }
        Zeros::Many(eqs, sure) => {
            let place = eqs.iter().map(|e| format!("{} = 0", plain(e, names))).collect::<Vec<_>>().join("、");
            s.note(if sure {
                format!("{what}は孤立していません: {place} の点がすべて特異点です（個数は言えません）")
            } else {
                format!("特異点は、複素数まで広げると孤立していません（{place} の点）。実数の特異点がいくつあるかは、ここでは決められません")
            });
            if let Some(t) = lined(f, names) {
                s.note(t);
            }
        }
        Zeros::Unknown => {
            if !always {
                return None;
            }
            s.note(format!("{what}: 計算が長くなるので、決められませんでした（無いとは限りません）"));
        }
    }
    Some(s)
}

/// 座標の直線が重なって入った式（w = uz を入れた後の式 f(z, uz) など）: 直線と、残りの因子に分けた文
fn lined(f: &MPoly, names: &[String]) -> Option<String> {
    if f.n != 2 {
        return None;
    }
    let low: Vec<u32> = (0..2).map(|k| f.t.keys().map(|e| e[k]).min().unwrap_or(0)).collect();
    let rest = MPoly { n: 2, t: f.t.iter().map(|(e, c)| (e.iter().zip(&low).map(|(a, b)| a - b).collect(), c.clone())).collect_tree().into() };
    if low.iter().all(|k| *k < 2) || rest.as_constant().is_some() {
        return None;
    }
    let names: Vec<String> = names.iter().map(|n| crate::expand::screen_name(n)).collect();
    let power = |k: usize| match low[k] {
        1 => names[k].clone(),
        m => format!("{}{}", names[k], crate::rings::ring::raised(m as usize)),
    };
    let used: Vec<usize> = (0..2).filter(|k| low[*k] > 0).collect();
    let lines = used.iter().map(|k| format!("{} = 0（重複度 {}）", names[*k], low[*k])).collect::<Vec<_>>().join("、");
    let curve = words::plain(&rest, &names);
    Some(format!("因数分解すると f = {} · ({curve})。例外因子 {lines} と、残りの因子 {curve} = 0", used.iter().map(|k| power(*k)).collect::<String>()))
}

/// 2 次の偏微分の行列式
fn hessian(f: &MPoly) -> Option<MPoly> {
    let h: Vec<Vec<MPoly>> = (0..f.n).map(|i| (0..f.n).map(|j| zeros::partial(&zeros::partial(f, i), j)).collect()).collect();
    let two = |a: &MPoly, b: &MPoly, c: &MPoly, d: &MPoly| a.mul(d).ok()?.sub(&b.mul(c).ok()?).ok();
    match f.n {
        2 => two(&h[0][0], &h[0][1], &h[1][0], &h[1][1]),
        3 => {
            let m = |a: usize, b: usize| two(&h[1][a], &h[1][b], &h[2][a], &h[2][b]);
            h[0][0].mul(&m(1, 2)?).ok()?.sub(&h[0][1].mul(&m(0, 2)?).ok()?).ok()?.add(&h[0][2].mul(&m(0, 1)?).ok()?).ok()
        }
        _ => None,
    }
}

/// 特異点の印（画面に見えない座標のある 2 文字の式は、点では描けないので付けない）
fn marks(row: &Row, s: &mut Scene, p: &[Vec<f64>], names: &[String]) {
    if names.len() == 2 && !row.flat {
        return;
    }
    let at: Vec<P3> = p.iter().map(|q| row.place(q)).collect();
    s.point(Layer::new(Role::Result, &at).named("特異点"));
}

/// 型の文（階数・符号と、分かれば名前）
fn kind(g: &Germ, n: usize, real: bool) -> String {
    let (p, q) = g.signs;
    let rank = if real { format!("2 次の部分の階数 {}（正 {p}・負 {q}）", g.rank) } else { format!("2 次の部分の階数 {}", g.rank) };
    if g.order > 2 {
        let lines = (n == 2).then(|| germ::directions(&g.cone, g.order, &crate::exact::Budget::new(1_000_000))).flatten();
        let lines = lines.map_or(String::new(), |(all, own_count)| {
            let own = own_count;
            let own = if real { format!("（うち実の向き {own} 本）") } else { String::new() };
            let alone = if real && own_count == 0 { "。実の向きが無いので孤立点" } else { "" };
            format!("。違う接線は {all} 本{own}{}{alone}", if all == g.order as usize { "で、どれも重ならない" } else { "" })
        });
        return format!("{} 重点、{rank}{lines}", g.order);
    }
    let up = |k: u32| crate::rings::ring::raised(k as usize);
    let name = match (&g.chain, real) {
        (None, _) => None,
        (Some(c), false) => Some(match (c.k, n) {
            (1, 2) => "節点（zw 型。2 本の枝が違う向きで交わる）".into(),
            (2, 2) => "尖点（z² = w³ の型）".into(),
            (k, 2) => format!("z² = w{} の型", up(k + 1)),
            (k, _) => format!("A{} 型", "₀₁₂₃₄₅₆₇₈₉".chars().nth(k as usize).map_or(format!("_{k}"), String::from)),
        }),
        (Some(c), true) if n == 2 => {
            let k = c.k;
            let (p, q) = if k == 1 { (p, q) } else { (p + usize::from(c.sign > 0), q + usize::from(c.sign < 0)) };
            Some(match k {
                1 if p == 1 && q == 1 => "節点（xy 型。実の枝 2 本が違う向きで交わる）".into(),
                1 => "孤立点（近くの実の点はこの点だけ。複素数では 2 本の枝が交わる）".into(),
                2 => "尖点（y² = x³ の型）".into(),
                k if k % 2 == 0 => format!("尖り（y² = x{} の型）", up(k + 1)),
                k if p == 1 && q == 1 => format!("実の枝 2 本が接する点（y² = x{} の型）", up(k + 1)),
                k => format!("孤立点（y² = −x{} の型。近くの実の点はこの点だけ）", up(k + 1)),
            })
        }
        (Some(c), true) => match (c.k, g.rank == n) {
            (_, true) if p == n || q == n => Some("孤立点（近くの実の点はこの点だけ）".into()),
            (_, true) => Some("円錐の先（x² + y² = z² の型）".into()),
            (k, _) => Some(format!("平方を取り除くと 1 変数の {} 次の式が残る（A_{k} 型）", k + 1)),
        },
    };
    match name {
        Some(t) => format!("{t}、{rank}"),
        None => format!("{rank}で、2 次の部分は退化している"),
    }
}
