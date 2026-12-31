//! 数の集合を伸ばしてずらした集合（文書 27 の NQ5）: 2ℤ・3ℤ+1・aℕ は数直線の等間隔の点、ℤ+iℤ・ℤ+τℤ・(1,0)ℤ+(1/2,√3/2)ℤ は平面の格子、
//! ℤ+√2ℤ は数直線に詰まった集合。その定義 `A=2ℤ`・所属 `4∈A`・演算 `2ℤ∩3ℤ` も。
//!
//! - 書き方の読みは [`parse`]: 「係数 · 集合 · ベクトル」の和と、ずれ。値は [`solve`] で厳密値にする
//! - 演算・所属・条件の中では、`2ℤ` を条件で書いた集合 `⦃k∣((k-(0))/(2))∈ℤ⦄` に書き直す（[`opened`]）。演算の行は `lines/steps.rs` がこの形を見て整数の計算で描き、
//!   ほかの行（`x-y∈2ℤ`）は今までの道が読む。数だけの所属 `10^(20)+1∈2ℤ` は、厳密値で決める（[`decided`]）
//! - どれも前は誤りだった書き方なので、行の印（`line`）によらず描く
//! - ⚙: `q`（詰まる集合の係数の上限・ℚ の分母の上限）・`closure`（閉包を重ねる）
//! - テストは `core/tests/number_sets.rs`

use std::rc::Rc;

use super::grow::{self, Grown};
use super::{part, pixel, reaches, Reach, CLOUD, CROWDED, NAMES};
use crate::exact::term::{add, mul, sub, Term};
use crate::parser::Tok;
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::views::lines::steps;
use crate::views::quotient::dense::{self, near, shown, vanishes, Line, Plane};
use crate::views::{split_outside, unwritten, Claim, Claims, Known, Row, Settings, Shaped};

/// 集合の文字
const SETS: [char; 3] = ['ℤ', 'ℕ', 'ℚ'];
/// 集合の演算
const OPERATIONS: [char; 5] = ['∩', '∪', '∖', '△', 'ᶜ'];

// ---------------------------------------------------------------------------
// 書き方を読む（値は求めない）
// ---------------------------------------------------------------------------

/// 伸ばした集合 1 つ: 係数の文の積 · 集合の文 · 後ろのベクトル（`ℤ(1,0)`）か、添えた数（`ℤ[√2]`）
#[derive(Debug, Clone, PartialEq)]
struct Piece {
    fronts: Vec<String>,
    set: String,
    back: Option<String>,
    with: Option<String>,
}

/// 伸ばした集合の和と、ずれ（係数の文の積の和）
#[derive(Debug, Clone, PartialEq, Default)]
struct Sum {
    pieces: Vec<Piece>,
    shifts: Vec<Vec<String>>,
}

fn closing(chars: &[char], open: usize) -> Option<usize> {
    super::super::matching(chars, open)
}

/// いちばん外の + と − で分けた項（符号つき）
pub(super) fn terms(text: &str) -> Option<Vec<(bool, String)>> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let (mut depth, mut now, mut minus) = (0i32, String::new(), false);
    for c in text.chars() {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            '+' | '-' | '−' | '⊕' if depth == 0 => {
                let head = now.trim();
                if head.is_empty() {
                    // 頭の符号
                    minus ^= matches!(c, '-' | '−');
                    now.clear();
                    continue;
                }
                if !head.ends_with(['*', '/', '^', '·']) {
                    out.push((minus, head.to_string()));
                    (now, minus) = (String::new(), matches!(c, '-' | '−'));
                    continue;
                }
            }
            _ => {}
        }
        now.push(c);
    }
    let last = now.trim();
    if depth != 0 || last.is_empty() {
        return None;
    }
    out.push((minus, last.to_string()));
    Some(out)
}

/// 伸ばした集合の和として読む（集合が 1 つも無い・ほかの書き方なら `None`）
fn parse(text: &str) -> Option<Sum> {
    if !text.contains(SETS) || text.contains(['ℝ', 'ℂ', '⦃', '∣', '∈', '×', '∪', '∖', '△', '=', '<', '>', '≤', '≥', '∧', '∨', ';', '⟨']) {
        return None;
    }
    let mut out = Sum::default();
    sum(text, &[], &mut out)?;
    (!out.pieces.is_empty()).then_some(out)
}

fn sum(text: &str, fronts: &[String], out: &mut Sum) -> Option<()> {
    for (minus, t) in terms(text)? {
        let mut fronts = fronts.to_vec();
        if minus {
            fronts.push("-1".into());
        }
        term(&t, fronts, out)?;
    }
    Some(())
}

fn term(text: &str, mut fronts: Vec<String>, out: &mut Sum) -> Option<()> {
    let chars: Vec<char> = text.chars().collect();
    // 集合の文字か、集合の入った括弧の、始まり・終わり・1 つの集合か
    let mut spot: Option<(usize, usize, bool)> = None;
    let mut k = 0;
    while k < chars.len() {
        let end = match chars[k] {
            c if SETS.contains(&c) => k,
            '(' | '[' => closing(&chars, k)?,
            _ => {
                k += 1;
                continue;
            }
        };
        let inside = &chars[k..=end];
        if inside.iter().any(|c| SETS.contains(c)) {
            let whole: String = inside.iter().collect();
            let one = part(&whole).is_some_and(|p| SETS.contains(&p.letter));
            if spot.replace((k, end, one)).is_some() || (!one && chars[k] != '(') {
                return None;
            }
        }
        k = end + 1;
    }
    let Some((from, to, one)) = spot else {
        readable(text)?;
        fronts.push(text.into());
        out.shifts.push(fronts);
        return Some(());
    };
    let of = |c: &[char]| c.iter().collect::<String>().trim().trim_matches(['*', '·']).trim().to_string();
    let (front, back) = (of(&chars[..from]), of(&chars[to + 1..]));
    if !front.is_empty() {
        readable(&front)?;
        // f(ℤ) は像で、f 倍ではない
        let last = crate::parser::tokenize(&front).ok()?.into_iter().rfind(|t| t.tok != Tok::Eof);
        if chars[from] == '(' && matches!(last.map(|t| t.tok), Some(Tok::Var(v)) if crate::expand::function_sides(&v).is_some()) {
            return None;
        }
        fronts.push(front);
    }
    if !one {
        return if back.is_empty() { sum(&chars[from + 1..to].iter().collect::<String>(), &fronts, out) } else { None };
    }
    let set: String = chars[from..=to].iter().collect();
    // ℚ(√2) は体の拡大で、√2 倍ではない
    if set == "ℚ" && super::extensions::is_field(&format!("ℚ{back}")) {
        return None;
    }
    // ℤ[√2]
    let with = back.strip_prefix("@gauss(").and_then(|b| b.strip_suffix(')')).map(str::to_string);
    if let Some(w) = &with {
        readable(w)?;
        if set != "ℤ" {
            return None;
        }
    } else if !back.is_empty() {
        readable(&back)?;
    }
    out.pieces.push(Piece { fronts, set, back: Some(back).filter(|b| with.is_none() && !b.is_empty()), with });
    Some(())
}

/// 式として読める、割り算の記号が外に無い文か（1/2ℤ・ℤ/2 は、どちらの読みか決まらないので読まない）
fn readable(text: &str) -> Option<()> {
    if text.starts_with(['^', '/']) || split_outside(text, '/')?.len() > 1 {
        return None;
    }
    crate::parser::parse_with(text, &crate::expand::names()).ok().map(|_| ())
}

impl Sum {
    fn texts(&self) -> impl Iterator<Item = &String> {
        self.pieces.iter().flat_map(|p| p.fronts.iter().chain(&p.back).chain(&p.with)).chain(self.shifts.iter().flatten())
    }

    /// 値の文に出る名前
    fn names(&self) -> Vec<String> {
        self.texts().filter_map(|t| crate::parser::tokenize(t).ok()).flatten().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect()
    }

    /// 座標の文字が入っていないか（`ℤ+x` は数の集合ではない）
    fn constant(&self, params: &crate::eval::Params) -> bool {
        !self.names().iter().any(|v| !params.contains_key(v) && (crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v)))
    }
}

// ---------------------------------------------------------------------------
// 値を求める
// ---------------------------------------------------------------------------

type Point = [Term; 2];

/// 値を求めた和
struct Solved {
    /// 生成元と、ずれ（数直線なら 2 つ目の成分は 0。複素数は実部と虚部）
    gens: Vec<Point>,
    at: Point,
    /// 集合が 1 つなら、その文（ℤ・ℕ・ℤ と区間・ℚ）。2 つ以上は全部 ℤ
    set: String,
    plane: bool,
    complex: bool,
    /// 小数で代えた数がある
    rough: bool,
}

fn product(row: &Row, texts: &[&String], rough: &mut bool) -> Result<Vec<(Term, Term)>, String> {
    let mut acc = vec![(Term::one(), Term::zero())];
    for t in texts {
        let (v, r) = dense::read_values(row, t, "集合に掛ける数・足す数")?;
        *rough |= r;
        if acc.len() > 1 && v.len() > 1 {
            return Err("ベクトルどうしは掛けられません。(1, 0)ℤ+(0, 1)ℤ のように、ベクトルは 1 つずつにしてください".into());
        }
        let times = |a: &(Term, Term), b: &(Term, Term)| {
            let m = |x: &Term, y: &Term| mul(vec![x.clone(), y.clone()]);
            (sub(m(&a.0, &b.0), m(&a.1, &b.1)), add(vec![m(&a.0, &b.1), m(&a.1, &b.0)]))
        };
        acc = if v.len() > 1 { v.iter().map(|b| times(&acc[0], b)).collect() } else { acc.iter().map(|a| times(a, &v[0])).collect() };
    }
    Ok(acc)
}

fn solve(row: &Row, s: &Sum) -> Result<Solved, String> {
    let mut rough = false;
    let mut gens = Vec::new();
    for p in &s.pieces {
        let texts: Vec<&String> = p.fronts.iter().chain(&p.back).collect();
        gens.push(product(row, &texts, &mut rough)?);
        if let Some(w) = &p.with {
            gens.push(product(row, &p.fronts.iter().chain([w]).collect::<Vec<_>>(), &mut rough)?);
        }
    }
    let shifts = s.shifts.iter().map(|t| product(row, &t.iter().collect::<Vec<_>>(), &mut rough)).collect::<Result<Vec<_>, _>>()?;
    let size = gens[0].len();
    if gens.iter().chain(&shifts).any(|v| v.len() != size) {
        return Err("足している集合・数の成分の数が違います。ベクトルの格子は (1, 0)ℤ+(0, 1)ℤ のように、すべてを成分の数が同じベクトルにしてください".into());
    }
    if size > 2 {
        return Err(format!("{size} 成分のベクトルの格子は、まだ描けません（平面の格子は (1, 0)ℤ+(0, 1)ℤ のように書きます）"));
    }
    if size == 2 && gens.iter().chain(&shifts).flatten().any(|z| !vanishes(&z.1)) {
        return Err("ベクトルの成分は、実数にしてください".into());
    }
    let complex = size == 1 && gens.iter().chain(&shifts).any(|v| !vanishes(&v[0].1));
    let point = |v: Vec<(Term, Term)>| match <[_; 2]>::try_from(v) {
        Ok([x, y]) => [x.0, y.0],
        Err(mut v) => <[Term; 2]>::from(v.remove(0)),
    };
    let zero = [Term::zero(), Term::zero()];
    let at = shifts.into_iter().map(point).fold(zero, |a, b| [add(vec![a[0].clone(), b[0].clone()]), add(vec![a[1].clone(), b[1].clone()])]);
    let gens: Vec<Point> = gens.into_iter().map(point).collect();
    let set = s.pieces[0].set.clone();
    if gens.len() > 1 && s.pieces.iter().any(|p| p.set != "ℤ") {
        return Err("足し合わせられるのは、ℤ を伸ばした集合だけです（ℕ・ℚ などは、1 つだけを伸ばしてずらせます）".into());
    }
    Ok(Solved { gens, at, set, plane: size == 2 || complex, complex, rough })
}

/// 複素平面の格子 $\mathbb Z[i]$・$\mathbb Z+\omega\mathbb Z+c$ の基底 2 本とずれの、(実部, 虚部) の式の文。平面の格子でなければ None
pub(crate) fn plane_lattice(text: &str, params: &crate::eval::Params) -> Option<[[String; 2]; 3]> {
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    let row = blank(params, &space, &settings);
    let s = parse(text).filter(|s| s.constant(params))?;
    let v = solve(&row, &s).ok().filter(|v| v.complex && v.set == "ℤ")?;
    let gens: Vec<Point> = v.gens.into_iter().filter(|g| !(vanishes(&g[0]) && vanishes(&g[1]))).collect();
    if gens.is_empty() {
        return None;
    }
    let Plane::Lattice(a, b) = dense::plane(&gens).ok()? else { return None };
    let shown = |p: &Point| [0, 1].map(|k| if vanishes(&p[k]) { "0".to_string() } else { crate::exact::latex::to_engine(&p[k]) });
    Some([shown(&a), shown(&b), shown(&v.at)])
}

/// 数直線の上の形
fn on_line(v: &Solved) -> Line {
    let list: Vec<Term> = v.gens.iter().map(|g| g[0].clone()).collect();
    match dense::reduce(&list) {
        // 小数で代えた数の比は、有理数かどうか分からない
        Line::Step(_) | Line::Dense(_) if v.rough && list.len() > 1 => Line::Unknown(list),
        // 1 つだけなら、書いた向き（−2ℕ）のまま
        Line::Step(_) if list.len() == 1 => Line::Step(list[0].clone()),
        l => l,
    }
}

// ---------------------------------------------------------------------------
// 条件で書いた集合に書き直す
// ---------------------------------------------------------------------------

/// 値の無い所（定義を読むとき）で使う行
pub(super) fn blank<'a>(params: &'a crate::eval::Params, space: &'a crate::equation::Space, settings: &'a Settings) -> Row<'a> {
    Row { source: "", params, space, view: [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], flat: true, coarse: false, draw: false, settings }
}

/// 伸ばした集合を、条件で書いた集合に。使ったスライダーの名前は、文の中に残す（0 倍して足す。値が変わったら計算し直すため）
fn builder(row: &Row, s: &Sum) -> Result<String, String> {
    let names = s.names();
    let joined = |t: &[&String]| t.iter().map(|t| format!("({t})")).collect::<Vec<_>>().join("*");
    let var = ["k", "m", "n", "p", "q", "s", "j", "l", "b", "c"].into_iter().find(|v| !names.iter().any(|n| n == v) && !row.params.contains_key(*v)).unwrap_or("k");
    let line = |a: &str, b: &str, set: &str| format!("⦃{var}∣((({var}-({b}))/({a}))∈{set})⦄");
    let v = match solve(row, s) {
        Ok(v) => v,
        // ほかの行で決める数（定義を読むときは、まだ分からない）
        Err(e) => {
            let [Piece { fronts, set, back, with: None }] = s.pieces.as_slice() else { return Err(e) };
            let a: Vec<&String> = fronts.iter().chain(back).collect();
            let b: Vec<String> = s.shifts.iter().map(|t| joined(&t.iter().collect::<Vec<_>>())).collect();
            return Ok(line(&joined(&a), &if b.is_empty() { "0".into() } else { b.join("+") }, set));
        }
    };
    let used: String = names.iter().filter(|n| row.params.contains_key(*n)).map(|n| format!("+0*{}", crate::views::written(n))).collect();
    let text = |t: &Term| crate::exact::latex::to_engine(t);
    if v.set == "ℚ" {
        return Err("ℚ を伸ばしてずらした集合は、∈・∩・∪ などではまだ使えません".into());
    }
    if v.plane {
        let list: Vec<Point> = v.gens.into_iter().filter(|g| !(vanishes(&g[0]) && vanishes(&g[1]))).collect();
        return match list.is_empty() || v.set != "ℤ" || v.rough {
            false => match dense::plane(&list)? {
                Plane::Lattice(a, b) => Ok(format!("⦃(x,y)∣{}∧(0*x{used}=0)⦄", dense::lattice_condition(&a, &b, &v.at)).replace("∧(0*x=0)", "")),
                _ => Err("平面の 1 方向だけに並ぶ点・詰まる集合は、∈・∩・∪ などではまだ使えません".into()),
            },
            true => Err("この平面の集合は、∈・∩・∪ などではまだ使えません".into()),
        };
    }
    match on_line(&v) {
        Line::Zero => Ok(format!("⦃{}{used}⦄", text(&v.at[0]))),
        Line::Step(a) => Ok(line(&(text(&a) + &used), &text(&v.at[0]), &v.set)),
        Line::Dense(_) => Err("数直線に詰まっている集合（ℤ+√2ℤ など）は、∩・∪・∖ ではまだ使えません".into()),
        Line::Unknown(_) => Err("間隔の比が有理数かどうかを、式の形からは判定できません".into()),
    }
}

/// 集合の文を分ける字（いちばん外で）
pub(super) fn separates(c: char) -> bool {
    "∈∉∋∩∪∖△ᶜ∁∧∨¬⇒⇐⇔,;:=≠<>≤≥∣⊂⊆⊊⊃⊇⊋⊄⊈×".contains(c)
}

/// 文の中の伸ばした集合 `2ℤ` を、条件で書いた集合に書き直した文（無ければ `None`。今までに読めた文は変えない）
fn opened(row: &Row, text: &str) -> Result<Option<String>, String> {
    if !text.contains(SETS) {
        return Ok(None);
    }
    let mut found = false;
    let out = open(row, &text.chars().collect::<Vec<_>>(), &mut found)?;
    Ok(found.then_some(out))
}

fn open(row: &Row, chars: &[char], found: &mut bool) -> Result<String, String> {
    let mut out = String::new();
    let mut from = 0;
    let mut k = 0;
    while k <= chars.len() {
        if k < chars.len() {
            match chars[k] {
                '(' | '[' | '⦃' | '⟦' => {
                    if let Some(end) = closing(chars, k) {
                        k = end + 1;
                        continue;
                    }
                }
                c if !separates(c) => {
                    k += 1;
                    continue;
                }
                _ => {}
            }
        }
        out.push_str(&piece(row, &chars[from..k.min(chars.len())], found)?);
        out.extend(chars.get(k));
        k += 1;
        from = k;
    }
    Ok(out)
}

/// 区切りの間の文 1 つ
fn piece(row: &Row, chars: &[char], found: &mut bool) -> Result<String, String> {
    let text: String = chars.iter().collect();
    if !text.contains(SETS) || part(text.trim()).is_some() {
        return Ok(text);
    }
    if let Some(s) = parse(&text).filter(|s| s.constant(row.params)) {
        *found = true;
        // 括弧だけのもの (ℤ) はそのまま
        if s.shifts.is_empty() && matches!(s.pieces.as_slice(), [Piece { fronts, back: None, with: None, .. }] if fronts.is_empty()) {
            *found = false;
            return Ok(text);
        }
        return builder(row, &s);
    }
    // 商 ℝ/(ℤ+√2ℤ) の割る側は、商の行（quotient.rs）が読む
    if split_outside(&text, '/').is_none_or(|p| p.len() > 1) {
        return Ok(text);
    }
    // 2ℤ²（`2(ℤ×ℤ)`）は 2ℤ×2ℤ
    if let Some((front, set)) = ["ℤ", "ℕ"].iter().find_map(|s| Some((text.trim().strip_suffix(&format!("({s}×{s})"))?, *s))) {
        if let Some(s) = parse(&format!("{front}{set}")).filter(|s| s.constant(row.params) && !front.trim().is_empty()) {
            *found = true;
            let one = builder(row, &s)?;
            return Ok(format!("({one}×{one})"));
        }
    }
    // 括弧の中へ
    let mut out = String::new();
    let mut k = 0;
    while k < chars.len() {
        let end = if matches!(chars[k], '(' | '[' | '⦃' | '⟦') { closing(chars, k) } else { None };
        match end {
            Some(end) => {
                out.push(chars[k]);
                out.push_str(&open(row, &chars[k + 1..end], found)?);
                out.push(chars[end]);
                k = end + 1;
            }
            None => {
                out.push(chars[k]);
                k += 1;
            }
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// 定義と名前
// ---------------------------------------------------------------------------

/// 引き受けた和の形の定義の、右辺の文（`B=A+1` は、名前を開いた (2ℤ)+1）
struct Held(String);

/// 定義の行 `A=2ℤ+1`・`B=2ℤ∩3ℤ` の名前と右辺
fn definition(text: &str) -> Option<(String, &str)> {
    let (left, right) = text.split_once('=')?;
    let name = crate::expand::set_def_name(left);
    (!name.is_empty() && !left.contains(SETS) && name.chars().all(char::is_alphanumeric) && crate::expand::definable(&name)).then(|| (name, right.trim()))
}

/// 伸ばした集合の名前を、その中身に開いた文（`A+1` → `(2ℤ)+1`）。そういう名前が無ければ `None`
fn unfolded(text: &str, body: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let bytes: Vec<usize> = text.char_indices().map(|(b, _)| b).chain([text.len()]).collect();
    let toks = crate::parser::tokenize(text).ok()?;
    let (mut out, mut last, mut found) = (String::new(), 0, false);
    for (k, t) in toks.iter().enumerate() {
        let Tok::Var(n) = &t.tok else { continue };
        let Some(b) = body(n) else { continue };
        let (from, to) = (*bytes.get(t.pos)?, *bytes.get(toks.get(k + 1)?.pos)?);
        out.push_str(&text[last..from]);
        out.push_str(&format!("({b})"));
        last = from + text[from..to].trim_end().len();
        found = true;
    }
    out.push_str(&text[last..]);
    found.then_some(out)
}

/// 引き受けた定義の右辺（和の形のものだけ）
fn body(c: &Claim) -> Option<String> {
    c.data.as_ref()?.downcast_ref::<Held>().map(|h| h.0.clone())
}

/// 名前つきの伸ばした集合 `A=2ℤ`・`B=2ℤ∩3ℤ` を引き受ける
pub(super) fn claim(line: &str, known: &Known) -> Option<Claim> {
    let named = |n: &str| if known.params.contains_key(n) { None } else { known.claims.get(n).and_then(body) };
    let uses = !known.claims.is_empty() && line.split_once('=').is_some_and(|p| mentions(p.1, known.claims, known.params));
    if !line.contains(SETS) && !uses {
        return None;
    }
    let (name, right) = definition(line)?;
    if known.params.contains_key(&name) || split_outside(right, '=')?.len() > 1 {
        return None;
    }
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    let row = blank(known.params, &space, &settings);
    let left = line.split_once('=')?.0;
    // 名前を開いて読めるのは、A+1・2A のような和だけ（A∩3ℤ の A は、集合の名前のまま）
    let whole = unfolded(right, &named).unwrap_or_else(|| right.into());
    let mut c = Claim::new("数の集合", line, &[&name]);
    if let Some(s) = parse(&whole).filter(|s| s.constant(known.params)) {
        let plain = s.shifts.is_empty() && matches!(s.pieces.as_slice(), [Piece { fronts, back: None, with: None, .. }] if fronts.is_empty());
        if plain && whole == right {
            return None;
        }
        c.instead = builder(&row, &s).ok().map(|t| format!("{left}={t}"));
        c.data = Some(Rc::new(Held(whole)));
        return Some(c);
    }
    let t = match opened(&row, right).ok()? {
        Some(t) => t,
        None if uses && right.contains(OPERATIONS) => right.to_string(),
        None => return None,
    };
    if t.contains(['∣']) && right.contains('∣') {
        c.instead = Some(format!("{left}={t}"));
        return Some(c);
    }
    // 演算: 新しい行の集合の定義（lines.rs）と同じ
    let set = crate::views::lines::claim(&format!("{left}=({t})"), known)?;
    Some(Claim { line: line.into(), label: set.label, ..set })
}

/// 文の中の伸ばした集合 `4ℤ` を、条件で書いた集合に書き直した文（無いか、読めなければ None）
pub(crate) fn opened_sets(text: &str, params: &crate::eval::Params) -> Option<String> {
    if !text.contains(SETS) {
        return None;
    }
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    opened(&blank(params, &space, &settings), text).ok().flatten()
}

/// 関係の定義の行 `x ∼ y ⇔ x-y ∈ 3ℤ`・伸ばした集合を動く和の定義 `f(n)=@sumset(z; z∈ℤ @gauss(i) , abs(z)<=n) 1` の中の集合を、条件で書いた集合に
/// （[`crate::expand::Defs::parse`] から。文書 30 の NX3・文書 44）
pub(crate) fn relations(lines: Vec<String>, params: &crate::eval::Params) -> Vec<String> {
    let wanted = |l: &str| (l.contains('⇔') || l.contains("@sumset(") || l.contains("@prodset(")) && l.contains(SETS);
    if !lines.iter().any(|l| wanted(l)) {
        return lines;
    }
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    let row = blank(params, &space, &settings);
    lines.into_iter().map(|l| if wanted(&l) { opened(&row, &l).ok().flatten().unwrap_or(l) } else { l }).collect()
}

/// 名前 `n` の和の文（`A=2ℤ` の 2ℤ、`B=A+1` の (2ℤ)+1）
fn named(row: &Row, n: &str) -> Option<String> {
    if row.params.contains_key(n) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let c = defs.views.get(n)?;
    let text = body(c)?;
    row.claim(n);
    Some(text)
}

/// 文が、伸ばした集合か、それを使って定義した名前を使うか（演算の行を、印が無くても新しい読みで描く）
fn mentions(text: &str, claims: &Claims, params: &crate::eval::Params) -> bool {
    // 全部の行で呼ばれるので、数の集合がどこにも無ければ早く返す
    if !text.contains(SETS) && !claims.iter().any(|c| c.line.contains(SETS)) {
        return false;
    }
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    let row = blank(params, &space, &settings);
    // 名前は 1 回ずつだけたどる
    let mut seen: Vec<String> = Vec::new();
    let mut rest = vec![text];
    while let Some(text) = rest.pop() {
        if text.contains(SETS) && !matches!(opened(&row, text), Ok(None)) {
            return true;
        }
        for t in crate::parser::tokenize(text).unwrap_or_default() {
            let Tok::Var(n) = t.tok else { continue };
            if params.contains_key(&n) || seen.contains(&n) {
                continue;
            }
            rest.extend(claims.get(&n).and_then(|c| c.line.split_once('=')).map(|p| p.1));
            seen.push(n);
        }
    }
    false
}

/// 伸ばした集合の演算の定義 `B=2ℤ∩3ℤ`・`C=A∩B` の名前か
pub(in crate::views) fn defines(name: &str) -> bool {
    let defs = crate::expand::current_defs();
    let line = defs.views.get(name).and_then(|c| c.line.split_once('='));
    line.is_some_and(|p| mentions(p.1, &defs.views, &crate::eval::Params::new()))
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 伸ばした集合の行・その定義の行・名前だけの行・それを使う行
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let defs = crate::expand::current_defs();
    let uses = !defs.views.is_empty() && mentions(text.split_once('=').map_or(text, |p| p.1), &defs.views, row.params);
    if !text.contains(SETS) && !uses {
        return Ok(Shaped::No);
    }
    let (name, right) = match definition(text) {
        Some((n, r)) if split_outside(r, '=').is_some_and(|p| p.len() == 1) => (Some(n), r),
        _ => (None, text),
    };
    let whole = if uses { unfolded(right, &|n| named(row, n)) } else { None };
    let whole = whole.as_deref().unwrap_or(right);
    if let Some(s) = parse(whole).filter(|s| s.constant(row.params)) {
        // 名前だけの行の種類は、定義の右辺
        let label = if unwritten(right) == right && whole != right { whole.strip_prefix('(').and_then(|w| w.strip_suffix(')')).unwrap_or(whole) } else { right };
        let s = scene(row, &s, &dense::readable(label))?;
        if let Some(n) = name {
            crate::expand::mark_def_line(&n, Some(s.kind.clone()));
        }
        return Ok(Shaped::Scene(s));
    }
    if let Some(yes) = decided(row, text)? {
        // 正しい・正しくない主張の行（今までの道の文のまま）
        return Ok(Shaped::Rewrite(if yes { "0∈ℤ" } else { "((1)/(2))∈ℤ" }.into()));
    }
    // 補集合 (2ℤ)^c は、集合の肩の c
    let Some(t) = opened(row, text)?.map(|t| t.replace("⦄)^(c)", "⦄)ᶜ")) else {
        // 名前だけの演算 A∩B（A=2ℤ, B=3ℤ）
        let mine = right.contains(OPERATIONS) && mentions(right, &defs.views, row.params);
        return if mine { crate::views::lines::read_row(row, true) } else { Ok(Shaped::No) };
    };
    let source = Row { source: &t, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
    Ok(match crate::views::lines::read_row(&source, true)? {
        Shaped::No => Shaped::Rewrite(t),
        s => s,
    })
}

/// 数だけの所属 `4∈2ℤ`・`7∉A`・`6∈2ℤ∩3ℤ` の真偽（ほかの行・決められないときは `None`。今までの道が小数で調べる）
fn decided(row: &Row, text: &str) -> Result<Option<bool>, String> {
    let (left, right, yes) = match (split_outside(text, '∈').as_deref(), split_outside(text, '∉').as_deref()) {
        (Some([a, b]), Some([_])) => (a.text.clone(), b.text.clone(), true),
        (Some([_]), Some([a, b])) => (a.text.clone(), b.text.clone(), false),
        _ => return Ok(None),
    };
    // 条件の一部（4 ∈ 2ℤ ∧ …）は、今までの道で
    let outer = |t: &str| "∧∨¬⇒⇐⇔=≠<>≤≥,;".chars().any(|c| split_outside(t, c).is_none_or(|p| p.len() != 1));
    if outer(&right) || "∧∨¬⇒⇐⇔=≠<>≤≥;".chars().any(|c| split_outside(&left, c).is_none_or(|p| p.len() != 1)) || left.contains(SETS) {
        return Ok(None);
    }
    let whole = unfolded(&right, &|n| named(row, n)).unwrap_or_else(|| right.clone());
    // 伸ばしていない ℚ・ℤ などは、超越数の定理も知っている所属の判定（belongs.rs）が決める
    if whole.trim_matches(['(', ')', ' ']).chars().count() == 1 {
        return Ok(None);
    }
    let sum = parse(&whole).filter(|s| s.constant(row.params));
    let set = if sum.is_none() { opened(row, &right)? } else { None };
    if sum.is_none() && set.is_none() {
        return Ok(None);
    }
    let Ok((p, false)) = dense::read_values(row, &left, "∈ の左の数") else { return Ok(None) };
    let real = |p: &[(Term, Term)]| matches!(p, [(_, im)] if vanishes(im)).then(|| p[0].0.clone());
    let Some(s) = sum else {
        return Ok(real(&p).and_then(|x| steps::holds(row, set.as_deref()?, &x)).map(|v| v == yes));
    };
    let v = solve(row, &s)?;
    let d: Point = match p.as_slice() {
        [z] if v.complex || !v.plane => [z.0.clone(), z.1.clone()],
        [x, y] if v.plane && !v.complex => [x.0.clone(), y.0.clone()],
        _ => return Err(format!("∈ の左の点の成分の数が、右の集合 {} の点と違います", dense::readable(&right))),
    };
    let d: Point = [sub(d[0].clone(), v.at[0].clone()), sub(d[1].clone(), v.at[1].clone())];
    if v.rough {
        return Ok(None);
    }
    let undecided = || format!("{} が {} に入るかは、式の形からは判定できません", dense::readable(&left), dense::readable(&right));
    let gens: Vec<Point> = v.gens.iter().filter(|g| !(vanishes(&g[0]) && vanishes(&g[1]))).cloned().collect();
    let nothing = vanishes(&d[0]) && vanishes(&d[1]);
    let inside = if gens.is_empty() {
        nothing
    } else if v.plane {
        match dense::plane(&gens)? {
            Plane::Lattice(a, b) => dense::on_lattice(&[a, b], &d),
            Plane::Row(a, Line::Step(c)) if v.set == "ℤ" => dense::on_lattice(&[[mul(vec![a[0].clone(), c.clone()]), mul(vec![a[1].clone(), c])]], &d),
            _ => return Err(undecided()),
        }
    } else if !vanishes(&d[1]) {
        false
    } else {
        match (on_line(&v), v.set.as_str()) {
            (Line::Dense(g) | Line::Unknown(g), _) => dense::member(&g, &d[0]).ok_or_else(undecided)?.is_some(),
            (_, "ℚ") => dense::ratio(&crate::exact::term::div(d[0].clone(), gens[0][0].clone())).ok_or_else(undecided)?.is_some(),
            _ => match real(&p).and_then(|x| steps::holds(row, &builder(row, &s).ok()?, &x)) {
                Some(v) => v,
                None => return Ok(None),
            },
        }
    };
    Ok(Some(inside == yes))
}

/// 和の文の集合の絵（`extensions.rs` から。名前は `label`）
pub(super) fn drawn(row: &Row, label: &str) -> Result<Scene, String> {
    let sum = parse(row.source).ok_or_else(|| format!("{label} は、まだ描けません"))?;
    scene(row, &sum, label)
}

/// 2 次の数 1 つを添加した環の定義 `A=ℤ[√2]`（この読みの和で足りるもの）か
pub(super) fn simple(line: &str) -> bool {
    let params = crate::eval::Params::new();
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    line.split_once('=').and_then(|p| parse(p.1.trim())).is_some_and(|s| solve(&blank(&params, &space, &settings), &s).is_ok_and(|v| v.plane))
}

/// 伸ばした集合の絵
fn scene(row: &Row, sum: &Sum, label: &str) -> Result<Scene, String> {
    let v = solve(row, sum)?;
    if v.plane {
        return plane(row, &v, label);
    }
    let (a, b) = (on_line(&v), &v.at[0]);
    let step = |a: &Term| if near(a) < 0.0 { crate::exact::term::neg(a.clone()) } else { a.clone() };
    let mut s = match &a {
        Line::Zero => steps::scene(row, &Term::zero(), b, "ℤ", format!("{label}（点 {} だけ。伸ばす数が 0）", shown(b)))?,
        Line::Step(a) if v.set == "ℚ" => return Ok(crowded(row, &v, label, &Line::Step(a.clone()))),
        Line::Step(a) => steps::scene(row, a, b, &v.set, format!("{label}（間隔 {} の点。x 軸の上）", shown(&step(a))))?,
        l => return Ok(crowded(row, &v, label, l)),
    };
    if v.set == "ℕ" && row.draw {
        s.note("ℕ は 1 から（0 も入れるなら ℕ₀）");
    }
    Ok(s)
}

/// 数直線に詰まった集合（ℤ+√2ℤ・ℚ+√2）: ℚ の行と同じく、後ろに閉包の線、手前に係数（分母）の小さい点
fn crowded(row: &Row, v: &Solved, label: &str, line: &Line) -> Scene {
    let sure = !matches!(line, Line::Unknown(_));
    let mut s = Scene::new(format!("{label}（{}）", if sure { "数直線の上で稠密" } else { "数直線に詰まっているかは判定できません" }));
    if !row.draw {
        return s;
    }
    let slice = |k: usize| matches!(reaches(row)[k], Reach::Slice(c) if c != 0.0);
    if slice(1) || slice(2) {
        s.note("2D 表示の切り口には、この集合の点がありません");
        return s;
    }
    let (px, at) = (pixel(row), near(&v.at[0]));
    let (lo, hi) = match reaches(row)[0] {
        Reach::Range(lo, hi) => (lo, hi),
        Reach::Slice(c) => (c, c),
    };
    let q = row.settings.number("q", 0.0);
    let upto = (q >= 1.0).then_some(q as i64);
    let enough = ((hi - lo) / (5.0 * px)).clamp(24.0, 400.0) as usize;
    let (unit, (n, points)) = match line {
        Line::Dense(g) | Line::Unknown(g) => {
            let gens: Vec<[f64; 2]> = g.iter().map(|g| [near(g), 0.0]).collect();
            let (n, p) = dense::combinations([at, 0.0], &gens, [(lo, hi), (0.0, 0.0)], px, upto, enough);
            ("係数の大きさ", (n, p.into_iter().map(|(k, p)| (k, p[0])).collect::<Vec<_>>()))
        }
        _ => ("分母", dense::rational_coset(at, near(&v.gens[0][0]), (lo, hi), px, upto, enough)),
    };
    if sure && row.settings.on("closure", true) {
        let ends: Vec<P3> = [lo, hi].iter().map(|x| row.place(&[*x, 0.0, 0.0])).collect();
        s.line(Layer::new(Role::Faint, &ends).named("閉包"));
    }
    s.note(if sure { "どんな区間にも、この集合の点が入っています（稠密）" } else { "生成元の比が有理数かどうかを、式の形からは決められません。比が有理数なら等間隔の点、有理数でなければどんな区間にも点があります" });
    s.note(format!("描いたのは、{unit} {n} までの {} 個", points.len()));
    let points = points.into_iter().map(|(k, x)| (k, row.place(&[x, 0.0, 0.0]))).collect();
    grow::finish(&mut s, vec![Grown { layer: Layer { name: format!("{unit} {n} まで"), ..Default::default() }, points }], n, unit, true);
    s
}

/// 平面の点の列・格子
fn plane(row: &Row, v: &Solved, label: &str) -> Result<Scene, String> {
    if v.set != "ℤ" {
        return Err(format!("平面に並べられるのは、ℤ を伸ばした集合だけです（{} は数直線の上で使ってください）", dense::readable(&v.set)));
    }
    let gens: Vec<Point> = v.gens.iter().filter(|g| !(vanishes(&g[0]) && vanishes(&g[1]))).cloned().collect();
    let floats = |p: &Point| [near(&p[0]), near(&p[1])];
    let at = floats(&v.at);
    let shape = if gens.is_empty() { None } else { Some(dense::plane(&gens)?) };
    // 小数で代えた数の比からは、詰まっているかを決めない
    let shape = match shape {
        Some(Plane::Row(..) | Plane::Lattice(..)) if v.rough && gens.len() > 1 && !matches!(shape, Some(Plane::Lattice(..)) if gens.len() == 2) => Some(Plane::Crowded(gens.clone(), false)),
        s => s,
    };
    let (kind, basis, many): (String, Vec<[f64; 2]>, Option<(Vec<[f64; 2]>, bool)>) = match shape {
        None => (format!("{label}（1 つの点。伸ばす数が 0）"), Vec::new(), None),
        Some(Plane::Lattice(a, b)) => {
            let (a, b) = (floats(&a), floats(&b));
            let area = (a[0] * b[1] - a[1] * b[0]).abs();
            (format!("{label}（平面の格子。基本の平行四辺形の面積 {}）", super::super::table::number_text(area)), vec![a, b], None)
        }
        Some(Plane::Row(a, Line::Step(c))) => {
            let a = floats(&[mul(vec![a[0].clone(), c.clone()]), mul(vec![a[1].clone(), c])]);
            (format!("{label}（1 つの直線の上の、間隔 {} の点）", super::super::table::number_text(a[0].hypot(a[1]))), vec![a], None)
        }
        Some(Plane::Row(a, Line::Dense(c))) => {
            let a = floats(&a);
            (format!("{label}（1 つの直線の上で稠密）"), Vec::new(), Some((c.iter().map(|c| [near(c) * a[0], near(c) * a[1]]).collect(), true)))
        }
        Some(Plane::Row(..)) => (format!("{label}（詰まっているかは判定できません）"), Vec::new(), Some((gens.iter().map(floats).collect(), false))),
        Some(Plane::Crowded(g, sure)) => {
            let kind = if sure { "離れた点の格子ではありません" } else { "格子になるかは判定できません" };
            (format!("{label}（{kind}）"), Vec::new(), Some((g.iter().map(floats).collect(), sure)))
        }
    };
    let mut s = Scene::new(kind);
    if !row.draw {
        return Ok(s);
    }
    if v.complex {
        s.note("x 軸が実部、y 軸が虚部");
    }
    let px = pixel(row);
    let r = reaches(row);
    if let Some(Reach::Slice(c)) = r.get(2).filter(|r| matches!(r, Reach::Slice(c) if *c != 0.0)) {
        s.note(format!("2D 表示の切り口 {} = {} には、この集合の点がありません", NAMES[2], super::super::table::number_text(*c)));
        return Ok(s);
    }
    let cut = |p: &[f64; 2]| (0..2).all(|k| !matches!(r[k], Reach::Slice(c) if c != p[k]));
    if let Some((gens, sure)) = many {
        let range = [0, 1].map(|k| if let Reach::Range(lo, hi) = r[k] { (lo, hi) } else { (row.view[2 * k], row.view[2 * k + 1]) });
        let q = row.settings.number("q", 0.0);
        let (n, points) = dense::combinations(at, &gens, range, px, (q >= 1.0).then_some(q as i64), 600);
        if sure {
            s.note("生成元が多いので、どこまで近い所にも、ほかの点があります（ある向きに詰まっています）");
        }
        s.note(format!("描いたのは、係数の大きさ {n} までの {} 個", points.len()));
        let points = points.into_iter().filter(|p| cut(&p.1)).map(|(k, p)| (k, row.place(&[p[0], p[1], 0.0]))).collect();
        grow::finish(&mut s, vec![Grown { layer: Layer { name: format!("係数の大きさ {n} まで"), ..Default::default() }, points }], n, "係数の大きさ", true);
        return Ok(s);
    }
    let (points, gap) = if basis.is_empty() { (Some(vec![at]), f64::INFINITY) } else { dense::lattice_points(row, &basis, at) };
    let Some(points) = points else {
        let w = &row.view;
        let corners = [[0, 2], [1, 2], [1, 3], [0, 2], [1, 3], [0, 3]].map(|[a, b]| row.place(&[w[a], w[b], 0.0]));
        s.fill(Layer::new(Role::Aux, &corners));
        s.note("間隔が画面より細かいので、1 つずつ描く代わりに塗りつぶしました（拡大すると分かれます）");
        return Ok(s);
    };
    let mut at: Vec<P3> = points.iter().filter(|p| cut(p)).map(|p| row.place(&[p[0], p[1], 0.0])).collect();
    if at.is_empty() {
        s.note("表示範囲には、この集合の点がありません");
    } else if gap <= CROWDED * px {
        at.resize(at.len().max(CLOUD), BREAK);
        s.point(Layer::new(Role::Main, &at));
    } else {
        at.chunks(CLOUD - 1).for_each(|p| {
            s.point(Layer::new(Role::Main, p));
        });
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_of_sets_are_read() {
        let read = |t: &str| parse(t).map(|s| (s.pieces.len(), s.shifts.len()));
        for (t, want) in [("2ℤ", (1, 0)), ("ℤ+iℤ", (2, 0)), ("1+3ℤ", (1, 1)), ("2(3ℤ+1)", (1, 1)), ("ℤ @gauss(i)", (1, 0)), ("2(ℤ∩[0,∞))+1", (1, 1)), ("(1,0)ℤ+(0,1)ℤ", (2, 0)), ("-2ℕ", (1, 0))] {
            assert_eq!(read(t), Some(want), "{t}");
        }
        for t in ["ℤ/2ℤ", "ℤ/2", "1/2ℤ", "ℤ^(2)", "ℤ×ℤ", "2ℤ∩3ℤ", "ℝ/ℤ", "2ℝ", "ℤ 2ℤ", "sin(ℤ)", "x+1", ""] {
            assert_eq!(read(t), None, "{t}");
        }
    }

    #[test]
    fn rows_without_scaled_sets_are_left_alone() {
        let (params, space, settings) = (crate::eval::Params::new(), crate::equation::Space::standard(), Settings::default());
        let row = blank(&params, &space, &settings);
        for t in ["ℤ∩[0,3]", "(ℤ∩[0,∞))", "⦃t+1∣t∈ℤ⦄", "x∈ℤ", "ℤ×ℤ", "(ℤ)", "@bigcup(n,ℤ,A)", "ℝ/2ℤ", "[0]_(ℝ/ℤ)", "ℤ∖⦃0⦄"] {
            assert_eq!(opened(&row, t).unwrap(), None, "{t}");
        }
        assert_eq!(opened(&row, "2ℤ∩3ℤ").unwrap().unwrap(), "⦃k∣(((k-(0))/(2))∈ℤ)⦄∩⦃k∣(((k-(0))/(3))∈ℤ)⦄");
    }
}
