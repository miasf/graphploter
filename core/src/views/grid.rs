//! 格子の漸化式（文書 25 の 2.9・FV22）: `a_(n+1)(i,j) = … a_n(i−1,j) …` と `a_0(i,j) = …`、端から埋める表 `D(i,j) = min(D(i−1,j), D(i,j−1)) + c(i,j)`。
//!
//! - 届く文: `a_(n+1)(i,j)=…`・`a_0(i,j)=…`・`D(i,j)=…`・`D(i,0)=i`・`D(0,0)=1`。行の頭の形は [`read`] が文字の並びだけで見分ける。
//!   番号の i は虚数単位と同じ字なので、i を番号に使う行は [`crate::parser::parse_system_indexed`] で読む
//! - [`claim`] は段の行（引数が番号の文字のもの。x・y などは関数の列）と、右辺に自分の名前がある `D(i,j)=…` を引き受け、
//!   初めの段と端の行は、その名前がもう引き受けられているときだけ（`a_0(i,j)=…` だけの図は今までどおり関数の定義）
//! - 右辺の `a_n(i+p, j+q)` を変数に置き換え（[`Gather`]）、格子をまとめて計算する（[`Cell`]）。番号は、決まった差でなく式でもよい（`a_n(j, −i)`・`D(i−1, j−w(i))`）
//! - 段の更新は**同時**（前の段を全部残したまま、次の段を別の並びに書く。[`System::advance`]）。表は、見る升が必ず前に決まる順
//!   （α i + β j の小さい順。[`Order`]）に埋める
//! - ほかの行の `a_5(2,3)`・`D(2,3)` は [`value`]・[`table_value`]（番号は数かスライダー）。計算する広さと端は、段の行の ⚙ のもの
//! - 升の絵は `views/table.rs` の関数。段の ▶ は `Part::Values`
//! - テストは `core/tests/view_grid.rs`

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::table::{self, Color, Paint, Place};
use super::{split_args, unwritten, written, Claim, Known, Row, Settings, Shaped, Use};
use crate::eval::Program;
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr, Rel, INDEXED};
use crate::scene::{Act, Action, CellIndex, Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track};
use crate::timing::{self, Job, Resumed};

/// 1 区切りで計算する升の数
const CHUNK: usize = 4096;
/// ▶ のために残す升の値の数の目安（超えたら段を 1 つおきに間引く。段の数は減らさない）
const KEPT_NUMBERS: usize = 4_000_000;
/// ⚙ で広さを決めていないとき、画面に合わせて取る広さの上限（⚙ で決めるなら上限は無い）
const AUTO_WIDTH: i64 = 401;
/// 番号ごとの色にする、いちばん大きい値
const CLASS_MOST: f64 = 11.0;
const MEMORY: &str = "升が多すぎて、記憶の場所が足りません（⚙ の広さか段の数を減らしてください）";
/// 右辺の式の中の、番号と段の名前（利用者が書けない名前）
const VARS: [&str; 3] = ["#gi", "#gj", "#gn"];

// ---------------------------------------------------------------------------
// 行の形を見分ける
// ---------------------------------------------------------------------------

/// 左辺の引数 1 つ
#[derive(Debug, Clone, PartialEq)]
enum Slot {
    Letter(String),
    Fixed(i64),
}

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    /// `a_(n+1)(i,j)`: 段の文字と、左辺の進み
    Step { letter: String, ahead: i64 },
    /// `a_0(i,j)`
    Start(i64),
    /// `D(i,j)`
    Fill,
    /// `D(i,0)`・`D(0,j)`・`D(0,0)`
    Edge,
}

#[derive(Debug, Clone)]
struct Line {
    name: String,
    shape: Shape,
    slots: Vec<Slot>,
}

/// 番号に使う文字か（x, y, z・t, u, v・w・e は座標・媒介変数・定数）
fn index_letter(s: &str) -> bool {
    s.len() == 1 && s.bytes().all(|b| b.is_ascii_lowercase()) && !matches!(s, "x" | "y" | "z" | "w" | "t" | "u" | "v" | "e")
}

/// 行の頭 `名前(引数)=`・`名前_(n+1)(引数)=`・`名前_0(引数)=` を、文字の並びだけで読む。右辺の文も返す
fn read(line: &str) -> Option<(Line, &str)> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    if !left.ends_with(')') || right.starts_with('=') || right.contains('∣') {
        return None;
    }
    // 名前: 1 文字か {alpha}・theta など
    let stop = left.find(['_', '(']).filter(|k| *k > 0)?;
    // {cal_A} のように波括弧の中に _ がある名前
    let stop = if left.starts_with('{') { left.find('}')? + 1 } else { stop };
    let name = unwritten(&left[..stop]);
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || written(&name) != left[..stop].trim() {
        return None;
    }
    let mut rest = left[stop..].trim_start();
    let mut shape = None;
    if let Some(sub) = rest.strip_prefix('_') {
        if let Some(inner) = sub.strip_prefix('(') {
            let (index, after) = inner.split_once(')')?;
            let (letter, ahead) = index.split_once('+')?;
            let (letter, ahead) = (letter.trim(), ahead.trim().parse::<i64>().ok().filter(|k| *k > 0)?);
            if letter.len() != 1 || !letter.bytes().all(|b| b.is_ascii_alphabetic()) || letter == name {
                return None;
            }
            shape = Some(Shape::Step { letter: letter.into(), ahead });
            rest = after;
        } else {
            let digits = sub.bytes().take_while(u8::is_ascii_digit).count();
            shape = Some(Shape::Start(sub[..digits].parse().ok()?));
            rest = &sub[digits..];
        }
    }
    let args = split_args(rest.trim().strip_prefix('(')?.strip_suffix(')')?)?;
    let slots: Vec<Slot> = args
        .iter()
        .map(|a| match a.text.parse::<i64>() {
            Ok(k) if a.text.bytes().all(|b| b.is_ascii_digit()) => Some(Slot::Fixed(k)),
            _ => (a.text.len() == 1 && a.text.bytes().all(|b| b.is_ascii_alphabetic())).then(|| Slot::Letter(a.text.clone())),
        })
        .collect::<Option<_>>()?;
    let letters: Vec<&String> = slots.iter().filter_map(|s| if let Slot::Letter(l) = s { Some(l) } else { None }).collect();
    let all_letters = letters.len() == slots.len();
    if !(1..=2).contains(&slots.len()) || letters.iter().any(|l| **l == name) || (letters.len() == 2 && letters[0] == letters[1]) {
        return None;
    }
    let shape = match shape {
        Some(Shape::Step { letter, ahead }) => {
            (all_letters && letters.iter().all(|l| index_letter(l) && **l != letter)).then_some(Shape::Step { letter, ahead })?
        }
        Some(s) => all_letters.then_some(s)?,
        None if slots.len() != 2 => return None,
        None if all_letters => letters.iter().all(|l| index_letter(l)).then_some(Shape::Fill)?,
        None => letters.iter().all(|l| index_letter(l)).then_some(Shape::Edge)?,
    };
    Some((Line { name, shape, slots }, right))
}

/// 文に `name(` があるか（前が文字の続きなら、別の名前）
fn calls(text: &str, name: &str) -> bool {
    let head = format!("{}(", written(name));
    text.match_indices(&head).any(|(k, _)| !text[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@' | '{')))
}

const STEPS: &str = "格子の漸化式";
const START: &str = "格子の漸化式の初めの段";
const FILL: &str = "端から埋めた表";
const EDGE: &str = "端から埋める表の端の行";

fn held(c: &Claim) -> Option<&Line> {
    c.data.as_ref()?.downcast_ref::<Line>()
}

/// 引き受けた行の、格子の行としての形。右辺に乱数のある行は、乱数の宣言が上にあると、先に乱数の機能が「今までの道が読む定義」として
/// 引き受ける（[`Claim::instead`]）ので、形が合えばそれも格子の行と読む
fn line_of(c: &Claim) -> Option<Line> {
    if let Some(l) = held(c) {
        return Some(l.clone());
    }
    let (l, right) = read(c.instead.as_ref()?)?;
    (l.shape != Shape::Fill || calls(right, &l.name)).then_some(l)
}

/// 引き受けた行の文（乱数の機能が 𝔼[…] を書き直していれば、それ）
fn text_of(c: &Claim) -> &str {
    c.instead.as_ref().unwrap_or(&c.line)
}

/// 格子の漸化式の行を引き受けるか
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (l, right) = read(line)?;
    if known.params.contains_key(&l.name) {
        return None;
    }
    // 初めの段・端の行は、段の行・表の行があるときだけ
    let owner = |fill: bool| known.claims.get(&l.name).and_then(line_of).is_some_and(|o| (o.shape == Shape::Fill) == fill);
    let mut c = match &l.shape {
        Shape::Step { .. } => Claim { value: Some(value), indexed: true, ..Claim::new(STEPS, line, &[&l.name]) },
        Shape::Fill if calls(right, &l.name) => Claim { value: Some(table_value), callable: true, ..Claim::new(FILL, line, &[&l.name]) },
        Shape::Start(k) if owner(false) => Claim::new(START, line, &[&format!("{}{k}", l.name)]),
        Shape::Edge if owner(true) => Claim::new(EDGE, line, &[&format!("{}({})", l.name, slot_text(&l.slots))]),
        _ => return None,
    };
    c.data = Some(Rc::new(l));
    Some(c)
}

fn slot_text(slots: &[Slot]) -> String {
    slots.iter().map(|s| match s { Slot::Letter(l) => l.clone(), Slot::Fixed(k) => k.to_string() }).collect::<Vec<_>>().join(",")
}

// ---------------------------------------------------------------------------
// 右辺を読む
// ---------------------------------------------------------------------------

/// どの段（どの格子）を見るか
#[derive(Debug, Clone, Copy, PartialEq)]
enum From {
    /// `who` 番目の格子の、`lag` 段前
    Back { who: usize, lag: usize },
    /// `who` 番目の格子の、決まった段 `a_0(i, j)`
    Fixed { who: usize, step: i64 },
    /// 埋めている表そのもの
    Own,
}

/// 見る升の番号（1 つの向き）
#[derive(Debug, Clone)]
enum Pos {
    /// 自分の番号からの差
    Shift(i64),
    /// 番号の式（変数は [`VARS`]）
    At(Program),
}

#[derive(Debug, Clone)]
struct Ref {
    from: From,
    at: Vec<Pos>,
}

/// 並び・数列の項 $s_i$: 番号の式と、番号ごとの値（番号が文字のままでは展開できないもの）
struct Look {
    name: String,
    index: Program,
    found: RefCell<HashMap<u64, f64>>,
}

/// 升 1 つの式。変数は番号・段（[`VARS`]）、見る升の値、並びの項の順
struct Cell {
    prog: Program,
    refs: Vec<Ref>,
    looks: Vec<Look>,
    /// 段の番号が値に出てくるか（出てくれば、同じ値に戻っても繰り返しとは言えない）
    timed: bool,
}

/// 右辺の置き換えの途中
struct Gather<'a> {
    row: &'a Row<'a>,
    /// 段の格子の名前（1 つ目が自分）。表なら空
    names: &'a [String],
    /// 表の名前
    own: Option<&'a str>,
    /// 左辺の段の進み
    ahead: i64,
    slots: &'a [Slot],
    refs: RefCell<Vec<Ref>>,
    looks: RefCell<Vec<Look>>,
    /// 並びの項も変数に置き換えるか
    lists: bool,
    failed: RefCell<Option<String>>,
}

fn var(name: impl Into<String>) -> Expr {
    Expr::Var(name.into())
}

impl Gather<'_> {
    fn fail(&self, text: String) -> Option<Expr> {
        self.failed.borrow_mut().get_or_insert(text);
        Some(Expr::Num(f64::NAN))
    }

    /// 式の、番号・段・定数の 1 次の形（係数 3 つと定数）。違えば `None`
    fn linear(&self, e: &Expr) -> Option<[f64; 4]> {
        let both = |a: &Expr, b: &Expr, s: f64| {
            let (a, b) = (self.linear(a)?, self.linear(b)?);
            Some(std::array::from_fn(|k| a[k] + s * b[k]))
        };
        match e {
            Expr::Num(v) => Some([0.0, 0.0, 0.0, *v]),
            Expr::Var(v) => match VARS.iter().position(|n| n == v) {
                Some(k) => Some(std::array::from_fn(|c| f64::from(c == k))),
                None => self.row.params.get(v).filter(|z| z.im == 0.0).map(|z| [0.0, 0.0, 0.0, z.re]),
            },
            Expr::Neg(a) => self.linear(a).map(|a| a.map(|v| -v)),
            Expr::Bin(BinOp::Add, a, b) => both(a, b, 1.0),
            Expr::Bin(BinOp::Sub, a, b) => both(a, b, -1.0),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.linear(a)?, self.linear(b)?);
                let flat = |v: &[f64; 4]| v[..3].iter().all(|c| *c == 0.0);
                if flat(&a) { Some(b.map(|v| v * a[3])) } else if flat(&b) { Some(a.map(|v| v * b[3])) } else { None }
            }
            _ => None,
        }
    }

    /// 見る升の番号
    fn pos(&self, axis: usize, e: &Expr) -> Result<Pos, String> {
        if let Some(c) = self.linear(e) {
            // 端の行 D(0, j) の行の番号 0 は、数で書いた番号
            let (own, shift) = match self.slots.get(axis) {
                Some(Slot::Fixed(k)) => ([0.0; 3], c[3] - *k as f64),
                _ => (std::array::from_fn(|k| f64::from(k == axis)), c[3]),
            };
            if c[..3] == own {
                return if shift.fract() == 0.0 && shift.abs() < 1e9 { Ok(Pos::Shift(shift as i64)) } else { Err(format!("見る升の番号のずれは、整数にしてください（今は {}）", table::number_text(shift))) };
            }
        }
        let e = self.row.expanded(e)?;
        let [e] = e.as_slice() else { return Err("見る升の番号は、数 1 つにしてください".into()) };
        self.row.compile(e, &VARS).map(Pos::At).map_err(|m| format!("見る升の番号が読めません: {m}"))
    }

    /// 見る升を変数にする
    fn slot(&self, from: From, args: &[Expr], text: &str) -> Option<Expr> {
        if args.len() != self.slots.len() {
            return self.fail(format!("{text} の番号は {} つです（{} つあります）", self.slots.len(), args.len()));
        }
        if args.iter().any(|a| self.refers(a)) {
            return self.fail(format!("{text} の番号の中では、格子の値を使えません"));
        }
        let at: Result<Vec<Pos>, String> = args.iter().enumerate().map(|(k, a)| self.pos(k, a)).collect();
        match at {
            Err(m) => self.fail(m),
            Ok(at) => {
                let mut refs = self.refs.borrow_mut();
                // 同じ升を何度も見るなら、変数は 1 つ
                let same = refs.iter().position(|r| {
                    r.from == from && r.at.iter().zip(&at).all(|(a, b)| matches!((a, b), (Pos::Shift(a), Pos::Shift(b)) if a == b))
                });
                let k = same.unwrap_or_else(|| {
                    refs.push(Ref { from, at });
                    refs.len() - 1
                });
                Some(var(format!("#gr{k}")))
            }
        }
    }

    /// 式が格子の値を使うか
    fn refers(&self, e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        self.visit(e, &found);
        found.get()
    }

    fn visit(&self, e: &Expr, found: &std::cell::Cell<bool>) {
        e.rewrite(&|x| {
            match x {
                Expr::Op { op, args } if op == INDEXED && matches!(args.first(), Some(Expr::Var(n)) if self.names.contains(n)) => found.set(true),
                Expr::Apply { name, .. } if self.own == Some(name.as_str()) => found.set(true),
                Expr::Cond(c) => {
                    c.rewrite_exprs(&|y| {
                        self.visit(y, found);
                        Some(y.clone())
                    });
                }
                _ => {}
            }
            found.get().then(|| x.clone())
        });
    }

    fn replace(&self, e: &Expr) -> Expr {
        e.rewrite(&|x| self.change(x))
    }

    fn change(&self, x: &Expr) -> Option<Expr> {
        match x {
            Expr::Op { op, args } if op == INDEXED => {
                let [Expr::Var(name), index, rest @ ..] = args.as_slice() else { return None };
                let who = self.names.iter().position(|n| n == name)?;
                let text = format!("{name}_n(…)");
                match self.linear(index) {
                    // a_n・a_(n−1)
                    Some([0.0, 0.0, 1.0, c]) if c.fract() == 0.0 => {
                        let lag = self.ahead - c as i64;
                        if lag < 1 {
                            return self.fail(format!("{name} の右辺では、{} より前の段だけが使えます（全部の升を、前の段から同時に決めるため）", if self.ahead == 1 { "n + 1".into() } else { format!("n + {}", self.ahead) }));
                        }
                        self.slot(From::Back { who, lag: lag as usize }, rest, &text)
                    }
                    Some([0.0, 0.0, 0.0, c]) if c.fract() == 0.0 => self.slot(From::Fixed { who, step: c as i64 }, rest, &text),
                    _ => self.fail(format!("{name} の段の番号は、n・n − 1 か、初めの段の番号にしてください")),
                }
            }
            Expr::Apply { name, primes: 0, args } if self.own == Some(name.as_str()) => self.slot(From::Own, args, &format!("{name}(…)")),
            // Σ の番号で見る升が決まるもの（Σ_p a_n(i + p)）は、先に和を開く
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && self.refers(body) => {
                let end = |e: &Expr| self.linear(e).filter(|c| c[..3] == [0.0; 3] && c[3].fract() == 0.0).map(|c| c[3] as i64);
                let [lo, hi] = args.as_slice() else { return None };
                let (Some(lo), Some(hi)) = (end(lo), end(hi)) else {
                    return self.fail("格子の値の Σ・Π の範囲は、数かスライダーの整数にしてください".into());
                };
                let (sum, first) = (op == "sum", if op == "sum" { 0.0 } else { 1.0 });
                let terms = (lo..=hi).map(|k| self.replace(&body.substitute(&|v| (v == var).then_some(Expr::Num(k as f64)))));
                let join = if sum { BinOp::Add } else { BinOp::Mul };
                Some(terms.reduce(|a, b| Expr::Bin(join, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(first)))
            }
            // 乱数 X_(i,j) は、番号が文字のままで値にできる（機能が引き受けた名前）
            Expr::Index { name, index } if self.lists && !matches!(**index, Expr::Tuple(_)) && crate::expand::current_defs().views.get(name).is_none() => {
                let mut used = Vec::new();
                index.collect_vars(&mut used);
                if !used.iter().any(|v| VARS.contains(&v.as_str())) {
                    return None;
                }
                let made = self.row.expanded(index).and_then(|e| match e.as_slice() {
                    [e] => self.row.compile(e, &VARS),
                    _ => Err(format!("{name} の番号は 1 つにしてください")),
                });
                // 名前が並び・数列でなければ、黙って「値なし」にしない
                let made = made.and_then(|index| {
                    let tries: Vec<Result<f64, String>> = [1.0, 2.0, 0.0, 3.0].iter().map(|k| item(self.row, name, *k)).collect();
                    if tries.iter().any(Result::is_ok) { Ok(index) } else { Err(tries.into_iter().find_map(Result::err).unwrap_or_default()) }
                });
                match made {
                    Err(m) => self.fail(m),
                    Ok(index) => {
                        let mut looks = self.looks.borrow_mut();
                        looks.push(Look { name: name.clone(), index, found: RefCell::default() });
                        Some(var(format!("#gs{}", looks.len() - 1)))
                    }
                }
            }
            Expr::Cond(c) => Some(Expr::Cond(Box::new(c.rewrite_exprs(&|y| self.change(y))))),
            _ => None,
        }
    }
}

/// 行の右辺の式（番号・段の文字を [`VARS`] にしたもの）
fn right_side(l: &Line, text: &str) -> Result<Expr, String> {
    let mut names = crate::expand::names();
    names.push(if matches!(l.shape, Shape::Fill | Shape::Edge) { l.name.clone() } else { format!("{}_", l.name) });
    let has_i = l.slots.contains(&Slot::Letter("i".into())) || matches!(&l.shape, Shape::Step { letter, .. } if letter == "i");
    let chains = if has_i { crate::parser::parse_system_indexed(text, &names) } else { crate::parser::parse_system_with(text, &names) };
    let chains = chains.map_err(|e| e.to_string())?;
    let [chain] = chains.as_slice() else { return Err("格子の漸化式は、段の行と初めの段の行を、別の行に書いてください".into()) };
    if chain.rels != [Rel::Eq] {
        return Err("格子の漸化式は、左辺 = 右辺 の形の 1 つの式にしてください".into());
    }
    Ok(chain.exprs[1].substitute(&|v| {
        let slot = l.slots.iter().position(|s| *s == Slot::Letter(v.into())).map(|k| var(VARS[k]));
        slot.or_else(|| matches!(&l.shape, Shape::Step { letter, .. } if letter == v).then(|| var(VARS[2])))
    }))
}

impl Cell {
    fn new(row: &Row, l: &Line, text: &str, names: &[String]) -> Result<Cell, String> {
        let e = right_side(l, text)?;
        let table = matches!(l.shape, Shape::Fill | Shape::Edge);
        let ahead = if let Shape::Step { ahead, .. } = l.shape { ahead } else { 0 };
        let build = |lists: bool| -> Result<Cell, String> {
            let none = [];
            let start = matches!(l.shape, Shape::Start(_));
            let g = Gather {
                row,
                names: if table || start { &none } else { names },
                own: table.then_some(l.name.as_str()),
                ahead,
                slots: &l.slots,
                refs: RefCell::default(),
                looks: RefCell::default(),
                lists,
                failed: RefCell::default(),
            };
            let e = g.replace(&e);
            if let Some(m) = g.failed.take() {
                return Err(m);
            }
            let (refs, looks) = (g.refs.take(), g.looks.take());
            let list = row.expanded(&e)?;
            let [e] = list.as_slice() else { return Err(format!("升に入る値は、数 1 つにしてください（この式の値は {} 個の組です）", list.len())) };
            let mut vars: Vec<String> = VARS.iter().map(|v| v.to_string()).collect();
            vars.extend((0..refs.len()).map(|k| format!("#gr{k}")));
            vars.extend((0..looks.len()).map(|k| format!("#gs{k}")));
            let vars: Vec<&str> = vars.iter().map(String::as_str).collect();
            let timed = |p: &Program| p.uses_var_index(2);
            let prog = row.compile(e, &vars)?;
            let timed = timed(&prog) || looks.iter().any(|s| timed(&s.index)) || refs.iter().flat_map(|r| &r.at).any(|p| matches!(p, Pos::At(p) if timed(p)));
            Ok(Cell { prog, refs, looks, timed })
        };
        // 並び s_i は、番号が文字のままでは展開できないことがある
        build(false).or_else(|_| build(true))
    }

    /// 升のかたまりの値。`cells` は番号 [i の並び, j の並び]、`see(見る升, 番号の並び, 書き込む先)` が見る升の値を入れる
    fn eval(&self, row: &Row, cells: [&[f64]; 2], step: f64, see: &mut dyn FnMut(&Ref, &[Vec<f64>], &mut [f64]) -> Result<(), String>) -> Result<Vec<f64>, String> {
        let n = cells[0].len();
        let steps = vec![step; n];
        let base: [&[f64]; 3] = [cells[0], cells[1], &steps];
        let run = |p: &Program| {
            let mut out = vec![0.0; n];
            p.eval_batch_real(&base, &mut out);
            out
        };
        let mut columns: Vec<Vec<f64>> = Vec::with_capacity(self.refs.len() + self.looks.len());
        for r in &self.refs {
            // 式の番号だけ、先に計算しておく
            let at: Vec<Vec<f64>> = r.at.iter().map(|p| if let Pos::At(p) = p { run(p) } else { Vec::new() }).collect();
            let mut out = vec![f64::NAN; n];
            see(r, &at, &mut out)?;
            columns.push(out);
        }
        for s in &self.looks {
            columns.push(run(&s.index).into_iter().map(|k| s.get(row, k)).collect());
        }
        let inputs: Vec<&[f64]> = base.into_iter().chain(columns.iter().map(Vec::as_slice)).collect();
        let mut out = vec![0.0; n];
        self.prog.eval_batch_real(&inputs, &mut out);
        Ok(out)
    }
}

impl Look {
    fn get(&self, row: &Row, k: f64) -> f64 {
        *self.found.borrow_mut().entry(k.to_bits()).or_insert_with(|| {
            // 並びの外の番号は値なし
            item(row, &self.name, k).unwrap_or(f64::NAN)
        })
    }
}

/// 並び・数列の k 番目の値
fn item(row: &Row, name: &str, k: f64) -> Result<f64, String> {
    let list = row.expanded(&Expr::Index { name: name.into(), index: Box::new(Expr::Num(k)) })?;
    let [e] = list.as_slice() else { return Err(format!("{name} の {k} 番目が、数 1 つではありません")) };
    let p = row.compile(e, &[])?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Ok(crate::eval::as_real(out[0]))
}

/// 番号の式の値を整数に（整数でなければ、見る升が無い）
fn whole(v: f64) -> Option<i64> {
    let r = v.round();
    ((v - r).abs() <= 1e-9 && r.abs() < 9e15).then_some(r as i64)
}

// ---------------------------------------------------------------------------
// 段の更新
// ---------------------------------------------------------------------------

/// 端の外の升
#[derive(Debug, Clone, Copy, PartialEq)]
enum Edge {
    Zero,
    Wrap,
    Copy,
}

/// 計算する広さ
#[derive(Debug, Clone, Copy, PartialEq)]
struct Area {
    lo: [i64; 2],
    size: [usize; 2],
    /// 画面に合わせた広さを [`AUTO_WIDTH`] で切ったか
    cut: bool,
}

impl Area {
    fn cells(&self) -> usize {
        self.size[0].saturating_mul(self.size[1])
    }
}

/// ⚙ の整数の値
fn whole_setting(s: &Settings, key: &str) -> Option<i64> {
    let v = s.number(key, f64::NAN).round();
    (v.abs() < 9e15).then_some(v as i64)
}

/// 段の格子の広さ: ⚙ か、行を作った時の表示範囲
fn area_of(s: &Settings, view: &[f64; 6], dims: usize) -> Area {
    let mut out = Area { lo: [0; 2], size: [1; 2], cut: false };
    for (d, keys) in [["i0", "i1"], ["j0", "j1"]].iter().enumerate().take(dims) {
        let (mut a, mut b) = (view[2 * d].ceil().clamp(-9e15, 9e15) as i64, view[2 * d + 1].floor().clamp(-9e15, 9e15) as i64);
        if b - a >= AUTO_WIDTH {
            let middle = a + (b - a) / 2;
            (a, b) = (middle - AUTO_WIDTH / 2, middle + AUTO_WIDTH / 2);
            out.cut |= whole_setting(s, keys[0]).is_none() || whole_setting(s, keys[1]).is_none();
        }
        let (a, b) = (whole_setting(s, keys[0]).unwrap_or(a), whole_setting(s, keys[1]).unwrap_or(b));
        out.lo[d] = a.min(b);
        out.size[d] = (a - b).unsigned_abs() as usize + 1;
    }
    out
}

/// 1 つか、互いに見合う格子の漸化式の全部
struct System {
    /// 1 つ目が描く格子
    names: Vec<String>,
    /// 格子ごとの段の式
    rules: Vec<Cell>,
    /// 格子ごとの初めの段（`first` から `order` 個）
    starts: Vec<Vec<Cell>>,
    first: i64,
    /// 何段前まで見るか
    order: usize,
    ahead: i64,
    dims: usize,
    area: Area,
    edge: Edge,
}

/// 足りない行（描くときは「足す」のボタン、値のときは誤り）
struct Missing {
    text: String,
    rows: Vec<String>,
}

enum Trouble {
    Missing(Missing),
    Error(String),
}

fn error<T>(r: Result<T, String>) -> Result<T, Trouble> {
    r.map_err(Trouble::Error)
}

/// 名前の LaTeX
fn latex(name: &str) -> String {
    if name.chars().count() == 1 { name.into() } else { format!("\\{name} ") }
}

fn letters(l: &Line) -> Vec<String> {
    l.slots.iter().filter_map(|s| if let Slot::Letter(l) = s { Some(l.clone()) } else { None }).collect()
}

impl System {
    fn new(row: &Row, name: &str, s: &Settings) -> Result<System, Trouble> {
        // 右辺が使う、ほかの格子も集める
        let mut names = vec![name.to_string()];
        let mut lines: Vec<(Line, String)> = Vec::new();
        while lines.len() < names.len() {
            let name = names[lines.len()].clone();
            let c = row.claim(&name).ok_or_else(|| Trouble::Error(format!("格子 {name} の段の行がありません")))?;
            let l = line_of(&c).filter(|l| matches!(l.shape, Shape::Step { .. })).ok_or_else(|| Trouble::Error(format!("{name} は格子の漸化式ではありません")))?;
            for other in crate::expand::current_defs().views.iter().filter(|o| line_of(o).is_some_and(|l| matches!(l.shape, Shape::Step { .. })) && !names.contains(&o.names[0])).map(|o| o.names[0].clone()).collect::<Vec<_>>() {
                let e = error(right_side(&l, text_of(&c)))?;
                let used = std::cell::Cell::new(false);
                let g = Gather { row, names: &[other.clone()], own: None, ahead: 0, slots: &[], refs: RefCell::default(), looks: RefCell::default(), lists: false, failed: RefCell::default() };
                g.visit(&e, &used);
                if used.get() {
                    names.push(other);
                }
            }
            lines.push((l, text_of(&c).to_string()));
        }
        let dims = lines[0].0.slots.len();
        if let Some((l, _)) = lines.iter().find(|l| l.0.slots.len() != dims) {
            return Err(Trouble::Error(format!("格子 {name} と {} は、番号の数が違います", l.name)));
        }
        let ahead = if let Shape::Step { ahead, .. } = lines[0].0.shape { ahead } else { 1 };
        let rules: Vec<Cell> = error(lines.iter().map(|(l, t)| Cell::new(row, l, t, &names)).collect())?;
        let order = rules.iter().flat_map(|r| &r.refs).map(|r| if let From::Back { lag, .. } = r.from { lag } else { 1 }).max().unwrap_or(1);
        // 初めの段の行（いちばん小さい番号から続けて order 個）
        let given: Vec<Vec<(i64, Claim)>> = names
            .iter()
            .map(|n| {
                let defs = crate::expand::current_defs();
                let own = |c: &&Claim| line_of(c).is_some_and(|l| l.name == *n);
                let mut v: Vec<(i64, Claim)> = defs.views.iter().filter(own).filter_map(|c| if let Shape::Start(k) = line_of(c)?.shape { Some((k, row.claim(c.name())?)) } else { None }).collect();
                v.sort_by_key(|c| c.0);
                v
            })
            .collect();
        let first = given.iter().filter_map(|v| v.first()).map(|c| c.0).min().unwrap_or(0);
        let need = first..first + order as i64;
        let mut missing = Vec::new();
        let mut starts = Vec::new();
        for ((n, given), (l, _)) in names.iter().zip(&given).zip(&lines) {
            if let Some((k, _)) = given.iter().find(|(k, _)| !need.contains(k)) {
                return Err(Trouble::Error(format!("{n}_{k} は段の行から決まります（{n}_{k}(…) = … の行を消してください。初めの段として要るのは {}）", need.clone().map(|k| format!("{n}_{k}")).collect::<Vec<_>>().join("・"))));
            }
            let mut cells = Vec::new();
            for k in need.clone() {
                let Some((_, c)) = given.iter().find(|g| g.0 == k) else {
                    let v = letters(l);
                    let far = v.iter().map(|v| format!("-\\left|{v}\\right|")).collect::<String>();
                    missing.push((format!("{n}_{k}"), format!("{}_{k}\\left({}\\right)=\\max\\left(0,1{far}\\right)", latex(n), v.join(","))));
                    continue;
                };
                let l = &line_of(c).ok_or_else(|| Trouble::Error("内部エラー: 初めの段の行の形".into()))?;
                if l.slots.len() != dims {
                    return Err(Trouble::Error(format!("{n}_{k} の番号は {dims} つにしてください（段の行と同じ数）")));
                }
                cells.push(error(Cell::new(row, l, text_of(c), &[]))?);
            }
            starts.push(cells);
        }
        if !missing.is_empty() {
            let text = missing.iter().map(|m| format!("{}({})", m.0, letters(&lines[0].0).join(", "))).collect::<Vec<_>>().join(" と ");
            return Err(Trouble::Missing(Missing { text: format!("初めの段がありません: {text} = … の行を足してください"), rows: missing.into_iter().map(|m| m.1).collect() }));
        }
        if let Some(step) = rules.iter().flat_map(|r| &r.refs).find_map(|r| if let From::Fixed { step, .. } = r.from { (!need.contains(&step)).then_some(step) } else { None }) {
            return Err(Trouble::Error(format!("右辺で番号を数で書けるのは、初めの段（{}）だけです（{step} 段目があります）", need.map(|k| k.to_string()).collect::<Vec<_>>().join("・"))));
        }
        let edge = match s.text("edge") {
            Some("wrap") => Edge::Wrap,
            Some("copy") => Edge::Copy,
            _ => Edge::Zero,
        };
        Ok(System { names, rules, starts, first, order, ahead, dims, area: area_of(s, &row.view, dims), edge })
    }

    /// 同じ計算の鍵（描き方の設定は入れない）
    fn key(&self, row: &Row, what: &str, s: &Settings) -> String {
        let own = [&self.names as &dyn std::fmt::Debug, &self.area, &self.edge];
        let base = base_key(row, what, s);
        timing::digest(&[&base, own[0], own[1], own[2]])
    }

    /// 番号 → 升の位置（端の外は、⚙ の「端」のとおり）
    fn inside(&self, axis: usize, v: i64) -> Option<usize> {
        let (lo, n) = (self.area.lo[axis], self.area.size[axis] as i64);
        let k = v.checked_sub(lo)?;
        match self.edge {
            _ if (0..n).contains(&k) => Some(k as usize),
            Edge::Zero => None,
            Edge::Wrap => Some(k.rem_euclid(n) as usize),
            Edge::Copy => Some(k.clamp(0, n - 1) as usize),
        }
    }

    /// 1 区切り（[`CHUNK`] 個の升）進める
    fn advance(&self, row: &Row, run: &mut Run) -> Result<(), String> {
        let cells = self.area.cells();
        let w = self.area.size[0];
        let names = self.names.len();
        if run.next.is_empty() {
            run.next = vec![Vec::new(); names];
            for v in &mut run.next {
                v.try_reserve_exact(cells).map_err(|_| MEMORY.to_string())?;
            }
        }
        let who = run.next.iter().position(|v| v.len() < cells).unwrap_or(0);
        let from = run.next[who].len();
        let to = cells.min(from + CHUNK);
        let is: Vec<f64> = (from..to).map(|k| (self.area.lo[0] + (k % w) as i64) as f64).collect();
        let js: Vec<f64> = (from..to).map(|k| (self.area.lo[1] + (k / w) as i64) as f64).collect();
        let done = run.boards.len();
        let values = if done < self.order {
            self.starts[who][done].eval(row, [&is, &js], (self.first + done as i64) as f64, &mut |_, _, _| Ok(()))?
        } else {
            let mut see = |r: &Ref, at: &[Vec<f64>], out: &mut [f64]| {
                let board: &[f64] = match r.from {
                    From::Back { who, lag } => &run.boards[done - lag][who],
                    From::Fixed { who, step } => &run.boards[(step - self.first) as usize][who],
                    From::Own => return Err("内部エラー: 段の格子の見る升".into()),
                };
                // 向きごとの、升の位置（端の外は None）
                let place = |axis: usize, k: usize, own: usize| match r.at.get(axis) {
                    None => Some(0),
                    Some(Pos::Shift(p)) => self.inside(axis, self.area.lo[axis] + own as i64 + p),
                    Some(Pos::At(_)) => whole(at[axis][k]).and_then(|v| self.inside(axis, v)),
                };
                // 決まった差なら、行ごとに 1 度だけ位置を求める
                if let (Pos::Shift(_), true) = (&r.at[0], !matches!(r.at.get(1), Some(Pos::At(_)))) {
                    let columns: Vec<Option<usize>> = (0..w).map(|x| place(0, 0, x)).collect();
                    let mut k = from;
                    while k < to {
                        let (y, x0) = (k / w, k % w);
                        let end = to.min((y + 1) * w);
                        let line = place(1, 0, y).map(|y| &board[y * w..(y + 1) * w]);
                        for (x, d) in (x0..).zip(&mut out[k - from..end - from]) {
                            *d = match (line, columns[x]) {
                                (Some(l), Some(x)) => l[x],
                                _ => 0.0,
                            };
                        }
                        k = end;
                    }
                    return Ok(());
                }
                for (k, d) in out.iter_mut().enumerate() {
                    let cell = from + k;
                    // 番号の式に値が無ければ、升の値も無い
                    if r.at.iter().zip(at).any(|(p, v)| matches!(p, Pos::At(_)) && whole(v[k]).is_none()) {
                        continue;
                    }
                    *d = match (place(0, k, cell % w), place(1, k, cell / w)) {
                        (Some(x), Some(y)) => board[y * w + x],
                        _ => 0.0,
                    };
                }
                Ok(())
            };
            self.rules[who].eval(row, [&is, &js], (self.first + done as i64 - self.ahead) as f64, &mut see)?
        };
        run.next[who].extend(values);
        if run.next.iter().all(|v| v.len() == cells) {
            let next = std::mem::take(&mut run.next);
            run.push(self, next);
        }
        Ok(())
    }
}

fn base_key(row: &Row, what: &str, s: &Settings) -> String {
    // 描き方だけの項目を変えても計算し直さない
    let drawing = ["color=", "numbers=", "mark=", "play=", "up="];
    let kept: Vec<&str> = s.text.lines().chain(row.settings.text.lines()).filter(|l| !drawing.iter().any(|d| l.starts_with(d))).collect();
    timing::digest(&[&what, &kept, &row.params, &crate::expand::current_defs()])
}

/// 段ごとの計算の途中
#[derive(Default)]
struct Run {
    /// 段ごとの、格子ごとの升の値。もう見ない段は空にする（1 次元は全部残す）
    boards: Vec<Vec<Vec<f64>>>,
    /// 次の段の、計算した所まで
    next: Vec<Vec<f64>>,
    /// ▶ のために残した段（描く格子だけ）。`stride` 段ごと
    kept: Vec<(usize, Vec<f64>)>,
    stride: usize,
    /// 残した段の、前の段から変わった升（多ければ数だけ）
    changed: Vec<(usize, Vec<u32>)>,
    /// 段ごとの合計（描く格子）
    totals: Vec<f64>,
    /// 段の指紋（新しい `order` 段分をつないで見比べる）→ 段
    seen: HashMap<Vec<u64>, usize>,
    prints: Vec<u64>,
    /// 段 `.0` から、`.1` 段ごとに同じ
    cycle: Option<(usize, usize)>,
    /// 前の段からの変わりが、値の大きさの 10⁻⁹ より小さくなった段
    calm: Option<usize>,
}

/// 値の並びの指紋（FNV を 8 バイトずつ）
fn print_of(boards: &[Vec<f64>]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in boards.iter().flatten() {
        let bits = if v.is_nan() { u64::MAX } else { (v + 0.0).to_bits() };
        h = (h ^ bits).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(29);
    }
    h
}

impl Run {
    /// 計算した段の数
    fn len(&self) -> usize {
        self.boards.len()
    }

    fn push(&mut self, sys: &System, next: Vec<Vec<f64>>) {
        let at = self.boards.len();
        let own = &next[0];
        self.totals.push(own.iter().filter(|v| v.is_finite()).sum());
        let last = self.boards.last();
        // 繰り返しと、落ち着いたか（段の番号で変わる式では言えない）
        if self.cycle.is_none() && !sys.rules.iter().any(|r| r.timed) {
            self.prints.push(print_of(&next));
            if self.prints.len() >= sys.order {
                let state = self.prints[self.prints.len() - sys.order..].to_vec();
                // 指紋が同じでも、残してある段なら値を見比べる（すぐ前の段なら必ずある）
                match self.seen.get(&state) {
                    Some(&k) if self.boards[k][0].is_empty() || self.boards[k] == next || next.iter().flatten().any(|v| v.is_nan()) => {
                        self.cycle = Some((k + 1 - sys.order, at - k));
                    }
                    _ => {
                        self.seen.insert(state, at);
                    }
                }
            }
            if let (Some(last), None) = (last, self.calm) {
                let pairs = || last.iter().flatten().zip(next.iter().flatten());
                let size = next.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
                if at >= sys.order && pairs().all(|(a, b)| (a - b).abs() <= 1e-9 * size) {
                    self.calm = Some(at);
                }
            }
        }
        if sys.dims == 2 {
            if self.stride == 0 {
                self.stride = 1;
            }
            if at % self.stride == 0 {
                let marks: Vec<u32> = last.map_or(Vec::new(), |l| l[0].iter().zip(own).enumerate().filter(|(_, (a, b))| a != b && !(a.is_nan() && b.is_nan())).map(|(k, _)| k as u32).collect());
                // 変わった升が多い段は、印を出さないので数だけ
                let many = marks.len() > own.len() / 5;
                self.changed.push((marks.len(), if many { Vec::new() } else { marks }));
                self.kept.push((at, own.clone()));
                if self.kept.len() > 3 && self.kept.len() * own.len() > KEPT_NUMBERS {
                    self.stride *= 2;
                    let stride = self.stride;
                    let mut on = self.kept.iter().map(|k| k.0 % stride == 0).collect::<Vec<_>>().into_iter();
                    self.changed.retain(|_| on.next().unwrap_or(false));
                    self.kept.retain(|k| k.0 % stride == 0);
                }
            }
        }
        self.boards.push(next);
        // もう見ない段の値を捨てる（初めの段は、右辺が a_0(i, j) と見ることがある）
        if sys.dims == 2 && self.boards.len() > 2 * sys.order {
            let old = self.boards.len() - 1 - sys.order;
            if old >= sys.order {
                self.boards[old].iter_mut().for_each(|b| *b = Vec::new());
            }
        }
    }

    /// 段 `at`（0 から）の、描く格子の値
    fn board(&self, at: usize) -> Option<&[f64]> {
        let live = self.boards.get(at)?.first().filter(|b| !b.is_empty()).map(Vec::as_slice);
        live.or_else(|| self.kept.iter().find(|k| k.0 == at).map(|k| k.1.as_slice()))
    }

    /// 落ち着いたか、繰り返しに入ったか
    fn settled(&self) -> bool {
        self.cycle.is_some() || self.calm.is_some()
    }
}

/// 覚えた途中から、`done` が真になるまで時間まで進める。最後まで終わったかも返す
fn proceed<S: Default + 'static>(key: &str, done: impl Fn(&S) -> bool, mut step: impl FnMut(&mut S, &Job) -> Result<(), String>) -> Result<(Rc<S>, bool), String> {
    let mut state = match timing::resume::<Rc<S>>(key) {
        Resumed::Done(s) => {
            timing::save(key, s.clone(), true);
            return Ok((s, true));
        }
        Resumed::Paused(s) => {
            timing::save(key, s.clone(), false);
            return Ok((s, false));
        }
        Resumed::Continue(s) => s.unwrap_or_default(),
    };
    let job = timing::job();
    let mut finished = done(&state);
    if let Some(s) = Rc::get_mut(&mut state) {
        while !finished {
            step(s, &job)?;
            finished = done(s);
            if !finished && job.out_of_time() {
                break;
            }
        }
    }
    timing::save(key, state.clone(), finished);
    Ok((state, finished))
}

// ---------------------------------------------------------------------------
// 端から埋める表
// ---------------------------------------------------------------------------

/// 埋める順: 升 (i, j) は α i + β j 番目のかたまり。1 つずつなら `None`
#[derive(Debug, Clone, Copy, PartialEq)]
struct Order(Option<[i64; 2]>);

/// 端の行 1 つ
struct EdgeLine {
    slots: [Option<i64>; 2],
    cell: Cell,
}

struct Table {
    name: String,
    letters: Vec<String>,
    main: Cell,
    edges: Vec<EdgeLine>,
    /// 左上の番号
    lo: [i64; 2],
    order: Order,
}

/// 計算する表の大きさ（見せる分に、右・下へはみ出して見る分を足したもの）
#[derive(Debug, Clone, Copy)]
struct Size {
    all: [usize; 2],
}

/// 表の計算の途中
#[derive(Default)]
struct Filled {
    values: Vec<f64>,
    known: Vec<bool>,
    /// 埋めたかたまりの数
    fronts: usize,
    /// 値の決まらなかった初めの升と、そこで見た、表の外の升
    lost: Option<([i64; 2], [i64; 2])>,
    /// 2 つの端の行の値が違った升
    clash: Option<([i64; 2], f64, f64)>,
}

impl Table {
    fn new(row: &Row, name: &str) -> Result<Table, String> {
        let c = row.claim(name).ok_or_else(|| format!("表 {name} の行がありません"))?;
        let l = line_of(&c).ok_or("内部エラー: 表の行の形")?;
        // 乱数の機能が先に引き受けた表は、端の行が残らない（同じ名前 D の行は 1 つだけ。文書 25 の FV22「足りない口」）
        if held(&c).is_none() {
            return Err(format!("表 {name} の右辺で乱数を使うときは、乱数の宣言の行（X ∼ …）を、表と端の行より下に書いてください"));
        }
        let main = Cell::new(row, &l, text_of(&c), &[])?;
        let mut edges = Vec::new();
        let defs = crate::expand::current_defs();
        for c in defs.views.iter().filter(|c| line_of(c).is_some_and(|e| e.name == name && e.shape == Shape::Edge)) {
            let Some(c) = row.claim(c.name()) else { continue };
            let Some(e) = line_of(&c) else { continue };
            let slots = [0, 1].map(|k| if let Some(Slot::Fixed(v)) = e.slots.get(k) { Some(*v) } else { None });
            edges.push(EdgeLine { slots, cell: Cell::new(row, &e, text_of(&c), &[])? });
        }
        // 左上の番号: 端の行に書いてある、いちばん小さい番号（片方しか無ければ、もう片方も同じ）
        let least = |axis: usize| edges.iter().filter_map(|e| e.slots[axis]).min();
        let lo = [least(0).or(least(1)).unwrap_or(0), least(1).or(least(0)).unwrap_or(0)];
        let order = Order::of(&main, &edges, name, &letters(&l))?;
        Ok(Table { name: name.into(), letters: letters(&l), main, edges, lo, order })
    }

    fn size(&self, shown: [usize; 2]) -> Size {
        // 上の行の右隣（D(i−1, j+1)）を見る表は、右へはみ出して計算しないと、右端が決まらない
        let refs = || self.main.refs.iter().chain(self.edges.iter().flat_map(|e| &e.cell.refs));
        let shifts: Option<Vec<[i64; 2]>> = refs().map(|r| if let [Pos::Shift(p), Pos::Shift(q)] = r.at[..] { Some([p, q]) } else { None }).collect();
        let mut all = shown;
        if let Some(shifts) = shifts {
            for (a, b) in [(0, 1), (1, 0)] {
                if shifts.iter().all(|s| s[a] < 0 || (s[a] == 0 && s[b] < 0)) {
                    let slope = shifts.iter().filter(|s| s[b] > 0).map(|s| s[b].div_euclid(-s[a]) + i64::from(s[b].rem_euclid(-s[a]) != 0)).max().unwrap_or(0);
                    all[b] = shown[b].saturating_add((slope as usize).saturating_mul(shown[a]));
                    break;
                }
            }
        }
        Size { all }
    }

    /// かたまりの数
    fn fronts(&self, size: &Size) -> usize {
        match self.order.0 {
            Some([a, b]) => a as usize * (size.all[0] - 1) + b as usize * (size.all[1] - 1) + 1,
            None => size.all[0] * size.all[1],
        }
    }

    /// k 番目のかたまりの升（行, 列）
    fn front(&self, size: &Size, k: usize) -> Vec<[usize; 2]> {
        let [rows, cols] = size.all;
        match self.order.0 {
            None => vec![[k / cols, k % cols]],
            Some([0, _]) => (0..rows).map(|r| [r, k]).collect(),
            Some([_, 0]) => (0..cols).map(|c| [k, c]).collect(),
            Some([a, b]) => {
                let (a, b) = (a as usize, b as usize);
                let from = k.saturating_sub(b * (cols - 1)).div_ceil(a);
                (from..rows).take_while(|r| a * r <= k).filter(|r| (k - a * r) % b == 0).map(|r| [r, (k - a * r) / b]).collect()
            }
        }
    }

    /// 升の値を求める式で、かたまりの升をまとめて計算する
    fn eval(&self, row: &Row, size: &Size, cell: &Cell, cells: &[[usize; 2]], f: &mut Filled, outside: &mut [Option<[i64; 2]>]) -> Result<Vec<f64>, String> {
        let [rows, cols] = size.all;
        let number = |axis: usize| cells.iter().map(|c| (self.lo[axis] + c[axis] as i64) as f64).collect::<Vec<f64>>();
        let (is, js) = (number(0), number(1));
        cell.eval(row, [&is, &js], 0.0, &mut |r, at, out| {
            for (k, d) in out.iter_mut().enumerate() {
                let to = [0, 1].map(|axis| match &r.at[axis] {
                    Pos::Shift(p) => Some(self.lo[axis] + cells[k][axis] as i64 + p),
                    Pos::At(_) => whole(at[axis][k]),
                });
                let [Some(i), Some(j)] = to else { continue };
                let (y, x) = (i - self.lo[0], j - self.lo[1]);
                if y < 0 || x < 0 {
                    outside[k].get_or_insert([i, j]);
                    continue;
                }
                if y >= rows as i64 || x >= cols as i64 {
                    // 右・下の外は、順番が後のものだけ誤り
                    if self.order.0.is_none() {
                        return Err(self.not_yet([is[k] as i64, js[k] as i64], [i, j]));
                    }
                    continue;
                }
                let at = y as usize * cols + x as usize;
                if !f.known[at] {
                    return Err(self.not_yet([is[k] as i64, js[k] as i64], [i, j]));
                }
                *d = f.values[at];
            }
            Ok(())
        })
    }

    fn not_yet(&self, own: [i64; 2], to: [i64; 2]) -> String {
        let n = &self.name;
        format!("{n}({}, {}) が見る {n}({}, {}) は、まだ決まっていません（左上から埋めるので、上か左の升だけを見る式にしてください）", own[0], own[1], to[0], to[1])
    }

    /// かたまりを 1 つ埋める
    fn advance(&self, row: &Row, size: &Size, f: &mut Filled) -> Result<(), String> {
        let [rows, cols] = size.all;
        if f.values.is_empty() {
            let n = rows.checked_mul(cols).ok_or(MEMORY)?;
            f.values.try_reserve_exact(n).map_err(|_| MEMORY.to_string())?;
            f.known.try_reserve_exact(n).map_err(|_| MEMORY.to_string())?;
            f.values.resize(n, f64::NAN);
            f.known.resize(n, false);
        }
        let front = self.front(size, f.fronts);
        // 式ごとの升に分ける: 数 2 つの端の行 → 端の行（書いた順）→ 表の行
        let covers = |e: &EdgeLine, c: &[usize; 2]| (0..2).all(|a| e.slots[a].is_none_or(|v| v == self.lo[a] + c[a] as i64));
        let mut left = front.clone();
        let mut found: Vec<([usize; 2], f64, Option<[i64; 2]>)> = Vec::new();
        let single = |e: &&EdgeLine| e.slots.iter().all(Option::is_some);
        for e in self.edges.iter().filter(single).chain(self.edges.iter().filter(|e| !single(e))) {
            let mine: Vec<[usize; 2]> = front.iter().filter(|c| covers(e, c)).copied().collect();
            if mine.is_empty() {
                continue;
            }
            let mut outside = vec![None; mine.len()];
            let values = self.eval(row, size, &e.cell, &mine, f, &mut outside)?;
            for ((c, v), o) in mine.iter().zip(values).zip(outside) {
                left.retain(|l| l != c);
                match found.iter_mut().find(|g| g.0 == *c) {
                    // 角の升に端の行が 2 つある: 値のあるほう（両方あれば先の行）
                    Some(g) if g.1.is_nan() => *g = (*c, v, o),
                    Some(g) => {
                        let one = self.edges.iter().any(|e| single(&e) && covers(e, c));
                        if !one && !v.is_nan() && v != g.1 && f.clash.is_none() {
                            f.clash = Some(([self.lo[0] + c[0] as i64, self.lo[1] + c[1] as i64], g.1, v));
                        }
                    }
                    None => found.push((*c, v, o)),
                }
            }
        }
        for part in left.chunks(CHUNK) {
            let mut outside = vec![None; part.len()];
            let values = self.eval(row, size, &self.main, part, f, &mut outside)?;
            found.extend(part.iter().zip(values).zip(outside).map(|((c, v), o)| (*c, v, o)));
        }
        for (c, v, o) in found {
            let at = c[0] * cols + c[1];
            f.values[at] = v;
            f.known[at] = true;
            if let (true, Some(o), None) = (v.is_nan(), o, f.lost) {
                f.lost = Some(([self.lo[0] + c[0] as i64, self.lo[1] + c[1] as i64], o));
            }
        }
        f.fronts += 1;
        Ok(())
    }

    /// 値の決まらない升があれば、足りない端の行
    fn missing(&self, f: &Filled) -> Option<Missing> {
        let (own, to) = f.lost?;
        let n = &self.name;
        let [a, b] = [&self.letters[0], &self.letters[1]];
        // 表の外を見た向き: 上へ外れたら、その行 D(0, j) が要る
        let mut rows: Vec<(String, String)> = Vec::new();
        let mut ask = |i: &str, j: &str| rows.push((format!("{n}({i}, {j})"), format!("{}\\left({i},{j}\\right)=1", latex(n))));
        let on_edge = self.edges.iter().any(|e| (0..2).all(|k| e.slots[k].is_none_or(|v| v == own[k])));
        if on_edge {
            ask(&own[0].to_string(), &own[1].to_string());
        } else {
            // 左上の角なら、表の行が見る向きの端の行を、まとめて足す
            let looks = |axis: usize| own == self.lo && self.main.refs.iter().any(|r| matches!(r.at[axis], Pos::Shift(p) if p < 0));
            if to[0] < self.lo[0] || looks(0) {
                ask(&own[0].to_string(), b);
            }
            if to[1] < self.lo[1] || looks(1) {
                ask(a, &own[1].to_string());
            }
        }
        let text = rows.iter().map(|r| format!("{} = …", r.0)).collect::<Vec<_>>().join(" と ");
        Some(Missing { text: format!("{n}({}, {}) を決めるのに {n}({}, {}) が要りますが、決まっていません。端の行 {text} を足してください", own[0], own[1], to[0], to[1]), rows: rows.into_iter().map(|r| r.1).collect() })
    }

    fn run(&self, row: &Row, shown: [usize; 2], s: &Settings) -> Result<(Rc<Filled>, Size, bool), String> {
        let size = self.size(shown);
        let key = timing::digest(&[&base_key(row, "fill", s), &self.name, &size.all]);
        let total = self.fronts(&size);
        let (f, done) = proceed::<Filled>(&key, |f| f.fronts >= total, |f, _| self.advance(row, &size, f))?;
        Ok((f, size, done))
    }
}

impl Order {
    /// 見る升が必ず前のかたまりに入る α, β
    fn of(main: &Cell, edges: &[EdgeLine], name: &str, letters: &[String]) -> Result<Order, String> {
        let refs: Vec<&Ref> = main.refs.iter().chain(edges.iter().flat_map(|e| &e.cell.refs)).collect();
        let shift = |r: &Ref, axis: usize| if let Pos::Shift(p) = r.at[axis] { Some(p) } else { None };
        let fits = |a: i64, b: i64| {
            refs.iter().all(|r| match (shift(r, 0), shift(r, 1)) {
                (Some(p), Some(q)) => a * p + b * q < 0,
                // 番号の式がある向きは、使わない順だけ
                (Some(p), None) => b == 0 && p < 0,
                (None, Some(q)) => a == 0 && q < 0,
                (None, None) => false,
            })
        };
        let far = refs.iter().flat_map(|r| [shift(r, 0), shift(r, 1)]).flatten().map(i64::abs).max().unwrap_or(1).min(1000);
        let mut tries = vec![[1, 1], [1, 0], [0, 1], [far + 1, 1], [1, far + 1]];
        tries.extend((1..=8).flat_map(|a| (1..=8).map(move |b| [a, b])));
        if let Some(t) = tries.into_iter().find(|t| fits(t[0], t[1])) {
            return Ok(Order(Some(t)));
        }
        // 番号の式を見る表は、1 つずつ埋めて、見る升が決まっているかを確かめながら進む
        if let Some(r) = refs.iter().find(|r| matches!((shift(r, 0), shift(r, 1)), (Some(p), Some(q)) if p > 0 || (p == 0 && q >= 0))).filter(|_| refs.iter().any(|r| shift(r, 0).is_none() || shift(r, 1).is_none())).or_else(|| {
            refs.iter().find(|r| matches!((shift(r, 0), shift(r, 1)), (Some(p), Some(q)) if p + q >= 0)).filter(|_| refs.iter().all(|r| shift(r, 0).is_some() && shift(r, 1).is_some()))
        }) {
            let text = |k: usize| match shift(r, k).unwrap_or(0) {
                0 => letters[k].clone(),
                p => format!("{} {} {}", letters[k], if p < 0 { "−" } else { "+" }, p.abs()),
            };
            return Err(format!("{name}({}, {}) は、左上から埋める順では、まだ決まっていません（上か左の升だけを見る式にしてください）", text(0), text(1)));
        }
        Ok(Order(None))
    }
}

// ---------------------------------------------------------------------------
// ほかの行からの値
// ---------------------------------------------------------------------------

/// ほかの行の `a_5(2,3)` の値
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let l = held(claim).ok_or("内部エラー: 格子の行の形")?;
    let dims = l.slots.len();
    let Some(index) = of.index.filter(|_| !of.args.is_empty()) else {
        return Err(format!("格子 {0} の値は、段の番号と升の番号を付けて {0}_5({1}) のように書いてください", of.name, if dims == 1 { "2" } else { "2, 3" }));
    };
    if of.args.len() != dims {
        return Err(format!("格子 {} の升の番号は {dims} つです（{} つあります）", of.name, of.args.len()));
    }
    let step = number(x, index, of.name)?;
    let at = of.args.iter().map(|a| number(x, a, of.name)).collect::<Result<Vec<_>, _>>()?;
    with_row(x, of.name, |row, s| {
        let sys = System::new(row, of.name, s).map_err(|t| match t {
            Trouble::Missing(m) => m.text,
            Trouble::Error(e) => e,
        })?;
        let k = step - sys.first;
        if k < 0 {
            return Err(format!("{}_{step} はありません（初めの段は {}）", of.name, sys.first));
        }
        let k = k as usize;
        let places: Option<Vec<usize>> = at.iter().enumerate().map(|(d, v)| v.checked_sub(sys.area.lo[d]).filter(|p| (0..sys.area.size[d] as i64).contains(p)).map(|p| p as usize)).collect();
        let Some(p) = places else {
            let ends = (0..dims).map(|d| format!("{} から {}", sys.area.lo[d], sys.area.lo[d] + sys.area.size[d] as i64 - 1)).collect::<Vec<_>>().join("、");
            return Err(format!("{}_{step}({}) は、計算する広さ（{ends}）の外です（{} の行の ⚙「広さ」で広げられます）", of.name, at.iter().map(i64::to_string).collect::<Vec<_>>().join(", "), of.name));
        };
        let key = sys.key(row, "value", s);
        // 前に求めた続きから。前に求めた段より前の、もう捨てた段なら、初めから
        let mut run = VALUES.with(|v| {
            let mut v = v.borrow_mut();
            let found = v.iter().position(|e| e.0 == key).map(|at| v.remove(at).1);
            found.filter(|r: &Run| r.len() <= k || r.board(k).is_some()).unwrap_or_default()
        });
        let job = timing::job();
        let mut late = false;
        while run.len() <= k {
            sys.advance(row, &mut run)?;
            if run.len() <= k && job.out_of_time() {
                late = true;
                break;
            }
        }
        let out = if late {
            timing::note_unfinished(&format!("{} の n = {} まで", of.name, sys.first + run.len() as i64 - 1));
            f64::NAN
        } else {
            run.board(k).map_or(f64::NAN, |b| b[p.get(1).unwrap_or(&0) * sys.area.size[0] + p[0]])
        };
        VALUES.with(|v| {
            let mut v = v.borrow_mut();
            if v.len() >= VALUES_KEPT {
                v.remove(0);
            }
            v.push((key, run));
        });
        Ok(Some(Val::S(Expr::Num(out))))
    })
}

/// 値のために覚えておく格子の数
const VALUES_KEPT: usize = 4;

thread_local! {
    /// ほかの行の `a_5(2,3)` のための計算（続きの段から進める）
    static VALUES: RefCell<Vec<(String, Run)>> = const { RefCell::new(Vec::new()) };
}

/// ほかの行の `D(2,3)` の値
fn table_value(x: &mut Expander, _: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let [a, b] = of.args else { return Err(format!("表 {0} の値は、番号 2 つを付けて {0}(2, 3) のように書いてください", of.name)) };
    let at = [number(x, a, of.name)?, number(x, b, of.name)?];
    with_row(x, of.name, |row, s| {
        let t = Table::new(row, of.name)?;
        if at[0] < t.lo[0] || at[1] < t.lo[1] {
            return Err(format!("{}({}, {}) はありません（番号は {}, {} から）", of.name, at[0], at[1], t.lo[0], t.lo[1]));
        }
        let p = [0, 1].map(|k| (at[k] - t.lo[k]) as usize);
        let shown = table_size(&t, s, &row.view);
        let (f, size, done) = t.run(row, [shown[0].max(p[0] + 1), shown[1].max(p[1] + 1)], s)?;
        if let Some(m) = t.missing(&f) {
            return Err(m.text);
        }
        if !done {
            timing::note_unfinished(&format!("表 {}", of.name));
        }
        let k = p[0] * size.all[1] + p[1];
        Ok(Some(Val::S(Expr::Num(if f.known.get(k) == Some(&true) { f.values[k] } else { f64::NAN }))))
    })
}

/// 升・段の番号（数かスライダーだけの式）
fn number(x: &mut Expander, e: &Expr, name: &str) -> Result<i64, String> {
    let bad = || format!("{name} の番号は、数かスライダーだけの整数の式にしてください（表にするなら、関数にせず table({name}_5(i, j), 8, 8) のように直に書きます）");
    let e = x.scalar(e)?;
    let p = Program::compile_with(&e, &[], x.params).map_err(|_| bad())?;
    crate::expand::note_params(p.used_params());
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    whole(crate::eval::as_real(out[0])).ok_or_else(bad)
}

/// 式の中の値を求めるときの行（表示範囲と、格子の行の ⚙ の値）
fn with_row<T>(x: &Expander, name: &str, f: impl FnOnce(&Row, &Settings) -> T) -> T {
    let settings = super::settings();
    let space = crate::equation::Space::standard();
    let row = Row { source: "", params: x.params, space: &space, view: crate::expand::view_box(), flat: true, coarse: false, draw: true, settings: &settings };
    f(&row, &settings.of(name))
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 格子の漸化式の行を描く
pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let known = Known { claims: &defs.views, params: row.params, lines: &[] };
    let Some(c) = claim(row.source, &known) else { return Ok(Shaped::No) };
    let Some(l) = held(&c) else { return Ok(Shaped::No) };
    match l.shape {
        Shape::Step { .. } if row.draw => draw_steps(row, l),
        Shape::Fill if row.draw => draw_table(row, l),
        // 初めの段・端の行は、式だけを確かめる（絵は段の行・表の行が描く）
        Shape::Start(_) | Shape::Edge => {
            Cell::new(row, l, row.source, &[])?;
            let owner = &l.name;
            Ok(Shaped::Scene(Scene::new(format!("{}（絵は {owner} の行）", c.label))))
        }
        _ => Ok(Shaped::Scene(Scene::new(c.label))),
    }
}

fn ask(kind: &str, m: Missing) -> Result<Shaped, String> {
    let mut s = Scene::new(kind);
    s.problem = Some(m.text);
    s.actions.push(Action { label: "足りない行を足す".into(), what: Act::AddRows(m.rows) });
    Ok(Shaped::Scene(s))
}

/// 値の色の付け方と、塗る値（大きい値をまとめる・0 を塗らない）
struct Dye {
    paint: Paint,
    /// これより大きい値は、まとめて 1 つの色
    top: Option<f64>,
    /// 0 の升を塗らないか
    blank: bool,
}

impl Dye {
    /// `all` は全部の段の値、`last` は終わりの段の値
    fn new<'a>(all: impl Iterator<Item = &'a f64> + Clone, last: &[f64], color: Color) -> Dye {
        let finite = || all.clone().copied().filter(|v| v.is_finite());
        let whole = |v: f64| v >= 0.0 && v.fract() == 0.0;
        let most = finite().fold(0.0, f64::max);
        let padded = |m: f64| Paint::Class((0..=m as u32).map(f64::from).collect());
        if color == Color::Auto && finite().all(whole) {
            // 0 から続く番号にする（升の番号がそのまま値。0 はいつも薄い灰）
            if most <= CLASS_MOST {
                return Dye { paint: padded(most.max(1.0)), top: None, blank: false };
            }
            // 大きい山が少しだけあるとき（崩れる砂山の初め）は、小さい値の違いが見えるように、大きい値をまとめる
            let big = last.iter().filter(|v| **v > CLASS_MOST).count();
            let small = last.iter().copied().filter(|v| *v <= CLASS_MOST).fold(0.0, f64::max);
            if small >= 1.0 && big * 50 <= last.len() {
                return Dye { paint: padded(small + 1.0), top: Some(small + 1.0), blank: false };
            }
        }
        let paint = Paint::new(finite(), color);
        let blank = !matches!(paint, Paint::Class(_)) && finite().all(|v| v >= 0.0) && finite().any(|v| v == 0.0) && most > 0.0;
        Dye { paint, top: None, blank }
    }

    fn value(&self, v: f64) -> f64 {
        match self.top {
            _ if !v.is_finite() || (self.blank && v == 0.0) => f64::NAN,
            Some(t) if v > t => t,
            _ => v,
        }
    }

    /// 升の番号・値を、そのまま字に書けるか（▶ の間は字を替えられないので、塗りの数を書く）
    fn plain(&self) -> bool {
        match &self.paint {
            Paint::Class(list) => self.top.is_none() && list.iter().enumerate().all(|(k, v)| k as f64 == *v),
            Paint::Value => true,
            Paint::Log => false,
        }
    }

    /// 升の絵。`moving` は ▶ で値が替わるか
    fn board(&self, values: &[f64], place: &Place, write: bool, moving: bool) -> crate::scene::Cells {
        let values: Vec<f64> = values.iter().map(|v| self.value(*v)).collect();
        let write = write && self.top.is_none();
        let mut cells = table::board(&values, place, &self.paint, Vec::new(), write && !moving);
        cells.numbers = write && (!moving || self.plain());
        if let (Some(t), Some(l)) = (self.top, cells.raster.labels.last_mut()) {
            *l = format!("{t} 以上");
        }
        cells
    }

    fn notes(&self, s: &mut Scene) {
        if self.paint == Paint::Log {
            s.note("色は桁の大きさ（対数）");
        }
        if self.blank {
            s.note("0 の升は塗っていません");
        }
    }
}

/// 値の無い升・f64 で正確でない升を知らせる
fn check(values: &[f64], s: &mut Scene) {
    let none = values.iter().filter(|v| !v.is_finite()).count();
    if none > 0 {
        s.note(format!("有限の実数の値が無い升 {none} 個は空白"));
    }
    if values.iter().any(|v| v.is_finite() && v.abs() > 9_007_199_254_740_992.0) {
        s.note("2⁵³ ≈ 9×10¹⁵ を超えた値は近似（上から 15 桁ほど）");
    }
}

/// 番号の見出し（40 個を超えたら飛ばして書く）
pub(crate) fn heads(s: &mut Scene, count: usize, first: i64, at: impl Fn(f64) -> [f64; 2]) {
    let step = count.div_ceil(40).max(1);
    s.labels.extend((0..count).step_by(step).map(|k| {
        let [x, y] = at(k as f64);
        Label { at: [x, y, 0.0], text: (first + k as i64).to_string().replace('-', "−"), role: Role::Aux }
    }));
}

fn draw_steps(row: &Row, l: &Line) -> Result<Shaped, String> {
    let settings = row.settings;
    let sys = match System::new(row, &l.name, settings) {
        Ok(s) => s,
        Err(Trouble::Missing(m)) => return ask(STEPS, m),
        Err(Trouble::Error(e)) => return Err(e),
    };
    let Area { lo, size: [w, h], cut } = sys.area;
    // 1 次元は段を下へ積むので、画面に収まる段数から
    let usual = if sys.dims == 2 { 40 } else { (-row.view[2]).floor().clamp(20.0, 200.0) as i64 };
    let wanted = whole_setting(settings, "steps").unwrap_or(usual).max(0) as usize;
    let least = (wanted + 1).max(sys.order);
    // 段の番号で変わる式は、変わらなくなったとは言えない
    let timed = sys.rules.iter().any(|r| r.timed);
    let settle = settings.on("settle", false) && !timed;
    let key = timing::digest(&[&sys.key(row, "steps", settings), &least, &settle]);
    let done = |r: &Run| if settle { r.settled() } else { r.len() >= least };
    let (run, finished) = proceed::<Run>(&key, done, |r, _| sys.advance(row, r))?;
    let last = run.len();
    let step_of = |k: usize| sys.first + k as i64;
    let mut s = Scene::new("");
    s.keep = vec![("i0".into(), lo[0].to_string()), ("i1".into(), (lo[0] + w as i64 - 1).to_string())];
    if sys.dims == 2 {
        s.keep.extend([("j0".into(), lo[1].to_string()), ("j1".into(), (lo[1] + h as i64 - 1).to_string())]);
    }
    s.keep.push(("steps".into(), wanted.to_string()));
    let shape = if sys.dims == 2 { format!("{w} × {h} の升") } else { format!("横に {w} 個の升") };
    s.kind = format!("{STEPS}（{shape}、n = {} 〜 {}）", sys.first, step_of(last.max(1) - 1));
    if !finished {
        timing::note_unfinished(&format!("n = {} まで", step_of(last) - 1));
    }
    if last == 0 {
        return Ok(Shaped::Scene(s));
    }
    let color = Color::read(settings.text("color"));
    let latest = run.board(last - 1).unwrap_or(&[]);
    let write = |dye: &Dye| match (&dye.paint, settings.text("numbers")) {
        // 0 と 1 だけの升に数を書いても、色と同じことしか分からない
        (Paint::Class(l), None) => l.len() > 2,
        _ => settings.on("numbers", true),
    };
    let mut frames = None;
    if sys.dims == 2 {
        // 間引いた段に、終わりの段を足す
        let mut kept: Vec<(usize, &[f64])> = run.kept.iter().map(|(k, v)| (*k, v.as_slice())).collect();
        if kept.last().is_none_or(|k| k.0 != last - 1) {
            kept.push((last - 1, latest));
        }
        let dye = Dye::new(kept.iter().flat_map(|k| k.1), latest, color);
        let place = Place::plane(lo, w, h);
        s.cells = Some(dye.board(latest, &place, write(&dye), true));
        let all: Vec<f64> = kept.iter().flat_map(|k| k.1).map(|v| dye.value(*v)).collect();
        let times: Vec<f64> = kept.iter().map(|k| step_of(k.0) as f64).collect();
        let texts = times.iter().map(|t| format!("n = {t}").replace('-', "−")).collect();
        let mut f = table::steps("n", times, kept.len() - 1, &all, &dye.paint, texts);
        marks(&mut s, &mut f, &run, &sys, kept.len());
        frames = Some(f);
        if run.stride > 1 {
            s.note(format!("▶ は {} 段ごと（計算は 1 段ずつ）", run.stride));
        }
        check(latest, &mut s);
        dye.notes(&mut s);
    } else {
        let up = settings.on("up", false);
        // 下の行から並べる
        let order: Vec<usize> = if up { (0..last).collect() } else { (0..last).rev().collect() };
        let mut all = Vec::new();
        all.try_reserve_exact(last * w).map_err(|_| MEMORY.to_string())?;
        order.iter().for_each(|k| all.extend_from_slice(run.board(*k).unwrap_or(&[])));
        let dye = Dye::new(all.iter(), &all, color);
        let y = |k: f64| if up { sys.first as f64 + k } else { -(sys.first as f64 + k) };
        let bottom = if up { sys.first } else { step_of(last) - 1 };
        let place = Place {
            w,
            h: last,
            corner: [lo[0] as f64, if up { y(0.0) } else { y(last as f64 - 1.0) }],
            index: Some(CellIndex { first: [lo[0], bottom], right: [1, 0], up: [0, if up { 1 } else { -1 }] }),
        };
        let play = settings.on("play", true) && last > 1;
        // 順に見せる ▶ では升の数は変わらないので、字を渡しておける（色が桁の大きさの表でも、▶ の間に数が出る）
        let cells = dye.board(&all, &place, write(&dye), false);
        if play {
            let ranks: Vec<usize> = order.iter().flat_map(|k| std::iter::repeat_n(*k, w)).collect();
            frames = Some(table::reveal(&cells, &ranks, last, sys.first, "n"));
        }
        s.cells = Some(cells);
        heads(&mut s, last, sys.first, |k| [lo[0] as f64 - 1.0, y(k)]);
        heads(&mut s, w, lo[0], |k| [lo[0] as f64 + k, y(-1.0)]);
        s.note(if up { "横が升の番号、下から上へ段 n" } else { "横が升の番号、上から下へ段 n" });
        check(&all, &mut s);
        dye.notes(&mut s);
    }
    if let Some((from, period)) = run.cycle {
        let n = step_of(from);
        s.note(if period == 1 { format!("n = {n} から変わりません") } else { format!("n = {n} から {period} 段ごとに同じ形を繰り返します") });
    } else if let Some(k) = run.calm.filter(|_| settle) {
        s.note(format!("n = {} で、1 段の変わりが値の 10⁻⁹ より小さくなったので止めました", step_of(k)));
    }
    if settings.on("settle", false) && timed {
        s.note(format!("右辺に段の番号があるので、⚙ の段の数 {wanted} まで計算しました"));
    }
    // 端の外を 0 とみなした影響が出る所まで広がったか
    let border = |k: usize| k % w == 0 || k % w == w - 1 || (sys.dims == 2 && (k / w == 0 || k / w == h - 1));
    if sys.edge == Edge::Zero && latest.iter().enumerate().any(|(k, v)| *v != 0.0 && border(k)) {
        s.note("端の外の升は 0 とみなしています（⚙「端の外」「広さ」）");
    }
    if cut {
        s.note(format!("広さは {AUTO_WIDTH} 個まで（⚙「広さ」で、いくつにも広げられます）"));
    }
    s.graphs.push(MiniSeries {
        title: format!("{} の値の合計", sys.names[0]),
        xs: (0..last).map(|k| step_of(k) as f64).collect(),
        series: vec![Series { name: String::new(), ys: run.totals.clone() }],
        log: [false; 2],
        follow: if frames.is_some() { Follow::Frames } else { Follow::None },
    });
    s.frames = frames;
    Ok(Shaped::Scene(s))
}

/// 段ごとに、前の段から変わった升に点を打つ（⚙「変わった升に印」。自動では、変わる升が少ない絵だけ）
fn marks(s: &mut Scene, f: &mut Frames, run: &Run, sys: &System, count: usize) {
    let choice = crate::views::settings();
    let choice = choice.text("mark");
    let cells = sys.area.cells();
    let share = run.changed.iter().skip(1).map(|c| c.0).max().unwrap_or(0) * 10 <= cells;
    if choice == Some("off") || (choice != Some("on") && !share) || run.changed.iter().all(|c| c.1.is_empty()) {
        return;
    }
    let w = sys.area.size[0];
    let (mut points, mut shown) = (Vec::new(), Vec::new());
    for k in 0..count {
        let list = run.changed.get(k).map_or(&[][..], |c| c.1.as_slice());
        shown.extend([points.len() as f64, list.len() as f64]);
        points.extend(list.iter().map(|c| [(sys.area.lo[0] + (*c as usize % w) as i64) as f64, (sys.area.lo[1] + (*c as usize / w) as i64) as f64, 0.0]));
    }
    let at = s.point(Layer::new(Role::Result, &points).named("前の段から変わった升"));
    f.tracks.push(Track { target: Target::Points(at), part: Part::Shown, data: shown });
}

/// 見せる表の大きさ（端の行も入れる）: ⚙ か、行を作った時の表示範囲
fn table_size(t: &Table, s: &Settings, view: &[f64; 6]) -> [usize; 2] {
    let auto = |end: f64, lo: i64| (end.floor().clamp(-1e15, 1e15) as i64 - lo + 1).clamp(8, AUTO_WIDTH);
    let [rows, cols] = [auto(-view[2], t.lo[0]), auto(view[1], t.lo[1])];
    [whole_setting(s, "rows").unwrap_or(rows).max(1) as usize, whole_setting(s, "cols").unwrap_or(cols).max(1) as usize]
}

fn draw_table(row: &Row, l: &Line) -> Result<Shaped, String> {
    let settings = row.settings;
    let t = Table::new(row, &l.name)?;
    let [rows, cols] = table_size(&t, settings, &row.view);
    let (f, size, done) = t.run(row, [rows, cols], settings)?;
    if let Some(m) = t.missing(&f) {
        return ask(FILL, m);
    }
    let mut s = Scene::new(format!("{FILL}（{rows} 行 {cols} 列）"));
    s.keep = vec![("rows".into(), rows.to_string()), ("cols".into(), cols.to_string())];
    let filled = f.known.iter().filter(|k| **k).count();
    if !done {
        timing::note_unfinished(&format!("表の {} マスまで", timing::count_text(filled as f64)));
    }
    if filled == 0 {
        return Ok(Shaped::Scene(s));
    }
    // 下の行から並べる
    let at = |r: usize, c: usize| r * size.all[1] + c;
    let mut values = Vec::new();
    values.try_reserve_exact(rows.saturating_mul(cols)).map_err(|_| MEMORY.to_string())?;
    (0..rows).rev().for_each(|r| values.extend_from_slice(&f.values[at(r, 0)..at(r, cols)]));
    if done {
        check(&values, &mut s);
    }
    let color = Color::read(settings.text("color"));
    let dye = Dye::new(values.iter(), &values, color);
    let place = Place::matrix(t.lo, rows, cols);
    let play = settings.text("play").unwrap_or("auto");
    let moving = play != "none" && rows * cols > 1;
    let cells = dye.board(&values, &place, settings.on("numbers", true), false);
    if moving {
        let [a, b] = match (play, t.order.0) {
            ("rows", _) | (_, None) => [1, 0],
            ("cols", _) => [0, 1],
            (_, Some(o)) => o,
        };
        let ranks: Vec<usize> = (0..rows).rev().flat_map(|r| (0..cols).map(move |c| a as usize * r + b as usize * c)).collect();
        let [i, j] = [&t.letters[0], &t.letters[1]];
        let part = |k: i64, v: &String| match k { 0 => None, 1 => Some(v.clone()), k => Some(format!("{k}{v}")) };
        let name = [part(a, i), part(b, j)].into_iter().flatten().collect::<Vec<_>>().join(" + ");
        s.frames = Some(table::reveal(&cells, &ranks, a as usize * (rows - 1) + b as usize * (cols - 1) + 1, a * t.lo[0] + b * t.lo[1], &name));
    }
    s.cells = Some(cells);
    heads(&mut s, rows, t.lo[0], |k| [t.lo[1] as f64 - 1.0, -(t.lo[0] as f64 + k)]);
    heads(&mut s, cols, t.lo[1], |k| [t.lo[1] as f64 + k, -(t.lo[0] as f64 - 1.0)]);
    s.note(format!("行 {} は上から下へ、列 {} は左から右へ", t.letters[0], t.letters[1]));
    if let Some((c, a, b)) = f.clash {
        s.note(format!("{}({}, {}) は 2 つの端の行で値が違います（{} と {}）。先に書いた行の値にしました", t.name, c[0], c[1], table::number_text(a), table::number_text(b)));
    }
    dye.notes(&mut s);
    Ok(Shaped::Scene(s))
}
