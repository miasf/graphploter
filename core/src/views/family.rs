//! 番号で並べる族（文書 25 の 2.14・FV21）: `{(… k … t …) | 0 ≤ t ≤ 1, k ∈ {0,…,12}}` の曲線・点・面を、番号ごとに 1 つずつ描く。
//!
//! - **受ける行**: 集合 `⦃点∣条件⦄`（前に `⋃_{k=0}^{n}` が付いてもよい）・その定義の行 `A=⦃…⦄`・名前だけの行 `A` で、条件が
//!   「有限の番号 1 つか 2 つ」と「両端が数の媒介変数 0〜2 個」だけのもの（[`analyze`]）。番号は、有限の並び・ℤ と両端・ℕ（1 から）と上の端
//! - **受けない行**（[`Shaped::No`] で今までの道へ）: 番号の無い像集合・領域 `(x, y)`・番号で変わる範囲・ほかの条件（`gcd(p, q) = 1`）・
//!   終わりの無い番号・整数の範囲の番号 1 つだけの点の列（[`is_sequence`]。前からちょうどの点）・要素を全部調べる有限集合 `(a, b)`（[`crate::relation::finite`]）・数直線の集合・座標系を選んだ行
//! - `⋃` の中の点が番号を使うのに上の形でない行は、番号の条件を中に入れた 1 つの集合に書き直して今までの道へ渡す（[`Shaped::Rewrite`]。
//!   今までの道は点の中の番号を展開しないので、そのままでは誤りになる）
//! - 番号 1 つずつの ▶ は [`Part::Shown`]（頂点の範囲）、かたまり（`Layer::pieces`）と札「k = 3」も番号ごと
//! - ⚙ `color`: 番号で色分け（12 個までは番号ごとの色、多ければ順の色の帯）
//! - テストは `core/tests/view_family.rs`

mod orbit;

use super::{Row, Shaped};
use crate::eval::{Program, ProgramSet};
use crate::expand::Def;
use crate::parser::{Chain, Constant, Expr, Formula, Rel, SetE};
use crate::scene::{Frames, Layer, Palette, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::timing::{self, Resumed};

/// 番号ごとの色を使う数の上限（多いと見分けられないので、順の色の帯にする）
const CLASS_COLORS: usize = 12;
/// ▶ のコマの数の目安（多ければ何個かずつ増やす。描く数は減らさない）
const FRAMES: usize = 2000;
/// 点をまとめて計算する数
const BLOCK: u64 = 4096;

/// 番号の条件のある集合の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(scene) = orbit::command(row)? {
        return Ok(Shaped::Scene(scene));
    }
    let Some(line) = read(row) else { return Ok(Shaped::No) };
    // 座標系を選んだ行・複素数の座標は、今までの道だけが描ける
    let space = row.space;
    if space.coord_names.is_some() || space.complex_coords || space.surface.is_some() {
        return Ok(Shaped::No);
    }
    // 前からの道に任せる（⋃ の中が点 1 つなら、集合の形に開いて）
    let usual = || {
        // ⋃ の中の点が番号を使う行は、番号の条件を中に入れた 1 つの集合として描く（今までの道は、点の中の番号を展開しない）
        let open = line.defines.is_none() && row.source.starts_with("@bigcup") && (!row.source.contains('∣') || line.union.iter().any(|v| line.point.uses_var(v)));
        Ok(opened(row.source).filter(|_| open).map_or(Shaped::No, Shaped::Rewrite))
    };
    let Some(family) = analyze(&line, row)? else { return usual() };
    // 座標の入った漸化式の項（分岐図）は、項の式を作らずに、数で進める
    if let Some(scene) = orbit::scene(&line, &family, row)? {
        return Ok(Shaped::Scene(scene));
    }
    // 終わりの無い番号は、分岐図だけ（ほかは今までの道）
    // 行列の累乗 {Aⁿv ∣ n ∈ ℕ} のように、番号の式として開けない点は、番号を 1 つずつ入れて初めの分を並べる（文書 33）
    let endless = family.indices.iter().any(|i| i.endless);
    if endless && !(family.indices.len() == 1 && family.params.is_empty() && row.expanded(&line.point).is_err()) {
        return usual();
    }
    if endless {
        let i = &family.indices[0];
        crate::expand::add_note(&format!("{} は限りなく続くので、初めの {} 個を描いています", i.name, i.values.len()));
    }
    let Some(member) = Member::new(&line.point, &family, row)? else { return Ok(Shaped::No) };
    if is_sequence(&line, &family, &member, row) {
        return Ok(Shaped::No);
    }
    let total = family.total();
    let kind = match family.params.len() {
        0 => format!("点の族（{} 個）", timing::count_text(total as f64)),
        1 => format!("曲線の族（{} 本）", timing::count_text(total as f64)),
        _ => format!("曲面の族（{} 枚）", timing::count_text(total as f64)),
    };
    if let Some(name) = &line.defines {
        crate::expand::mark_def_line(name, Some(kind.clone()));
    }
    let mut scene = Scene::new(kind);
    if !row.draw {
        return Ok(Shaped::Scene(scene));
    }
    let work = compute(&family, &member, row)?;
    draw(&mut scene, &family, work, row)?;
    Ok(Shaped::Scene(scene))
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 集合の行を、点・条件の並びに分けたもの
struct Line {
    /// 定義の行 `A = …` の名前
    defines: Option<String>,
    point: Expr,
    /// 「かつ」で分けた条件（⋃ の下の条件も）
    conds: Vec<Formula>,
    /// ⋃ の添字
    union: Vec<String>,
    /// i が番号か（今までの道は虚数単位と読む）
    index_i: bool,
}

/// 集合 1 つの行なら読む（全部の行で呼ばれるので、文字の並びを見て早く返す）
fn read(row: &Row) -> Option<Line> {
    let text = row.source;
    // 点 1 つの和集合 ⋃_k {(k, k²)} は、集合の括弧の無い `@bigcup(…) ((k,k^(2)))` で届く
    if text.starts_with("@bigcup") && !text.contains('∣') && text.ends_with(')') {
        return read_set(&opened(text)?, None);
    }
    let start = match (text.find('⦃'), text.find("@bigcup")) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) => a,
        // 名前だけの行 `A`
        _ => {
            let name = super::unwritten(text);
            if text.len() > 40 || text.contains(['=', '(', '<', '>', ' ']) || !crate::expand::is_set_name(&name) {
                return None;
            }
            let defs = crate::expand::current_defs();
            let Some(Def::Set(SetE::Builder { point, cond })) = defs.get(&name) else { return None };
            crate::expand::note_used(&name);
            return Some(Line::of(None, point.clone(), cond, Vec::new(), Vec::new()));
        }
    };
    if !text.contains('∣') || !text.ends_with('⦄') {
        return None;
    }
    let head = text[..start].trim();
    let defines = match head.strip_suffix('=') {
        Some(name) => {
            let name = super::unwritten(name);
            // まだ定義の表に無い名前は、この行が決める（漸化式の項を使う集合は、描く前に表に入らないことがある）
            let fresh = || crate::expand::definable(&name) && name.starts_with(char::is_alphabetic) && !row.params.contains_key(&name);
            match crate::expand::current_defs().get(&name) {
                Some(Def::Set(_)) => {}
                None if fresh() => {}
                _ => return None,
            }
            Some(name)
        }
        None if head.is_empty() => None,
        None => return None,
    };
    read_set(&text[start..], defines)
}

/// 集合の文 `⦃点∣条件⦄`（前に ⋃ が付いてもよい）
fn read_set(text: &str, defines: Option<String>) -> Option<Line> {
    let mut formula = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
    let (mut union, mut outer) = (Vec::new(), Vec::new());
    while let Formula::Big { or: true, vars, cond, body } = formula {
        let vars = match vars {
            Expr::Tuple(items) => items,
            v => vec![v],
        };
        for v in vars {
            let Expr::Var(v) = v else { return None };
            // 同じ名前の ⋃ が重なっていれば、どちらの番号か分からない
            if union.contains(&v) {
                return None;
            }
            union.push(v);
        }
        if matches!(*cond, Formula::True) {
            return None;
        }
        outer.push(*cond);
        formula = *body;
    }
    let Formula::Set(SetE::Builder { point, cond }) = formula else { return None };
    Some(Line::of(defines, point, &cond, outer, union))
}

impl Line {
    fn of(defines: Option<String>, mut point: Expr, cond: &Formula, outer: Vec<Formula>, union: Vec<String>) -> Line {
        let mut conds = Vec::new();
        outer.iter().chain([cond]).for_each(|c| crate::relation::conjuncts(c, &mut conds));
        // 番号の i（`i ∈ {0, …, 3}`）は、字句では虚数単位なので、この集合の中では変数にする（Σ の添字の i と同じ）
        let is_i = |e: &Expr| matches!(e, Expr::Const(Constant::I));
        // 条件が宣言した i は、字句の段でもう名前になっている（`bound.rs` の `letters`）
        let named = |e: &Expr| is_i(e) || matches!(e, Expr::Var(v) if v == "i");
        let index_i = conds.iter().any(|c| match c {
            Formula::In(Expr::Tuple(v), _) => v.iter().any(named),
            Formula::In(e, _) => named(e),
            _ => false,
        });
        if index_i {
            let to_var = |e: &Expr| is_i(e).then(|| Expr::Var("i".into()));
            point = point.rewrite(&to_var);
            conds = conds.iter().map(|c| c.rewrite_exprs(&to_var)).collect();
        }
        Line { defines, point, conds, union, index_i }
    }
}

/// 名前 1 つの範囲
#[derive(Default, Clone)]
struct Domain {
    name: String,
    integer: bool,
    list: Option<Vec<f64>>,
    /// 端（値, 含まないか）
    lo: Option<(f64, bool)>,
    hi: Option<(f64, bool)>,
}

impl Domain {
    fn below(&mut self, v: f64, open: bool) {
        if self.hi.is_none_or(|(h, o)| v < h || (v == h && open && !o)) {
            self.hi = Some((v, open));
        }
    }

    fn above(&mut self, v: f64, open: bool) {
        if self.lo.is_none_or(|(l, o)| v > l || (v == l && open && !o)) {
            self.lo = Some((v, open));
        }
    }

    /// 範囲を書いた文（「1 ≤ t ≤ 0」）
    fn text(&self) -> String {
        let end = |v: Option<(f64, bool)>, first: bool| match v {
            None => String::new(),
            Some((v, open)) if first => format!("{} {} ", number(v), if open { "<" } else { "≤" }),
            Some((v, open)) => format!(" {} {}", if open { "<" } else { "≤" }, number(v)),
        };
        format!("{}{}{}", end(self.lo, true), self.name, end(self.hi, false))
    }
}

fn number(v: f64) -> String {
    format!("{v}").replace('-', "−")
}

/// 番号の値の並び（長い範囲を配列にしない）
enum Values {
    List(Vec<f64>),
    Range(f64, u64),
}

impl Values {
    fn len(&self) -> u64 {
        match self {
            Values::List(v) => v.len() as u64,
            Values::Range(_, n) => *n,
        }
    }

    fn at(&self, k: u64) -> f64 {
        match self {
            Values::List(v) => v[k as usize],
            Values::Range(from, _) => from + k as f64,
        }
    }
}

struct Index {
    name: String,
    values: Values,
    /// 上の端が無い番号（`values` は、初めの分だけ）
    endless: bool,
}

struct Param {
    name: String,
    lo: f64,
    hi: f64,
    /// 端を含まない範囲の文（「0 < t」）
    open: bool,
}

/// 番号 1〜2 個と媒介変数 0〜2 個
struct Family {
    indices: Vec<Index>,
    params: Vec<Param>,
}

impl Family {
    fn total(&self) -> u64 {
        self.indices.iter().fold(1u64, |n, i| n.saturating_mul(i.values.len()))
    }

    /// k 番目（0 から）の番号の値。2 つのときは、1 つ目を決めて 2 つ目を先に動かす
    fn at(&self, k: u64) -> [f64; 2] {
        match self.indices.as_slice() {
            [a] => [a.values.at(k), 0.0],
            [a, b, ..] => [a.values.at(k / b.values.len()), b.values.at(k % b.values.len())],
            [] => [0.0; 2],
        }
    }

    /// 「k = 3」「(j, k) = (1, 2)」
    fn tag(&self, k: u64) -> String {
        let v = self.at(k);
        match self.indices.as_slice() {
            [a, b] => format!("({}, {}) = ({}, {})", a.name, b.name, number(v[0]), number(v[1])),
            [a, ..] => format!("{} = {}", a.name, number(v[0])),
            [] => String::new(),
        }
    }
}

/// 整数の範囲の番号 1 つだけの点の列 `(1/n, 0), n ∈ ℕ, n ≤ 50` か。今までの道（`set_image.rs` の点の列）がちょうどの点を描き、
/// 集積点・「項の数」もあるので任せる。今までの道が読めない・読み違えるもの（⋃ つき・番号の i・同じ名前のスライダー・複素数の式・行列の累乗）は族で描く
fn is_sequence(line: &Line, f: &Family, m: &Member, row: &Row) -> bool {
    let [index] = f.indices.as_slice() else { return false };
    f.params.is_empty()
        && matches!(index.values, Values::Range(..))
        && matches!(m, Member::All(_))
        && !row.source.starts_with("@bigcup")
        && !line.index_i
        && !row.params.contains_key(&index.name)
        && row.expanded(&line.point).is_ok_and(|v| v.len() >= 2)
}

/// 条件を番号と媒介変数に分ける。族の形でなければ `None`、族の形で範囲が空なら誤り
fn analyze(line: &Line, row: &Row) -> Result<Option<Family>, String> {
    // 座標の組 (x, y) は領域・曲線の条件（今までの道）
    if let Expr::Tuple(items) = &line.point {
        let coords = &row.space.shown();
        if items.iter().all(|e| matches!(e, Expr::Var(v) if crate::equation::coord_index(v).is_some() || coords.contains(v))) {
            return Ok(None);
        }
    }
    let Some(doms) = domains(line, row) else { return Ok(None) };
    let mut used = Vec::new();
    line.point.collect_vars(&mut used);
    // 決めていない文字があれば、今までの道の誤り（スライダーを足すボタンつき）
    let defs = crate::expand::current_defs();
    let known = |n: &String| doms.iter().any(|d| d.name == *n) || row.params.contains_key(n) || defs.get(n).is_some() || defs.seq(n).is_some() || crate::expand::is_set_name(n);
    if !used.iter().all(known) {
        return Ok(None);
    }
    let (indices, params): (Vec<&Domain>, Vec<&Domain>) = doms.iter().partition(|d| d.integer || d.list.is_some());
    // 使わない番号は、同じ図を何度も描くだけ（今までの道）
    if !(1..=2).contains(&indices.len()) || !indices.iter().all(|d| used.contains(&d.name)) {
        return Ok(None);
    }
    if params.iter().any(|d| d.lo.is_none() || d.hi.is_none()) || params.iter().filter(|d| used.contains(&d.name)).count() > 2 {
        return Ok(None);
    }
    if indices.iter().any(|d| d.list.is_none() && (d.lo.is_none() || d.hi.is_none() && indices.len() > 1)) {
        return Ok(None);
    }
    // 要素を全部調べる有限集合（表・矢印図・判定のある道）は、もう点がちょうど
    if !line.index_i && crate::relation::finite::members(&line.point, &Formula::And(line.conds.clone()), row.params).is_some() {
        return Ok(None);
    }
    let mut out = Family { indices: Vec::new(), params: Vec::new() };
    for d in indices {
        let endless = d.list.is_none() && d.hi.is_none();
        let values = if endless { Domain { hi: d.lo.map(|(a, _)| (a.floor() + orbit::SAMPLES as f64, true)), ..d.clone() }.values() } else { d.values() };
        if values.len() == 0 {
            return Err(format!("番号 {} の範囲が空です（{}に当てはまる番号がありません）。範囲の端を直してください", d.name, if d.list.is_some() { "条件".into() } else { format!("{} ", d.text()) }));
        }
        out.indices.push(Index { name: d.name.clone(), values, endless });
    }
    for d in params {
        let (Some((lo, a)), Some((hi, b))) = (d.lo, d.hi) else { return Ok(None) };
        if lo > hi || (lo == hi && (a || b)) {
            return Err(format!("{} の範囲が空です（{}）。下の端を上の端より小さくしてください", d.name, d.text()));
        }
        if used.contains(&d.name) {
            out.params.push(Param { name: d.name.clone(), lo, hi, open: a || b });
        }
    }
    Ok(Some(out))
}

impl Domain {
    /// 番号の値（両端が分かっているとき）
    fn values(&self) -> Values {
        let near = |v: f64, e: f64| (v - e).abs() <= 1e-9 * e.abs().max(1.0);
        let inside = |v: f64| {
            self.lo.is_none_or(|(l, open)| if near(v, l) { !open } else { v > l }) && self.hi.is_none_or(|(h, open)| if near(v, h) { !open } else { v < h })
        };
        let whole = |v: f64| !self.integer || v == v.round();
        match (&self.list, self.lo, self.hi) {
            (Some(list), _, _) => {
                let mut out: Vec<f64> = Vec::new();
                list.iter().filter(|v| inside(**v) && whole(**v)).for_each(|v| {
                    if !out.contains(v) {
                        out.push(*v);
                    }
                });
                Values::List(out)
            }
            (None, Some((lo, _)), Some((hi, _))) => {
                // 端の計算の誤差（3 · 0.1 / 0.1）で、端の整数を落とさない
                let (mut a, mut b) = ((lo - 1e-9 * lo.abs().max(1.0)).ceil(), (hi + 1e-9 * hi.abs().max(1.0)).floor());
                if !inside(a) {
                    a += 1.0;
                }
                if !inside(b) {
                    b -= 1.0;
                }
                Values::Range(a, if b >= a { (b - a) as u64 + 1 } else { 0 })
            }
            _ => Values::List(Vec::new()),
        }
    }
}

/// 名前ごとの範囲（出てきた順）。名前 1 つの範囲でない条件が 1 つでもあれば `None`
fn domains(line: &Line, row: &Row) -> Option<Vec<Domain>> {
    let mut doms: Vec<Domain> = line.union.iter().map(|v| Domain { name: v.clone(), integer: true, ..Default::default() }).collect();
    // 束縛する名前: ⋃ の添字・∈ の左・不等式の連鎖の内側・決めていない文字
    for c in &line.conds {
        let mut names = Vec::new();
        match c {
            Formula::In(Expr::Tuple(items), _) => items.iter().for_each(|e| e.collect_vars(&mut names)),
            Formula::In(e, _) => e.collect_vars(&mut names),
            Formula::Chain(c) => {
                for (k, e) in c.exprs.iter().enumerate() {
                    if let Expr::Var(v) = e {
                        if (k > 0 && k + 1 < c.exprs.len()) || !row.params.contains_key(v) {
                            names.push(v.clone());
                        }
                    }
                }
            }
            _ => return None,
        }
        for n in names {
            if !doms.iter().any(|d| d.name == n) {
                doms.push(Domain { name: n, ..Default::default() });
            }
        }
    }
    for c in &line.conds {
        match c {
            Formula::In(p, set) => within(p, set, &mut doms, line, row)?,
            Formula::Chain(c) => bounds(c, &mut doms, row)?,
            _ => return None,
        }
    }
    Some(doms)
}

/// 所属の条件 `k ∈ {0, 1, 2}`・`t ∈ [0, 1]`・`(j, k) ∈ A × B`
fn within(p: &Expr, set: &SetE, doms: &mut Vec<Domain>, line: &Line, row: &Row) -> Option<()> {
    if let SetE::Named(name) = set {
        let set = crate::expand::set_def(name)?;
        return if matches!(set, SetE::Named(_)) { None } else { within(p, &set, doms, line, row) };
    }
    if let (Expr::Tuple(items), SetE::Product(sets)) = (p, set) {
        if items.len() != sets.len() {
            return None;
        }
        return items.iter().zip(sets).try_for_each(|(p, s)| within(p, s, doms, line, row));
    }
    let Expr::Var(name) = p else { return None };
    match set {
        SetE::Finite(items) => {
            let mut values = items.iter().map(|e| constant(e, doms, row)).collect::<Option<Vec<f64>>>()?;
            let d = doms.iter_mut().find(|d| d.name == *name)?;
            if let Some(old) = &d.list {
                values.retain(|v| old.contains(v));
            }
            d.list = Some(values);
            // ⋃_{k ∈ {0.5, 1}} の番号は、並べた値のまま（整数だけにしない）
            if line.union.contains(name) {
                d.integer = false;
            }
        }
        SetE::Numbers(c) => {
            let d = doms.iter_mut().find(|d| d.name == *name)?;
            match c {
                'ℤ' => d.integer = true,
                // このソフトの ℕ は 1 から（logic.rs）
                'ℕ' => {
                    d.integer = true;
                    d.above(1.0, false);
                }
                'ℝ' => {}
                _ => return None,
            }
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let (lo, hi) = (constant(lo, doms, row)?, constant(hi, doms, row)?);
            let d = doms.iter_mut().find(|d| d.name == *name)?;
            d.above(lo, *lo_open);
            d.below(hi, *hi_open);
        }
        _ => return None,
    }
    Some(())
}

/// 不等式の連鎖 `0 ≤ t ≤ 1`・`k ≤ n`（隣どうしの片方が名前、もう片方が数）
fn bounds(c: &Chain, doms: &mut [Domain], row: &Row) -> Option<()> {
    for (pair, rel) in c.exprs.windows(2).zip(&c.rels) {
        let open = matches!(rel, Rel::Lt | Rel::Gt);
        let up = match rel {
            Rel::Lt | Rel::Le => true,
            Rel::Gt | Rel::Ge => false,
            Rel::Eq => return None,
        };
        let bound = |e: &Expr| if let Expr::Var(v) = e { doms.iter().position(|d| d.name == *v) } else { None };
        // 名前が左（t ≤ 1）なら上の端、右（0 ≤ t）なら下の端
        let (at, other, upper) = match (bound(&pair[0]), bound(&pair[1])) {
            (Some(k), None) => (k, &pair[1], up),
            (None, Some(k)) => (k, &pair[0], !up),
            _ => return None,
        };
        let v = constant(other, doms, row)?;
        if upper {
            doms[at].below(v, open);
        } else {
            doms[at].above(v, open);
        }
    }
    Some(())
}

/// 数とスライダーだけの式の値（番号・媒介変数を使う式は `None`）
fn constant(e: &Expr, doms: &[Domain], row: &Row) -> Option<f64> {
    if doms.iter().any(|d| e.uses_var(&d.name)) {
        return None;
    }
    let exprs = row.expanded(e).ok()?;
    let [e] = exprs.as_slice() else { return None };
    let p = row.compile(e, &[]).ok()?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Some(crate::eval::as_real(out[0])).filter(|v| v.is_finite())
}

/// ⋃ の番号の条件を中に入れた 1 つの集合の文: `⋃_{k=0}^{4} {(t, k t) | 0 ≤ t ≤ k}` → `{(t, k t) | 0 ≤ t ≤ k, 0 ≤ k ≤ 4, k ∈ ℤ}`、
/// `⋃_{k=0}^{4} ((k, k²))` → `{(k, k²) | 0 ≤ k ≤ 4, k ∈ ℤ}`
fn opened(text: &str) -> Option<String> {
    let mut rest = text;
    let mut added: Vec<String> = Vec::new();
    while let Some(after) = rest.trim_start().strip_prefix("@bigcup") {
        let head = close_first(after)?;
        let (var, cond) = head.strip_prefix('(')?.strip_suffix(')')?.split_once(';')?;
        let (var, cond) = (var.trim(), cond.trim());
        if cond.is_empty() {
            return None;
        }
        added.push(cond.into());
        // 並べた値 `k ∈ {…}` でなければ、番号は整数
        if !cond.contains(&format!("{var}∈")) {
            added.push(format!("{var}∈ℤ"));
        }
        rest = &after[head.len()..];
    }
    let added = added.join(",");
    match rest.trim().strip_suffix('⦄') {
        Some(set) => Some(format!("{set},{added}⦄")),
        None => Some(format!("⦃{}∣{added}⦄", rest.trim().strip_prefix('(')?.strip_suffix(')')?)),
    }
}

/// 文の頭の括弧 `(…)` の中身（括弧つき）
fn close_first(text: &str) -> Option<&str> {
    let mut depth = 0;
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[..k + c.len_utf8()]);
                }
            }
            _ => {}
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 1 つずつの点・曲線・面
// ---------------------------------------------------------------------------

/// 点の式。番号の値を入れて計算する
enum Member {
    /// 番号も変数にした 1 つの命令（変数は番号・媒介変数の順）
    All(ProgramSet),
    /// 番号に数を入れてから展開しないと読めない式（行列の累乗 $A^k$）と、面。番号ごとに式を作る
    Each(Expr),
}

impl Member {
    /// 式を確かめて作る。族として描けない要素（数直線の集合など）なら `None`
    fn new(point: &Expr, f: &Family, row: &Row) -> Result<Option<Member>, String> {
        // 定義と同じ名前の番号・媒介変数は、展開で定義に置き換わらないように別の名前にする
        let defs = crate::expand::current_defs();
        let point = point.substitute(&|v| (f.names().any(|n| n == v) && defs.get(v).is_some()).then(|| Expr::Var(format!(" {v}"))));
        let vars: Vec<String> = f.names().map(|n| if defs.get(n).is_some() { format!(" {n}") } else { n.to_string() }).collect();
        let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
        // 面は、番号ごとに今までの面の道で作る
        let whole = match components(&point, row) {
            Ok(None) => return Ok(None),
            Ok(Some(items)) => items.iter().map(|e| row.compile(e, &refs)).collect::<Result<Vec<_>, _>>(),
            Err(e) => Err(e),
        };
        if let (Ok(progs), true) = (&whole, f.params.len() < 2) {
            return Ok(Some(Member::All(ProgramSet::new(progs))));
        }
        let m = Member::Each(settled(&point, row));
        // 番号に数を入れても読めなければ、その誤り（どの番号でかも書く）
        match m.programs(f, 0, row) {
            Ok(Some(_)) => Ok(Some(m)),
            Ok(None) => Ok(None),
            Err(e) => Err(format!("{e}（{} のとき）", f.tag(0))),
        }
    }

    /// k 番目の番号を入れた、媒介変数だけの式
    fn programs(&self, f: &Family, k: u64, row: &Row) -> Result<Option<Vec<Program>>, String> {
        let Member::Each(point) = self else { return Ok(None) };
        let at = f.at(k);
        let put = |v: &str| f.indices.iter().position(|i| i.name == v.trim_start()).map(|j| Expr::Num(at[j]));
        let defs = crate::expand::current_defs();
        let vars: Vec<String> = f.params.iter().map(|p| if defs.get(&p.name).is_some() { format!(" {}", p.name) } else { p.name.clone() }).collect();
        let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
        match components(&point.substitute(&put), row)? {
            None => Ok(None),
            Some(items) => items.iter().map(|e| row.compile(e, &refs)).collect::<Result<Vec<_>, _>>().map(Some),
        }
    }
}

/// 名前で書いた行列・点を、今の数の成分に開いた式。$A^{200}$ を、$\cos q$ のような式のまま掛けると、式が番号とともに大きくなる
fn settled(point: &Expr, row: &Row) -> Expr {
    let number = |e: &Expr| -> Option<Expr> {
        let p = row.compile(e, &[]).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(Expr::Num(out[0].re))
    };
    let all = |v: &[Expr]| v.iter().map(number).collect::<Option<Vec<_>>>();
    point.rewrite(&|e| {
        let Expr::Var(name) = e else { return None };
        if !matches!(crate::expand::current_defs().get(name), Some(Def::Value(_))) {
            return None;
        }
        match crate::expand::expand(e, row.params).ok()? {
            Expr::Matrix { rows, cols, items } => Some(Expr::Matrix { rows, cols, items: all(&items)? }),
            Expr::Tuple(items) => Some(Expr::Tuple(all(&items)?)),
            _ => None,
        }
    })
}

impl Family {
    fn names(&self) -> impl Iterator<Item = &str> {
        self.indices.iter().map(|i| i.name.as_str()).chain(self.params.iter().map(|p| p.name.as_str()))
    }
}

/// 展開した点の成分（2 つ以上）。i を使う 1 つの式は、複素平面の点（実部, 虚部）。
/// 数直線の集合・リストを使う式・次元より多い成分は `None`（今までの道）
fn components(point: &Expr, row: &Row) -> Result<Option<Vec<Expr>>, String> {
    use crate::functions::Func;
    let mut items = row.expanded(point)?;
    // 縦・横のベクトル（Aⁿv）も、成分の並び
    if let [Expr::Matrix { rows, cols, items: m }] = items.as_slice() {
        if *rows == 1 || *cols == 1 {
            items = m.clone();
        }
    }
    let has = |f: &dyn Fn(&Expr) -> bool| {
        let hit = std::cell::Cell::new(false);
        for e in &items {
            e.rewrite(&|e| {
                hit.set(hit.get() || f(e));
                None
            });
        }
        hit.get()
    };
    if has(&|e| matches!(e, Expr::List(..))) || items.len() > row.space.dims {
        return Ok(None);
    }
    Ok(match items.as_slice() {
        [z] if has(&|e| matches!(e, Expr::Const(Constant::I))) => Some(vec![Expr::Call(Func::Re, vec![z.clone()]), Expr::Call(Func::Im, vec![z.clone()])]),
        [_] | [] => None,
        _ => Some(items),
    })
}

/// 途中で止められる計算の状態
#[derive(Default, Clone)]
struct Work {
    /// 次に計算する番号
    next: u64,
    /// 頂点（画面の軸に合わせた座標）
    points: Vec<f64>,
    /// 描いた番号と、その始まりの頂点
    pieces: Vec<(u64, u32)>,
    /// 値の無かった番号の数と、初めの 1 つ
    missing: u64,
    first_missing: Option<u64>,
}

impl Work {
    fn add(&mut self, k: u64, points: impl IntoIterator<Item = P3>) {
        let at = self.points.len();
        self.points.extend(points.into_iter().flatten());
        if self.points[at..].iter().any(|v| v.is_finite()) {
            self.pieces.push((k, (at / 3) as u32));
        } else {
            self.points.truncate(at);
            self.missing += 1;
            self.first_missing.get_or_insert(k);
        }
        self.next = k + 1;
    }
}

/// 全部の番号を計算する。時間で区切り、続きは次の頼みで進める
fn compute(f: &Family, m: &Member, row: &Row) -> Result<Work, String> {
    let total = f.total();
    let key = row.key("family");
    let (mut work, advance, resumed) = match timing::resume::<Work>(&key) {
        Resumed::Done(w) => (w, false, true),
        Resumed::Paused(w) => (w, false, true),
        Resumed::Continue(Some(w)) => (w, true, true),
        Resumed::Continue(None) => (Work::default(), true, false),
    };
    let job = timing::job();
    let from = work.next;
    while advance && work.next < total && (work.next == from || !job.out_of_time()) {
        match f.params.len() {
            0 => dots(f, m, row, total, &mut work)?,
            1 => curve(f, m, row, total, &mut work)?,
            _ => surface(f, m, row, total, &mut work)?,
        }
    }
    let done = work.next >= total;
    if !done {
        let unit = ["個", "本", "枚"][f.params.len().min(2)];
        timing::note_unfinished(&format!("{} {unit}まで", timing::count_text(work.next as f64)));
    }
    if resumed || !done {
        timing::save(&key, work.clone(), done);
    }
    Ok(work)
}

/// 点: まとめて計算する
fn dots(f: &Family, m: &Member, row: &Row, total: u64, work: &mut Work) -> Result<(), String> {
    let ks: Vec<u64> = match m {
        Member::All(_) => (work.next..total.min(work.next + BLOCK)).collect(),
        Member::Each(_) => vec![work.next],
    };
    let mut out = Vec::new();
    let d = match m {
        Member::All(set) => {
            let columns: Vec<Vec<f64>> = (0..f.indices.len()).map(|j| ks.iter().map(|&k| f.at(k)[j]).collect()).collect();
            set.eval_points(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>(), ks.len(), &mut out);
            set.len()
        }
        Member::Each(_) => {
            let set = ProgramSet::new(&m.programs(f, work.next, row)?.ok_or("内部エラー: 族の点の形")?);
            set.eval_points(&[], 1, &mut out);
            set.len()
        }
    };
    for (&k, p) in ks.iter().zip(out.chunks_exact(d)) {
        work.add(k, [if p.iter().all(|v| v.is_finite()) { row.place(p) } else { BREAK }]);
    }
    Ok(())
}

/// 表示範囲の対角線の長さ
fn size(row: &Row) -> f64 {
    let v = &row.view;
    let axes = if row.flat { 2 } else { 3 };
    (0..axes).map(|a| (v[2 * a + 1] - v[2 * a]).powi(2)).sum::<f64>().sqrt().max(f64::MIN_POSITIVE)
}

/// 曲線 1 本: ふつうの媒介変数の曲線と同じ細かさ（本数が多ければ初めの等分だけを粗く。曲がる所はどれも細かくなる）
fn curve(f: &Family, m: &Member, row: &Row, total: u64, work: &mut Work) -> Result<(), String> {
    let k = work.next;
    let (Member::All(set), Some(t)) = (&match m {
        Member::All(set) => Member::All(set.bind(&f.at(k).iter().copied().enumerate().take(f.indices.len()).collect::<Vec<_>>())),
        Member::Each(_) => Member::All(ProgramSet::new(&m.programs(f, k, row)?.ok_or("内部エラー: 族の曲線の形")?)),
    }, f.params.first()) else {
        return Err("内部エラー: 族の曲線の形".into());
    };
    let skip = if matches!(m, Member::All(_)) { f.indices.len() } else { 0 };
    let n = if row.coarse { 50 } else { (20_000 / total).clamp(64, 400) as usize };
    let (d, size) = (set.len(), size(row));
    let eval = |ts: &[f64]| {
        let mut inputs: Vec<&[f64]> = vec![&[]; skip];
        inputs.push(ts);
        let mut out = Vec::with_capacity(ts.len() * d);
        set.eval_points(&inputs, ts.len(), &mut out);
        // 表示範囲よりずっと遠い点（1/t の t → 0）は描かない
        out.chunks_exact_mut(d).filter(|p| p.iter().any(|v| !v.is_finite() || v.abs() > 1e4 * (size + reach(row)))).for_each(|p| p.fill(f64::NAN));
        out
    };
    let (flat, _) = crate::mesh::curve_with(&eval, d, (t.lo, t.hi), n, size * 1e-4);
    let placed: Vec<P3> = flat.chunks_exact(d).map(|p| if p[0].is_finite() { row.place(p) } else { BREAK }).collect();
    let mut line: Vec<P3> = Vec::new();
    // 1 点だけの切れ端（t = 0 のときだけ実数になるなど）は、線にならない
    for run in placed.split(|p| !p[0].is_finite()).filter(|r| r.len() > 1) {
        if !line.is_empty() {
            line.push(BREAK);
        }
        if straight(run, size) {
            line.extend([run[0], run[run.len() - 1]]);
        } else {
            line.extend(run);
        }
    }
    // 次の曲線とつながらないように切る
    if !line.is_empty() {
        line.push(BREAK);
    }
    work.add(k, line);
    Ok(())
}

/// 表示範囲の、原点からいちばん遠い端
fn reach(row: &Row) -> f64 {
    row.view.iter().fold(0.0f64, |a, v| a.max(v.abs()))
}

/// 点の列が、両端を結ぶ線分の上に順に並ぶか（線分は 2 点で足りる）
fn straight(run: &[P3], size: f64) -> bool {
    let (a, b) = (run[0], run[run.len() - 1]);
    let ab = [0, 1, 2].map(|k| b[k] - a[k]);
    let len = ab.iter().map(|v| v * v).sum::<f64>();
    if run.len() < 3 {
        return false;
    }
    let scale = a.iter().chain(&b).fold(size, |m, v| m.max(v.abs()));
    let mut last = 0.0;
    run.iter().all(|p| {
        let ap = [0, 1, 2].map(|k| p[k] - a[k]);
        let s = if len > 0.0 { ap.iter().zip(&ab).map(|(x, y)| x * y).sum::<f64>() / len } else { 0.0 };
        let off = ap.iter().zip(&ab).map(|(x, y)| (x - s * y).abs()).fold(0.0, f64::max);
        let ok = off <= 1e-12 * scale && s >= last - 1e-12;
        last = s.max(last);
        ok
    })
}

/// 曲面 1 枚: ふつうの媒介変数の曲面と同じ道（枚数が多ければ格子を粗く）
fn surface(f: &Family, m: &Member, row: &Row, total: u64, work: &mut Work) -> Result<(), String> {
    let k = work.next;
    let mut progs = m.programs(f, k, row)?.ok_or("内部エラー: 族の曲面の形")?;
    let [u, v] = f.params.as_slice() else { return Err("内部エラー: 族の曲面の形".into()) };
    let full = if row.coarse { 40.0 } else { 120.0 };
    let n = (full / (total as f64).sqrt()).max(16.0) as usize;
    // 足りない成分は 0（射影は次元の数の成分を見る）
    while progs.len() < row.space.dims {
        progs.push(row.compile(&Expr::Num(0.0), &[&u.name, &v.name])?);
    }
    let shape = crate::mesh::parametric_surface_nd_opt(&[progs], (u.lo, u.hi), (v.lo, v.hi), n, (!row.coarse).then(|| size(row) * 1e-3), &[]);
    let r = &row.view;
    let dom = crate::mesh::Domain { lo: [r[0], r[2], r[4]], hi: [r[1], r[3], r[5]] };
    let mesh = crate::mesh::project(&shape, &row.space.view(0.0), dom);
    let vertex = |i: u32| {
        let mut p = crate::origin::abs3(&mesh.positions[3 * i as usize..3 * i as usize + 3]);
        if row.flat {
            p[2] = 0.0;
        }
        p
    };
    work.add(k, mesh.indices.iter().map(|&i| vertex(i)));
    Ok(())
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

fn draw(scene: &mut Scene, f: &Family, work: Work, row: &Row) -> Result<(), String> {
    if work.pieces.is_empty() {
        return Err(format!("どの番号でも点の値がありません（{} では、実数の点になりません）。式か番号の範囲を直してください", f.tag(work.first_missing.unwrap_or(0))));
    }
    if work.missing > 0 {
        let more = if work.missing > 1 { format!(" など {} 個の番号", timing::count_text(work.missing as f64)) } else { String::new() };
        scene.note(format!("{}{more} では値が無いので描いていません", f.tag(work.first_missing.unwrap_or(0))));
    }
    if f.params.iter().any(|p| p.open) {
        scene.note("範囲の端（< の側）は含みませんが、端まで描いています");
    }
    let count = work.pieces.len();
    let vertices = work.points.len() / 3;
    let end = |j: usize| work.pieces.get(j + 1).map_or(vertices, |p| p.1 as usize);
    let mut layer = Layer { role: Role::Main, points: work.points, ..Default::default() };
    layer.pieces = work.pieces.iter().map(|p| p.1).collect();
    layer.tags = work.pieces.iter().map(|p| f.tag(p.0)).collect();
    if row.settings.on("color", false) {
        let classes = f.total() <= CLASS_COLORS as u64;
        // 番号ごとの色は何番目か、色の帯は番号の値（番号が 2 つなら何番目か）
        let value = |k: u64| if classes || f.indices.len() > 1 { k as f64 } else { f.at(k)[0] };
        for (j, p) in work.pieces.iter().enumerate() {
            layer.values.resize(end(j), value(p.0) as f32);
        }
        layer.palette = if classes { Palette::Class } else { Palette::Value };
        let (a, b) = work.pieces.iter().map(|p| value(p.0)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        layer.range = (!classes && a < b).then_some((a, b));
    }
    let target = match f.params.len() {
        0 => Target::Points(scene.point(layer)),
        1 => Target::Lines(scene.line(layer)),
        _ => Target::Fills(scene.fill(layer)),
    };
    // ▶: 番号を 1 つずつ増やす（とても多ければ何個かずつ）
    if count >= 2 {
        let step = count.div_ceil(FRAMES);
        let shown: Vec<usize> = (0..count).filter(|j| (j + 1) % step == 0 || j + 1 == count).collect();
        scene.frames = Some(Frames {
            name: f.indices.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", "),
            times: shown.iter().map(|&j| if f.indices.len() == 1 { f.at(work.pieces[j].0)[0] } else { (j + 1) as f64 }).collect(),
            at: shown.len() - 1,
            tracks: vec![Track { target, part: Part::Shown, data: shown.iter().flat_map(|&j| [0.0, end(j) as f64]).collect() }],
            texts: shown.iter().map(|&j| f.tag(work.pieces[j].0)).collect(),
        });
    }
    Ok(())
}
