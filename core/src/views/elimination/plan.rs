//! 掃き出しの手順（文書 37 の LN3）: どの行列を掃き出すかを行から読み（[`Problem`]）、1 手ずつの行列・基本行列・倍率を作る（[`Plan`]）。
//!
//! 利用者の選んだ手（⚙ の値 `ops`。`s0,1` は 1 行目と 2 行目の入れ替え、`m1,1/3` は 2 行目を 1/3 倍、`a2,0,-2` は 3 行目に 1 行目の −2 倍を足す）を
//! 先に当て、続きは自動で進める。

use fieldnum::elimination::{self as elim, Arith, Goal, Grid, Step};

use super::values::{on, read_rat, split, Fractions, Numbers, Shown, Split, BIG};
use crate::equation::matrix_label;
use crate::expand::linalg::Mat;
use crate::parser::{BinOp, Expr, Rel};
use crate::views::Row;

/// ⚙ の鍵
pub(super) const GOAL: &str = "elimgoal";
pub(super) const BESIDE: &str = "elimbeside";
pub(super) const OPS: &str = "elimops";
pub(super) const AT: &str = "elimat";

/// 行の番号 ①・②・…
pub(super) fn circled(k: usize) -> String {
    char::from_u32('①' as u32 + k as u32).filter(|_| k < 20).map_or_else(|| format!("({})", k + 1), String::from)
}

/// 右に並べたもの
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Right {
    /// 無し（行列だけ）
    Nothing,
    /// 連立方程式の右辺 1 列
    Vector,
    /// 単位行列
    Identity,
    /// ほかの行列
    Matrix,
}

/// 掃き出す行列
#[derive(Debug, Clone)]
pub(super) struct Problem {
    /// 呼び名（「A」・「[A∣b]」）
    pub label: String,
    /// 成分の式（文字の場合分けに使う。並べた後）
    pub items: Vec<Expr>,
    pub rows: usize,
    pub cols: usize,
    /// ピボットを探す列の数（残りは右に並べたもの）
    pub lead: usize,
    pub right: Right,
    /// 分解の行なら、その種類
    pub split: Option<Split>,
    /// 分解の部品の、行に書いた名前（「L₁」。[`Split::names`] の順）
    pub names: Vec<String>,
    /// 初めから決まっている行き先
    pub goal: Option<Goal>,
    pub numbers: Numbers,
}

/// 式が数とスライダーの行列なら、その行・列・成分の式
fn items(row: &Row, e: &Expr) -> Result<Option<(usize, usize, Vec<Expr>)>, String> {
    let Some((r, c, v)) = crate::expand::matrix_value(e, row.params)? else { return Ok(None) };
    crate::expand::note_names(&v);
    Ok(crate::expand::numbers(&v, row.params).is_some().then_some((r, c, v)))
}

type Table = (usize, usize, Vec<Expr>);

fn beside((r, c, a): Table, (s, d, b): &Table) -> Table {
    debug_assert_eq!(r, *s);
    let all = (0..r).flat_map(|i| a[i * c..(i + 1) * c].iter().chain(&b[i * d..(i + 1) * d]).cloned().collect::<Vec<_>>()).collect();
    (r, c + d, all)
}

fn identity(n: usize) -> Table {
    (n, n, Mat::identity(n).items)
}

impl Problem {
    fn new(row: &Row, label: String, table: Table, lead: usize, right: Right) -> Option<Problem> {
        let (rows, cols, items) = table;
        let numbers = Numbers::read(rows, cols, &items, row.params)?;
        Some(Problem { label, items, rows, cols, lead, right, split: None, names: Vec::new(), goal: None, numbers })
    }

    /// 行列 1 つの行（⚙ で単位行列を並べたものも）
    pub(super) fn matrix(row: &Row, e: &Expr) -> Result<Option<Problem>, String> {
        let Some(t) = items(row, e)? else { return Ok(None) };
        let label = matrix_label(e);
        let (rows, cols) = (t.0, t.1);
        Ok(if row.settings.text(BESIDE) == Some("I") {
            Problem::new(row, format!("[{label}∣I]"), beside(t, &identity(rows)), cols, Right::Identity)
        } else {
            Problem::new(row, label, t, cols, Right::Nothing)
        })
    }

    /// $[A\mid b]$・$[A\mid I]$・$[A\mid B]$
    pub(super) fn joined(row: &Row, args: &[Expr]) -> Result<Option<Problem>, String> {
        let Some((first, rest)) = args.split_first() else { return Ok(None) };
        let Some((rows, lead, _)) = items(row, first)? else { return Ok(None) };
        let Some(all) = items(row, &Expr::Op { op: "beside".into(), args: args.to_vec() })? else { return Ok(None) };
        let own = |n: &str| row.params.contains_key(n) || crate::expand::is_defined(n);
        let unit = matches!(rest, [Expr::Var(n)] if matches!(n.as_str(), "I" | "E") && !own(n));
        let right = if unit { Right::Identity } else if all.1 == lead + 1 { Right::Vector } else { Right::Matrix };
        let label = format!("[{}]", args.iter().map(|e| if unit && *e == rest[0] { "I".into() } else { matrix_label(e) }).collect::<Vec<_>>().join("∣"));
        debug_assert_eq!(rows, all.0);
        Ok(Problem::new(row, label, all, lead, right))
    }

    /// $A\mathbf x=\mathbf b$（`x` は決めていない名前か、座標を並べたベクトル）
    pub(super) fn equation(row: &Row, left: &Expr, right: &Expr) -> Result<Option<Problem>, String> {
        let Expr::Bin(BinOp::Mul, m, v) = left else { return Ok(None) };
        let unknown = match &**v {
            Expr::Var(n) => matches!(n.as_str(), "x" | "vec_x") && !row.params.contains_key(n) && !crate::expand::is_defined(n),
            Expr::Tuple(c) | Expr::Matrix { cols: 1, items: c, .. } => c.iter().enumerate().all(|(k, e)| matches!(e, Expr::Var(n) if ["x", "y", "z"].get(k) == Some(&n.as_str()))),
            _ => false,
        };
        if !unknown {
            return Ok(None);
        }
        let (Some(a), Some(b)) = (items(row, m)?, items(row, right)?) else { return Ok(None) };
        if b.1 != 1 || a.0 != b.0 {
            return Ok(None);
        }
        let lead = a.1;
        if matches!(&**v, Expr::Tuple(c) | Expr::Matrix { items: c, .. } if c.len() != lead) {
            return Ok(None);
        }
        Ok(Problem::new(row, format!("[{}∣{}]", matrix_label(m), if matches!(right, Expr::Var(_)) { matrix_label(right) } else { "b".into() }), beside(a, &b), lead, Right::Vector))
    }

    /// 1 次式の連立 $x+2y=3,\ 2x-y=1$（座標は x・y・z。使っている所まで）
    pub(super) fn system(row: &Row, chains: &[crate::parser::Chain]) -> Result<Option<Problem>, String> {
        const NAMES: [&str; 3] = ["x", "y", "z"];
        if chains.len() < 2 || chains.iter().any(|c| c.rels != [Rel::Eq]) {
            return Ok(None);
        }
        let mut sides = Vec::new();
        for c in chains {
            let whole = Expr::Bin(BinOp::Sub, Box::new(c.exprs[0].clone()), Box::new(c.exprs[1].clone()));
            sides.push(crate::expand::expand(&whole, row.params)?);
        }
        let Some(n) = NAMES.iter().rposition(|n| sides.iter().any(|e| e.uses_var(n))).map(|k| k + 1) else { return Ok(None) };
        let mut all = Vec::new();
        for e in &sides {
            for v in &NAMES[..n] {
                let Ok(d) = crate::diff::diff(e, v) else { return Ok(None) };
                if NAMES.iter().any(|w| d.uses_var(w)) {
                    return Ok(None);
                }
                all.push(d);
            }
            // 右辺は −(座標を 0 にした値)
            let at0 = e.substitute(&|v| NAMES.contains(&v).then_some(Expr::Num(0.0)));
            all.push(match crate::expand::expand(&at0, row.params)? {
                Expr::Num(v) => Expr::Num(0.0 - v),
                e => crate::diff::neg(e),
            });
        }
        crate::expand::note_names(&all);
        if crate::expand::numbers(&all, row.params).is_none() {
            return Ok(None);
        }
        Ok(Problem::new(row, "[A∣b]".into(), (sides.len(), n + 1, all), n, Right::Vector))
    }
}

/// ある時の行列（文と値）
#[derive(Debug, Clone)]
pub(super) struct Board {
    pub text: Vec<String>,
    pub value: Vec<f64>,
}

/// 手の種類（図を動かすため）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Swap(usize, usize),
    Scale(usize, f64),
    Add { to: usize, from: usize, c: f64 },
}

/// 1 手
#[derive(Debug, Clone)]
pub(super) struct Move {
    pub kind: Kind,
    /// ⚙ の値での書き方
    pub code: String,
    /// 「② ← ② − 2×①」
    pub say: String,
    /// $\det$ が何倍になるか
    pub factor: String,
    /// ここまでの倍率
    pub total: String,
    /// 基本行列
    pub elementary: Vec<String>,
    /// ここまでの積 $E_k\cdots E_1$
    pub product: Vec<String>,
    pub after: Board,
}

/// 手順の全部
#[derive(Debug, Clone)]
pub(super) struct Plan {
    pub start: Board,
    pub moves: Vec<Move>,
    /// ピボットの列（終わりの行列の）
    pub pivots: Vec<usize>,
    /// 自分で選んだ手の数
    pub own: usize,
    /// 正方行列の $\det$
    pub det: Option<String>,
    /// 分かったこと（解の形・階数・部分空間・分解）
    pub notes: Vec<String>,
    /// 解（連立方程式で、あるとき）: 特解と、核の向き
    pub answer: Option<(Vec<f64>, Vec<Vec<f64>>)>,
    /// 特解の文「(2/3, 1)」
    pub place: String,
}

fn board<F: Shown>(f: &F, g: &Grid<F::E>) -> Board {
    Board { text: g.a.iter().map(|e| f.text(e)).collect(), value: g.a.iter().map(|e| f.value(e)).collect() }
}

/// 掛ける数の文（−2 × ①・① だけ）
fn times<F: Shown>(f: &F, c: &F::E, row: usize) -> String {
    if *c == f.one() { circled(row) } else { format!("{}×{}", f.text(c), circled(row)) }
}

fn say<F: Shown>(f: &F, s: &Step<F::E>) -> String {
    match s {
        Step::Swap(i, j) => format!("{} ↔ {}", circled(*i), circled(*j)),
        Step::Scale(i, c) => format!("{} ← {}×{}", circled(*i), f.text(c), circled(*i)),
        Step::Add { to, from, c } => {
            let minus = f.value(c) < 0.0;
            let size = if minus { f.neg(c) } else { c.clone() };
            format!("{} ← {} {} {}", circled(*to), circled(*to), if minus { "−" } else { "+" }, times(f, &size, *from))
        }
    }
}

fn code<F: Shown>(f: &F, s: &Step<F::E>) -> String {
    let number = |c: &F::E| f.text(c).replace('−', "-");
    match s {
        Step::Swap(i, j) => format!("s{i},{j}"),
        Step::Scale(i, c) => format!("m{i},{}", number(c)),
        Step::Add { to, from, c } => format!("a{to},{from},{}", number(c)),
    }
}

/// ⚙ の値 `ops` を読む（行の数に合わない手・0 倍は誤り）
fn own_steps<F: Shown>(f: &F, text: &str, rows: usize) -> Result<Vec<Step<F::E>>, String> {
    let mut out = Vec::new();
    for t in text.split(';').map(str::trim).filter(|t| !t.is_empty()) {
        let bad = || format!("選んだ手「{t}」が、この行列では使えません（「手を自動に戻す」で消せます）");
        let (kind, rest) = t.split_at(t.chars().next().map_or(0, char::len_utf8));
        let v: Vec<&str> = rest.split(',').collect();
        let line = |k: usize| v.get(k).and_then(|s| s.trim().parse::<usize>().ok()).filter(|i| *i < rows).ok_or_else(bad);
        let number = |k: usize| v.get(k).and_then(|s| f.read(s)).ok_or_else(bad);
        out.push(match (kind, v.len()) {
            ("s", 2) if line(0)? != line(1)? => Step::Swap(line(0)?, line(1)?),
            ("m", 2) => {
                let c = number(1)?;
                if f.value(&c) == 0.0 {
                    return Err("行を 0 倍すると元に戻せないので、行の操作になりません".into());
                }
                Step::Scale(line(0)?, c)
            }
            ("a", 3) if line(0)? != line(1)? => Step::Add { to: line(0)?, from: line(1)?, c: number(2)? },
            _ => return Err(bad()),
        });
    }
    Ok(out)
}

fn vector<F: Shown>(f: &F, v: &[F::E]) -> String {
    format!("({})", v.iter().map(|e| f.text(e)).collect::<Vec<_>>().join(", "))
}

fn matrix_text<F: Shown>(f: &F, g: &Grid<F::E>) -> String {
    format!("({})", (0..g.rows).map(|i| g.row(i).iter().map(|e| f.text(e)).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; "))
}

/// 媒介変数の名前（1 つなら s、2 つ目から t, u, …）
fn letters(n: usize) -> Vec<String> {
    (0..n).map(|k| ["s", "t", "u", "v"].get(k).map_or_else(|| format!("s{}", k + 1), |s| s.to_string())).collect()
}

/// $\mathbf x=$ 特解 ＋ 核 の文
fn general<F: Shown>(f: &F, x: &[F::E], kernel: &[Vec<F::E>]) -> String {
    let mut out = if kernel.is_empty() || x.iter().any(|e| !f.is_zero(e)) { vector(f, x) } else { String::new() };
    for (v, n) in kernel.iter().zip(letters(kernel.len())) {
        if !out.is_empty() {
            out += " + ";
        }
        out += &format!("{n}{}", vector(f, v));
    }
    out
}

/// 行の組み合わせの文 $y$（「③ − 2×①」）
fn combination<F: Shown>(f: &F, y: &[F::E]) -> String {
    let mut out = String::new();
    // 1 倍の行から書く（後ろの行が主）
    for (k, c) in y.iter().enumerate().rev().filter(|(_, c)| !f.is_zero(c)) {
        let minus = f.value(c) < 0.0;
        let size = if minus { f.neg(c) } else { c.clone() };
        out += match (out.is_empty(), minus) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        };
        out += &times(f, &size, k);
    }
    out
}

fn span<F: Shown>(f: &F, v: &[Vec<F::E>]) -> String {
    if v.is_empty() { "{0}".into() } else { format!("span{{{}}}", v.iter().map(|v| vector(f, v)).collect::<Vec<_>>().join(", ")) }
}

fn build<F: Shown>(f: &F, g: &Grid<F::E>, p: &Problem, goal: Goal, ops: &str, exact: bool) -> Result<Plan, String> {
    let mut now = g.clone();
    let mut steps = if p.split.is_some() { Vec::new() } else { own_steps(f, ops, g.rows)? };
    let own = steps.len();
    for s in &steps {
        s.apply(f, &mut now).ok_or(BIG)?;
    }
    let mut notes = Vec::new();
    let eq = if exact { "=" } else { "≈" };
    // 分解の行は、その分解の手順で（行を入れ替えない A = LU を、入れ替えのある手順で見せない）
    let pivots = match p.split {
        Some(how) => {
            let parts = split(f, g, how).ok_or(BIG)??;
            notes.extend(p.names.iter().zip(&parts).map(|(n, m)| format!("{n} {eq} {}", matrix_text(f, m))));
            match how {
                Split::Lu | Split::Ldl => {
                    let l = &parts[0];
                    for j in 0..l.cols {
                        for i in j + 1..l.rows {
                            if !f.is_zero(l.at(i, j)) {
                                steps.push(Step::Add { to: i, from: j, c: f.neg(l.at(i, j)) });
                            }
                        }
                    }
                    elim::reduce(f, g, p.lead, Goal::Echelon).ok_or(BIG)?.pivots
                }
                _ => {
                    let r = elim::reduce(f, g, p.lead, if how == Split::Cr { Goal::Reduced } else { Goal::Echelon }).ok_or(BIG)?;
                    steps = r.steps;
                    r.pivots
                }
            }
        }
        None => {
            let r = elim::reduce(f, &now, p.lead, goal).ok_or(BIG)?;
            steps.extend(r.steps);
            r.pivots
        }
    };
    // 1 手ずつ
    let (mut now, mut product, mut total) = (g.clone(), Grid::identity(f, g.rows), f.one());
    let mut moves = Vec::with_capacity(steps.len());
    for s in &steps {
        s.apply(f, &mut now).ok_or(BIG)?;
        s.apply(f, &mut product).ok_or(BIG)?;
        for e in now.a.iter_mut().filter(|e| f.is_zero(e)) {
            *e = f.zero();
        }
        total = f.mul(&total, &s.factor(f)).ok_or(BIG)?;
        moves.push(Move {
            kind: match s {
                Step::Swap(i, j) => Kind::Swap(*i, *j),
                Step::Scale(i, c) => Kind::Scale(*i, f.value(c)),
                Step::Add { to, from, c } => Kind::Add { to: *to, from: *from, c: f.value(c) },
            },
            code: code(f, s),
            say: say(f, s),
            factor: f.text(&s.factor(f)),
            total: f.text(&total),
            elementary: board(f, &s.elementary(f, g.rows).ok_or(BIG)?).text,
            product: board(f, &product).text,
            after: board(f, &now),
        });
    }
    let left = g.pick(&(0..p.lead).collect::<Vec<_>>());
    let det = if left.rows == left.cols { Some(f.text(&elim::det(f, &left).ok_or(BIG)?)) } else { None };
    let (mut answer, mut place) = (None, String::new());
    let name = if p.right == Right::Nothing { p.label.clone() } else { p.label.trim_start_matches('[').split('∣').next().unwrap_or("A").to_string() };
    match p.right {
        Right::Vector => {
            let s = elim::solve(f, &left, &g.pick(&[p.lead])).ok_or(BIG)?;
            match (&s.particular, &s.contradiction) {
                (Some(x), _) => {
                    let count = match s.kernel.len() {
                        0 => "解は 1 つ".to_string(),
                        k => format!("解は無数（自由な変数 {k} つ）"),
                    };
                    notes.push(format!("{count}: x {eq} {}", general(f, &x.a, &s.kernel)));
                    notes.push(format!("rank {name} = rank {} = {}", p.label, s.rank));
                    place = vector(f, &x.a);
                    answer = Some((x.a.iter().map(|e| f.value(e)).collect(), s.kernel.iter().map(|v| v.iter().map(|e| f.value(e)).collect()).collect()));
                }
                (None, Some(y)) => {
                    // 組み合わせた行の右辺
                    let v = (0..g.rows).try_fold(f.zero(), |t, i| f.add(&t, &f.mul(&y[i], g.at(i, p.lead))?)).ok_or(BIG)?;
                    notes.push(format!("解なし: {} が 0 {eq} {} になる（矛盾）", combination(f, y), f.text(&v)));
                    notes.push(format!("rank {name} = {} < rank {} = {}", s.rank, p.label, s.augmented));
                }
                _ => {}
            }
        }
        Right::Identity if left.rows == left.cols => notes.push(match elim::left_inverse(f, &left).ok_or(BIG)? {
            Some(b) => format!("右側が逆行列: {name}⁻¹ {eq} {}", matrix_text(f, &b)),
            None => format!("左側が単位行列にならない（rank {name} = {} < {}）ので、逆行列はない", pivots.len(), left.rows),
        }),
        Right::Identity => notes.push(match elim::left_inverse(f, &left).ok_or(BIG)? {
            Some(b) => format!("右側の上 {} 行が左逆行列の 1 つ: {}", left.cols, matrix_text(f, &b)),
            None => format!("rank {name} = {}。列が 1 次独立でないので、左逆行列はない", pivots.len()),
        }),
        Right::Nothing | Right::Matrix => {
            let s = elim::subspaces(f, &left).ok_or(BIG)?;
            notes.push(format!("rank {name} = {}{}", s.rows.len(), det.as_ref().map_or(String::new(), |d| format!("、det {name} {eq} {d}"))));
            notes.push(format!("行空間 {}、核 {}", span(f, &s.rows), span(f, &s.kernel)));
            notes.push(format!("列空間 {}、左の核 {}", span(f, &s.columns), span(f, &s.left)));
        }
    }
    if p.right == Right::Nothing && left.rows == left.cols && left.rows > 1 && !moves.is_empty() && p.split.is_none() {
        notes.push("行の操作は固有値を変えるので、階段形の対角は固有値ではない".into());
    }
    if !exact {
        notes.push(format!("成分が分数で表せないので小数の計算（最大の成分の {:e} 倍より小さい数を 0 とみなした近似）", crate::linalg::RANK_TOL).replace("e-", "×10^−").replace("1×", ""));
    }
    Ok(Plan { start: board(f, g), moves, pivots, own, det, notes, answer, place })
}

impl Plan {
    pub(super) fn new(row: &Row, p: &Problem) -> Result<Plan, String> {
        let goal = p.goal.unwrap_or(if row.settings.text(GOAL) == Some("echelon") { Goal::Echelon } else { Goal::Reduced });
        let ops = row.settings.text(OPS).unwrap_or("");
        on!(&p.numbers, f, g => build(f, g, p, goal, ops, p.numbers.exact()))
    }

    /// k 手の後の行列
    pub(super) fn board(&self, k: usize) -> &Board {
        if k == 0 { &self.start } else { &self.moves[k - 1].after }
    }
}

/// 行 `from` の何倍を `to` に足すと、`from` の先頭の列が消えるか（消すものが無ければ空の文。画面の「足す」の初めの数）
pub(super) fn clearing(p: &Problem, b: &Board, to: usize, from: usize) -> String {
    let at = |i: usize, j: usize| i * p.cols + j;
    let Some(c) = (0..p.lead).find(|&j| b.value[at(from, j)] != 0.0) else { return String::new() };
    if let (Some(x), Some(y)) = (read_rat(&b.text[at(to, c)]), read_rat(&b.text[at(from, c)])) {
        if p.numbers.exact() {
            return x.div(&y).map(|v| Fractions.text(&Fractions.neg(&v)).replace('−', "-")).unwrap_or_default();
        }
    }
    format!("{}", 0.0 - b.value[at(to, c)] / b.value[at(from, c)])
}
