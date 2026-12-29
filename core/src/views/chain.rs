//! 確率の推移（マルコフ連鎖。文書 30 の DF11）: 正方行列の行の ⚙「推移の図」。
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `chain` | 入り切り（切ってあれば何も見ない） |
//! | `mcby` | `cols` なら列の和が 1 の向き（$j$ から $i$ への確率が $P_{ij}$）。無ければ行の和が 1 |
//! | `mcnames` | 状態の名前（カンマ区切り）。無い分は番号 |
//! | `mcinit` | 初めの分布の式。整数だけなら、その番号（0 から）の状態。図の丸を押すと番号が入る |
//! | `mcplay` | `path` なら 1 本の道すじの ▶。無ければ分布を進める ▶ |
//! | `mcn`・`mcwalk`・`seed` | 分布を進める歩数・道すじの歩数・道すじの種 |
//! | `mclayout` | `line` なら横 1 列。無ければ円の上。つまんで動かした丸は `mcx0`・`mcy0`, … |
//! | `mcframe` | 図の置き場所（初めに見た表示範囲から決めて、覚えておく） |
//!
//! - 計算の芯は `fieldnum::markov`。成分（と初めの分布）が有理数と分かれば分数で計算するので、かたまり・周期・収束する先は言い切れる。
//!   そうでなければ浮動小数点数で、数値で求めた値と書く
//! - 確率として読めない行列（負の成分・和が 1 でない）は、理由を書いて、重みつきの有向の図だけを描く
//! - 時刻ごとに違う推移 $p_{t+1}=p_tP_t$ と、見えない状態の列 $\operatorname{viterbi}(\pi,A,B,o)$ は [`hidden`]
//! - 絵は [`draw`]、式の中の値 $\operatorname{stationary}(P)$ などは [`values`]

mod draw;
pub(crate) mod hidden;
pub(crate) mod values;

use fieldnum::markov::{absorption, classes, long_run, stationary, Class, Number};

use super::{Row, Shaped};
use crate::equation::format_number;
use crate::expand::{matrix_value, note_names};
use crate::groebner::Rat;
use crate::linalg::Matrix;
use crate::parser::{Expr, Rel};
use crate::scene::{Act, Action, Scene};

/// これより多い状態は、分数でなく浮動小数点数で計算する（分数は分母が長くなり、待たせるため。そう書く）
const EXACT_STATES: usize = 30;
/// 浮動小数点数の成分を 0 と見なす大きさ・和が 1 と見なす幅
const TINY: f64 = 1e-12;
const NEAR: f64 = 1e-9;

impl Number for Rat {
    fn zero() -> Rat {
        Rat::zero()
    }
    fn one() -> Rat {
        Rat::one()
    }
    fn add(&self, o: &Rat) -> Rat {
        Rat(&self.0 + &o.0)
    }
    fn mul(&self, o: &Rat) -> Rat {
        Rat(&self.0 * &o.0)
    }
    fn div(&self, o: &Rat) -> Rat {
        Rat(&self.0 / &o.0)
    }
    fn is_zero(&self) -> bool {
        Rat::is_zero(self)
    }
}

/// 答えの数 1 つ（値と、見せる文）
#[derive(Debug, Clone, PartialEq)]
struct Cell {
    v: f64,
    text: String,
}

trait Show: Number {
    fn cell(&self) -> Cell;
    fn same(&self, o: &Self) -> bool;
}

impl Show for Rat {
    fn cell(&self) -> Cell {
        let text = self.0.to_string();
        let v = self.f();
        Cell { v, text: if text.len() <= 11 { text } else { format!("約 {}", format_number(v)) } }
    }
    fn same(&self, o: &Rat) -> bool {
        self == o
    }
}

impl Show for f64 {
    fn cell(&self) -> Cell {
        Cell { v: *self, text: format_number(*self) }
    }
    fn same(&self, o: &f64) -> bool {
        (self - o).abs() < NEAR
    }
}

fn cells<T: Show>(v: &[T]) -> Vec<Cell> {
    v.iter().map(Show::cell).collect()
}

fn tuple(v: &[Cell]) -> String {
    format!("({})", v.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(", "))
}

/// 確率の行列（行 i の列 j が i から j への確率。列の和が 1 の向きなら、転置してある）
#[derive(Debug, Clone)]
struct Table {
    n: usize,
    p: Vec<f64>,
    /// 成分が全部有理数なら、その値
    exact: Option<Vec<Rat>>,
}

/// 確率として読めない理由
#[derive(Debug, Clone, PartialEq)]
enum Fault {
    /// 負の成分（状態 i から j、値）
    Negative(usize, usize, f64),
    /// 和が 1 でない（状態、和の文）
    Sum(usize, String),
}

impl Table {
    /// 正方行列 `m` を、向きをそろえて読む
    fn new(m: &Matrix, by_columns: bool) -> Table {
        let n = m.rows;
        let turned = |k: usize| if by_columns { (k % n) * n + k / n } else { k };
        let exact = m.rationals().map(|q| (0..n * n).map(|k| q[turned(k)].clone()).collect::<Vec<_>>());
        let p = (0..n * n)
            .map(|k| {
                let v = m.at(turned(k) / n, turned(k) % n);
                if exact.is_none() && v.abs() < TINY { 0.0 } else { v }
            })
            .collect();
        Table { n, p, exact }
    }

    fn at(&self, i: usize, j: usize) -> f64 {
        self.p[i * self.n + j]
    }

    /// 確率として読めない理由の全部（空なら読める）
    fn faults(&self) -> Vec<Fault> {
        let n = self.n;
        let mut out: Vec<Fault> = (0..n * n).filter(|&k| self.p[k] < 0.0).map(|k| Fault::Negative(k / n, k % n, self.p[k])).collect();
        for i in 0..n {
            let wrong = match &self.exact {
                Some(q) => Some(q[i * n..(i + 1) * n].iter().fold(Rat::zero(), |s, v| Number::add(&s, v))).filter(|s| *s != Rat::one()).map(|s| s.cell().text),
                None => Some(self.p[i * n..(i + 1) * n].iter().sum::<f64>()).filter(|s| !((s - 1.0).abs() < NEAR)).map(format_number),
            };
            out.extend(wrong.map(|s| Fault::Sum(i, s)));
        }
        out
    }

    fn classes(&self) -> Vec<Class> {
        classes(self.n, &|i, j| self.at(i, j) != 0.0)
    }
}

/// 初めの分布
#[derive(Debug, Clone)]
struct Start {
    v: Vec<f64>,
    exact: Option<Vec<Rat>>,
}

impl Start {
    fn at(n: usize, k: usize) -> Start {
        let exact: Vec<Rat> = (0..n).map(|i| if i == k { Rat::one() } else { Rat::zero() }).collect();
        Start { v: exact.iter().map(Rat::f).collect(), exact: Some(exact) }
    }

    /// ⚙ の値から読む。読めない・分布でないなら、理由
    fn read(row: &Row, n: usize) -> Result<Start, String> {
        let text = row.settings.text("mcinit").unwrap_or("").trim();
        if text.is_empty() {
            return Ok(Start::at(n, 0));
        }
        if let Ok(k) = text.parse::<usize>() {
            return if k < n { Ok(Start::at(n, k)) } else { Err(format!("初めの状態 {} がありません（状態は {n} 個）", k + 1)) };
        }
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| format!("初めの分布の式を読めません（{e}）"))?;
        let shape = || format!("初めの分布は、{n} 個の数の組 (…) にしてください");
        let (r, c, items) = matrix_value(&e, row.params)?.ok_or_else(shape)?;
        note_names(&items);
        if r.min(c) != 1 || r * c != n {
            return Err(shape());
        }
        let m = Matrix::from_items(1, n, &items, row.params).ok_or("初めの分布に、値の決まっていない文字があります")?;
        let v: Vec<f64> = (0..n).map(|k| m.at(0, k)).collect();
        if let Some(k) = v.iter().position(|v| *v < 0.0) {
            return Err(format!("初めの分布の {} 番目が負（{}）なので、確率として読めません", k + 1, format_number(v[k])));
        }
        let exact = m.rationals();
        let sum = match &exact {
            Some(q) => Some(q.iter().fold(Rat::zero(), |s, v| Number::add(&s, v))).filter(|s| *s != Rat::one()).map(|s| s.cell().text),
            None => Some(v.iter().sum::<f64>()).filter(|s| !((s - 1.0).abs() < NEAR)).map(format_number),
        };
        match sum {
            Some(s) => Err(format!("初めの分布の和が 1 でない（{s}）ので、確率として読めません")),
            None => Ok(Start { v, exact }),
        }
    }
}

/// 落ち着く先など、図に書く答えの全部
#[derive(Debug, Clone)]
struct Study {
    classes: Vec<Class>,
    /// 分数で計算したか
    exact: bool,
    /// 出られないかたまりごとの定常分布（全部の状態の並び）
    still: Vec<Vec<Cell>>,
    /// 状態ごとの、出られないかたまりに行き着く確率
    into: Vec<Vec<Cell>>,
    /// 状態ごとの、出られないかたまりに入るまでの平均の歩数
    steps: Vec<Cell>,
    /// 遠い先の分布（1 周期分）。初めの分布が無ければ空
    far: Vec<Vec<Cell>>,
}

impl Study {
    fn of(t: &Table, start: Option<&Start>) -> Study {
        let parts = t.classes();
        let given = |q: &Vec<Rat>| start.is_none_or(|s| s.exact.is_some()).then(|| q.clone());
        match t.exact.as_ref().filter(|_| t.n <= EXACT_STATES).and_then(given) {
            Some(q) => Study::with(t.n, &q, parts, start.and_then(|s| s.exact.as_deref()), true),
            None => Study::with(t.n, &t.p, parts, start.map(|s| s.v.as_slice()), false),
        }
    }

    fn with<T: Show>(n: usize, p: &[T], parts: Vec<Class>, start: Option<&[T]>, exact: bool) -> Study {
        let still = parts
            .iter()
            .filter(|c| c.closed)
            .map(|c| {
                let mut all = vec![T::zero(); n];
                for (&i, v) in c.states.iter().zip(stationary(n, p, &c.states)) {
                    all[i] = v;
                }
                cells(&all)
            })
            .collect();
        let sink = absorption(n, p, &parts);
        // 1 周期のどれも同じ分布なら、1 つに落ち着く
        let far = start.map_or(Vec::new(), |s| {
            let mut far = long_run(n, p, &parts, s);
            if far.windows(2).all(|w| w[0].iter().zip(&w[1]).all(|(a, b)| a.same(b))) {
                far.truncate(1);
            }
            // 同じ並びのくり返しなら、短い周期だけを残す
            let period = (1..=far.len()).find(|&d| far.len() % d == 0 && (d..far.len()).all(|k| far[k].iter().zip(&far[k - d]).all(|(a, b)| a.same(b)))).unwrap_or(far.len());
            far.truncate(period);
            far.iter().map(|v| cells(v)).collect()
        });
        Study { exact, still, into: sink.into.iter().map(|v| cells(v)).collect(), steps: cells(&sink.steps), far, classes: parts }
    }

    fn closed(&self) -> Vec<&Class> {
        self.classes.iter().filter(|c| c.closed).collect()
    }

    /// 状態 i のかたまりの番号
    fn class_of(&self, i: usize) -> usize {
        self.classes.iter().position(|c| c.states.contains(&i)).unwrap_or(0)
    }

    /// 1 周期の平均（落ち着くなら、その分布）
    fn average(&self) -> Option<Vec<f64>> {
        let n = self.far.first()?.len();
        Some((0..n).map(|i| self.far.iter().map(|v| v[i].v).sum::<f64>() / self.far.len() as f64).collect())
    }
}

/// 状態の名前（⚙ で書いたもの。足りなければ番号）
fn names(row: &Row, n: usize) -> Vec<String> {
    let own: Vec<&str> = row.settings.text("mcnames").unwrap_or("").split([',', '、', '，']).map(str::trim).collect();
    (0..n).map(|k| own.get(k).filter(|s| !s.is_empty()).map_or_else(|| (k + 1).to_string(), |s| s.to_string())).collect()
}

/// かたまりの呼び名: 状態 1 つなら名前、2 つ以上なら {晴れ, 雨}
fn class_name(c: &Class, names: &[String]) -> String {
    match c.states.as_slice() {
        [one] => names[*one].clone(),
        many => format!("{{{}}}", many.iter().map(|&i| names[i].as_str()).collect::<Vec<_>>().join(", ")),
    }
}

/// 行列の行か（`A = ⟦…⟧`・`A`・`P^2`）。違えば None
fn matrix_of(row: &Row) -> Result<Option<(Matrix, Option<String>)>, String> {
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    let (e, name) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [Expr::Var(n), e]) => (e, Some(n.clone())),
        _ => return Ok(None),
    };
    // 書いた行列は成分ごとに読む（式の計算の 6 × 6 までの決まりは、図には要らない）
    let (rows, cols, items) = match e {
        Expr::Matrix { rows, cols, items } => (*rows, *cols, items.iter().map(|x| crate::expand::expand(x, row.params)).collect::<Result<Vec<_>, _>>()?),
        e => match matrix_value(e, row.params)? {
            Some(m) => m,
            None => return Ok(None),
        },
    };
    note_names(&items);
    if rows != cols {
        return Err(format!("推移の図は、正方行列の行で使えます（{rows}×{cols} です）"));
    }
    match Matrix::from_items(rows, cols, &items, row.params) {
        Some(m) if items.iter().all(|e| !crate::parser::uses_i(e)) => Ok(Some((m, name))),
        _ => Err("推移の図は、成分が数かスライダーの式の行列で使えます（値の決まっていない文字か、複素数があります）".into()),
    }
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.settings.on("chain", false) {
        return match values::row(row)? {
            Shaped::No => hidden::row(row),
            found => Ok(found),
        };
    }
    // 時刻ごとの推移 p_(t+1) = p_t P_t の行
    if let Some(scene) = hidden::course(row)? {
        return Ok(Shaped::Scene(scene));
    }
    let Some((m, name)) = matrix_of(row)? else { return Ok(Shaped::No) };
    let by_columns = row.settings.text("mcby") == Some("cols");
    let t = Table::new(&m, by_columns);
    let names = names(row, t.n);
    let faults = t.faults();
    let scene = if faults.is_empty() { chain(row, &t, &names)? } else { weighted(row, &m, &t, &names, &faults, by_columns) };
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}

/// 確率として読めない行列: 理由と、重みつきの有向の図
fn weighted(row: &Row, m: &Matrix, t: &Table, names: &[String], faults: &[Fault], by_columns: bool) -> Scene {
    let mut out = Scene::new(format!("重みつきの有向の図（{} 状態。確率の行列ではない）", t.n));
    let line = if by_columns { "列" } else { "行" };
    let negative: Vec<String> = faults.iter().filter_map(|f| if let Fault::Negative(i, j, v) = f { Some(format!("{} → {} が {}", names[*i], names[*j], format_number(*v))) } else { None }).collect();
    let sums: Vec<String> = faults.iter().filter_map(|f| if let Fault::Sum(i, s) = f { Some(format!("{} の{line}の和が {s}", names[*i])) } else { None }).collect();
    let short = |mut v: Vec<String>| {
        let all = v.len();
        v.truncate(4);
        v.join("、") + if all > 4 { " など" } else { "" }
    };
    let mut why = Vec::new();
    if !negative.is_empty() {
        why.push(format!("負の成分があり（{}）", short(negative)));
    }
    if !sums.is_empty() {
        why.push(format!("和が 1 でない{line}があり（{}）", short(sums)));
    }
    out.note(format!("{}、確率としては読めません。矢印の太さと数字は、成分の大きさ（重み）です", why.join("、")));
    if Table::new(m, !by_columns).faults().is_empty() {
        let (other, to) = if by_columns { ("行", "") } else { ("列", "cols") };
        out.note(format!("{other}の和は、どれも 1 です"));
        out.actions.push(Action { label: format!("{other}の和が 1 の向きで読む"), what: Act::Set("mcby".into(), to.into()) });
    }
    if row.draw {
        draw::Board::new(row, t, names, None).graph(&mut out);
    }
    out
}

fn chain(row: &Row, t: &Table, names: &[String]) -> Result<Scene, String> {
    let start = Start::read(row, t.n);
    let study = Study::of(t, start.as_ref().ok());
    let mut out = Scene::new(format!("推移の図（{} 状態）", t.n));
    structure(&mut out, &study, names);
    match &start {
        Ok(_) => destination(&mut out, &study),
        Err(why) => out.note(why.clone()),
    }
    absorbed(&mut out, &study, names);
    if !study.exact {
        out.note(if t.exact.is_some() && t.n > EXACT_STATES { "状態が多いので、分数でなく数値で求めた値です" } else { "分数で書けない成分があるので、数値で求めた値です" });
    }
    if row.draw {
        let mut board = draw::Board::new(row, t, names, Some(&study));
        board.graph(&mut out);
        if let Ok(s) = &start {
            board.play(&mut out, s);
        }
    }
    Ok(out)
}

/// かたまりと、定常分布
fn structure(out: &mut Scene, s: &Study, names: &[String]) {
    let closed = s.closed();
    let period = |c: &Class| if c.period > 1 { format!("、周期 {}", c.period) } else { String::new() };
    if let [only] = s.classes.as_slice() {
        if only.states.len() > 1 {
            out.note(format!("どの状態からどの状態へも行けます{}", period(only)));
        }
    } else {
        // 1 つだけの状態は、まとめて書く
        let gone: Vec<String> = s.classes.iter().filter(|c| !c.closed).map(|c| class_name(c, names)).collect();
        let mut text = format!("再帰類（入ると出られない状態の集まり）: {}", closed.iter().map(|c| class_name(c, names) + &period(c)).collect::<Vec<_>>().join("・"));
        if !gone.is_empty() {
            text += &format!("。いつか出ていく状態: {}", gone.join("・"));
        }
        out.note(text);
    }
    match s.still.as_slice() {
        [one] => out.note(format!("定常分布 π = {}（1 つだけ）", tuple(one))),
        many => out.note(format!(
            "定常分布は 1 つに決まりません: {} と、それらの凸結合（重みつきの平均）すべて",
            closed.iter().zip(many).map(|(c, v)| format!("{} の {}", class_name(c, names), tuple(v))).collect::<Vec<_>>().join("、")
        )),
    }
}

/// 初めの分布からの落ち着く先
fn destination(out: &mut Scene, s: &Study) {
    match s.far.as_slice() {
        [] => {}
        [one] => {
            // 定常分布が 1 つなら、もう書いてある
            if s.still.len() == 1 {
                let cycles = s.closed().iter().any(|c| c.period > 1);
                out.note(if cycles { "この初めの分布からは、周期があっても定常分布に収束します" } else { "どの分布から始めても、分布は π に収束します" });
            } else {
                out.note(format!("この初めの分布から収束する先は {}", tuple(one)));
            }
        }
        many => {
            let list: Vec<String> = many.iter().take(4).map(|v| tuple(v)).collect();
            let more = if many.len() > 4 { " → …" } else { "" };
            out.note(format!("分布は収束せず、{} 歩ごとに {}{more} をくり返します。いた回数の割合は、その平均に近づきます", many.len(), list.join(" → ")));
        }
    }
}

/// 吸収確率と平均の歩数
fn absorbed(out: &mut Scene, s: &Study, names: &[String]) {
    let closed = s.closed();
    let from: Vec<usize> = (0..names.len()).filter(|&i| !s.classes[s.class_of(i)].closed).collect();
    for &i in from.iter().take(6) {
        out.note(format!("{} から: {}", names[i], fate(s, i, &closed, names)));
    }
    if from.len() > 6 {
        out.note("ほかの状態は、丸を押すとラベルに出ます");
    }
}

/// いつか出ていく状態 i の行き先と、平均の歩数
fn fate(s: &Study, i: usize, closed: &[&Class], names: &[String]) -> String {
    let to: Vec<String> = closed.iter().zip(&s.into[i]).filter(|(_, p)| p.v > 0.0).map(|(c, p)| format!("{} へ {}", class_name(c, names), p.text)).collect();
    format!("{}、平均 {} 歩で入る", to.join("、"), s.steps[i].text)
}
